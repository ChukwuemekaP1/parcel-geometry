use crate::geometry::{Point, Polygon};

/// Parses WKT (Well-Known Text) string into a `Polygon`
///
/// Example: POLYGON((0 0, 10 0, 10 10, 0 10, 0 0), (2 2, 2 8, 8 8, 8 2, 2 2))
pub fn parse_wkt(wkt_str: &str) -> Result<Polygon, Box<dyn std::error::Error>> {
    let s = wkt_str.trim().to_uppercase();
    if !s.starts_with("POLYGON") {
        return Err("Invalid WKT: must start with POLYGON".into());
    }

    // Extract content between POLYGON( and )
    let start = s
        .find('(')
        .ok_or("Invalid WKT: missing opening parenthesis")?;
    let end = s
        .rfind(')')
        .ok_or("Invalid WKT: missing closing parenthesis")?;
    let content = &s[start + 1..end];

    let mut rings = Vec::new();
    let mut current_ring_str = String::new();
    let mut depth = 0;

    for c in content.chars() {
        match c {
            '(' => {
                depth += 1;
                if depth > 1 {
                    current_ring_str.push(c);
                }
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    rings.push(current_ring_str.clone());
                    current_ring_str.clear();
                } else {
                    current_ring_str.push(c);
                }
            }
            _ => {
                if depth >= 1 {
                    current_ring_str.push(c);
                }
            }
        }
    }

    if rings.is_empty() {
        return Err("Invalid WKT: no rings found".into());
    }

    let mut exterior = Vec::new();
    let mut interiors = Vec::new();

    for (i, ring_content) in rings.iter().enumerate() {
        let points: Result<Vec<Point>, Box<dyn std::error::Error>> = ring_content
            .split(',')
            .map(|p_str| {
                let coords: Vec<&str> = p_str.trim().split_whitespace().collect();
                if coords.len() < 2 {
                    return Err("Invalid WKT: point must have x and y".into());
                }
                let x = coords[0].parse::<f64>()?;
                let y = coords[1].parse::<f64>()?;
                Ok(Point::new(x, y))
            })
            .collect();

        let points = points?;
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
    fn test_parse_simple_wkt() {
        let wkt = "POLYGON((0 0, 10 0, 10 10, 0 10, 0 0))";
        let poly = parse_wkt(wkt).unwrap();
        assert_eq!(poly.area(), 100.0);
    }

    #[test]
    fn test_parse_wkt_with_hole() {
        let wkt = "POLYGON((0 0, 10 0, 10 10, 0 10, 0 0), (2 2, 8 2, 8 8, 2 8, 2 2))";
        let poly = parse_wkt(wkt).unwrap();
        // 100 - 36 = 64
        assert_eq!(poly.area(), 64.0);
    }
}
