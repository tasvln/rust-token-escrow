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
    #[msg("The deposit window has closed")]
    DepositWindowClosed,
    #[msg("The settle window has closed")]
    SettleWindowClosed,
}
