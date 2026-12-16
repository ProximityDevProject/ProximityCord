#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use eframe::egui::{self, Color32 as C, RichText as R, Ui};
use proximitycord::studio::{self, OPTIONS};
use std::{
    path::Path,
    sync::mpsc::{self, Receiver},
};

const WHITE: C = C::WHITE;
const MUTED: C = C::from_gray(172);
const CARD: C = C::from_rgb(23, 23, 26);
const INK: C = C::from_rgb(7, 7, 9);

struct Studio {
    radius: u8,
    shade: u8,
    enabled: [bool; 4],
    dir: String,
    client: String,
    status: String,
    info: String,
    pending: Option<Receiver<String>>,
    logo: egui::TextureHandle,
}
fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/menu.png")).unwrap()
}
fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .inner_margin(18)
        .corner_radius(14)
}
fn action(ui: &mut Ui, name: &str, radius: u8) -> bool {
    ui.add(
        egui::Button::new(R::new(name).color(INK).strong())
            .fill(WHITE)
            .corner_radius(radius)
            .min_size(egui::vec2(144., 36.)),
    )
    .clicked()
}
impl Studio {
    fn new(ctx: &egui::Context) -> Self {
        ctx.set_visuals(egui::Visuals::dark());
        ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(10., 10.);
            s.spacing.slider_width = 170.;
            s.visuals.widgets.inactive.bg_fill = C::from_gray(95);
            s.visuals.widgets.inactive.fg_stroke.color = WHITE;
            s.visuals.selection.bg_fill = WHITE;
            s.visuals.selection.stroke.color = INK;
            s.visuals.slider_trailing_fill = true;
            s.visuals.panel_fill = INK;
        });
        let logo = ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied([64, 64], &icon().rgba),
            Default::default(),
        );
        Self {
            radius: 9,
            shade: 16,
            enabled: [false; 4],
            dir: std::env::current_dir()
                .unwrap_or_default()
                .display()
                .to_string(),
            client: String::new(),
            status: String::new(),
            info: String::new(),
            pending: None,
            logo,
        }
    }
    fn check(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let path = self.client.clone();
        let ctx = ctx.clone();
        self.status = "Проверяем файл…".into();
        std::thread::spawn(move || {
            let result = match studio::verify(Path::new(&path)) {
                Ok(()) => "Discord.exe совпадает с Phoenix Stable 2.0.101652".into(),
                Err(e) => format!("Проверка не пройдена • {e}"),
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    fn content(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.image((self.logo.id(), egui::vec2(48., 48.)));
            ui.vertical(|ui| {
                ui.label(R::new("ProximityCord").size(23.).strong().color(WHITE));
                ui.label(
                    R::new("STUDIO    /    WINDOWS    +    CSS")
                        .size(11.)
                        .color(MUTED),
                );
            });
        });
        ui.add_space(6.);
        ui.columns(2, |cols| {
            card().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(R::new("Eclipse").size(22.).strong().color(WHITE));
                ui.label("Яркость фона");
                ui.add(egui::Slider::new(&mut self.shade, 0..=48));
                ui.label("Скругление кнопок");
                ui.add(egui::Slider::new(&mut self.radius, 0..=24).suffix(" px"));
                ui.separator();
                for (flag, (_, label, _)) in self.enabled.iter_mut().zip(OPTIONS) {
                    ui.checkbox(flag, label);
                }
                if ui.link("Сбросить настройки").clicked() {
                    self.radius = 9;
                    self.shade = 16;
                    self.enabled = [false; 4];
                }
            });
            card().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(R::new("Образец оформления").strong().color(WHITE));
                let v = self.shade;
                card().fill(C::from_rgb(v, v, v + 3)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(R::new("#   дизайн").color(MUTED));
                    ui.label(R::new("Luna     18:42").strong().color(WHITE));
                    if self.enabled[0] {
                        ui.set_max_width(178.);
                    }
                    ui.label("Тёмная палитра и светлые кнопки для вечерней работы.");
                    if self.enabled[2] {
                        ui.monospace("background:\n  var(--background-base-low)");
                    }
                    if self.enabled[1] {
                        ui.small("Движение ограничено");
                    }
                    let link = R::new("Посмотри новую тему").color(WHITE);
                    ui.label(if self.enabled[3] {
                        link.underline()
                    } else {
                        link
                    });
                    egui::Frame::new()
                        .fill(WHITE)
                        .inner_margin(10)
                        .corner_radius(self.radius)
                        .show(ui, |ui| {
                            ui.label(R::new("Ответить").color(INK).strong());
                        });
                });
                ui.label(
                    R::new("Перетащите CSS сюда, чтобы прочитать описание темы.").color(MUTED),
                );
                if !self.info.is_empty() {
                    ui.label(self.info.chars().take(200).collect::<String>());
                }
            });
        });
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                R::new("Экспорт   /   BetterDiscord и Vencord")
                    .strong()
                    .color(WHITE),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.dir)
                        .desired_width(ui.available_width() - 166.),
                );
                if action(ui, "Сохранить CSS", 9) {
                    self.status = match studio::export(
                        Path::new(&self.dir),
                        &studio::render(self.radius, self.shade, self.enabled),
                    ) {
                        Ok(()) => "Сохранено • ProximityCord.theme.css".into(),
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                            "Файл уже существует. Выберите другую папку.".into()
                        }
                        Err(e) => e.to_string(),
                    };
                }
            });
        });
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(R::new("Phoenix   /   2.0.101652").strong().color(WHITE));
            ui.label("Перетащите папку клиента для сверки версии. CSS в Phoenix не применяется.");
            ui.add_enabled_ui(self.pending.is_none(), |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.client)
                            .hint_text("Папка с Discord.exe")
                            .desired_width(ui.available_width() - 166.),
                    );
                    if action(ui, "Проверить", 9) {
                        self.check(ui.ctx());
                    }
                });
            });
        });
    }
    fn draw(&mut self, ctx: &egui::Context) {
        if let Some(Ok(msg)) = self.pending.as_ref().map(Receiver::try_recv) {
            self.status = msg;
            self.pending = None;
        }
        for item in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = item.path {
                if path.is_dir() || path.ends_with("Discord.exe") {
                    if self.pending.is_none() {
                        self.client = path.display().to_string();
                        self.check(ctx);
                    }
                } else {
                    self.info = match studio::inspect(&path) {
                        Ok(data) => format!(
                            "{}  /  {}  •  {}",
                            data["name"].as_str().unwrap_or_default(),
                            data["author"].as_str().unwrap_or_default(),
                            data["description"].as_str().unwrap_or_default()
                        ),
                        Err(e) => e.to_string(),
                    }
                }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(INK).inner_margin(24))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.content(ui);
                    ui.label(R::new(&self.status).color(WHITE));
                });
            });
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.draw(ctx)
    }
}
fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900., 790.])
            .with_min_inner_size([760., 520.])
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native(
        "ProximityCord Studio",
        opts,
        Box::new(|cc| Ok(Box::new(Studio::new(&cc.egui_ctx)))),
    )
}

#[test]
fn renders_and_reads_dropped_theme() {
    let ctx = egui::Context::default();
    let mut studio = Studio::new(&ctx);
    let mut input = egui::RawInput::default();
    input.dropped_files.push(egui::DroppedFile {
        path: Some("ProximityCord.theme.css".into()),
        ..Default::default()
    });
    let frame = ctx.run(input, |ctx| studio.draw(ctx));
    assert!(studio.info.contains("Eclipse"));
    assert!(!ctx
        .tessellate(frame.shapes, frame.pixels_per_point)
        .is_empty());
}
