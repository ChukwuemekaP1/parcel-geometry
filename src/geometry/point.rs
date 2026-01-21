use super::EPSILON;

/// A 2D point with floating-point coordinates
/// A 2D point coordinate with x and y values
#[derive(Debug, Clone, Copy)]
pub struct Point {
    /// The X coordinate (usually Easting)
    pub x: f64,
    /// The Y coordinate (usually Northing)
    pub y: f64,
}

impl Point {
    /// Creates a new point with the given coordinates
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::Point;
    ///
    /// let p = Point::new(3.0, 4.0);
    /// assert_eq!(p.x, 3.0);
    /// assert_eq!(p.y, 4.0);
    /// ```
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// Calculates the Euclidean distance to another point
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::Point;
    ///
    /// let p1 = Point::new(0.0, 0.0);
    /// let p2 = Point::new(3.0, 4.0);
    /// assert_eq!(p1.distance(&p2), 5.0);
    /// ```
    pub fn distance(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Checks if two points are approximately equal within epsilon tolerance
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::Point;
    ///
    /// let p1 = Point::new(1.0, 2.0);
    /// let p2 = Point::new(1.0 + 1e-11, 2.0);
    /// assert!(p1.approx_eq(&p2));
    /// ```
    pub fn approx_eq(&self, other: &Point) -> bool {
        (self.x - other.x).abs() < EPSILON && (self.y - other.y).abs() < EPSILON
    }
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.approx_eq(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_creation() {
        let p = Point::new(3.5, 7.2);
        assert_eq!(p.x, 3.5);
        assert_eq!(p.y, 7.2);
    }

    #[test]
    fn test_distance() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        assert_eq!(p1.distance(&p2), 5.0);

        let p3 = Point::new(1.0, 1.0);
        let p4 = Point::new(4.0, 5.0);
        assert_eq!(p3.distance(&p4), 5.0);
    }

    #[test]
    fn test_approx_eq() {
        let p1 = Point::new(1.0, 2.0);
        let p2 = Point::new(1.0, 2.0);
        assert!(p1.approx_eq(&p2));

        let p3 = Point::new(1.0, 2.0);
        let p4 = Point::new(1.0 + 1e-11, 2.0);
        assert!(p3.approx_eq(&p4));

        let p5 = Point::new(1.0, 2.0);
        let p6 = Point::new(1.1, 2.0);
        assert!(!p5.approx_eq(&p6));
    }

    #[test]
    fn test_partial_eq() {
        let p1 = Point::new(1.0, 2.0);
        let p2 = Point::new(1.0, 2.0);
        assert_eq!(p1, p2);

        let p3 = Point::new(1.0, 2.0);
        let p4 = Point::new(1.0 + 1e-11, 2.0);
        assert_eq!(p3, p4);
    }
}
