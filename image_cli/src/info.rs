use anyhow::{Context, Result};
use image::GenericImageView;
use std::path::Path;

pub fn inspect(path: &str) -> Result<()> {
    // 1. Load the image
    let img = image::open(path)
        .with_context(|| format!("Failed to open image: {}", path))?;

    // 2. Get image dimensions
    let (width, height) = img.dimensions();

    // 3. Calculate aspect ratio
    let aspect_ratio = width as f64 / height as f64;

    // 4. Get the file name
    let filename = Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path);

    // 5. Display image information
    println!("Image Information");
    println!("-------------------------");
    println!("File: {}", filename);
    println!("Width: {}px", width);
    println!("Height: {}px", height);
    println!("Aspect Ratio: {:.4}", aspect_ratio);
    println!("Color Type: {:?}", img.color());

    Ok(())
}
