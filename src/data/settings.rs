use loco_rs::prelude::*;
use serde::Deserialize;

/// App settings from the `settings:` block in `config/<env>.yaml`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub allow_registration: bool,
}

impl Settings {
    /// # Errors
    /// When `settings:` does not match this schema.
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings::<Self>()
    }
}
