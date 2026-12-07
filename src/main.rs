use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

const CONFIG_PATH: &str = "launcher_config.json";

#[derive(Serialize, Deserialize, Debug, Clone)]
struct LauncherConfig {
    player_name: String,
    selected_target: String,
    targets: Vec<String>,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            player_name: "Player1".to_string(),
            selected_target: "/sdcard/Download/FREE_VERSION_65_MODELS/GLB/Bridge_N42.glb".to_string(),
            targets: vec![
                "/sdcard/Download/FREE_VERSION_65_MODELS/GLB/Bridge_N42.glb".to_string(),
                "/sdcard/Download/FREE_VERSION_65_MODELS/GLB/Ground_Urban_A2.glb".to_string(),
            ],
        }
    }
}

fn save_config(cfg: &LauncherConfig) {
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(CONFIG_PATH, json);
    }
}

fn load_or_create_config() -> LauncherConfig {
    if Path::new(CONFIG_PATH).exists() {
        if let Ok(content) = fs::read_to_string(CONFIG_PATH) {
            if let Ok(cfg) = serde_json::from_str::<LauncherConfig>(&content) {
                return cfg;
            }
        }
    }

    let cfg = LauncherConfig::default();
    save_config(&cfg);
    cfg
}

fn read_line() -> String {
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().to_string()
}

fn main() {
    let mut config = load_or_create_config();

    loop {
        println!("\n=== Universal City Launcher (Rust) ===");
        println!("Игрок: {}", config.player_name);
        println!("Текущая цель: {}", config.selected_target);
        let exists = Path::new(&config.selected_target).exists();
        println!("Файл существует: {}", if exists { "ДА" } else { "НЕТ" });
        println!("--------------------------------------");
        println!("1. Изменить ник игрока");
        println!("2. Выбрать цель из списка");
        println!("3. Проверить запуск");
        println!("0. Выход");
        print!("Выбор: ");
        let _ = io::stdout().flush();

        match read_line().as_str() {
            "1" => {
                print!("Новый ник: ");
                let _ = io::stdout().flush();
                let name = read_line();
                if !name.is_empty() {
                    config.player_name = name;
                    save_config(&config);
                    println!("Ник сохранён.");
                }
            }
            "2" => {
                for (i, t) in config.targets.iter().enumerate() {
                    println!("  [{}] {}", i + 1, t);
                }
                print!("Номер цели: ");
                let _ = io::stdout().flush();
                if let Ok(idx) = read_line().parse::<usize>() {
                    if idx >= 1 && idx <= config.targets.len() {
                        config.selected_target = config.targets[idx - 1].clone();
                        save_config(&config);
                        println!("Цель обновлена.");
                    }
                }
            }
            "3" => {
                println!(
                    "Подготовка запуска для '{}' -> {} (файл найден: {})",
                    config.player_name,
                    config.selected_target,
                    if Path::new(&config.selected_target).exists() { "ДА" } else { "НЕТ" }
                );
            }
            "0" => break,
            _ => println!("Неизвестная команда."),
        }
    }
}
