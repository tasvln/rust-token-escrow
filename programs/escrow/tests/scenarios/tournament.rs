use crate::common::*;
use crate::crowd::*;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};

const ENTRANTS: usize = 20;
const ENTRY: u64 = 100;
// 1st, 2nd, 3rd, then two runner-ups. Shares are in basis points and must total 10_000.
const SHARES_BPS: [u64; 5] = [4_000, 2_500, 1_500, 1_000, 1_000];

#[test]
fn run_tornament_from_entry_to_payouts() {
    assert_eq!(SHARES_BPS.iter().sum::<u64>(), 10_000); // sanity check on the test data

    let mut s = setup();
    let crowd = open_crowd(&mut s, ENTRANTS, ENTRY);
    let id = crowd.terms.escrow_id;
    let referee = &crowd.terms.referee;

    lock(&mut s, id, referee).assert_success();

    // The referee decides the prizes. The winners are the first five entrants.
    let fee = crowd.pool() * crowd.terms.fee_bps as u64 / 10_000;
    let prizes = split_prizes(crowd.pool() - fee, &SHARES_BPS);
    for (entrant, prize) in crowd.entrants.iter().zip(&prizes) {
        set_payout(&mut s, id, referee, &entrant.wallet.pubkey(), *prize).assert_success();
    }
    settle(&mut s, id, referee).assert_success();

    // A bot claims every prize and the fee.
    let bot = Keypair::new();
    for entrant in crowd.entrants.iter().take(prizes.len()) {
        claim(
            &mut s,
            id,
            &bot,
            &entrant.wallet.pubkey(),
            &entrant.token_account,
        )
        .assert_success();
    }
    let fee_account = fee_recipient_account(&mut s, &crowd.terms);
    claim_fee(&mut s, id, &bot, &fee_account).assert_success();

    // Winners hold their prizes. Everyone else holds nothing: their entry went into the pool.
    for (i, entrant) in crowd.entrants.iter().enumerate() {
        let expected = prizes.get(i).copied().unwrap_or(0);
        s.ctx
            .svm
            .assert_token_balance(&entrant.token_account, expected);
    }

    // The fee recipient has the fee, and the vault is empty: every token is accounted for.
    let vault = vault_address(&s, &escrow_address(&s, id));
    s.ctx.svm.assert_token_balance(&fee_account, fee);
    s.ctx.svm.assert_token_balance(&vault, 0);
    assert_eq!(prizes.iter().sum::<u64>() + fee, crowd.pool());
}
