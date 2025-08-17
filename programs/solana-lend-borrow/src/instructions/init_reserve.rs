use anchor_lang::prelude::*;
use anchor_spl::{
    token::{self, Mint, Token, TokenAccount, Transfer},
};

use crate::{
    state::{Reserve, LendingMarket, InterestRateConfig, ReserveLiquidity, ReserveCollateral, ReserveConfig},
    errors::ErrorCode,
    utils::seeds::{LENDING_MARKET_AUTH, RESERVE, LIQUIDITY_SUPPLY, COLLATERAL_MINT, COLLATERAL_SUPPLY},
};

/// Initialize a new reserve for a specific token
pub fn process_init_reserve(
    ctx: Context<InitReserve>,
    interest_rate_config: InterestRateConfig,
    loan_to_value_pct: u8,
    liquidation_threshold_pct: u8,
    liquidation_bonus_bps: u16,
    deposit_limit: u64,
    borrow_limit: u64,
) -> Result<()> {
    let clock = Clock::get()?;
    let reserve = &mut ctx.accounts.reserve;
    let lending_market = &ctx.accounts.lending_market;
    let token_mint = &ctx.accounts.token_mint;
    let liquidity_vault = &ctx.accounts.liquidity_supply_vault;
    let collateral_mint = &ctx.accounts.collateral_mint;
    let collateral_vault = &ctx.accounts.collateral_supply_vault;

    // Create the reserve liquidity configuration
    let reserve_liquidity = ReserveLiquidity {
        mint_pubkey: token_mint.key(),
        supply_vault: liquidity_vault.key(),
        available_amount: lending_market.min_initial_deposit,
        borrowed_amount_with_interest: 0,
        market_price: 1_000_000_000_000_000_000, // Default $1 price, will be updated by oracle
        mint_decimals: token_mint.decimals,
        cumulative_borrow_rate: 1_000_000_000_000_000_000, // 1.0 initial rate
    };

    // Create the reserve collateral configuration
    let reserve_collateral = ReserveCollateral {
        mint_pubkey: collateral_mint.key(),
        supply_vault: collateral_vault.key(),
        mint_total_supply: lending_market.min_initial_deposit,
    };

    // Create the reserve configuration
    let reserve_config = ReserveConfig {
        loan_to_value_pct,
        liquidation_threshold_pct,
        liquidation_bonus_bps,
        interest_rate_config,
        deposit_limit,
        borrow_limit,
    };

    // Initialize the reserve
    reserve.init(
        lending_market.key(),
        reserve_liquidity,
        reserve_collateral,
        reserve_config,
        clock.slot,
    );

    // Transfer initial liquidity from the market owner
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.initial_liquidity_source.to_account_info(),
            to: liquidity_vault.to_account_info(),
            authority: ctx.accounts.lending_market_owner.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, lending_market.min_initial_deposit)?;

    msg!(
        "Reserve initialized for token mint: {}, with initial liquidity: {}",
        token_mint.key(),
        lending_market.min_initial_deposit
    );

    Ok(())
}

#[derive(Accounts)]
pub struct InitReserve<'info> {
    /// The owner of the lending market (admin/governance)
    #[account(
        mut,
        constraint = lending_market_owner.key() == lending_market.owner @ ErrorCode::InvalidReserve
    )]
    pub lending_market_owner: Signer<'info>,

    /// The lending market this reserve belongs to
    pub lending_market: Account<'info, LendingMarket>,

    /// The lending market authority PDA
    /// CHECK: This is safe because we're deriving from seeds
    #[account(
        seeds = [LENDING_MARKET_AUTH],
        bump = lending_market.bump,
    )]
    pub lending_market_authority: UncheckedAccount<'info>,

    /// The reserve account to be initialized
    #[account(
        init,
        payer = lending_market_owner,
        space = Reserve::LEN,
        seeds = [RESERVE, lending_market.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub reserve: Account<'info, Reserve>,

    /// The token mint for this reserve (e.g., USDC, SOL, etc.)
    pub token_mint: Account<'info, Mint>,

    /// Vault that will hold the liquidity tokens
    #[account(
        init,
        payer = lending_market_owner,
        token::mint = token_mint,
        token::authority = lending_market_authority,
        seeds = [LIQUIDITY_SUPPLY, lending_market.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub liquidity_supply_vault: Account<'info, TokenAccount>,

    /// Collateral token mint (represents shares of the reserve)
    #[account(
        init,
        payer = lending_market_owner,
        mint::decimals = token_mint.decimals,
        mint::authority = lending_market_authority,
        seeds = [COLLATERAL_MINT, lending_market.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub collateral_mint: Account<'info, Mint>,

    /// Vault that will hold the collateral tokens
    #[account(
        init,
        payer = lending_market_owner,
        token::mint = collateral_mint,
        token::authority = lending_market_authority,
        seeds = [COLLATERAL_SUPPLY, lending_market.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub collateral_supply_vault: Account<'info, TokenAccount>,

    /// Source account for initial liquidity (owned by lending_market_owner)
    #[account(
        mut,
        token::mint = token_mint,
        token::authority = lending_market_owner,
    )]
    pub initial_liquidity_source: Account<'info, TokenAccount>,

    /// System program for account creation
    pub system_program: Program<'info, System>,

    /// Token program for token operations
    pub token_program: Program<'info, Token>,

    /// Rent sysvar
    pub rent: Sysvar<'info, Rent>,
} 