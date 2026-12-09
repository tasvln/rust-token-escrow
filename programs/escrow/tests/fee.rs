mod common;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};
use common::*;

// The fee the program should take, worked out independently of the program.
fn expected_fee(terms: &Terms) -> u64 {
    POOL * terms.fee_bps as u64 / 10_000
}

fn claim_all_winners(s: &mut Setup, p: &SettledPool) {
    // the receipent
    let cranker = Keypair::new();

    for winner in &p.winners {
        claim(
            s,
            p.terms.escrow_id,
            &cranker,
            &winner.wallet.pubkey(),
            &winner.token_account,
        )
        .assert_success();
    }
}

#[test]
fn claim_fee_recipient_receives_fee() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let fee_account = fee_recipient_account(&mut s, &p.terms);

    claim_fee(&mut s, p.terms.escrow_id, &Keypair::new(), &fee_account).assert_success();

    s.ctx
        .svm
        .assert_token_balance(&fee_account, expected_fee(&p.terms));
}

#[test]
fn claim_fee_cannot_be_redirected() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let thief = new_winner(&mut s);

    claim_fee(
        &mut s,
        p.terms.escrow_id,
        &thief.wallet,
        &thief.token_account,
    )
    .assert_failure();

    let vault = vault_address(&s, &escrow_address(&s, p.terms.escrow_id));
    s.ctx.svm.assert_token_balance(&thief.token_account, 0);
    s.ctx.svm.assert_token_balance(&vault, POOL);
}

#[test]
fn claim_fee_requires_a_settled_escrow() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);
    allocate(&mut s, &terms, &[max]);

    // payouts exist, but the referee has not settled
    let fee_account = fee_recipient_account(&mut s, &terms);

    claim_fee(&mut s, terms.escrow_id, &Keypair::new(), &fee_account)
        .assert_anchor_error("NotSettled");
}

#[test]
fn claim_fee_can_only_be_claimed_once() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let fee_account = fee_recipient_account(&mut s, &p.terms);
    let cranker = Keypair::new();

    claim_fee(&mut s, p.terms.escrow_id, &cranker, &fee_account).assert_success();

    claim_fee(&mut s, p.terms.escrow_id, &cranker, &fee_account)
        .assert_anchor_error("FeeAlreadyClaimed");

    // not paid twice
    s.ctx
        .svm
        .assert_token_balance(&fee_account, expected_fee(&p.terms));
}

// important for "no fraud"
#[test]
fn claim_fee_applied_first_with_the_winners_whole() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let fee_account = fee_recipient_account(&mut s, &p.terms);

    claim_fee(&mut s, p.terms.escrow_id, &Keypair::new(), &fee_account).assert_success();
    claim_all_winners(&mut s, &p);

    let vault = vault_address(&s, &escrow_address(&s, p.terms.escrow_id));
    for (winner, amount) in p.winners.iter().zip(&p.amounts) {
        s.ctx
            .svm
            .assert_token_balance(&winner.token_account, *amount);
    }
    s.ctx.svm.assert_token_balance(&vault, 0); // every token went somewhere
}

#[test]
fn claim_fee_applied_last_works_too() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let fee_account = fee_recipient_account(&mut s, &p.terms);

    claim_all_winners(&mut s, &p);
    claim_fee(&mut s, p.terms.escrow_id, &Keypair::new(), &fee_account).assert_success();

    let vault = vault_address(&s, &escrow_address(&s, p.terms.escrow_id));
    s.ctx
        .svm
        .assert_token_balance(&fee_account, expected_fee(&p.terms));
    s.ctx.svm.assert_token_balance(&vault, 0);
}
