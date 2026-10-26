//! # Joaju Wireframe
//!
//! Declarative UI wireframes and mockups engine for Typst and SVG output.

pub mod parser;
pub mod render;

pub use parser::{parse_widget, parse_wireframe, Widget, WireframeRow};
pub use render::{render_wireframe_svg, render_wireframe_typst};
