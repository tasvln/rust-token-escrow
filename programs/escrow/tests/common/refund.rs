use anchor_litesvm::{Keypair, Pubkey, Signer};
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, fund, vault_address, Setup};
use super::deposit::deposit_address;

// "claimer": sends the transaction
// "destination": is where the refunded tokens go.
pub fn refund(
    s: &mut Setup,
    escrow_id: u64,
    claimer: &Keypair,
    depositor: &Pubkey,
    destination: &Pubkey,
) -> TransactionResult {
    fund(s, &claimer.pubkey(), 1_000_000_000);

    let escrow = escrow_address(s, escrow_id);
    let vault = vault_address(s, &escrow);
    let deposit_record = deposit_address(s, &escrow, depositor);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Refund {
            claimer: claimer.pubkey(),
            mint: s.mint,
            escrow,
            vault,
            deposit_record,
            depositor_token_account: *destination,
            token_program: anchor_spl::token::ID,
        })
        .args(escrow::instruction::Refund {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[claimer]).unwrap()
}
