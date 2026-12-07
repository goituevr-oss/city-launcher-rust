use eframe::egui;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG_PATH: &str = "/storage/emulated/0/Download/city_launcher_config.json";
const EXTENSIONS: [&str; 5] = ["glb", "gltf", "tscn", "obj", "zip"];

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LauncherConfig {
    pub player_name: String,
    pub selected_target: String,
    pub scan_dir: String,
    pub targets: Vec<String>,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            player_name: "Player1".to_string(),
            selected_target: "/storage/emulated/0/Download/FREE_VERSION_65_MODELS/GLB/Bridge_N42.glb"
                .to_string(),
            scan_dir: "/storage/emulated/0/Download".to_string(),
            targets: vec![
                "/storage/emulated/0/Download/FREE_VERSION_65_MODELS/GLB/Bridge_N42.glb".to_string(),
                "/storage/emulated/0/Download/FREE_VERSION_65_MODELS/GLB/Ground_Urban_A2.glb"
                    .to_string(),
            ],
        }
    }
}

impl LauncherConfig {
    fn load() -> Self {
        if let Ok(content) = fs::read_to_string(CONFIG_PATH) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&content) {
                return cfg;
            }
        }
        let cfg = Self::default();
        cfg.save();
        cfg
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(CONFIG_PATH, json);
        }
    }
}

fn scan_dir_recursive(dir: &Path, depth: usize, max_depth: usize, found: &mut Vec<String>) {
    if depth > max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            scan_dir_recursive(&path, depth + 1, max_depth, found);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if EXTENSIONS.contains(&ext.to_lowercase().as_str()) {
                found.push(path.to_string_lossy().to_string());
            }
        }
    }
}

struct CityLauncherApp {
    config: LauncherConfig,
    status: String,
}

impl CityLauncherApp {
    fn new() -> Self {
        Self {
            config: LauncherConfig::load(),
            status: "Лаунчер готов к работе.".to_string(),
        }
    }
}

impl eframe::App for CityLauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(24.0);
            ui.heading("Universal City Launcher (Rust)");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Ник игрока:");
                if ui.text_edit_singleline(&mut self.config.player_name).changed() {
                    self.config.save();
                }
            });

            ui.add_space(8.0);
            ui.label(format!("Текущая цель:\n{}", self.config.selected_target));
            let exists = Path::new(&self.config.selected_target).exists();
            ui.label(if exists {
                "Статус файла: НАЙДЕН"
            } else {
                "Статус файла: НЕ НАЙДЕН"
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("Папка:");
                ui.text_edit_singleline(&mut self.config.scan_dir);
            });

            if ui.button("Сканировать папку на ассеты/сцены").clicked() {
                let mut found = Vec::new();
                scan_dir_recursive(Path::new(&self.config.scan_dir), 0, 4, &mut found);
                found.sort();
                found.dedup();
                if found.is_empty() {
                    self.status = "Файлы (glb/gltf/tscn/obj/zip) не найдены.".to_string();
                } else {
                    for item in &found {
                        if !self.config.targets.contains(item) {
                            self.config.targets.push(item.clone());
                        }
                    }
                    self.config.selected_target = found[0].clone();
                    self.config.save();
                    self.status = format!("Найдено файлов: {}", found.len());
                }
            }

            if ui.button("Проверить и подготовить запуск").clicked() {
                let ok = Path::new(&self.config.selected_target).exists();
                self.status = if ok {
                    format!(
                        "Готово к запуску: {} -> {}",
                        self.config.player_name, self.config.selected_target
                    )
                } else {
                    "Ошибка: целевой файл недоступен.".to_string()
                };
            }

            ui.separator();
            ui.label(&self.status);
            ui.separator();
            ui.label("Список целей:");

            egui::ScrollArea::vertical().show(ui, |ui| {
                let targets = self.config.targets.clone();
                for target in targets {
                    let selected = self.config.selected_target == target;
                    if ui.selectable_label(selected, &target).clicked() {
                        self.config.selected_target = target;
                        self.config.save();
                        self.status = "Цель обновлена.".to_string();
                    }
                }
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: eframe::egui_winit::winit::platform::android::activity::AndroidApp) {
    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    let _ = eframe::run_native(
        "Universal City Launcher",
        options,
        Box::new(|_cc| Ok(Box::new(CityLauncherApp::new()))),
    );
}
