use encre_css::Config;
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::collections::HashSet;

#[napi(object)]
pub struct EncreGenerateOptions<'env> {
    pub config: Option<Unknown<'env>>,
    pub config_path: Option<String>,
    pub safelist: Option<Vec<String>>,
    pub disable_preflight: Option<bool>,
}
fn build_config(env: &Env, options: Option<EncreGenerateOptions>) -> Result<Config> {
    let Some(opts) = options else {
        return Ok(Config::default());
    };
    let mut config: Config = if let Some(js_config) = opts.config {
        // 1. Convert JS object to serde_json::Value
        let mut json_val: serde_json::Value = env
            .from_js_value(js_config)
            .map_err(|e| Error::from_reason(format!("Invalid config object: {e}")))?;
        // 2. Pull out `extra` before deserializing `Config` (avoids tuple struct Extra error)
        let extra_map = json_val.as_object_mut().and_then(|obj| obj.remove("extra"));

        // 3. Deserialize the rest of `Config` (`theme`, `shortcuts`, `safelist`, etc.)
        let mut cfg: Config = serde_json::from_value(json_val)
            .map_err(|e| Error::from_reason(format!("Invalid config fields: {e}")))?;

        // 4. Populate `cfg.extra` cleanly via `.add()`
        if let Some(serde_json::Value::Object(extras)) = extra_map {
            for (key, val) in extras {
                let json_str = serde_json::to_string(&val).map_err(|e| {
                    Error::from_reason(format!("Failed to serialize extra '{key}': {e}"))
                })?;

                // Deserialize explicitly into `toml::Table` so `toml::Value` doesn't treat it as a String
                let toml_table: toml::Table = serde_json::from_str(&json_str).map_err(|e| {
                    Error::from_reason(format!("Extra '{key}' must be an object/table: {e}"))
                })?;

                cfg.extra.add(key, toml::Value::Table(toml_table));
            }
        }

        cfg
    } else if let Some(path) = opts.config_path {
        Config::from_file(&path)
            .map_err(|e| Error::from_reason(format!("Failed to load config file: {e}")))?
    } else {
        Config::default()
    };
    if let Some(safelist) = opts.safelist {
        for class in safelist {
            config.safelist.add(class);
        }
    }

    if opts.disable_preflight.unwrap_or(false) {
        config.preflight = encre_css::preflight::Preflight::None;
    }
    // Toggle official plugins
    encre_css_typography::register(&mut config);

    Ok(config)
}

/// Stateful compiler with async CSS generation
#[napi]
pub struct EncreCompiler {
    config: Config,
}
#[napi]
impl EncreCompiler {
    #[napi(constructor)]
    pub fn new(env: Env, options: Option<EncreGenerateOptions>) -> Result<Self> {
        let config = build_config(&env, options)?;
        Ok(Self { config })
    }
    #[napi]
    pub fn add_safelist(&mut self, classes: Vec<String>) -> Result<()> {
        for class in classes {
            self.config.safelist.add(class);
        }
        Ok(())
    }
    #[napi]
    pub async fn generate_css(&self, sources: Vec<String>) -> Result<String> {
        let config = self.config.clone();
        tokio::task::spawn_blocking(move || {
            // Deduplicate identical HTML strings, then let encre-css deduplicate all utility classes
            let unique_sources: HashSet<&str> = sources.iter().map(String::as_str).collect();
            let raw_css = encre_css::generate(unique_sources, &config);
            Ok(raw_css)
        })
        .await
        .map_err(|e| Error::from_reason(format!("Task join error: {e}")))?
    }
}
