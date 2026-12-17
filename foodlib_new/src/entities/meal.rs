use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meal {
    pub meal_id: i32,
    pub event_id: i32,
    pub recipe_id: i32,
    pub name: String,
    pub place_id: i32,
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
    pub event_id: i32,
    pub recipe_id: i32,
    pub place_id: i32,
    pub start_time: OffsetDateTime,
    pub end_time: OffsetDateTime,
    pub energy: BigDecimal,
    pub servings: i32,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MealIngredient {
    pub event_id: i32,
    pub recipe_id: i32,
    pub ingredient_id: i32,
    pub ingredient: String,
    pub weight: BigDecimal,
    pub energy: BigDecimal,
    pub price: BigDecimal,
    pub servings: i32,
    pub meal_id: i32,
    pub subrecipe_hierarchy: Option<String>,
}
