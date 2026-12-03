use anchor_litesvm::{Keypair, Signer};
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, Setup};

// `signer` is a parameter so a test can try locking as someone who is NOT the referee
pub fn lock(s: &mut Setup, escrow_id: u64, signer: &Keypair) -> TransactionResult {
    // a new wallet with 0 SOL -> for the transaction fee
    s.ctx.airdrop(&signer.pubkey(), 1_000_000_000).unwrap();

    let escrow = escrow_address(s, escrow_id);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Lock {
            referee: signer.pubkey(),
            escrow,
        })
        .args(escrow::instruction::Lock {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[signer]).unwrap()
}
