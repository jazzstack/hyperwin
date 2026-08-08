use crate::system;
use crate::types::{ColorExtraction, MonitorInfo, PaletteColor};
use image::{GenericImageView, ImageBuffer, Rgba};
use image::imageops;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const VIDEO_EXTS: [&str; 3] = ["mp4", "webm", "mov"];

#[derive(Debug, Clone)]
pub struct WallpaperSpec {
    pub path: PathBuf,
    pub fit: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Gif,
    Video,
}

pub fn media_kind(path: &Path) -> MediaKind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if VIDEO_EXTS.contains(&ext.as_str()) {
        MediaKind::Video
    } else if ext == "gif" {
        MediaKind::Gif
    } else {
        MediaKind::Image
    }
}

pub fn is_supported(path: &Path) -> bool {
    matches!(media_kind(path), MediaKind::Image | MediaKind::Gif | MediaKind::Video)
}

// ---------------------------------------------------------------------------
// Apply wallpapers (native path)
// ---------------------------------------------------------------------------

pub fn apply_single(path: &Path, fit: &str) -> Result<(), String> {
    system::set_wallpaper(&path.to_path_buf(), fit)
}

/// Applies per-monitor wallpapers. If only one monitor exists (or the map has
/// a single entry), the native single-path path is used. Returns the file that
/// was actually applied so callers can mirror it to the enhanced renderer.
pub fn apply_per_monitor(items: &HashMap<String, WallpaperSpec>) -> Result<PathBuf, String> {
    let mons = system::monitors();
    if mons.is_empty() {
        return Err("no monitors found".into());
    }
    if mons.len() == 1 {
        let m = &mons[0];
        if let Some(spec) = items.get(&m.id).or_else(|| items.values().next()) {
            apply_single(&spec.path, &spec.fit)?;
            return Ok(spec.path.clone());
        }
        return Err("no wallpaper assigned".into());
    }
    let composite = build_composite(&mons, items)?;
    system::set_wallpaper(&composite, system::FIT_SPAN)?;
    Ok(composite)
}

/// Builds a canvas that spans the virtual desktop and places each monitor's
/// image at its physical offset, honoring per-monitor fit modes.
pub fn build_composite(mons: &[MonitorInfo], items: &HashMap<String, WallpaperSpec>) -> Result<PathBuf, String> {
    let (min_x, min_y, max_x, max_y) = system::virtual_bounds();
    let width = (max_x - min_x) as u32;
    let height = (max_y - min_y) as u32;
    if width == 0 || height == 0 {
        return Err("invalid virtual bounds".into());
    }

    let mut canvas = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(width, height, Rgba([0, 0, 0, 255]));

    for m in mons {
        let spec = match items.get(&m.id) {
            Some(s) => s,
            None => continue,
        };
        let img = image::open(&spec.path)
            .map_err(|e| format!("cannot load {}: {}", spec.path.display(), e))?
            .to_rgba8();
        let placed = apply_fit(&img, m.width, m.height, &spec.fit)?;
        let x = (m.x - min_x) as i64;
        let y = (m.y - min_y) as i64;
        imageops::overlay(&mut canvas, &placed, x, y);
    }

    let out = crate::paths::composite_file();
    canvas
        .save(&out)
        .map_err(|e| format!("failed to write composite: {e}"))?;
    Ok(out)
}

fn apply_fit(img: &ImageBuffer<Rgba<u8>, Vec<u8>>, tw: u32, th: u32, fit: &str) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    let (iw, ih) = img.dimensions();
    let tw = tw.max(1);
    let th = th.max(1);
    let mut out = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(tw, th, Rgba([0, 0, 0, 255]));

    if iw == 0 || ih == 0 {
        return Ok(out);
    }

    match fit {
        system::FIT_FILL => {
            let scale = (tw as f64 / iw as f64).max(th as f64 / ih as f64);
            let nw = ((iw as f64 * scale).round() as u32).max(1);
            let nh = ((ih as f64 * scale).round() as u32).max(1);
            let resized = imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3);
            let sx = ((nw - tw) / 2) as i64;
            let sy = ((nh - th) / 2) as i64;
            let view = resized.view(
                sx.max(0) as u32,
                sy.max(0) as u32,
                tw.min(nw),
                th.min(nh),
            );
            imageops::overlay(&mut out, &view.to_image(), 0, 0);
        }
        system::FIT_FIT => {
            let scale = (tw as f64 / iw as f64).min(th as f64 / ih as f64);
            let nw = ((iw as f64 * scale).round() as u32).max(1);
            let nh = ((ih as f64 * scale).round() as u32).max(1);
            let resized = imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3);
            let x = (tw as i64 - nw as i64) / 2;
            let y = (th as i64 - nh as i64) / 2;
            imageops::overlay(&mut out, &resized, x.max(0), y.max(0));
        }
        system::FIT_STRETCH => {
            let resized = imageops::resize(img, tw, th, imageops::FilterType::Lanczos3);
            imageops::overlay(&mut out, &resized, 0, 0);
        }
        system::FIT_CENTER => {
            let x = (tw as i64 - iw as i64) / 2;
            let y = (th as i64 - ih as i64) / 2;
            if iw >= tw && ih >= th {
                let view = img.view((iw - tw) / 2, (ih - th) / 2, tw, th);
                imageops::overlay(&mut out, &view.to_image(), 0, 0);
            } else {
                imageops::overlay(&mut out, img, x.max(0), y.max(0));
            }
        }
        system::FIT_TILE => {
            let mut ty = 0i64;
            while ty < th as i64 {
                let mut tx = 0i64;
                while tx < tw as i64 {
                    imageops::overlay(&mut out, img, tx, ty);
                    tx += iw as i64;
                }
                ty += ih as i64;
            }
        }
        _ => {
            let scale = (tw as f64 / iw as f64).max(th as f64 / ih as f64);
            let nw = ((iw as f64 * scale).round() as u32).max(1);
            let nh = ((ih as f64 * scale).round() as u32).max(1);
            let resized = imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3);
            let sx = ((nw - tw) / 2) as i64;
            let sy = ((nh - th) / 2) as i64;
            let view = resized.view(sx.max(0) as u32, sy.max(0) as u32, tw.min(nw), th.min(nh));
            imageops::overlay(&mut out, &view.to_image(), 0, 0);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Listing
// ---------------------------------------------------------------------------

pub fn list_wallpapers(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let entries = match std::fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if is_supported(&path) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Removes wallpaper dirs that duplicate or sit inside another listed dir.
/// Listing recurses, so a parent dir already covers its children; keeping both
/// would make every nested file appear twice in scans and rotation.
pub fn dedupe_dirs(dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut sorted = dirs;
    sorted.sort_by_key(|p| p.components().count());
    let mut out: Vec<PathBuf> = Vec::new();
    for d in sorted {
        let covered = out.iter().any(|keep| d.starts_with(keep));
        if !covered {
            out.push(d);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Dynamic color extraction
// ---------------------------------------------------------------------------

fn fmt_hex(r: u64, g: u64, b: u64) -> String {
    format!("#{:02x}{:02x}{:02x}", r.min(255) as u8, g.min(255) as u8, b.min(255) as u8)
}

pub fn extract_colors(path: &Path) -> Result<ColorExtraction, String> {
    let img = image::open(path).map_err(|e| format!("cannot open {}: {}", path.display(), e))?;
    let (w, h) = img.dimensions();
    let max_dim = 200u32;
    let scale = (max_dim as f64 / w.max(h).max(1) as f64).min(1.0);
    let rgb = if scale < 1.0 {
        imageops::resize(
            &img.to_rgba8(),
            ((w as f64 * scale).round() as u32).max(1),
            ((h as f64 * scale).round() as u32).max(1),
            imageops::FilterType::Triangle,
        )
    } else {
        img.to_rgba8()
    };
    let (rw, rh) = rgb.dimensions();

    let mut buckets: HashMap<u32, (u64, u64, u64, u64)> = HashMap::new();
    for y in 0..rh {
        for x in 0..rw {
            let p = rgb.get_pixel(x, y);
            if p[3] < 40 {
                continue;
            }
            let r = p[0] as u64;
            let g = p[1] as u64;
            let b = p[2] as u64;
            let key = (((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4)) as u32;
            let e = buckets.entry(key).or_insert((0u64, 0u64, 0u64, 0u64));
            e.0 += 1;
            e.1 += r;
            e.2 += g;
            e.3 += b;
        }
    }
    let total: u64 = buckets.values().map(|b| b.0).sum();
    if total == 0 {
        return Err("no colored pixels".into());
    }

    let mut list: Vec<(u64, u64, u64, u64)> = buckets
        .iter()
        .map(|(_, &(c, r, g, b))| (r / c, g / c, b / c, c))
        .collect();
    list.sort_by(|a, b| b.3.cmp(&a.3));

    let luminance = |r: u64, g: u64, b: u64| 0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64;

    let accent = list
        .iter()
        .find(|&&(r, g, b, _)| {
            let l = luminance(r, g, b);
            let mx = r.max(g).max(b) as f64;
            let mn = r.min(g).min(b) as f64;
            let s = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
            l > 45.0 && l < 235.0 && s > 0.08
        })
        .map(|&(r, g, b, _)| (r, g, b))
        .unwrap_or((list[0].0, list[0].1, list[0].2));

    let mut palette: Vec<(u64, u64, u64, u64)> = Vec::new();
    for &(r, g, b, c) in list.iter().take(14) {
        if palette.len() >= 6 {
            break;
        }
        let similar = palette.iter().any(|&(pr, pg, pb, _)| {
            (pr as i64 - r as i64).abs() + (pg as i64 - g as i64).abs() + (pb as i64 - b as i64).abs() < 150
        });
        if similar {
            continue;
        }
        palette.push((r, g, b, c));
    }
    if palette.is_empty() {
        palette.push(list[0]);
    }

    Ok(ColorExtraction {
        accent: fmt_hex(accent.0, accent.1, accent.2),
        palette: palette
            .iter()
            .map(|&(r, g, b, c)| PaletteColor {
                hex: fmt_hex(r, g, b),
                ratio: (c as f32 / total as f32).min(1.0),
            })
            .collect(),
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_fit_fill_covers() {
        let img = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(800, 400, Rgba([10, 200, 30, 255]));
        let out = apply_fit(&img, 200, 200, system::FIT_FILL).unwrap();
        assert_eq!(out.dimensions(), (200, 200));
        assert_eq!(out.get_pixel(0, 0), &Rgba([10, 200, 30, 255]));
    }

    #[test]
    fn test_fit_center_keeps_size() {
        let img = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(100, 100, Rgba([1, 2, 3, 255]));
        let out = apply_fit(&img, 300, 200, system::FIT_CENTER).unwrap();
        assert_eq!(out.dimensions(), (300, 200));
        assert_eq!(out.get_pixel(150, 100), &Rgba([1, 2, 3, 255]));
        assert_eq!(out.get_pixel(0, 0), &Rgba([0, 0, 0, 255]));
    }

    #[test]
    fn test_composite_two_monitors() {
        let m1 = MonitorInfo {
            id: "m1".into(),
            name: "A".into(),
            device_name: "A".into(),
            x: 0,
            y: 0,
            width: 100,
            height: 100,
            is_primary: true,
        };
        let m2 = MonitorInfo {
            id: "m2".into(),
            name: "B".into(),
            device_name: "B".into(),
            x: 100,
            y: 0,
            width: 100,
            height: 100,
            is_primary: false,
        };
        let (min_x, min_y, max_x, max_y) = system::virtual_bounds();
        let tmp = std::env::temp_dir().join("hyperwin-test-a.png");
        let tmp2 = std::env::temp_dir().join("hyperwin-test-b.png");
        ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(100, 100, Rgba([255, 0, 0, 255]))
            .save(&tmp)
            .unwrap();
        ImageBuffer::<Rgba<u8>, Vec<u8>>::from_pixel(100, 100, Rgba([0, 0, 255, 255]))
            .save(&tmp2)
            .unwrap();
        let mut items = HashMap::new();
        items.insert("m1".into(), WallpaperSpec { path: tmp.clone(), fit: system::FIT_STRETCH.into() });
        items.insert("m2".into(), WallpaperSpec { path: tmp2.clone(), fit: system::FIT_STRETCH.into() });
        let out = build_composite(&[m1.clone(), m2.clone()], &items).unwrap();
        let loaded = image::open(&out).unwrap().to_rgba8();
        assert_eq!(loaded.dimensions(), ((max_x - min_x) as u32, (max_y - min_y) as u32));
        assert_eq!(
            loaded.get_pixel(((m1.x - min_x) + 50) as u32, ((m1.y - min_y) + 50) as u32),
            &Rgba([255, 0, 0, 255])
        );
        assert_eq!(
            loaded.get_pixel(((m2.x - min_x) + 50) as u32, ((m2.y - min_y) + 50) as u32),
            &Rgba([0, 0, 255, 255])
        );
        let _ = std::fs::remove_file(tmp);
        let _ = std::fs::remove_file(tmp2);
    }

    #[test]
    fn test_media_kind() {
        assert_eq!(media_kind(Path::new("a.mp4")), MediaKind::Video);
        assert_eq!(media_kind(Path::new("a.GIF")), MediaKind::Gif);
        assert_eq!(media_kind(Path::new("a.jpg")), MediaKind::Image);
    }

    #[test]
    fn test_dedupe_dirs_removes_nested_and_dupes() {
        let base = PathBuf::from(r"C:\wallpapers");
        let nested = base.join("Wallhaven");
        let other = PathBuf::from(r"C:\other");
        let out = dedupe_dirs(vec![nested.clone(), base.clone(), other.clone(), base.clone()]);
        assert!(out.contains(&base));
        assert!(out.contains(&other));
        assert!(!out.contains(&nested));
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn test_dedupe_dirs_keeps_unrelated() {
        let a = PathBuf::from(r"C:\pictures\foo");
        let b = PathBuf::from(r"C:\downloads\bar");
        let out = dedupe_dirs(vec![a.clone(), b.clone()]);
        assert_eq!(out, vec![a, b]);
    }
}
