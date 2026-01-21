use super::{Line, Point, Polygon};

/// Checks if two line segments intersect
///
/// Returns `true` if the line segments intersect (including touching at endpoints)
pub fn segments_intersect(l1: &Line, l2: &Line) -> bool {
    // Check if bounding boxes overlap first (quick rejection)
    let l1_min_x = l1.start.x.min(l1.end.x);
    let l1_max_x = l1.start.x.max(l1.end.x);
    let l1_min_y = l1.start.y.min(l1.end.y);
    let l1_max_y = l1.start.y.max(l1.end.y);

    let l2_min_x = l2.start.x.min(l2.end.x);
    let l2_max_x = l2.start.x.max(l2.end.x);
    let l2_min_y = l2.start.y.min(l2.end.y);
    let l2_max_y = l2.start.y.max(l2.end.y);

    if l1_max_x < l2_min_x || l2_max_x < l1_min_x || l1_max_y < l2_min_y || l2_max_y < l1_min_y {
        return false;
    }

    // Use orientation test
    let o1 = Line::orientation(l1.start, l1.end, l2.start);
    let o2 = Line::orientation(l1.start, l1.end, l2.end);
    let o3 = Line::orientation(l2.start, l2.end, l1.start);
    let o4 = Line::orientation(l2.start, l2.end, l1.end);

    // General case: different orientations
    if o1 != o2 && o3 != o4 {
        return true;
    }

    // Special cases: collinear points
    use super::line::Orientation;

    // l1 and l2.start are collinear and l2.start lies on l1
    if o1 == Orientation::Collinear && on_segment(&l1.start, &l2.start, &l1.end) {
        return true;
    }

    // l1 and l2.end are collinear and l2.end lies on l1
    if o2 == Orientation::Collinear && on_segment(&l1.start, &l2.end, &l1.end) {
        return true;
    }

    // l2 and l1.start are collinear and l1.start lies on l2
    if o3 == Orientation::Collinear && on_segment(&l2.start, &l1.start, &l2.end) {
        return true;
    }

    // l2 and l1.end are collinear and l1.end lies on l2
    if o4 == Orientation::Collinear && on_segment(&l2.start, &l1.end, &l2.end) {
        return true;
    }

    false
}

/// Checks if point q lies on line segment pr (given they are collinear)
fn on_segment(p: &Point, q: &Point, r: &Point) -> bool {
    q.x <= p.x.max(r.x) && q.x >= p.x.min(r.x) && q.y <= p.y.max(r.y) && q.y >= p.y.min(r.y)
}

impl Polygon {
    /// Checks if the polygon has any self-intersections
    ///
    /// Returns `true` if any non-adjacent edges of the polygon intersect
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Polygon};
    ///
    /// // Valid polygon (no self-intersection)
    /// let valid = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(4.0, 4.0),
    ///     Point::new(0.0, 4.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(valid, vec![]).unwrap();
    /// assert!(!polygon.has_self_intersection());
    ///
    /// // Invalid polygon (self-intersection - bowtie shape)
    /// let invalid = vec![
    ///     Point::new(0.0, 0.0),
    ///     Point::new(4.0, 4.0),
    ///     Point::new(4.0, 0.0),
    ///     Point::new(0.0, 4.0),
    ///     Point::new(0.0, 0.0),
    /// ];
    /// let polygon = Polygon::new(invalid, vec![]).unwrap();
    /// assert!(polygon.has_self_intersection());
    /// ```
    pub fn has_self_intersection(&self) -> bool {
        let edges: Vec<Line> = self
            .exterior
            .windows(2)
            .map(|w| Line::new(w[0], w[1]))
            .collect();

        // Check all pairs of non-adjacent edges
        for i in 0..edges.len() {
            for j in (i + 2)..edges.len() {
                // Skip if edges share a vertex (adjacent or closing edge)
                if (j == edges.len() - 1 && i == 0) || j == i + 1 {
                    continue;
                }

                if segments_intersect(&edges[i], &edges[j]) {
                    // Check if it's just a shared endpoint
                    let shared_endpoint = edges[i].start.approx_eq(&edges[j].start)
                        || edges[i].start.approx_eq(&edges[j].end)
                        || edges[i].end.approx_eq(&edges[j].start)
                        || edges[i].end.approx_eq(&edges[j].end);

                    if !shared_endpoint {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Determines the winding order of the exterior ring
    ///
    /// Returns `true` if counter-clockwise, `false` if clockwise
    ///
    /// Uses the signed area to determine winding order:
    /// - Positive area = counter-clockwise
    /// - Negative area = clockwise
    pub fn is_counter_clockwise(&self) -> bool {
        Self::ring_area(&self.exterior) > 0.0
    }

    /// Validates the topology of the polygon
    ///
    /// Checks for:
    /// - Self-intersections
    /// - Proper winding order (exterior should be counter-clockwise, holes clockwise)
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
    /// assert!(polygon.is_topologically_valid());
    /// ```
    pub fn is_topologically_valid(&self) -> bool {
        // Check for self-intersections
        if self.has_self_intersection() {
            return false;
        }

        // Check winding order of holes
        for hole in &self.interiors {
            let hole_area = Self::ring_area(hole);
            // Holes should have opposite winding to exterior
            if (hole_area > 0.0) == (Self::ring_area(&self.exterior) > 0.0) {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segments_intersect_crossing() {
        let l1 = Line::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0));
        let l2 = Line::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0));
        assert!(segments_intersect(&l1, &l2));
    }

    #[test]
    fn test_segments_no_intersect() {
        let l1 = Line::new(Point::new(0.0, 0.0), Point::new(1.0, 1.0));
        let l2 = Line::new(Point::new(2.0, 2.0), Point::new(3.0, 3.0));
        assert!(!segments_intersect(&l1, &l2));
    }

    #[test]
    fn test_no_self_intersection() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(!polygon.has_self_intersection());
    }

    #[test]
    fn test_self_intersection_bowtie() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(4.0, 0.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(polygon.has_self_intersection());
    }

    #[test]
    fn test_winding_order_ccw() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(polygon.is_counter_clockwise());
    }

    #[test]
    fn test_winding_order_cw() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(0.0, 4.0),
            Point::new(4.0, 4.0),
            Point::new(4.0, 0.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(!polygon.is_counter_clockwise());
    }

    #[test]
    fn test_topologically_valid() {
        let exterior = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 0.0),
            Point::new(4.0, 4.0),
            Point::new(0.0, 4.0),
            Point::new(0.0, 0.0),
        ];
        let polygon = Polygon::new(exterior, vec![]).unwrap();
        assert!(polygon.is_topologically_valid());
    }
}
