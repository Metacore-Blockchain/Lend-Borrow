use anchor_lang::prelude::*;
use crate::errors::ErrorCode;

/// An obligation represents a user's position in the lending market
/// It tracks both their collateral deposits and debt borrows
#[account]
#[derive(Debug)]
pub struct Obligation {
    /// Version for future upgrades
    pub version: u64,
    
    /// Last update slot for staleness checks
    pub last_update_slot: u64,
    
    /// The lending market this obligation belongs to
    pub lending_market: Pubkey,
    
    /// Owner of this obligation
    pub owner: Pubkey,
    
    /// Collateral deposits (max 8 different tokens)
    pub deposits: [ObligationCollateral; 8],
    
    /// Current deposited value in USD (scaled by 10^18)
    pub deposited_value: u128,
    
    /// Borrow positions (max 5 different tokens)
    pub borrows: [ObligationLiquidity; 5],
    
    /// Current borrowed value (scaled by 10^18)
    pub borrowed_value: u128,
    
    /// Current allowed borrow value based on LTV (scaled by 10^18)
    pub allowed_borrow_value: u128,
    
    /// Value at which liquidation is triggered (scaled by 10^18)
    pub unhealthy_borrow_value: u128,
    
    /// Padding for future use
    pub padding: [u64; 32],
}

impl Obligation {
    pub const LEN: usize = 8 + 32 + 32 + (8 * 96) + 16 + (5 * 96) + 16 + 16 + 16 + (32 * 8);
    
    /// Initialize a new obligation
    pub fn init(&mut self, lending_market: Pubkey, owner: Pubkey, slot: u64) {
        self.version = 1;
        self.last_update_slot = slot;
        self.lending_market = lending_market;
        self.owner = owner;
        self.deposits = [ObligationCollateral::default(); 8];
        self.borrows = [ObligationLiquidity::default(); 5];
        self.deposited_value = 0;
        self.borrowed_value = 0;
        self.allowed_borrow_value = 0;
        self.unhealthy_borrow_value = 0;
        self.padding = [0; 32];
    }
    
    /// Update the last update slot to mark as stale
    pub fn mark_stale(&mut self) {
        // Will be refreshed when obligation is updated
    }
    
    /// Check if obligation is stale and needs refresh
    pub fn is_stale(&self, current_slot: u64) -> bool {
        current_slot > self.last_update_slot
    }
    
    /// Get current loan-to-value ratio (in basis points, e.g., 5000 = 50%)
    pub fn loan_to_value(&self) -> u64 {
        if self.deposited_value == 0 {
            return 0;
        }
        ((self.borrowed_value * 10000) / self.deposited_value) as u64
    }
    
    /// Check if obligation is healthy (not liquidatable)
    pub fn is_healthy(&self) -> bool {
        self.borrowed_value <= self.unhealthy_borrow_value
    }
    
    /// Find or add a collateral deposit for a reserve
    pub fn find_or_add_collateral(&mut self, reserve_pubkey: Pubkey) -> Result<&mut ObligationCollateral> {
        // First try to find existing
        for (i, deposit) in self.deposits.iter().enumerate() {
            if deposit.deposit_reserve == reserve_pubkey {
                return Ok(&mut self.deposits[i]);
            }
        }
        
        // Find empty slot
        for (i, deposit) in self.deposits.iter().enumerate() {
            if deposit.deposit_reserve == Pubkey::default() {
                self.deposits[i].deposit_reserve = reserve_pubkey;
                return Ok(&mut self.deposits[i]);
            }
        }
        
        err!(ErrorCode::ObligationCollateralFull)
    }
    
    /// Find or add a liquidity borrow for a reserve
    pub fn find_or_add_liquidity(&mut self, reserve_pubkey: Pubkey) -> Result<&mut ObligationLiquidity> {
        // First try to find existing
        for (i, borrow) in self.borrows.iter().enumerate() {
            if borrow.borrow_reserve == reserve_pubkey {
                return Ok(&mut self.borrows[i]);
            }
        }
        
        // Find empty slot
        for (i, borrow) in self.borrows.iter().enumerate() {
            if borrow.borrow_reserve == Pubkey::default() {
                self.borrows[i].borrow_reserve = reserve_pubkey;
                self.borrows[i].cumulative_borrow_rate = 1_000_000_000_000_000_000; // 1.0 initial rate
                return Ok(&mut self.borrows[i]);
            }
        }
        
        err!(ErrorCode::ObligationLiquidityFull)
    }
    
    /// Get active deposits iterator
    pub fn active_deposits(&self) -> impl Iterator<Item = &ObligationCollateral> {
        self.deposits.iter().filter(|d| d.deposit_reserve != Pubkey::default())
    }
    
    /// Get active borrows iterator
    pub fn active_borrows(&self) -> impl Iterator<Item = &ObligationLiquidity> {
        self.borrows.iter().filter(|b| b.borrow_reserve != Pubkey::default())
    }
    
    /// Check if obligation has deposits
    pub fn has_deposits(&self) -> bool {
        self.active_deposits().count() > 0
    }
    
    /// Check if obligation has borrows
    pub fn has_borrows(&self) -> bool {
        self.active_borrows().count() > 0
    }
    
    /// Get remaining borrow capacity
    pub fn remaining_borrow_value(&self) -> u128 {
        self.allowed_borrow_value.saturating_sub(self.borrowed_value)
    }
}

/// Represents a collateral deposit in an obligation
#[derive(Copy, Clone, Debug, AnchorSerialize, AnchorDeserialize)]
pub struct ObligationCollateral {
    /// Reserve where the collateral is deposited
    pub deposit_reserve: Pubkey,
    
    /// Amount of collateral deposited (in collateral tokens)
    pub deposited_amount: u64,
    
    /// Market value of the deposit in USD (scaled by 10^18)
    pub market_value: u128,
    
    /// Padding for future use
    pub padding: [u64; 8],
}

impl Default for ObligationCollateral {
    fn default() -> Self {
        Self {
            deposit_reserve: Pubkey::default(),
            deposited_amount: 0,
            market_value: 0,
            padding: [0; 8],
        }
    }
}

impl ObligationCollateral {
    /// Create a new collateral deposit
    pub fn new(deposit_reserve: Pubkey) -> Self {
        Self {
            deposit_reserve,
            deposited_amount: 0,
            market_value: 0,
            padding: [0; 8],
        }
    }
    
    /// Add collateral to this deposit
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        self.deposited_amount = self.deposited_amount
            .checked_add(amount)
            .ok_or(ErrorCode::MathOverflow)?;
        Ok(())
    }
    
    /// Remove collateral from this deposit
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        self.deposited_amount = self.deposited_amount
            .checked_sub(amount)
            .ok_or(ErrorCode::MathOverflow)?;
        Ok(())
    }
    
    /// Check if this collateral deposit is active
    pub fn is_active(&self) -> bool {
        self.deposit_reserve != Pubkey::default()
    }
}

/// Represents a liquidity borrow in an obligation
#[derive(Copy, Clone, Debug, AnchorSerialize, AnchorDeserialize)]
pub struct ObligationLiquidity {
    /// Reserve from which liquidity is borrowed
    pub borrow_reserve: Pubkey,
    
    /// Amount borrowed with interest (scaled by 10^18)
    pub borrowed_amount_with_interest: u128,
    
    /// Cumulative borrow rate when the loan was taken/last updated
    pub cumulative_borrow_rate: u128,
    
    /// Market value of the borrowed amount in USD (scaled by 10^18)
    pub market_value: u128,
    
    /// Padding for future use
    pub padding: [u64; 6],
}

impl Default for ObligationLiquidity {
    fn default() -> Self {
        Self {
            borrow_reserve: Pubkey::default(),
            borrowed_amount_with_interest: 0,
            cumulative_borrow_rate: 0,
            market_value: 0,
            padding: [0; 6],
        }
    }
}

impl ObligationLiquidity {
    /// Create a new liquidity borrow
    pub fn new(borrow_reserve: Pubkey, cumulative_borrow_rate: u128) -> Self {
        Self {
            borrow_reserve,
            borrowed_amount_with_interest: 0,
            cumulative_borrow_rate,
            market_value: 0,
            padding: [0; 6],
        }
    }
    
    /// Get the current borrowed amount (principal + interest)
    pub fn borrowed_amount(&self) -> u128 {
        self.borrowed_amount_with_interest
    }
    
    /// Borrow more liquidity
    pub fn borrow(&mut self, amount: u128) -> Result<()> {
        self.borrowed_amount_with_interest = self.borrowed_amount_with_interest
            .checked_add(amount)
            .ok_or(ErrorCode::MathOverflow)?;
        Ok(())
    }
    
    /// Repay borrowed liquidity
    pub fn repay(&mut self, amount: u128) -> Result<()> {
        self.borrowed_amount_with_interest = self.borrowed_amount_with_interest
            .checked_sub(amount)
            .ok_or(ErrorCode::MathOverflow)?;
        Ok(())
    }
    
    /// Accrue interest based on current cumulative borrow rate
    pub fn accrue_interest(&mut self, new_cumulative_borrow_rate: u128) -> Result<()> {
        if new_cumulative_borrow_rate > self.cumulative_borrow_rate && self.borrowed_amount_with_interest > 0 {
            // Calculate new borrowed amount with accrued interest
            let interest_multiplier = (new_cumulative_borrow_rate * 1_000_000_000_000_000_000) / self.cumulative_borrow_rate;
            self.borrowed_amount_with_interest = (self.borrowed_amount_with_interest * interest_multiplier) / 1_000_000_000_000_000_000;
            self.cumulative_borrow_rate = new_cumulative_borrow_rate;
        }
        Ok(())
    }
    
    /// Check if this liquidity borrow is active
    pub fn is_active(&self) -> bool {
        self.borrow_reserve != Pubkey::default()
    }
} 