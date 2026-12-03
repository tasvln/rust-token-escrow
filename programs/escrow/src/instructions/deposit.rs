use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::constants::{DEPOSIT_SEED, ESCROW_SEED, VAULT_SEED};
use crate::error::EscrowError;
use crate::state::{DepositRecord, Escrow, EscrowState};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    // mint interface (basically the token in SOL)
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        bump = escrow.bump,
        has_one = mint, // escrow's stored mint field must equal the mint account -> stops passing a different token than the escrow holds
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = depositor,
        token::token_program = token_program,
    )]
    pub depositor_token_account: InterfaceAccount<'info, TokenAccount>,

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
        init_if_needed, // create the receipt on the first deposit and reuse it after that
        payer = depositor,
        space = 8 + DepositRecord::INIT_SPACE,
        seeds = [DEPOSIT_SEED, escrow.key().as_ref(), depositor.key().as_ref()],
        bump,
    )]
    pub deposit_record: Account<'info, DepositRecord>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    require!(amount > 0, EscrowError::ZeroAmount);
    require!(
        ctx.accounts.escrow.state == EscrowState::Open,
        EscrowError::NotOpen
    );

    let now = Clock::get()?.unix_timestamp;
    require!(
        now < ctx.accounts.escrow.deposit_deadline,
        EscrowError::DepositWindowClosed
    );

    // move the token from the depositor (account) to the vault
    let cpi_accounts = TransferChecked {
        from: ctx.accounts.depositor_token_account.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.depositor.to_account_info(),
    }; // -> basically the transfer_to() func in solidity

    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts);
    transfer_checked(cpi_ctx, amount, ctx.accounts.mint.decimals)?;

    // update the receipt -> an empty depositor field means this is their first deposit
    let record = &mut ctx.accounts.deposit_record;
    let is_new = record.depositor == Pubkey::default();

    // if it's a new depositor create a new receipt
    if is_new {
        record.escrow = ctx.accounts.escrow.key();
        record.depositor = ctx.accounts.depositor.key();
        record.bump = ctx.bumps.deposit_record;
    }

    record.amount = record
        .amount
        .checked_add(amount)
        .ok_or(EscrowError::Overflow)?;

    // update the escrow
    let escrow = &mut ctx.accounts.escrow;

    escrow.total_deposited = escrow
        .total_deposited
        .checked_add(amount)
        .ok_or(EscrowError::Overflow)?;

    // if it's a new depositor add them into the vault
    if is_new {
        escrow.deposit_count = escrow
            .deposit_count
            .checked_add(1)
            .ok_or(EscrowError::Overflow)?;
    }

    Ok(())
}
