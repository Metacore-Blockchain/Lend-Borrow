use anchor_lang::prelude::*;

// Simplified fraction type for MVP (you can use a library like fixed-point-math)
pub type Fraction = u128; // Using u128 to represent fractional values with scaling

#[account]
pub struct Reserve {
    /// Version for upgrades
    pub version: u8,
    
    /// Last update slot for interest accrual
    pub last_update_slot: u64,
    
    /// The lending market this reserve belongs to
    pub lending_market: Pubkey,
    
    /// Liquidity information
    pub liquidity: ReserveLiquidity,
    
    /// Collateral information  
    pub collateral: ReserveCollateral,
    
    /// Reserve configuration
    pub config: ReserveConfig,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ReserveLiquidity {
    /// Token mint for this reserve
    pub mint_pubkey: Pubkey,
    
    /// Vault where liquidity tokens are stored
    pub supply_vault: Pubkey,
    
    /// Available liquidity amount
    pub available_amount: u64,
    
    /// Total borrowed amount (with accumulated interest)
    pub borrowed_amount_with_interest: Fraction,
    
    /// Current market price (scaled by 10^18)
    pub market_price: Fraction,
    
    /// Token decimals
    pub mint_decimals: u8,
    
    /// Cumulative borrow rate for interest calculations
    pub cumulative_borrow_rate: Fraction,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ReserveCollateral {
    /// Collateral token mint
    pub mint_pubkey: Pubkey,
    
    /// Vault where collateral tokens are stored
    pub supply_vault: Pubkey,
    
    /// Total supply of collateral tokens
    pub mint_total_supply: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct ReserveConfig {
    /// Loan-to-value ratio (percentage, e.g., 80 for 80%)
    pub loan_to_value_pct: u8,
    
    /// Liquidation threshold (percentage, e.g., 85 for 85%)
    pub liquidation_threshold_pct: u8,
    
    /// Liquidation bonus (basis points, e.g., 500 for 5%)
    pub liquidation_bonus_bps: u16,
    
    /// Interest rate model parameters
    pub interest_rate_config: InterestRateConfig,
    
    /// Maximum deposit limit
    pub deposit_limit: u64,
    
    /// Maximum borrow limit
    pub borrow_limit: u64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct InterestRateConfig {
    /// Base borrow rate (annual percentage, scaled by 10^18)
    pub base_rate: Fraction,
    
    /// Optimal utilization rate (percentage, scaled by 10^18)
    pub optimal_utilization_rate: Fraction,
    
    /// Slope before optimal utilization
    pub slope_1: Fraction,
    
    /// Slope after optimal utilization  
    pub slope_2: Fraction,
}

impl Reserve {
    pub const LEN: usize = 8 + // discriminator
        1 + // version
        8 + // last_update_slot
        32 + // lending_market
        std::mem::size_of::<ReserveLiquidity>() +
        std::mem::size_of::<ReserveCollateral>() +
        std::mem::size_of::<ReserveConfig>();
    
    /// Initialize a new reserve
    pub fn init(
        &mut self,
        lending_market: Pubkey,
        liquidity: ReserveLiquidity,
        collateral: ReserveCollateral,
        config: ReserveConfig,
        current_slot: u64,
    ) {
        self.version = 1;
        self.last_update_slot = current_slot;
        self.lending_market = lending_market;
        self.liquidity = liquidity;
        self.collateral = collateral;
        self.config = config;
    }
    
    /// Calculate current utilization rate
    pub fn utilization_rate(&self) -> Result<Fraction> {
        let total_supply = self.total_supply();
        if total_supply == 0 {
            return Ok(0);
        }
        
        let utilization = (self.liquidity.borrowed_amount_with_interest * 1_000_000_000_000_000_000) / total_supply;
        Ok(utilization)
    }
    
    /// Calculate total supply (available + borrowed)
    pub fn total_supply(&self) -> Fraction {
        self.liquidity.available_amount as Fraction + self.liquidity.borrowed_amount_with_interest
    }
    
    /// Calculate current borrow rate based on utilization
    pub fn current_borrow_rate(&self) -> Result<Fraction> {
        let utilization = self.utilization_rate()?;
        let config = &self.config.interest_rate_config;
        
        if utilization <= config.optimal_utilization_rate {
            // Before optimal utilization: base_rate + (utilization * slope_1 / optimal_utilization)
            let rate = config.base_rate + 
                (utilization * config.slope_1) / config.optimal_utilization_rate;
            Ok(rate)
        } else {
            // After optimal utilization: base_rate + slope_1 + ((utilization - optimal) * slope_2 / (1 - optimal))
            let excess_utilization = utilization - config.optimal_utilization_rate;
            let max_excess = 1_000_000_000_000_000_000 - config.optimal_utilization_rate; // 100% - optimal
            
            let rate = config.base_rate + config.slope_1 + 
                (excess_utilization * config.slope_2) / max_excess;
            Ok(rate)
        }
    }
    
    /// Calculate collateral exchange rate (collateral tokens per liquidity token)
    pub fn collateral_exchange_rate(&self) -> Result<Fraction> {
        if self.collateral.mint_total_supply == 0 {
            return Ok(1_000_000_000_000_000_000); // 1:1 initial rate
        }
        
        let total_liquidity = self.total_supply();
        let rate = (self.collateral.mint_total_supply as Fraction * 1_000_000_000_000_000_000) / total_liquidity;
        Ok(rate)
    }
    
    /// Convert liquidity amount to collateral amount
    pub fn liquidity_to_collateral(&self, liquidity_amount: u64) -> Result<u64> {
        let exchange_rate = self.collateral_exchange_rate()?;
        let collateral_amount = (liquidity_amount as Fraction * exchange_rate) / 1_000_000_000_000_000_000;
        Ok(collateral_amount as u64)
    }
    
    /// Convert collateral amount to liquidity amount
    pub fn collateral_to_liquidity(&self, collateral_amount: u64) -> Result<u64> {
        let exchange_rate = self.collateral_exchange_rate()?;
        let liquidity_amount = (collateral_amount as Fraction * 1_000_000_000_000_000_000) / exchange_rate;
        Ok(liquidity_amount as u64)
    }
    
    /// Check if position is liquidatable
    pub fn is_liquidatable(&self, collateral_value: Fraction, borrowed_value: Fraction) -> bool {
        if borrowed_value == 0 {
            return false;
        }
        
        let liquidation_threshold = self.config.liquidation_threshold_pct as Fraction * 10_000_000_000_000_000; // Convert to fraction
        let health_factor = (collateral_value * liquidation_threshold) / (borrowed_value * 1_000_000_000_000_000_000);
        
        health_factor < 1_000_000_000_000_000_000 // Less than 1.0
    }
    
    /// Accrue interest on borrowed amounts
    pub fn accrue_interest(&mut self, current_slot: u64) -> Result<()> {
        let slots_elapsed = current_slot - self.last_update_slot;
        if slots_elapsed == 0 {
            return Ok(());
        }
        
        let current_borrow_rate = self.current_borrow_rate()?;
        
        // Simple interest calculation for MVP (compound interest would be more complex)
        // Rate is annual, so we need to convert to per-slot rate
        let slots_per_year = 365 * 24 * 60 * 60 * 2; // Assuming 2 slots per second
        let slot_rate = current_borrow_rate / (slots_per_year as Fraction);
        let interest_factor = 1_000_000_000_000_000_000 + (slot_rate * slots_elapsed as Fraction) / 1_000_000_000_000_000_000;
        
        // Update borrowed amount with accrued interest
        self.liquidity.borrowed_amount_with_interest = 
            (self.liquidity.borrowed_amount_with_interest * interest_factor) / 1_000_000_000_000_000_000;
        
        // Update cumulative borrow rate
        self.liquidity.cumulative_borrow_rate = 
            (self.liquidity.cumulative_borrow_rate * interest_factor) / 1_000_000_000_000_000_000;
        
        self.last_update_slot = current_slot;
        
        Ok(())
    }
}

impl Default for Reserve {
    fn default() -> Self {
        Self {
            version: 1,
            last_update_slot: 0,
            lending_market: Pubkey::default(),
            liquidity: ReserveLiquidity::default(),
            collateral: ReserveCollateral::default(),
            config: ReserveConfig::default(),
        }
    }
}

impl Default for ReserveLiquidity {
    fn default() -> Self {
        Self {
            mint_pubkey: Pubkey::default(),
            supply_vault: Pubkey::default(),
            available_amount: 0,
            borrowed_amount_with_interest: 0,
            market_price: 1_000_000_000_000_000_000, // $1 default
            mint_decimals: 6,
            cumulative_borrow_rate: 1_000_000_000_000_000_000, // 1.0 initial
        }
    }
}

impl Default for ReserveCollateral {
    fn default() -> Self {
        Self {
            mint_pubkey: Pubkey::default(),
            supply_vault: Pubkey::default(),
            mint_total_supply: 0,
        }
    }
}

impl Default for ReserveConfig {
    fn default() -> Self {
        Self {
            loan_to_value_pct: 80,
            liquidation_threshold_pct: 85,
            liquidation_bonus_bps: 500, // 5%
            interest_rate_config: InterestRateConfig::default(),
            deposit_limit: u64::MAX,
            borrow_limit: u64::MAX,
        }
    }
}

impl Default for InterestRateConfig {
    fn default() -> Self {
        Self {
            base_rate: 20_000_000_000_000_000,        // 2% base rate
            optimal_utilization_rate: 800_000_000_000_000_000, // 80% optimal utilization
            slope_1: 40_000_000_000_000_000,          // 4% slope before optimal
            slope_2: 600_000_000_000_000_000,         // 60% slope after optimal
        }
    }
}
