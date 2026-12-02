use anchor_lang::system_program;
use anchor_litesvm::{Keypair, Pubkey, Signer, TestHelpers};
use escrow::DEPOSIT_SEED;
use litesvm_utils::TransactionResult;

use super::create::{escrow_address, vault_address, Setup};

// test depositor struct: a wallet + a token account holding some tokens.
pub struct Depositor {
    pub wallet: Keypair,
    pub token_account: Pubkey,
}

// create a depositor
pub fn new_depositor(s: &mut Setup, tokens: u64) -> Depositor {
    let wallet = s.ctx.svm.create_funded_account(10_000_000_000).unwrap();

    let token_account = s
        .ctx
        .svm
        .create_associated_token_account(&s.mint, &wallet)
        .unwrap();

    s.ctx
        .svm
        .mint_to(&s.mint, &token_account, &s.creator, tokens)
        .unwrap();

    Depositor {
        wallet,
        token_account,
    }
}

// get the deposit address (receipt)
pub fn deposit_address(s: &Setup, escrow: &Pubkey, depositor: &Pubkey) -> Pubkey {
    s.ctx.svm.get_pda(
        &[DEPOSIT_SEED, escrow.as_ref(), depositor.as_ref()],
        &escrow::ID,
    )
}

// basically -> get the the vault from the escrow and check if they have a record then excute the deposit
pub fn deposit(s: &mut Setup, escrow_id: u64, who: &Depositor, amount: u64) -> TransactionResult {
    let escrow = escrow_address(s, escrow_id);
    let vault = vault_address(s, &escrow);
    let deposit_record = deposit_address(s, &escrow, &who.wallet.pubkey());

    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Deposit {
            depositor: who.wallet.pubkey(),
            mint: s.mint,
            escrow,
            depositor_token_account: who.token_account,
            vault,
            deposit_record,
            token_program: anchor_spl::token::ID,
            system_program: system_program::ID,
        })
        .args(escrow::instruction::Deposit { amount })
        .instruction()
        .unwrap();

    s.ctx.execute_instruction(ix, &[&who.wallet]).unwrap()
}
