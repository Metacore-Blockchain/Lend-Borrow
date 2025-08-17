use anchor_lang::prelude::*;

/// Error codes for the lending protocol
#[error_code]
pub enum ErrorCode {
    #[msg("Math operation overflow")]
    MathOverflow,
    
    // Obligation errors
    #[msg("Obligation collateral slots are full")]
    ObligationCollateralFull,
    #[msg("Obligation liquidity slots are full")]
    ObligationLiquidityFull,
    #[msg("Obligation is not healthy enough for this operation")]
    ObligationNotHealthy,
    #[msg("Obligation deposits are empty")]
    ObligationDepositsEmpty,
    #[msg("Obligation borrows are empty")]
    ObligationBorrowsEmpty,
    #[msg("Obligation is stale and needs refresh")]
    ObligationStale,
    #[msg("Invalid obligation")]
    InvalidObligation,
    
    // Reserve errors
    #[msg("Reserve is stale and needs refresh")]
    ReserveStale,
    #[msg("Invalid reserve")]
    InvalidReserve,
    
    // Amount errors
    #[msg("Invalid amount provided")]
    InvalidAmount,
    #[msg("Insufficient collateral")]
    InsufficientCollateral,
    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
    
    // Limit errors
    #[msg("Borrow limit exceeded")]
    BorrowLimitExceeded,
    #[msg("Deposit limit exceeded")]
    DepositLimitExceeded,

    #[msg("Invalid borrow rate curve point")]
    InvalidBorrowRateCurvePoint,
    #[msg("Invalid utilization rate")]
    InvalidUtilizationRate,
} 