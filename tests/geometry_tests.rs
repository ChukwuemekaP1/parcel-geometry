use parcel_geometry::geometry::{Line, Orientation, Point, Polygon};

#[test]
fn test_basic_geometry_workflow() {
    // Create points
    let p1 = Point::new(0.0, 0.0);
    let p2 = Point::new(3.0, 4.0);

    // Test distance
    assert_eq!(p1.distance(&p2), 5.0);

    // Create a line
    let line = Line::new(p1, p2);
    assert_eq!(line.length(), 5.0);

    // Test orientation
    let p3 = Point::new(6.0, 8.0);
    assert_eq!(Line::orientation(p1, p2, p3), Orientation::Collinear);
}

#[test]
fn test_polygon_validation() {
    // Valid square
    let square = vec![
        Point::new(0.0, 0.0),
        Point::new(1.0, 0.0),
        Point::new(1.0, 1.0),
        Point::new(0.0, 1.0),
        Point::new(0.0, 0.0),
    ];
    assert!(Polygon::new(square, vec![]).is_ok());

    // Invalid: not closed
    let not_closed = vec![
        Point::new(0.0, 0.0),
        Point::new(1.0, 0.0),
        Point::new(1.0, 1.0),
        Point::new(0.0, 1.0),
    ];
    assert!(Polygon::new(not_closed, vec![]).is_err());

    // Invalid: too few vertices
    let too_few = vec![
        Point::new(0.0, 0.0),
        Point::new(1.0, 0.0),
        Point::new(0.0, 0.0),
    ];
    assert!(Polygon::new(too_few, vec![]).is_err());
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

    let poly = polygon.unwrap();
    assert_eq!(poly.num_vertices(), 4);
    assert_eq!(poly.interiors.len(), 1);
}
