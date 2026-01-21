use super::Point;

/// A line segment defined by two points
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}

/// Orientation of three ordered points
#[derive(Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Points are collinear (on the same line)
    Collinear,
    /// Points form a clockwise turn
    Clockwise,
    /// Points form a counter-clockwise turn
    CounterClockwise,
}

impl Line {
    /// Creates a new line segment from two points
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Line};
    ///
    /// let p1 = Point::new(0.0, 0.0);
    /// let p2 = Point::new(3.0, 4.0);
    /// let line = Line::new(p1, p2);
    /// assert_eq!(line.length(), 5.0);
    /// ```
    pub fn new(start: Point, end: Point) -> Self {
        Line { start, end }
    }

    /// Calculates the length of the line segment
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Line};
    ///
    /// let line = Line::new(Point::new(0.0, 0.0), Point::new(3.0, 4.0));
    /// assert_eq!(line.length(), 5.0);
    /// ```
    pub fn length(&self) -> f64 {
        self.start.distance(&self.end)
    }

    /// Determines the orientation of three ordered points (p, q, r)
    ///
    /// Uses the cross product to determine if the points form a clockwise,
    /// counter-clockwise, or collinear arrangement.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Line, Orientation};
    ///
    /// let p = Point::new(0.0, 0.0);
    /// let q = Point::new(1.0, 1.0);
    /// let r = Point::new(2.0, 2.0);
    /// assert_eq!(Line::orientation(p, q, r), Orientation::Collinear);
    ///
    /// let r2 = Point::new(2.0, 0.0);
    /// assert_eq!(Line::orientation(p, q, r2), Orientation::Clockwise);
    /// ```
    pub fn orientation(p: Point, q: Point, r: Point) -> Orientation {
        // Calculate the cross product of vectors (q - p) and (r - q)
        let val = (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y);

        if val.abs() < super::EPSILON {
            Orientation::Collinear
        } else if val > 0.0 {
            Orientation::Clockwise
        } else {
            Orientation::CounterClockwise
        }
    }

    /// Calculates the shortest distance from a point to this line segment
    ///
    /// This uses the perpendicular distance formula and handles the cases where
    /// the perpendicular from the point doesn't intersect the line segment.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Line};
    ///
    /// let line = Line::new(Point::new(0.0, 0.0), Point::new(4.0, 0.0));
    /// let point = Point::new(2.0, 3.0);
    /// assert_eq!(line.distance_to_point(&point), 3.0);
    /// ```
    pub fn distance_to_point(&self, point: &Point) -> f64 {
        let line_length_sq = {
            let dx = self.end.x - self.start.x;
            let dy = self.end.y - self.start.y;
            dx * dx + dy * dy
        };

        // If the line is actually a point
        if line_length_sq < super::EPSILON {
            return self.start.distance(point);
        }

        // Calculate the parameter t that represents the projection of the point onto the line
        // t = 0 means the projection is at start, t = 1 means it's at end
        let t = {
            let dx = self.end.x - self.start.x;
            let dy = self.end.y - self.start.y;
            let px = point.x - self.start.x;
            let py = point.y - self.start.y;
            ((px * dx + py * dy) / line_length_sq).max(0.0).min(1.0)
        };

        // Calculate the closest point on the line segment
        let closest = Point::new(
            self.start.x + t * (self.end.x - self.start.x),
            self.start.y + t * (self.end.y - self.start.y),
        );

        point.distance(&closest)
    }

    /// Calculates the point of intersection between two line segments
    ///
    /// Returns `Some(Point)` if the segments intersect, or `None` if they are
    /// parallel or do not intersect within their bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use parcel_geometry::geometry::{Point, Line};
    ///
    /// let l1 = Line::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0));
    /// let l2 = Line::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0));
    /// let inter = l1.intersection_point(&l2).unwrap();
    /// assert_eq!(inter.x, 1.0);
    /// assert_eq!(inter.y, 1.0);
    /// ```
    pub fn intersection_point(&self, other: &Line) -> Option<Point> {
        let x1 = self.start.x;
        let y1 = self.start.y;
        let x2 = self.end.x;
        let y2 = self.end.y;

        let x3 = other.start.x;
        let y3 = other.start.y;
        let x4 = other.end.x;
        let y4 = other.end.y;

        let det = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);

        if det.abs() < super::EPSILON {
            return None; // Parallel or collinear
        }

        let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / det;
        let u = -((x1 - x2) * (y1 - y3) - (y1 - y2) * (x1 - x3)) / det;

        if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 {
            Some(Point::new(x1 + t * (x2 - x1), y1 + t * (y2 - y1)))
        } else {
            None
        }
    }

    /// Calculates the intersection of infinite lines passing through the segments
    pub fn infinite_intersection(&self, other: &Line) -> Option<Point> {
        let x1 = self.start.x;
        let y1 = self.start.y;
        let x2 = self.end.x;
        let y2 = self.end.y;

        let x3 = other.start.x;
        let y3 = other.start.y;
        let x4 = other.end.x;
        let y4 = other.end.y;

        let det = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);

        if det.abs() < super::EPSILON {
            return None; // Parallel
        }

        let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / det;
        Some(Point::new(x1 + t * (x2 - x1), y1 + t * (y2 - y1)))
    }

    /// Calculates the outward normal unit vector of the line segment
    /// assumes CCW winding for "outward"
    pub fn normal(&self) -> Point {
        let dx = self.end.x - self.start.x;
        let dy = self.end.y - self.start.y;
        let len = self.length();
        if len < super::EPSILON {
            Point::new(0.0, 0.0)
        } else {
            // Rotated 90 degrees clockwise for outward normal in CCW
            Point::new(dy / len, -dx / len)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_creation() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        let line = Line::new(p1, p2);
        assert_eq!(line.start, p1);
        assert_eq!(line.end, p2);
    }

    #[test]
    fn test_line_length() {
        let line = Line::new(Point::new(0.0, 0.0), Point::new(3.0, 4.0));
        assert_eq!(line.length(), 5.0);

        let line2 = Line::new(Point::new(1.0, 1.0), Point::new(4.0, 5.0));
        assert_eq!(line2.length(), 5.0);
    }

    #[test]
    fn test_orientation_collinear() {
        let p = Point::new(0.0, 0.0);
        let q = Point::new(1.0, 1.0);
        let r = Point::new(2.0, 2.0);
        assert_eq!(Line::orientation(p, q, r), Orientation::Collinear);
    }

    #[test]
    fn test_orientation_clockwise() {
        let p = Point::new(0.0, 0.0);
        let q = Point::new(1.0, 1.0);
        let r = Point::new(2.0, 0.0);
        assert_eq!(Line::orientation(p, q, r), Orientation::Clockwise);
    }

    #[test]
    fn test_orientation_counter_clockwise() {
        let p = Point::new(0.0, 0.0);
        let q = Point::new(1.0, 1.0);
        let r = Point::new(0.0, 2.0);
        assert_eq!(Line::orientation(p, q, r), Orientation::CounterClockwise);
    }

    #[test]
    fn test_distance_to_point_perpendicular() {
        let line = Line::new(Point::new(0.0, 0.0), Point::new(4.0, 0.0));
        let point = Point::new(2.0, 3.0);
        assert_eq!(line.distance_to_point(&point), 3.0);
    }

    #[test]
    fn test_distance_to_point_endpoint() {
        let line = Line::new(Point::new(0.0, 0.0), Point::new(4.0, 0.0));
        let point = Point::new(5.0, 3.0);
        assert_eq!(
            line.distance_to_point(&point),
            Point::new(4.0, 0.0).distance(&point)
        );
    }

    #[test]
    fn test_distance_to_point_on_line() {
        let line = Line::new(Point::new(0.0, 0.0), Point::new(4.0, 0.0));
        let point = Point::new(2.0, 0.0);
        assert!(line.distance_to_point(&point) < crate::geometry::EPSILON);
    }

    #[test]
    fn test_intersection_point_crossing() {
        let l1 = Line::new(Point::new(0.0, 0.0), Point::new(2.0, 2.0));
        let l2 = Line::new(Point::new(0.0, 2.0), Point::new(2.0, 0.0));
        let inter = l1.intersection_point(&l2).unwrap();
        assert_eq!(inter.x, 1.0);
        assert_eq!(inter.y, 1.0);
    }

    #[test]
    fn test_intersection_point_parallel() {
        let l1 = Line::new(Point::new(0.0, 0.0), Point::new(2.0, 0.0));
        let l2 = Line::new(Point::new(0.0, 1.0), Point::new(2.0, 1.0));
        assert!(l1.intersection_point(&l2).is_none());
    }

    #[test]
    fn test_intersection_point_touching() {
        let l1 = Line::new(Point::new(0.0, 0.0), Point::new(2.0, 0.0));
        let l2 = Line::new(Point::new(2.0, 0.0), Point::new(2.0, 2.0));
        let inter = l1.intersection_point(&l2).unwrap();
        assert_eq!(inter.x, 2.0);
        assert_eq!(inter.y, 0.0);
    }
}
