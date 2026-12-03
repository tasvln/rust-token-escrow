mod common;
use anchor_litesvm::{AssertionHelpers, Signer};
use common::*;
use escrow::{DepositRecord, Escrow};

#[test]
fn move_and_record_tokens() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();
    let alice = new_depositor(&mut s, 1_000);

    deposit(&mut s, terms.escrow_id, &alice, 400).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let vault = vault_address(&s, &escrow_pda);

    s.ctx.svm.assert_token_balance(&vault, 400);
    s.ctx.svm.assert_token_balance(&alice.token_account, 600);

    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();
    assert_eq!(escrow.total_deposited, 400);
    assert_eq!(escrow.deposit_count, 1);

    let record_pda = deposit_address(&s, &escrow_pda, &alice.wallet.pubkey());
    let record: DepositRecord = s.ctx.get_account(&record_pda).unwrap();

    assert_eq!(record.amount, 400);
    assert_eq!(record.depositor, alice.wallet.pubkey());
}

// test for creating a new record and updating records -> when an old depositor increases the stakes
#[test]
fn new_and_old_deposit() {
    let mut s = setup();
    let terms = Terms::valid();
    create_escrow(&mut s, &terms).assert_success();
    let alice = new_depositor(&mut s, 1_000);
    let bob = new_depositor(&mut s, 1_000);

    deposit(&mut s, terms.escrow_id, &alice, 400).assert_success();
    deposit(&mut s, terms.escrow_id, &alice, 100).assert_success(); // -> depositor increases the stakes (adds more tokens)
    deposit(&mut s, terms.escrow_id, &bob, 250).assert_success();

    let escrow_pda = escrow_address(&s, terms.escrow_id);
    let escrow: Escrow = s.ctx.get_account(&escrow_pda).unwrap();

    assert_eq!(escrow.total_deposited, 750);
    assert_eq!(escrow.deposit_count, 2);

    let alice_pda = deposit_address(&s, &escrow_pda, &alice.wallet.pubkey());
    let alice_record: DepositRecord = s.ctx.get_account(&alice_pda).unwrap();

    assert_eq!(alice_record.amount, 500);

    let bob_pda = deposit_address(&s, &escrow_pda, &bob.wallet.pubkey());
    let bob_record: DepositRecord = s.ctx.get_account(&bob_pda).unwrap();

    assert_eq!(bob_record.amount, 250);

    let vault = vault_address(&s, &escrow_pda);
    s.ctx.svm.assert_token_balance(&vault, 750);
}

#[test]
fn reject_zero_amount() {
    let mut s = setup();
    let terms = Terms::valid();
    create_escrow(&mut s, &terms).assert_success();
    let alice = new_depositor(&mut s, 1_000);

    deposit(&mut s, terms.escrow_id, &alice, 0).assert_anchor_error("ZeroAmount");
}

#[test]
fn reject_when_deposit_is_locked() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();
    let alice = new_depositor(&mut s, 1_000);

    lock(&mut s, terms.escrow_id, &terms.referee).assert_success();

    deposit(&mut s, terms.escrow_id, &alice, 100).assert_anchor_error("NotOpen");
}

// deadline test
// now < deposit_deadline                          deposits allowed
// deposit_deadline <= now < settle_deadline       referee can lock and settle
// now >= settle_deadline                          refunds open

#[test]
fn reject_deposit_when_the_deposit_deadline_arrives() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let alice = new_depositor(&mut s, 1_000);

    // the deadline second itself counts as closed
    warp_to(&mut s, terms.deposit_deadline);

    deposit(&mut s, terms.escrow_id, &alice, 100).assert_anchor_error("DepositWindowClosed");
}

#[test]
fn accept_deposit_a_second_before_the_deadline() {
    let mut s = setup();
    let terms = Terms::valid();

    create_escrow(&mut s, &terms).assert_success();

    let alice = new_depositor(&mut s, 1_000);

    warp_to(&mut s, terms.deposit_deadline - 1);

    deposit(&mut s, terms.escrow_id, &alice, 100).assert_success();
}
