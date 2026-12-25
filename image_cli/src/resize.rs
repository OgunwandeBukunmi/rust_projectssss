use anyhow::{Context, Result};
use image::imageops::FilterType;
use std::path::Path;

pub fn resize(
    input: &str,
    width: Option<u32>,
    height: Option<u32>,
) -> Result<()> {

    // Load image
    let img = image::open(input)
        .context("Failed to load image")?;

    // Get original dimensions
    let (original_width, original_height) = (img.width(), img.height());

    // Calculate new dimensions
    let (new_width, new_height) = match (width, height) {
        (Some(w), Some(h)) => {
            let scale = (w as f64 / original_width as f64)
                .min(h as f64 / original_height as f64)
                .min(1.0);

            (
                (original_width as f64 * scale).round() as u32,
                (original_height as f64 * scale).round() as u32,
            )
        }

        (Some(w), None) => {
            let scale = (w as f64 / original_width as f64).min(1.0);

            (
                (original_width as f64 * scale).round() as u32,
                (original_height as f64 * scale).round() as u32,
            )
        }

        (None, Some(h)) => {
            let scale = (h as f64 / original_height as f64).min(1.0);

            (
                (original_width as f64 * scale).round() as u32,
                (original_height as f64 * scale).round() as u32,
            )
        }

        (None, None) => anyhow::bail!("Provide at least a width or height"),
    };

    // Resize image
    let resized = img.resize_exact(
        new_width,
        new_height,
        FilterType::Lanczos3,
    );

    // Save image
let input_path = Path::new(input);

let filename = input_path
    .file_stem()
    .unwrap()
    .to_string_lossy();

let extension = input_path
    .extension()
    .unwrap()
    .to_string_lossy();

let output = format!("{}_resized.{}", filename, extension);

    resized.save(&output)
        .context("Failed to save resized image")?;

    println!("Image resized successfully!");
    println!("Original: {}x{}", original_width, original_height);
    println!("New: {}x{}", new_width, new_height);
    println!("Saved to: {}", output);

    Ok(())
}