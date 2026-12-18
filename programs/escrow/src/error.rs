use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("ERROR: Fee exceeds the maximum allowed")]
    FeeTooHigh,
    #[msg(
        "ERROR: Arithmetic overflow - Number outside the range that a fixed-size data type or register"
    )]
    Overflow,
    #[msg("ERROR: Amount must be greater than zero")]
    ZeroAmount,
    #[msg("ERROR: Escrow is not open")]
    NotOpen,
    #[msg("ERROR: Signer is not the referee")]
    NotReferee,
    #[msg("ERROR: Deposit deadline must be in the future")]
    DeadlineNotInFuture,
    #[msg("ERROR: Settle deadline must be after the deposit deadline")]
    DeadlinesOutOfOrder,
    #[msg("ERROR: Settle deadline is further away than the maximum allowed")]
    DeadlineTooFar,
    #[msg("ERROR: The deposit window has closed")]
    DepositWindowClosed,
    #[msg("ERROR: The settle window has closed")]
    SettleWindowClosed,
    #[msg("ERROR: Escrow must be locked first")]
    NotLocked,
    #[msg("ERROR: Payouts would exceed the pool minus the fee")]
    PayoutsExceedPool,
    #[msg("ERROR: Every token must be allocated before settling")]
    PayoutsIncomplete,
    #[msg("ERROR: Escrow has not been settled yet")]
    NotSettled,
    #[msg("ERROR: The fee has already been claimed")]
    FeeAlreadyClaimed,
    #[msg("ERROR: Refunds are not open yet")]
    RefundsNotOpen,
    #[msg("ERROR: Escrow is already settled")]
    AlreadySettled,
}
