use eframe::egui;

struct AvatarStudio {
    mode: usize,
    gender: usize,
    hair_color: i64,
    wallpaper: usize,
    seed_text: String,
    texture: Option<egui::TextureHandle>,
    status: String,
    prompt: String,
}

impl Default for AvatarStudio {
    fn default() -> Self {
        Self {
            mode: 0,
            gender: 0,
            hair_color: -1,
            wallpaper: 0,
            seed_text: "4242".to_owned(),
            texture: None,
            status: "Atur tema ilustrasi lalu tekan Generate.".to_owned(),
            prompt: "anime sakura sunset".to_owned(),
        }
    }
}

impl AvatarStudio {
    const HAIR_NAMES: [&'static str; 15] = [
        "Acak", "Hitam", "Ungu gelap", "Cokelat", "Cokelat muda",
        "Emas", "Pirang", "Putih", "Biru muda", "Biru",
        "Pink", "Ungu", "Hijau", "Merah muda", "Cyan",
    ];

    const WALLPAPER_NAMES: [&'static str; 6] = [
        "Acak", "Sunset", "Ombak", "Mandala", "Malam berbintang", "Nebula",
    ];

    fn render(&mut self, ctx: &egui::Context) {
        let seed = self.seed_text.trim().parse::<u64>().unwrap_or(4242);
        let canvas = if self.mode == 0 {
            engine::avatar::render_anime_prompt(480, 624, seed, self.gender as i64, self.hair_color, &self.prompt)
        } else {
            engine::wallpapers::render(480, 800, seed, self.wallpaper as i64)
        };

        let size = [canvas.w, canvas.h];
        let mut rgba = Vec::with_capacity(canvas.px.len() * 4);
        for argb in &canvas.px {
            rgba.push(((argb >> 16) & 0xff) as u8);
            rgba.push(((argb >> 8) & 0xff) as u8);
            rgba.push((argb & 0xff) as u8);
            rgba.push(((argb >> 24) & 0xff) as u8);
        }
        let image = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
        self.texture = Some(ctx.load_texture("generated-art", image, egui::TextureOptions::LINEAR));
        self.status = format!("Ilustrasi selesai · seed {seed}");
    }
}

impl eframe::App for AvatarStudio {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(20, 20, 38)).inner_margin(16.0))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Anime Illustration Studio");
                    ui.label("Ilustrasi anime 2D prosedural · offline · 100% Rust");
                });
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.mode, 0, "Anime Portrait");
                    ui.selectable_value(&mut self.mode, 1, "Wallpaper");
                });
                ui.separator();

                if self.mode == 0 {
                    ui.label("Prompt tema / suasana (diproses lokal)");
                    ui.add(egui::TextEdit::singleline(&mut self.prompt).hint_text("Contoh: anime sakura sunset, cyberpunk neon, ocean..."));
                    ui.add_space(6.0);
                    ui.label("Karakter");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.gender, 0, "Acak");
                        ui.selectable_value(&mut self.gender, 1, "Cewek");
                        ui.selectable_value(&mut self.gender, 2, "Cowok");
                    });
                    ui.label("Warna rambut");
                    egui::ComboBox::from_id_salt("hair-color")
                        .selected_text(Self::HAIR_NAMES[(self.hair_color + 1) as usize])
                        .show_ui(ui, |ui| {
                            for (index, name) in Self::HAIR_NAMES.iter().enumerate() {
                                ui.selectable_value(&mut self.hair_color, index as i64 - 1, *name);
                            }
                        });
                } else {
                    ui.label("Jenis wallpaper");
                    egui::ComboBox::from_id_salt("wallpaper")
                        .selected_text(Self::WALLPAPER_NAMES[self.wallpaper])
                        .show_ui(ui, |ui| {
                            for (index, name) in Self::WALLPAPER_NAMES.iter().enumerate() {
                                ui.selectable_value(&mut self.wallpaper, index, *name);
                            }
                        });
                }

                ui.add_space(8.0);
                ui.label("Seed (angka yang sama menghasilkan gambar yang sama)");
                ui.text_edit_singleline(&mut self.seed_text);
                ui.horizontal(|ui| {
                    if ui.button("Acak seed").clicked() {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|duration| duration.as_nanos() as u64)
                            .unwrap_or(4242);
                        self.seed_text = now.to_string();
                    }
                    if ui.button("Generate").clicked() {
                        self.render(ctx);
                    }
                });

                ui.add_space(12.0);
                if let Some(texture) = &self.texture {
                    let available = ui.available_size();
                    let image_size = texture.size_vec2();
                    let scale = (available.x / image_size.x)
                        .min((available.y * 0.72 / image_size.y).min(1.0))
                        .max(0.1);
                    ui.vertical_centered(|ui| {
                        ui.image((texture.id(), image_size * scale));
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(30.0);
                        ui.label("Hasil gambar akan muncul di sini");
                        ui.add_space(30.0);
                    });
                }
                ui.add_space(8.0);
                ui.label(&self.status);
            });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Avatar Studio",
        options,
        Box::new(|_creation_context| Ok(Box::new(AvatarStudio::default()))),
    );
    if let Err(error) = result {
        log::error!("eframe terminated: {error}");
    }
}
