use engine::{avatar, wallpapers};

fn save(c: &engine::Canvas, path: &str) {
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), c.w as u32, c.h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    let mut buf = Vec::with_capacity(c.px.len() * 4);
    for p in &c.px {
        buf.extend_from_slice(&[((p >> 16) & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, (p & 0xFF) as u8, 255]);
    }
    writer.write_image_data(&buf).unwrap();
}

fn main() {
    let mut i = 0;
    for s in [7u64, 4242, 999999] {
        for g in [1i64, 2] {
            save(&avatar::render(450, 585, s, g, -1), &format!("/tmp/rust_out_{i}.png"));
            i += 1;
        }
    }
    for s in [11u64, 777, 31337] {
        for sub in [1i64, 3, 5] {
            save(&wallpapers::render(400, 500, s, sub), &format!("/tmp/rust_out_{i}.png"));
            i += 1;
        }
    }
    println!("saved {i}");
}
