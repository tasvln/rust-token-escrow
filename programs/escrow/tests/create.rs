pub mod common;

use anchor_litesvm::{AssertionHelpers, Signer};
use common::*;
use escrow::{Escrow, EscrowMode, EscrowState, MAX_DURATION_SECS, MAX_FEE_BPS};

#[test]
fn stores_the_terms() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();
    assert_eq!(escrow.creator, s.creator.pubkey());
    assert_eq!(escrow.mint, s.mint);
    assert_eq!(escrow.referee, terms.referee.pubkey());
    assert_eq!(escrow.fee_recipient, terms.fee_recipient.pubkey());
    assert!(!escrow.fee_claimed);
    assert_eq!(escrow.fee_bps, terms.fee_bps);
    assert_eq!(escrow.deposit_deadline, terms.deposit_deadline);
    assert_eq!(escrow.settle_deadline, terms.settle_deadline);
    assert_eq!(escrow.total_deposited, 0);
    assert!(escrow.state == EscrowState::Open);
    assert!(escrow.mode == EscrowMode::Pool);
    assert_eq!(escrow.spent_total, 0);

    let vault = vault_address(&s, &escrow_pda);
    s.ctx.svm.assert_token_balance(&vault, 0);
}

#[test]
fn reject_fee_above_cap() {
    let mut s = setup();

    let terms = Terms {
        fee_bps: MAX_FEE_BPS + 1,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_anchor_error("FeeTooHigh");
}

// test if fee is exactly at the cap
#[test]
fn accept_fee_exactly_at_cap() {
    let mut s = setup();

    let terms = Terms {
        fee_bps: MAX_FEE_BPS,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_success();
}

#[test]
fn reject_deposit_deadline_not_in_the_future() {
    let mut s = setup();

    // equal to "now" counts as not in the future
    let terms = Terms {
        deposit_deadline: NOW,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_anchor_error("DeadlineNotInFuture");
}

#[test]
fn reject_settle_deadline_not_after_deposit_dealine() {
    let mut s = setup();

    let base = Terms::valid();

    // equal is rejected too, so the referee always gets a non-empty settling window
    let terms = Terms {
        settle_deadline: base.deposit_deadline,
        ..base
    };

    create_escrow(&mut s, &terms).assert_anchor_error("DeadlinesOutOfOrder");
}

#[test]
fn reject_settle_deadline_beyond_cap() {
    let mut s = setup();

    let terms = Terms {
        settle_deadline: NOW + MAX_DURATION_SECS + 1,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_anchor_error("DeadlineTooFar");
}

#[test]
fn accept_settle_deadline_exactly_at_cap() {
    let mut s = setup();

    let terms = Terms {
        settle_deadline: NOW + MAX_DURATION_SECS,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_success();
}
