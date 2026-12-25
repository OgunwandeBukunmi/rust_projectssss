use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;

pub fn convert(input: &str, quality: u8) -> Result<()> {
    if quality > 100 {
        bail!("Quality must be between 0 and 100");
    }

    let img = image::open(input)
        .context("Failed to open image")?;

    let encoder = webp::Encoder::from_image(&img)
        .map_err(|err| anyhow::anyhow!("Failed to create WebP encoder: {}", err))?;

    let webp_data = encoder.encode(quality as f32);

    let output = Path::new(input).with_extension("webp");

    fs::write(&output, &*webp_data)
        .context("Failed to save WebP image")?;

    let original_size = fs::metadata(input)?.len();
    let new_size = fs::metadata(&output)?.len();

    println!("Conversion successful!");
    println!("Original size: {:.2} KB", original_size as f64 / 1024.0);
    println!("New size: {:.2} KB", new_size as f64 / 1024.0);

    if new_size < original_size {
        let reduction = (1.0 - new_size as f64 / original_size as f64) * 100.0;
        println!("File size reduced by: {:.2}%", reduction);
    } else {
        println!("The WebP file is larger than the original.");
    }

    println!("Saved to: {}", output.display());

    Ok(())
}
