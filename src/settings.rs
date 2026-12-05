//! Réglages utilisateur persistants (%APPDATA%\UniversalDownloader\settings.json).
use crate::util::default_folder;
use std::path::PathBuf;

const KEY_BANDWIDTH: &str = "download_bandwidth_mbps";
const KEY_LIBRARY: &str = "library_path";
const KEY_THEME: &str = "theme";
const KEY_LANGUAGE: &str = "language";
const KEY_AUTO_SHORTCUT: &str = "auto_shortcut";
const KEY_UBISOFT_CONNECT: &str = "ubisoft_connect";

pub struct Settings {
    pub library_dir: String,
    pub download_mbps: f64,
    pub light_theme: bool,
    pub french: bool,
    /// Crée un raccourci bureau à la fin de chaque installation.
    pub auto_shortcut: bool,
    /// Jeux Ubisoft d'Epic : exécute l'installeur du client Ubisoft Connect fourni par Epic
    /// (`Uplay/UplayInstaller.exe`). Le jeu lui-même est toujours installé en extrayant les
    /// volumes `.upc` : ce prérequis ne contient aucun fichier de jeu.
    pub ubisoft_connect: bool,
    pub status: String,
}

impl Settings {
    pub fn load() -> Self {
        let file = read_settings();
        let value = |key: &str| file.get(key).and_then(|v| v.as_str()).map(str::to_owned);
        Self {
            download_mbps: bandwidth_mbps(&file),
            library_dir: value(KEY_LIBRARY).unwrap_or_else(|| default_folder("Xbox Games")),
            light_theme: value(KEY_THEME).as_deref() == Some("light"),
            french: value(KEY_LANGUAGE).as_deref() == Some("fr"),
            auto_shortcut: value(KEY_AUTO_SHORTCUT).as_deref() != Some("off"),
            ubisoft_connect: value(KEY_UBISOFT_CONNECT).as_deref() != Some("off"),
            status: String::new(),
        }
    }

    /// Écrit les réglages sans message de confirmation (un seul cycle lecture/écriture).
    pub fn persist(&self) {
        write_settings(&[
            (KEY_BANDWIDTH, &self.download_mbps.to_string()),
            (KEY_LIBRARY, self.library_dir.as_str()),
            (KEY_THEME, if self.light_theme { "light" } else { "dark" }),
            (KEY_LANGUAGE, if self.french { "fr" } else { "en" }),
            (
                KEY_AUTO_SHORTCUT,
                if self.auto_shortcut { "on" } else { "off" },
            ),
            (
                KEY_UBISOFT_CONNECT,
                if self.ubisoft_connect { "on" } else { "off" },
            ),
        ]);
    }

    pub fn save(&mut self) {
        crate::downloads::set_bandwidth_limit((self.download_mbps * 1_000_000.0) as u64);
        self.persist();
        self.status = "Settings saved.".into();
    }

    pub fn reset(&mut self) {
        self.download_mbps = 10.0;
        crate::downloads::set_bandwidth_limit(10_000_000);
        self.light_theme = false;
        self.french = false;
        self.auto_shortcut = true;
        self.ubisoft_connect = true;
        self.persist();
        self.status = "Default settings restored.".into();
    }
}

fn settings_file() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("UniversalDownloader").join("settings.json"))
}

/// Contenu actuel du fichier de réglages (objet vide s'il est absent ou illisible).
fn read_settings() -> serde_json::Map<String, serde_json::Value> {
    settings_file()
        .and_then(|file| std::fs::read(file).ok())
        .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
        .and_then(|value| match value {
            serde_json::Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

fn write_settings(values: &[(&str, &str)]) {
    let Some(file) = settings_file() else { return };
    let Some(parent) = file.parent() else { return };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let mut json = read_settings();
    for (key, value) in values {
        json.insert((*key).into(), serde_json::Value::String((*value).into()));
    }
    if let Ok(data) = serde_json::to_vec_pretty(&serde_json::Value::Object(json)) {
        let _ = std::fs::write(file, data);
    }
}

/// Lu au moment du téléchargement (le réglage est modifiable pendant que l'appli tourne).
pub fn ubisoft_connect_enabled() -> bool {
    read_settings()
        .get(KEY_UBISOFT_CONNECT)
        .and_then(|value| value.as_str())
        != Some("off")
}

fn bandwidth_mbps(file: &serde_json::Map<String, serde_json::Value>) -> f64 {
    file.get(KEY_BANDWIDTH)
        .and_then(|value| value.as_str())
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && (0.1..=1000.0).contains(value))
        .unwrap_or(10.0)
}

pub fn download_bandwidth_limit() -> u64 {
    (bandwidth_mbps(&read_settings()) * 1_000_000.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bandwidth_settings_reject_unlimited_and_invalid_values() {
        let mut settings = serde_json::Map::new();
        assert_eq!(bandwidth_mbps(&settings), 10.0);
        for value in ["0", "-1", "NaN", "inf", "1001", "invalid"] {
            settings.insert(KEY_BANDWIDTH.into(), value.into());
            assert_eq!(bandwidth_mbps(&settings), 10.0);
        }
        settings.insert(KEY_BANDWIDTH.into(), "0.5".into());
        assert_eq!(bandwidth_mbps(&settings), 0.5);
    }
}
