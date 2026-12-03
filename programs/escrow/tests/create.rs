pub mod common;

use anchor_litesvm::{AssertionHelpers, Signer};
use common::*;
use escrow::{Escrow, EscrowState, MAX_FEE_BPS};

#[test]
fn create_stores_the_terms() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();
    assert_eq!(escrow.creator, s.creator.pubkey());
    assert_eq!(escrow.mint, s.mint);
    assert_eq!(escrow.referee, terms.referee.pubkey());
    assert_eq!(escrow.fee_recipient, terms.fee_recipient);
    assert_eq!(escrow.fee_bps, terms.fee_bps);
    assert_eq!(escrow.deadline, terms.deadline);
    assert_eq!(escrow.total_deposited, 0);
    assert!(escrow.state == EscrowState::Open);

    let vault = vault_address(&s, &escrow_pda);
    s.ctx.svm.assert_token_balance(&vault, 0);
}

#[test]
fn create_rejects_fee_above_cap() {
    let mut s = setup();
    let terms = Terms {
        fee_bps: MAX_FEE_BPS + 1,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_anchor_error("FeeTooHigh");
}

// opt: test if fee is exactly at the cap
#[test]
fn create_accepts_fee_exactly_at_cap() {
    let mut s = setup();
    let terms = Terms {
        fee_bps: MAX_FEE_BPS,
        ..Terms::valid()
    };

    create_escrow(&mut s, &terms).assert_success();
}
