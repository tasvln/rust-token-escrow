use anchor_lang::prelude::*;

use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowMode, EscrowState};

#[derive(Accounts)]
pub struct Lock<'info> {
    // program never changes its balance so don't mut the signer
    pub referee: Signer<'info>,

    #[account(
        mut,
        seeds = [ESCROW_SEED, escrow.creator.as_ref(), &escrow.escrow_id.to_le_bytes()],
        has_one = referee @ EscrowError::NotReferee,
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
}

pub fn handle_lock(ctx: Context<Lock>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    require!(escrow.state == EscrowState::Open, EscrowError::NotOpen);

    // The referee can lock any time before settle_deadline, which is what referee_can_lock_after_deposits_close protects
    let now = Clock::get()?.unix_timestamp;
    require!(
        now < escrow.settle_deadline,
        EscrowError::SettleWindowClosed
    );

    // Pool mode: every deposit is spent into the prize pool the moment the escrow locks.
    if escrow.mode == EscrowMode::Pool {
        escrow.spent_total = escrow.total_deposited;
    }

    escrow.state = EscrowState::Locked;

    Ok(())
}
