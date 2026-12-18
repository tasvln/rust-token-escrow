use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::constants::{DEPOSIT_SEED, ESCROW_SEED, VAULT_SEED};
use crate::state::{DepositRecord, Escrow, EscrowState};

use crate::error::EscrowError;

// Anyone calls refund(for depositor X), after settle_deadline, if never settled
//   → vault -> X's full deposit -> X's token account     (escrow PDA signs)
//   → X's DepositRecord is closed                        (receipt gone; rent goes to whoever sent it)
//   → escrow state becomes Refundable                    (visible to your SDK)

#[derive(Accounts)]
pub struct Refund<'info> {
    // Anyone can send this transaction. They pay the fee and get the closed receipt's rent.
    #[account(mut)]
    pub claimer: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        bump = escrow.bump,
        has_one = mint,
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        mut,
        seeds = [VAULT_SEED, escrow.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = escrow,
        token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        close = claimer,
        seeds = [DEPOSIT_SEED, escrow.key().as_ref(), deposit_record.depositor.as_ref()],
        bump = deposit_record.bump,
    )]
    pub deposit_record: Account<'info, DepositRecord>,

    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        token::authority = deposit_record.depositor,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handle_refund(ctx: Context<Refund>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    require!(
        escrow.state != EscrowState::Settled,
        EscrowError::AlreadySettled
    );

    let now = Clock::get()?.unix_timestamp;
    require!(now >= escrow.settle_deadline, EscrowError::RefundsNotOpen);

    escrow.state = EscrowState::Refundable;

    let creator = escrow.creator;
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();
    let bump = [escrow.bump];
    let signer_seeds: &[&[&[u8]]] = &[&[ESCROW_SEED, creator.as_ref(), &escrow_id_bytes, &bump]];

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.depositor_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    let cpi_ctx =
        CpiContext::new_with_signer(ctx.accounts.token_program.key(), cpi_accounts, signer_seeds);

    transfer_checked(
        cpi_ctx,
        ctx.accounts.deposit_record.amount,
        ctx.accounts.mint.decimals,
    )
}
