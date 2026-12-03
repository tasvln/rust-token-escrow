use anchor_lang::prelude::*;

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
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum EscrowState {
    Open,
    Locked,
    Settled,
    Refundable,
}

#[account]
#[derive(InitSpace)]
pub struct DepositRecord {
    pub escrow: Pubkey,    // which escrow this belongs to
    pub depositor: Pubkey, // whose receipt it is
    pub amount: u64,       // total they've put in
    pub bump: u8,
}
