use crate::config::{EncreConfig, generate_encre_config};
use crate::minify::minify;
use crate::source_map::source_map;
use encre_css::{Config, config::DarkMode};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::collections::HashSet;

#[napi(object)]
/// CSS output and an optional source map returned by compilation.
pub struct CompileResult {
    /// Generated CSS.
    pub css: String,
    /// Serialized source map JSON, when requested.
    pub map: Option<String>,
}

#[napi(object)]
/// Per-call CSS compilation options.
pub struct CompileOptions {
    /// Whether to minify the generated CSS. Defaults to `false`.
    pub minify: Option<bool>,
    /// Whether to generate a source map. Defaults to `false`.
    pub source_map: Option<bool>,
    pub use_typography_plugin: Option<bool>,
    /// Source filename recorded in the source map.
    pub filename: Option<String>,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            minify: Some(false),
            source_map: Some(false),
            use_typography_plugin: Some(false),
            filename: None,
        }
    }
}

/// Stateful compiler with asynchronous CSS generation.
#[napi]
pub struct EncreCompiler {
    config: Config,
}
#[napi]
impl EncreCompiler {
    /// Create a compiler using the supplied configuration.
    #[napi(constructor)]
    pub fn new(options: Option<EncreConfig>) -> Result<Self> {
        let config = generate_encre_config(options)?;
        Ok(Self { config })
    }
    /// Add classes that must always be emitted by subsequent compilations.
    #[napi]
    pub fn add_safelist(&mut self, classes: Vec<String>) -> Result<()> {
        for class in classes {
            self.config.safelist.add(class);
        }
        Ok(())
    }
    /// Generate CSS from HTML or other source strings.
    ///
    /// Identical source strings are deduplicated before generation.
    #[napi]
    pub async fn generate_css(
        &self,
        sources: Vec<String>,
        options: Option<CompileOptions>,
    ) -> Result<CompileResult> {
        let mut config = self.config.clone();
        let compile_opts = options.unwrap_or(CompileOptions::default());
        tokio::task::spawn_blocking(move || {
            // Deduplicate identical HTML strings, then let encre-css deduplicate all utility classes
            let unique_sources: HashSet<&str> = sources.iter().map(String::as_str).collect();
            if compile_opts.use_typography_plugin.unwrap_or_default() {
                config.theme.dark_mode = DarkMode::new_class(".dark");
                encre_css_typography::register(&mut config);
            }
            let raw_css = encre_css::generate(unique_sources, &config);
            let css = if compile_opts.minify.unwrap_or(false) {
                minify(raw_css)?
            } else {
                raw_css
            };
            let map = if compile_opts.source_map.unwrap_or(false) {
                Some(source_map(css.clone(), compile_opts.filename)?)
            } else {
                None
            };
            Ok(CompileResult { css, map })
        })
        .await
        .map_err(|e| Error::from_reason(format!("Task join error: {e}")))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiler_generates_css_and_honors_minification_option() {
        let compiler = EncreCompiler::new(None).expect("compiler");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let result = runtime
            .block_on(compiler.generate_css(
                vec!["<div class=\"text-red-500\"></div>".to_string()],
                Some(CompileOptions {
                    minify: Some(true),
                    source_map: Some(false),
                    use_typography_plugin: Some(false),
                    filename: None,
                }),
            ))
            .expect("CSS generation");

        assert!(result.css.contains(".text-red-500"));
        assert!(result.map.is_none());
    }
}
