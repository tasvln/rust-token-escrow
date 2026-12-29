mod common;
use anchor_litesvm::{Keypair, Signer};
use common::*;
use escrow::{Escrow, EscrowMode};

fn bids_terms() -> Terms {
    Terms {
        mode: EscrowMode::Bids,
        ..Terms::valid()
    }
}

#[test]
fn pool_mode_spends_every_deposit_at_lock() {
    let mut s = setup();
    let terms = locked_pool(&mut s);

    let escrow: Escrow = s
        .ctx
        .get_account(&escrow_address(&s, terms.escrow_id))
        .unwrap();
    assert_eq!(escrow.spent_total, POOL);
}

#[test]
fn bids_mode_spends_nothing_at_lock() {
    let mut s = setup();
    let terms = locked_pool_with(&mut s, bids_terms());

    let escrow: Escrow = s
        .ctx
        .get_account(&escrow_address(&s, terms.escrow_id))
        .unwrap();
    assert_eq!(escrow.spent_total, 0);
}

#[test]
fn bids_mode_pays_nothing_until_something_is_spent() {
    let mut s = setup();
    let terms = locked_pool_with(&mut s, bids_terms());

    let winner = Keypair::new().pubkey();
    set_payout(&mut s, terms.escrow_id, &terms.referee, &winner, 1)
        .assert_anchor_error("PayoutsExceedPool");
}
