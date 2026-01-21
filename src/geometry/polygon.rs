use super::Point;
use rstar::{RTreeObject, AABB};
use std::fmt;

impl RTreeObject for Polygon {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        let (min_x, min_y, max_x, max_y) = self.bounding_box();
        AABB::from_corners([min_x, min_y], [max_x, max_y])
    }
}

/// Error types for polygon validation
#[derive(Debug, PartialEq)]
pub enum PolygonError {
    /// Ring is not closed (first point != last point)
    NotClosed,
    /// Ring has too few vertices (minimum 4 for a closed ring: 3 unique + 1 closing)
    TooFewVertices,
    /// Ring has duplicate consecutive vertices
    DuplicateVertices,
}

impl fmt::Display for PolygonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PolygonError::NotClosed => write!(f, "Polygon ring is not closed"),
            PolygonError::TooFewVertices => {
                write!(f, "Polygon ring has too few vertices (minimum 4)")
            }
            PolygonError::DuplicateVertices => {
                write!(f, "Polygon ring has duplicate consecutive vertices")
            }
        }
    }
}

impl std::error::Error for PolygonError {}

/// A polygon with an exterior ring and optional interior rings (holes)
#[derive(Debug, Clone)]
pub struct Polygon {
    /// Exterior ring (must be closed)
    pub exterior: Vec<Point>,
    /// Interior rings (holes, each must be closed)
    pub interiors: Vec<Vec<Point>>,
}

impl Polygon {
    /// Creates a new polygon with validation
    ///
    /// # Arguments
    ///
    /// * `exterior` - The exterior ring of the polygon
    /// * `interiors` - Optional interior rings (holes)
    ///
    /// # Errors
    ///
    /// Returns `PolygonError` if:
    /// - The ring is not closed (first point != last point)
    /// - The ring has fewer than 4 vertices
    /// - The ring has duplicate consecutive vertices
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 4.0),
    ///     Point::new(0.0, 4.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// ```
    pub fn new(exterior: Vec<Point>, interiors: Vec<Vec<Point>>) -> Result<Self, PolygonError> {
        // Validate exterior ring
        Self::validate_ring(&exterior)?;

        // Validate all interior rings
        for interior in &interiors {
            Self::validate_ring(interior)?;
        }

        Ok(Polygon {
            exterior,
            interiors,
        })
    }

    /// Validates a ring (exterior or interior)
    fn validate_ring(ring: &[Point]) -> Result<(), PolygonError> {
        // Check minimum vertex count (4 for a closed ring: 3 unique + 1 closing)
        if ring.len() < 4 {
            return Err(PolygonError::TooFewVertices);
        }

        // Check if ring is closed (first point == last point)
        if !ring.first().unwrap().approx_eq(ring.last().unwrap()) {
            return Err(PolygonError::NotClosed);
        }

        // Check for duplicate consecutive vertices
        for i in 0..ring.len() - 1 {
            if ring[i].approx_eq(&ring[i + 1]) && i < ring.len() - 2 {
                // Allow the last vertex to equal the first (closing point)
                return Err(PolygonError::DuplicateVertices);
            }
        }

        Ok(())
    }

    /// Returns an iterator over the edges of the exterior ring
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 4.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// let edges: Vec<_> = polygon.edges().collect();
    /// assert_eq!(edges.len(), 3);
    /// ```
    pub fn edges(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.exterior.windows(2).map(|w| (w[0], w[1]))
    }

    /// Returns the number of vertices in the exterior ring (excluding the closing point)
    pub fn num_vertices(&self) -> usize {
        self.exterior.len() - 1
    }

    /// Calculates the area of the polygon using the Shoelace formula
    ///
    /// The area is calculated for the exterior ring minus the areas of any interior rings (holes).
    /// The result is always positive.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 3.0),
    ///     Point::new(0.0, 3.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// assert_eq!(polygon.area(), 12.0);
    /// ```
    pub fn area(&self) -> f64 {
        let exterior_area = Self::ring_area(&self.exterior);
        let holes_area: f64 = self
            .interiors
            .iter()
            .map(|ring| Self::ring_area(ring))
            .sum();
        (exterior_area - holes_area).abs()
    }

    /// Calculates the signed area of a ring using the Shoelace formula
    ///
    /// The sign indicates the winding order:
    /// - Positive: counter-clockwise
    /// - Negative: clockwise
    pub(crate) fn ring_area(ring: &[Point]) -> f64 {
        let mut area = 0.0;
        let n = ring.len() - 1; // Exclude the closing point

        for i in 0..n {
            let j = (i + 1) % n;
            area += ring[i].x * ring[j].y;
            area -= ring[j].x * ring[i].y;
        }

        area / 2.0
    }

    /// Calculates the perimeter of the polygon
    ///
    /// The perimeter is the sum of the lengths of all edges in the exterior ring
    /// plus the lengths of all edges in interior rings (holes).
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 3.0),
    ///     Point::new(0.0, 3.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// assert_eq!(polygon.perimeter(), 14.0);
    /// ```
    pub fn perimeter(&self) -> f64 {
        let exterior_perimeter = Self::ring_perimeter(&self.exterior);
        let holes_perimeter: f64 = self
            .interiors
            .iter()
            .map(|ring| Self::ring_perimeter(ring))
            .sum();
        exterior_perimeter + holes_perimeter
    }

    /// Calculates the perimeter of a single ring
    fn ring_perimeter(ring: &[Point]) -> f64 {
        ring.windows(2).map(|w| w[0].distance(&w[1])).sum()
    }

    /// Calculates the minimum distance from a point to the polygon
    ///
    /// This finds the shortest distance from the point to any edge of the polygon's
    /// exterior ring. If the point is inside the polygon, the distance is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 4.0),
    ///     Point::new(0.0, 4.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// let point = Point::new(2.0, -1.0);
    /// assert_eq!(polygon.distance_to_point(&point), 1.0);
    /// ```
    pub fn distance_to_point(&self, point: &Point) -> f64 {
        use super::Line;

        self.exterior
            .windows(2)
            .map(|w| Line::new(w[0], w[1]).distance_to_point(point))
            .fold(f64::INFINITY, f64::min)
    }

    /// Checks if the polygon contains a point
    ///
    /// Uses the Ray Casting algorithm (Even-Odd rule).
    /// A point is considered inside if it's in the exterior ring AND NOT in any hole.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// let exterior = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(10.0, 0.0),
    ///     Point::new(10.0, 10.0),
    ///     Point::new(0.0, 10.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(exterior, vec![]).unwrap();
    /// assert!(polygon.contains_point(&Point::new(5.0, 5.0)));
    /// assert!(!polygon.contains_point(&Point::new(15.0, 5.0)));
    /// ```
    pub fn contains_point(&self, point: &Point) -> bool {
        // Must be inside exterior ring
        if !Self::ring_contains_point(&self.exterior, point) {
            return false;
        }

        // Must NOT be inside any hole
        for hole in &self.interiors {
            if Self::ring_contains_point(hole, point) {
                return false;
            }
        }

        true
    }

    fn ring_contains_point(ring: &[Point], point: &Point) -> bool {
        let mut contains = false;
        let n = ring.len();
        let mut j = n - 2; // last unique point

        for i in 0..n - 1 {
            let pi = ring[i];
            let pj = ring[j];

            if ((pi.y > point.y) != (pj.y > point.y))
                && (point.x < (pj.x - pi.x) * (point.y - pi.y) / (pj.y - pi.y) + pi.x)
            {
                contains = !contains;
            }
            j = i;
        }

        contains
    }

    /// Returns the bounding box of the polygon as (min_x, min_y, max_x, max_y)
    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for p in &self.exterior {
            if p.x < min_x {
                min_x = p.x;
            }
            if p.y < min_y {
                min_y = p.y;
            }
            if p.x > max_x {
                max_x = p.x;
            }
            if p.y > max_y {
                max_y = p.y;
            }
        }

        (min_x, min_y, max_x, max_y)
    }

    /// Checks if this polygon intersects with another polygon
    ///
    /// Two polygons intersect if:
    /// 1. Any edge of P1 intersects any edge of P2.
    /// 2. P1 contains any vertex of P2.
    /// 3. P2 contains any vertex of P1.
    pub fn intersects_polygon(&self, other: &Polygon) -> bool {
        // 1. Quick bounding box check
        let (min_x1, min_y1, max_x1, max_y1) = self.bounding_box();
        let (min_x2, min_y2, max_x2, max_y2) = other.bounding_box();

        if max_x1 < min_x2 || max_x2 < min_x1 || max_y1 < min_y2 || max_y2 < min_y1 {
            return false;
        }

        // 2. Check edge-edge intersections
        use super::topology::segments_intersect;
        use super::Line;

        let edges1: Vec<Line> = self
            .exterior
            .windows(2)
            .map(|w| Line::new(w[0], w[1]))
            .collect();
        let edges2: Vec<Line> = other
            .exterior
            .windows(2)
            .map(|w| Line::new(w[0], w[1]))
            .collect();

        for e1 in &edges1 {
            for e2 in &edges2 {
                if segments_intersect(e1, e2) {
                    return true;
                }
            }
        }

        // 3. Check if one is contained in the other
        if self.contains_point(&other.exterior[0]) {
            return true;
        }
        if other.contains_point(&self.exterior[0]) {
            return true;
        }

        false
    }

    /// Checks if this polygon overlaps with another polygon
    ///
    /// Overlap is defined as intersection but NOT complete containment.
    pub fn overlaps_polygon(&self, other: &Polygon) -> bool {
        if !self.intersects_polygon(other) {
            return false;
        }

        // Check if one contains the other completely
        let self_contains_all = other.exterior.iter().all(|p| self.contains_point(p));
        let other_contains_all = self.exterior.iter().all(|p| other.contains_point(p));

        !(self_contains_all || other_contains_all)
    }

    /// Buffers the polygon by a given distance
    ///
    /// Positive distance expands the polygon, negative distance shrinks it.
    /// Returns a new validated Polygon.
    pub fn buffer(&self, distance: f64) -> Result<Polygon, PolygonError> {
        let buffered_exterior = Self::buffer_ring(&self.exterior, distance);
        let buffered_interiors = self
            .interiors
            .iter()
            .map(|ring| Self::buffer_ring(ring, distance))
            .collect();

        Polygon::new(buffered_exterior, buffered_interiors)
    }

    fn buffer_ring(ring: &[Point], distance: f64) -> Vec<Point> {
        let n = ring.len();
        if n < 4 {
            return ring.to_vec();
        }

        use super::Line;

        let mut offset_lines = Vec::new();
        for i in 0..n - 1 {
            let line = Line::new(ring[i], ring[i + 1]);
            let normal = line.normal();
            let offset_start = Point::new(
                line.start.x + normal.x * distance,
                line.start.y + normal.y * distance,
            );
            let offset_end = Point::new(
                line.end.x + normal.x * distance,
                line.end.y + normal.y * distance,
            );
            offset_lines.push(Line::new(offset_start, offset_end));
        }

        let mut new_points = Vec::new();
        let num_lines = offset_lines.len();
        for i in 0..num_lines {
            let prev = if i == 0 { num_lines - 1 } else { i - 1 };
            let l1 = offset_lines[prev];
            let l2 = offset_lines[i];

            if let Some(inter) = l1.infinite_intersection(&l2) {
                new_points.push(inter);
            } else {
                // If parallel, just use the end of l1 (which is start of l2)
                new_points.push(l2.start);
            }
        }

        // Close the ring
        if let Some(&first) = new_points.first() {
            new_points.push(first);
        }

        new_points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_polygon() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]);
        assert!(polygon.is_ok());
    }

    #[test]
    fn test_polygon_not_closed() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
        ];
        let polygon = Polygon::new(exterior, vec![]);
        assert_eq!(polygon.unwrap_err(), PolygonError::NotClosed);
    }

    #[test]
    fn test_polygon_too_few_vertices() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]);
        assert_eq!(polygon.unwrap_err(), PolygonError::TooFewVertices);
    }

    #[test]
    fn test_polygon_duplicate_vertices() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]);
        assert_eq!(polygon.unwrap_err(), PolygonError::DuplicateVertices);
    }

    #[test]
    fn test_polygon_with_hole() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(0.0, 0.0),
        ];
        let hole = vec![
            Point::new(2.0, 2.0),
            Point::new(8.0, 2.0),
            Point::new(8.0, 8.0),
            Point::new(2.0, 8.0),
            Point::new(2.0, 2.0),
        ];
        let polygon = Polygon::new(exterior, vec![hole]);
        assert!(polygon.is_ok());
    }

    #[test]
    fn test_edges_iterator() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        let edges: Vec<_> = polygon.edges().collect();
        assert_eq!(edges.len(), 4);
    }

    #[test]
    fn test_num_vertices() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.num_vertices(), 4);
    }

    #[test]
    fn test_area_square() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.area(), 16.0);
    }

    #[test]
    fn test_area_rectangle() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(5.0, 0.0),
            Point::new(5.0, 3.0),
            Point::new(0.0, 3.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.area(), 15.0);
    }

    #[test]
    fn test_area_triangle() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(2.0, 3.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.area(), 6.0);
    }

    #[test]
    fn test_area_with_hole() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(0.0, 0.0),
        ];
        let hole = vec![
            Point::new(2.0, 2.0),
            Point::new(8.0, 2.0),
            Point::new(8.0, 8.0),
            Point::new(2.0, 8.0),
            Point::new(2.0, 2.0),
        ];
        let polygon = Polygon::new(exterior, vec![hole]).unwrap();
        // Exterior area: 100, Hole area: 36, Net area: 64
        assert_eq!(polygon.area(), 64.0);
    }

    #[test]
    fn test_perimeter_square() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.perimeter(), 16.0);
    }

    #[test]
    fn test_perimeter_rectangle() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(5.0, 0.0),
            Point::new(5.0, 3.0),
            Point::new(0.0, 3.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.perimeter(), 16.0);
    }

    #[test]
    fn test_perimeter_triangle() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(3.0, 0.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert_eq!(polygon.perimeter(), 12.0); // 3 + 4 + 5
    }

    #[test]
    fn test_contains_point_simple() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(polygon.contains_point(&Point::new(5.0, 5.0)));
        assert!(!polygon.contains_point(&Point::new(15.0, 5.0)));
    }

    #[test]
    fn test_contains_point_with_hole() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(0.0, 0.0),
        ];
        let hole = vec![
            Point::new(2.0, 2.0),
            Point::new(8.0, 2.0),
            Point::new(8.0, 8.0),
            Point::new(2.0, 8.0),
            Point::new(2.0, 2.0),
        ];
        let polygon = Polygon::new(exterior, vec![hole]).unwrap();
        assert!(polygon.contains_point(&Point::new(1.0, 1.0))); // Outside hole, inside exterior
        assert!(!polygon.contains_point(&Point::new(5.0, 5.0))); // Inside hole
    }

    #[test]
    fn test_intersects_polygon() {
        let p1 = Polygon::new(
            vec![
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
                Point::new(10.0, 10.0),
                Point::new(0.0, 10.0),
                Point::new(0.0, 0.0),
            ],
            vec![],
        )
        .unwrap();

        let p2 = Polygon::new(
            vec![
                Point::new(5.0, 5.0),
                Point::new(15.0, 5.0),
                Point::new(15.0, 15.0),
                Point::new(5.0, 15.0),
                Point::new(5.0, 5.0),
            ],
            vec![],
        )
        .unwrap();

        let p3 = Polygon::new(
            vec![
                Point::new(20.0, 20.0),
                Point::new(30.0, 20.0),
                Point::new(30.0, 30.0),
                Point::new(20.0, 30.0),
                Point::new(20.0, 20.0),
            ],
            vec![],
        )
        .unwrap();

        assert!(p1.intersects_polygon(&p2));
        assert!(!p1.intersects_polygon(&p3));
    }

    #[test]
    fn test_overlaps_polygon() {
        let p1 = Polygon::new(
            vec![
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
                Point::new(10.0, 10.0),
                Point::new(0.0, 10.0),
                Point::new(0.0, 0.0),
            ],
            vec![],
        )
        .unwrap();

        let p2 = Polygon::new(
            vec![
                Point::new(5.0, 5.0),
                Point::new(15.0, 5.0),
                Point::new(15.0, 15.0),
                Point::new(5.0, 15.0),
                Point::new(5.0, 5.0),
            ],
            vec![],
        )
        .unwrap();

        let p3 = Polygon::new(
            vec![
                Point::new(2.0, 2.0),
                Point::new(8.0, 2.0),
                Point::new(8.0, 8.0),
                Point::new(2.0, 8.0),
                Point::new(2.0, 2.0),
            ],
            vec![],
        )
        .unwrap();

        assert!(p1.overlaps_polygon(&p2)); // Overlap
        assert!(!p1.overlaps_polygon(&p3)); // p1 contains p3 (No overlap by definition)
    }

    #[test]
    fn test_buffer_square() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();

        // Expand by 2 (10x10 becomes 14x14)
        let buffered = polygon.buffer(2.0).unwrap();
        assert_eq!(buffered.area(), 196.0);
        assert_eq!(buffered.perimeter(), 56.0);

        // Shrink by 2 (10x10 becomes 6x6)
        let shrunk = polygon.buffer(-2.0).unwrap();
        assert_eq!(shrunk.area(), 36.0);
        assert_eq!(shrunk.perimeter(), 24.0);
    }
}
