mod common;
use anchor_litesvm::Keypair;
use common::*;
use escrow::{Escrow, EscrowState};

#[test]
fn referee_can_lock() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    lock(&mut s, terms.escrow_id, &terms.referee).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();

    assert!(escrow.state == EscrowState::Locked);
}

#[test]
fn only_the_referee_can_lock() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let stranger = Keypair::new();
    lock(&mut s, terms.escrow_id, &stranger).assert_anchor_error("NotReferee");
}

#[test]
fn locking_twice_is_rejected() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    lock(&mut s, terms.escrow_id, &terms.referee).assert_success();

    // LiteSVM refuses an identical transaction it has already seen, so move to a
    // fresh blockhash first. Without this the second lock would fail for the wrong reason.
    s.ctx.svm.expire_blockhash();

    lock(&mut s, terms.escrow_id, &terms.referee).assert_anchor_error("NotOpen");
}
