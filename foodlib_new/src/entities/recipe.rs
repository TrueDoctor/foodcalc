use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use sqlx::postgres::types::PgInterval;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: i32,
    pub name: String,
    pub comment: Option<String>,
    pub group_id: i32,
    /// True when every ingredient amount has been weighed and verified accurate
    /// to the gram ("eingewogen"). Shown as a warning in the edit tab while
    /// false and as a badge on the printed recipe sheet once true.
    pub weighed_in: bool,
}

/// A recipe that has not been inserted yet. New recipes start out not
/// weighed in.
#[derive(Debug, Clone)]
pub struct NewRecipe {
    pub name: String,
    pub comment: Option<String>,
    pub group_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeIngredient {
    pub recipe_id: i32,
    pub ingredient_id: i32,
    pub amount: BigDecimal,
    pub unit_id: i32,
    pub name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RecipeStep {
    pub id: i32,
    pub recipe_id: i32,
    pub order: f64,
    pub name: String,
    pub description: String,
    pub fixed_duration: PgInterval,  // duration in seconds
    pub duration_per_kg: PgInterval, // duration in seconds per kg
}

/// A recipe step that has not been inserted yet.
#[derive(Debug, Clone)]
pub struct NewRecipeStep {
    pub recipe_id: i32,
    pub order: f64,
    pub name: String,
    pub description: String,
    pub fixed_duration: PgInterval,
    pub duration_per_kg: PgInterval,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeMetaIngredient {
    pub parent_id: i32,
    pub child_id: i32,
    pub weight: BigDecimal,
    pub name: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RecipeStats {
    pub recipe_id: i32,
    pub weight: BigDecimal,
    pub energy: BigDecimal,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubRecipe {
    pub subrecipe_id: i32,
    pub recipe: String,
    pub ingredient: String,
    pub subrecipe: String,
    pub weight: BigDecimal,
    pub is_subrecipe: bool,
    pub recipe_id: i32,
    pub subrecipe_hierarchy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedRecipe {
    pub recipe_id: i32,
    pub recipe_name: String,
    pub ingredient_id: i32,
    pub ingredient_name: String,
    pub weight: BigDecimal,
    pub subrecipe_id: Option<i32>,
    pub subrecipe_name: Option<String>,
    pub hierarchy_path: Option<String>,
}
