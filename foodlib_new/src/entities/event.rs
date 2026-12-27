use crate::types::domain_id::{
    EventId, FoodPrepId, GroupId, IngredientId, IngredientSourceId, InventoryId, PlaceId, RecipeId,
    ShoppingTourId, StoreId,
};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A physical location/place where meals are served
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub id: PlaceId,
    pub name: String,
    pub comment: Option<String>,
}

/// Represents an event (e.g., dinner, party) with associated meals and planning
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub name: String,
    pub comment: Option<String>,
    pub budget: Option<BigDecimal>,
    pub group_id: GroupId,
}

/// An event that has not been inserted yet; the database assigns its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvent {
    pub name: String,
    pub comment: Option<String>,
    pub budget: Option<BigDecimal>,
    pub group_id: GroupId,
}

/// A scheduled shopping trip for an event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShoppingTour {
    pub id: ShoppingTourId,
    pub event_id: EventId,
    pub tour_date: OffsetDateTime,
    pub store_id: StoreId,
    pub store_name: Option<String>,
}

/// A shopping tour that has not been inserted yet.
#[derive(Debug, Clone, PartialEq)]
pub struct NewShoppingTour {
    pub event_id: EventId,
    pub tour_date: OffsetDateTime,
    pub store_id: StoreId,
}

/// Food preparation task scheduled for an event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoodPrep {
    pub id: FoodPrepId,
    pub event_id: EventId,
    pub recipe_id: RecipeId,
    pub prep_date: OffsetDateTime,
    pub use_from: Option<OffsetDateTime>,
    pub use_until: OffsetDateTime,
}

/// A food preparation task that has not been inserted yet.
#[derive(Debug, Clone, PartialEq)]
pub struct NewFoodPrep {
    pub event_id: EventId,
    pub recipe_id: RecipeId,
    pub prep_date: OffsetDateTime,
    pub use_from: Option<OffsetDateTime>,
    pub use_until: OffsetDateTime,
}

/// Source override for ingredients in an event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
pub struct SourceOverride {
    pub event_id: EventId,
    pub source_id: IngredientSourceId,
}

/// View of source overrides with additional information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceOverrideView {
    pub event_id: EventId,
    pub ingredient_id: IngredientId,
    pub source_id: IngredientSourceId,
    pub ingredient_name: String,
    pub store_id: StoreId,
    pub store_name: String,
}

/// Item in a shopping list for an event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ShoppingListItem {
    pub event_id: EventId,
    pub event_name: String,
    pub ingredient_id: IngredientId,
    pub ingredient_name: String,
    pub weight: BigDecimal,
    pub energy: BigDecimal,
    pub price: Option<BigDecimal>,
    pub tour_id: Option<ShoppingTourId>,
    pub category: Option<String>,
}

/// A tour shopping-list item plus the per-recipe usage breakdown that makes it
/// up. Built from a single `shopping_tour_ingredients` query (recipe grain),
/// aggregated to ingredient totals so the shopping exports don't need a second
/// pass for the comment column. `recipe_usage` is `(recipe, kg)` ordered by
/// descending amount; `weight`/`price` are the tour totals for the ingredient.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShoppingListItemWithUsage {
    pub ingredient_id: IngredientId,
    pub ingredient_name: String,
    pub weight: BigDecimal,
    pub price: Option<BigDecimal>,
    pub category: Option<String>,
    pub recipe_usage: Vec<(String, BigDecimal)>,
}

/// Custom type for ingredients without a shopping tour
#[derive(Debug, Clone)]
pub struct IngredientWithoutTour {
    pub ingredient_id: IngredientId,
    pub ingredient_name: String,
    pub weight: Option<BigDecimal>,
    pub store_name: String,
}

/// Inventory associated with an event
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventInventory {
    pub event_id: EventId,
    pub inventory_id: InventoryId,
}
