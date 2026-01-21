use parcel_geometry::geometry::{Point, Polygon};

fn main() {
    println!("--- GIS Engine: Geometry Verification ---");

    // Define a sample land parcel (exterior ring)
    let exterior = vec![
        Point::new(0.0, 0.0),
        Point::new(100.0, 0.0),
        Point::new(100.0, 100.0),
        Point::new(0.0, 100.0),
        Point::new(0.0, 0.0),
    ];

    // Define a hole in the parcel (Clockwise for OGC/GeoJSON compliance)
    let hole = vec![
        Point::new(20.0, 20.0),
        Point::new(20.0, 80.0),
        Point::new(80.0, 80.0),
        Point::new(80.0, 20.0),
        Point::new(20.0, 20.0),
    ];

    // Create the polygon
    match Polygon::new(exterior, vec![hole]) {
        Ok(parcel) => {
            println!("Parcel created successfully!");
            println!("Exterior vertices: {}", parcel.num_vertices());
            println!("Number of holes: {}", parcel.interiors.len());
            println!("Total Area: {} sq units", parcel.area());
            println!("Total Perimeter: {} units", parcel.perimeter());

            let test_point = Point::new(50.0, 10.0);
            println!(
                "Distance from point (50, 10) to parcel: {} units",
                parcel.distance_to_point(&test_point)
            );

            if parcel.is_topologically_valid() {
                println!("Topology: VALID (No self-intersections, correct winding order)");
            } else {
                println!("Topology: INVALID");
            }
        }
        Err(e) => println!("Error creating parcel: {}", e),
    }
}
