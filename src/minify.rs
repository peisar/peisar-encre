use lightningcss::printer::PrinterOptions;
use lightningcss::stylesheet::{MinifyOptions, ParserOptions, StyleSheet};
use napi::bindgen_prelude::*;
use napi_derive::napi;

#[napi]
/// Parse and minify a CSS stylesheet.
pub fn minify(raw_css: String) -> Result<String> {
    let parser_opts = ParserOptions::default();
    let mut stylesheet = StyleSheet::parse(&raw_css, parser_opts)
        .map_err(|e| Error::from_reason(format!("CSS parse error: {e}")))?;
    stylesheet
        .minify(MinifyOptions::default())
        .map_err(|e| Error::from_reason(format!("CSS minify error: {e}")))?;
    let printer_opts = PrinterOptions {
        minify: true,
        ..PrinterOptions::default()
    };
    let res = stylesheet
        .to_css(printer_opts)
        .map_err(|e| Error::from_reason(format!("CSS print error: {e}")))?;
    Ok(res.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minifies_valid_css() {
        let result = minify(".card { color: red; margin: 0px; }".to_string()).expect("valid CSS");

        assert_eq!(result, ".card{color:red;margin:0}");
    }

    #[test]
    fn reports_invalid_css() {
        let error = minify(".card[ { color: red; }".to_string()).expect_err("invalid CSS");
        assert!(error.to_string().contains("CSS parse error"));
    }
}
