use crate::common::*;
use crate::crowd::*;
use anchor_litesvm::{AssertionHelpers, Keypair, Signer};

const BIG_CROWD: usize = 100;
const ENTRY: u64 = 100;

#[test]
fn refund_crowd_when_referee_vanishes() {
    let mut s = setup();
    let crowd = open_crowd(&mut s, BIG_CROWD, ENTRY);
    let id = crowd.terms.escrow_id;
    let referee = &crowd.terms.referee;

    // The referee locks and starts setting payouts, then disappears.
    lock(&mut s, id, referee).assert_success();
    let early = &crowd.entrants[0];
    set_payout(&mut s, id, referee, &early.wallet.pubkey(), 500).assert_success();

    warp_to(&mut s, crowd.terms.settle_deadline);

    // The unfinished payout can't be claimed...
    claim(
        &mut s,
        id,
        &Keypair::new(),
        &early.wallet.pubkey(),
        &early.token_account,
    )
    .assert_anchor_error("NotSettled");

    // ...but a bot can refund every single entrant in full.
    let bot = Keypair::new();
    for entrant in &crowd.entrants {
        refund(
            &mut s,
            id,
            &bot,
            &entrant.wallet.pubkey(),
            &entrant.token_account,
        )
        .assert_success();
    }
    for entrant in &crowd.entrants {
        s.ctx
            .svm
            .assert_token_balance(&entrant.token_account, ENTRY);
    }
    let vault = vault_address(&s, &escrow_address(&s, id));
    s.ctx.svm.assert_token_balance(&vault, 0);
}
