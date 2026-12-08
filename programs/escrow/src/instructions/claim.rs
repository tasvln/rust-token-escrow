use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::constants::{ESCROW_SEED, PAYOUT_SEED, VAULT_SEED};
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState, PayoutRecord};

// Anyone calls claim(for recipient X)
//   → vault ─> payout.amount -> X's token account     (escrow PDA signs the transfer)
//   → X's PayoutRecord is closed                      (IOU gone; rent goes to whoever sent the claim)

#[derive(Accounts)]
pub struct Claim<'info> {
    // Anyone can send this transaction. They pay the fee and get the closed IOU's rent.
    #[account(mut)]
    pub claimer: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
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
        seeds = [PAYOUT_SEED, escrow.key().as_ref(), payout.recipient.as_ref()],
        bump = payout.bump,
    )]
    pub payout: Account<'info, PayoutRecord>,

    #[account(
        mut,
        token::mint = mint,
        token::token_program = token_program,
        token::authority = payout.recipient,
    )]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handle_claim(ctx: Context<Claim>) -> Result<()> {
    require!(
        ctx.accounts.escrow.state == EscrowState::Settled,
        EscrowError::NotSettled
    );

    let escrow = &ctx.accounts.escrow;

    // The escrow PDA "signs" by presenting the seeds it was created from.
    let signer_seeds: &[&[&[u8]]] = &[&[
        ESCROW_SEED,
        escrow.creator.as_ref(),
        &escrow.escrow_id.to_le_bytes(),
        &[escrow.bump],
    ]];

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.recipient_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };
    let cpi_ctx =
        CpiContext::new_with_signer(ctx.accounts.token_program.key(), cpi_accounts, signer_seeds);
    transfer_checked(
        cpi_ctx,
        ctx.accounts.payout.amount,
        ctx.accounts.mint.decimals,
    )
}
