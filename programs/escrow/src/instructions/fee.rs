use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::constants::{ESCROW_SEED, VAULT_SEED};
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState};

#[derive(Accounts)]
pub struct ClaimFee<'info> {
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
        token::mint = mint,
        token::token_program = token_program,
        token::authority = escrow.fee_recipient,
    )]
    pub fee_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handle_claim_fee(ctx: Context<ClaimFee>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    require!(
        escrow.state == EscrowState::Settled,
        EscrowError::NotSettled
    );
    require!(!escrow.fee_claimed, EscrowError::FeeAlreadyClaimed);

    // Update our own books first, then move the tokens.
    let fee = escrow.fee_amount();
    escrow.fee_claimed = true;

    let creator = escrow.creator;
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();
    let bump = [escrow.bump];
    let signer_seeds: &[&[&[u8]]] = &[&[ESCROW_SEED, creator.as_ref(), &escrow_id_bytes, &bump]];

    let cpi_accounts = TransferChecked {
        from: ctx.accounts.vault.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.fee_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    };

    let cpi_ctx =
        CpiContext::new_with_signer(ctx.accounts.token_program.key(), cpi_accounts, signer_seeds);
    transfer_checked(cpi_ctx, fee, ctx.accounts.mint.decimals)
}
