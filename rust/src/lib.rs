//! Canvas kecil: raster 2D perangkat lunak + RNG deterministik + noise.
//! Semua digambar dalam koordinat piksel, warna ARGB (0xAARRGGBB).

pub mod ai;
pub mod avatar;
pub mod jni;
pub mod wallpapers;

pub type Argb = u32;

pub struct Rng {
    s: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { s: seed ^ 0x9E37_79B9_7F4A_7C15 }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n.max(1)
    }

    pub fn pick<'a, T>(&mut self, arr: &'a [T]) -> &'a T {
        &arr[self.below(arr.len())]
    }
}

pub fn argb(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// p < 0 -> gelapkan, p > 0 -> terangkan (0..1)
pub fn shade(c: Argb, p: f32) -> Argb {
    let a = ((c >> 24) & 0xFF) as f32;
    let r = ((c >> 16) & 0xFF) as f32;
    let g = ((c >> 8) & 0xFF) as f32;
    let b = (c & 0xFF) as f32;
    let t = if p < 0.0 { 0.0 } else { 255.0 };
    let k = p.abs();
    let mix = |ch: f32| (ch + (t - ch) * k).round().clamp(0.0, 255.0) as u8;
    argb(mix(r), mix(g), mix(b), a as u8)
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Argb>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![0xFF00_0000; w * h] }
    }

    fn blend(&mut self, x: i64, y: i64, c: Argb) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        let a = ((c >> 24) & 0xFF) as f32 / 255.0;
        if a >= 1.0 {
            self.px[i] = c | 0xFF00_0000;
            return;
        }
        let d = self.px[i];
        let inv = 1.0 - a;
        let mix = |sc: u32, dc: u32| -> u8 {
            (sc as f32 * a + dc as f32 * inv).round().clamp(0.0, 255.0) as u8
        };
        let r = mix((c >> 16) & 0xFF, (d >> 16) & 0xFF);
        let g = mix((c >> 8) & 0xFF, (d >> 8) & 0xFF);
        let b = mix(c & 0xFF, d & 0xFF);
        self.px[i] = argb(r, g, b, 255);
    }

    pub fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Argb) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let x0 = (cx - rx).floor().max(0.0) as i64;
        let x1 = (cx + rx).ceil().min(self.w as f32 - 1.0) as i64;
        let y0 = (cy - ry).floor().max(0.0) as i64;
        let y1 = (cy + ry).ceil().min(self.h as f32 - 1.0) as i64;
        for y in y0..=y1 {
            let dy = (y as f32 - cy) / ry;
            let dy2 = dy * dy;
            for x in x0..=x1 {
                let dx = (x as f32 - cx) / rx;
                if dx * dx + dy2 <= 1.0 {
                    self.blend(x, y, c);
                }
            }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Argb) {
        self.fill_ellipse(cx, cy, r, r, c);
    }

    pub fn fill_polygon(&mut self, pts: &[(f32, f32)], c: Argb) {
        if pts.len() < 3 {
            return;
        }
        let alpha = ((c >> 24) & 0xFF) as f32 / 255.0;
        if alpha <= 0.0 {
            return;
        }
        let min_y = pts.iter().fold(f32::MAX, |m, p| m.min(p.1)).floor().max(0.0) as i64;
        let max_y = pts
            .iter()
            .fold(f32::MIN, |m, p| m.max(p.1))
            .ceil()
            .min(self.h as f32 - 1.0) as i64;
        let mut xs: Vec<f32> = Vec::with_capacity(8);
        let n = pts.len();
        for y in min_y..=max_y {
            let yc = y as f32 + 0.5;
            xs.clear();
            for i in 0..n {
                let (x1, y1) = pts[i];
                let (x2, y2) = pts[(i + 1) % n];
                if (y1 <= yc && y2 > yc) || (y2 <= yc && y1 > yc) {
                    xs.push(x1 + (yc - y1) / (y2 - y1) * (x2 - x1));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut i = 0;
            while i + 1 < xs.len() {
                let x0 = (xs[i].ceil().max(0.0)) as i64;
                let x1 = (xs[i + 1].floor()).min(self.w as f32 - 1.0) as i64;
                for x in x0..=x1 {
                    self.blend(x, y, c);
                }
                i += 2;
            }
        }
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Argb) {
        let pts = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        self.fill_polygon(&pts, c);
    }

    /// "Stroke" = rangkaian titik bulat mengikuti polyline.
    pub fn dot_stroke(&mut self, pts: &[(f32, f32)], r: f32, c: Argb) {
        if pts.len() < 2 {
            return;
        }
        let step = (r * 0.7).max(0.5);
        for i in 0..pts.len() - 1 {
            let (x1, y1) = pts[i];
            let (x2, y2) = pts[i + 1];
            let d = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
            let n = ((d / step).ceil() as usize).max(1);
            for k in 0..=n {
                let t = k as f32 / n as f32;
                self.fill_circle(x1 + (x2 - x1) * t, y1 + (y2 - y1) * t, r, c);
            }
        }
    }

    /// Turunkan resolusi setengah (supersampling 2x -> antialias).
    pub fn downsample2(self) -> Canvas {
        let (w, h) = (self.w / 2, self.h / 2);
        if w == 0 || h == 0 {
            return self;
        }
        let mut out = Canvas::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let i = (y * 2) * self.w + x * 2;
                let pxs = [self.px[i], self.px[i + 1], self.px[i + self.w], self.px[i + self.w + 1]];
                let mut r = 0u32;
                let mut g = 0u32;
                let mut b = 0u32;
                for p in pxs {
                    r += (p >> 16) & 0xFF;
                    g += (p >> 8) & 0xFF;
                    b += p & 0xFF;
                }
                out.px[y * w + x] = argb((r / 4) as u8, (g / 4) as u8, (b / 4) as u8, 255);
            }
        }
        out
    }
}

pub type Pt = (f32, f32);

pub fn quad(p0: Pt, p1: Pt, p2: Pt, n: usize) -> Vec<Pt> {
    (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let u = 1.0 - t;
            (
                u * u * p0.0 + 2.0 * t * u * p1.0 + t * t * p2.0,
                u * u * p0.1 + 2.0 * t * u * p1.1 + t * t * p2.1,
            )
        })
        .collect()
}

/// Rangkaian kurva Q (seperti path SVG "Q ... Q ...").
pub fn quad_chain(start: Pt, segs: &[(Pt, Pt)], n: usize) -> Vec<Pt> {
    let mut pts = Vec::with_capacity(segs.len() * n + 1);
    let mut cur = start;
    pts.push(cur);
    for &(ctrl, end) in segs {
        let seg = quad(cur, ctrl, end, n);
        pts.extend_from_slice(&seg[1..]);
        cur = end;
    }
    pts
}

pub fn rotate_pt(p: Pt, cx: f32, cy: f32, a: f32) -> Pt {
    let (s, c) = a.sin_cos();
    let (dx, dy) = (p.0 - cx, p.1 - cy);
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

pub fn ellipse_pts(cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<Pt> {
    (0..n)
        .map(|k| {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (rx * t.cos(), ry * t.sin());
            rotate_pt((cx + x, cy + y), cx, cy, rot)
        })
        .collect()
}

pub fn star_pts(cx: f32, cy: f32, ro: f32, ri: f32, rot: f32) -> Vec<Pt> {
    (0..10)
        .map(|k| {
            let r = if k % 2 == 0 { ro } else { ri };
            let a = rot + k as f32 * std::f32::consts::PI / 5.0;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// h dalam derajat, s dalam persen (0-100), l dalam 0..1
pub fn hsl(h: f32, s_pct: f32, l: f32) -> Argb {
    let s = (s_pct / 100.0).clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h % 360.0 + 360.0) % 360.0 / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let ch = |v: f32| ((v * 255.0).round().clamp(0.0, 255.0)) as u8;
    argb(ch(r1 + m), ch(g1 + m), ch(b1 + m), 255)
}

fn hash2(x: i64, y: i64, seed: u64) -> f32 {
    let mut h = (x as u64)
        .wrapping_mul(3747_613_93)
        .wrapping_add((y as u64).wrapping_mul(6682_652_63))
        .wrapping_add(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    h ^= h >> 13;
    h = h.wrapping_mul(1274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 0x00FF_FFFF as f32
}

pub fn value_noise(x: f32, y: f32, seed: u64) -> f32 {
    let xi = x.floor() as i64;
    let yi = y.floor() as i64;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let a = hash2(xi, yi, seed);
    let b = hash2(xi + 1, yi, seed);
    let c = hash2(xi, yi + 1, seed);
    let d = hash2(xi + 1, yi + 1, seed);
    let u = s(xf);
    let v = s(yf);
    lerp(lerp(a, b, u), lerp(c, d, u), v)
}

pub fn fbm(x: f32, y: f32, seed: u64, octaves: u32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += amp * value_noise(x * freq, y * freq, seed + o as u64 * 1013);
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

pub fn palette_lerp(c1: Argb, c2: Argb, t: f32) -> Argb {
    let t = t.clamp(0.0, 1.0);
    let mix = |sc: u32, dc: u32| -> u8 { (sc as f32 + (dc as f32 - sc as f32) * t).round().clamp(0.0, 255.0) as u8 };
    argb(
        mix((c1 >> 16) & 0xFF, (c2 >> 16) & 0xFF),
        mix((c1 >> 8) & 0xFF, (c2 >> 8) & 0xFF),
        mix(c1 & 0xFF, c2 & 0xFF),
        255,
    )
}

pub const SKINS: [Argb; 8] = [
    0xFFFF_E3D0, 0xFFFD_D8B8, 0xFFF3_C39C, 0xFFE8_AD83, 0xFFD2_956B, 0xFFB9_7A4E, 0xFF96_593A,
    0xFF7A_4630,
];

pub const HAIRS: [Argb; 14] = [
    0xFF2B_2B3A, 0xFF3F_3351, 0xFF5D_4037, 0xFF8D_5524, 0xFFC9_8A3D, 0xFFF0_C75E, 0xFFF5_F0E6,
    0xFFBC_D4E6, 0xFF8E_CAE6, 0xFFFF_8FAB, 0xFFC7_7DFF, 0xFF70_E000, 0xFFFF_5D8F, 0xFF00_B4D8,
];

pub const IRIS: [Argb; 8] = [
    0xFF5A_A9E6, 0xFF8E_CAE6, 0xFF70_E000, 0xFFF0_C75E, 0xFFFF_5D8F, 0xFFC7_7DFF, 0xFF00_B4D8,
    0xFFEF_476F,
];

pub const CLOTHES: [Argb; 9] = [
    0xFFFF_5D8F, 0xFF5A_A9E6, 0xFF70_E000, 0xFFF0_C75E, 0xFFC7_7DFF, 0xFF00_B4D8, 0xFFEF_476F,
    0xFFFF_8FAB, 0xFF40_916C,
];
