//! Domain IDs
//! Encapsulate the identifier for domain entities in separate types to allow compiler-enforced type
//! safety and avoid accidental mix-ups

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! make_id {
    (
        $(#[$meta:meta])*
        $name:ident : $inner:ty
    ) => {
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            Default,
            Serialize,
            Deserialize,
            sqlx::Type,
        )]
        #[sqlx(transparent)]
        #[serde(transparent)]
        $(#[$meta])*
        pub struct $name(pub $inner);

        impl $name {
            /// The raw value.
            #[inline]
            pub(crate) fn get(self) -> $inner {
                self.0
            }
        }

        impl From<$inner> for $name {
            #[inline]
            fn from(v: $inner) -> Self {
                Self(v)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        /// Parses the raw number, e.g. from a form value.
        impl std::str::FromStr for $name {
            type Err = <$inner as std::str::FromStr>::Err;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.parse().map(Self)
            }
        }
    };
}

make_id!(UserId: i64);
make_id!(GroupId: i32);
make_id!(EventId: i32);
make_id!(RecipeId: i32);
make_id!(RecipeStepId: i32);
make_id!(IngredientId: i32);
make_id!(IngredientSourceId: i32);
make_id!(StoreId: i32);
make_id!(UnitId: i32);
make_id!(InventoryId: i32);
make_id!(PropertyId: i32);
make_id!(MealId: i32);
make_id!(PlaceId: i32);
make_id!(ShoppingTourId: i32);
make_id!(FoodPrepId: i32);
// make_id!(AuditId: i64);

#[cfg(test)]
mod tests {
    use super::*;

    /// IDs are Copy, comparable, hashable and serialize as plain numbers.
    #[test]
    fn ids_are_zero_cost_values() {
        let user = UserId(1);
        let copied = user;
        assert_eq!(user, copied);
        assert_eq!(user.get(), 1i64);
        assert_eq!(user.to_string(), "1");

        let user: UserId = 7.into();
        assert_eq!(user, UserId(7));
    }

    #[test]
    fn ids_roundtrip_through_json() {
        assert_eq!(serde_json::to_string(&UserId(42)).unwrap(), "42");
        let back: UserId = serde_json::from_str("42").unwrap();
        assert_eq!(back, UserId(42));
    }
}

/// A polymorphic ID for a timeline meal, shopping tour, or food-preparation task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimelineEntityId {
    Meal(MealId),
    Tour(ShoppingTourId),
    Prep(FoodPrepId),
}

impl fmt::Display for TimelineEntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Meal(id) => id.fmt(f),
            Self::Tour(id) => id.fmt(f),
            Self::Prep(id) => id.fmt(f),
        }
    }
}
