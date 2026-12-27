use crate::{
    frontend::{events_tab::event_detail_tab, html_error, MResponse},
    FoodLib, MyAppState,
};
use axum::{
    extract::{Form, Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use bigdecimal::BigDecimal;
use foodlib_new::auth_context::AuthCtx;
use foodlib_new::types::domain_id::{EventId, MealId, PlaceId, RecipeId};
use maud::{html, Markup};
use serde::Deserialize;
use time::{macros::format_description, OffsetDateTime};

pub(crate) fn event_edit_meal_router() -> axum::Router<MyAppState> {
    axum::Router::new()
        .route("/new/{event_id}", post(create_meal))
        .route("/new/{event_id}", get(new_meal_form))
        .route("/{event_id}/{meal_id}", post(update_meal))
        .route("/{event_id}/{meal_id}", get(edit_meal_form))
        .route("/{event_id}/{meal_id}", delete(delete_meal))
        .route("/duplicate/{event_id}/{meal_id}", post(duplicate_meal))
        .route("/{meal_id}/price", get(meal_price_cell))
        .route(
            "/{meal_id}/price_per_serving",
            get(meal_price_per_serving_cell),
        )
}

async fn meal_price_cell(foodlib: FoodLib, ctx: AuthCtx, Path(meal_id): Path<MealId>) -> MResponse {
    ctx.assert_can_edit_meal(meal_id).await?;
    let price = foodlib.meals().get_meal_price(meal_id).await?;
    Ok(html! { (price.round(2).to_string()) "€" })
}

async fn meal_price_per_serving_cell(
    foodlib: FoodLib,
    ctx: AuthCtx,
    Path(meal_id): Path<MealId>,
) -> MResponse {
    use bigdecimal::ToPrimitive;
    ctx.assert_can_edit_meal(meal_id).await?;
    let meal = foodlib.meals().get_meal(meal_id).await?;
    let price = foodlib.meals().get_meal_price(meal_id).await?;
    let per_serving = price.to_f64().unwrap_or_default() / meal.servings as f64;
    Ok(html! { (format!("{:.3}€", per_serving)) })
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct MealForm {
    pub recipe_id: RecipeId,
    pub place_id: Option<PlaceId>,
    pub start_time: String,
    pub end_time: String,
    pub energy: BigDecimal,
    pub servings: i32,
    pub comment: Option<String>,
}

impl MealForm {
    /// Parses the `datetime-local` inputs and requires a place to be selected.
    fn parse_schedule(&self) -> foodlib_new::Result<(OffsetDateTime, OffsetDateTime, PlaceId)> {
        let parse = |s: &str| {
            OffsetDateTime::parse(
                &format!("{s}:00-00:00"),
                &time::format_description::well_known::Rfc3339,
            )
            .map_err(|_| StatusCode::BAD_REQUEST)
        };
        let start_time = parse(&self.start_time)?;
        let end_time = parse(&self.end_time)?;
        let place_id = self
            .place_id
            .ok_or_else(|| foodlib_new::Error::Validation {
                message: "Please select a place for the meal.".into(),
            })?;
        Ok((start_time, end_time, place_id))
    }
}

pub async fn delete_meal(
    foodlib: FoodLib,
    ctx: AuthCtx,
    Path((event_id, meal_id)): Path<(EventId, MealId)>,
) -> MResponse {
    ctx.assert_can_edit_event(event_id).await?;
    ctx.assert_can_edit_meal(meal_id).await?;
    foodlib.meals().remove_meal(meal_id).await?;
    event_detail_tab::event_form(foodlib, ctx, Path(event_id)).await
}

pub async fn duplicate_meal(
    foodlib: FoodLib,
    ctx: AuthCtx,
    Path((event_id, meal_id)): Path<(EventId, MealId)>,
) -> MResponse {
    ctx.assert_can_edit_event(event_id).await?;
    ctx.assert_can_edit_meal(meal_id).await?;
    foodlib.meals().duplicate_meal(meal_id).await?;
    event_detail_tab::event_form(foodlib, ctx, Path(event_id)).await
}

pub async fn create_meal(
    foodlib: FoodLib,
    ctx: AuthCtx,
    state: State<MyAppState>,
    Path(event_id): Path<EventId>,
    Form(meal): Form<MealForm>,
) -> MResponse {
    ctx.assert_can_edit_event(event_id).await?;
    let (start_time, end_time, place_id) = meal.parse_schedule()?;
    state
        .meals()
        .add_meal(foodlib_new::entities::meal::NewMeal {
            event_id,
            recipe_id: meal.recipe_id,
            place_id,
            start_time,
            end_time,
            energy: meal.energy,
            servings: meal.servings,
            comment: meal.comment,
        })
        .await?;
    event_detail_tab::event_form(foodlib, ctx, Path(event_id)).await
}

pub async fn update_meal(
    foodlib: FoodLib,
    ctx: AuthCtx,
    state: State<MyAppState>,
    Path((event_id, meal_id)): Path<(EventId, MealId)>,
    Form(meal): Form<MealForm>,
) -> MResponse {
    ctx.assert_can_edit_event(event_id).await?;
    ctx.assert_can_edit_meal(meal_id).await?;
    let (start_time, end_time, place_id) = meal.parse_schedule()?;
    state
        .meals()
        .update_meal(
            meal_id,
            meal.recipe_id,
            place_id,
            start_time,
            end_time,
            meal.energy,
            meal.servings,
            meal.comment,
        )
        .await?;
    event_detail_tab::event_form(foodlib, ctx, Path(event_id)).await
}

#[derive(Deserialize, Default)]
pub struct MealPrefill {
    recipe_id: Option<RecipeId>,
    start_time: Option<String>,
    servings: Option<i32>,
}

/// The values the meal form is filled with: an existing meal, or a new meal
/// prefilled from the event's add-row. Recipe and place stay `None` until the
/// user picks one, so no real row is preselected by accident.
struct MealDraft {
    recipe_id: Option<RecipeId>,
    place_id: Option<PlaceId>,
    start_time: OffsetDateTime,
    end_time: OffsetDateTime,
    weight: BigDecimal,
    energy: BigDecimal,
    servings: i32,
    comment: Option<String>,
}

impl MealDraft {
    fn new(prefill: MealPrefill) -> Self {
        let noon = OffsetDateTime::now_utc().replace_time(time::macros::time!(12:00));
        let start_time = prefill
            .start_time
            .and_then(|st| {
                time::PrimitiveDateTime::parse(
                    &st,
                    format_description!("[year]-[month]-[day]T[hour]:[minute]"),
                )
                .ok()
            })
            .map(|dt| dt.assume_utc());
        Self {
            recipe_id: prefill.recipe_id,
            place_id: None,
            start_time: start_time.unwrap_or(noon),
            end_time: start_time.map_or(noon, |t| t + time::Duration::hours(1)),
            weight: BigDecimal::from(0),
            energy: BigDecimal::from(2400),
            servings: prefill.servings.unwrap_or(1),
            comment: None,
        }
    }
}

impl From<foodlib_new::entities::meal::Meal> for MealDraft {
    fn from(meal: foodlib_new::entities::meal::Meal) -> Self {
        Self {
            recipe_id: Some(meal.recipe_id),
            place_id: Some(meal.place_id),
            start_time: meal.start_time,
            end_time: meal.end_time,
            weight: meal.weight,
            energy: meal.energy,
            servings: meal.servings,
            comment: meal.comment,
        }
    }
}

async fn new_meal_form(
    state: State<MyAppState>,
    ctx: AuthCtx,
    Path(event_id): Path<EventId>,
    Query(prefill): Query<MealPrefill>,
) -> Result<Markup, Markup> {
    ctx.assert_can_edit_event(event_id)
        .await
        .map_err(|e| html_error(&format!("{e}"), "/events"))?;
    render_meal_form(&state, event_id, None, MealDraft::new(prefill)).await
}

async fn edit_meal_form(
    state: State<MyAppState>,
    ctx: AuthCtx,
    Path((event_id, meal_id)): Path<(EventId, MealId)>,
) -> Result<Markup, Markup> {
    ctx.assert_can_edit_event(event_id)
        .await
        .map_err(|e| html_error(&format!("{e}"), "/events"))?;
    ctx.assert_can_edit_meal(meal_id)
        .await
        .map_err(|e| html_error(&format!("{e}"), "/events"))?;
    let meal = state
        .meals()
        .get_meal(meal_id)
        .await
        .map_err(|e| html_error(&format!("Failed to fetch meal {e}"), "/events"))?;
    render_meal_form(&state, event_id, Some(meal_id), meal.into()).await
}

/// `meal_id` is `None` while creating a meal, which decides where Save posts.
async fn render_meal_form(
    state: &MyAppState,
    event_id: EventId,
    meal_id: Option<MealId>,
    meal: MealDraft,
) -> Result<Markup, Markup> {
    let mut recipes = state
        .recipes()
        .list()
        .await
        .map_err(|e| html_error(&format!("Failed to fetch recipes {e}"), "/events"))?;
    recipes.sort_by(|a, b| a.name.cmp(&b.name));
    let mut places = state
        .events()
        .get_places()
        .await
        .map_err(|e| html_error(&format!("Failed to fetch places {e}"), "/events"))?;
    places.sort_by(|a, b| a.name.cmp(&b.name));

    let time_format = format_description!("[year]-[month]-[day]T[hour]:[minute]");

    Ok(html! {
        div class="flex justify-center w-full mb-4" {
            p class="text-3xl" { "Edit Meal" }
        }
        table class="table-auto" {
            thead {
                tr {
                    th { "Field" }
                    th { "Value" }
                }
            }
            tbody {
                tr {
                    td { "Recipe" }
                    td { select name="recipe_id" class="text" required="required" {
                        @for recipe in &recipes {
                            option value=(recipe.id) selected[Some(recipe.id) == meal.recipe_id] { (recipe.name) }
                        }
                    } }
                }
                tr {
                    td { "Place" }
                    td { select name="place_id" class="text" required="required" {
                        @for place in &places {
                            option value=(place.id) selected[Some(place.id) == meal.place_id] { (place.name) }
                        }
                    } }
                }
                tr {
                    td { "Start Time" }
                    td { input class="text" type="datetime-local" name="start_time" required="required" value=(meal.start_time.format(&time_format).unwrap()); }
                }
                tr {
                    td { "End Time" }
                    td { input class="text" type="datetime-local" name="end_time" required="required" value=(meal.end_time.format(&time_format).unwrap()); }
                }
                tr {
                    td { "Weight" }
                    td { (meal.weight.round(2).to_string()) "kg" }
                }
                tr {
                    td {
                    div class="group" {
                        p { "Energy" }
                        span class="absolute z-50 hidden px-6 py-2 -mt-16 text-center text-white bg-blue-900 border border-grey-600 rounded tooltip-text group-hover:block" {"Size of 1 Serving"}
                    }}
                    td { input class="text" type="text" name="energy" required="required" value=(meal.energy.to_string()); }
                }
                tr {
                    td { "Price" }
                    @if let Some(meal_id) = meal_id {
                        td hx-get=(format!("/events/edit/event_edit_meal/{}/price", meal_id)) hx-trigger="load" hx-swap="innerHTML" { "…" }
                    } @else {
                        td { "—" }
                    }
                }
                tr {
                    td { "Servings" }
                    td { input class="text" type="text" name="servings" required="required" value=(meal.servings.to_string()); }
                }
                tr {
                    td { "Comment" }
                    td { input class="text" type="text" name="comment" value=(meal.comment.unwrap_or_default()); }
                }
            }
        }
        div class="flex justify-between w-full mt-4 gap-2" {
            button class="btn btn-abort" hx-target="#content" hx-get=(format!("/events/edit/{}", event_id)) { "Abort" }

            @let save_url = match meal_id {
                Some(meal_id) => format!("/events/edit/event_edit_meal/{}/{}", event_id, meal_id),
                None => format!("/events/edit/event_edit_meal/new/{}", event_id),
            };
            button class="btn btn-primary mx-4" hx-target="#content" hx-post=(save_url) hx-include="*" { "Save" }
        }
    })
}
