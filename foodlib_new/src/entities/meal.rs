use crate::types::domain_id::{EventId, IngredientId, MealId, PlaceId, RecipeId};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meal {
    pub meal_id: MealId,
    pub event_id: EventId,
    pub recipe_id: RecipeId,
    pub name: String,
    pub place_id: PlaceId,
    pub place: String,
    pub start_time: OffsetDateTime,
    pub end_time: OffsetDateTime,
    pub weight: BigDecimal,
    pub energy: BigDecimal,
    pub servings: i32,
    pub comment: Option<String>,
    /// Whether the meal's recipe has been marked "weighed in" (amounts verified
    /// accurate to the gram). Surfaced as a warning icon in the event detail tab.
    pub weighed_in: bool,
}

/// A meal that has not been inserted yet. Name, place name, weight and
/// weighed-in status are derived from the recipe and place when reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewMeal {
    pub event_id: EventId,
    pub recipe_id: RecipeId,
    pub place_id: PlaceId,
    pub start_time: OffsetDateTime,
    pub end_time: OffsetDateTime,
    pub energy: BigDecimal,
    pub servings: i32,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealIngredient {
    pub event_id: EventId,
    pub recipe_id: RecipeId,
    pub ingredient_id: IngredientId,
    pub ingredient: String,
    pub weight: BigDecimal,
    pub energy: BigDecimal,
    pub price: BigDecimal,
    pub servings: i32,
    pub meal_id: MealId,
    pub subrecipe_hierarchy: Option<String>,
}
