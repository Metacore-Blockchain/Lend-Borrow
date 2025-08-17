use anchor_lang::prelude::*;

use crate::state::lending_market::LendingMarket;
use crate::utils::seeds::{LENDING_MARKET, LENDING_MARKET_AUTH};

/// Initialize a new lending market with basic parameters
pub fn process(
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
    let lending_market = &mut ctx.accounts.lending_market;

    // Initialize the lending market with provided parameters
    lending_market.initialize(
        ctx.accounts.authority.key(),
        quote_currency,
        ctx.bumps.lending_market_authority,
        min_initial_deposit,
        global_borrow_cap_usd,
        global_ltv_pct,
        global_liquidation_threshold_pct,
        liquidation_close_factor_pct,
        liquidation_bonus_bps,
        oracle_program_id,
    );

    msg!(
        "Lending market initialized with owner: {}, quote currency: {}, global LTV: {}%",
        ctx.accounts.authority.key(),
        String::from_utf8_lossy(&quote_currency).trim_end_matches('\0'),
        global_ltv_pct
    );

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeLendingMarket<'info> {
    /// The authority (admin/governance) that can manage this lending market
    #[account(mut)]
    pub authority: Signer<'info>,

    /// The lending market account - will be created as a PDA
    #[account(
        init,
        payer = authority,
        space = LendingMarket::LEN,
        seeds = [LENDING_MARKET],
        bump
    )]
    pub lending_market: Account<'info, LendingMarket>,

    /// The PDA authority for the lending market - derived from seeds
    /// CHECK: This is safe because we're just deriving the PDA address
    #[account(
        seeds = [LENDING_MARKET_AUTH],
        bump
    )]
    pub lending_market_authority: UncheckedAccount<'info>,

    /// System program for account creation
    pub system_program: Program<'info, System>,
}
