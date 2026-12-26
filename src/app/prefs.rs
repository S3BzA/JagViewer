//! The Preferences window, and the field for choosing a folder that Setup shares with it.

use super::setup::{Setup, basics, field, paints};
use super::{App, Page};
use crate::settings::Accent;
use crate::store::{Details, Found, Store};
use crate::theme::{heading, pal, palette};
use eframe::egui::{self, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Car,
    Look,
    Files,
}

pub struct Prefs {
    tab: Tab,
    folder: FolderField,
    /// The result of the last change of folder.
    said: Option<Result<String, String>>,
}

impl Prefs {
    pub fn new(tab: Tab) -> Prefs {
        Prefs { tab, folder: FolderField::default(), said: None }
    }
}

/// A folder typed in or chosen, with what is in it.
#[derive(Default)]
pub struct FolderField {
    text: String,
    /// The text last looked at, and what came of it.
    seen: String,
    result: Option<Result<(PathBuf, Found), String>>,
}

impl FolderField {
    pub fn at(dir: &Path) -> FolderField {
        let mut f = FolderField { text: dir.display().to_string(), ..FolderField::default() };
        f.look();
        f
    }

    /// See what is in the folder, if the text has changed since last time.
    fn look(&mut self) {
        if self.text != self.seen {
            self.seen = self.text.clone();
            self.result = (!self.text.trim().is_empty()).then(|| {
                let p = FolderField::check(&self.text)?;
                let found = Store::look_in(&p);
                Ok((p, found))
            });
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.result.as_ref()?.as_ref().ok().map(|r| r.0.as_path())
    }

    pub fn found(&self) -> Option<&Found> {
        self.result.as_ref()?.as_ref().ok().map(|r| &r.1)
    }

    /// Check a typed path.
    pub fn check(text: &str) -> Result<PathBuf, String> {
        let p = PathBuf::from(text.trim().trim_matches('"'));
        if !p.is_absolute() {
            Err("Type the full path, such as C:\\Users\\Me\\Documents\\My Jaguar.".into())
        } else if p.is_file() {
            Err("That is a file. Choose a folder.".into())
        } else {
            Ok(p)
        }
    }

    pub fn show(&mut self, ui: &mut Ui, win: &eframe::Frame) {
        ui.horizontal(|ui| {
            let w = ui.available_width() - 96.;
            ui.add(egui::TextEdit::singleline(&mut self.text).hint_text("Folder").margin(Margin::symmetric(10, 7)).desired_width(w - 12.));
            if ui.add(egui::Button::new("Browse").min_size(vec2(80., 32.))).clicked() {
                let mut d = rfd::FileDialog::new().set_title("Choose a folder for your car's records").set_parent(win);
                // Start from the nearest folder that exists.
                if let Some(p) = Path::new(&self.text).ancestors().find(|p| p.is_dir()) {
                    d = d.set_directory(p);
                }
                if let Some(p) = d.pick_folder() {
                    self.text = p.display().to_string();
                }
            }
        });
        self.look();
        if let Some(Err(e)) = &self.result {
            ui.label(RichText::new(e).color(pal().signal));
        }
    }
}

/// A row of buttons of which one is chosen.
pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, now: &mut T, all: &[(T, &str)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4., 4.);
        for &(v, name) in all {
            let on = *now == v;
            let b = egui::Button::new(RichText::new(name).color(if on { pal().back } else { pal().text })).fill(if on { pal().text } else { pal().hovered });
            if ui.add(b).clicked() {
                *now = v;
            }
        }
    });
}

impl App {
    pub(super) fn toggle_prefs(&mut self) {
        self.prefs = if self.prefs.is_some() { None } else { Some(Prefs::new(Tab::Car)) };
    }

    pub(super) fn preferences(&mut self, ctx: &egui::Context, win: &eframe::Frame) {
        let Some(mut p) = self.prefs.take() else { return };
        let mut open = true;
        let room = ctx.content_rect();
        let size = vec2(470., (room.height() - 130.).min(560.));
        egui::Window::new(RichText::new("Preferences").font(heading(18.)))
            .id(egui::Id::unique("preferences"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_size(size)
            // To the left, so that changes to the car can be seen.
            .default_pos(room.min + vec2(10., 56.))
            .show(ctx, |ui| {
                ui.set_width(size.x);
                choice(ui, &mut p.tab, &[(Tab::Car, "Your car"), (Tab::Look, "Appearance"), (Tab::Files, "Files")]);
                ui.add_space(8.);
                egui::ScrollArea::vertical().id_salt(("prefs", p.tab as u8)).max_height(size.y - 80.).auto_shrink(false).show(ui, |ui| {
                    ui.set_width(size.x - 14.);
                    match p.tab {
                        Tab::Car => self.car_prefs(ui),
                        Tab::Look => self.look_prefs(ui),
                        Tab::Files => self.file_prefs(ui, win, &mut p),
                    }
                });
            });
        // Changing folder may have led to Setup, which has the window to itself.
        if open && matches!(self.page, Page::Ready) {
            self.prefs = Some(p);
        }
    }

    fn car_prefs(&mut self, ui: &mut Ui) {
        let was = self.store.details().cloned().unwrap_or_default();
        let mut d: Details = was.clone();
        basics(ui, &mut d);
        ui.add_space(4.);
        ui.label(RichText::new("Paint").font(heading(16.)));
        paints(ui, &mut d.paint);
        ui.add_space(10.);
        ui.label(RichText::new("Numbers").font(heading(16.)));
        ui.columns(2, |c| {
            field(&mut c[0], "Chassis", "", &mut d.chassis);
            field(&mut c[1], "Engine", "", &mut d.engine);
            field(&mut c[0], "Body", "", &mut d.body);
            field(&mut c[1], "Gearbox", "", &mut d.gearbox);
        });
        if d != was {
            let repaint = d.paint != was.paint;
            self.store.set_details(d);
            self.touched();
            if repaint {
                self.restyle(ui.ctx());
            }
        }
    }

    fn look_prefs(&mut self, ui: &mut Ui) {
        self.looks_of_app(ui);
        ui.add_space(6.);
        ui.label(RichText::new("Highlight in lists").color(pal().quiet));
        let was = self.settings.accent;
        ui.horizontal_wrapped(|ui| {
            for (a, name) in Accent::ALL {
                if a == Accent::Paint && self.paint().is_none() {
                    continue;
                }
                let on = self.settings.accent == a;
                let shown = palette(self.settings.light, a.rgb(self.paint())).select;
                let (r, resp) = ui.allocate_exact_size(vec2(82., 34.), Sense::click());
                let edge = if on { Stroke::new(2.5, pal().text) } else { Stroke::new(1., if resp.hovered() { pal().text } else { pal().edge }) };
                ui.painter().rect(Rect::from_min_size(r.min, r.size()), 4., shown, edge, StrokeKind::Inside);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(13.), pal().text);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.settings.accent = a;
                }
            }
        });
        if self.settings.accent != was {
            self.restyle(ui.ctx());
            self.save_settings();
        }
        ui.add_space(10.);
        ui.label(RichText::new("See-through, Outline or Solid, and the colouring you choose under the car, are remembered for next time.").color(pal().quiet));
    }

    fn file_prefs(&mut self, ui: &mut Ui, win: &eframe::Frame, p: &mut Prefs) {
        let here = self.store.folder().to_owned();
        ui.label(RichText::new("Your progress, notes and car details are saved in").color(pal().quiet));
        ui.add(egui::Label::new(RichText::new(here.display().to_string()).strong()).wrap());
        if ui.add_enabled(here.is_dir(), egui::Button::new("Open in File Explorer")).clicked() {
            if let Err(e) = std::process::Command::new("explorer").arg(&here).spawn() {
                p.said = Some(Err(format!("File Explorer did not open: {e}")));
            }
        }
        ui.add_space(16.);
        ui.label(RichText::new("Use a different folder").font(heading(16.)));
        ui.label(RichText::new("A folder inside Dropbox or OneDrive is backed up as you go. Someone else can then open the same car from their own PC. Let it finish syncing before you swap over.").color(pal().quiet));
        p.folder.show(ui, win);
        let found = p.folder.found().cloned();
        if let (Some(dir), Some(found)) = (p.folder.path().map(Path::to_owned), found) {
            if dir == here {
                ui.label("This is the folder already in use.");
            } else {
                match found {
                    Found::Nothing => {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Keep this car there").clicked() {
                                self.store.save();
                                p.said = Some(self.store.copy_to(&dir).map(|s| {
                                    self.adopt(ui.ctx(), s);
                                    format!("Now saving in the new folder. The old copy is still in {}.", here.display())
                                }));
                                p.folder = FolderField::default();
                            }
                            if ui.button("Set up another car there").clicked() && self.put_away(p) {
                                self.page = Page::Setup(Box::new(Setup::another(&dir)));
                                self.restyle(ui.ctx());
                            }
                        });
                    }
                    Found::Car(name) => {
                        ui.label(match &name {
                            Some(n) => format!("{n} is in this folder."),
                            None => "There is a car in this folder.".into(),
                        });
                        if ui.button("Open that car").clicked() && self.put_away(p) {
                            let s = Store::open_in(&dir);
                            let known = s.details().is_some();
                            self.adopt(ui.ctx(), s);
                            self.settled(ui.ctx());
                            p.folder = FolderField::default();
                            p.said = Some(Ok(format!("Opened. The car you had open is still in {}.", here.display())));
                            if !known {
                                self.page = Page::Setup(Box::new(Setup::new(&dir)));
                            }
                        }
                    }
                    Found::Damaged => {
                        ui.label(RichText::new("There are records in this folder that cannot be read. Choose another one.").color(pal().signal));
                    }
                }
            }
        }
        match &p.said {
            Some(Ok(t)) => { ui.label(t); }
            Some(Err(t)) => { ui.label(RichText::new(t).color(pal().signal)); }
            None => {}
        }
    }

    /// Save the open car before leaving it.
    fn put_away(&mut self, p: &mut Prefs) -> bool {
        self.store.save();
        if self.store.dirty() {
            p.said = Some(Err("The car you have open could not be saved, so it has been left open.".into()));
        }
        !self.store.dirty()
    }

    fn adopt(&mut self, ctx: &egui::Context, s: Store) {
        self.settings.folder = Some(s.folder().to_owned());
        self.store = s;
        self.changed = None;
        self.save_settings();
        self.restyle(ctx);
    }
}

