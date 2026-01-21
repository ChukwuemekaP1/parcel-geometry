//! Spatial indexing for high-performance geometric queries
//!
//! This module provides a spatial index built on an R-tree,
//! allowing for efficient overlap and containment queries across large sets of polygons.

pub mod rtree_index;

pub use rtree_index::SpatialIndex;
