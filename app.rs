use eframe::egui;
use std::path::PathBuf;
use crate::core::{self, Settings};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Page { Home, Versions, Mods, Packs, Skins, Friends, Diagnostics, Settings }

pub struct LauncherApp {
    page: Page,
    settings: Settings,
    status: String,
    data_root_edit: String,
}

impl LauncherApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let settings = core::load_settings().unwrap_or_default();
        let data_root_edit = settings.data_root.to_string_lossy().to_string();
        let _ = core::write_log("IronCraft Launcher started");
        Self { page: Page::Home, settings, status: "Launcher ochildi. Minecraft engine hali ulanmagan.".into(), data_root_edit }
    }

    fn nav(&mut self, ui: &mut egui::Ui, label: &str, page: Page) {
        if ui.selectable_label(self.page == page, label).clicked() { self.page = page; }
    }

    fn save(&mut self) {
        match core::save_settings(&self.settings) {
            Ok(()) => self.status = "Sozlamalar saqlandi.".into(),
            Err(e) => self.status = format!("Saqlash xatosi: {e}"),
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("⛏ IRONCRAFT");
                ui.label("RUST NATIVE • MINECRAFT LAUNCHER");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(if self.settings.offline_mode { "OFFLINE" } else { "ONLINE" });
                });
            });
        });
        egui::SidePanel::left("navigation").resizable(false).default_width(195.0).show(ctx, |ui| {
            ui.add_space(12.0);
            self.nav(ui, "⌂  Bosh sahifa", Page::Home);
            self.nav(ui, "▤  Versiyalar", Page::Versions);
            self.nav(ui, "◇  Modlar", Page::Mods);
            self.nav(ui, "▧  Resource packlar", Page::Packs);
            self.nav(ui, "♙  Skinlar", Page::Skins);
            self.nav(ui, "♧  Do'stlar / Serverlar", Page::Friends);
            self.nav(ui, "⚙  Diagnostika", Page::Diagnostics);
            self.nav(ui, "☷  Sozlamalar", Page::Settings);
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.label("Build: 0.1.0 • D: drive first");
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);
            match self.page {
                Page::Home => {
                    ui.heading("Xush kelibsiz, IronCrafter!");
                    ui.label("O'yin fayllari alohida o'rnatiladi va rasmiy manbalardan tekshiriladi.");
                    ui.add_space(22.0);
                    ui.group(|ui| {
                        ui.heading("Minecraft profili");
                        ui.horizontal(|ui| { ui.label("Nickname"); ui.text_edit_singleline(&mut self.settings.nickname); });
                        ui.checkbox(&mut self.settings.offline_mode, "Offline rejim (faqat avval o'rnatilgan versiya)");
                        ui.add_space(8.0);
                        if ui.add_enabled(false, egui::Button::new("▶  MINECRAFT'NI O'YNASH")).clicked() {}
                        ui.colored_label(egui::Color32::YELLOW, "Minecraft yuklash / autentifikatsiya engine'i hali yakunlanmagan.");
                    });
                    ui.add_space(14.0);
                    ui.label(format!("O'yin ma'lumotlari: {}", self.settings.data_root.display()));
                }
                Page::Versions => {
                    ui.heading("Minecraft versiyalari");
                    ui.label("Rejalashtirilgan: Mojang version manifest, SHA-1 tekshiruv, Java runtime va Vanilla/Fabric/Quilt/Forge/NeoForge.");
                    ui.hyperlink_to("Mojang rasmiy version manifest", core::VERSION_MANIFEST);
                }
                Page::Mods => {
                    ui.heading("Modlar va modpacklar");
                    ui.label("Keyingi engine bosqichi: Modrinth katalogi, .mrpack importi, bog'liqliklar va alohida instance papkalari.");
                    ui.hyperlink_to("Modrinth API", crate::content::MODRINTH_API);
                }
                Page::Packs => { ui.heading("Resource packlar / Shaderlar"); ui.label("ZIP importi, xavfsiz arxiv ochish, profilga biriktirish va zaxira nusxa."); }
                Page::Skins => { ui.heading("Skinlar"); ui.label("PNG skin importi va ruxsatli skin manbalari. Rasmiy akkaunt skinini o'zgartirish uchun Microsoft/Minecraft autentifikatsiyasi kerak."); }
                Page::Friends => { ui.heading("Do'stlar va multiplayer"); ui.label("Bu bo'lim uchun server yoki relay xizmati, akkauntlar va internet/LAN zarur. Internet bo'lmasa faqat bir LAN ichida serverga ulanish mumkin."); }
                Page::Diagnostics => {
                    ui.heading("Diagnostika va tiklash");
                    ui.label("Hozircha log yozuvi va xavfsiz diagnostika poydevori mavjud. Avtomatik o'yin faylini tuzatish keyingi bosqichda hash va backup bilan ulanadi.");
                    ui.monospace(core::log_path().display().to_string());
                    if ui.button("Logga test yozish").clicked() {
                        self.status = match core::write_log("User requested diagnostic log test") { Ok(()) => "Log yozildi.".into(), Err(e) => format!("Log xatosi: {e}") };
                    }
                }
                Page::Settings => {
                    ui.heading("Sozlamalar");
                    ui.label("Ma'lumotlar papkasi (standart Windows yo'li D:\\IronCraft\\data):");
                    ui.text_edit_singleline(&mut self.data_root_edit);
                    if ui.button("Ma'lumotlar papkasini saqlash").clicked() {
                        let p = PathBuf::from(self.data_root_edit.trim());
                        if p.is_absolute() {
                            self.settings.data_root = p;
                            self.save();
                        } else { self.status = "To'liq absolute path kiriting.".into(); }
                    }
                    ui.add(egui::Slider::new(&mut self.settings.max_memory_mb, 1024..=32768).step_by(512.0).text("Minecraft RAM (MB)"));
                    ui.add(egui::Slider::new(&mut self.settings.render_distance, 2..=32).text("Render distance"));
                    if ui.button("Sozlamalarni saqlash").clicked() { self.save(); }
                }
            }
            ui.add_space(20.0);
            ui.separator();
            ui.label(format!("Holat: {}", self.status));
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| { ui.label("IRONCRAFT"); ui.separator(); ui.label("Rust launcher foundation — preview, not yet a playable release"); });
        });
    }
}
