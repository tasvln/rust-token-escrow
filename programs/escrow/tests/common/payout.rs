use anchor_lang::system_program;
use anchor_litesvm::{Keypair, Pubkey, Signer, TestHelpers};
use escrow::PAYOUT_SEED;
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, fund, Setup};

pub fn payout_address(s: &Setup, escrow: &Pubkey, recipient: &Pubkey) -> Pubkey {
    s.ctx.svm.get_pda(
        &[PAYOUT_SEED, escrow.as_ref(), recipient.as_ref()],
        &escrow::ID,
    )
}

// `signer` is a parameter so a test can try it as someone who is NOT the referee.
pub fn set_payout(
    s: &mut Setup,
    escrow_id: u64,
    signer: &Keypair,
    recipient: &Pubkey,
    amount: u64,
) -> TransactionResult {
    fund(s, &signer.pubkey(), 1_000_000_000); // the referee pays rent for the payout record

    let escrow = escrow_address(s, escrow_id);
    let payout = payout_address(s, &escrow, recipient);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::SetPayout {
            referee: signer.pubkey(),
            escrow,
            payout,
            system_program: system_program::ID,
        })
        .args(escrow::instruction::SetPayout {
            recipient: *recipient,
            amount,
        })
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[signer]).unwrap()
}

pub fn clear_payout(
    s: &mut Setup,
    escrow_id: u64,
    signer: &Keypair,
    recipient: &Pubkey,
) -> TransactionResult {
    fund(s, &signer.pubkey(), 1_000_000_000);

    let escrow = escrow_address(s, escrow_id);
    let payout = payout_address(s, &escrow, recipient);

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::ClearPayout {
            referee: signer.pubkey(),
            escrow,
            payout,
        })
        .args(escrow::instruction::ClearPayout {})
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[signer]).unwrap()
}
