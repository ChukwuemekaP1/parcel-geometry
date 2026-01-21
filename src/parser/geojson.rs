use crate::geometry::{Point, Polygon};
use serde_json::Value;

/// Parsers GeoJSON string into a `Polygon`
///
/// Supports GeoJSON "Polygon" and "Feature" objects (if the feature is a polygon).
pub fn parse_geojson(json_str: &str) -> Result<Polygon, Box<dyn std::error::Error>> {
    let v: Value = serde_json::from_str(json_str)?;

    let coordinates = if v["type"] == "Feature" {
        &v["geometry"]["coordinates"]
    } else if v["type"] == "Polygon" {
        &v["coordinates"]
    } else {
        return Err(
            "Unsupported GeoJSON type. Only Polygon or Feature containing Polygon are supported."
                .into(),
        );
    };

    if !coordinates.is_array() {
        return Err("Invalid GeoJSON: coordinates must be an array".into());
    }

    let mut exterior = Vec::new();
    let mut interiors = Vec::new();

    for (i, ring_val) in coordinates.as_array().unwrap().iter().enumerate() {
        if !ring_val.is_array() {
            return Err("Invalid GeoJSON: each ring must be an array of points".into());
        }

        let mut points = Vec::new();
        for pt_val in ring_val.as_array().unwrap() {
            if !pt_val.is_array() || pt_val.as_array().unwrap().len() < 2 {
                return Err("Invalid GeoJSON: point must be an array of [x, y]".into());
            }
            let coords = pt_val.as_array().unwrap();
            let x = coords[0].as_f64().ok_or("Invalid x coordinate")?;
            let y = coords[1].as_f64().ok_or("Invalid y coordinate")?;
            points.push(Point::new(x, y));
        }

        if i == 0 {
            exterior = points;
        } else {
            interiors.push(points);
        }
    }

    Ok(Polygon::new(exterior, interiors)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_geojson() {
        let json = r#"{
            "type": "Polygon",
            "coordinates": [[
                [0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]
            ]]
        }"#;
        let poly = parse_geojson(json).unwrap();
        assert_eq!(poly.area(), 100.0);
    }

    #[test]
    fn test_parse_geojson_feature() {
        let json = r#"{
            "type": "Feature",
            "geometry": {
                "type": "Polygon",
                "coordinates": [[
                    [0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]
                ]]
            }
        }"#;
        let poly = parse_geojson(json).unwrap();
        assert_eq!(poly.area(), 100.0);
    }
}
