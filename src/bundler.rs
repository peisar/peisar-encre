use crate::encre::CompileResult;
use lightningcss::{
    bundler::{Bundler, FileProvider},
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions},
};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use parcel_sourcemap::SourceMap;

#[napi]
/// Bundle a CSS entry file and its `@import` dependencies.
///
/// Paths are resolved relative to the process working directory.
pub fn css_bundler(
    entry: String,
    minify: Option<bool>,
    source_map: Option<bool>,
) -> Result<CompileResult> {
    let mf = minify.unwrap_or(false);
    let s_m = source_map.unwrap_or(false);
    let cwd = std::env::current_dir().unwrap_or(std::path::PathBuf::from("."));
    let entry_path = cwd.join(entry);
    // 1. Set up the file provider and bundler
    let fs = FileProvider::new();
    let mut bundler = Bundler::new(&fs, None, ParserOptions::default());
    // 2. Bundle the entry CSS file and all its @import dependencies
    let mut stylesheet = bundler
        .bundle(&entry_path)
        .map_err(|e| Error::from_reason(format!("CSS bundle error: {e}")))?;
    if mf {
        stylesheet
            .minify(MinifyOptions::default())
            .map_err(|e| Error::from_reason(format!("CSS minify error: {e}")))?;
    }
    let result = stylesheet
        .to_css(PrinterOptions {
            minify: mf,
            ..PrinterOptions::default()
        })
        .map_err(|e| Error::from_reason(format!("CSS print error: {e}")))?;
    let sm = if s_m {
        let mut map = SourceMap::new("/");
        let basename = entry_path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap();
        map.add_source(&basename);
        let _ = map.set_source_content(0, &result.code);
        Some(map)
    } else {
        None
    };
    let map_json = sm
        .map(|mut m| m.to_json(None))
        .transpose()
        .map_err(|e| Error::from_reason(format!("Source map serialization error: {e:?}")))?;
    Ok(CompileResult {
        css: result.code,
        map: map_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf, time::SystemTime};

    #[test]
    fn bundles_entry_css_and_can_minify() {
        let unique = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "peisar-encre-bundler-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir(&directory).expect("temporary directory");
        let entry = directory.join("entry.css");
        fs::write(&entry, ".card { color: red; }").expect("entry CSS");

        let result = css_bundler(
            entry.to_string_lossy().into_owned(),
            Some(true),
            Some(false),
        );

        let _ = fs::remove_dir_all(&directory);
        let result = result.expect("CSS bundle");
        assert_eq!(result.css, ".card{color:red}");
        assert!(result.map.is_none());
    }

    #[test]
    fn reports_missing_entry_file() {
        let missing = PathBuf::from(std::env::temp_dir())
            .join(format!("peisar-encre-missing-{}.css", std::process::id()));
        let error = css_bundler(missing.to_string_lossy().into_owned(), None, None)
            .err()
            .expect("missing entry");

        assert!(error.to_string().contains("CSS bundle error"));
    }
}
