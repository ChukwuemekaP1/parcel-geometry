use crate::geometry::Polygon;
use crate::parser::{parse_geojson, parse_wkt};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "parcel-geometry")]
#[command(about = "GIS Engine CLI for land parcel analysis", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Validates a geometry and shows its properties (Area, Perimeter, Topology)
    Analyze {
        /// Path to GeoJSON or WKT file
        #[arg(short, long)]
        path: PathBuf,
    },
    /// Checks if two geometries intersect or overlap
    Compare {
        /// Path to first geometry file
        #[arg(long)]
        poly1: PathBuf,
        /// Path to second geometry file
        #[arg(long)]
        poly2: PathBuf,
    },
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { path } => {
            let poly = load_polygon(&path)?;
            println!("--- Analysis Report ---");
            println!("Area: {:.4} sq units", poly.area());
            println!("Perimeter: {:.4} units", poly.perimeter());
            println!("Vertices: {}", poly.num_vertices());
            println!("Topologically Valid: {}", poly.is_topologically_valid());
        }
        Commands::Compare { poly1, poly2 } => {
            let p1 = load_polygon(&poly1)?;
            let p2 = load_polygon(&poly2)?;

            println!("--- Comparison Report ---");
            println!("Intersects: {}", p1.intersects_polygon(&p2));
            println!("Overlaps: {}", p1.overlaps_polygon(&p2));
        }
    }

    Ok(())
}

fn load_polygon(path: &PathBuf) -> Result<Polygon, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    if ext == "geojson" || content.trim().starts_with('{') {
        parse_geojson(&content)
    } else {
        parse_wkt(&content)
    }
}
