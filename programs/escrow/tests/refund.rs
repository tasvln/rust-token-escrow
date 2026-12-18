mod common;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};
use common::*;
use escrow::{Escrow, EscrowState};

fn refund_everyone(s: &mut Setup, pool: &OpenPool) {
    let cranker = Keypair::new();

    for who in &pool.depositors {
        refund(
            s,
            pool.terms.escrow_id,
            &cranker,
            &who.wallet.pubkey(),
            &who.token_account,
        )
        .assert_success();
    }
}

fn check_everyone_got_refunded(s: &mut Setup, pool: &OpenPool) {
    for (who, amount) in pool.depositors.iter().zip(&pool.amounts) {
        s.ctx.svm.assert_token_balance(&who.token_account, *amount);
    }

    let vault = vault_address(s, &escrow_address(s, pool.terms.escrow_id));

    s.ctx.svm.assert_token_balance(&vault, 0);
}

#[test]
fn depositors_get_refunded_when_the_referee_locks_then_vanishes() {
    let mut s = setup();
    let pool = open_pool(&mut s);

    lock(&mut s, pool.terms.escrow_id, &pool.terms.referee).assert_success();

    // refunds open exactly at the deadline
    warp_to(&mut s, pool.terms.settle_deadline);
    refund_everyone(&mut s, &pool);

    check_everyone_got_refunded(&mut s, &pool);

    let escrow: Escrow = s
        .ctx
        .get_account(&escrow_address(&s, pool.terms.escrow_id))
        .unwrap();

    assert!(escrow.state == EscrowState::Refundable);
}

#[test]
fn depositors_get_refunded_even_if_the_escrow_was_never_locked() {
    let mut s = setup();
    let pool = open_pool(&mut s);

    warp_to(&mut s, pool.terms.settle_deadline);
    refund_everyone(&mut s, &pool);

    check_everyone_got_refunded(&mut s, &pool);
}

#[test]
fn refunds_stay_closed_until_the_settle_deadline() {
    let mut s = setup();
    let pool = open_pool(&mut s);
    let alice = &pool.depositors[0];

    warp_to(&mut s, pool.terms.settle_deadline - 1);

    refund(
        &mut s,
        pool.terms.escrow_id,
        &Keypair::new(),
        &alice.wallet.pubkey(),
        &alice.token_account,
    )
    .assert_anchor_error("RefundsNotOpen");
}

#[test]
fn a_settled_escrow_cannot_be_refunded() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let alice = &p.depositors[0];

    warp_to(&mut s, p.terms.settle_deadline + DAY);

    refund(
        &mut s,
        p.terms.escrow_id,
        &Keypair::new(),
        &alice.wallet.pubkey(),
        &alice.token_account,
    )
    .assert_anchor_error("AlreadySettled");

    // the winners' money is still all there
    let vault = vault_address(&s, &escrow_address(&s, p.terms.escrow_id));
    s.ctx.svm.assert_token_balance(&vault, POOL);
}

#[test]
fn a_refund_cannot_be_redirected_to_another_account() {
    let mut s = setup();
    let pool = open_pool(&mut s);
    let alice = &pool.depositors[0];
    let thief = new_winner(&mut s);

    warp_to(&mut s, pool.terms.settle_deadline);

    refund(
        &mut s,
        pool.terms.escrow_id,
        &thief.wallet,
        &alice.wallet.pubkey(),
        &thief.token_account,
    )
    .assert_failure();

    let vault = vault_address(&s, &escrow_address(&s, pool.terms.escrow_id));

    s.ctx.svm.assert_token_balance(&thief.token_account, 0);
    s.ctx.svm.assert_token_balance(&vault, POOL);
}

#[test]
fn refunding_twice_returns_the_deposit_only_once() {
    let mut s = setup();
    let pool = open_pool(&mut s);
    let alice = &pool.depositors[0];
    let cranker = Keypair::new();

    warp_to(&mut s, pool.terms.settle_deadline);
    refund(
        &mut s,
        pool.terms.escrow_id,
        &cranker,
        &alice.wallet.pubkey(),
        &alice.token_account,
    )
    .assert_success();
    refund(
        &mut s,
        pool.terms.escrow_id,
        &cranker,
        &alice.wallet.pubkey(),
        &alice.token_account,
    )
    .assert_failure();

    s.ctx
        .svm
        .assert_token_balance(&alice.token_account, pool.amounts[0]);
}
