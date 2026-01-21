//! GIS Engine - A production-ready Rust library for land parcel overlap and boundary analysis
//!
//! This library provides:
//! - Geometry primitives (Point, Line, Polygon)
//! - Computational geometry operations
//! - Spatial indexing (R-trees)
//! - GeoJSON and WKT parsing
//! - CLI tooling
//! - Node.js FFI bindings

pub mod cli;
#[cfg(feature = "ffi")]
pub mod ffi;
pub mod geometry;
pub mod index;
pub mod parser;

// Re-export commonly used types
pub use geometry::{Line, Point, Polygon};
pub use index::SpatialIndex;
pub use parser::{parse_geojson, parse_wkt};
