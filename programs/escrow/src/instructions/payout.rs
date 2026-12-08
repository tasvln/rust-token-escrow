use anchor_lang::prelude::*;

use crate::constants::{ESCROW_SEED, PAYOUT_SEED};
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState, PayoutRecord};

// Referee calls set_payout(winner, 500)
//   → creates a PayoutRecord at ["payout", escrow, winner]   (the IOU)
//   → escrow.allocated += 500                                 (running total of promises)

#[derive(Accounts)]
#[instruction(recipient: Pubkey)]
pub struct SetPayout<'info> {
    #[account(mut)]
    pub referee: Signer<'info>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        has_one = referee @ EscrowError::NotReferee,
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,

    // create payout struct
    #[account(
        init, // init (not init_if_needed) on the payout means the account must not exist yet
        payer = referee,
        space = 8 + PayoutRecord::INIT_SPACE,
        seeds = [PAYOUT_SEED, escrow.key().as_ref(), recipient.as_ref()],
        bump,
    )]
    pub payout: Account<'info, PayoutRecord>,

    pub system_program: Program<'info, System>,
}

pub fn handle_set_payout(ctx: Context<SetPayout>, recipient: Pubkey, amount: u64) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    // check escrow state
    require!(escrow.state == EscrowState::Locked, EscrowError::NotLocked);
    let now = Clock::get()?.unix_timestamp;
    // check if it's passed the deadline
    require!(
        now < escrow.settle_deadline,
        EscrowError::SettleWindowClosed
    );
    // check if the amount's 0
    require!(amount > 0, EscrowError::ZeroAmount);

    // Total promised so far, including this payout, must fit inside pool minus fee.
    let new_allocated = escrow
        .allocated
        .checked_add(amount)
        .ok_or(EscrowError::Overflow)?;

    let max_payouts = escrow
        .total_deposited
        .checked_sub(escrow.fee_amount())
        .ok_or(EscrowError::Overflow)?;

    // check if payout is more than what's in the pool
    require!(new_allocated <= max_payouts, EscrowError::PayoutsExceedPool);
    escrow.allocated = new_allocated;

    let payout = &mut ctx.accounts.payout;
    payout.escrow = escrow.key();
    payout.recipient = recipient;
    payout.amount = amount;
    payout.bump = ctx.bumps.payout;

    Ok(())
}
