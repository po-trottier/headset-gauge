use super::prefs;
use crate::state::Status;
use windows::{
    Win32::{
        Graphics::Gdi::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{Error, Result, w},
};

// Segoe Fluent Icons has two consecutive sets of 11 vertical battery levels.
fn battery(s: Status) -> u32 {
    let Some(level) = s.battery else {
        return 0xf608;
    };
    let base = if s.charging == Some(true) {
        0xf5fd
    } else {
        0xf5f2
    };
    base + u32::from(level) / 10
}

pub fn create(s: Status) -> Result<HICON> {
    unsafe {
        let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).clamp(16, 96);
        let pixels = battery_pixels(s, size, prefs::light_taskbar())?;
        let mask = vec![0; (size as usize).div_ceil(16) * 2 * size as usize];
        CreateIcon(None, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr())
    }
}

fn battery_pixels(s: Status, size: i32, light: bool) -> Result<Vec<u8>> {
    let rgb = match (s.battery.is_none(), s.low(), light) {
        (true, _, _) => [145; 3],
        (_, true, true) => [196, 20, 34],
        (_, true, false) => [255, 95, 95],
        (_, _, true) => [23; 3],
        _ => [255; 3],
    };
    let mut pixels = raster(battery(s), size, rgb)?;
    if s.muted == Some(true) {
        mute_badge(&mut pixels, size);
    }
    Ok(pixels)
}

fn mute_badge(pixels: &mut [u8], size: i32) {
    // An odd diameter keeps the × centered on a whole pixel at every DPI.
    let half = (size - 1) / 4;
    let radius = half as f32 + 0.5;
    let center = (size - 1 - half) as f32;
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = ((i as i32 % size) as f32 - center).abs();
        let y = ((i as i32 / size) as f32 - center).abs();
        let distance = (x * x + y * y).sqrt();
        if distance > 1.18 * radius {
            continue;
        }
        let alpha = (radius + 0.5 - distance).clamp(0.0, 1.0);
        let diagonal = (x - y).abs() * std::f32::consts::FRAC_1_SQRT_2;
        let cross = (0.16 * radius + 0.5 - diagonal)
            .min(0.765 * radius + 0.5 - distance)
            .clamp(0.0, 1.0);
        *pixel = [43.0, 24.0, 220.0, 255.0].map(|c| ((c + (255.0 - c) * cross) * alpha) as u8);
    }
}

fn raster(symbol: u32, size: i32, [r, g, b]: [u8; 3]) -> Result<Vec<u8>> {
    let mut metrics = GLYPHMETRICS::default();
    let one = FIXED { value: 1, fract: 0 };
    let transform = MAT2 {
        eM11: one,
        eM22: one,
        ..Default::default()
    };
    let mut coverage = vec![0u8; (size as usize + 8).pow(2)];
    unsafe {
        let dc = CreateCompatibleDC(None);
        let font = CreateFontW(
            -size,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe Fluent Icons"),
        );
        let old = SelectObject(dc, font.into());
        let bytes = GetGlyphOutlineW(
            dc,
            symbol,
            GGO_GRAY8_BITMAP,
            &mut metrics,
            coverage.len() as u32,
            Some(coverage.as_mut_ptr().cast()),
            &transform,
        );
        let _ = SelectObject(dc, old);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        if bytes == u32::MAX || bytes == 0 {
            return Err(Error::from_thread());
        }
    }
    let (w, h) = (metrics.gmBlackBoxX as i32, metrics.gmBlackBoxY as i32);
    let (left, top) = ((size - w) / 2, (size - h) / 2);
    let mut pixels = vec![0; (size * size * 4) as usize];
    // GDI returns 0..64 coverage, CreateIcon takes top-down BGRA.
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x + left, y + top);
            if !(0..size).contains(&dx) || !(0..size).contains(&dy) {
                continue;
            }
            let a = u32::from(coverage[(y * ((w + 3) & !3) + x) as usize]);
            let i = (dy * size + dx) as usize * 4;
            pixels[i..i + 4].copy_from_slice(&[b, g, r, (255 * a / 64) as u8]);
        }
    }
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_confirmed_mute_marks_the_battery() {
        for size in [16, 20, 24, 32] {
            for light in [true, false] {
                for (level, charging) in [(99, false), (20, false), (50, true)] {
                    let mut s = Status {
                        connected: true,
                        battery: Some(level),
                        charging: Some(charging),
                        muted: None,
                    };
                    let plain = battery_pixels(s, size, light).unwrap();
                    s.muted = Some(false);
                    assert_eq!(battery_pixels(s, size, light).unwrap(), plain);
                    s.muted = Some(true);
                    let marked = battery_pixels(s, size, light).unwrap();
                    let (muted, _) = marked.as_chunks::<4>();
                    let (normal, _) = plain.as_chunks::<4>();
                    let width = size as usize;
                    let center = width - 1 - (width - 1) / 4;
                    let row = &muted[center * width..][..width];
                    assert_eq!(row[center], [255; 4]);
                    // The left half of the gauge must stay visible and stationary.
                    for (i, (m, p)) in muted.iter().zip(normal).enumerate() {
                        if i % width < width / 2 || i / width < width / 2 {
                            assert_eq!(m, p);
                        }
                    }
                    assert!(
                        muted
                            .iter()
                            .zip(normal)
                            .any(|(m, p)| m[2] > m[1] && m[3] == 255 && p[3] == 0)
                    );
                }
            }
        }
    }

    #[test]
    fn native_glyphs_keep_each_level_visible_when_muted() {
        for size in [16, 20, 24, 32] {
            assert!(
                raster(0xf608, size, [255; 3])
                    .unwrap()
                    .iter()
                    .any(|&p| p > 0)
            );
            for charging in [true, false] {
                let mut previous = Vec::new();
                for level in (0..=100).step_by(10) {
                    let s = Status {
                        connected: true,
                        charging: Some(charging),
                        battery: Some(level),
                        muted: Some(true),
                    };
                    let pixels = battery_pixels(s, size, false).unwrap();
                    assert!(
                        pixels != previous,
                        "indistinguishable at {size}px, {level}%, charging={charging}"
                    );
                    previous = pixels;
                }
            }
        }
    }
}
