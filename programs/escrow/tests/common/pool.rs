use anchor_litesvm::{Keypair, Pubkey, Signer, TestHelpers};

use super::create::{create_escrow, Setup, Terms};
use super::deposit::{deposit, new_depositor, Depositor};
use super::lock::lock;
use super::payout::set_payout;
use super::settle::settle;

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

// A recipient: a wallet with an empty token account, ready to receive a claim.
pub fn new_winner(s: &mut Setup) -> Depositor {
    let wallet = s.ctx.svm.create_funded_account(10_000_000_000).unwrap();

    let token_account = s
        .ctx
        .svm
        .create_associated_token_account(&s.mint, &wallet)
        .unwrap();

    // Depositor is just "a wallet plus a token account," so it works for winners too
    Depositor {
        wallet,
        token_account,
    }
}

// Set one payout per amount, each to a brand-new winner. Returns the winners.
pub fn allocate(s: &mut Setup, terms: &Terms, amounts: &[u64]) -> Vec<Depositor> {
    let mut winners = Vec::new();

    for &amount in amounts {
        let winner = new_winner(s);
        set_payout(
            s,
            terms.escrow_id,
            &terms.referee,
            &winner.wallet.pubkey(),
            amount,
        )
        .assert_success();
        winners.push(winner);
    }

    winners
}

// A pool that has gone all the way through settle: payouts exist, claims are open.
pub struct SettledPool {
    pub terms: Terms,
    pub winners: Vec<Depositor>,
    pub amounts: Vec<u64>, // amounts[i] is what winners[i] is owed
}

pub fn settled_pool(s: &mut Setup) -> SettledPool {
    let terms = locked_pool(s);
    let max = max_payouts(POOL, terms.fee_bps);
    let amounts = vec![max / 2, max - max / 2];
    let winners = allocate(s, &terms, &amounts);

    settle(s, terms.escrow_id, &terms.referee).assert_success();

    SettledPool {
        terms,
        winners,
        amounts,
    }
}
