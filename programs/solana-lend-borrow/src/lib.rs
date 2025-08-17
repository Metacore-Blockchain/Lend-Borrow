use anchor_lang::prelude::*;

declare_id!("HpF45SPGDFq5soLH6Pq2Mj7Rwr12CibemrT1G6uWJu3V");

pub mod instructions;
pub mod state;
pub mod utils;
pub mod errors;

pub use instructions::*;
pub use state::*;

#[program]
pub mod solana_lend_borrow {
    use super::*;

    /// Initialize a new lending market
    pub fn initialize_lending_market(
        ctx: Context<InitializeLendingMarket>,
        quote_currency: [u8; 32],
        min_initial_deposit: u64,
        global_borrow_cap_usd: u64,
        global_ltv_pct: u8,
        global_liquidation_threshold_pct: u8,
        liquidation_close_factor_pct: u8,
        liquidation_bonus_bps: u16,
        oracle_program_id: Pubkey,
    ) -> Result<()> {
        instructions::init_lending_market::process(
            ctx,
            quote_currency,
            min_initial_deposit,
            global_borrow_cap_usd,
            global_ltv_pct,
            global_liquidation_threshold_pct,
            liquidation_close_factor_pct,
            liquidation_bonus_bps,
            oracle_program_id,
        )
    }

    /// Initialize a new reserve for a specific token
    pub fn init_reserve(
        ctx: Context<InitReserve>,
        interest_rate_config: InterestRateConfig,
        loan_to_value_pct: u8,
        liquidation_threshold_pct: u8,
        liquidation_bonus_bps: u16,
        deposit_limit: u64,
        borrow_limit: u64,
    ) -> Result<()> {
        instructions::init_reserve::process_init_reserve(
            ctx,
            interest_rate_config,
            loan_to_value_pct,
            liquidation_threshold_pct,
            liquidation_bonus_bps,
            deposit_limit,
            borrow_limit,
        )
    }

    /// Initialize a new obligation for a user
    pub fn init_obligation(ctx: Context<InitObligation>) -> Result<()> {
        instructions::init_obligation::process_init_obligation(ctx)
    }

    /// Deposit liquidity tokens into a reserve
    pub fn deposit_reserve(
        ctx: Context<DepositReserve>,
        liquidity_amount: u64,
    ) -> Result<()> {
        instructions::deposit_reserve::process_deposit_reserve(ctx, liquidity_amount)
    }

    /// Deposit collateral tokens into an obligation
    pub fn deposit_collateral(
        ctx: Context<DepositCollateral>,
        collateral_amount: u64,
    ) -> Result<()> {
        instructions::deposit_collateral::process_deposit_collateral(ctx, collateral_amount)
    }

    /// Pause the lending market
    pub fn pause_market(ctx: Context<PauseMarket>) -> Result<()> {
        instructions::pause_market::process_pause_market(ctx)
    }

    /// Unpause the lending market
    pub fn unpause_market(ctx: Context<UnpauseMarket>) -> Result<()> {
        instructions::pause_market::process_unpause_market(ctx)
    }
}
