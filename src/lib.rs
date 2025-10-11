//! OTO - One To One format converter library
//!
//! Convert between YAML, JSON, and XML formats with order preservation and comment support.
//!
//! # Examples
//!
//! ```no_run
//! use oto::{Format, ConversionOptions, convert};
//!
//! let json_input = r#"{"name": "Alice", "age": 30}"#;
//! let options = ConversionOptions {
//!     from_format: Format::Json,
//!     to_format: Format::Yaml,
//!     pretty: true,
//!     minify: false,
//!     process_comments: false,
//! };
//!
//! let (yaml_output, warnings) = convert(json_input, options).unwrap();
//! println!("{}", yaml_output);
//! ```

// Public modules
pub mod cli;
pub mod formats;
pub mod comments;
pub mod warnings;
pub mod converter;
pub mod error;

// WebAssembly bindings (optional, enabled with "wasm" feature)
#[cfg(feature = "wasm")]
pub mod wasm;

// Re-exports for convenience
pub use error::{OtoError, Result};
pub use formats::Format;
pub use converter::{convert, ConversionOptions};
pub use warnings::{Warning, WarningCollector};
pub use comments::{Comment, CommentMap};

