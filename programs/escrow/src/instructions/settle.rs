use anchor_lang::prelude::*;

use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState};

#[derive(Accounts)]
pub struct Settle<'info> {
    pub referee: Signer<'info>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        has_one = referee @ EscrowError::NotReferee,
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
}

pub fn handle_settle(ctx: Context<Settle>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    require!(escrow.state == EscrowState::Locked, EscrowError::NotLocked);

    let now = Clock::get()?.unix_timestamp;
    require!(
        now < escrow.settle_deadline,
        EscrowError::SettleWindowClosed
    );

    // Pool mode: every token must be accounted for, so nothing is left stranded.
    require!(
        escrow.allocated == escrow.distributable()?,
        EscrowError::PayoutsIncomplete
    );

    escrow.state = EscrowState::Settled;
    Ok(())
}
