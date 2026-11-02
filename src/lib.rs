//! # Joaju Wireframe
//!
//! Declarative UI wireframes and mockups engine for Typst and SVG output.

/// Canonical SemVer version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod parser;
pub mod render;

pub use parser::{parse_widget, parse_wireframe, Widget, WireframeRow};
pub use render::{render_wireframe_svg, render_wireframe_typst};
