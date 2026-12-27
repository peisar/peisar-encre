use crate::typo;
use encre_css::Preflight;
use encre_css::config::DarkMode;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginsOptions {
    pub typography: Option<bool>,
}

impl Default for PluginsOptions {
    fn default() -> Self {
        Self {
            typography: Some(false),
        }
    }
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
/// Configuration accepted by the Encre compiler.
pub struct EncreConfig {
    /// Utility classes to always include in generated CSS.
    pub safe_list: Option<Vec<String>>,
    /// Theme values used to generate variants and utility colors.
    pub theme: Option<EncreTheme>,
    /// Preflight reset behavior; omitted values use the full default reset.
    pub pre_flight: Option<EncrePreFlight>,
    /// Shortcut name-to-class mappings.
    pub shortcuts: Option<Vec<HashMap<String, String>>>,
    /// Layer name-to-order mappings.
    pub layers: Option<Vec<HashMap<String, i8>>>,
    /// Additional Encre configuration tables, represented as JSON objects.
    pub extras: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// Maximum recursive shortcut expansion depth. Defaults to 5.
    pub max_shortcut_depth: Option<i32>,
    pub plugins: Option<PluginsOptions>,
}

impl Default for EncreConfig {
    fn default() -> Self {
        Self {
            safe_list: Some(Vec::new()),
            theme: Some(EncreTheme::default()),
            pre_flight: Some(EncrePreFlight::Full {
                font_feature_settings_sans: None,
                font_variation_settings_sans: None,
                font_feature_settings_mono: None,
                font_variation_settings_mono: None,
                font_family_sans: None,
                font_family_mono: None,
            }),
            shortcuts: Some(Vec::new()),
            layers: Some(Vec::new()),
            extras: Some(Vec::new()),
            max_shortcut_depth: Some(5),
            plugins: Some(PluginsOptions::default()),
        }
    }
}

#[napi(object)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
/// Theme customization supported by [`EncreConfig`].
pub struct EncreTheme {
    /// Dark-mode variant: `"media"` or a class selector.
    pub dark_mode: Option<String>,
    /// Responsive breakpoint mappings.
    pub screens: Option<Vec<HashMap<String, String>>>,
    /// Container breakpoint mappings.
    pub containers: Option<Vec<HashMap<String, String>>>,
    /// Named color mappings.
    pub colors: Option<Vec<HashMap<String, String>>>,
    /// ARIA attribute variant mappings.
    pub aria: Option<Vec<HashMap<String, String>>>,
}

impl Default for EncreTheme {
    fn default() -> Self {
        Self {
            dark_mode: Some("media".to_string()),
            screens: Some(Vec::new()),
            containers: Some(Vec::new()),
            colors: Some(Vec::new()),
            aria: Some(Vec::new()),
        }
    }
}

// -------------------
#[napi]
#[derive(Debug, Clone, Serialize, Deserialize)]
/// CSS reset configuration.
pub enum EncrePreFlight {
    /// Include the full reset, overriding any supplied font settings.
    Full {
        /// Font feature settings for the sans-serif font.
        font_feature_settings_sans: Option<String>,
        /// Font variation settings for the sans-serif font.
        font_variation_settings_sans: Option<String>,
        /// Font feature settings for the monospace font.
        font_feature_settings_mono: Option<String>,
        /// Font variation settings for the monospace font.
        font_variation_settings_mono: Option<String>,
        /// Sans-serif font family.
        font_family_sans: Option<String>,
        /// Monospace font family.
        font_family_mono: Option<String>,
    },
    /// Omit the CSS reset.
    None,
    /// Include the supplied CSS reset snippets.
    Custom {
        /// Custom reset CSS snippets.
        customs: Option<Vec<String>>,
    },
}

impl EncreTheme {
    /// Convert this theme into the corresponding Encre CSS theme.
    pub fn get_encre_config(&self) -> Result<encre_css::config::Theme> {
        let mut encre_theme = encre_css::Config::default().theme;
        encre_theme.dark_mode = if self.dark_mode.as_deref().unwrap_or("media") == "media" {
            DarkMode::Media
        } else {
            DarkMode::new_class(Cow::Owned(
                self.dark_mode.as_deref().unwrap_or("media").to_owned(),
            ))
        };
        for screen in self.screens.iter().flatten() {
            for (key, value) in screen {
                encre_theme.screens.add(key.clone(), value.clone());
            }
        }
        for aria in self.aria.iter().flatten() {
            for (key, value) in aria {
                encre_theme.aria.add(key.clone(), value.clone());
            }
        }
        for color in self.colors.iter().flatten() {
            for (key, value) in color {
                encre_theme.colors.add(key.clone(), value.clone());
            }
        }
        Ok(encre_theme)
    }
}

impl EncrePreFlight {
    /// Convert this reset configuration into an Encre CSS preflight.
    pub fn get_encre_config(&self) -> Result<Preflight> {
        let mut encre_pf = encre_css::Config::default().preflight;
        match self {
            EncrePreFlight::Full {
                font_feature_settings_sans,
                font_variation_settings_sans,
                font_feature_settings_mono,
                font_variation_settings_mono,
                font_family_sans,
                font_family_mono,
            } => {
                encre_pf = Preflight::new_full();
                if let Some(value) = font_family_mono {
                    encre_pf = encre_pf.font_family_mono(Cow::Owned(value.clone()));
                }
                if let Some(value) = font_family_sans {
                    encre_pf = encre_pf.font_family_sans(Cow::Owned(value.clone()));
                }
                if let Some(value) = font_feature_settings_mono {
                    encre_pf = encre_pf.font_feature_settings_mono(Cow::Owned(value.clone()));
                }
                if let Some(value) = font_feature_settings_sans {
                    encre_pf = encre_pf.font_feature_settings_sans(Cow::Owned(value.clone()));
                }
                if let Some(value) = font_variation_settings_mono {
                    encre_pf = encre_pf.font_variation_settings_mono(Cow::Owned(value.clone()));
                }
                if let Some(value) = font_variation_settings_sans {
                    encre_pf = encre_pf.font_variation_settings_sans(Cow::Owned(value.clone()));
                }
            }
            EncrePreFlight::None => encre_pf = Preflight::new_none(),
            EncrePreFlight::Custom { customs } => {
                if let Some(customs) = customs {
                    encre_pf = Preflight::new_custom(Cow::Owned(customs.join("\n")));
                }
            }
        }
        Ok(encre_pf)
    }
}

/// Build an Encre CSS configuration from the optional Node-facing options.
///
/// The typography plugin is registered for every generated configuration.
pub fn generate_encre_config(options: Option<EncreConfig>) -> Result<encre_css::Config> {
    let mut config = encre_css::Config::default();
    if let Some(options) = options {
        let default_pf = EncrePreFlight::Full {
            font_feature_settings_sans: None,
            font_variation_settings_sans: None,
            font_feature_settings_mono: None,
            font_variation_settings_mono: None,
            font_family_sans: None,
            font_family_mono: None,
        };
        let pf = options.pre_flight.as_ref().unwrap_or(&default_pf);
        let default_theme = EncreTheme::default();
        let theme = options.theme.as_ref().unwrap_or(&default_theme);
        // 1. Pre Flight
        config.preflight = pf
            .get_encre_config()
            .map_err(|e| Error::from_reason(format!("Failed to parse preflight config: {e}")))?;
        // 2. Theme
        config.theme = theme
            .get_encre_config()
            .map_err(|e| Error::from_reason(format!("Failed to parse theme config: {e}")))?;
        // 3. Safe Lists
        for list in options.safe_list.iter().flatten() {
            config.safelist.add(Cow::Owned(list.clone()));
        }
        // 4. Layers
        for layer in options.layers.iter().flatten() {
            for (key, value) in layer {
                config.layers.add(key.clone(), *value);
            }
        }
        // 5. Shortcuts
        for shortcut in options.shortcuts.iter().flatten() {
            for (key, value) in shortcut {
                config.shortcuts.add(key.clone(), value.clone());
            }
        }
        // 6. Max Shortcut Depth
        let val = usize::try_from(options.max_shortcut_depth.unwrap_or(5))
            .map_err(|_| Error::from_reason("Max Shortcut Depth must be non-negative"))?;
        config.max_shortcut_depth = encre_css::config::MaxShortcutDepth::new(val);
        // 7. Extras
        for extra in options.extras.iter().flatten() {
            for (key, value) in extra {
                let json_str = serde_json::to_string(&value).map_err(|e| {
                    Error::from_reason(format!("Failed to serialize extra '{key}': {e}"))
                })?;
                // Deserialize explicitly into `toml::Table` so `toml::Value` doesn't treat it as a String
                let toml_table: toml::Table = serde_json::from_str(&json_str).map_err(|e| {
                    Error::from_reason(format!("Extra '{key}' must be an object/table: {e}"))
                })?;
                config
                    .extra
                    .add(key.clone(), toml::Value::Table(toml_table));
            }
        }
        let encre_plugins = options.plugins.unwrap_or_default();
        // plugin call point
        if encre_plugins.typography.unwrap() {
            typo::register(&mut config);
        }
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialized_config_uses_documented_defaults() {
        let config: EncreConfig = serde_json::from_str("{}").expect("default config");

        assert_eq!(config.safe_list, Some(Vec::<String>::new()));
        assert_eq!(config.theme.unwrap().dark_mode.as_deref(), Some("media"));
        assert_eq!(config.max_shortcut_depth, Some(5));
        assert_eq!(config.shortcuts, Some(Vec::new()));
        assert_eq!(config.layers, Some(Vec::new()));
        assert_eq!(config.extras, Some(Vec::new()));
    }

    #[test]
    fn full_preflight_accepts_omitted_font_overrides() {
        let config = EncrePreFlight::Full {
            font_feature_settings_sans: None,
            font_variation_settings_sans: None,
            font_feature_settings_mono: None,
            font_variation_settings_mono: None,
            font_family_sans: None,
            font_family_mono: None,
        }
        .get_encre_config();

        assert!(config.is_ok());
        assert!(generate_encre_config(None).is_ok());
    }

    #[test]
    fn custom_preflight_preserves_all_supplied_css() {
        let options = EncreConfig {
            pre_flight: Some(EncrePreFlight::Custom {
                customs: Some(vec![
                    "a { color: red; }".into(),
                    "b { color: blue; }".into(),
                ]),
            }),
            ..EncreConfig::default()
        };
        let config = generate_encre_config(Some(options)).expect("config");
        let css = encre_css::generate([], &config);

        assert!(css.contains("a { color: red; }"));
        assert!(css.contains("b { color: blue; }"));
    }

    #[test]
    fn negative_shortcut_depth_is_rejected() {
        let options = EncreConfig {
            max_shortcut_depth: Some(-1),
            ..EncreConfig::default()
        };

        let error = generate_encre_config(Some(options)).expect_err("negative depth");
        assert!(error.to_string().contains("non-negative"));
    }

    #[test]
    fn extras_must_be_json_objects() {
        let options = EncreConfig {
            extras: Some(vec![HashMap::from([(
                "custom".to_string(),
                serde_json::json!("not a table"),
            )])]),
            ..EncreConfig::default()
        };

        let error = generate_encre_config(Some(options)).expect_err("invalid extra");
        assert!(error.to_string().contains("must be an object/table"));
    }
}
