use std::time::Instant;
use image::ImageFormat;
use std::io::Cursor;

fn main() {
    println!("Preparing benchmark...");
    
    // Create a generated image in memory (gradient)
    // 4000x4000 to be significant
    let width = 4000;
    let height = 4000;
    let mut img_buf = image::ImageBuffer::new(width, height);

    for (x, y, pixel) in img_buf.enumerate_pixels_mut() {
        let r = (x % 256) as u8;
        let g = (y % 256) as u8;
        let b = ((x + y) % 256) as u8;
        *pixel = image::Rgb([r, g, b]);
    }
    
    // Encode to JPEG in memory first
    let mut jpeg_data = Vec::new();
    let mut cursor = Cursor::new(&mut jpeg_data);
    img_buf.write_to(&mut cursor, ImageFormat::Jpeg).unwrap();
    
    println!("Generated JPEG size: {} bytes", jpeg_data.len());
    println!("Starting warm-up...");

    // Warm up
    for _ in 0..5 {
        let _ = image::load_from_memory_with_format(&jpeg_data, ImageFormat::Jpeg).unwrap();
    }

    println!("Starting benchmark (20 iterations)...");
    let start = Instant::now();
    let iterations = 20;

    for _ in 0..iterations {
        let _ = image::load_from_memory_with_format(&jpeg_data, ImageFormat::Jpeg).unwrap();
    }

    let elapsed = start.elapsed();
    let avg = elapsed / iterations;

    println!("Total time: {:.2?}", elapsed);
    println!("Average decode time: {:.2?}", avg);
}
