use bigdecimal::{BigDecimal, FromPrimitive};
use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};

/// A physical quantity (kg, kJ, pieces) backed by an exact decimal.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct Amount(pub BigDecimal);

/// A monetary value backed by an exact decimal.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, sqlx::Type,
)]
#[sqlx(transparent)]
pub struct Money(pub BigDecimal);

/// Generates the boilerplate for a thin semantic newtype over [`BigDecimal`].
///
/// The wrapper exists purely so that a value's interpretation (a physical
/// quantity vs. an amount of money) is visible in its type; no invariants are
/// enforced. Arithmetic uses borrowed right-hand sides to avoid copying the
/// underlying decimal.
macro_rules! decimal_newtype {
    ($name:ident) => {
        impl $name {
            pub fn zero() -> Self {
                Self(BigDecimal::from(0))
            }

            pub fn is_zero(&self) -> bool {
                self.0 == BigDecimal::from(0)
            }

            /// Lossy conversion for display purposes (e.g. `f64` formatting).
            pub fn to_f64(&self) -> f64 {
                use bigdecimal::ToPrimitive;
                self.0.to_f64().unwrap_or_default()
            }

            /// Rounds to `scale` fractional digits (for display).
            pub fn round(&self, scale: i64) -> Self {
                Self(self.0.round(scale))
            }

            /// Parses an `f64` into the type, `None` when not representable.
            pub fn from_f64(value: f64) -> Option<Self> {
                BigDecimal::from_f64(value).map(Self)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f) // forwards precision like {:.2} automatically
            }
        }

        impl std::str::FromStr for $name {
            type Err = bigdecimal::ParseBigDecimalError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(s.parse()?))
            }
        }

        impl From<BigDecimal> for $name {
            fn from(value: BigDecimal) -> Self {
                Self(value)
            }
        }

        impl From<i32> for $name {
            fn from(value: i32) -> Self {
                Self(BigDecimal::from(value))
            }
        }

        impl From<u64> for $name {
            fn from(value: u64) -> Self {
                Self(BigDecimal::from(value))
            }
        }

        impl std::iter::Sum for $name {
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                Self(iter.map(|v| v.0).sum())
            }
        }

        impl Add<&$name> for $name {
            type Output = Self;
            fn add(self, rhs: &Self) -> Self {
                Self(self.0 + &rhs.0)
            }
        }

        impl Sub<&$name> for $name {
            type Output = Self;
            fn sub(self, rhs: &Self) -> Self {
                Self(self.0 - &rhs.0)
            }
        }

        impl AddAssign<&$name> for $name {
            fn add_assign(&mut self, rhs: &Self) {
                self.0 += &rhs.0;
            }
        }

        impl SubAssign<&$name> for $name {
            fn sub_assign(&mut self, rhs: &Self) {
                self.0 -= &rhs.0;
            }
        }

        // Scaling by a raw factor (servings, conversion ratio).
        impl Mul<BigDecimal> for $name {
            type Output = Self;
            fn mul(self, factor: BigDecimal) -> Self {
                Self(self.0 * factor)
            }
        }

        impl Div<BigDecimal> for $name {
            type Output = Self;
            fn div(self, factor: BigDecimal) -> Self {
                Self(self.0 / factor)
            }
        }

        // Direct comparison against a raw decimal, so code that mixes the
        // wrapper with plain `BigDecimal` constants stays readable.
        impl PartialEq<BigDecimal> for $name {
            fn eq(&self, rhs: &BigDecimal) -> bool {
                self.0 == *rhs
            }
        }

        impl PartialOrd<BigDecimal> for $name {
            fn partial_cmp(&self, rhs: &BigDecimal) -> Option<std::cmp::Ordering> {
                Some(self.0.cmp(rhs))
            }
        }
    };
}

decimal_newtype!(Amount);
decimal_newtype!(Money);

// Ratio between two amounts: Amount / Amount -> raw BigDecimal
impl Div<Amount> for Amount {
    type Output = BigDecimal;
    fn div(self, rhs: Amount) -> BigDecimal {
        self.0 / rhs.0
    }
}

// Total cost (€) / quantity (kg) = unit price (€/kg)
impl Mul<&Amount> for &Money {
    type Output = Money;
    fn mul(self, qty: &Amount) -> Money {
        Money(&self.0 * &qty.0)
    }
}

impl Mul<Amount> for Money {
    type Output = Money;
    fn mul(self, qty: Amount) -> Money {
        Money(self.0 * qty.0)
    }
}

impl Div<&Amount> for &Money {
    type Output = Money;
    fn div(self, qty: &Amount) -> Money {
        Money(&self.0 / &qty.0)
    }
}

impl Div<Amount> for Money {
    type Output = Money;
    fn div(self, qty: Amount) -> Money {
        Self(self.0 / qty.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_parse() {
        let amount: Amount = "12.50".parse().unwrap();
        assert_eq!(amount.to_string(), "12.50");

        let money: Money = "1.99".parse().unwrap();
        assert_eq!(money.to_string(), "1.99");
    }

    #[test]
    fn from_conversions() {
        assert_eq!(Amount::from(3).to_string(), "3");
        assert_eq!(Amount::from(BigDecimal::from(7)).to_string(), "7");
        assert_eq!(Money::from(5).to_string(), "5");
        assert_eq!(Amount::from(42_u64).to_string(), "42");
    }

    #[test]
    fn borrowed_arithmetic() {
        let a: Amount = "2.5".parse().unwrap();
        let b: Amount = "1.0".parse().unwrap();
        assert_eq!((a.clone() + &b).to_string(), "3.5");
        assert_eq!((a.clone() - &b).to_string(), "1.5");

        let m: Money = "9.90".parse().unwrap();
        let price_per_kg = &m / &a; // 9.90 € / 2.5 kg
        assert_eq!((&price_per_kg * &a).to_string(), "9.900");

        let mut sum = Money::zero();
        sum += &Money::from(2);
        sum -= &Money::from(1);
        assert_eq!(sum.to_string(), "1");

        let mut running = Amount::zero();
        running += &Amount::from(2);
        running -= &Amount::from(1);
        assert_eq!(running.to_string(), "1");
    }

    #[test]
    fn amount_ratio_is_a_raw_factor() {
        let a: Amount = "4.0".parse().unwrap();
        let b: Amount = "2.0".parse().unwrap();
        assert_eq!(a / b, BigDecimal::from(2));
    }

    #[test]
    fn zero_helpers() {
        assert!(Amount::zero().is_zero());
        assert!(Money::zero().is_zero());
        assert!(!Amount::from(1).is_zero());
    }

    #[test]
    fn sums_over_iterators() {
        let amounts: Amount = vec![Amount::from(1), Amount::from(2), Amount::from(3)]
            .into_iter()
            .sum();
        assert_eq!(amounts.to_string(), "6");

        let money: Money = vec![Money::from(1), Money::from(2)].into_iter().sum();
        assert_eq!(money.to_string(), "3");
    }
}
