use crate::geometry::Polygon;
use crate::parser::parse_geojson;
use napi_derive::napi;
use serde_json::json;

#[napi]
pub fn calculate_area(geojson: String) -> f64 {
    match parse_geojson(&geojson) {
        Ok(poly) => poly.area(),
        Err(_) => -1.0,
    }
}

#[napi]
pub fn validate_polygon(geojson: String) -> bool {
    match parse_geojson(&geojson) {
        Ok(poly) => poly.is_topologically_valid(),
        Err(_) => false,
    }
}

#[napi]
pub fn get_polygon_properties(geojson: String) -> String {
    match parse_geojson(&geojson) {
        Ok(poly) => json!({
            "area": poly.area(),
            "perimeter": poly.perimeter(),
            "vertices": poly.num_vertices(),
            "isValid": poly.is_topologically_valid()
        })
        .to_string(),
        Err(e) => json!({ "error": e.to_string() }).to_string(),
    }
}
