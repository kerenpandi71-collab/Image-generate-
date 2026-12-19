//! Renderer avatar anime chibi — port dari versi web (SVG) ke raster perangkat lunak.
//! Ruang logis 400x520, dirender pada 2x resolusi lalu diturunkan (antialias).

use crate::*;

type Col = Argb;

const DARK: Argb = 0xFF2B_2B3A;

struct Ctx {
    su: f32,
    sv: f32,
}

impl Ctx {
    fn x(&self, x: f32) -> f32 {
        x * self.su
    }
    fn y(&self, y: f32) -> f32 {
        y * self.sv
    }
    fn pt(&self, p: Pt) -> Pt {
        (p.0 * self.su, p.1 * self.sv)
    }
    fn r(&self, r: f32) -> f32 {
        r * ((self.su + self.sv) / 2.0)
    }
    fn poly(&self, pts: &[Pt]) -> Vec<Pt> {
        pts.iter().map(|&p| self.pt(p)).collect()
    }
    fn ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pt> {
        self.poly(&ellipse_pts(cx, cy, rx, ry, 0.0, 36))
    }
}

fn fill_ellipse_l(cv: &mut Canvas, ctx: &Ctx, cx: f32, cy: f32, rx: f32, ry: f32, c: Col) {
    cv.fill_ellipse(ctx.x(cx), ctx.y(cy), rx * ctx.su, ry * ctx.sv, c);
}

fn fill_poly_l(cv: &mut Canvas, ctx: &Ctx, pts: &[Pt], c: Col) {
    let p = ctx.poly(pts);
    cv.fill_polygon(&p, c);
}

fn stroke_l(cv: &mut Canvas, ctx: &Ctx, pts: &[Pt], r: f32, c: Col) {
    let p = ctx.poly(pts);
    cv.dot_stroke(&p, ctx.r(r), c);
}

// ---------- latar ----------

fn gradient(cv: &mut Canvas, ctx: &Ctx, c1: Argb, c2: Argb) {
    let rows = 80;
    for i in 0..rows {
        let t = i as f32 / (rows - 1) as f32;
        let y0 = ctx.y(520.0 * i as f32 / rows as f32);
        let y1 = ctx.y(520.0 * (i + 1) as f32 / rows as f32);
        let c = palette_lerp(c1, c2, t);
        cv.fill_rect(0.0, y0, cv.w as f32, (y1 - y0) + 1.0, c);
    }
}

fn background(cv: &mut Canvas, ctx: &Ctx, rng: &mut Rng, hc: Col) {
    let kind = rng.below(5);
    let hue = rng.range(0.0, 360.0);
    match kind {
        0 => gradient(
            cv,
            ctx,
            hsl(hue, 70.0, 0.80),
            hsl((hue + 50.0) % 360.0, 75.0, 0.66),
        ),
        1 => {
            gradient(cv, ctx, hsl(hue, 70.0, 0.80), hsl(hue, 70.0, 0.80));
            let c2 = hsl((hue + 50.0) % 360.0, 75.0, 0.66);
            let cc = shade(c2, -0.2) & 0x00FF_FFFF | 0x8000_0000;
            let mut y = 20.0;
            let mut row = 0;
            while y < 520.0 {
                let mut x = 20.0 + if row % 2 == 1 { 22.0 } else { 0.0 };
                while x < 400.0 {
                    fill_ellipse_l(cv, ctx, x, y, 7.0, 7.0, cc);
                    x += 44.0;
                }
                y += 44.0;
                row += 1;
            }
        }
        2 => {
            gradient(cv, ctx, hsl(35.0, 90.0, 0.82), hsl(320.0, 80.0, 0.78));
            fill_ellipse_l(cv, ctx, 200.0, 330.0, 120.0, 120.0, 0x8CFF_F7AE);
        }
        3 => {
            gradient(cv, ctx, hsl(hue, 70.0, 0.80), hsl(hue, 70.0, 0.80));
            let c2 = shade(hsl((hue + 50.0) % 360.0, 75.0, 0.66), -0.05) & 0x00FF_FFFF | 0x5900_0000;
            for i in -6..14 {
                let cx = i as f32 * 42.0;
                let rot = 18.0f32.to_radians();
                let pts: Vec<Pt> = [
                    (cx, -40.0),
                    (cx + 18.0, -40.0),
                    (cx + 18.0, 600.0),
                    (cx, 600.0),
                ]
                .iter()
                .map(|&p| rotate_pt(p, cx, 260.0, rot))
                .collect();
                fill_poly_l(cv, ctx, &pts, c2);
            }
        }
        _ => gradient(cv, ctx, hsl(hue, 70.0, 0.80), hsl(hue, 70.0, 0.80)),
    }
    let _ = hc;
}

// ---------- rambut ----------

struct Hair {
    name: &'static str,
    back: Vec<(Vec<Pt>, Col)>,
    back_ellipses: Vec<(f32, f32, f32, f32, Col)>,
    back_circles: Vec<(f32, f32, f32, Col)>,
    front: Vec<(Vec<Pt>, Col)>,
}

fn cap_path(bottom: &[([f32; 2], [f32; 2])]) -> Vec<Pt> {
    let start = (108.0, 200.0);
    let segs: Vec<(Pt, Pt)> = bottom
        .iter()
        .map(|(c, e)| ((c[0], c[1]), (e[0], e[1])))
        .collect();
    let mut pts = quad_chain((100.0, 88.0), &[((200.0, 86.0), (300.0, 88.0))], 24);
    let head_top = quad_chain((300.0, 88.0), &[((292.0, 200.0), (292.0, 200.0))], 1);
    let _ = head_top;
    let rest = quad_chain((300.0, 88.0), &segs, 24);
    let mut full = quad_chain(start, &[((100.0, 88.0), (200.0, 86.0))], 24);
    full.extend_from_slice(&rest[1..]);
    full
}

fn side_locks(hc: Col) -> Vec<(Vec<Pt>, Col)> {
    vec![
        (
            quad_chain(
                (108.0, 190.0),
                &[((98.0, 245.0), (112.0, 272.0)), ((124.0, 244.0), (122.0, 205.0))],
                20,
            ),
            hc,
        ),
        (
            quad_chain(
                (292.0, 190.0),
                &[((302.0, 245.0), (288.0, 272.0)), ((276.0, 244.0), (278.0, 205.0))],
                20,
            ),
            hc,
        ),
    ]
}

fn hair_style(style: &str, hc: Col) -> Hair {
    let dark = shade(hc, -0.25);
    let light = shade(hc, 0.22);
    match style {
        "twinTails" => Hair {
            name: "Twin Tails",
            back: vec![(
                quad_chain(
                    (100.0, 190.0),
                    &[
                        ((38.0, 225.0), (52.0, 330.0)),
                        ((56.0, 362.0), (78.0, 352.0)),
                        ((64.0, 262.0), (104.0, 212.0)),
                    ],
                    20,
                ),
                hc,
            ), (
                quad_chain(
                    (300.0, 190.0),
                    &[
                        ((362.0, 225.0), (348.0, 330.0)),
                        ((344.0, 362.0), (322.0, 352.0)),
                        ((336.0, 262.0), (296.0, 212.0)),
                    ],
                    20,
                ),
                hc,
            )],
            back_ellipses: vec![(200.0, 185.0, 106.0, 100.0, hc)],
            back_circles: vec![(97.0, 205.0, 14.0, light), (303.0, 205.0, 14.0, light)],
            front: vec![(
                cap_path(&[
                    ([284.0, 162.0], [258.0, 176.0]),
                    ([240.0, 132.0], [214.0, 150.0]),
                    ([200.0, 134.0], [186.0, 150.0]),
                    ([160.0, 132.0], [142.0, 176.0]),
                    ([116.0, 162.0], [108.0, 200.0]),
                ]),
                hc,
            )]
            .into_iter()
            .chain(side_locks(hc))
            .collect(),
        },
        "longStraight" => Hair {
            name: "Rambut Panjang",
            back: vec![
                (
                    quad_chain(
                        (92.0, 205.0),
                        &[
                            ((86.0, 82.0), (200.0, 82.0)),
                            ((314.0, 82.0), (308.0, 205.0)),
                            ((316.0, 425.0), (200.0, 448.0)),
                            ((84.0, 425.0), (92.0, 205.0)),
                        ],
                        24,
                    ),
                    hc,
                ),
                (
                    quad_chain(
                        (92.0, 205.0),
                        &[
                            ((86.0, 82.0), (200.0, 82.0)),
                            ((314.0, 82.0), (308.0, 205.0)),
                            ((312.0, 300.0), (88.0, 300.0)),
                            ((88.0, 300.0), (92.0, 205.0)),
                        ],
                        24,
                    ),
                    (dark & 0x00FF_FFFF) | 0x5900_0000,
                ),
            ],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![(
                cap_path(&[
                    ([282.0, 160.0], [255.0, 175.0]),
                    ([236.0, 130.0], [212.0, 150.0]),
                    ([200.0, 133.0], [188.0, 150.0]),
                    ([164.0, 130.0], [145.0, 175.0]),
                    ([118.0, 160.0], [108.0, 200.0]),
                ]),
                hc,
            )]
            .into_iter()
            .chain(side_locks(hc))
            .collect(),
        },
        "ponytail" => Hair {
            name: "Kuncir Kuda",
            back: vec![
                (
                    quad_chain(
                        (292.0, 165.0),
                        &[
                            ((360.0, 185.0), (350.0, 305.0)),
                            ((345.0, 348.0), (318.0, 338.0)),
                            ((340.0, 235.0), (282.0, 205.0)),
                        ],
                        20,
                    ),
                    hc,
                ),
                (
                    quad_chain(
                        (104.0, 195.0),
                        &[((96.0, 90.0), (200.0, 88.0)), ((304.0, 90.0), (296.0, 195.0))],
                        24,
                    ),
                    hc,
                ),
            ],
            back_ellipses: vec![],
            back_circles: vec![(290.0, 172.0, 15.0, light)],
            front: vec![(
                cap_path(&[
                    ([280.0, 158.0], [250.0, 172.0]),
                    ([232.0, 128.0], [210.0, 148.0]),
                    ([198.0, 132.0], [186.0, 150.0]),
                    ([158.0, 132.0], [140.0, 176.0]),
                    ([116.0, 160.0], [108.0, 200.0]),
                ]),
                hc,
            )]
            .into_iter()
            .chain(side_locks(hc))
            .collect(),
        },
        "bob" => Hair {
            name: "Bob",
            back: vec![(
                quad_chain(
                    (100.0, 205.0),
                    &[
                        ((94.0, 82.0), (200.0, 82.0)),
                        ((306.0, 82.0), (300.0, 205.0)),
                        ((300.0, 262.0), (272.0, 270.0)),
                        ((128.0, 270.0), (100.0, 262.0)),
                        ((100.0, 262.0), (100.0, 205.0)),
                    ],
                    24,
                ),
                hc,
            )],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![(
                {
                    let mut pts = quad_chain((108.0, 200.0), &[((100.0, 88.0), (200.0, 86.0))], 24);
                    pts.extend(quad_chain((200.0, 86.0), &[((300.0, 88.0), (292.0, 200.0))], 24)[1..].to_vec());
                    pts.push((288.0, 196.0));
                    pts.extend(
                        quad_chain(
                            (288.0, 196.0),
                            &[
                                ((270.0, 178.0), (250.0, 190.0)),
                                ((240.0, 160.0), (220.0, 172.0)),
                                ((200.0, 158.0), (180.0, 172.0)),
                                ((160.0, 160.0), (150.0, 190.0)),
                                ((130.0, 178.0), (112.0, 196.0)),
                            ],
                            20,
                        )[1..]
                            .to_vec(),
                    );
                    pts.push((108.0, 200.0));
                    pts
                },
                hc,
            )]
            .into_iter()
            .chain(side_locks(hc))
            .collect(),
        },
        "fringe" => Hair {
            name: "Poni Belah",
            back: vec![],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![(
                cap_path(&[
                    ([285.0, 165.0], [262.0, 178.0]),
                    ([244.0, 130.0], [218.0, 152.0]),
                    ([200.0, 136.0], [182.0, 152.0]),
                    ([156.0, 130.0], [138.0, 178.0]),
                    ([115.0, 165.0], [108.0, 200.0]),
                ]),
                hc,
            )]
            .into_iter()
            .chain(side_locks(hc))
            .collect(),
        },
        "spiky" => Hair {
            name: "Rambut Jabrik",
            back: vec![],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![
                (
                    {
                        let mut pts: Vec<Pt> = vec![
                            (110.0, 175.0), (122.0, 105.0), (148.0, 148.0), (168.0, 88.0),
                            (192.0, 138.0), (212.0, 84.0), (236.0, 136.0), (262.0, 96.0),
                            (282.0, 148.0), (292.0, 168.0),
                        ];
                        pts.extend(quad_chain((292.0, 168.0), &[((300.0, 88.0), (200.0, 86.0))], 20)[1..].to_vec());
                        pts.extend(quad_chain((200.0, 86.0), &[((100.0, 88.0), (110.0, 175.0))], 20)[1..].to_vec());
                        pts
                    },
                    hc,
                ),
                (
                    quad_chain(
                        (108.0, 195.0),
                        &[
                            ((100.0, 100.0), (200.0, 96.0)),
                            ((300.0, 100.0), (292.0, 195.0)),
                            ((280.0, 158.0), (252.0, 168.0)),
                            ((236.0, 140.0), (212.0, 158.0)),
                            ((198.0, 142.0), (184.0, 158.0)),
                            ((160.0, 140.0), (144.0, 168.0)),
                            ((118.0, 158.0), (108.0, 195.0)),
                        ],
                        20,
                    ),
                    (dark & 0x00FF_FFFF) | 0x6600_0000,
                ),
            ],
        },
        "messy" => Hair {
            name: "Berantakan",
            back: vec![],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![(
                quad_chain(
                    (108.0, 195.0),
                    &[
                        ((96.0, 96.0), (176.0, 88.0)),
                        ((188.0, 62.0), (188.0, 62.0)),
                        ((208.0, 90.0), (208.0, 90.0)),
                        ((224.0, 58.0), (224.0, 58.0)),
                        ((240.0, 92.0), (240.0, 92.0)),
                        ((304.0, 96.0), (292.0, 195.0)),
                        ((282.0, 150.0), (250.0, 165.0)),
                        ((236.0, 132.0), (210.0, 155.0)),
                        ((196.0, 136.0), (182.0, 155.0)),
                        ((156.0, 134.0), (142.0, 168.0)),
                        ((118.0, 156.0), (108.0, 195.0)),
                    ],
                    16,
                ),
                hc,
            )],
        },
        _ => Hair {
            name: "Undercut",
            back: vec![],
            back_ellipses: vec![],
            back_circles: vec![],
            front: vec![
                (
                    quad_chain(
                        (112.0, 190.0),
                        &[
                            ((108.0, 96.0), (200.0, 92.0)),
                            ((292.0, 96.0), (288.0, 190.0)),
                            ((276.0, 148.0), (244.0, 158.0)),
                            ((228.0, 122.0), (204.0, 142.0)),
                            ((188.0, 126.0), (172.0, 146.0)),
                            ((140.0, 140.0), (130.0, 172.0)),
                            ((120.0, 172.0), (112.0, 190.0)),
                        ],
                        20,
                    ),
                    hc,
                ),
                (vec![(126.0, 120.0), (170.0, 100.0), (240.0, 100.0)], light),
            ],
        },
    }
}

// ---------- mata & muka ----------

fn open_eye(cv: &mut Canvas, ctx: &Ctx, cx: f32, iris: Col) {
    // Mata anime berlapis: sclera, iris besar, pupil, gradasi bawah dan catchlight.
    fill_ellipse_l(cv, ctx, cx, 222.0, 24.0, 31.0, 0xFFFF_FFFF);
    fill_ellipse_l(cv, ctx, cx, 227.0, 18.0, 22.0, shade(iris, -0.16));
    fill_ellipse_l(cv, ctx, cx, 231.0, 14.0, 15.0, iris);
    fill_ellipse_l(cv, ctx, cx, 236.0, 10.0, 8.0, shade(iris, 0.30));
    fill_ellipse_l(cv, ctx, cx, 230.0, 7.5, 10.0, 0xFF171827);
    fill_ellipse_l(cv, ctx, cx - 7.0, 215.0, 7.0, 8.0, 0xFFFF_FFFF);
    fill_ellipse_l(cv, ctx, cx + 7.0, 238.0, 3.8, 4.5, 0xE6FF_FFFF);
    fill_ellipse_l(cv, ctx, cx - 12.0, 231.0, 2.2, 2.2, 0xFFFF_FFFF);
    stroke_l(cv, ctx, &quad((cx - 23.0, 215.0), (cx, 190.0), (cx + 23.0, 215.0), 18), 2.7, 0xFF292536);
    stroke_l(cv, ctx, &quad((cx - 18.0, 245.0), (cx, 252.0), (cx + 18.0, 245.0), 12), 1.0, 0x88734B5A);
}

fn eyes(cv: &mut Canvas, ctx: &Ctx, style: &str, iris: Col, lashes: bool) {
    match style {
        "happy" => {
            stroke_l(cv, ctx, &quad((140.0, 226.0), (158.0, 206.0), (176.0, 226.0), 16), 2.6, DARK);
            stroke_l(cv, ctx, &quad((224.0, 226.0), (242.0, 206.0), (260.0, 226.0), 16), 2.6, DARK);
        }
        "wink" => {
            open_eye(cv, ctx, 158.0, iris);
            stroke_l(cv, ctx, &quad((224.0, 224.0), (242.0, 234.0), (260.0, 224.0), 16), 2.6, DARK);
        }
        "sparkle" => {
            for cx in [158.0, 242.0] {
                fill_ellipse_l(cv, ctx, cx, 222.0, 21.0, 27.0, 0xFFFF_FFFF);
                fill_ellipse_l(cv, ctx, cx, 226.0, 15.0, 15.0, iris);
                fill_ellipse_l(cv, ctx, cx, 228.0, 7.0, 7.0, 0xFF22_222E);
                let star = star_pts(cx, 221.5, 9.5, 4.0, -0.3);
                fill_poly_l(cv, ctx, &star, 0xFFFF_FFFF);
            }
        }
        _ => {
            open_eye(cv, ctx, 158.0, iris);
            open_eye(cv, ctx, 242.0, iris);
        }
    }
    if lashes {
        stroke_l(cv, ctx, &quad((136.0, 202.0), (158.0, 188.0), (180.0, 200.0), 14), 2.2, DARK);
        stroke_l(cv, ctx, &quad((264.0, 202.0), (242.0, 188.0), (220.0, 200.0), 14), 2.2, DARK);
    }
}

fn mouth(cv: &mut Canvas, ctx: &Ctx, style: &str) {
    let s: Col = 0xFFA3_4A5A;
    match style {
        "open" => {
            let mut pts = quad((186.0, 258.0), (200.0, 276.0), (214.0, 258.0), 16);
            pts.extend(quad((214.0, 258.0), (200.0, 268.0), (186.0, 258.0), 16)[1..].to_vec());
            fill_poly_l(cv, ctx, &pts, s);
        }
        "cat" => {
            stroke_l(cv, ctx, &quad((188.0, 258.0), (194.0, 265.0), (200.0, 259.0), 10), 2.0, s);
            stroke_l(cv, ctx, &quad((200.0, 259.0), (206.0, 265.0), (212.0, 258.0), 10), 2.0, s);
        }
        _ => {
            stroke_l(cv, ctx, &quad((188.0, 258.0), (200.0, 270.0), (212.0, 258.0), 14), 2.0, s);
        }
    }
}

// ---------- outfit ----------

struct Outfit {
    name: &'static str,
    color: Col,
    sleeve_len: f32,
    draw: fn(&mut Canvas, &Ctx, Col),
}

fn hoodie(cv: &mut Canvas, ctx: &Ctx, cc: Col) {
    let dark = shade(cc, -0.28);
    fill_poly_l(cv, ctx, &[(158.0, 398.0), (192.0, 398.0), (192.0, 470.0), (158.0, 470.0)], shade(cc, -0.6));
    fill_poly_l(cv, ctx, &[(208.0, 398.0), (242.0, 398.0), (242.0, 470.0), (208.0, 470.0)], shade(cc, -0.6));
    for (x1, x2) in [(172.0, 172.0), (228.0, 228.0)] {
        let _ = (x1, x2);
    }
    // torso
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        cc,
    );
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (156.0, 300.0),
            &[((200.0, 348.0), (244.0, 300.0)), ((244.0, 330.0), (200.0, 346.0)), ((156.0, 330.0), (156.0, 300.0))],
            18,
        ),
        dark,
    );
    stroke_l(cv, ctx, &[(188.0, 340.0), (188.0, 372.0)], 2.0, shade(cc, 0.4));
    stroke_l(cv, ctx, &[(212.0, 340.0), (212.0, 372.0)], 2.0, shade(cc, 0.4));
    stroke_l(cv, ctx, &quad((158.0, 380.0), (200.0, 392.0), (242.0, 380.0), 14), 2.0, dark);
}

fn seragam_girl(cv: &mut Canvas, ctx: &Ctx, _cc: Col) {
    let navy: Col = 0xFF2B_3A67;
    let red: Col = 0xFFE6_3946;
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        0xFFFD_FDFF,
    );
    fill_poly_l(cv, ctx, &[(152.0, 298.0), (200.0, 338.0), (248.0, 298.0), (248.0, 282.0), (152.0, 282.0)], navy);
    fill_poly_l(cv, ctx, &[(192.0, 332.0), (200.0, 348.0), (208.0, 332.0), (200.0, 326.0)], red);
    stroke_l(cv, ctx, &[(200.0, 340.0), (200.0, 356.0)], 2.0, red);
    stroke_l(cv, ctx, &[(193.0, 344.0), (207.0, 344.0)], 2.0, red);
    fill_poly_l(cv, ctx, &[(136.0, 400.0), (264.0, 400.0), (286.0, 462.0), (114.0, 462.0)], navy);
    for (a, b) in [(156.0, 146.0), (176.0, 172.0), (200.0, 200.0), (224.0, 228.0), (244.0, 254.0)] {
        stroke_l(cv, ctx, &[(a, 402.0), (b, 460.0)], 1.5, shade(navy, -0.3));
    }
}

fn seragam_boy(cv: &mut Canvas, ctx: &Ctx, _cc: Col) {
    let navy: Col = 0xFF2B_3A67;
    let red: Col = 0xFFE6_3946;
    let pants: Col = 0xFF3A_3A5C;
    fill_poly_l(cv, ctx, &[(158.0, 398.0), (192.0, 398.0), (192.0, 470.0), (158.0, 470.0)], pants);
    fill_poly_l(cv, ctx, &[(208.0, 398.0), (242.0, 398.0), (242.0, 470.0), (208.0, 470.0)], pants);
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        0xFFFD_FDFF,
    );
    fill_poly_l(cv, ctx, &[(156.0, 298.0), (200.0, 334.0), (244.0, 298.0), (244.0, 282.0), (156.0, 282.0)], navy);
    fill_poly_l(cv, ctx, &[(194.0, 328.0), (200.0, 352.0), (206.0, 328.0)], red);
    fill_poly_l(cv, ctx, &[(134.0, 402.0), (266.0, 402.0), (266.0, 412.0), (134.0, 412.0)], pants);
}

fn kaos(cv: &mut Canvas, ctx: &Ctx, cc: Col) {
    let dark = shade(cc, -0.28);
    let pants: Col = 0xFF3A_3A5C;
    fill_poly_l(cv, ctx, &[(158.0, 398.0), (192.0, 398.0), (192.0, 470.0), (158.0, 470.0)], pants);
    fill_poly_l(cv, ctx, &[(208.0, 398.0), (242.0, 398.0), (242.0, 470.0), (208.0, 470.0)], pants);
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        cc,
    );
    stroke_l(cv, ctx, &quad((180.0, 300.0), (200.0, 316.0), (220.0, 300.0), 12), 2.0, dark);
}

fn dress(cv: &mut Canvas, ctx: &Ctx, cc: Col) {
    let dark = shade(cc, -0.28);
    let light = shade(cc, 0.4);
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        cc,
    );
    fill_poly_l(cv, ctx, &[(136.0, 400.0), (264.0, 400.0), (288.0, 466.0), (112.0, 466.0)], cc);
    stroke_l(cv, ctx, &quad((150.0, 402.0), (200.0, 416.0), (250.0, 402.0), 14), 2.0, dark);
    stroke_l(cv, ctx, &[(164.0, 292.0), (164.0, 270.0)], 4.0, cc);
    stroke_l(cv, ctx, &[(236.0, 292.0), (236.0, 270.0)], 4.0, cc);
    fill_ellipse_l(cv, ctx, 200.0, 428.0, 5.0, 5.0, light);
    fill_ellipse_l(cv, ctx, 176.0, 440.0, 4.0, 4.0, light);
    fill_ellipse_l(cv, ctx, 224.0, 440.0, 4.0, 4.0, light);
}

fn jaket(cv: &mut Canvas, ctx: &Ctx, cc: Col) {
    let dark = shade(cc, -0.28);
    let pants: Col = 0xFF3A_3A5C;
    fill_poly_l(cv, ctx, &[(158.0, 398.0), (192.0, 398.0), (192.0, 470.0), (158.0, 470.0)], pants);
    fill_poly_l(cv, ctx, &[(208.0, 398.0), (242.0, 398.0), (242.0, 470.0), (208.0, 470.0)], pants);
    fill_poly_l(
        cv,
        ctx,
        &quad_chain(
            (142.0, 300.0),
            &[((200.0, 286.0), (258.0, 300.0)), ((266.0, 402.0), (200.0, 416.0)), ((134.0, 402.0), (142.0, 300.0))],
            20,
        ),
        shade(0xFFFD_FDFF, -0.15),
    );
    fill_poly_l(cv, ctx, &[(142.0, 300.0), (134.0, 402.0), (172.0, 402.0), (176.0, 300.0)], cc);
    fill_poly_l(cv, ctx, &[(258.0, 300.0), (266.0, 402.0), (228.0, 402.0), (224.0, 300.0)], cc);
    stroke_l(cv, ctx, &[(200.0, 300.0), (200.0, 404.0)], 2.0, dark);
}

// ---------- aksesori ----------

fn accessory(cv: &mut Canvas, ctx: &Ctx, kind: &str, hc: Col) {
    match kind {
        "glasses" => {
            for cx in [158.0, 242.0] {
                let pts = ellipse_pts(cx, 222.0, 27.0, 27.0, 0.0, 40);
                stroke_l(cv, ctx, &pts, 1.8, 0xFF33_334A);
                fill_ellipse_l(cv, ctx, cx, 222.0, 27.0, 27.0, 0x26FF_FFFF);
            }
            stroke_l(cv, ctx, &[(185.0, 222.0), (215.0, 222.0)], 1.8, 0xFF33_334A);
            stroke_l(cv, ctx, &[(131.0, 218.0), (108.0, 210.0)], 1.8, 0xFF33_334A);
            stroke_l(cv, ctx, &[(269.0, 218.0), (292.0, 210.0)], 1.8, 0xFF33_334A);
        }
        "pin" => {
            let a = rotate_pt((118.0, 152.0), 130.0, 160.0, -20.0f32.to_radians());
            let b = rotate_pt((144.0, 166.0), 130.0, 160.0, -20.0f32.to_radians());
            let _ = (a, b);
            stroke_l(cv, ctx, &[(118.0, 159.0), (144.0, 159.0)], 6.5, 0xFFFF_D166);
            fill_ellipse_l(cv, ctx, 268.0, 150.0, 8.0, 8.0, 0xFFFF_5D8F);
            fill_ellipse_l(cv, ctx, 268.0, 150.0, 3.5, 3.5, 0xFFFF_FFFF);
        }
        "catEars" => {
            fill_poly_l(cv, ctx, &[(124.0, 118.0), (140.0, 58.0), (178.0, 102.0)], hc);
            fill_poly_l(cv, ctx, &[(132.0, 110.0), (141.0, 76.0), (164.0, 100.0)], 0xFFFF_B3C6);
            fill_poly_l(cv, ctx, &[(276.0, 118.0), (260.0, 58.0), (222.0, 102.0)], hc);
            fill_poly_l(cv, ctx, &[(268.0, 110.0), (259.0, 76.0), (236.0, 100.0)], 0xFFFF_B3C6);
        }
        _ => {}
    }
}

// ---------- utama ----------


// ---------- renderer anime portrait ----------

fn theme_hue(prompt: &str, fallback: f32) -> f32 {
    let p = prompt.to_lowercase();
    if p.contains("sakura") || p.contains("pink") || p.contains("bunga") { 336.0 }
    else if p.contains("cyber") || p.contains("neon") || p.contains("futur") { 278.0 }
    else if p.contains("sunset") || p.contains("senja") || p.contains("gold") { 22.0 }
    else if p.contains("ocean") || p.contains("laut") || p.contains("blue") { 205.0 }
    else if p.contains("forest") || p.contains("hutan") || p.contains("green") { 132.0 }
    else if p.contains("night") || p.contains("malam") || p.contains("galaxy") { 246.0 }
    else { fallback }
}

fn anime_background(cv: &mut Canvas, ctx: &Ctx, rng: &mut Rng, prompt: &str, hue: f32) {
    let p = prompt.to_lowercase();
    let (top, mid, bottom) = if p.contains("cyber") || p.contains("neon") {
        (hsl(252.0, 62.0, 0.09), hsl(286.0, 58.0, 0.19), hsl(202.0, 72.0, 0.24))
    } else if p.contains("night") || p.contains("malam") || p.contains("galaxy") {
        (hsl(238.0, 58.0, 0.08), hsl(252.0, 54.0, 0.20), hsl(278.0, 48.0, 0.29))
    } else if p.contains("sunset") || p.contains("senja") {
        (hsl(24.0, 88.0, 0.72), hsl(328.0, 75.0, 0.66), hsl(264.0, 48.0, 0.34))
    } else if p.contains("ocean") || p.contains("laut") {
        (hsl(194.0, 72.0, 0.72), hsl(205.0, 64.0, 0.54), hsl(224.0, 54.0, 0.30))
    } else if p.contains("forest") || p.contains("hutan") {
        (hsl(142.0, 48.0, 0.62), hsl(156.0, 48.0, 0.42), hsl(171.0, 42.0, 0.22))
    } else {
        (hsl(hue, 62.0, 0.78), hsl((hue + 34.0) % 360.0, 66.0, 0.62), hsl((hue + 68.0) % 360.0, 52.0, 0.35))
    };

    for i in 0..110 {
        let t = i as f32 / 109.0;
        let (a, b, local) = if t < 0.55 {
            (top, mid, t / 0.55)
        } else {
            (mid, bottom, (t - 0.55) / 0.45)
        };
        let color = palette_lerp(a, b, local);
        let y0 = ctx.y(520.0 * i as f32 / 110.0);
        let y1 = ctx.y(520.0 * (i + 1) as f32 / 110.0);
        cv.fill_rect(0.0, y0, cv.w as f32, y1 - y0 + 1.0, color);
    }

    // Glow lembut di belakang kepala dan bahu.
    for layer in (1..=8).rev() {
        let r = 68.0 + layer as f32 * 17.0;
        let alpha = (13 + (8 - layer) * 3) as u32;
        let glow = (hsl(hue + 24.0, 70.0, 0.82) & 0x00FF_FFFF) | (alpha << 24);
        fill_ellipse_l(cv, ctx, 200.0, 206.0, r * 1.08, r * 1.22, glow);
    }

    // Geometri latar memberi kedalaman tanpa menutup karakter.
    if p.contains("cyber") || p.contains("neon") {
        let city = (hsl(hue + 82.0, 55.0, 0.18) & 0x00FF_FFFF) | 0xB800_0000;
        for i in 0..9 {
            let x = i as f32 * 48.0 - 16.0;
            let height = 52.0 + rng.range(0.0, 86.0);
            fill_poly_l(cv, ctx, &[(x, 520.0 - height), (x + 34.0, 520.0 - height), (x + 34.0, 520.0), (x, 520.0)], city);
            for row in 0..3 {
                for col in 0..2 {
                    let wx = x + 7.0 + col as f32 * 14.0;
                    let wy = 520.0 - height + 12.0 + row as f32 * 19.0;
                    if wy < 515.0 {
                        fill_rect_l(cv, ctx, wx, wy, 4.0, 7.0, (hsl(hue + 115.0, 85.0, 0.72) & 0x00FF_FFFF) | 0x9900_0000);
                    }
                }
            }
        }
    } else {
        // Sinar diagonal di area sudut.
        for i in 0..7 {
            let x = -100.0 + i as f32 * 92.0;
            let beam = (hsl(hue + 28.0, 55.0, 0.96) & 0x00FF_FFFF) | 0x1600_0000;
            fill_poly_l(cv, ctx, &[(x, 0.0), (x + 16.0, 0.0), (x + 155.0, 520.0), (x + 138.0, 520.0)], beam);
        }
    }

    for _ in 0..72 {
        let x = rng.range(12.0, 388.0);
        let y = rng.range(18.0, 498.0);
        let r = rng.range(1.0, 3.8);
        let alpha = rng.range(0.24, 0.82);
        let a = (alpha * 255.0) as u32;
        let color = (hsl(hue + rng.range(-30.0, 45.0), 42.0, 0.96) & 0x00FF_FFFF) | (a << 24);
        fill_ellipse_l(cv, ctx, x, y, r, r, color);
    }
    for _ in 0..9 {
        let x = rng.range(22.0, 378.0);
        let y = rng.range(34.0, 300.0);
        let star = star_pts(x, y, rng.range(4.0, 8.0), 1.6, rng.range(0.0, 3.14));
        fill_poly_l(cv, ctx, &star, 0xAFFFFFFF);
    }
    if p.contains("sakura") || p.contains("pink") {
        for _ in 0..34 {
            let x = rng.range(8.0, 392.0);
            let y = rng.range(10.0, 500.0);
            let size = rng.range(2.0, 5.0);
            let petal = ellipse_pts(x, y, size, size * 0.55, rng.range(0.0, 3.14), 12);
            fill_poly_l(cv, ctx, &petal, 0xAFFF_BBD7);
        }
    }
}

fn fill_rect_l(cv: &mut Canvas, ctx: &Ctx, x: f32, y: f32, w: f32, h: f32, color: Col) {
    cv.fill_rect(ctx.x(x), ctx.y(y), ctx.x(w), ctx.y(h), color);
}

fn anime_eye(cv: &mut Canvas, ctx: &Ctx, cx: f32, cy: f32, iris: Col, tilt: f32) {
    // Outline dan sclera.
    fill_ellipse_l(cv, ctx, cx, cy, 21.0, 29.0, 0xFF29202D);
    fill_ellipse_l(cv, ctx, cx, cy + 1.5, 18.0, 25.5, 0xFFFF_FAF8);
    // Iris berlapis dengan gradasi atas-bawah, pupil dan catchlight.
    fill_ellipse_l(cv, ctx, cx, cy + 5.0, 14.7, 19.0, shade(iris, -0.28));
    fill_ellipse_l(cv, ctx, cx, cy + 7.0, 12.0, 15.5, iris);
    // Fine radial iris fibers and lower amber/bright ring add illustrated depth.
    for ray in 0..12 {
        let a = ray as f32 * std::f32::consts::TAU / 12.0;
        let x0 = cx + a.cos() * 8.2;
        let y0 = cy + 7.0 + a.sin() * 10.0;
        let x1 = cx + a.cos() * 11.0;
        let y1 = cy + 7.0 + a.sin() * 13.0;
        stroke_l(cv, ctx, &[(x0, y0), (x1, y1)], 0.75, (shade(iris, 0.34) & 0x00FF_FFFF) | 0xAA00_0000);
    }
    fill_ellipse_l(cv, ctx, cx, cy + 13.0, 10.0, 7.5, shade(iris, 0.32));
    fill_ellipse_l(cv, ctx, cx, cy + 6.0, 6.2, 12.5, 0xFF151522);
    fill_ellipse_l(cv, ctx, cx - 5.2, cy - 5.5, 5.5, 7.0, 0xFFFF_FFFF);
    fill_ellipse_l(cv, ctx, cx + 5.2, cy + 14.0, 2.7, 3.5, 0xE6FF_FFFF);
    fill_ellipse_l(cv, ctx, cx - 10.0, cy + 3.0, 1.8, 2.0, 0xFFFF_FFFF);
    let top = quad((cx - 22.0, cy - 5.0), (cx, cy - 35.0 + tilt), (cx + 22.0, cy - 5.0), 20);
    stroke_l(cv, ctx, &top, 3.4, 0xFF30232F);
    stroke_l(cv, ctx, &quad((cx - 17.0, cy + 23.0), (cx, cy + 28.0), (cx + 17.0, cy + 23.0), 12), 1.0, 0x88734B5A);
    // Upper lashes fan outward; the lower lid remains soft and thin.
    for lash in 0..4 {
        let side = if lash < 2 { -1.0 } else { 1.0 };
        let offset = (lash % 2) as f32 * 7.0;
        let x = cx + side * (13.0 + offset);
        let y = cy - 17.0 + (offset * 0.22);
        stroke_l(cv, ctx, &[(x, y), (x + side * 5.5, y - 7.0)], 1.35, 0xFF30232F);
    }
    stroke_l(cv, ctx, &quad((cx - 14.0, cy - 1.0), (cx, cy - 8.0), (cx + 14.0, cy - 1.0), 14), 1.0, 0x557A5368);
}

fn render_anime_scene(w: usize, h: usize, seed: u64, gender_in: i64, hair_color_in: i64, prompt: &str) -> Canvas {
    let mut rng = Rng::new(seed ^ 0xA11E_2026);
    let gender = if gender_in == 0 {
        if rng.below(2) == 0 { "cewek" } else { "cowok" }
    } else if gender_in == 1 { "cewek" } else { "cowok" };

    let lower = prompt.to_lowercase();
    let skin = *rng.pick(&SKINS);
    // Prompt tags act as a local semantic palette, not as a remote AI request.
    let hc = if lower.contains("silver") || lower.contains("perak") || lower.contains("white hair") { 0xFFF0_F0F5 }
        else if lower.contains("blue hair") || lower.contains("rambut biru") { 0xFF5A_A9E6 }
        else if lower.contains("pink hair") || lower.contains("rambut pink") { 0xFFFF_8FAB }
        else if lower.contains("purple hair") || lower.contains("rambut ungu") { 0xFFC7_7DFF }
        else if lower.contains("red hair") || lower.contains("rambut merah") { 0xFFB8_3A45 }
        else if hair_color_in >= 0 { HAIRS[(hair_color_in as usize) % HAIRS.len()] }
        else { *rng.pick(&HAIRS) };
    let iris = if lower.contains("blue eyes") || lower.contains("mata biru") { 0xFF45_BDEB }
        else if lower.contains("red eyes") || lower.contains("mata merah") { 0xFFE9_4058 }
        else if lower.contains("green eyes") || lower.contains("mata hijau") { 0xFF4E_CB83 }
        else if lower.contains("gold eyes") || lower.contains("mata emas") { 0xFFFF_CB55 }
        else if lower.contains("violet eyes") || lower.contains("mata ungu") { 0xFFB0_83FF }
        else { *rng.pick(&IRIS) };
    let cloth_seed = *rng.pick(&CLOTHES);
    let hue = theme_hue(prompt, rng.range(0.0, 360.0));
    let dark_hair = shade(hc, -0.36);
    let hair_light = shade(hc, 0.36);
    let W = w.max(1) * 2;
    let H = h.max(1) * 2;
    let ctx = Ctx { su: W as f32 / 400.0, sv: H as f32 / 520.0 };
    let mut cv = Canvas::new(W, H);

    anime_background(&mut cv, &ctx, &mut rng, prompt, hue);

    // Rambut belakang: siluet panjang di belakang bahu.
    fill_ellipse_l(&mut cv, &ctx, 200.0, 157.0, 99.0, 112.0, dark_hair);
    let long_left = quad_chain((132.0, 139.0), &[
        ((91.0, 192.0), (105.0, 280.0)),
        ((78.0, 380.0), (115.0, 475.0)),
        ((148.0, 481.0), (151.0, 390.0)),
        ((139.0, 293.0), (145.0, 190.0)),
    ], 20);
    let long_right = quad_chain((268.0, 139.0), &[
        ((309.0, 192.0), (295.0, 280.0)),
        ((322.0, 380.0), (285.0, 475.0)),
        ((252.0, 481.0), (249.0, 390.0)),
        ((261.0, 293.0), (255.0, 190.0)),
    ], 20);
    let short_hair = lower.contains("short hair") || lower.contains("rambut pendek") || lower.contains("bob cut");
    if !short_hair {
        fill_poly_l(&mut cv, &ctx, &long_left, hc);
        fill_poly_l(&mut cv, &ctx, &long_right, hc);
    } else {
        fill_ellipse_l(&mut cv, &ctx, 200.0, 174.0, 103.0, 88.0, hc);
        let bob_left = quad_chain((116.0, 166.0), &[((94.0, 232.0), (121.0, 290.0)), ((143.0, 301.0), (150.0, 255.0))], 18);
        let bob_right = quad_chain((284.0, 166.0), &[((306.0, 232.0), (279.0, 290.0)), ((257.0, 301.0), (250.0, 255.0))], 18);
        fill_poly_l(&mut cv, &ctx, &bob_left, hc);
        fill_poly_l(&mut cv, &ctx, &bob_right, hc);
    }
    if lower.contains("twin") || lower.contains("kuncir dua") || (!short_hair && rng.below(5) == 0) {
        let left_tail = quad_chain((116.0, 152.0), &[
            ((49.0, 172.0), (45.0, 263.0)),
            ((53.0, 328.0), (83.0, 338.0)),
            ((104.0, 294.0), (94.0, 218.0)),
        ], 18);
        let right_tail = quad_chain((284.0, 152.0), &[
            ((351.0, 172.0), (355.0, 263.0)),
            ((347.0, 328.0), (317.0, 338.0)),
            ((296.0, 294.0), (306.0, 218.0)),
        ], 18);
        fill_poly_l(&mut cv, &ctx, &left_tail, hc);
        fill_poly_l(&mut cv, &ctx, &right_tail, hc);
        fill_ellipse_l(&mut cv, &ctx, 107.0, 178.0, 13.0, 8.0, hair_light);
        fill_ellipse_l(&mut cv, &ctx, 293.0, 178.0, 13.0, 8.0, hair_light);
    }

    // Busana portrait: bahu lebar, torso lebih panjang, dan garis kain berlapis.
    let cloth = if lower.contains("cyber") || lower.contains("neon") { hsl(hue + 35.0, 58.0, 0.25) }
        else if lower.contains("school") || lower.contains("sekolah") || lower.contains("seragam") { hsl(224.0, 40.0, 0.28) }
        else if lower.contains("fantasy") || lower.contains("fantasi") || lower.contains("royal") { hsl(hue + 10.0, 48.0, 0.31) }
        else if lower.contains("black outfit") || lower.contains("baju hitam") { 0xFF20202B }
        else if lower.contains("white outfit") || lower.contains("baju putih") { 0xFFE9EAF2 }
        else if lower.contains("red outfit") || lower.contains("baju merah") { 0xFFB8324B }
        else if lower.contains("blue outfit") || lower.contains("baju biru") { 0xFF315C9A }
        else { cloth_seed };
    let cloth_dark = shade(cloth, -0.34);
    let cloth_light = shade(cloth, 0.28);
    let torso = quad_chain((78.0, 520.0), &[
        ((72.0, 429.0), (118.0, 385.0)),
        ((150.0, 356.0), (200.0, 356.0)),
        ((250.0, 356.0), (282.0, 385.0)),
        ((328.0, 429.0), (322.0, 520.0)),
    ], 22);
    fill_poly_l(&mut cv, &ctx, &torso, cloth_dark);
    let shirt = quad_chain((98.0, 520.0), &[
        ((93.0, 432.0), (133.0, 397.0)),
        ((166.0, 374.0), (200.0, 374.0)),
        ((234.0, 374.0), (267.0, 397.0)),
        ((307.0, 432.0), (302.0, 520.0)),
    ], 20);
    fill_poly_l(&mut cv, &ctx, &shirt, cloth);
    fill_poly_l(&mut cv, &ctx, &[
        (106.0, 520.0), (114.0, 434.0), (151.0, 405.0), (173.0, 393.0),
        (151.0, 520.0),
    ], (shade(cloth, 0.18) & 0x00FF_FFFF) | 0x6600_0000);
    fill_poly_l(&mut cv, &ctx, &[
        (294.0, 520.0), (286.0, 434.0), (249.0, 405.0), (227.0, 393.0),
        (249.0, 520.0),
    ], (shade(cloth, -0.18) & 0x00FF_FFFF) | 0x5500_0000);
    fill_poly_l(&mut cv, &ctx, &[(176.0, 385.0), (200.0, 404.0), (224.0, 385.0), (214.0, 520.0), (186.0, 520.0)], shade(cloth, 0.10));
    stroke_l(&mut cv, &ctx, &quad((112.0, 430.0), (200.0, 395.0), (288.0, 430.0), 22), 2.0, (cloth_light & 0x00FF_FFFF) | 0x9900_0000);
    stroke_l(&mut cv, &ctx, &[(200.0, 408.0), (200.0, 510.0)], 1.5, (cloth_light & 0x00FF_FFFF) | 0x9900_0000);

    // Kerah dan aksesori kecil memberi struktur pada pakaian.
    fill_poly_l(&mut cv, &ctx, &[(163.0, 366.0), (188.0, 386.0), (200.0, 412.0), (178.0, 397.0)], 0xFFEDEAF4);
    fill_poly_l(&mut cv, &ctx, &[(237.0, 366.0), (212.0, 386.0), (200.0, 412.0), (222.0, 397.0)], 0xFFDAD7E6);
    if lower.contains("fantasy") || lower.contains("fantasi") || gender == "cewek" {
        fill_poly_l(&mut cv, &ctx, &[(188.0, 414.0), (200.0, 424.0), (212.0, 414.0), (200.0, 449.0)], hsl(hue + 42.0, 78.0, 0.67));
        fill_ellipse_l(&mut cv, &ctx, 200.0, 416.0, 5.0, 5.0, 0xFFFF_F0C4);
    }

    // Leher, telinga, dan wajah dengan rahang yang lebih ramping.
    fill_poly_l(&mut cv, &ctx, &[(180.0, 286.0), (220.0, 286.0), (224.0, 382.0), (176.0, 382.0)], shade(skin, -0.20));
    fill_poly_l(&mut cv, &ctx, &[(187.0, 294.0), (213.0, 294.0), (214.0, 359.0), (186.0, 359.0)], skin);
    fill_ellipse_l(&mut cv, &ctx, 126.0, 222.0, 13.0, 21.0, shade(skin, -0.08));
    fill_ellipse_l(&mut cv, &ctx, 274.0, 222.0, 13.0, 21.0, shade(skin, -0.08));
    // Rahang meruncing dan dagu lebih panjang: mengurangi kesan kepala-bulat/chibi.
    let face = quad_chain((200.0, 116.0), &[
        ((263.0, 126.0), (272.0, 194.0)),
        ((276.0, 253.0), (246.0, 286.0)),
        ((224.0, 311.0), (200.0, 314.0)),
        ((176.0, 311.0), (154.0, 286.0)),
        ((124.0, 253.0), (128.0, 194.0)),
        ((137.0, 126.0), (200.0, 116.0)),
    ], 22);
    fill_poly_l(&mut cv, &ctx, &face, skin);
    // Volume kulit: highlight dahi, bayangan pelipis, hidung dan bawah rahang.
    fill_ellipse_l(&mut cv, &ctx, 170.0, 169.0, 19.0, 48.0, (shade(skin, 0.48) & 0x00FF_FFFF) | 0x2600_0000);
    fill_ellipse_l(&mut cv, &ctx, 137.0, 222.0, 10.0, 42.0, (shade(skin, -0.22) & 0x00FF_FFFF) | 0x2500_0000);
    fill_ellipse_l(&mut cv, &ctx, 263.0, 222.0, 10.0, 42.0, (shade(skin, -0.18) & 0x00FF_FFFF) | 0x2200_0000);
    fill_ellipse_l(&mut cv, &ctx, 200.0, 294.0, 31.0, 9.0, (shade(skin, -0.24) & 0x00FF_FFFF) | 0x2800_0000);
    let face_edge = quad_chain((145.0, 151.0), &[
        ((118.0, 222.0), (151.0, 279.0)),
        ((176.0, 310.0), (200.0, 312.0)),
        ((224.0, 310.0), (249.0, 279.0)),
        ((282.0, 222.0), (255.0, 151.0)),
    ], 18);
    stroke_l(&mut cv, &ctx, &face_edge, 1.1, (shade(skin, -0.28) & 0x00FF_FFFF) | 0x4400_0000);
    fill_ellipse_l(&mut cv, &ctx, 151.0, 260.0, 15.0, 7.0, 0x40FF_809E);
    fill_ellipse_l(&mut cv, &ctx, 249.0, 260.0, 15.0, 7.0, 0x40FF_809E);
    fill_ellipse_l(&mut cv, &ctx, 200.0, 188.0, 34.0, 10.0, (shade(skin, 0.35) & 0x00FF_FFFF) | 0x1800_0000);

    // Mata anime besar tetapi ditempatkan dalam proporsi wajah portrait.
    stroke_l(&mut cv, &ctx, &quad((145.0, 188.0), (168.0, 179.0), (190.0, 188.0), 16), 2.5, dark_hair);
    stroke_l(&mut cv, &ctx, &quad((210.0, 188.0), (232.0, 179.0), (255.0, 188.0), 16), 2.5, dark_hair);
    anime_eye(&mut cv, &ctx, 168.0, 218.0, iris, 0.0);
    anime_eye(&mut cv, &ctx, 232.0, 218.0, iris, 0.0);

    // Hidung minimalis dan mulut lembut.
    stroke_l(&mut cv, &ctx, &[(200.0, 239.0), (197.0, 250.0), (201.0, 253.0)], 1.1, (shade(skin, -0.30) & 0x00FF_FFFF) | 0x8800_0000);
    fill_ellipse_l(&mut cv, &ctx, 194.0, 253.0, 3.0, 1.5, 0x337B_4050);
    stroke_l(&mut cv, &ctx, &quad((190.0, 273.0), (200.0, 280.0), (210.0, 273.0), 14), 1.8, 0xFF9A_5267);
    fill_ellipse_l(&mut cv, &ctx, 200.0, 283.0, 8.0, 2.0, 0x1EFF_FFFF);

    // Siluet rambut depan dan poni dengan beberapa lapisan helai.
    fill_ellipse_l(&mut cv, &ctx, 200.0, 135.0, 96.0, 79.0, dark_hair);
    let cap = quad_chain((108.0, 183.0), &[
        ((103.0, 88.0), (180.0, 73.0)),
        ((226.0, 65.0), (284.0, 105.0)),
        ((299.0, 137.0), (291.0, 190.0)),
        ((273.0, 168.0), (258.0, 189.0)),
        ((244.0, 164.0), (225.0, 194.0)),
        ((211.0, 168.0), (199.0, 197.0)),
        ((183.0, 168.0), (168.0, 194.0)),
        ((149.0, 164.0), (135.0, 188.0)),
        ((119.0, 165.0), (108.0, 183.0)),
    ], 18);
    fill_poly_l(&mut cv, &ctx, &cap, hc);
    let bang_colors = [shade(hc, 0.10), hc, shade(hc, -0.12), shade(hc, 0.18)];
    let bangs = [
        vec![(118.0, 140.0), (139.0, 111.0), (158.0, 173.0), (151.0, 188.0), (132.0, 165.0)],
        vec![(151.0, 115.0), (183.0, 91.0), (188.0, 176.0), (174.0, 194.0), (160.0, 166.0)],
        vec![(186.0, 91.0), (218.0, 88.0), (219.0, 178.0), (202.0, 197.0), (190.0, 165.0)],
        vec![(222.0, 95.0), (259.0, 115.0), (245.0, 182.0), (229.0, 196.0), (218.0, 166.0)],
        vec![(261.0, 119.0), (284.0, 151.0), (270.0, 184.0), (252.0, 188.0), (250.0, 161.0)],
    ];
    for (idx, strand) in bangs.iter().enumerate() {
        fill_poly_l(&mut cv, &ctx, strand, bang_colors[idx % bang_colors.len()]);
    }
    // Highlight rambut mengikuti lengkungan, bukan garis lurus datar.
    for (x, top, bend, end) in [
        (128.0, 111.0, 127.0, 160.0), (151.0, 94.0, 157.0, 153.0),
        (177.0, 83.0, 181.0, 151.0), (207.0, 80.0, 212.0, 153.0),
        (235.0, 94.0, 244.0, 153.0), (263.0, 116.0, 269.0, 158.0),
    ] {
        stroke_l(&mut cv, &ctx, &quad((x, top), (bend - 10.0, top + 28.0), (end, 177.0), 16), 2.2, hair_light);
    }
    for x in [118.0, 132.0, 268.0, 282.0] {
        stroke_l(&mut cv, &ctx, &quad((x, 190.0), (x - 8.0, 247.0), (x + 2.0, 315.0), 16), 2.4, shade(hc, -0.12));
        stroke_l(&mut cv, &ctx, &quad((x + 5.0, 203.0), (x + 1.0, 258.0), (x + 9.0, 330.0), 14), 1.0, hair_light);
    }

    // Detail akhir: highlight pakaian dan titik aksesori.
    stroke_l(&mut cv, &ctx, &quad((94.0, 452.0), (111.0, 433.0), (137.0, 425.0), 12), 2.0, (cloth_light & 0x00FF_FFFF) | 0xAA00_0000);
    stroke_l(&mut cv, &ctx, &quad((306.0, 452.0), (289.0, 433.0), (263.0, 425.0), 12), 2.0, (cloth_light & 0x00FF_FFFF) | 0xAA00_0000);
    if lower.contains("cyber") || lower.contains("neon") {
        stroke_l(&mut cv, &ctx, &[(111.0, 465.0), (145.0, 450.0), (172.0, 450.0)], 2.4, hsl(185.0, 100.0, 0.72));
        stroke_l(&mut cv, &ctx, &[(228.0, 450.0), (260.0, 450.0), (289.0, 465.0)], 2.4, hsl(316.0, 100.0, 0.72));
    }
    fill_ellipse_l(&mut cv, &ctx, 286.0, 166.0, 5.0, 5.0, 0xFFFF_E2A9);

    // Prompt-controlled accessories and weather effects; all are deterministic from the seed.
    if lower.contains("crown") || lower.contains("mahkota") || lower.contains("princess") {
        let crown = vec![(142.0, 106.0), (151.0, 69.0), (174.0, 91.0), (200.0, 55.0),
            (226.0, 91.0), (249.0, 69.0), (258.0, 106.0)];
        stroke_l(&mut cv, &ctx, &crown, 3.2, 0xFFFF_DB78);
        fill_ellipse_l(&mut cv, &ctx, 200.0, 80.0, 5.0, 5.0, 0xFFFF_668A);
    }
    if lower.contains("ribbon") || lower.contains("pita") {
        fill_poly_l(&mut cv, &ctx, &[(258.0, 120.0), (293.0, 103.0), (282.0, 139.0)], 0xFFFF_6F9D);
        fill_poly_l(&mut cv, &ctx, &[(258.0, 120.0), (230.0, 103.0), (238.0, 139.0)], 0xFFFF_8FB4);
        fill_ellipse_l(&mut cv, &ctx, 258.0, 120.0, 7.0, 7.0, 0xFFFF_D5E4);
    }
    if lower.contains("headphone") || lower.contains("headset") {
        stroke_l(&mut cv, &ctx, &quad((111.0, 190.0), (200.0, 54.0), (289.0, 190.0), 28), 7.0, 0xFF343849);
        fill_ellipse_l(&mut cv, &ctx, 111.0, 190.0, 11.0, 18.0, 0xFF65728E);
        fill_ellipse_l(&mut cv, &ctx, 289.0, 190.0, 11.0, 18.0, 0xFF65728E);
    }
    if lower.contains("snow") || lower.contains("salju") {
        for _ in 0..58 {
            let x = rng.range(5.0, 395.0);
            let y = rng.range(5.0, 515.0);
            let r = rng.range(1.2, 3.8);
            fill_ellipse_l(&mut cv, &ctx, x, y, r, r, 0xDDF8_FCFF);
            stroke_l(&mut cv, &ctx, &[(x-r*2.0,y),(x+r*2.0,y)], 0.55, 0x99FF_FFFF);
            stroke_l(&mut cv, &ctx, &[(x,y-r*2.0),(x,y+r*2.0)], 0.55, 0x99FF_FFFF);
        }
    } else if lower.contains("rain") || lower.contains("hujan") {
        for _ in 0..110 {
            let x = rng.range(0.0, 400.0);
            let y = rng.range(0.0, 520.0);
            stroke_l(&mut cv, &ctx, &[(x,y),(x-5.0,y+13.0)], 0.7, 0x668DDCFF);
        }
    }
    if lower.contains("cinematic") || lower.contains("film") {
        // Vignette ringan di tepi untuk komposisi poster yang lebih sinematik.
        for edge in 0..12 {
            let alpha = (3 + edge * 2) as u32;
            let shade_col = 0x0000_0000 | (alpha << 24);
            fill_rect_l(&mut cv, &ctx, edge as f32 * 4.0, 0.0, 4.0, 520.0, shade_col);
            fill_rect_l(&mut cv, &ctx, 396.0 - edge as f32 * 4.0, 0.0, 4.0, 520.0, shade_col);
        }
    }
    let _ = gender;
    cv.downsample2()
}

/// Render portrait anime 2D secara lokal. Prompt hanya memilih tema dan palet prosedural;
/// tidak mengirim teks atau gambar ke server dan bukan model diffusion/AI.
pub fn render_anime_prompt(w: usize, h: usize, seed: u64, gender: i64, hair_color: i64, prompt: &str) -> Canvas {
    render_anime_scene(w, h, seed, gender, hair_color, prompt)
}

pub fn render_anime(w: usize, h: usize, seed: u64, gender: i64, hair_color: i64) -> Canvas {
    render_anime_prompt(w, h, seed, gender, hair_color, "")
}

#[cfg(test)]
mod anime_portrait_tests {
    use super::*;

    #[test]
    fn anime_portrait_keeps_requested_dimensions() {
        let image = render_anime(96, 125, 12, 1, 3);
        assert_eq!((image.w, image.h), (96, 125));
        assert!(image.px.iter().any(|pixel| *pixel != 0xFF00_0000));
    }

    #[test]
    fn anime_portrait_is_deterministic_for_same_seed() {
        let first = render_anime_prompt(72, 94, 777, 2, -1, "sakura sunset");
        let second = render_anime_prompt(72, 94, 777, 2, -1, "sakura sunset");
        assert_eq!(first.px, second.px);
    }

    #[test]
    fn prompt_changes_the_procedural_scene() {
        let sakura = render_anime_prompt(72, 94, 777, 1, 2, "sakura");
        let cyber = render_anime_prompt(72, 94, 777, 1, 2, "cyberpunk neon");
        assert_ne!(sakura.px, cyber.px);
    }
}

pub fn render(w: usize, h: usize, seed: u64, gender_in: i64, hair_color_in: i64) -> Canvas {
    let mut rng = Rng::new(seed);
    let gender = if gender_in == 0 {
        if rng.below(2) == 0 { "cewek" } else { "cowok" }
    } else if gender_in == 1 {
        "cewek"
    } else {
        "cowok"
    };
    let skin = *rng.pick(&SKINS);
    let hc = if hair_color_in >= 0 {
        HAIRS[(hair_color_in as usize) % HAIRS.len()]
    } else {
        *rng.pick(&HAIRS)
    };
    let iris = *rng.pick(&IRIS);
    let cc = *rng.pick(&CLOTHES);
    let girl_pool = ["fringe", "twinTails", "longStraight", "ponytail", "bob"];
    let boy_pool = ["spiky", "messy", "undercut", "bob"];
    let hair_id = if gender == "cewek" { *rng.pick(&girl_pool) } else { *rng.pick(&boy_pool) };
    let hair = hair_style(hair_id, hc);
    // Utamakan mata terbuka bergaya anime; ekspresi mata tertutup tidak lagi
    // mendominasi hasil acak sehingga detail iris selalu terlihat.
    let eye_style = {
        let pool = ["normal", "normal", "normal", "normal", "normal", "normal", "sparkle", "wink"];
        *rng.pick(&pool)
    };
    let acc_pool: &[&str] = if gender == "cewek" {
        &["none", "none", "pin", "glasses", "catEars"]
    } else {
        &["none", "none", "glasses", "catEars"]
    };
    let acc = *rng.pick(acc_pool);
    let mouth_style = {
        let pool = ["smile", "open", "cat", "smile"];
        *rng.pick(&pool)
    };

    let W = w * 2;
    let H = h * 2;
    let ctx = Ctx { su: W as f32 / 400.0, sv: H as f32 / 520.0 };
    let mut cv = Canvas::new(W, H);

    background(&mut cv, &ctx, &mut rng, hc);

    // rambut belakang
    for (pts, c) in &hair.back {
        fill_poly_l(&mut cv, &ctx, pts, *c);
    }
    for (cx, cy, rx, ry, c) in &hair.back_ellipses {
        fill_ellipse_l(&mut cv, &ctx, *cx, *cy, *rx, *ry, *c);
    }
    for (cx, cy, r, c) in &hair.back_circles {
        fill_ellipse_l(&mut cv, &ctx, *cx, *cy, *r, *r, *c);
    }

    // kaki & sepatu (garis besar: celana/kaos kaki ditentukan outfit)
    let pants_col: Col = 0xFF3A_3A5C;
    if hair.name != "Kuncir Kuda" || true {
        let _ = pants_col;
    }
    // outfit ditentukan gender
    let outfit_name: &str;
    if gender == "cewek" {
        let pick = rng.below(4);
        match pick {
            0 => {
                seragam_girl(&mut cv, &ctx, cc);
                outfit_name = "Seragam Sailor";
            }
            1 => {
                dress(&mut cv, &ctx, cc);
                outfit_name = "Gaun";
            }
            2 => {
                hoodie(&mut cv, &ctx, cc);
                outfit_name = "Hoodie";
            }
            _ => {
                kaos(&mut cv, &ctx, cc);
                outfit_name = "Kaos";
            }
        }
    } else {
        let pick = rng.below(4);
        match pick {
            0 => {
                hoodie(&mut cv, &ctx, cc);
                outfit_name = "Hoodie";
            }
            1 => {
                kaos(&mut cv, &ctx, cc);
                outfit_name = "Kaos";
            }
            2 => {
                seragam_boy(&mut cv, &ctx, cc);
                outfit_name = "Seragam";
            }
            _ => {
                jaket(&mut cv, &ctx, cc);
                outfit_name = "Jaket";
            }
        }
    }

    // kaki di bawah rok/pants
    if outfit_name == "Seragam Sailor" || outfit_name == "Gaun" {
        fill_poly_l(&mut cv, &ctx, &[(168.0, 450.0), (192.0, 450.0), (192.0, 492.0), (168.0, 492.0)], skin);
        fill_poly_l(&mut cv, &ctx, &[(208.0, 450.0), (232.0, 450.0), (232.0, 492.0), (208.0, 492.0)], skin);
        fill_ellipse_l(&mut cv, &ctx, 180.0, 492.0, 20.0, 11.0, 0xFF33_334A);
        fill_ellipse_l(&mut cv, &ctx, 220.0, 492.0, 20.0, 11.0, 0xFF33_334A);
    } else if outfit_name == "Hoodie" || outfit_name == "Kaos" || outfit_name == "Jaket" || outfit_name == "Seragam" {
        fill_ellipse_l(&mut cv, &ctx, 175.0, 472.0, 22.0, 12.0, 0xFF33_334A);
        fill_ellipse_l(&mut cv, &ctx, 225.0, 472.0, 22.0, 12.0, 0xFF33_334A);
    }

    // lengan
    fill_poly_l(&mut cv, &ctx, &[(116.0, 300.0), (142.0, 300.0), (142.0, 415.0), (116.0, 415.0)], skin);
    fill_poly_l(&mut cv, &ctx, &[(258.0, 300.0), (284.0, 300.0), (284.0, 415.0), (258.0, 415.0)], skin);
    let sleeve = if outfit_name == "Kaos" {
        48.0
    } else if outfit_name == "Seragam Sailor" {
        75.0
    } else if outfit_name == "Gaun" {
        38.0
    } else if outfit_name == "Seragam" {
        102.0
    } else {
        115.0
    };
    fill_poly_l(&mut cv, &ctx, &[(116.0, 300.0), (142.0, 300.0), (142.0, 300.0 + sleeve), (116.0, 300.0 + sleeve)], cc);
    fill_poly_l(&mut cv, &ctx, &[(258.0, 300.0), (284.0, 300.0), (284.0, 300.0 + sleeve), (258.0, 300.0 + sleeve)], cc);
    fill_ellipse_l(&mut cv, &ctx, 129.0, 420.0, 11.0, 11.0, skin);
    fill_ellipse_l(&mut cv, &ctx, 271.0, 420.0, 11.0, 11.0, skin);

    // leher & kepala
    fill_poly_l(&mut cv, &ctx, &[(184.0, 262.0), (216.0, 262.0), (216.0, 307.0), (184.0, 307.0)], shade(skin, -0.12));
    fill_ellipse_l(&mut cv, &ctx, 200.0, 195.0, 92.0, 88.0, skin);
    fill_ellipse_l(&mut cv, &ctx, 111.0, 208.0, 10.0, 15.0, skin);
    fill_ellipse_l(&mut cv, &ctx, 289.0, 208.0, 10.0, 15.0, skin);

    // alis
    let brow = shade(hc, -0.35);
    stroke_l(&mut cv, &ctx, &quad((140.0, 186.0), (158.0, 176.0), (176.0, 184.0), 12), 2.0, brow);
    stroke_l(&mut cv, &ctx, &quad((224.0, 184.0), (242.0, 176.0), (260.0, 186.0), 12), 2.0, brow);

    // Bayangan lembut di pipi dan garis mata ala ilustrasi anime.
    fill_ellipse_l(&mut cv, &ctx, 137.0, 250.0, 16.0, 8.0, 0x55FF_789F);
    fill_ellipse_l(&mut cv, &ctx, 263.0, 250.0, 16.0, 8.0, 0x55FF_789F);
    eyes(&mut cv, &ctx, eye_style, iris, true);
    stroke_l(&mut cv, &ctx, &[(184.0, 228.0), (192.0, 226.0)], 1.0, shade(skin, -0.22));
    stroke_l(&mut cv, &ctx, &[(208.0, 226.0), (216.0, 228.0)], 1.0, shade(skin, -0.22));
    mouth(&mut cv, &ctx, mouth_style);

    // rambut depan
    for (pts, c) in &hair.front {
        fill_poly_l(&mut cv, &ctx, pts, *c);
    }
    // Helai rambut dan highlight tipis memberi kesan ilustrasi berlapis.
    let hair_hi = shade(hc, 0.42);
    let hair_mid = shade(hc, 0.18);
    for (x, bend, end) in [
        (132.0, 118.0, 168.0), (154.0, 126.0, 188.0),
        (178.0, 132.0, 198.0), (218.0, 128.0, 196.0),
        (244.0, 124.0, 178.0), (266.0, 132.0, 166.0),
    ] {
        stroke_l(&mut cv, &ctx, &quad((x, 112.0), (bend, 142.0), (end, 176.0), 18), 2.2, hair_hi);
    }
    stroke_l(&mut cv, &ctx, &quad((142.0, 102.0), (198.0, 90.0), (252.0, 104.0), 20), 3.0, hair_mid);
    if hair_id == "undercut" {
        stroke_l(&mut cv, &ctx, &quad((126.0, 120.0), (170.0, 92.0), (240.0, 100.0), 16), 3.0, shade(hc, 0.22));
    }

    accessory(&mut cv, &ctx, acc, hc);

    let _ = hair.name;
    cv.downsample2()
}
