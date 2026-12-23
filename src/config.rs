use encre_css::Preflight;
use encre_css::config::DarkMode;
use napi_derive::napi;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;

#[napi(object)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EncreTheme {
    #[serde(default = "default_dark_mode")]
    pub dark_mode: String,
    #[serde(default = "default_screens")]
    pub screens: Vec<HashMap<String, String>>,
    #[serde(default = "default_containers")]
    pub containers: Vec<HashMap<String, String>>,
    #[serde(default = "default_colors")]
    pub colors: Vec<HashMap<String, String>>,
    #[serde(default = "default_aria")]
    pub aria: Vec<HashMap<String, String>>,
}
fn default_dark_mode() -> String {
    "media".to_string()
}
fn default_screens() -> Vec<HashMap<String, String>> {
    Vec::new()
}
fn default_containers() -> Vec<HashMap<String, String>> {
    Vec::new()
}
fn default_colors() -> Vec<HashMap<String, String>> {
    Vec::new()
}
fn default_aria() -> Vec<HashMap<String, String>> {
    Vec::new()
}

#[napi]
#[derive(Debug, Clone)]
pub enum EncrePreFlight {
    Full {
        font_feature_settings_sans: Option<String>,
        font_variation_settings_sans: Option<String>,
        font_feature_settings_mono: Option<String>,
        font_variation_settings_mono: Option<String>,
        font_family_sans: Option<String>,
        font_family_mono: Option<String>,
    },
    None,
    Custom {
        customs: Option<Vec<String>>,
    },
}

impl EncreTheme {
    pub fn get_encre_config(&self) -> Result<encre_css::Config, String> {
        let mut encre_config = encre_css::Config::default();
        encre_config.theme.dark_mode = if self.dark_mode == "media" {
            DarkMode::Media
        } else {
            DarkMode::new_class(Cow::Owned(self.dark_mode.to_owned()))
        };
        if !self.screens.is_empty() {
            for screen in &self.screens {
                for (key, value) in screen {
                    encre_config.theme.screens.add(key.clone(), value.clone());
                }
            }
        }
        if !self.aria.is_empty() {
            for screen in &self.aria {
                for (key, value) in screen {
                    encre_config.theme.aria.add(key.clone(), value.clone());
                }
            }
        }
        if !self.colors.is_empty() {
            for color in &self.colors {
                for (key, value) in color {
                    encre_config.theme.colors.add(key.clone(), value.clone());
                }
            }
        }
        Ok(encre_config)
    }
}

impl EncrePreFlight {
    pub fn get_encre_config(&self) -> Result<encre_css::Config, String> {
        let mut encre_config = encre_css::Config::default();
        match self {
            EncrePreFlight::Full {
                font_feature_settings_sans,
                font_variation_settings_sans,
                font_feature_settings_mono,
                font_variation_settings_mono,
                font_family_sans,
                font_family_mono,
            } => {
                encre_config.preflight = Preflight::new_full()
                    .font_family_mono(Cow::Owned(font_family_mono.as_ref().unwrap().clone()))
                    .font_family_sans(Cow::Owned(font_family_sans.as_ref().unwrap().clone()))
                    .font_feature_settings_mono(Cow::Owned(
                        font_feature_settings_mono.as_ref().unwrap().clone(),
                    ))
                    .font_feature_settings_sans(Cow::Owned(
                        font_feature_settings_sans.as_ref().unwrap().clone(),
                    ))
                    .font_variation_settings_mono(Cow::Owned(
                        font_variation_settings_mono.as_ref().unwrap().clone(),
                    ))
                    .font_variation_settings_sans(Cow::Owned(
                        font_variation_settings_sans.as_ref().unwrap().clone(),
                    ))
            }
            EncrePreFlight::None => encre_config.preflight = Preflight::new_none(),
            EncrePreFlight::Custom { customs } => {
                for custom in customs.clone().unwrap_or(Vec::new()) {
                    encre_config.preflight = Preflight::new_custom(Cow::Owned(custom.to_owned()))
                }
            }
        }
        Ok(encre_config)
    }
}
