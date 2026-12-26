use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Whole Iraqi dinars. Financial operations stay in checked integer arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Iqd(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundingMode {
    TowardZero,
    Nearest,
    Up,
    Down,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MoneyError {
    #[error("IQD amount overflow")]
    Overflow,
    #[error("cash unit must be greater than zero")]
    InvalidCashUnit,
}

impl Iqd {
    pub const ZERO: Self = Self(0);

    pub fn checked_add(self, rhs: Self) -> Result<Self, MoneyError> {
        self.0.checked_add(rhs.0).map(Self).ok_or(MoneyError::Overflow)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, MoneyError> {
        self.0.checked_sub(rhs.0).map(Self).ok_or(MoneyError::Overflow)
    }

    /// Apply basis points (100 bps = 1%) with explicit deterministic rounding.
    pub fn mul_bps(self, bps: i64, mode: RoundingMode) -> Result<Self, MoneyError> {
        let numerator = i128::from(self.0)
            .checked_mul(i128::from(bps))
            .ok_or(MoneyError::Overflow)?;
        let denominator = 10_000_i128;
        let quotient = numerator / denominator;
        let remainder = numerator % denominator;
        let rounded = match mode {
            RoundingMode::TowardZero => quotient,
            RoundingMode::Nearest => {
                if remainder.abs() * 2 >= denominator {
                    quotient + numerator.signum()
                } else {
                    quotient
                }
            }
            RoundingMode::Up => {
                if remainder != 0 { quotient + 1 } else { quotient }
            }
            RoundingMode::Down => {
                if remainder != 0 { quotient - 1 } else { quotient }
            }
        };
        i64::try_from(rounded).map(Self).map_err(|_| MoneyError::Overflow)
    }

    pub fn round_to_cash_unit(self, unit: i64, mode: RoundingMode) -> Result<Self, MoneyError> {
        if unit <= 0 { return Err(MoneyError::InvalidCashUnit); }
        let unit128 = i128::from(unit);
        let amount = i128::from(self.0);
        let q = amount / unit128;
        let rem = amount % unit128;
        let rounded_q = match mode {
            RoundingMode::TowardZero => q,
            RoundingMode::Nearest => if rem.abs() * 2 >= unit128 { q + amount.signum() } else { q },
            RoundingMode::Up => if rem > 0 { q + 1 } else { q },
            RoundingMode::Down => if rem < 0 { q - 1 } else { q },
        };
        i64::try_from(rounded_q * unit128).map(Self).map_err(|_| MoneyError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_points_and_cash_rounding_are_integer_exact() {
        assert_eq!(Iqd(1_000_000).mul_bps(1200, RoundingMode::Nearest).unwrap(), Iqd(120_000));
        assert_eq!(Iqd(1_250_125).round_to_cash_unit(250, RoundingMode::Nearest).unwrap(), Iqd(1_250_000));
        assert_eq!(Iqd(-1_250_125).round_to_cash_unit(250, RoundingMode::Nearest).unwrap(), Iqd(-1_250_000));
    }

    #[test]
    fn overflow_is_reported() {
        assert_eq!(Iqd(i64::MAX).checked_add(Iqd(1)), Err(MoneyError::Overflow));
    }
}
