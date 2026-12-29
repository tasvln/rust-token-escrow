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

// An escrow where USERS have deposited POOL tokens in total. Still Open.
pub struct OpenPool {
    pub terms: Terms,
    pub depositors: Vec<Depositor>, // [user_one, user_two, ...]
    pub amounts: Vec<u64>,          // amounts[i] is what depositors[i] put in
}

pub fn open_pool(s: &mut Setup) -> OpenPool {
    open_pool_with(s, Terms::valid())
}

pub fn open_pool_with(s: &mut Setup, terms: Terms) -> OpenPool {
    create_escrow(s, &terms).assert_success();

    let amounts = vec![USER_ONE_IN, USER_TWO_IN];
    let mut depositors = Vec::new();
    for &amount in &amounts {
        let who = new_depositor(s, amount);
        deposit(s, terms.escrow_id, &who, amount).assert_success();
        depositors.push(who);
    }
    OpenPool {
        terms,
        depositors,
        amounts,
    }
}

// An escrow with POOL tokens in it, locked and ready for payouts.
pub fn locked_pool(s: &mut Setup) -> Terms {
    locked_pool_with(s, Terms::valid())
}

pub fn locked_pool_with(s: &mut Setup, terms: Terms) -> Terms {
    let pool = open_pool_with(s, terms);
    lock(s, pool.terms.escrow_id, &pool.terms.referee).assert_success();
    pool.terms
}

// A recipient: a wallet with an empty token account, ready to receive a claim.
pub fn new_winner(s: &mut Setup) -> Depositor {
    let wallet = s.ctx.svm.create_funded_account(10_000_000_000).unwrap();

    let token_account = s
        .ctx
        .svm
        .create_associated_token_account(&s.mint, &wallet)
        .unwrap();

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

// A pool that has gone all the way through settle:
// payouts exist, claims are open.
pub struct SettledPool {
    pub terms: Terms,
    pub depositors: Vec<Depositor>,
    pub winners: Vec<Depositor>,
    pub amounts: Vec<u64>, // amounts[i] is what winners[i] is owed
}

pub fn settled_pool(s: &mut Setup) -> SettledPool {
    let pool = open_pool(s);

    lock(s, pool.terms.escrow_id, &pool.terms.referee).assert_success();

    let max = max_payouts(POOL, pool.terms.fee_bps);
    let amounts = vec![max / 2, max - max / 2];
    let winners = allocate(s, &pool.terms, &amounts);

    settle(s, pool.terms.escrow_id, &pool.terms.referee).assert_success();

    SettledPool {
        terms: pool.terms,
        depositors: pool.depositors,
        winners,
        amounts,
    }
}
