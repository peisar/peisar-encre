use napi::bindgen_prelude::*;
use napi_derive::napi;
use parcel_sourcemap::SourceMap;

#[napi]
/// Create a serialized source map containing the supplied source content.
pub fn source_map(raw_css: String, file_name: Option<String>) -> Result<String> {
    let mut sm = SourceMap::new("/");
    if let Some(file_name) = file_name {
        sm.add_source(&file_name);
    }
    let _ = sm.set_source_content(0, &raw_css);
    let map_json = sm
        .to_json(None)
        .map_err(|e| Error::from_reason(format!("Source map serialization error: {e:?}")))?;
    Ok(map_json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_optional_source_name_and_content_in_json() {
        let json = source_map(
            ".card{color:red}".to_string(),
            Some("styles.css".to_string()),
        )
        .expect("source map");
        let map: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");

        assert_eq!(map["sources"][0], "styles.css");
        assert_eq!(map["sourcesContent"][0], ".card{color:red}");
    }
}
