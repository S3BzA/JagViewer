//! First run: whose car it is, what it looks like and where its records go.

use super::prefs::{FolderField, choice};
use super::{App, Page, plate};
use crate::store::{Details, Found, Paint, Store};
use crate::theme::{heading, pal, rgb};
use eframe::egui::{self, Align, Align2, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use std::path::Path;

/// Names Jaguar used in the late 1950s. No maker's values survive for a screen, so the
/// shades are matched by eye.
pub const PAINTS: [(&str, [u8; 3]); 12] = [
    ("Old English White", [233, 226, 204]),
    ("Pearl Grey", [172, 174, 168]),
    ("Mist Grey", [140, 146, 142]),
    ("Cornish Grey", [104, 112, 114]),
    ("British Racing Green", [22, 66, 44]),
    ("Sherwood Green", [70, 92, 70]),
    ("Cotswold Blue", [84, 108, 130]),
    ("Indigo Blue", [32, 42, 82]),
    ("Carmen Red", [162, 24, 28]),
    ("Imperial Maroon", [84, 22, 34]),
    ("Black", [20, 20, 22]),
    ("Red oxide primer", [134, 62, 44]),
];

pub struct Setup {
    step: usize,
    pub details: Details,
    folder: FolderField,
    error: Option<String>,
    /// Adding a second car, so the one already open must be left alone.
    another: bool,
}

impl Setup {
    pub fn new(folder: &Path) -> Setup {
        Setup { step: 0, details: Details::default(), folder: FolderField::at(folder), error: None, another: false }
    }

    pub fn another(folder: &Path) -> Setup {
        Setup { another: true, ..Setup::new(folder) }
    }
}

/// A labelled line of text.
pub fn field(ui: &mut Ui, label: &str, hint: &str, text: &mut String) -> egui::Response {
    ui.label(RichText::new(label).color(pal().quiet));
    let edit = egui::TextEdit::singleline(text).hint_text(hint).margin(Margin::symmetric(10, 7)).desired_width(f32::INFINITY).char_limit(60);
    let r = ui.add(edit);
    ui.add_space(4.);
    r
}

/// Period paints, or any other colour. Returns whether it was changed.
pub fn paints(ui: &mut Ui, paint: &mut Option<Paint>) -> bool {
    let was = paint.clone();
    let gap = 6.;
    let w = (ui.available_width() - gap * 2.) / 3.;
    egui::Grid::new("paints").num_columns(3).spacing(vec2(gap, gap)).show(ui, |ui| {
        for (n, (name, c)) in PAINTS.into_iter().enumerate() {
            let on = paint.as_ref().is_some_and(|p| p.name == name);
            let (r, resp) = ui.allocate_exact_size(vec2(w, 54.), Sense::click());
            let p = ui.painter();
            let swatch = Rect::from_min_size(r.min, vec2(w, 32.));
            let edge = if on { Stroke::new(2.5, pal().text) } else { Stroke::new(1., if resp.hovered() { pal().text } else { pal().edge }) };
            p.rect(swatch, 4., rgb(c), edge, StrokeKind::Inside);
            p.text(swatch.left_bottom() + vec2(1., 4.), Align2::LEFT_TOP, name, egui::FontId::proportional(12.), if on { pal().text } else { pal().quiet });
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *paint = Some(Paint { name: name.into(), rgb: c });
            }
            if n % 3 == 2 {
                ui.end_row();
            }
        }
    });
    ui.add_space(4.);
    let mut own = paint.clone().filter(|p| PAINTS.iter().all(|k| k.0 != p.name)).unwrap_or(Paint { name: String::new(), rgb: paint.as_ref().map_or([120, 130, 126], |p| p.rgb) });
    ui.horizontal(|ui| {
        ui.label("Another colour");
        let picked = ui.color_edit_button_srgb(&mut own.rgb).on_hover_text("Choose any colour").changed();
        let edit = egui::TextEdit::singleline(&mut own.name).hint_text("Its name").char_limit(40).desired_width(150.);
        if ui.add(edit).changed() || picked {
            *paint = Some(own);
        }
        if paint.is_some() && ui.button("Clear").on_hover_text("Go back to the plain drawing colours").clicked() {
            *paint = None;
        }
    });
    ui.label(RichText::new("Shades on screen are approximate, so do not order paint from them.").size(12.5).color(pal().quiet));
    *paint != was
}

/// Everything about the car that Setup asks for.
pub fn basics(ui: &mut Ui, d: &mut Details) -> egui::Response {
    let first = field(ui, "What do you call it?", "Grace, the 3.4, Dad's Jag", &mut d.name);
    ui.columns(2, |c| {
        if field(&mut c[0], "Registration", "Optional", &mut d.plate).changed() {
            d.plate = d.plate.to_uppercase();
        }
        field(&mut c[1], "Year", "Optional", &mut d.year);
    });
    field(ui, "Who is working on it?", "Optional", &mut d.owner);
    first
}

impl App {
    pub(super) fn setup(&mut self, ui: &mut Ui, win: &eframe::Frame) {
        let Page::Setup(mut s) = std::mem::replace(&mut self.page, Page::Ready) else { return };
        let (mut skip, mut done, mut cancel) = (false, false, false);
        ui.label(RichText::new(format!("Step {} of 3", s.step + 1)).color(pal().quiet));
        ui.add_space(4.);
        // The buttons stay put at the bottom, whatever the height of the window.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.horizontal(|ui| {
                let strong = |t: &str| egui::Button::new(RichText::new(t).font(heading(16.)).color(pal().back)).fill(pal().text).min_size(vec2(110., 34.));
                let last = match s.folder.found() {
                    Some(Found::Car(Some(name))) => format!("Open {}", name.chars().take(20).collect::<String>()),
                    _ => "Start".into(),
                };
                let ready = s.step < 2 || s.folder.path().is_some();
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.add_enabled(ready, strong(if s.step < 2 { "Continue" } else { &last })).clicked() || (enter && ready && s.step == 0) {
                    if s.step < 2 { s.step += 1 } else { done = true }
                }
                if s.step > 0 && ui.add(egui::Button::new("Back").min_size(vec2(0., 34.))).clicked() {
                    s.step -= 1;
                    s.error = None;
                }
                if s.another {
                    cancel = ui.add(egui::Button::new("Cancel").min_size(vec2(0., 34.))).clicked();
                } else if s.step == 0 {
                    skip = ui.add(egui::Button::new("Skip for now").min_size(vec2(0., 34.))).on_hover_text("You can do all of this later in Preferences").clicked();
                }
            });
            ui.add_space(10.);
            if let Some(e) = &s.error {
                ui.label(RichText::new(e).color(pal().signal));
            }
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt(("setup", s.step)).auto_shrink(false).show(ui, |ui| match s.step {
                    0 => {
                        title(ui, "Name your Jaguar", "This copy of JagViewer will be about your car.");
                        let first = basics(ui, &mut s.details);
                        if ui.memory(|m| m.focused().is_none()) && s.details == Details::default() {
                            first.request_focus();
                        }
                        ui.add_space(8.);
                        ui.label(RichText::new("The model is a 3.4 with right-hand drive, overdrive, disc brakes and wire wheels. If yours differs, some parts will too.").color(pal().quiet));
                        let n = self.store.started();
                        if n > 0 && !s.another {
                            ui.add_space(4.);
                            ui.label(format!("Your progress on {n} parts is safe and will carry over."));
                        }
                    }
                    1 => {
                        title(ui, "Choose its paint", "The body on the 3D car is drawn in this colour.");
                        paints(ui, &mut s.details.paint);
                        ui.add_space(14.);
                        self.looks_of_app(ui);
                    }
                    _ => {
                        title(ui, "Where to keep its records", "Your progress and notes are saved in this folder as you work.");
                        s.folder.show(ui, win);
                        ui.add_space(6.);
                        match s.folder.found() {
                            Some(Found::Car(Some(name))) => {
                                ui.label(format!("{name} is already in this folder. Opening it keeps its own name and paint."));
                            }
                            Some(Found::Car(None)) => {
                                ui.label("This folder already has progress in it, which will be kept.");
                            }
                            Some(Found::Damaged) => {
                                ui.label("There are records here that cannot be read. They will be set aside, not deleted.");
                            }
                            _ => {
                                ui.label(RichText::new("A folder inside Dropbox or OneDrive is backed up as you go, and can be opened from another PC.").color(pal().quiet));
                            }
                        }
                    }
                });
            });
        });
        let painted = self.settings.accent == crate::settings::Accent::Paint;
        self.page = Page::Setup(s);
        // The preview follows the form.
        self.stale = true;
        if painted {
            self.restyle(ui.ctx());
        }
        if cancel {
            self.page = Page::Ready;
            self.settled(ui.ctx());
        } else if skip || done {
            self.finish_setup(ui.ctx());
        }
    }

    fn finish_setup(&mut self, ctx: &egui::Context) {
        let Page::Setup(mut s) = std::mem::replace(&mut self.page, Page::Ready) else { return };
        let result = (|| {
            let dir = s.folder.path().ok_or("Choose a folder first.")?.to_owned();
            let mut next = if !s.another && dir == self.store.folder() {
                None
            } else if s.another || Store::look_in(&dir) != Found::Nothing {
                Some(Store::open_in(&dir))
            } else {
                Some(self.store.copy_to(&dir)?)
            };
            let store = next.as_mut().unwrap_or(&mut self.store);
            // A car that has been set up before keeps its own details.
            if store.details().is_none() {
                store.set_details(s.details.clone());
                store.save();
                if store.dirty() {
                    return Err(store.problem.take().unwrap_or_default());
                }
            }
            if let Some(n) = next {
                self.store = n;
            }
            self.settings.folder = Some(dir);
            Ok::<_, String>(())
        })();
        match result {
            Ok(()) => {
                self.save_settings();
                self.settled(ctx);
            }
            Err(e) => {
                s.step = 2;
                s.error = Some(e);
                self.page = Page::Setup(s);
            }
        }
    }

    /// Show the car that is now open from the beginning.
    pub(super) fn settled(&mut self, ctx: &egui::Context) {
        self.pick = super::Pick::Nothing;
        self.history.clear();
        self.reframe = true;
        self.restyle(ctx);
    }

    pub(super) fn missing(&mut self, ui: &mut Ui, win: &eframe::Frame) {
        let Page::Missing(mut f) = std::mem::replace(&mut self.page, Page::Ready) else { return };
        let was = self.settings.folder.clone().unwrap_or_default();
        title(ui, "Your car's records are not where they were", "JagViewer looked in this folder and found nothing:");
        ui.label(RichText::new(was.display().to_string()).strong());
        ui.add_space(6.);
        ui.label("If it is on a removable or shared drive, connect it or let it finish syncing, then look again.");
        ui.add_space(6.);
        let again = ui.button("Look again").clicked();
        ui.add_space(18.);
        ui.label(RichText::new("If the folder has moved, show where it is now:").color(pal().quiet));
        f.show(ui, win);
        let car = matches!(f.found(), Some(Found::Car(_) | Found::Damaged));
        if f.path().is_some() && !car {
            ui.label("There is no car in that folder.");
        }
        let open = ui.add_enabled(car, egui::Button::new("Open this folder")).clicked();
        ui.add_space(18.);
        let fresh = ui.button("Set up a new car").clicked();
        let dir = if again { Some(was) } else if open { f.path().map(Path::to_owned) } else { None };
        self.page = match dir {
            Some(d) if Store::look_in(&d) != Found::Nothing => {
                self.store = Store::open_in(&d);
                self.settings.folder = Some(d.clone());
                self.save_settings();
                self.settled(ui.ctx());
                if self.store.details().is_some() { Page::Ready } else { Page::Setup(Box::new(Setup::new(&d))) }
            }
            _ if fresh => Page::Setup(Box::new(Setup::another(&crate::settings::Settings::usual_folder()))),
            _ => Page::Missing(f),
        };
        // There is no earlier car to go back to from here.
        if let (true, Page::Setup(s)) = (fresh, &mut self.page) {
            s.another = false;
            self.store = Store::open_in(&crate::settings::Settings::usual_folder());
        }
    }

    /// The car's name and plate under the picture of it.
    pub(super) fn signature(&self, ui: &mut Ui, area: Rect) {
        let d = self.details();
        if !matches!(self.page, Page::Setup(_)) || (d.name.is_empty() && d.plate.is_empty()) {
            return;
        }
        let at = Rect::from_min_max(egui::pos2(area.left() + 20., area.bottom() - 120.), area.max - vec2(20., 18.));
        let mut ui = ui.new_child(egui::UiBuilder::new().id_salt("signature").max_rect(at).layout(Layout::top_down(Align::Center)));
        ui.add(egui::Label::new(RichText::new(&d.name).font(heading(34.))).truncate().selectable(false));
        if !d.plate.is_empty() {
            ui.add_space(4.);
            plate(&mut ui, &d.plate, 22.);
        }
    }

    /// Theme and text size, shared by Setup and Preferences.
    pub(super) fn looks_of_app(&mut self, ui: &mut Ui) {
        let was = self.settings.clone();
        ui.label(RichText::new("Background").color(pal().quiet));
        choice(ui, &mut self.settings.light, &[(false, "Dark"), (true, "Light")]);
        ui.add_space(6.);
        ui.label(RichText::new("Text size").color(pal().quiet));
        choice(ui, &mut self.settings.size, &crate::settings::Settings::SIZES);
        if self.settings != was {
            self.restyle(ui.ctx());
            self.save_settings();
        }
    }
}

fn title(ui: &mut Ui, text: &str, about: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(heading(28.))).wrap());
    ui.label(RichText::new(about).color(pal().quiet));
    ui.add_space(14.);
}

