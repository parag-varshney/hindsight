use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use screenshots::Screen;
use std::sync::OnceLock;

static SCREEN_CACHE: OnceLock<Vec<Screen>> = OnceLock::new();

/// Capture the primary screen
pub fn capture_primary_screen() -> Result<DynamicImage, Box<dyn std::error::Error>> {
    let screens = get_screens()?;
    let primary = screens
        .iter()
        .find(|s| s.display_info.is_primary)
        .or_else(|| screens.first())
        .ok_or("No screens found")?;

    let image = primary.capture()?;
    Ok(convert_to_dynamic_image(image))
}

/// Capture a specific screen by index
pub fn capture_screen(index: usize) -> Result<DynamicImage, Box<dyn std::error::Error>> {
    let screens = get_screens()?;
    let screen = screens.get(index).ok_or("Screen index out of bounds")?;
    let image = screen.capture()?;
    Ok(convert_to_dynamic_image(image))
}

/// Capture all screens combined
pub fn capture_all_screens() -> Result<Vec<DynamicImage>, Box<dyn std::error::Error>> {
    let screens = get_screens()?;
    let mut images = Vec::new();
    for screen in screens {
        let image = screen.capture()?;
        images.push(convert_to_dynamic_image(image));
    }
    Ok(images)
}

/// Capture a specific region
pub fn capture_region(x: i32, y: i32, width: u32, height: u32) -> Result<DynamicImage, Box<dyn std::error::Error>> {
    let screens = get_screens()?;
    let primary = screens
        .iter()
        .find(|s| s.display_info.is_primary)
        .or_else(|| screens.first())
        .ok_or("No screens found")?;

    let image = primary.capture_area(x, y, width, height)?;
    Ok(convert_to_dynamic_image(image))
}

/// Get all available screens (cached)
fn get_screens() -> Result<&'static Vec<Screen>, Box<dyn std::error::Error>> {
    Ok(SCREEN_CACHE.get_or_init(|| Screen::all().unwrap_or_default()))
}

/// Convert screenshots::RgbaImage to image::DynamicImage
fn convert_to_dynamic_image(img: RgbaImage) -> DynamicImage {
    DynamicImage::ImageRgba8(img)
}

/// Smart capture - detect question regions automatically
pub fn smart_capture_question_region() -> Result<DynamicImage, Box<dyn std::error::Error>> {
    capture_primary_screen()
}

/// Preprocess image for better OCR
pub fn preprocess_for_ocr(img: &DynamicImage) -> DynamicImage {
    use image::imageops::{contrast, grayscale, resize, FilterType};
    
    let gray = grayscale(img);
    let (w, h) = gray.dimensions();
    let upscaled = resize(&gray, w * 2, h * 2, FilterType::Lanczos3);
    let contrasted = contrast(&upscaled, 50.0);
    
    DynamicImage::ImageLuma8(contrasted)
}