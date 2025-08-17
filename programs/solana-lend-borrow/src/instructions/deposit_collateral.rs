use anchor_lang::prelude::*;
use anchor_spl::{
    token::{self, Token, TokenAccount, Transfer, Mint},
};
use crate::{
    state::{Reserve, LendingMarket, Obligation},
    errors::ErrorCode,
};

/// Deposit collateral tokens into an obligation to enable borrowing
pub fn process_deposit_collateral(
    ctx: Context<DepositCollateral>,
    collateral_amount: u64,
) -> Result<()> {
    if collateral_amount == 0 {
        return err!(ErrorCode::InvalidAmount);
    }

    let clock = Clock::get()?;
    
    // Store the reserve key before creating mutable references
    let reserve_key = ctx.accounts.reserve.key();
    
    let reserve = &mut ctx.accounts.reserve;
    let obligation = &mut ctx.accounts.obligation;

    // Accrue interest on the reserve before any operations
    reserve.accrue_interest(clock.slot)?;

    // Validate that the obligation belongs to the user
    if obligation.owner != ctx.accounts.user.key() {
        return err!(ErrorCode::InvalidObligation);
    }

    // Find or add collateral deposit for this reserve
    let obligation_collateral = obligation.find_or_add_collateral(reserve_key)?;

    msg!(
        "Depositing {} collateral tokens for reserve {}",
        collateral_amount,
        reserve_key
    );

    // Transfer collateral tokens from user to reserve collateral vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_collateral_account.to_account_info(),
            to: ctx.accounts.reserve_collateral_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, collateral_amount)?;

    // Update obligation collateral
    obligation_collateral.deposit(collateral_amount)?;

    // Calculate market value of deposited collateral
    let collateral_liquidity_amount = reserve.collateral_to_liquidity(collateral_amount)?;
    let market_value = (collateral_liquidity_amount as u128 * reserve.liquidity.market_price) / 1_000_000_000_000_000_000;
    obligation_collateral.market_value = obligation_collateral.market_value
        .checked_add(market_value)
        .ok_or(ErrorCode::MathOverflow)?;

    // Update obligation totals
    obligation.deposited_value = obligation.deposited_value
        .checked_add(market_value)
        .ok_or(ErrorCode::MathOverflow)?;

    // Calculate allowed borrow value based on LTV
    let ltv_value = (market_value * reserve.config.loan_to_value_pct as u128) / 100;
    obligation.allowed_borrow_value = obligation.allowed_borrow_value
        .checked_add(ltv_value)
        .ok_or(ErrorCode::MathOverflow)?;

    // Calculate unhealthy borrow value based on liquidation threshold
    let liquidation_value = (market_value * reserve.config.liquidation_threshold_pct as u128) / 100;
    obligation.unhealthy_borrow_value = obligation.unhealthy_borrow_value
        .checked_add(liquidation_value)
        .ok_or(ErrorCode::MathOverflow)?;

    // Update last update slot
    obligation.last_update_slot = clock.slot;

    msg!(
        "Collateral deposit successful - Deposited: {} tokens, Market value: {} USD, Borrow capacity: {} USD",
        collateral_amount,
        market_value,
        ltv_value
    );

    Ok(())
}

#[derive(Accounts)]
pub struct DepositCollateral<'info> {
    /// The user depositing collateral
    #[account(mut)]
    pub user: Signer<'info>,

    /// The lending market
    #[account(
        constraint = !lending_market.is_paused() @ ErrorCode::InvalidReserve
    )]
    pub lending_market: Account<'info, LendingMarket>,

    /// The reserve for the collateral token
    #[account(
        mut,
        constraint = reserve.lending_market == lending_market.key() @ ErrorCode::InvalidReserve
    )]
    pub reserve: Account<'info, Reserve>,

    /// The user's obligation account
    #[account(
        mut,
        constraint = obligation.lending_market == lending_market.key() @ ErrorCode::InvalidObligation,
        constraint = obligation.owner == user.key() @ ErrorCode::InvalidObligation,
    )]
    pub obligation: Account<'info, Obligation>,

    /// The reserve's collateral vault where tokens will be stored
    #[account(
        mut,
        address = reserve.collateral.supply_vault,
        token::mint = reserve_collateral_mint,
    )]
    pub reserve_collateral_vault: Account<'info, TokenAccount>,

    /// The reserve's collateral mint
    #[account(
        address = reserve.collateral.mint_pubkey
    )]
    pub reserve_collateral_mint: Account<'info, Mint>,

    /// User's source collateral token account
    #[account(
        mut,
        token::mint = reserve_collateral_mint,
        token::authority = user,
    )]
    pub user_collateral_account: Account<'info, TokenAccount>,

    /// Token program
    pub token_program: Program<'info, Token>,
} 