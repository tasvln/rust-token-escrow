pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("J1kfcoj8b3wLLsmYac6QAcQ8kFynWFqTyrf1MKS8uvXj");

#[program]
pub mod escrow {
    use super::*;

    // create escrow
    pub fn create(
        ctx: Context<Create>,
        escrow_id: u64,
        referee: Pubkey,
        fee_recipient: Pubkey,
        fee_bps: u16,
        deposit_deadline: i64,
        settle_deadline: i64,
        mode: EscrowMode,
    ) -> Result<()> {
        instructions::create::handle_create(
            ctx,
            escrow_id,
            referee,
            fee_recipient,
            fee_bps,
            deposit_deadline,
            settle_deadline,
            mode,
        )
    }

    // deposit func
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handle_deposit(ctx, amount)
    }

    // lock escrow
    pub fn lock(ctx: Context<Lock>) -> Result<()> {
        instructions::lock::handle_lock(ctx)
    }

    // set payout
    pub fn set_payout(ctx: Context<SetPayout>, recipient: Pubkey, amount: u64) -> Result<()> {
        instructions::payout::handle_set_payout(ctx, recipient, amount)
    }

    // clear payout
    pub fn clear_payout(ctx: Context<ClearPayout>) -> Result<()> {
        instructions::payout::handle_clear_payout(ctx)
    }

    // settle
    pub fn settle(ctx: Context<Settle>) -> Result<()> {
        instructions::settle::handle_settle(ctx)
    }

    // claim
    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        instructions::claim::handle_claim(ctx)
    }

    // claim fee
    pub fn claim_fee(ctx: Context<ClaimFee>) -> Result<()> {
        instructions::fee::handle_claim_fee(ctx)
    }

    // refunds
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        instructions::refund::handle_refund(ctx)
    }
}
