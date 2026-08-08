use image::{Frame, Rgba, RgbaImage};

pub fn ensure() {
    let dir = crate::paths::samples_dir();
    let gens: [(&str, fn() -> RgbaImage); 4] = [
        ("aurora.png", aurora),
        ("dusk.png", dusk),
        ("waves.png", waves),
        ("grid.png", grid),
    ];
    for (name, gen) in gens {
        let path = dir.join(name);
        if !path.exists() {
            let img = gen();
            if let Err(e) = img.save(&path) {
                eprintln!("[samples] failed to write {}: {e}", path.display());
            }
        }
    }
    let gif = dir.join("pulse.gif");
    if !gif.exists() {
        gen_pulse_gif(&gif);
    }
}

fn gradient(w: u32, h: u32, top: (f64, f64, f64), bottom: (f64, f64, f64)) -> RgbaImage {
    let mut img = RgbaImage::new(w, h);
    for y in 0..h {
        let t = y as f64 / h as f64;
        let r = top.0 + (bottom.0 - top.0) * t;
        let g = top.1 + (bottom.1 - top.1) * t;
        let b = top.2 + (bottom.2 - top.2) * t;
        for x in 0..w {
            img.put_pixel(x, y, Rgba([r as u8, g as u8, b as u8, 255]));
        }
    }
    img
}

fn aurora() -> RgbaImage {
    let (w, h) = (1920, 1080);
    let mut img = gradient(w, h, (14.0, 16.0, 32.0), (4.0, 8.0, 16.0));
    for band in 0..3 {
        let cy = h / 3 + band as u32 * 120;
        for y in 0..h {
            for x in 0..w {
                let d = ((x as f64 / w as f64 - 0.5 + (band as f64 - 1.0) * 0.3).powi(2) * 2.0
                    + ((y as i64 - cy as i64) as f64 / 90.0).powi(2))
                .sqrt();
                if d < 1.2 {
                    let t = (1.0 - d / 1.2).max(0.0);
                    let p = img.get_pixel_mut(x, y);
                    let colors = [
                        (0.2, 1.0, 0.6),
                        (0.4, 0.7, 1.0),
                        (1.0, 0.4, 0.9),
                    ];
                    let (cr, cg, cb) = colors[band];
                    p[0] = (p[0] as f64 * (1.0 - t * 0.8) + cr * 255.0 * t * 0.8) as u8;
                    p[1] = (p[1] as f64 * (1.0 - t * 0.8) + cg * 255.0 * t * 0.8) as u8;
                    p[2] = (p[2] as f64 * (1.0 - t * 0.8) + cb * 255.0 * t * 0.8) as u8;
                }
            }
        }
    }
    img
}

fn dusk() -> RgbaImage {
    let (w, h) = (1920, 1080);
    let mut img = gradient(w, h, (0.13, 0.13, 0.18), (0.02, 0.02, 0.05));
    let sun_x = (w / 2) as f64;
    let sun_y = (h as f64 * 0.55) as f64;
    let r = 150.0;
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel_mut(x, y);
            let dx = x as f64 - sun_x;
            let dy = y as f64 - sun_y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < r && (y as f64) < sun_y {
                let t = d / r;
                let cr = 1.0 - t * 0.35;
                let cg = 0.72 - t * 0.25;
                let cb = 0.36 - t * 0.05;
                p[0] = (cr * 255.0) as u8;
                p[1] = (cg * 255.0) as u8;
                p[2] = (cb * 255.0) as u8;
            } else if d < r * 3.0 {
                let t = (1.0 - d / (r * 3.0)).max(0.0) * 0.35;
                p[0] = (p[0] as f64 + 1.0 * 255.0 * t).min(255.0) as u8;
                p[1] = (p[1] as f64 + 0.6 * 255.0 * t).min(255.0) as u8;
                p[2] = (p[2] as f64 + 0.3 * 255.0 * t).min(255.0) as u8;
            }
        }
    }
    img
}

fn waves() -> RgbaImage {
    let (w, h) = (1920, 1080);
    let mut img = gradient(w, h, (8.0, 20.0, 40.0), (2.0, 4.0, 14.0));
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel_mut(x, y);
            let v = (x as f64 / w as f64 * 4.0 + y as f64 / h as f64 * 3.0).sin() * 0.5
                + (x as f64 / w as f64 * 9.0 - y as f64 / h as f64 * 2.0).sin() * 0.25;
            let t = (v * 0.5 + 0.5) * 0.5;
            p[0] = (p[0] as f64 * (1.0 - t) + 0.1 * 255.0 * t) as u8;
            p[1] = (p[1] as f64 * (1.0 - t) + 0.9 * 255.0 * t) as u8;
            p[2] = (p[2] as f64 * (1.0 - t) + 1.0 * 255.0 * t) as u8;
        }
    }
    img
}

fn grid() -> RgbaImage {
    let (w, h) = (1920, 1080);
    let mut img = gradient(w, h, (0.10, 0.10, 0.13), (0.04, 0.04, 0.06));
    let step = 90.0;
    for y in 0..h {
        for x in 0..w {
            let fx = x as f64 % step;
            let fy = y as f64 % step;
            let near_line = fx < 1.5 || fy < 1.5;
            let p = img.get_pixel_mut(x, y);
            if near_line {
                p[0] = (p[0] as f64 * 0.6 + 0.5 * 255.0 * 0.4) as u8;
                p[1] = (p[1] as f64 * 0.6 + 0.55 * 255.0 * 0.4) as u8;
                p[2] = (p[2] as f64 * 0.6 + 0.7 * 255.0 * 0.4) as u8;
            }
            let dcx = (x as f64 - w as f64 / 2.0) / w as f64;
            let dcy = (y as f64 - h as f64 / 2.0) / h as f64;
            if dcx * dcx + dcy * dcy < 0.0012 {
                p[0] = 124;
                p[1] = 58;
                p[2] = 237;
            }
        }
    }
    img
}

fn gen_pulse_gif(path: &std::path::Path) {
    let (w, h) = (480, 270);
    let mut frames: Vec<Frame> = Vec::new();
    for i in 0..30 {
        let t = i as f64 / 29.0;
        let mut img = RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let nx = x as f64 / w as f64;
                let ny = y as f64 / h as f64;
                let d = ((nx - 0.5).powi(2) + (ny - 0.5).powi(2)).sqrt();
                let pulse = (d * 8.0 - t * 4.0).sin();
                let glow = (pulse * 0.5 + 0.5).powf(3.0) * (1.0 - d);
                let base = 0.03 + 0.05 * ny;
                let r = (base * 255.0 + glow * 120.0 * (1.0 - t * 0.3)).min(255.0) as u8;
                let g = (base * 255.0 + glow * 200.0 * t).min(255.0) as u8;
                let b = (base * 255.0 + glow * 240.0 * (0.5 + 0.5 * t)).min(255.0) as u8;
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        frames.push(Frame::new(img));
    }
    let mut encoder = image::codecs::gif::GifEncoder::new_with_speed(
        std::fs::File::create(path).unwrap(),
        10,
    );
    let _ = encoder.encode_frames(frames.into_iter());
}
