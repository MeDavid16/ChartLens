//! Image preparation (decode, size limits, quality) and capture geometry.
use image::{imageops::FilterType, DynamicImage, GrayImage, RgbaImage};
use serde::{Deserialize, Serialize};

pub const MIN_SIDE: u32 = 200;
pub const MAX_LONG_SIDE: u32 = 1600;

#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    #[error("That selection is too small to analyse — box at least 200×200 pixels (got {w}×{h}).")]
    TooSmall { w: u32, h: u32 },
    #[error("That file isn't a readable PNG, JPEG or WebP image.")]
    Unreadable,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ImageQuality { pub sharpness: f64, pub contrast: f64, pub score: f64 }

#[derive(Clone, Debug)]
pub struct Prepared { pub png: Vec<u8>, pub width: u32, pub height: u32, pub quality: ImageQuality }

/// Decode, reject tiny images, downscale huge ones, measure quality, re-encode as PNG.
pub fn prepare(bytes: &[u8]) -> Result<Prepared, ImageError> {
    let img = image::load_from_memory(bytes).map_err(|_| ImageError::Unreadable)?;
    let (w, h) = (img.width(), img.height());
    if w < MIN_SIDE || h < MIN_SIDE { return Err(ImageError::TooSmall { w, h }); }
    let img = if w.max(h) > MAX_LONG_SIDE { img.resize(MAX_LONG_SIDE, MAX_LONG_SIDE, FilterType::Lanczos3) } else { img };
    let quality = measure(&img.to_luma8());
    let mut out = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img.to_rgba8()).write_to(&mut out, image::ImageFormat::Png).map_err(|_| ImageError::Unreadable)?;
    Ok(Prepared { png: out.into_inner(), width: img.width(), height: img.height(), quality })
}

/// Sharpness = variance of the Laplacian / 1000; contrast = luminance stddev / 128.
fn measure(g: &GrayImage) -> ImageQuality {
    let (w, h) = g.dimensions();
    let px = |x: u32, y: u32| g.get_pixel(x, y)[0] as f64;
    let (mut n, mut sum, mut sq) = (0f64, 0f64, 0f64);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let l = 4.0 * px(x, y) - px(x - 1, y) - px(x + 1, y) - px(x, y - 1) - px(x, y + 1);
            n += 1.0; sum += l; sq += l * l;
        }
    }
    let lap_var = if n > 0.0 { sq / n - (sum / n).powi(2) } else { 0.0 };
    let (mut m, mut m2) = (0f64, 0f64);
    let total = (w * h) as f64;
    for p in g.pixels() { let v = p[0] as f64; m += v; m2 += v * v; }
    let std = (m2 / total - (m / total).powi(2)).max(0.0).sqrt();
    let sharpness = (lap_var / 1000.0).clamp(0.0, 1.0);
    let contrast = (std / 128.0).clamp(0.0, 1.0);
    ImageQuality { sharpness, contrast, score: 0.6 * sharpness + 0.4 * contrast }
}

/// One monitor in physical pixels.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct MonitorGeom { pub x: i32, pub y: i32, pub width: u32, pub height: u32, pub scale: f64 }

/// Map a selection made in the overlay (CSS px, relative to that monitor's window)
/// to a crop rectangle in that monitor's captured image. `scale` converts CSS px to
/// image pixels; the clamp uses the image's real size, because on macOS the monitor
/// geometry is in points while the captured image is in pixels.
pub fn selection_to_image(m: &MonitorGeom, img: (u32, u32), css_x: f64, css_y: f64, css_w: f64, css_h: f64) -> (u32, u32, u32, u32) {
    let cx = |v: f64| (v * m.scale).round().clamp(0.0, img.0 as f64) as u32;
    let cy = |v: f64| (v * m.scale).round().clamp(0.0, img.1 as f64) as u32;
    let (x0, x1) = (cx(css_x), cx(css_x + css_w));
    let (y0, y1) = (cy(css_y), cy(css_y + css_h));
    (x0, y0, x1 - x0, y1 - y0)
}

pub fn crop(img: &RgbaImage, rect: (u32, u32, u32, u32)) -> RgbaImage {
    image::imageops::crop_imm(img, rect.0, rect.1, rect.2, rect.3).to_image()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba, RgbaImage};

    fn png_of(img: &RgbaImage) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }
    fn checker(w: u32, h: u32) -> RgbaImage {
        ImageBuffer::from_fn(w, h, |x, y| if (x / 8 + y / 8) % 2 == 0 { Rgba([255, 255, 255, 255]) } else { Rgba([0, 0, 0, 255]) })
    }

    #[test]
    fn rejects_tiny() {
        let err = prepare(&png_of(&checker(40, 40))).unwrap_err();
        assert!(matches!(err, ImageError::TooSmall { w: 40, h: 40 }));
        assert!(err.to_string().contains("at least 200×200"));
    }

    #[test]
    fn downscales_8k() {
        let p = prepare(&png_of(&checker(7680, 4320))).unwrap();
        assert_eq!(p.width, 1600);
        assert!((p.height as i64 - 900).abs() <= 1);
        let back = image::load_from_memory(&p.png).unwrap();
        assert_eq!(back.width(), 1600);
    }

    #[test]
    fn quality_blur_lower_than_sharp() {
        let sharp = checker(400, 300);
        let blurred = image::imageops::blur(&sharp, 4.0);
        let qs = prepare(&png_of(&sharp)).unwrap().quality;
        let qb = prepare(&png_of(&blurred)).unwrap().quality;
        assert!(qs.sharpness > qb.sharpness, "{qs:?} vs {qb:?}");
        assert!((0.0..=1.0).contains(&qs.score) && (0.0..=1.0).contains(&qb.score));
    }

    #[test]
    fn selection_mixed_dpi_negative_origin() {
        let m = MonitorGeom { x: -2880, y: 0, width: 2880, height: 1620, scale: 1.5 };
        assert_eq!(selection_to_image(&m, (2880, 1620), 100.0, 200.0, 400.0, 300.0), (150, 300, 600, 450));
    }

    #[test]
    fn retina_image_larger_than_point_geometry() {
        // macOS: geometry is in points (1512×982), the captured image is 2× in pixels.
        let m = MonitorGeom { x: 0, y: 0, width: 1512, height: 982, scale: 2.0 };
        assert_eq!(selection_to_image(&m, (3024, 1964), 1000.0, 500.0, 400.0, 300.0), (2000, 1000, 800, 600));
    }

    #[test]
    fn selection_clamped_to_monitor() {
        let m = MonitorGeom { x: 0, y: 0, width: 1920, height: 1080, scale: 1.0 };
        assert_eq!(selection_to_image(&m, (1920, 1080), 1800.0, 1000.0, 500.0, 500.0), (1800, 1000, 120, 80));
        assert_eq!(selection_to_image(&m, (1920, 1080), -50.0, -10.0, 100.0, 100.0), (0, 0, 50, 90));
    }

    #[test]
    fn crop_returns_region() {
        let img = checker(100, 100);
        let c = crop(&img, (10, 20, 30, 40));
        assert_eq!((c.width(), c.height()), (30, 40));
    }
}
