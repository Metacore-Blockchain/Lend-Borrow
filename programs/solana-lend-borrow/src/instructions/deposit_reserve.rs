use anchor_lang::prelude::*;
use anchor_spl::{
    token::{self, Mint, Token, TokenAccount, Transfer, MintTo},
};
use crate::{
    state::{Reserve, LendingMarket},
    errors::ErrorCode,
    utils::seeds::LENDING_MARKET_AUTH,
};

/// Deposit liquidity tokens into a reserve and receive collateral tokens
pub fn process_deposit_reserve(
    ctx: Context<DepositReserve>,
    liquidity_amount: u64,
) -> Result<()> {
    if liquidity_amount == 0 {
        return err!(ErrorCode::InvalidAmount);
    }

    let clock = Clock::get()?;
    let reserve = &mut ctx.accounts.reserve;
    let lending_market = &ctx.accounts.lending_market;

    // Accrue interest before any operations
    reserve.accrue_interest(clock.slot)?;

    // Check deposit limit
    let total_supply_after_deposit = reserve.total_supply() + liquidity_amount as u128;
    if total_supply_after_deposit > reserve.config.deposit_limit as u128 {
        return err!(ErrorCode::DepositLimitExceeded);
    }

    // Calculate how many collateral tokens to mint
    let collateral_amount = if reserve.collateral.mint_total_supply == 0 {
        // First deposit - 1:1 ratio
        liquidity_amount
    } else {
        reserve.liquidity_to_collateral(liquidity_amount)?
    };

    msg!(
        "Depositing {} liquidity tokens, minting {} collateral tokens",
        liquidity_amount,
        collateral_amount
    );

    // Transfer liquidity tokens from user to reserve vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.user_liquidity_account.to_account_info(),
            to: ctx.accounts.reserve_liquidity_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, liquidity_amount)?;

    // Mint collateral tokens to user
    let authority_bump = &[lending_market.bump];
    let authority_seeds = &[
        LENDING_MARKET_AUTH,
        authority_bump,
    ];
    let signer_seeds = &[&authority_seeds[..]];

    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint: ctx.accounts.reserve_collateral_mint.to_account_info(),
            to: ctx.accounts.user_collateral_account.to_account_info(),
            authority: ctx.accounts.lending_market_authority.to_account_info(),
        },
        signer_seeds,
    );
    token::mint_to(mint_ctx, collateral_amount)?;

    // Update reserve state
    reserve.liquidity.available_amount = reserve.liquidity.available_amount
        .checked_add(liquidity_amount)
        .ok_or(ErrorCode::MathOverflow)?;
    
    reserve.collateral.mint_total_supply = reserve.collateral.mint_total_supply
        .checked_add(collateral_amount)
        .ok_or(ErrorCode::MathOverflow)?;

    reserve.last_update_slot = clock.slot;

    msg!(
        "Deposit successful - Reserve liquidity: {}, Collateral supply: {}",
        reserve.liquidity.available_amount,
        reserve.collateral.mint_total_supply
    );

    Ok(())
}

#[derive(Accounts)]
pub struct DepositReserve<'info> {
    /// The user making the deposit
    #[account(mut)]
    pub user: Signer<'info>,

    /// The lending market
    #[account(
        constraint = !lending_market.is_paused() @ ErrorCode::InvalidReserve
    )]
    pub lending_market: Account<'info, LendingMarket>,

    /// The lending market authority PDA
    /// CHECK: This is safe because we derive it from seeds
    #[account(
        seeds = [LENDING_MARKET_AUTH],
        bump = lending_market.bump
    )]
    pub lending_market_authority: UncheckedAccount<'info>,

    /// The reserve to deposit into
    #[account(
        mut,
        constraint = reserve.lending_market == lending_market.key() @ ErrorCode::InvalidReserve
    )]
    pub reserve: Account<'info, Reserve>,

    /// The reserve's liquidity vault
    #[account(
        mut,
        address = reserve.liquidity.supply_vault,
        token::mint = reserve_liquidity_mint,
        token::authority = lending_market_authority,
    )]
    pub reserve_liquidity_vault: Account<'info, TokenAccount>,

    /// The reserve's collateral mint
    #[account(
        mut,
        address = reserve.collateral.mint_pubkey,
        mint::authority = lending_market_authority,
    )]
    pub reserve_collateral_mint: Account<'info, Mint>,

    /// The reserve's liquidity mint
    #[account(
        address = reserve.liquidity.mint_pubkey
    )]
    pub reserve_liquidity_mint: Account<'info, Mint>,

    /// User's source liquidity token account
    #[account(
        mut,
        token::mint = reserve_liquidity_mint,
        token::authority = user,
    )]
    pub user_liquidity_account: Account<'info, TokenAccount>,

    /// User's destination collateral token account
    #[account(
        mut,
        token::mint = reserve_collateral_mint,
    )]
    pub user_collateral_account: Account<'info, TokenAccount>,

    /// Token program
    pub token_program: Program<'info, Token>,
} 

