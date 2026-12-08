mod common;
use anchor_litesvm::{Keypair, Signer};
use common::*;
use escrow::{Escrow, EscrowState};

// A locked pool with every token allocated: ready to settle.
fn ready_to_settle(s: &mut Setup) -> Terms {
    let terms = locked_pool(s);

    let max = max_payouts(POOL, terms.fee_bps);

    allocate(s, &terms, &[max / 2, max - max / 2]);
    terms
}

#[test]
fn referee_settles_when_all_token_is_allocated() {
    let mut s = setup();
    let terms = ready_to_settle(&mut s);

    settle(&mut s, terms.escrow_id, &terms.referee).assert_success();

    let escrow: Escrow = s
        .ctx
        .get_account(&escrow_address(&s, terms.escrow_id))
        .unwrap();
    assert!(escrow.state == EscrowState::Settled);
}

#[test]
fn only_the_referee_can_settle() {
    let mut s = setup();
    let terms = ready_to_settle(&mut s);

    let stranger = Keypair::new();

    settle(&mut s, terms.escrow_id, &stranger).assert_anchor_error("NotReferee");
}

#[test]
fn settle_requires_a_locked_escrow() {
    let mut s = setup();
    let terms = Terms::valid();
    create_escrow(&mut s, &terms).assert_success();
    // never locked

    settle(&mut s, terms.escrow_id, &terms.referee).assert_anchor_error("NotLocked");
}

#[test]
fn settle_requires_every_token_to_be_allocated() {
    let mut s = setup();
    let terms = locked_pool(&mut s);
    let max = max_payouts(POOL, terms.fee_bps);
    allocate(&mut s, &terms, &[max - 1]); // one token short

    settle(&mut s, terms.escrow_id, &terms.referee).assert_anchor_error("PayoutsIncomplete");
}

#[test]
fn reject_settle_once_the_settle_deadline_arrives() {
    let mut s = setup();
    let terms = ready_to_settle(&mut s);

    warp_to(&mut s, terms.settle_deadline);

    settle(&mut s, terms.escrow_id, &terms.referee).assert_anchor_error("SettleWindowClosed");
}

#[test]
fn settling_twice_is_rejected() {
    let mut s = setup();
    let terms = ready_to_settle(&mut s);
    settle(&mut s, terms.escrow_id, &terms.referee).assert_success();

    settle(&mut s, terms.escrow_id, &terms.referee).assert_anchor_error("NotLocked");
}

#[test]
fn settled_escrow_is_frozen() {
    let mut s = setup();
    let terms = ready_to_settle(&mut s);
    settle(&mut s, terms.escrow_id, &terms.referee).assert_success();

    let late = new_depositor(&mut s, 100);
    deposit(&mut s, terms.escrow_id, &late, 100).assert_anchor_error("NotOpen");

    let extra = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &extra, 1).assert_anchor_error("NotLocked");
}
