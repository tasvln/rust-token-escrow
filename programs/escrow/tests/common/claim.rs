use anchor_litesvm::{Keypair, Pubkey, Signer};
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, fund, vault_address, Setup};
use super::payout::payout_address;

// `claimer` is whoever sends the transaction; `destination` is where the tokens are sent.
pub fn claim(
    s: &mut Setup,
    escrow_id: u64,
    claimer: &Keypair,
    recipient: &Pubkey,
    destination: &Pubkey,
) -> TransactionResult {
    fund(s, &claimer.pubkey(), 1_000_000_000);

    let escrow = escrow_address(s, escrow_id);
    let vault = vault_address(s, &escrow);
    let payout = payout_address(s, &escrow, recipient);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Claim {
            claimer: claimer.pubkey(),
            mint: s.mint,
            escrow,
            vault,
            payout,
            recipient_token_account: *destination,
            token_program: anchor_spl::token::ID,
        })
        .args(escrow::instruction::Claim {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[claimer]).unwrap()
}
