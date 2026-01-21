import json
import random
import math
import argparse
import os

def generate_random_polygon(center_x, center_y, avg_radius, num_vertices):
    """
    Generates a random convex polygon by creating vertices around a center point
    and sorting them by angle.
    """
    vertices = []
    
    # Generate random angles between 0 and 2pi
    angles = sorted([random.uniform(0, 2 * math.pi) for _ in range(num_vertices)])
    
    for angle in angles:
        # Vary the radius slightly for irregularity
        r = avg_radius * random.uniform(0.8, 1.2)
        x = center_x + r * math.cos(angle)
        y = center_y + r * math.sin(angle)
        vertices.append([x, y])
    
    # Close the loop
    vertices.append(vertices[0])
    
    return vertices

def create_feature_collection(count):
    features = []
    for i in range(count):
        # Random center within a generic 1000x1000 field
        cx = random.uniform(0, 1000)
        cy = random.uniform(0, 1000)
        
        # Random size and complexity
        radius = random.uniform(10, 50)
        num_verts = random.randint(3, 8)
        
        coords = generate_random_polygon(cx, cy, radius, num_verts)
        
        feature = {
            "type": "Feature",
            "properties": {
                "id": i + 1,
                "name": f"Parcel {i + 1}"
            },
            "geometry": {
                "type": "Polygon",
                "coordinates": [coords]
            }
        }
        features.append(feature)
        
    return {
        "type": "FeatureCollection",
        "features": features
    }

def main():
    parser = argparse.ArgumentParser(description="Generate random GeoJSON polygons")
    parser.add_argument("-o", "--output", default="generated_parcels.geojson", help="Output filename")
    parser.add_argument("-n", "--count", type=int, default=1, help="Number of polygons to generate")
    args = parser.parse_args()

    if args.count == 1:
        # If only 1, output just the Geometry (Polygon) for simple CLI testing
        cx, cy = 500, 500
        coords = generate_random_polygon(cx, cy, 100, 5)
        data = {
            "type": "Polygon",
            "coordinates": [coords]
        }
    else:
        # If multiple, output a FeatureCollection
        data = create_feature_collection(args.count)

    with open(args.output, 'w') as f:
        json.dump(data, f, indent=2)
    
    print(f"Successfully generated {args.output}")

if __name__ == "__main__":
    main()
