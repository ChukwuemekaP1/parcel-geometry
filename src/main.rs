fn main() {
    if let Err(e) = parcel_geometry::cli::run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
