use anchor_litesvm::{Keypair, Signer};
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, fund, Setup};

pub fn settle(s: &mut Setup, escrow_id: u64, signer: &Keypair) -> TransactionResult {
    fund(s, &signer.pubkey(), 1_000_000_000);

    let escrow = escrow_address(s, escrow_id);
    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Settle {
            referee: signer.pubkey(),
            escrow,
        })
        .args(escrow::instruction::Settle {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[signer]).unwrap()
}
