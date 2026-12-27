//! Domain IDs
//! Encapsulate the identifier for domain entities in separate types to allow compiler-enforced type
//! safety and avoid accidental mix-ups

use serde::{Deserialize, Serialize};
use std::fmt;
macro_rules! make_id {
    (
        $(#[$meta:meta])*
        $id_name:ident : $inner_type:ty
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
        pub struct $id_name(
            $inner_type
        );

        impl $id_name {
            /// The raw value.
            #[inline]
            pub(crate) fn get(self) -> $inner_type {
                self.0
            }

            /// Allow creating a new ID for testing or hardcoded values.
            /// Needed to allow creation in a const context, e.g. for WATER_INGREDIENT_ID.
            #[inline]
            pub const fn new(value: $inner_type) -> Self {
                Self(value)
            }
        }

        // Required for sqlx::query_as! (converts raw DB column -> $id via .into())
        impl From<$inner_type> for $id_name {
            #[inline]
            fn from(value: $inner_type) -> Self {
                Self(value)
            }
        }

        impl fmt::Display for $id_name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        /// Parses the raw number, e.g. from a form value.
        impl std::str::FromStr for $id_name {
            type Err = <$inner_type as std::str::FromStr>::Err;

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
        let user = UserId::new(1);
        let copied = user;
        assert_eq!(user, copied);
        assert_eq!(user.get(), 1i64);
        assert_eq!(user.to_string(), "1");

        let user: UserId = UserId::new(7);
        assert_eq!(user, UserId::new(7));
    }

    #[test]
    fn ids_roundtrip_through_json() {
        assert_eq!(serde_json::to_string(&UserId::new(42)).unwrap(), "42");
        let back: UserId = serde_json::from_str("42").unwrap();
        assert_eq!(back, UserId::new(42));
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
