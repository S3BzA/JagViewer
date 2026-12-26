//! One car: what its owner calls it and how far its restoration has got, in one readable file.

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

/// The owner's own car. Everything is optional.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Details {
    pub name: String,
    pub plate: String,
    pub year: String,
    /// Who is working on it.
    pub owner: String,
    pub paint: Option<Paint>,
    pub chassis: String,
    pub engine: String,
    pub body: String,
    pub gearbox: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Paint {
    pub name: String,
    pub rgb: [u8; 3],
}

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
struct File {
    version: u32,
    /// Absent until Setup has been done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    car: Option<Details>,
    /// Keyed by part id. Ids this version does not know are kept as they are.
    #[serde(default)]
    parts: BTreeMap<String, Record>,
}

/// What a folder holds.
#[derive(Clone, PartialEq, Debug)]
pub enum Found {
    Nothing,
    /// A car's records, with its name if it has been given one.
    Car(Option<String>),
    /// Records that cannot be read.
    Damaged,
}

pub struct Store {
    path: PathBuf,
    file: File,
    /// The file as this program last read or wrote it, to tell its own changes from those
    /// made on another PC when the folder is shared.
    base: File,
    dirty: bool,
    /// Something the user should know about loading or saving.
    pub problem: Option<String>,
}

fn read(p: &Path) -> Result<Option<File>, String> {
    match fs::read(p) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Write to a temporary file, then swap it in, so a crash can never leave half a file.
pub fn replace_file(path: &Path, text: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("file has a folder"))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Combine two sets of changes to the same file. Where both changed the same thing, ours wins.
fn merge(base: &File, ours: &File, theirs: &File) -> File {
    fn pick<T: PartialEq + Clone>(base: &T, ours: &T, theirs: &T) -> T {
        if ours == base { theirs.clone() } else { ours.clone() }
    }
    let mut parts = BTreeMap::new();
    let none = Record::default();
    for id in ours.parts.keys().chain(theirs.parts.keys()) {
        let of = |f: &File| f.parts.get(id).unwrap_or(&none).clone();
        let (b, o, t) = (of(base), of(ours), of(theirs));
        let r = Record { status: pick(&b.status, &o.status, &t.status), notes: pick(&b.notes, &o.notes, &t.notes) };
        if r != none {
            parts.insert(id.clone(), r);
        }
    }
    File { version: ours.version.max(theirs.version), car: pick(&base.car, &ours.car, &theirs.car), parts }
}

impl Store {
    pub fn open_in(dir: &Path) -> Store {
        let path = dir.join("progress.json");
        let blank = || File { version: 1, ..File::default() };
        let mut store = Store { path, file: blank(), base: File::default(), dirty: false, problem: None };
        let previous = || read(&store.backup()).ok().flatten();
        let (file, problem) = match read(&store.path) {
            Ok(Some(f)) => (f, None),
            Ok(None) => match previous() {
                Some(f) => (f, Some("Your progress file was missing, so the previous save was loaded instead.".into())),
                None => (blank(), None),
            },
            Err(why) => {
                // Set the unreadable file aside so nothing overwrites it, then try the last good copy.
                let aside = store.path.with_extension("unreadable.json");
                let kept = fs::copy(&store.path, &aside).is_ok();
                let backup = previous();
                let problem = format!(
                    "Your progress file could not be read ({why}). {} {}",
                    if backup.is_some() { "The previous save was loaded instead." } else { "Starting with an empty record." },
                    if kept { format!("The unreadable file was kept as {}.", aside.display()) } else { String::new() }
                );
                (backup.unwrap_or_else(blank), Some(problem))
            }
        };
        store.base = file.clone();
        store.file = file;
        store.problem = problem;
        store
    }

    pub fn look_in(dir: &Path) -> Found {
        let path = dir.join("progress.json");
        let name = |f: File| Found::Car(f.car.map(|c| c.name).filter(|n| !n.is_empty()));
        match (read(&path), read(&path.with_extension("backup.json"))) {
            (Ok(Some(f)), _) => name(f),
            (Ok(None), Ok(None)) => Found::Nothing,
            (_, Ok(Some(f))) => name(f),
            _ => Found::Damaged,
        }
    }

    /// Carry on in another folder. The files in this one are left where they are.
    pub fn copy_to(&self, dir: &Path) -> Result<Store, String> {
        if Store::look_in(dir) != Found::Nothing {
            return Err("That folder already holds another car.".into());
        }
        let mut s = Store { path: dir.join("progress.json"), file: self.file.clone(), base: File::default(), dirty: true, problem: None };
        s.save();
        if let Some(p) = s.problem {
            return Err(p);
        }
        match read(&s.path) {
            Ok(Some(f)) if f == self.file => Ok(s),
            _ => Err(format!("The copy in {} could not be read back, so nothing was changed.", dir.display())),
        }
    }

    fn backup(&self) -> PathBuf {
        self.path.with_extension("backup.json")
    }

    pub fn folder(&self) -> &Path {
        self.path.parent().expect("file has a folder")
    }

    pub fn details(&self) -> Option<&Details> {
        self.file.car.as_ref()
    }

    pub fn set_details(&mut self, d: Details) {
        self.dirty |= self.file.car.as_ref() != Some(&d);
        self.file.car = Some(d);
    }

    /// How many parts have progress or notes against them.
    pub fn started(&self) -> usize {
        self.file.parts.len()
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

    /// Take in changes made to the file elsewhere, such as on another PC sharing the folder.
    pub fn refresh(&mut self) -> bool {
        match read(&self.path) {
            Ok(Some(theirs)) if theirs != self.base => {
                self.file = merge(&self.base, &self.file, &theirs);
                self.base = theirs;
                true
            }
            _ => false,
        }
    }

    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.refresh();
        let write = || -> io::Result<()> {
            fs::create_dir_all(self.folder())?;
            if read(&self.path).is_ok_and(|f| f.is_some()) {
                fs::copy(&self.path, self.backup())?;
            }
            replace_file(&self.path, &serde_json::to_vec_pretty(&self.file)?)
        };
        match write() {
            Ok(()) => {
                self.dirty = false;
                self.base = self.file.clone();
                if self.problem.as_ref().is_some_and(|p| p.starts_with("Could not save")) {
                    self.problem = None;
                }
            }
            Err(e) => self.problem = Some(format!("Could not save to {}: {e}", self.path.display())),
        }
    }
}
