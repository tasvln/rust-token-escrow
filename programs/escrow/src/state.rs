use anchor_lang::prelude::*;

use crate::error::EscrowError;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum EscrowState {
    Open,
    Locked,
    Settled,
    Refundable,
}
#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub escrow_id: u64,
    pub creator: Pubkey,
    pub referee: Pubkey,
    pub mint: Pubkey,
    pub fee_recipient: Pubkey,
    pub fee_bps: u16,
    pub deposit_deadline: i64, // deposits close at this unix time
    pub settle_deadline: i64,  // referee's last chance; refunds open after this
    pub total_deposited: u64,
    pub allocated: u64, // how much the referee has promised out so far
    pub deposit_count: u32,
    pub state: EscrowState,
    pub fee_claimed: bool,
    pub bump: u8,
}

// u128 is a much bigger number type.
// Multiplying two large u64 values could overflow,
// so we do the multiplication in the bigger type and shrink back at the end.
// The result always fits, since fee_bps is capped at 10%.
// It rounds down, and any leftover dust stays with the pool
impl Escrow {
    // The fee taken from the pool: total * fee_bps / 10_000, rounded down.
    pub fn fee_amount(&self) -> u64 {
        (self.total_deposited as u128 * self.fee_bps as u128 / 10_000) as u64
    }

    // What can be paid out to winners: the pool minus the fee.
    pub fn distributable(&self) -> Result<u64> {
        self.total_deposited
            .checked_sub(self.fee_amount())
            .ok_or_else(|| error!(EscrowError::Overflow))
    }
}

#[account]
#[derive(InitSpace)]
pub struct DepositRecord {
    pub escrow: Pubkey,    // which escrow this belongs to
    pub depositor: Pubkey, // whose receipt it is
    pub amount: u64,       // total they've put in
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct PayoutRecord {
    pub escrow: Pubkey,    // which escrow owes this
    pub recipient: Pubkey, // who is owed
    pub amount: u64,
    pub bump: u8,
}
