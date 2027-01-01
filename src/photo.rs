use image::imageops::FilterType;
use image::ImageFormat;
use std::io::Cursor;
use std::path::Path;

/// Square-cropped astrologer portrait/logo decoded offline (PNG, JPEG, BMP, WebP).
#[derive(Debug, Clone)]
pub struct AstroPhoto {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl AstroPhoto {
    /// Loads an image file, center-crops it to a square, and resizes to `size x size`.
    pub fn load_square(path: &Path, size: u32) -> Result<Self, String> {
        let img = image::open(path).map_err(|e| format!("Could not open image: {e}"))?;
        let (w, h) = (img.width(), img.height());
        if w == 0 || h == 0 {
            return Err("Image has zero dimensions".into());
        }
        let side = w.min(h);
        let x0 = (w - side) / 2;
        let y0 = (h - side) / 2;
        let cropped = img.crop_imm(x0, y0, side, side);
        let resized = cropped.resize_exact(size, size, FilterType::Lanczos3).to_rgba8();
        Ok(Self {
            width: size,
            height: size,
            rgba: resized.into_raw(),
        })
    }

    /// Returns RGB bytes blended against `bg` at `opacity` (0.0..=1.0) for PDF embedding.
    pub fn blended_rgb(&self, bg: [u8; 3], opacity: f32) -> Vec<u8> {
        let mut out = Vec::with_capacity((self.width * self.height * 3) as usize);
        let op = opacity.clamp(0.0, 1.0);
        for px in self.rgba.chunks_exact(4) {
            let a = (px[3] as f32 / 255.0) * op;
            let inv = 1.0 - a;
            out.push((px[0] as f32 * a + bg[0] as f32 * inv).round().clamp(0.0, 255.0) as u8);
            out.push((px[1] as f32 * a + bg[1] as f32 * inv).round().clamp(0.0, 255.0) as u8);
            out.push((px[2] as f32 * a + bg[2] as f32 * inv).round().clamp(0.0, 255.0) as u8);
        }
        out
    }

    /// Encodes the portrait as PNG bytes for self-contained HTML data URI embedding.
    pub fn to_png_bytes(&self) -> Option<Vec<u8>> {
        let img = image::RgbaImage::from_raw(self.width, self.height, self.rgba.clone())?;
        let mut buf = Vec::new();
        img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png).ok()?;
        Some(buf)
    }
}

/// Pure-Rust zero-dependency base64 encoder for inline HTML image embedding.
pub fn base64_encode(data: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TBL[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[(n & 63) as usize] as char } else { '=' });
    }
    out
}
