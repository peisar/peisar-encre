//! Rust bindings for generating, minifying, and bundling Encre CSS.
//!
//! The crate exposes configuration and compiler APIs used by the Node.js
//! native addon, alongside standalone CSS minification, bundling, and source
//! map helpers.

/// CSS bundling through Lightning CSS.
pub mod bundler;
/// Encre configuration types and conversion helpers.
pub mod config;
/// Stateful Encre CSS compiler.
pub mod encre;
/// CSS minification.
pub mod minify;
/// Source map generation.
pub mod source_map;
pub mod typo;
