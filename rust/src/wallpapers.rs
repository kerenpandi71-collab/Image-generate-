//! 5 wallpaper prosedural: sunset gunung, ombak, mandala, malam berbintang, nebula.

use crate::*;

pub fn render(w: usize, h: usize, seed: u64, sub_in: i64) -> Canvas {
    let mut rng = Rng::new(seed ^ 0x5DEE_CE66);
    let sub = if sub_in <= 0 || sub_in > 5 {
        rng.below(5) + 1
    } else {
        sub_in as usize
    };
    let mut cv = Canvas::new(w, h);
    match sub {
        1 => sunset(&mut cv, &mut rng),
        2 => waves(&mut cv, &mut rng),
        3 => mandala(&mut cv, &mut rng),
        4 => starry(&mut cv, &mut rng),
        _ => nebula(&mut cv, &mut rng),
    }
    cv
}

fn grad_rows(cv: &mut Canvas, stops: &[Argb]) {
    let rows = 240;
    let seg = (stops.len() - 1) as f32;
    for i in 0..rows {
        let t = i as f32 / (rows - 1) as f32;
        let f = t * seg;
        let idx = (f as usize).min(stops.len() - 2);
        let c = palette_lerp(stops[idx], stops[idx + 1], f - idx as f32);
        let y = i as f32 * cv.h as f32 / rows as f32;
        let hgt = cv.h as f32 / rows as f32 + 1.0;
        cv.fill_rect(0.0, y, cv.w as f32, hgt, c);
    }
}

fn mountains(cv: &mut Canvas, rng: &mut Rng, layers: u32, base: f32, amp: f32, c0: Argb, c1: Argb) {
    let seed = rng.next_u64();
    let w = cv.w as f32;
    for l in 0..layers {
        let t = l as f32 / (layers - 1).max(1) as f32;
        let col = palette_lerp(c0, c1, t);
        let by = base + t * cv.h as f32 * 0.10;
        let a = amp * (1.0 - t * 0.45);
        let freq = 0.004 * (1.0 + l as f32 * 0.7);
        let mut pts: Vec<Pt> = Vec::with_capacity(cv.w / 4 + 4);
        let mut x = 0.0f32;
        while x <= w {
            let y = by - a * fbm(x * freq, l as f32 * 13.7, seed, 4);
            pts.push((x, y));
            x += 4.0;
        }
        pts.push((w, cv.h as f32));
        pts.push((0.0, cv.h as f32));
        cv.fill_polygon(&pts, col);
    }
}

fn birds(cv: &mut Canvas, rng: &mut Rng, n: usize, c: Argb) {
    for _ in 0..n {
        let x = rng.range(0.1, 0.9) * cv.w as f32;
        let y = rng.range(0.1, 0.45) * cv.h as f32;
        let s = rng.range(8.0, 16.0);
        cv.dot_stroke(&[(x - s, y), (x, y - s * 0.45), (x + s, y)], 2.2, c);
    }
}

fn sunset(cv: &mut Canvas, rng: &mut Rng) {
    let hue = rng.range(15.0, 60.0);
    grad_rows(
        cv,
        &[
            hsl(hue, 85.0, 0.72),
            hsl(hue + 18.0, 90.0, 0.62),
            hsl(hue + 40.0, 85.0, 0.55),
        ],
    );
    let sun_x = rng.range(0.35, 0.65) * cv.w as f32;
    let sun_y = rng.range(0.35, 0.5) * cv.h as f32;
    let r = cv.w as f32 * rng.range(0.10, 0.15);
    for d in 1..6 {
        cv.fill_circle(sun_x, sun_y, r * (1.0 + d as f32 * 0.35), ((90 - d * 17) as u32) << 24 | 0x00FF_F7AE);
    }
    cv.fill_circle(sun_x, sun_y, r, 0xFFFF_F7AE);
    birds(cv, rng, 4, 0xB355_2B3A);
    mountains(
        cv,
        rng,
        3,
        cv.h as f32 * 0.52,
        cv.h as f32 * 0.14,
        hsl(hue + 160.0, 45.0, 0.42),
        hsl(hue + 170.0, 50.0, 0.18),
    );
}

fn waves(cv: &mut Canvas, rng: &mut Rng) {
    let hue = rng.range(160.0, 240.0);
    grad_rows(cv, &[hsl(hue, 60.0, 0.85), hsl(hue + 20.0, 65.0, 0.75)]);
    let seed = rng.next_u64();
    let bands = 6;
    for b in 0..bands {
        let t = b as f32 / (bands - 1) as f32;
        let col = palette_lerp(hsl(hue + 15.0, 70.0, 0.62), hsl(hue + 35.0, 75.0, 0.28), t);
        let base = cv.h as f32 * (0.30 + 0.11 * b as f32);
        let a1 = cv.h as f32 * rng.range(0.02, 0.05);
        let a2 = cv.h as f32 * rng.range(0.01, 0.03);
        let f1 = rng.range(0.006, 0.012);
        let f2 = rng.range(0.015, 0.03);
        let p1 = rng.range(0.0, 6.28);
        let p2 = rng.range(0.0, 6.28);
        let mut pts: Vec<Pt> = Vec::with_capacity(cv.w / 3 + 4);
        let mut x = 0.0f32;
        while x <= cv.w as f32 {
            let y = base + a1 * (x * f1 + p1).sin() + a2 * (x * f2 + p2).sin() + fbm(x * 0.003, b as f32 * 7.7, seed, 2) * 24.0;
            pts.push((x, y));
            x += 3.0;
        }
        pts.push((cv.w as f32, cv.h as f32));
        pts.push((0.0, cv.h as f32));
        cv.fill_polygon(&pts, col);
        if b % 2 == 1 {
            for k in 0..12 {
                let fx = k as f32 / 11.0 * cv.w as f32;
                let y = base + a1 * (fx * f1 + p1).sin() + a2 * (fx * f2 + p2).sin() + fbm(fx * 0.003, b as f32 * 7.7, seed, 2) * 24.0;
                cv.fill_circle(fx, y - 4.0, rng.range(1.5, 3.5), 0x99FF_FFFF);
            }
        }
    }
}

fn mandala(cv: &mut Canvas, rng: &mut Rng) {
    let hue = rng.range(0.0, 360.0);
    grad_rows(cv, &[hsl(hue, 60.0, 0.10), hsl(hue + 30.0, 55.0, 0.16)]);
    let cx = cv.w as f32 / 2.0;
    let cy = cv.h as f32 / 2.0;
    let sym = 8 + rng.below(9);
    let max_r = cv.w.min(cv.h) as f32 * 0.48;
    let rings = 5;
    for ring in (1..=rings).rev() {
        let t = ring as f32 / rings as f32;
        let r = max_r * t;
        let col = hsl(hue + t * 120.0, 75.0, 0.35 + 0.35 * (1.0 - t));
        let petal_r = r / sym as f32 * 2.6;
        for j in 0..sym {
            let ang = j as f32 * std::f32::consts::TAU / sym as f32 + ring as f32 * 0.25;
            let px = cx + ang.cos() * r;
            let py = cy + ang.sin() * r;
            let pts = ellipse_pts(px, py, petal_r, petal_r * 0.45, ang, 30);
            cv.fill_polygon(&pts, (col & 0x00FF_FFFF) | 0xB300_0000);
            let dpts = ellipse_pts(px, py, petal_r * 0.55, petal_r * 0.24, ang, 24);
            cv.fill_polygon(&dpts, (hsl(hue + t * 120.0 + 40.0, 80.0, 0.75) & 0x00FF_FFFF) | 0x8000_0000);
        }
        let ring_pts = ellipse_pts(cx, cy, r * 0.96, r * 0.96, 0.0, 72);
        cv.dot_stroke(&ring_pts, 2.0, (hsl(hue + t * 120.0, 60.0, 0.8) & 0x00FF_FFFF) | 0x5500_0000);
    }
    for j in 0..sym {
        let ang = j as f32 * std::f32::consts::TAU / sym as f32;
        let star = star_pts(cx + ang.cos() * max_r * 0.28, cy + ang.sin() * max_r * 0.28, max_r * 0.05, max_r * 0.02, ang);
        cv.fill_polygon(&star, 0xCCFF_F7AE);
    }
    cv.fill_circle(cx, cy, max_r * 0.10, 0xFFFF_F7AE);
    cv.fill_circle(cx, cy, max_r * 0.055, hsl(hue, 85.0, 0.55));
}

fn starry(cv: &mut Canvas, rng: &mut Rng) {
    grad_rows(
        cv,
        &[
            hsl(230.0, 60.0, 0.08),
            hsl(245.0, 55.0, 0.14),
            hsl(265.0, 50.0, 0.20),
        ],
    );
    for _ in 0..260 {
        let x = rng.range(0.0, 1.0) * cv.w as f32;
        let y = rng.range(0.0, 0.72) * cv.h as f32;
        let r = rng.range(0.8, 2.6) * (cv.w as f32 / 400.0);
        let b = rng.range(0.4, 1.0);
        cv.fill_circle(x, y, r, (((b * 255.0) as u32) << 24) | 0x00FF_FFFF);
        if r > 2.0 {
            cv.dot_stroke(&[(x - r * 3.0, y), (x + r * 3.0, y)], r * 0.5, 0x66FF_FFFF);
            cv.dot_stroke(&[(x, y - r * 3.0), (x, y + r * 3.0)], r * 0.5, 0x66FF_FFFF);
        }
    }
    let mx = rng.range(0.15, 0.85) * cv.w as f32;
    let my = rng.range(0.12, 0.3) * cv.h as f32;
    let mr = cv.w as f32 * rng.range(0.06, 0.09);
    cv.fill_circle(mx, my, mr * 1.9, 0x26FF_F7D1);
    cv.fill_circle(mx, my, mr, 0xFFF6_F3D5);
    cv.fill_circle(mx - mr * 0.3, my - mr * 0.2, mr * 0.18, 0x33D9_D2B3);
    cv.fill_circle(mx + mr * 0.25, my + mr * 0.3, mr * 0.12, 0x33D9_D2B3);
    mountains(
        cv,
        rng,
        2,
        cv.h as f32 * 0.72,
        cv.h as f32 * 0.12,
        hsl(245.0, 45.0, 0.10),
        hsl(250.0, 50.0, 0.05),
    );
}

fn nebula(cv: &mut Canvas, rng: &mut Rng) {
    let seed = rng.next_u64();
    let hue = rng.range(210.0, 330.0);
    let sc = 0.004 * (400.0 / cv.w.min(cv.h) as f32).max(0.5);
    let s1 = seed ^ 0x1234;
    let s2 = seed ^ 0x5678;
    let s3 = seed ^ 0x9ABC;
    for y in 0..cv.h {
        for x in 0..cv.w {
            let fx = x as f32 * sc;
            let fy = y as f32 * sc;
            let nx = fbm(fx, fy, s1, 4);
            let ny = fbm(fx + 100.0, fy, s2, 4);
            let v = fbm(fx + nx * 90.0, fy + ny * 90.0, s3, 5);
            let t = v.clamp(0.0, 1.0);
            let c = if t < 0.4 {
                palette_lerp(hsl(235.0, 70.0, 0.06), hsl(hue, 70.0, 0.22), t / 0.4)
            } else if t < 0.7 {
                palette_lerp(hsl(hue, 70.0, 0.22), hsl(hue + 30.0, 80.0, 0.42), (t - 0.4) / 0.3)
            } else {
                palette_lerp(hsl(hue + 30.0, 80.0, 0.42), hsl(hue + 60.0, 90.0, 0.68), (t - 0.7) / 0.3)
            };
            cv.px[y * cv.w + x] = c;
        }
    }
    for _ in 0..200 {
        let x = rng.range(0.0, 1.0) * cv.w as f32;
        let y = rng.range(0.0, 1.0) * cv.h as f32;
        let b = rng.range(0.5, 1.0);
        cv.fill_circle(x, y, rng.range(0.8, 2.2), (((b * 255.0) as u32) << 24) | 0x00FF_FFFF);
    }
}
