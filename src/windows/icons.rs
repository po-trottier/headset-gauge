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
        mute_badge(&mut pixels, size, light);
    }
    Ok(pixels)
}

fn mute_badge(pixels: &mut [u8], size: i32, light: bool) {
    // A filled microphone and slash on a 10 by 13 grid, anchored at bottom right.
    let scale = (size / 2) as f32 / 10.0;
    let [b, g, r] = if light {
        [38, 14, 202]
    } else {
        [102, 102, 255]
    };
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = 5.0 - ((size - 1 - i as i32 % size) as f32 + 0.5) / scale;
        let y = 13.0 - ((size - 1 - i as i32 / size) as f32 + 0.5) / scale;
        if x < -7.0 || y < -2.0 {
            continue;
        }
        let capsule = x.hypot(((y - 4.0).abs() - 2.0).max(0.0)) - 2.0;
        let cradle = (x.hypot((y - 6.0).max(0.0)) - 3.8).hypot((5.8 - y).max(0.0)) - 0.8;
        let stem = (x.abs() - 0.85).max(9.5 - y);
        let mic = capsule.min(cradle).min(stem);
        let t = ((y - x - 6.0) * 0.5).clamp(-4.25, 4.25);
        let slash = (x + t).hypot(y - t - 6.0) - 0.75;
        let d = slash.min(mic.max(0.7 - slash));
        let alpha = (0.5 - d * scale).clamp(0.0, 1.0);
        if alpha > 0.0 {
            *pixel = [b, g, r, (255.0 * alpha) as u8];
        } else {
            // Use the very same contour for the transparent border and the red ink.
            let remaining = (0.5 + (d - 0.9) * scale).clamp(0.0, 1.0);
            pixel[3] = (pixel[3] as f32 * remaining) as u8;
        }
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
                    // The capsule and stem should be visible above and below the slash.
                    let center = width * 3 / 4;
                    for y in [width * 9 / 20, width - 1] {
                        let [_, g, r, a] = muted[y * width + center];
                        assert!(r > g && a >= 127);
                    }
                    // Only the transparent border crosses the center of the gauge.
                    for (i, (m, p)) in muted.iter().zip(normal).enumerate() {
                        if i % width < width / 2 {
                            assert_eq!(m[..3], p[..3]);
                        }
                        if i % width < width * 9 / 20 || i / width < width / 4 {
                            assert_eq!(m, p);
                        }
                    }
                    assert!(
                        muted
                            .iter()
                            .zip(normal)
                            .any(|(m, p)| m[2] > m[1] && m[3] >= 200 && p[3] == 0)
                    );
                }
            }
        }
    }

    #[test]
    fn transparent_border_follows_the_microphone_and_slash() {
        let mut pixels = vec![255; 80 * 80 * 4];
        mute_badge(&mut pixels, 80, false);
        let (pixels, _) = pixels.as_chunks::<4>();
        let ink: Vec<_> = pixels
            .iter()
            .enumerate()
            .filter(|(_, p)| p[1] < p[2] && p[3] >= 128)
            .map(|(i, _)| i)
            .collect();
        for (i, p) in pixels.iter().enumerate() {
            if p[1] < p[2] {
                continue;
            }
            let distance = ink
                .iter()
                .map(|j| (i % 80).abs_diff(j % 80).pow(2) + (i / 80).abs_diff(j / 80).pow(2))
                .min()
                .unwrap();
            // At this scale the gap is 3.6 pixels, plus antialiasing.
            if distance <= 3 * 3 {
                assert!(p[3] < 128);
            } else if distance > 5 * 5 {
                assert_eq!(p[3], 255);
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
