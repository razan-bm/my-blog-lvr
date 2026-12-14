// sea-orm writes `pub enum Relation {}` for tables with no relations, and
// `cargo loco db entities` rewrites these files, so the allow lives here.
// `unknown_lints` keeps toolchains older than the `empty_enums` lint quiet.
#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;
pub mod post_tags;
pub mod posts;
pub mod tags;
pub mod uploads;
pub mod users;

use std::collections::{BTreeMap, HashMap};

use loco_rs::{
    model::ModelError,
    validation::{ModelValidationErrors, ModelValidationMessage, ValidationError},
};
use sea_orm::{DbErr, SqlErr};

/// A single-field validation error; renders as a 400 like `Validatable` failures.
pub(crate) fn field_error(field: &str, code: &str, message: &str) -> ModelError {
    let error = ValidationError {
        code: code.to_string(),
        message: Some(message.to_string()),
        params: HashMap::new(),
    };
    ModelError::Validation(ModelValidationErrors {
        errors: BTreeMap::from([(field.to_string(), vec![error])]),
    })
}

/// Turns a slug into a URL-safe slug capped at `max` chars; empty if nothing usable remains.
pub(crate) fn slugify(input: &str, max: usize) -> String {
    let slug = slug::slugify(input);
    let cut: String = slug.chars().take(max).collect();
    cut.trim_matches('-').to_string()
}

/// Maps a save error to the right status: unique violation -> 409, and
/// `Validatable` failures (which Loco 1.4 smuggles out of `before_save` as JSON
/// in `DbErr::Custom` and never unpacks) -> 400 instead of 500.
pub(crate) fn save_error(err: DbErr) -> ModelError {
    if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) {
        return ModelError::EntityAlreadyExists {};
    }
    if let DbErr::Custom(ref raw) = err {
        if let Ok(compact) =
            serde_json::from_str::<BTreeMap<String, Vec<ModelValidationMessage>>>(raw)
        {
            let errors = compact
                .into_iter()
                .map(|(field, list)| {
                    let list = list
                        .into_iter()
                        .map(|m| ValidationError {
                            code: m.code,
                            message: m.message,
                            params: HashMap::new(),
                        })
                        .collect();
                    (field, list)
                })
                .collect();
            return ModelError::Validation(ModelValidationErrors { errors });
        }
    }
    err.into()
}
