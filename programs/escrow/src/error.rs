use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Fee exceeds the maximum allowed")]
    FeeTooHigh,
    #[msg(
        "Arithmetic overflow - Number outside the range that a fixed-size data type or register"
    )]
    Overflow,
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
    #[msg("Escrow is not open")]
    NotOpen,
    #[msg("Signer is not the referee")]
    NotReferee,
}
