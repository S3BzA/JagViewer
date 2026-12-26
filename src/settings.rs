//! Preferences that belong to this PC rather than to the car: the look of the program and
//! which folder the car's records are in.

use crate::render::Display;
use crate::store::replace_file;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum ColourBy {
    #[default]
    System,
    Progress,
    Plain,
}

/// Colour of whatever is selected in the lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Oxblood,
    Green,
    Blue,
    Bronze,
    /// Whatever the car is painted.
    Paint,
}

impl Accent {
    pub const ALL: [(Accent, &'static str); 5] =
        [(Accent::Oxblood, "Oxblood"), (Accent::Green, "Green"), (Accent::Blue, "Blue"), (Accent::Bronze, "Bronze"), (Accent::Paint, "My paint")];

    pub fn rgb(self, paint: Option<[u8; 3]>) -> [u8; 3] {
        match self {
            Accent::Oxblood => [112, 48, 32],
            Accent::Green => [34, 92, 66],
            Accent::Blue => [40, 76, 120],
            Accent::Bronze => [120, 84, 30],
            Accent::Paint => paint.unwrap_or(Accent::Oxblood.rgb(None)),
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Where the car's records are. Not set until Setup has been finished.
    pub folder: Option<PathBuf>,
    pub light: bool,
    pub accent: Accent,
    /// Size of everything in the window, in percent.
    pub size: u16,
    pub display: Display,
    pub colour: ColourBy,
    /// Whether the parts list and the details panel are open.
    pub left: bool,
    pub right: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { folder: None, light: false, accent: Accent::default(), size: 100, display: Display::SeeThrough, colour: ColourBy::default(), left: true, right: true }
    }
}

impl Settings {
    pub const SIZES: [(u16, &'static str); 4] = [(90, "Small"), (100, "Normal"), (115, "Large"), (130, "Larger")];

    /// `JAGUAR_DATA_DIR` holds both the settings and the car while testing.
    pub fn file() -> PathBuf {
        match std::env::var_os("JAGUAR_DATA_DIR") {
            Some(d) => PathBuf::from(d),
            None => dirs::config_dir().or_else(dirs::home_dir).unwrap_or_default().join("JagViewer"),
        }
        .join("settings.json")
    }

    /// Where a new car goes unless its owner says otherwise.
    pub fn usual_folder() -> PathBuf {
        match std::env::var_os("JAGUAR_DATA_DIR") {
            Some(d) => PathBuf::from(d),
            None => dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default().join("Jaguar Mk1 Restoration"),
        }
    }

    pub fn load(path: &Path) -> (Settings, Option<String>) {
        let read = match fs::read(path) {
            Ok(b) => serde_json::from_slice::<Settings>(&b).map_err(|e| e.to_string()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e.to_string()),
        };
        match read {
            Ok(mut s) => {
                s.size = s.size.clamp(80, 150);
                (s, None)
            }
            Err(why) => (Settings::default(), Some(format!("Your preferences could not be read ({why}), so the usual ones are in use. If your car is missing, open Preferences, Files and choose its folder."))),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        replace_file(path, &text).map_err(|e| format!("Could not save your preferences to {}: {e}", path.display()))
    }
}
