use anchor_litesvm::{Keypair, Pubkey, Signer};

use super::create::{create_escrow, Setup, Terms};
use super::deposit::{deposit, new_depositor};
use super::lock::lock;
use super::payout::set_payout;

pub const USER_ONE_IN: u64 = 600;
pub const USER_TWO_IN: u64 = 400;

pub const POOL: u64 = USER_ONE_IN + USER_TWO_IN;

// The most the referee can pay out ->
// the pool minus the fee (fee = pool * bps / 10_000).
pub fn max_payouts(pool: u64, fee_bps: u16) -> u64 {
    pool - pool * fee_bps as u64 / 10_000
}

// An escrow with POOL tokens in it, locked and ready for payouts.
pub fn locked_pool(s: &mut Setup) -> Terms {
    let terms = Terms::valid();

    create_escrow(s, &terms).assert_success();

    let alice = new_depositor(s, USER_ONE_IN);
    let bob = new_depositor(s, USER_TWO_IN);

    deposit(s, terms.escrow_id, &alice, USER_ONE_IN).assert_success();
    deposit(s, terms.escrow_id, &bob, USER_TWO_IN).assert_success();

    lock(s, terms.escrow_id, &terms.referee).assert_success();

    terms
}

// Set one payout per amount, each to a brand-new recipient. Returns the recipients.
pub fn allocate(s: &mut Setup, terms: &Terms, amounts: &[u64]) -> Vec<Pubkey> {
    let mut recipients = Vec::new();

    for &amount in amounts {
        let who = Keypair::new().pubkey();
        set_payout(s, terms.escrow_id, &terms.referee, &who, amount).assert_success();
        recipients.push(who);
    }

    recipients
}
