use anchor_lang::prelude::*;

#[constant]
pub const ESCROW_SEED: &[u8] = b"escrow";

#[constant]
pub const VAULT_SEED: &[u8] = b"vault";

#[constant]
pub const DEPOSIT_SEED: &[u8] = b"deposit";

#[constant]
pub const PAYOUT_SEED: &[u8] = b"payout";

#[constant]
pub const MAX_FEE_BPS: u16 = 1_000; // 10%

// 90 days from create to settle_deadline
#[constant]
pub const MAX_DURATION_SECS: i64 = 90 * 24 * 60 * 60;
