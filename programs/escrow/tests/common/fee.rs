use anchor_litesvm::{Keypair, Pubkey, Signer, TestHelpers};
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, fund, vault_address, Setup, Terms};

// Give the fee recipient a token account. Call once per test.
pub fn fee_recipient_account(s: &mut Setup, terms: &Terms) -> Pubkey {
    fund(s, &terms.fee_recipient.pubkey(), 1_000_000_000);
    s.ctx
        .svm
        .create_associated_token_account(&s.mint, &terms.fee_recipient)
        .unwrap()
}

// `claimer` sends the transaction; `destination` is where the fee tokens are sent.
pub fn claim_fee(
    s: &mut Setup,
    escrow_id: u64,
    claimer: &Keypair,
    destination: &Pubkey,
) -> TransactionResult {
    fund(s, &claimer.pubkey(), 1_000_000_000);

    let escrow = escrow_address(s, escrow_id);
    let vault = vault_address(s, &escrow);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::ClaimFee {
            claimer: claimer.pubkey(),
            mint: s.mint,
            escrow,
            vault,
            fee_token_account: *destination,
            token_program: anchor_spl::token::ID,
        })
        .args(escrow::instruction::ClaimFee {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[claimer]).unwrap()
}
