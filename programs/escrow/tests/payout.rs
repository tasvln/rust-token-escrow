mod common;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};
use common::*;
use escrow::{Escrow, PayoutRecord};

#[test]
fn set_payout_records_the_payout() {
    let mut s = setup();
    let terms = locked_pool(&mut s);

    let winner = Keypair::new().pubkey();

    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 500).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();

    assert_eq!(escrow.allocated, 500);

    let record_pda = payout_address(&s, &escrow_pda, &winner);
    let record: PayoutRecord = s.ctx.get_account(&record_pda).unwrap();

    assert_eq!(record.recipient, winner);
    assert_eq!(record.amount, 500);
}

#[test]
fn top_three_payouts_add_up_in_the_escrow() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let podium: [u64; 3] = [500, 300, 100];

    // set payout for 3 people
    for amount in podium {
        let who = Keypair::new().pubkey();
        set_payout(&mut s, terms.escrow_id, &terms.referee, &who, amount).assert_success();
    }

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();
    assert_eq!(escrow.allocated, podium.iter().sum::<u64>());
}

#[test]
fn only_the_referee_can_set_payouts() {
    let mut s = setup();
    let terms = locked_pool(&mut s);

    // random stranger
    let stranger = Keypair::new();

    set_payout(&mut s, terms.escrow_id, &stranger, &stranger.pubkey(), 500)
        .assert_anchor_error("NotReferee");
}

#[test]
fn payouts_require_a_locked_escrow() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let alice = new_depositor(&mut s, USER_ONE_IN);
    deposit(&mut s, terms.escrow_id, &alice, USER_ONE_IN).assert_success();

    // no lock, so deposits could still change the pool
    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 100)
        .assert_anchor_error("NotLocked");
}

#[test]
fn reject_payout_once_settle_deadline_arrives() {
    let mut s = setup();
    let terms = locked_pool(&mut s);

    warp_to(&mut s, terms.settle_deadline);

    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 100)
        .assert_anchor_error("SettleWindowClosed");
}

#[test]
fn zero_amount_payout_is_rejected() {
    let mut s = setup();
    let terms = locked_pool(&mut s);

    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 0)
        .assert_anchor_error("ZeroAmount");
}

#[test]
fn payout_above_pool_minus_fee_is_rejected() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);

    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, max + 1)
        .assert_anchor_error("PayoutsExceedPool");
}

#[test]
fn payout_exactly_at_pool_minus_fee_is_accepted() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);

    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, max).assert_success();
}

#[test]
fn payout_limit_applies_across_all_payouts_together() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);

    let first = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &first, max - 10).assert_success();

    let second = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &second, 11)
        .assert_anchor_error("PayoutsExceedPool");
}

#[test]
fn recipient_cannot_be_paid_twice() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let winner = Keypair::new().pubkey();

    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 100).assert_success();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 100).assert_failure();
}

// clear payout tests
#[test]
fn free_money_promised_after_clearing_payout() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);
    let wrong = Keypair::new().pubkey();

    set_payout(&mut s, terms.escrow_id, &terms.referee, &wrong, max).assert_success();

    clear_payout(&mut s, terms.escrow_id, &terms.referee, &wrong).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();
    assert_eq!(escrow.allocated, 0);
    s.ctx
        .svm
        .assert_account_closed(&payout_address(&s, &escrow_pda, &wrong));

    // the full amount can now go to the right person
    let right = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &right, max).assert_success();
}

#[test]
fn pay_cleared_recipient_again_with_right_amount() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let winner = Keypair::new().pubkey();

    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 500).assert_success();
    clear_payout(&mut s, terms.escrow_id, &terms.referee, &winner).assert_success();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 300).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let record: PayoutRecord = s
        .ctx
        .get_account(&payout_address(&s, &escrow_pda, &winner))
        .unwrap();

    assert_eq!(record.amount, 300);
}

#[test]
fn only_the_referee_can_clear_payouts() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 500).assert_success();

    let stranger = Keypair::new();
    clear_payout(&mut s, terms.escrow_id, &stranger, &winner).assert_anchor_error("NotReferee");
}

#[test]
fn payouts_cannot_be_cleared_after_settle() {
    let mut s = setup();
    let p = settled_pool(&mut s);
    let winner = &p.winners[0];

    clear_payout(
        &mut s,
        p.terms.escrow_id,
        &p.terms.referee,
        &winner.wallet.pubkey(),
    )
    .assert_anchor_error("NotLocked");
}

#[test]
fn reject_clear_payout_once_settle_deadline_arrives() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let winner = Keypair::new().pubkey();

    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 500).assert_success();

    warp_to(&mut s, terms.settle_deadline);

    clear_payout(&mut s, terms.escrow_id, &terms.referee, &winner)
        .assert_anchor_error("SettleWindowClosed");
}

#[test]
fn clearing_a_payout_that_does_not_exist_fails() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let nobody = Keypair::new().pubkey();

    clear_payout(&mut s, terms.escrow_id, &terms.referee, &nobody).assert_failure();
}
