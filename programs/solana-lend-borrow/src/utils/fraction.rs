use crate::errors::ErrorCode;
use fixed::traits::{FromFixed, ToFixed};
// Fixed-point number with 68 integer bits and 60 fractional bits
pub use fixed::types::U68F60 as Fraction;
pub use fixed_macro::types::U68F60 as fraction;

// Big integer types for overflow-safe calculations
mod uint_types {
    use uint::construct_uint;
    construct_uint! {
        pub struct U256(4); // 256-bit unsigned integer
    }
    construct_uint! {
        pub struct U128(2); // 128-bit unsigned integer
    }
}

pub use uint_types::{U128, U256};

// Additional methods for Fraction calculations
pub trait FractionExtra {
    // Convert to percentage (0.5 -> 50)
    fn to_percent<Dst: FromFixed>(&self) -> Option<Dst>;
    // Convert to basis points (0.5 -> 5000)
    fn to_bps<Dst: FromFixed>(&self) -> Option<Dst>;
    // Create from percentage (50 -> 0.5)
    fn from_percent<Src: ToFixed>(percent: Src) -> Self;
    // Create from basis points (5000 -> 0.5)
    fn from_bps<Src: ToFixed>(bps: Src) -> Self;
    // Safe exponentiation
    fn checked_pow(&self, power: u32) -> Option<Self>
    where
        Self: std::marker::Sized;
    // Multiply by ratio (numerator/denominator)
    fn mul_int_ratio(&self, numerator: impl Into<u128>, denominator: impl Into<u128>) -> Self;
    // Multiply by ratio using bigger integers to prevent overflow
    fn full_mul_int_ratio(&self, numerator: impl Into<U256>, denominator: impl Into<U256>) -> Self;

    // Division that rounds up
    fn div_ceil(&self, denominator: &Self) -> Self;

    // Convert to integer types with different rounding
    fn to_floor<Dst: FromFixed>(&self) -> Dst;
    fn to_ceil<Dst: FromFixed>(&self) -> Dst;
    fn to_round<Dst: FromFixed>(&self) -> Dst;

    // Safe conversion to integer types
    fn try_to_floor<Dst: FromFixed>(&self) -> Option<Dst>;
    fn try_to_ceil<Dst: FromFixed>(&self) -> Option<Dst>;
    fn try_to_round<Dst: FromFixed>(&self) -> Option<Dst>;

    // Get/set raw storage format
    fn to_sf(&self) -> u128;
    fn from_sf(sf: u128) -> Self;
    fn to_display(&self) -> FractionDisplay;
}

impl FractionExtra for Fraction {
    #[inline]
    fn to_percent<Dst: FromFixed>(&self) -> Option<Dst> {
        (self * 100).round().checked_to_num()
    }

    #[inline]
    fn to_bps<Dst: FromFixed>(&self) -> Option<Dst> {
        (self * 10_000).round().checked_to_num()
    }

    #[inline]
    fn from_percent<Src: ToFixed>(percent: Src) -> Self {
        let percent = Fraction::from_num(percent);
        percent / 100
    }

    #[inline]
    fn from_bps<Src: ToFixed>(bps: Src) -> Self {
        let bps = Fraction::from_num(bps);
        bps / 10_000
    }

    fn checked_pow(&self, power: u32) -> Option<Self>
    where
        Self: std::marker::Sized,
    {
        pow_fraction(*self, power)
    }

    #[inline]
    fn mul_int_ratio(&self, numerator: impl Into<u128>, denominator: impl Into<u128>) -> Self {
        let numerator = numerator.into();
        let denominator = denominator.into();
        *self * numerator / denominator
    }

    #[inline]
    fn full_mul_int_ratio(&self, numerator: impl Into<U256>, denominator: impl Into<U256>) -> Self {
        let numerator = numerator.into();
        let denominator = denominator.into();
        let big_sf = U256::from(self.to_bits());
        let big_sf_res = big_sf * numerator / denominator;
        let sf_res: u128 = big_sf_res
            .try_into()
            .expect("Denominator is not big enough, the result doesn't fit in a Fraction.");
        Fraction::from_bits(sf_res)
    }

    #[inline]
    fn div_ceil(&self, denum: &Self) -> Self {
        let num_sf = self.to_bits();
        let denum_sf = denum.to_bits();
        // Add (denominator - 1) to numerator before division for ceiling effect
        let res_sf_u256 =
            ((U256::from(num_sf) << Self::FRAC_NBITS) + U256::from(denum_sf - 1)) / denum_sf;
        let res_sf = u128::try_from(res_sf_u256).expect("Overflow in div_ceil");
        Self::from_bits(res_sf)
    }

    #[inline]
    fn to_floor<Dst: FromFixed>(&self) -> Dst {
        self.floor().to_num()
    }

    #[inline]
    fn to_ceil<Dst: FromFixed>(&self) -> Dst {
        self.ceil().to_num()
    }

    #[inline]
    fn to_round<Dst: FromFixed>(&self) -> Dst {
        self.round().to_num()
    }

    fn try_to_floor<Dst: FromFixed>(&self) -> Option<Dst> {
        self.floor().checked_to_num()
    }

    fn try_to_ceil<Dst: FromFixed>(&self) -> Option<Dst> {
        self.ceil().checked_to_num()
    }

    fn try_to_round<Dst: FromFixed>(&self) -> Option<Dst> {
        self.round().checked_to_num()
    }

    #[inline]
    fn to_sf(&self) -> u128 {
        self.to_bits()
    }

    #[inline]
    fn from_sf(sf: u128) -> Self {
        Fraction::from_bits(sf)
    }

    fn to_display(&self) -> FractionDisplay {
        FractionDisplay(self)
    }
}

// Convert any number to storage format
pub fn to_sf<Src: ToFixed>(src: Src) -> u128 {
    Fraction::from_num(src).to_bits()
}

// Compile-time conversion to storage format
pub const fn to_sf_const(src: u128) -> u128 {
    Fraction::const_from_int(src).to_bits()
}

// Efficient exponentiation using binary exponentiation
pub fn pow_fraction(fraction: Fraction, power: u32) -> Option<Fraction> {
    if power == 0 {
        return Some(Fraction::ONE);
    }

    let mut x = fraction;
    let mut y = Fraction::ONE;
    let mut n = power;

    // Binary exponentiation algorithm
    while n > 1 {
        if n % 2 == 1 {
            y = x.checked_mul(y)?;
        }
        x = x.checked_mul(x)?;
        n /= 2;
    }

    x.checked_mul(y)
}

// Larger fraction type to prevent overflow in intermediate calculations
#[derive(Clone, Copy, Debug, Default)]
pub struct BigFraction(pub U256);

impl<T> From<T> for BigFraction
where
    T: Into<Fraction>,
{
    fn from(fraction: T) -> Self {
        let fraction: Fraction = fraction.into();
        let repr_fraction = fraction.to_bits();
        Self(U256::from(repr_fraction))
    }
}

impl TryFrom<BigFraction> for Fraction {
    type Error = ErrorCode;

    fn try_from(value: BigFraction) -> Result<Self, Self::Error> {
        let repr_faction: u128 = value.0.try_into().map_err(|_| ErrorCode::MathOverflow)?;
        Ok(Fraction::from_bits(repr_faction))
    }
}

impl BigFraction {
    // Get raw 256-bit representation
    pub fn to_bits(&self) -> [u64; 4] {
        self.0 .0
    }

    // Create from raw 256-bit representation
    pub fn from_bits(bits: [u64; 4]) -> Self {
        Self(U256(bits))
    }

    // Create from integer, scaling to fixed-point
    pub fn from_num<T>(num: T) -> Self
    where
        T: Into<U256>,
    {
        let value: U256 = num.into();
        let sf = value << Fraction::FRAC_NBITS;
        Self(sf)
    }
}

use std::{
    fmt::Display,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign},
};

// Arithmetic operations for BigFraction
impl Add for BigFraction {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for BigFraction {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Sub for BigFraction {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for BigFraction {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl Mul for BigFraction {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        // Multiply then shift right to maintain fixed-point precision
        let extra_scaled = self.0 * rhs.0;
        let res = extra_scaled >> Fraction::FRAC_NBITS;
        Self(res)
    }
}

impl MulAssign for BigFraction {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Div for BigFraction {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        // Shift left then divide to maintain fixed-point precision
        let extra_scaled = self.0 << Fraction::FRAC_NBITS;
        let res = extra_scaled / rhs.0;
        Self(res)
    }
}

impl Div<Fraction> for BigFraction {
    type Output = Self;

    fn div(self, rhs: Fraction) -> Self::Output {
        let extra_scaled = self.0 << Fraction::FRAC_NBITS;
        let res = extra_scaled / rhs.to_bits();
        Self(res)
    }
}

impl DivAssign for BigFraction {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

// Operations with regular integers
impl<T> Mul<T> for BigFraction
where
    T: Into<U256>,
{
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        let rhs: U256 = rhs.into();
        Self(self.0 * rhs)
    }
}

impl<T> MulAssign<T> for BigFraction
where
    T: Into<U256>,
{
    fn mul_assign(&mut self, rhs: T) {
        let rhs: U256 = rhs.into();
        self.0 *= rhs;
    }
}

impl<T> Div<T> for BigFraction
where
    T: Into<U256>,
{
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        let rhs: U256 = rhs.into();
        Self(self.0 / rhs)
    }
}

impl<T> DivAssign<T> for BigFraction
where
    T: Into<U256>,
{
    fn div_assign(&mut self, rhs: T) {
        let rhs: U256 = rhs.into();
        self.0 /= rhs;
    }
}

// Conversions between U128 and U256
impl From<U128> for U256 {
    fn from(value: U128) -> Self {
        Self([value.0[0], value.0[1], 0, 0])
    }
}

impl TryFrom<U256> for U128 {
    type Error = ErrorCode;

    fn try_from(value: U256) -> Result<Self, Self::Error> {
        // Check if upper bits are zero
        if value.0[2] != 0 || value.0[3] != 0 {
            return Err(ErrorCode::MathOverflow);
        }
        Ok(Self([value.0[0], value.0[1]]))
    }
}

// Helper for displaying fractions in human-readable format
pub struct FractionDisplay<'a>(&'a Fraction);

impl Display for FractionDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sf = self.0.to_bits();
        // Add rounding compensation
        const ROUND_COMP: u128 = (1 << Fraction::FRAC_NBITS) / (10_000 * 2);
        let sf = sf + ROUND_COMP;
        // Extract integer part
        let i = sf >> Fraction::FRAC_NBITS;
        // Extract fractional part and convert to 4 decimal places
        const FRAC_MASK: u128 = (1 << Fraction::FRAC_NBITS) - 1;
        let f_p = (sf & FRAC_MASK) as u64;
        let f_p = ((f_p >> 30) * 10_000) >> 30;
        write!(f, "{i}.{f_p:0>4}")
    }
}

impl std::fmt::Debug for FractionDisplay<'_> {
    fn fmt(&self, formater: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formater, "{}", self)
    }
}
