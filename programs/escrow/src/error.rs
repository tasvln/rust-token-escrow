use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Fee exceeds the maximum allowed")]
    FeeTooHigh,
    #[msg(
        "Arithmetic overflow - Number outside the range that a fixed-size data type or register"
    )]
    Overflow,
}
