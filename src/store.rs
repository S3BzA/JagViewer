//! Restoration progress, kept in one readable file in the Documents folder.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Status {
    #[default]
    ToDo,
    Removed,
    OnOrder,
    Refurbished,
    Fitted,
}

impl Status {
    pub const ALL: [Status; 5] = [Status::ToDo, Status::Removed, Status::OnOrder, Status::Refurbished, Status::Fitted];

    pub fn label(self) -> &'static str {
        match self {
            Status::ToDo => "To do",
            Status::Removed => "Removed",
            Status::OnOrder => "On order",
            Status::Refurbished => "Refurbished",
            Status::Fitted => "Fitted",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Status::ToDo => [116, 126, 122],
            Status::Removed => [212, 122, 92],
            Status::OnOrder => [176, 146, 222],
            Status::Refurbished => [108, 170, 214],
            Status::Fitted => [122, 196, 124],
        }
    }
}

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub status: Status,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    version: u32,
    /// Keyed by part id. Ids this version does not know are kept as they are.
    parts: BTreeMap<String, Record>,
}

pub struct Store {
    path: PathBuf,
    file: File,
    dirty: bool,
    /// Something the user should know about loading or saving.
    pub problem: Option<String>,
}

impl Store {
    /// `JAGUAR_DATA_DIR` overrides the folder, which testing uses.
    pub fn open() -> Store {
        let dir = std::env::var_os("JAGUAR_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
            dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default().join("Jaguar Mk1 Restoration")
        });
        Store::open_in(&dir)
    }

    pub fn open_in(dir: &Path) -> Store {
        let path = dir.join("progress.json");
        let mut store = Store { path, file: File { version: 1, ..File::default() }, dirty: false, problem: None };
        let read = |p: &Path| -> Result<Option<File>, String> {
            match fs::read(p) {
                Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|e| e.to_string()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        };
        match read(&store.path) {
            Ok(Some(f)) => store.file = f,
            Ok(None) => {}
            Err(why) => {
                // Set the unreadable file aside so nothing overwrites it, then try the last good copy.
                let aside = store.path.with_extension("unreadable.json");
                let kept = fs::copy(&store.path, &aside).is_ok();
                let backup = read(&store.backup()).ok().flatten();
                store.problem = Some(format!(
                    "Your progress file could not be read ({why}). {} {}",
                    if backup.is_some() { "The previous save was loaded instead." } else { "Starting with an empty record." },
                    if kept { format!("The unreadable file was kept as {}.", aside.display()) } else { String::new() }
                ));
                store.file = backup.unwrap_or(File { version: 1, ..File::default() });
            }
        }
        store
    }

    fn backup(&self) -> PathBuf {
        self.path.with_extension("backup.json")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn status(&self, id: &str) -> Status {
        self.file.parts.get(id).map(|r| r.status).unwrap_or_default()
    }

    pub fn notes(&self, id: &str) -> &str {
        self.file.parts.get(id).map(|r| r.notes.as_str()).unwrap_or_default()
    }

    pub fn set(&mut self, id: &str, change: impl FnOnce(&mut Record)) {
        let r = self.file.parts.entry(id.into()).or_default();
        change(r);
        if *r == Record::default() {
            self.file.parts.remove(id);
        }
        self.dirty = true;
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// Write to a temporary file, then swap it in, so a crash can never leave half a file.
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let write = || -> io::Result<()> {
            fs::create_dir_all(self.path.parent().expect("file has a folder"))?;
            let tmp = self.path.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec_pretty(&self.file)?)?;
            if fs::read(&self.path).is_ok_and(|b| serde_json::from_slice::<File>(&b).is_ok()) {
                fs::copy(&self.path, self.backup())?;
            }
            fs::rename(&tmp, &self.path)
        };
        match write() {
            Ok(()) => {
                self.dirty = false;
                if self.problem.as_ref().is_some_and(|p| p.starts_with("Could not save")) {
                    self.problem = None;
                }
            }
            Err(e) => self.problem = Some(format!("Could not save to {}: {e}", self.path.display())),
        }
    }
}
