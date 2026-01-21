use crate::geometry::Polygon;
use rstar::RTree;

/// A spatial index for polygons based on an R-tree
pub struct SpatialIndex {
    tree: RTree<Polygon>,
}

impl SpatialIndex {
    /// Creates a new spatial index from a collection of polygons
    pub fn new(polygons: Vec<Polygon>) -> Self {
        Self {
            tree: RTree::bulk_load(polygons),
        }
    }

    /// Inserts a polygon into the index
    pub fn insert(&mut self, polygon: Polygon) {
        self.tree.insert(polygon);
    }

    /// Returns all polygons that might intersect with the given bounding box
    /// (Uses AABB intersection, so may contain false positives that should be checked with intersects_polygon)
    pub fn query_bbox(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<&Polygon> {
        let envelope = rstar::AABB::from_corners([min_x, min_y], [max_x, max_y]);
        self.tree
            .locate_in_envelope_intersecting(&envelope)
            .collect()
    }

    /// Returns all polygons that intersect with the given polygon
    pub fn query_intersecting(&self, polygon: &Polygon) -> Vec<&Polygon> {
        let (min_x, min_y, max_x, max_y) = polygon.bounding_box();
        let candidates = self.query_bbox(min_x, min_y, max_x, max_y);

        candidates
            .into_iter()
            .filter(|&candidate| candidate.intersects_polygon(polygon))
            .collect()
    }

    /// Returns the number of polygons in the index
    pub fn len(&self) -> usize {
        self.tree.size()
    }

    pub fn is_empty(&self) -> bool {
        self.tree.size() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point;

    fn create_square(x: f64, y: f64, size: f64) -> Polygon {
        let exterior = vec![
            Point::new(x, y),
            Point::new(x + size, y),
            Point::new(x + size, y + size),
            Point::new(x, y + size),
            Point::new(x, y),
        ];
        Polygon::new(exterior, vec![]).unwrap()
    }

    #[test]
    fn test_rtree_queries() {
        let p1 = create_square(0.0, 0.0, 10.0);
        let p2 = create_square(5.0, 5.0, 10.0); // Overlaps p1
        let p3 = create_square(20.0, 20.0, 10.0); // Disjoint

        let index = SpatialIndex::new(vec![p1, p2, p3]);
        assert_eq!(index.len(), 3);

        let query_poly = create_square(2.0, 2.0, 2.0);
        let results = index.query_intersecting(&query_poly);

        // p1 contains query_poly, so it intersects.
        // p2 overlaps query_poly if (2,2) to (4,4) overlaps (5,5) to (15,15)?
        // No, p2 starts at 5. Query is 2 to 4. Disjoint.
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].area(), 100.0); // Should be p1
    }
}
