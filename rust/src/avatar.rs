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
