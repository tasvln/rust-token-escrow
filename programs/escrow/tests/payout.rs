mod common;
use anchor_litesvm::{Keypair, Signer};
use common::*;
use escrow::{Escrow, PayoutRecord};

const USER_ONE_IN: u64 = 600;
const USER_TWO_IN: u64 = 400;

const POOL: u64 = USER_ONE_IN + USER_TWO_IN;

// The most the referee can pay out ->
// the pool minus the fee (fee = pool * bps / 10_000).
fn max_payouts(pool: u64, fee_bps: u16) -> u64 {
    pool - pool * fee_bps as u64 / 10_000
}

// An escrow with POOL tokens in it, locked and ready for payouts.
fn locked_pool(s: &mut Setup) -> Terms {
    let terms = Terms::valid();

    create_escrow(s, &terms).assert_success();

    let alice = new_depositor(s, USER_ONE_IN);
    let bob = new_depositor(s, USER_TWO_IN);

    deposit(s, terms.escrow_id, &alice, USER_ONE_IN).assert_success();
    deposit(s, terms.escrow_id, &bob, USER_TWO_IN).assert_success();

    lock(s, terms.escrow_id, &terms.referee).assert_success();

    terms
}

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
