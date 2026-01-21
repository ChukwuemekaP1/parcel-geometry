//! Geometry primitives module
//!
//! This module provides the foundational geometric types for the GIS engine:
//! - `Point`: 2D point with floating-point coordinates
//! - `Line`: Line segment defined by two points
//! - `Polygon`: Closed polygon with exterior ring and optional interior rings (holes)

pub mod line;
pub mod point;
pub mod polygon;
pub mod topology;

pub use line::{Line, Orientation};
pub use point::Point;
pub use polygon::{Polygon, PolygonError};

/// Epsilon value for floating-point comparisons
pub const EPSILON: f64 = 1e-10;
