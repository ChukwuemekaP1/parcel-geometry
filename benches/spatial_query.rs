use criterion::{black_box, criterion_group, criterion_main, Criterion};
use parcel_geometry::geometry::{Point, Polygon};
use parcel_geometry::index::SpatialIndex;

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

fn bench_spatial_queries(c: &mut Criterion) {
    // Setup: 1000 polygons in a grid
    let mut polygons = Vec::new();
    for x in 0..32 {
        for y in 0..32 {
            polygons.push(create_square(x as f64 * 10.0, y as f64 * 10.0, 5.0));
        }
    }

    let index = SpatialIndex::new(polygons.clone());
    let query_poly = create_square(155.0, 155.0, 20.0);

    let mut group = c.benchmark_group("Spatial Queries");

    group.bench_function("R-Tree Query", |b| {
        b.iter(|| {
            let results = index.query_intersecting(black_box(&query_poly));
            black_box(results);
        })
    });

    group.bench_function("Linear Search", |b| {
        b.iter(|| {
            let results: Vec<&Polygon> = polygons
                .iter()
                .filter(|p| p.intersects_polygon(black_box(&query_poly)))
                .collect();
            black_box(results);
        })
    });

    group.finish();
}

criterion_group!(benches, bench_spatial_queries);
criterion_main!(benches);
