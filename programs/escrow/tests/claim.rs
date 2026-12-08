mod common;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};
use common::*;

#[test]
fn anyone_can_claim_and_funds_go_to_recipient() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let cranker = Keypair::new(); // not the winner, not the referee
    let winner = &p.winners[0];

    claim(
        &mut s,
        p.terms.escrow_id,
        &cranker,
        &winner.wallet.pubkey(),
        &winner.token_account,
    )
    .assert_success();

    let escrow_pda = escrow_address(&s, p.terms.escrow_id);
    let vault = vault_address(&s, &escrow_pda);
    let payout = payout_address(&s, &escrow_pda, &winner.wallet.pubkey());

    s.ctx
        .svm
        .assert_token_balance(&winner.token_account, p.amounts[0]);
    s.ctx.svm.assert_token_balance(&vault, POOL - p.amounts[0]);
    s.ctx.svm.assert_account_closed(&payout);
}

#[test]
fn only_fee_left_in_vault_after_each_claim() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let cranker = Keypair::new();

    for (winner, amount) in p.winners.iter().zip(&p.amounts) {
        claim(
            &mut s,
            p.terms.escrow_id,
            &cranker,
            &winner.wallet.pubkey(),
            &winner.token_account,
        )
        .assert_success();
        s.ctx
            .svm
            .assert_token_balance(&winner.token_account, *amount);
    }

    let escrow_pda = escrow_address(&s, p.terms.escrow_id);
    let vault = vault_address(&s, &escrow_pda);
    let fee = POOL * p.terms.fee_bps as u64 / 10_000; // independent of the program's math

    s.ctx.svm.assert_token_balance(&vault, fee);
}

#[test]
fn claim_requires_a_settled_escrow() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);
    let winners = allocate(&mut s, &terms, &[max]);

    // payouts exist, but the referee has not settled
    claim(
        &mut s,
        terms.escrow_id,
        &Keypair::new(),
        &winners[0].wallet.pubkey(),
        &winners[0].token_account,
    )
    .assert_anchor_error("NotSettled");
}

#[test]
fn claim_cannot_be_redirected() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let victim = &p.winners[0];
    let thief = new_winner(&mut s);

    // the thief claims the victim's payout, but points the tokens at their own account
    claim(
        &mut s,
        p.terms.escrow_id,
        &thief.wallet,
        &victim.wallet.pubkey(),
        &thief.token_account,
    )
    .assert_failure();

    let escrow_pda = escrow_address(&s, p.terms.escrow_id);
    let vault = vault_address(&s, &escrow_pda);

    s.ctx.svm.assert_token_balance(&thief.token_account, 0);
    s.ctx.svm.assert_token_balance(&vault, POOL);
}

#[test]
fn cannot_claim_twice() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let winner = &p.winners[0];
    let cranker = Keypair::new();

    claim(
        &mut s,
        p.terms.escrow_id,
        &cranker,
        &winner.wallet.pubkey(),
        &winner.token_account,
    )
    .assert_success();

    claim(
        &mut s,
        p.terms.escrow_id,
        &cranker,
        &winner.wallet.pubkey(),
        &winner.token_account,
    )
    .assert_failure();

    s.ctx
        .svm
        .assert_token_balance(&winner.token_account, p.amounts[0]);
}

#[test]
fn claim_open_past_settle_deadline() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let winner = &p.winners[0];

    warp_to(&mut s, p.terms.settle_deadline + 365 * DAY);

    claim(
        &mut s,
        p.terms.escrow_id,
        &Keypair::new(),
        &winner.wallet.pubkey(),
        &winner.token_account,
    )
    .assert_success();
}
