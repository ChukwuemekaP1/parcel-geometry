//! Parsing module for geospatial data formats
//!
//! This module provides parsers for:
//! - GeoJSON
//! - WKT (Well-Known Text)
//!
//! All parsers output validated `Polygon` structures.

pub mod geojson;
pub mod wkt;

pub use geojson::parse_geojson;
pub use wkt::parse_wkt;
