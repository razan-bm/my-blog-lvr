use loco_rs::prelude::*;
use serde::Deserialize;

/// App settings from the `settings:` block in `config/<env>.yaml`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub allow_registration: bool,
    /// Shared secret for `/api/preview/*`; unset or empty turns preview off.
    #[serde(default)]
    pub preview_token: Option<String>,
    /// Where the Astro site runs, for the dashboard's Preview button.
    #[serde(default)]
    pub site_url: Option<String>,
}

impl Settings {
    /// # Errors
    /// When `settings:` does not match this schema.
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings::<Self>()
    }

    /// The preview token, if preview is turned on.
    pub fn preview_token(&self) -> Option<&str> {
        self.preview_token.as_deref().filter(|t| !t.is_empty())
    }

    /// The Astro dev server's preview page for a post; `None` unless preview is fully configured.
    pub fn preview_url(&self, pid: &Uuid) -> Option<String> {
        self.preview_token()?;
        let site = self.site_url.as_deref().filter(|u| !u.is_empty())?;
        Some(format!("{}/preview/{pid}/", site.trim_end_matches('/')))
    }
}
