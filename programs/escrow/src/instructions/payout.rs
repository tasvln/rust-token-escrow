use anchor_lang::prelude::*;

use crate::constants::{ESCROW_SEED, PAYOUT_SEED};
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState, PayoutRecord};

// "TO-DO": close_payout
// If the referee set some payouts but never settled, those PayoutRecord IOUs
// stay behind after the refunds. They hold a small amount of rent (about 0.0015 SOL each)
// that nobody can recover, because claim requires Settled. It's harmless to depositors and
// costs the referee a tiny amount. -> background rent (weird but after MVP fix for referee)

// Suppose the referee sets up some payouts and then vanishes before calling settle:
// set_payout × 3        → three IOUs exist, three lots of rent locked
// (referee disappears)
// settle_deadline passes → refunds open, depositors get their tokens back

// That all works. But the three IOUs are still sitting there. The only instruction that closes an IOU is claim, and claim requires the escrow to be Settled. This escrow is now Refundable forever, so those IOUs can never be claimed and never be closed. Their rent stays locked.

// How much it matters
// Depositors: no effect. They got every token back.
// Winners: no effect. Those IOUs can't be claimed anyway, which is correct, since the escrow never settled.
// Referee: loses about 0.0015 SOL per payout they had set, so a few cents of SOL in total at most, and only when the referee failed to do their job.

// So it's clutter plus a tiny, locked deposit, with no security or money-safety issue.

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

    // check if payout is more than what's in the pool
    require!(
        new_allocated <= escrow.distributable()?,
        EscrowError::PayoutsExceedPool
    );

    escrow.allocated = new_allocated;

    let payout = &mut ctx.accounts.payout;
    payout.escrow = escrow.key();
    payout.recipient = recipient;
    payout.amount = amount;
    payout.bump = ctx.bumps.payout;

    Ok(())
}

#[derive(Accounts)]
pub struct ClearPayout<'info> {
    #[account(mut)]
    pub referee: Signer<'info>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        bump = escrow.bump,
        has_one = referee @ EscrowError::NotReferee,
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        mut,
        close = referee,
        seeds = [PAYOUT_SEED, escrow.key().as_ref(), payout.recipient.as_ref()],
        bump = payout.bump,
    )]
    pub payout: Account<'info, PayoutRecord>,
}

pub fn handle_clear_payout(ctx: Context<ClearPayout>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    require!(escrow.state == EscrowState::Locked, EscrowError::NotLocked);
    let now = Clock::get()?.unix_timestamp;
    require!(
        now < escrow.settle_deadline,
        EscrowError::SettleWindowClosed
    );

    escrow.allocated = escrow
        .allocated
        .checked_sub(ctx.accounts.payout.amount)
        .ok_or(EscrowError::Overflow)?;
    Ok(())
}
