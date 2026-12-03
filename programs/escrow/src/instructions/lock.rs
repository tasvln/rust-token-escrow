use anchor_lang::prelude::*;

use crate::constants::ESCROW_SEED;
use crate::error::EscrowError;
use crate::state::{Escrow, EscrowState};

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

    escrow.state = EscrowState::Locked;

    Ok(())
}
