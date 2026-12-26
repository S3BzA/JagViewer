//! The window: search and inventory, the car, and the details of whatever is selected.

mod prefs;
mod setup;
#[cfg(test)]
pub use {prefs::FolderField, setup::PAINTS};

use crate::camera::{Camera, VIEWS, corners, parts_under, wire_under};
use crate::model::{Car, End, Kind, System, cable_colours, cable_name};
use crate::parts::wiring::CIRCUITS;
use crate::render::{Display, Frame, Look, Renderer};
use crate::script::{Script, Step};
use crate::settings::{ColourBy, Settings};
use crate::store::{Details, Found, Status, Store};
use crate::theme::{self, INK, heading, ink, line_shade, pal, rgb};
use eframe::egui::{self, Align, Align2, Color32, FontId, Key, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use eframe::{egui_glow, glow};
use glam::{Vec2, Vec3};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    Nothing,
    Part(usize),
    Wire(usize),
    Circuit(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Car,
    Inventory,
    Wiring,
}

/// Options from the command line, used to check the program's own drawing.
#[derive(Default)]
pub struct Launch {
    pub script: Script,
    pub select: Option<String>,
    pub circuit: Option<String>,
    pub search: Option<String>,
    pub view: Option<String>,
    pub tab: Option<String>,
    pub display: Option<String>,
    pub colour: Option<String>,
    pub isolate: bool,
    pub focus: bool,
    pub wires: bool,
    pub hide: Vec<String>,
}

pub struct App {
    car: Arc<Car>,
    store: Store,
    renderer: Option<Arc<Mutex<Renderer>>>,
    trouble: Option<String>,
    gl: Arc<glow::Context>,
    cam: Camera,
    goal: Option<Camera>,
    aspect: f32,
    pub pick: Pick,
    history: Vec<Pick>,
    hover: Pick,
    query: String,
    focus_search: bool,
    tab: Tab,
    layer: Vec<bool>,
    hidden: HashSet<usize>,
    isolate: bool,
    wires: bool,
    display: Display,
    colour: ColourBy,
    stale: bool,
    /// Where the last click landed and which of the stacked parts it chose.
    last_click: Option<(egui::Pos2, usize)>,
    under: Vec<usize>,
    filter_system: Option<System>,
    filter_status: Option<Status>,
    /// Circuit listed on the wiring page.
    circuit: Option<usize>,
    changed: Option<Instant>,
    script: Script,
    settings: Settings,
    settings_file: PathBuf,
    /// A problem with the preferences, as opposed to the car's own file.
    trouble_saving: Option<String>,
    page: Page,
    prefs: Option<prefs::Prefs>,
    /// Shape of the view, and the distance that suits it, while the car turns during Setup.
    turn: (f32, f32),
    /// Go back to the whole car once the view has its new shape.
    reframe: bool,
    /// The window title as last set.
    title: String,
    /// Width of the details panel when it was last drawn.
    right_width: f32,
}

enum Page {
    Ready,
    Setup(Box<setup::Setup>),
    /// The folder the car was in is not there, or is empty.
    Missing(prefs::FolderField),
}

fn unit(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| v as f32 / 255.)
}

/// A number plate of the period: white on black.
fn plate(ui: &mut Ui, text: &str, size: f32) -> egui::Response {
    let words = ui.painter().layout_no_wrap(text.to_uppercase(), heading(size), Color32::from_rgb(236, 236, 230));
    let (r, resp) = ui.allocate_exact_size(words.size() + vec2(size * 0.9, size * 0.35), Sense::hover());
    ui.painter().rect(r, 3., Color32::from_rgb(12, 12, 12), Stroke::new(1., Color32::from_gray(150)), StrokeKind::Inside);
    ui.painter().galley(r.center() - words.size() / 2., words, Color32::WHITE);
    resp
}

/// A dot, filled for anything started and hollow for "to do".
fn status_dot(ui: &mut Ui, s: Status) {
    let (r, resp) = ui.allocate_exact_size(vec2(12., 16.), Sense::hover());
    let c = ink(s.rgb());
    if s == Status::ToDo {
        ui.painter().circle_stroke(r.center(), 3.8, Stroke::new(1.4, c));
    } else {
        ui.painter().circle_filled(r.center(), 4.6, c);
    }
    resp.on_hover_text(s.label());
}

/// A short length of cable in its real colours.
fn cable(ui: &mut Ui, code: &str, w: f32) {
    let (r, resp) = ui.allocate_exact_size(vec2(w, 16.), Sense::hover());
    let bar = Rect::from_center_size(r.center(), vec2(w, 8.));
    let (main, tracer) = cable_colours(code);
    let p = ui.painter();
    p.rect_filled(bar, 4., rgb(main));
    if let Some(t) = tracer {
        let mut x = bar.left() + 5.;
        while x + 6. < bar.right() {
            p.rect_filled(Rect::from_min_size(egui::pos2(x, bar.top() + 2.5), vec2(6., 3.)), 1., rgb(t));
            x += 11.;
        }
    }
    p.rect_stroke(bar, 4., Stroke::new(1., Color32::from_gray(130)), StrokeKind::Outside);
    resp.on_hover_text(cable_name(code));
}

/// One selectable line of text with room at the left for a marker.
fn row(ui: &mut Ui, selected: bool, marker: impl FnOnce(&mut Ui), text: &str, extra: &str) -> egui::Response {
    let id = ui.next_auto_id();
    let h = 25.;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let fill = if selected { pal().select } else if resp.hovered() { pal().raised } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(rect, 3., fill);
    let mut inner = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect.shrink2(vec2(6., 0.))).layout(Layout::left_to_right(Align::Center)));
    inner.spacing_mut().item_spacing.x = 8.;
    marker(&mut inner);
    if !extra.is_empty() {
        inner.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(extra).size(12.).color(if selected { pal().text } else { pal().quiet })).selectable(false));
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(text).truncate().selectable(false)));
        });
    } else {
        inner.add(egui::Label::new(text).truncate().selectable(false));
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, text));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Give a table the whole width, or `least` with a sideways scroll bar when there is less.
fn with_width(ui: &mut Ui, least: f32, add: impl FnOnce(&mut Ui, f32)) {
    let wide = ui.available_width();
    if wide >= least {
        return add(ui, wide);
    }
    egui::ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
        ui.set_width(least);
        add(ui, least);
    });
}

/// A heading with buttons at the right, or below it when there is no room beside it.
/// Gives back which button was clicked.
pub fn head_with_buttons(ui: &mut Ui, text: &str, buttons: &[(&str, &str)]) -> Option<usize> {
    let pad = ui.spacing().button_padding;
    let gap = ui.spacing().item_spacing.x;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let words = |t: &str, f: FontId| ui.painter().layout_no_wrap(t.into(), f, pal().quiet).size();
    let beside: f32 = buttons.iter().map(|b| words(b.0, font.clone()).x + 2. * pad.x + gap).sum();
    let high = words(text, font.clone()).y + 2. * pad.y;
    let fits = words(text, heading(15.)).x + beside <= ui.available_width();
    let mut clicked = None;
    let mut put = |ui: &mut Ui, k: usize| {
        let b = ui.button(buttons[k].0);
        if (if buttons[k].1.is_empty() { b } else { b.on_hover_text(buttons[k].1) }).clicked() {
            clicked = Some(k);
        }
    };
    let title = egui::Label::new(RichText::new(text).font(heading(15.)).color(pal().quiet)).truncate().selectable(false);
    ui.scope(|ui| {
        // Every row starts at its full height, which keeps the heading level with the buttons.
        ui.spacing_mut().interact_size.y = high.max(26.);
        if fits {
            ui.horizontal(|ui| {
                ui.add(title);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| (0..buttons.len()).rev().for_each(|k| put(ui, k)));
            });
        } else {
            ui.add(title);
            ui.horizontal_wrapped(|ui| (0..buttons.len()).for_each(|k| put(ui, k)));
        }
    });
    clicked
}

/// The button that opens and closes a side panel: a little window with that side filled in.
fn side_button(ui: &mut Ui, right: bool, open: bool, name: &str, key: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(32., 28.), Sense::click());
    let live = ui.is_enabled();
    let c = if !live { pal().quiet.gamma_multiply(0.5) } else if resp.hovered() || open { pal().text } else { pal().quiet };
    if live && resp.hovered() {
        ui.painter().rect_filled(r, 4., pal().hovered);
    }
    let window = Rect::from_center_size(r.center(), vec2(18., 14.));
    let mut side = window;
    if right { side.min.x = window.right() - 7. } else { side.max.x = window.left() + 7. }
    if open && live {
        ui.painter().rect_filled(side, 2., c);
    }
    let edge = if right { side.left() } else { side.right() };
    ui.painter().vline(edge, window.y_range(), Stroke::new(1.3, c));
    ui.painter().rect_stroke(window, 2.5, Stroke::new(1.3, c), StrokeKind::Inside);
    let tip = format!("{} the {name}. Key {key}", if open { "Hide" } else { "Show" });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, live, open, &tip));
    resp.on_hover_text(tip).on_disabled_hover_text("The parts list is on the Car page").on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn section(ui: &mut Ui, text: &str) {
    ui.add_space(12.);
    ui.label(RichText::new(text).font(heading(15.)).color(pal().quiet));
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, launch: Launch) -> App {
        let settings_file = Settings::file();
        let (settings, trouble_saving) = Settings::load(&settings_file);
        let folder = settings.folder.clone().unwrap_or_else(Settings::usual_folder);
        let store = Store::open_in(&folder);
        theme::fonts(&cc.egui_ctx);
        let page = if store.details().is_some() {
            Page::Ready
        } else if settings.folder.is_some() && Store::look_in(&folder) == Found::Nothing {
            Page::Missing(prefs::FolderField::default())
        } else {
            Page::Setup(Box::new(setup::Setup::new(&folder)))
        };
        let car = Arc::new(Car::build());
        let gl = cc.gl.clone().expect("the glow backend always provides a context");
        let (renderer, trouble) = match Renderer::new(&gl, &car) {
            Ok(r) => (Some(Arc::new(Mutex::new(r))), None),
            Err(e) => (None, Some(format!("The 3D view could not start: {e}. It needs a graphics driver with OpenGL 3.3."))),
        };
        let (_, yaw, pitch) = VIEWS[0];
        let mut app = App {
            cam: Camera { target: Vec3::ZERO, yaw: yaw.to_radians(), pitch: pitch.to_radians(), dist: 9000. },
            car,
            store,
            renderer,
            trouble,
            gl,
            goal: None,
            aspect: 1.6,
            pick: Pick::Nothing,
            history: vec![],
            hover: Pick::Nothing,
            query: launch.search.unwrap_or_default(),
            focus_search: false,
            tab: Tab::Car,
            layer: vec![true; System::ALL.len()],
            hidden: HashSet::new(),
            isolate: launch.isolate,
            wires: launch.wires,
            display: settings.display,
            colour: settings.colour,
            stale: true,
            last_click: None,
            under: vec![],
            filter_system: None,
            filter_status: None,
            circuit: None,
            changed: None,
            script: launch.script,
            settings,
            settings_file,
            trouble_saving,
            page,
            prefs: None,
            turn: (0., 0.),
            reframe: false,
            title: String::new(),
            right_width: 340.,
        };
        app.restyle(&cc.egui_ctx);
        app.cam = app.whole_car(yaw, pitch);
        for h in &launch.hide {
            if let Some(i) = System::ALL.iter().position(|s| s.label().to_lowercase().starts_with(&h.to_lowercase())) {
                app.layer[i] = false;
            }
        }
        match launch.tab.as_deref() {
            Some("inventory") => app.tab = Tab::Inventory,
            Some("wiring") => app.tab = Tab::Wiring,
            _ => {}
        }
        match launch.display.as_deref() {
            Some("outline") => app.display = Display::Outline,
            Some("solid") => app.display = Display::Solid,
            _ => {}
        }
        match launch.colour.as_deref() {
            Some("progress") => app.colour = ColourBy::Progress,
            Some("plain") => app.colour = ColourBy::Plain,
            _ => {}
        }
        if let Some(i) = launch.circuit.and_then(|c| CIRCUITS.iter().position(|x| x.to_lowercase().starts_with(&c.to_lowercase()))) {
            app.select(Pick::Circuit(i));
        }
        if let Some(i) = launch.select.and_then(|s| app.car.find(&s)) {
            app.pick = Pick::Part(i);
        }
        if let Some(&(_, y, p)) = launch.view.and_then(|n| VIEWS.iter().find(|v| v.0.to_lowercase().starts_with(&n.to_lowercase()))) {
            app.cam = app.whole_car(y, p);
        }
        if launch.focus {
            app.focus();
            app.cam = app.goal.take().unwrap_or(app.cam);
        }
        app
    }

    /// The car's details, including any still being typed in during Setup.
    fn details(&self) -> Details {
        match &self.page {
            Page::Setup(s) => s.details.clone(),
            _ => self.store.details().cloned().unwrap_or_default(),
        }
    }

    fn paint(&self) -> Option<[u8; 3]> {
        match &self.page {
            Page::Setup(s) => s.details.paint.as_ref().map(|p| p.rgb),
            _ => self.store.details()?.paint.as_ref().map(|p| p.rgb),
        }
    }

    /// Body panels take the colour of the owner's own car.
    fn system_rgb(&self, s: System) -> [u8; 3] {
        self.paint().filter(|_| s == System::Body).unwrap_or(s.rgb())
    }

    /// Put changed preferences or paint to use.
    fn restyle(&mut self, ctx: &egui::Context) {
        theme::apply(ctx, &self.settings, self.paint());
        self.stale = true;
    }

    fn save_settings(&mut self) {
        self.trouble_saving = self.settings.save(&self.settings_file).err();
    }

    fn whole_car(&self, yaw: f32, pitch: f32) -> Camera {
        let points = self.car.parts.iter().flat_map(|p| p.mesh.lines.iter().map(|l| l[0]));
        Camera::framing(Vec3::new(-1475., 580., 0.), points, yaw.to_radians(), pitch.to_radians(), self.aspect)
    }

    /// Bring the selection to the middle, keeping enough round it to see where it sits.
    fn focus(&mut self) {
        let car = &self.car;
        let boxed = |ids: &mut dyn Iterator<Item = usize>| {
            ids.fold(None::<(Vec3, Vec3)>, |b, i| {
                let p = &car.parts[i];
                Some(b.map_or((p.lo, p.hi), |(l, h)| (l.min(p.lo), h.max(p.hi))))
            })
        };
        let wire_ends = |w: usize| [&car.wires[w].from, &car.wires[w].to].into_iter().filter_map(End::part).collect::<Vec<_>>();
        let found = match self.pick {
            Pick::Nothing => None,
            Pick::Part(i) => boxed(&mut std::iter::once(i)),
            Pick::Wire(w) => boxed(&mut wire_ends(w).into_iter()),
            Pick::Circuit(c) => boxed(&mut (0..car.wires.len()).filter(|&w| car.wires[w].circuit == CIRCUITS[c]).flat_map(wire_ends)),
        };
        let Some((lo, hi)) = found else { return };
        let framed = |least: f32| {
            let grow = ((Vec3::splat(least) - (hi - lo)) * 0.5).max(Vec3::ZERO);
            Camera::framing((lo + hi) * 0.5, corners(lo - grow, hi + grow), self.cam.yaw, self.cam.pitch, self.aspect)
        };
        // Asked for again from the same place, fill the view with it.
        let wide = framed(1150.);
        let there = self.cam.target.distance(wide.target) < 1. && self.cam.dist <= wide.dist * 1.01;
        self.goal = Some(if there { framed(0.) } else { wide });
    }

    pub fn select(&mut self, p: Pick) {
        if self.pick == p {
            return;
        }
        if self.pick != Pick::Nothing {
            self.history.push(self.pick);
            if self.history.len() > 50 {
                self.history.remove(0);
            }
        }
        if let Pick::Circuit(c) = p {
            self.circuit = Some(c);
        }
        self.pick = p;
        self.stale = true;
        if p == Pick::Nothing {
            self.isolate = false;
        }
    }

    fn go_to(&mut self, p: Pick) {
        self.select(p);
        self.tab = Tab::Car;
        self.focus();
    }

    /// Parts chosen outright, parts connected to them, and wires to light up.
    fn highlighted(&self) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
        let ends = |w: usize| [&self.car.wires[w].from, &self.car.wires[w].to].into_iter().filter_map(End::part);
        match self.pick {
            Pick::Nothing => (vec![], vec![], vec![]),
            Pick::Part(i) => {
                let wires: Vec<usize> = self.car.wires_on(i).collect();
                let mut near: Vec<usize> = self.car.joined(i).into_iter().map(|j| j.0).collect();
                near.extend(wires.iter().flat_map(|&w| ends(w)).filter(|&p| p != i));
                (vec![i], near, wires)
            }
            Pick::Wire(w) => (vec![], ends(w).collect(), vec![w]),
            Pick::Circuit(c) => {
                let wires: Vec<usize> = (0..self.car.wires.len()).filter(|&w| self.car.wires[w].circuit == CIRCUITS[c]).collect();
                (vec![], wires.iter().flat_map(|&w| ends(w)).collect(), wires)
            }
        }
    }

    fn shown(&self, i: usize) -> bool {
        let p = &self.car.parts[i];
        if self.isolate && self.pick != Pick::Nothing {
            let (a, b, _) = self.highlighted();
            return a.contains(&i) || b.contains(&i);
        }
        self.layer[p.system as usize] && !self.hidden.contains(&i)
    }

    fn base_colour(&self, i: usize) -> [u8; 3] {
        let p = &self.car.parts[i];
        match self.colour {
            _ if matches!(self.page, Page::Setup(_)) => self.system_rgb(p.system),
            ColourBy::System => self.system_rgb(p.system),
            ColourBy::Progress => self.store.status(&p.id).rgb(),
            ColourBy::Plain => [206, 208, 192],
        }
    }

    fn looks(&self) -> Vec<Look> {
        let (main, near, lit) = self.highlighted();
        let any = self.pick != Pick::Nothing;
        let shown: Vec<bool> = (0..self.car.parts.len()).map(|i| self.shown(i)).collect();
        let of = |c: Color32| unit([c.r(), c.g(), c.b()]);
        let signal = of(pal().signal);
        let gold = of(pal().gold);
        let towards = if pal().light { 0. } else { 0.5 };
        let mut out: Vec<Look> = (0..self.car.parts.len())
            .map(|i| {
                let fill = self.base_colour(i);
                let base = of(line_shade(fill));
                let fill = unit(fill);
                let hover = self.hover == Pick::Part(i);
                let with = |c: [f32; 3], a: f32| [c[0], c[1], c[2], a];
                if main.contains(&i) {
                    Look { line: with(signal, 1.), width: 1.9, on_top: true, glow: 0.24, fill: signal, visible: true, tracer: None }
                } else if near.contains(&i) {
                    Look { line: with(gold, if hover { 1. } else { 0.74 }), width: if hover { 1.8 } else { 1.1 }, on_top: true, glow: 0.05, fill: gold, visible: true, tracer: None }
                } else {
                    // The big see-through skins would otherwise drown the machinery inside them.
                    let strength = match (any, self.display) {
                        (true, Display::SeeThrough) => 0.17,
                        (true, _) => 0.34,
                        (false, Display::SeeThrough) => 0.55,
                        (false, Display::Outline) => 0.95,
                        (false, Display::Solid) => 0.8,
                    };
                    let line = if hover { with(base.map(|c| c * 0.5 + towards), 1.) } else { with(base, strength) };
                    Look { line, width: if hover { 1.7 } else { 0.9 }, on_top: hover, glow: if hover { 0.06 } else { 0. }, fill, visible: shown[i], tracer: None }
                }
            })
            .collect();
        for (w, wire) in self.car.wires.iter().enumerate() {
            let (c, t) = cable_colours(wire.code);
            let (c, t) = (unit(c), t.map(unit));
            let bright = lit.contains(&w) || self.hover == Pick::Wire(w);
            let single = self.pick == Pick::Wire(w);
            let visible = bright || (self.wires && !(self.isolate && any));
            let a = if bright { 1. } else if any { 0.14 } else { 0.8 };
            let width = if single || self.hover == Pick::Wire(w) { 4.2 } else if bright { 2.8 } else { 1.5 };
            out.push(Look { line: [c[0], c[1], c[2], a], width, visible, tracer: t, ..Look::default() });
        }
        out
    }

    fn set_status(&mut self, i: usize, s: Status) {
        self.store.set(&self.car.parts[i].id, |r| r.status = s);
        self.touched();
    }

    fn touched(&mut self) {
        self.changed = Some(Instant::now());
        self.stale = true;
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if !matches!(self.page, Page::Ready) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Comma)) {
            self.toggle_prefs();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
            self.focus_search = true;
            if self.tab == Tab::Car && !self.settings.left {
                self.flip_panel(false);
            }
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let hit = |k: Key| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any());
        for (n, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7].into_iter().enumerate() {
            if hit(k) {
                self.goal = Some(self.whole_car(VIEWS[n].1, VIEWS[n].2));
            }
        }
        if hit(Key::Escape) && self.prefs.is_some() {
            self.toggle_prefs();
        } else if hit(Key::Escape) {
            self.select(Pick::Nothing);
        }
        if hit(Key::F) {
            self.focus();
        }
        if hit(Key::W) {
            self.wires ^= true;
            self.stale = true;
        }
        if hit(Key::I) && self.pick != Pick::Nothing {
            self.isolate ^= true;
            self.stale = true;
        }
        if hit(Key::Backspace) {
            self.back();
        }
        if hit(Key::L) && self.tab == Tab::Car {
            self.flip_panel(false);
        }
        if hit(Key::R) {
            self.flip_panel(true);
        }
        if let (true, Pick::Part(i)) = (hit(Key::H), self.pick) {
            self.hide(i);
        }
    }

    /// Open or close a side panel, and keep it that way for next time.
    fn flip_panel(&mut self, right: bool) {
        let side = if right { &mut self.settings.right } else { &mut self.settings.left };
        *side ^= true;
        self.save_settings();
    }

    fn retitle(&mut self, ctx: &egui::Context) {
        let d = self.details();
        let title = if d.name.is_empty() { "JagViewer".into() } else { format!("{} - JagViewer", d.name) };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// The owner's car, shown whenever no part is selected.
    fn home_card(&mut self, ui: &mut Ui) {
        let d = self.details();
        if d == Details::default() {
            if ui.button("Name your Jaguar").clicked() {
                self.prefs = Some(prefs::Prefs::new(prefs::Tab::Car));
            }
            ui.add_space(10.);
            return;
        }
        ui.add(egui::Label::new(RichText::new(if d.name.is_empty() { "My Jaguar" } else { &d.name }).font(heading(26.))).wrap());
        if !d.plate.is_empty() {
            plate(ui, &d.plate, 19.);
        }
        let paint = d.paint.as_ref().map_or("", |p| &p.name);
        let line = [d.year.as_str(), paint].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        ui.horizontal_wrapped(|ui| {
            if let Some(p) = &d.paint {
                let (r, _) = ui.allocate_exact_size(vec2(14., 18.), Sense::hover());
                ui.painter().rect(Rect::from_center_size(r.center(), vec2(13., 13.)), 3., rgb(p.rgb), Stroke::new(1., pal().quiet), StrokeKind::Inside);
            }
            ui.label(if line.is_empty() { "Jaguar 3.4 litre".into() } else { format!("{line}. Jaguar 3.4 litre") });
        });
        if !d.owner.is_empty() {
            ui.label(RichText::new(format!("Restoration by {}", d.owner)).color(pal().quiet));
        }
        ui.add_space(14.);
    }

    fn back(&mut self) {
        if let Some(p) = self.history.pop() {
            self.pick = p;
            self.stale = true;
        }
    }

    fn hide(&mut self, i: usize) {
        self.hidden.insert(i);
        self.select(Pick::Nothing);
        self.stale = true;
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            let d = self.details();
            let wide = ui.available_width();
            let there = self.tab == Tab::Car;
            if ui.add_enabled_ui(there, |ui| side_button(ui, false, self.settings.left && there, "parts list", "L")).inner {
                self.flip_panel(false);
            }
            let name = if d.name.is_empty() { "JagViewer" } else { &d.name };
            ui.scope(|ui| {
                ui.set_max_width((wide * 0.24).max(150.));
                ui.add(egui::Label::new(RichText::new(name).font(heading(21.))).truncate().selectable(false));
            });
            if !d.plate.is_empty() && wide > 1050. {
                plate(ui, &d.plate, 14.);
            }
            ui.add_space(14.);
            for (t, name) in [(Tab::Car, "Car"), (Tab::Inventory, "Inventory"), (Tab::Wiring, "Wiring")] {
                let on = self.tab == t;
                let b = egui::Button::new(RichText::new(name).font(heading(15.)).color(if on { pal().back } else { pal().text })).fill(if on { pal().text } else { pal().panel });
                if ui.add(b).clicked() {
                    self.tab = t;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if side_button(ui, true, self.settings.right, "details", "R") {
                    self.flip_panel(true);
                }
                if ui.button("Preferences").on_hover_text("Your car, the look of the program and where files are kept. Ctrl and comma").clicked() {
                    self.toggle_prefs();
                }
                ui.add_space(6.);
                let total = self.car.parts.len();
                let count = |s: Status| self.car.parts.iter().filter(|p| self.store.status(&p.id) == s).count();
                ui.label(RichText::new(format!("{} of {total} fitted", count(Status::Fitted))).color(pal().quiet));
                let (r, resp) = ui.allocate_exact_size(vec2(if wide > 1150. { 190. } else { 90. }, 10.), Sense::hover());
                ui.painter().rect_filled(r, 5., pal().raised);
                let mut x = r.left();
                let mut tip = String::new();
                for s in Status::ALL.into_iter().rev() {
                    let w = r.width() * count(s) as f32 / total as f32;
                    if s != Status::ToDo && w > 0. {
                        ui.painter().rect_filled(Rect::from_min_size(egui::pos2(x, r.top()), vec2(w.max(2.), r.height())), 2., rgb(s.rgb()));
                        x += w;
                    }
                    tip += &format!("{}: {}\n", s.label(), count(s));
                }
                resp.on_hover_text(tip.trim_end());
            });
        });
    }

    fn search_box(&mut self, ui: &mut Ui, hint: &'static str) {
        let edit = egui::TextEdit::singleline(&mut self.query)
            .hint_text(hint)
            .background_color(if self.tab == Tab::Car { pal().back } else { pal().raised })
            .margin(Margin::symmetric(10, 7))
            .desired_width(f32::INFINITY);
        let r = ui.add(edit);
        if std::mem::take(&mut self.focus_search) {
            r.request_focus();
            // Select what is there, so typing replaces it.
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), r.id).unwrap_or_default();
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(self.query.chars().count()));
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), r.id);
        }
        if self.tab != Tab::Wiring && r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            if let (false, Some(&first)) = (self.query.trim().is_empty(), self.car.search(&self.query).first()) {
                self.go_to(Pick::Part(first));
            }
        }
        if (r.has_focus() || r.lost_focus()) && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.query.clear();
        }
    }

    fn part_row(&mut self, ui: &mut Ui, i: usize, extra: &str) {
        let car = self.car.clone();
        let p = &car.parts[i];
        let status = self.store.status(&p.id);
        let hot = self.pick == Pick::Part(i);
        let r = row(ui, hot, |ui| status_dot(ui, status), &p.name, extra);
        if r.clicked() {
            self.go_to(Pick::Part(i));
        }
        if r.hovered() && self.hover != Pick::Part(i) {
            self.hover = Pick::Part(i);
            self.stale = true;
        }
    }

    fn left(&mut self, ui: &mut Ui) {
        ui.add_space(4.);
        self.search_box(ui, "Search parts, e.g. fuel pump");
        ui.add_space(4.);
        if !self.query.trim().is_empty() {
            let hits = self.car.search(&self.query);
            ui.horizontal(|ui| {
                ui.label(RichText::new(match hits.len() { 1 => "1 part".into(), n => format!("{n} parts") }).color(pal().quiet));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Clear").clicked() {
                        self.query.clear();
                    }
                });
            });
            if hits.is_empty() {
                ui.label("No part matches. Try one word, such as \"pump\" or \"hose\".");
            }
            egui::ScrollArea::vertical().id_salt("hits").auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.;
                for i in hits {
                    let s = self.car.parts[i].system.label();
                    self.part_row(ui, i, s);
                }
            });
            return;
        }
        match head_with_buttons(ui, "Parts by system", &[("Hide all", "Then tick only the systems you want to see"), ("Show all", "")]) {
            Some(0) => {
                self.layer.fill(false);
                self.stale = true;
            }
            Some(_) => {
                self.layer.fill(true);
                self.hidden.clear();
                self.isolate = false;
                self.stale = true;
            }
            None => {}
        }
        egui::ScrollArea::vertical().id_salt("tree").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            for (k, &s) in System::ALL.iter().enumerate() {
                let ids: Vec<usize> = (0..self.car.parts.len()).filter(|&i| self.car.parts[i].system == s).collect();
                let done = ids.iter().filter(|&&i| self.store.status(&self.car.parts[i].id) == Status::Fitted).count();
                let id = ui.make_persistent_id(("system", k));
                let mut open = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
                let on = self.layer[k];
                let head = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.;
                    if ui.add(egui::Checkbox::without_text(&mut self.layer[k])).on_hover_text("Show or hide on the car").changed() {
                        self.stale = true;
                    }
                    let extra = if done > 0 { format!("{done}/{}", ids.len()) } else { ids.len().to_string() };
                    row(ui, false, |ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(10., 16.), Sense::hover());
                        let c = ink(self.system_rgb(s));
                        ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(9., 9.)), 2., if on { c } else { c.gamma_multiply(0.3) });
                    }, s.label(), &extra)
                });
                if head.inner.clicked() {
                    open.toggle(ui);
                }
                open.show_body_unindented(ui, |ui| {
                    ui.indent(("in", k), |ui| {
                        for i in ids {
                            let q = self.car.parts[i].qty;
                            self.part_row(ui, i, &if q > 1 { format!("x{q}") } else { String::new() });
                        }
                    });
                });
            }
        });
    }

    fn viewport(&mut self, ui: &mut Ui) {
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0., pal().back);
        if let Some(t) = &self.trouble {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, t, FontId::proportional(15.), pal().text);
            return;
        }
        let aspect = rect.width() / rect.height().max(1.);
        if (aspect - self.aspect).abs() > 0.001 {
            // Keep the car filling the window until the user has moved the camera.
            let first = self.cam == self.whole_car(self.cam.yaw.to_degrees(), self.cam.pitch.to_degrees());
            self.aspect = aspect;
            if first {
                self.cam = self.whole_car(self.cam.yaw.to_degrees(), self.cam.pitch.to_degrees());
            }
        }
        if std::mem::take(&mut self.reframe) {
            self.goal = Some(self.whole_car(VIEWS[0].1, VIEWS[0].2));
        }
        self.steer(ui, rect, &resp);
        let setup = !matches!(self.page, Page::Ready);
        if setup {
            // The car turns slowly while its owner describes it.
            if self.turn.0 != self.aspect {
                // Far enough back for the car to fit when it is side on.
                let side = self.whole_car(90., 16.);
                self.turn = (self.aspect, side.dist);
                self.cam.target = side.target;
                self.cam.pitch = side.pitch;
            }
            self.cam.dist = self.turn.1;
            if !resp.dragged() {
                self.cam.yaw += ui.input(|i| i.stable_dt).min(0.05) * 0.16;
            }
            ui.ctx().request_repaint();
        } else {
            self.point(ui, rect, &resp);
        }

        if let Some(goal) = self.goal {
            let dt = ui.input(|i| i.stable_dt).min(0.05);
            if !self.cam.ease(&goal, 1. - (-dt * 9.).exp()) {
                self.goal = None;
            }
            ui.ctx().request_repaint();
        }
        let renderer = self.renderer.clone().expect("checked above");
        if std::mem::take(&mut self.stale) {
            renderer.lock().unwrap().set_looks(&self.gl, &self.looks());
        }
        let frame = Frame {
            mvp: self.cam.matrix(self.aspect),
            eye: self.cam.eye(),
            display: if setup { Display::Solid } else { self.display },
            background: unit([pal().back.r(), pal().back.g(), pal().back.b()]),
            shade: unit(if pal().light { [34, 40, 38] } else { [16, 22, 20] }),
            gain: if pal().light { 0.85 } else { 0.7 },
            halo: if pal().light { [0.34, 0.38, 0.36] } else { [0.86, 0.85, 0.78] },
            pixels_per_point: ui.ctx().pixels_per_point(),
        };
        ui.painter().add(egui::PaintCallback {
            rect,
            callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
                let v = info.viewport_in_pixels();
                renderer.lock().unwrap().paint(painter.gl(), [v.width_px as f32, v.height_px as f32], &frame);
            })),
        });
        if !setup {
            self.view_controls(ui, rect);
        }
    }

    fn steer(&mut self, ui: &Ui, rect: Rect, resp: &egui::Response) {
        let d = resp.drag_delta();
        let d = Vec2::new(d.x, d.y);
        let sideways = ui.input(|i| i.modifiers.shift) || resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Secondary);
        if resp.dragged() && d != Vec2::ZERO {
            self.goal = None;
            if sideways { self.cam.pan(d / rect.height()) } else { self.cam.orbit(d) }
        }
        if resp.contains_pointer() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let k = (-scroll * 0.0022).exp() / pinch;
            if k != 1. {
                self.goal = None;
                self.cam.zoom(k);
            }
        }
    }

    /// Hovering, clicking and the right-click list.
    fn point(&mut self, ui: &Ui, rect: Rect, resp: &egui::Response) {
        let was = self.hover;
        let at = resp.hover_pos().filter(|_| !resp.dragged() && resp.contains_pointer());
        let mut hits: Vec<usize> = vec![];
        let mut wire = None;
        if let Some(q) = at {
            let ndc = Vec2::new((q.x - rect.center().x) / rect.width() * 2., (rect.center().y - q.y) / rect.height() * 2.);
            let (o, d) = self.cam.ray(ndc, self.aspect);
            let (main, near, lit) = self.highlighted();
            let shown: Vec<bool> = (0..self.car.parts.len()).map(|i| self.shown(i) || main.contains(&i) || near.contains(&i)).collect();
            hits = parts_under(&self.car, o, d, |i| shown[i]);
            let any = self.pick != Pick::Nothing;
            let local = Vec2::new(q.x - rect.left(), q.y - rect.top());
            wire = wire_under(&self.car, self.cam.matrix(self.aspect), Vec2::new(rect.width(), rect.height()), local, 5., |w| {
                lit.contains(&w) || (self.wires && !any)
            });
            self.hover = wire.map(Pick::Wire).or(hits.first().map(|&i| Pick::Part(i))).unwrap_or(Pick::Nothing);
            // Point at the part a second click would choose when several are stacked up.
            if let (None, Some((p, n))) = (wire, self.last_click) {
                if p.distance(q) < 4. && !hits.is_empty() {
                    self.hover = Pick::Part(hits[n % hits.len()]);
                }
            }
        } else if !ui.ctx().is_pointer_over_egui() || resp.dragged() {
            self.hover = Pick::Nothing;
        }
        if resp.double_clicked() {
            // The first click of the two has already chosen the part.
            self.focus();
        } else if resp.clicked() {
            if let (Some(q), None) = (at, wire) {
                let n = match self.last_click {
                    Some((p, n)) if p.distance(q) < 4. && !hits.is_empty() => (n + 1) % hits.len(),
                    _ => 0,
                };
                self.last_click = Some((q, n));
                self.select(hits.get(n).map_or(Pick::Nothing, |&i| Pick::Part(i)));
            } else if let Some(w) = wire {
                self.select(Pick::Wire(w));
            }
        }
        if resp.secondary_clicked() {
            self.under = hits.clone();
        }
        let menu = self.under.clone();
        let opened = resp.context_menu(|ui| {
            ui.set_min_width(240.);
            ui.set_max_width(330.);
            ui.label(RichText::new(if menu.is_empty() { "Nothing here" } else { "Parts under the pointer" }).color(pal().quiet));
            egui::ScrollArea::vertical().max_height(380.).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.;
                for i in menu {
                    let p = self.car.clone();
                    if row(ui, self.pick == Pick::Part(i), |_| {}, &p.parts[i].name, p.parts[i].system.label()).clicked() {
                        self.select(Pick::Part(i));
                        ui.close();
                    }
                }
            });
        });
        if opened.is_none() && at.is_some() {
            if let Some(name) = self.pick_name(self.hover) {
                let more = hits.len().saturating_sub(1);
                resp.clone().on_hover_ui_at_pointer(|ui| {
                    ui.label(RichText::new(name).strong());
                    if more > 0 && wire.is_none() {
                        ui.label(RichText::new(format!("{more} more behind it. Click again to go deeper.")).size(12.).color(pal().quiet));
                    }
                });
            }
        }
        if was != self.hover {
            self.stale = true;
        }
    }

    fn pick_name(&self, p: Pick) -> Option<String> {
        match p {
            Pick::Nothing => None,
            Pick::Part(i) => Some(self.car.parts[i].name.clone()),
            Pick::Wire(w) => Some(self.wire_name(w)),
            Pick::Circuit(c) => Some(CIRCUITS[c].into()),
        }
    }

    fn wire_name(&self, w: usize) -> String {
        let wire = &self.car.wires[w];
        format!("{} to {}", self.end_name(&wire.from), self.end_name(&wire.to))
    }

    fn end_name(&self, e: &End) -> String {
        match e {
            End::Earth => "earth".into(),
            End::Part { part, terminal } if terminal.is_empty() => self.car.parts[*part].name.clone(),
            End::Part { part, terminal } => format!("{} [{terminal}]", self.car.parts[*part].name),
        }
    }

    fn view_controls(&mut self, ui: &mut Ui, rect: Rect) {
        // Gives back the space the buttons took, which is several rows when the view is narrow.
        let bar = |ui: &mut Ui, at: Rect, id: &str, add: &mut dyn FnMut(&mut Ui)| -> Rect {
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(at).layout(Layout::left_to_right(Align::Center).with_main_wrap(true)));
            child.spacing_mut().item_spacing = vec2(4., 4.);
            child.spacing_mut().button_padding = vec2(8., 4.);
            add(&mut child);
            child.min_rect()
        };
        let top = Rect::from_min_size(rect.min + vec2(12., 10.), vec2(rect.width() - 24., 30.));
        let views = bar(ui, top, "views", &mut |ui| {
            for (n, &(name, yaw, pitch)) in VIEWS.iter().enumerate() {
                if ui.button(name).on_hover_text(format!("Key {}", n + 1)).clicked() {
                    self.goal = Some(self.whole_car(yaw, pitch));
                }
            }
        });
        // With the details panel closed, the selection is still named, and opens it again.
        let name = if self.settings.right { None } else { self.pick_name(self.pick) };
        if let Some(name) = name {
            let at = Rect::from_min_size(egui::pos2(top.left(), views.bottom() + 8.), top.size());
            bar(ui, at, "picked", &mut |ui| {
                let b = egui::Button::new(RichText::new(&name).font(heading(16.))).truncate();
                if ui.add(b).on_hover_text("Show the details. Key R").clicked() {
                    self.flip_panel(true);
                }
            });
        }
        // The lower buttons stand on the bottom edge however many rows they need.
        let tall = ui.scope_id().with("low buttons");
        let height = ui.data(|d| d.get_temp::<f32>(tall)).unwrap_or(30.);
        let low = height + 10.;
        let bottom = Rect::from_min_size(egui::pos2(rect.left() + 12., rect.bottom() - low), vec2(rect.width() - 24., 30.));
        let looks = bar(ui, bottom, "looks", &mut |ui| {
            let mut changed = false;
            for (d, name, tip) in [
                (Display::SeeThrough, "See-through", "Every line, inside and out"),
                (Display::Outline, "Outline", "Hides lines behind panels"),
                (Display::Solid, "Solid", "Shaded surfaces"),
            ] {
                changed |= ui.selectable_value(&mut self.display, d, name).on_hover_text(tip).changed();
            }
            ui.add_space(10.);
            changed |= ui.selectable_label(self.wires, "Wiring").on_hover_text("Show every wire. Key W").clicked().then(|| self.wires ^= true).is_some();
            ui.add_space(10.);
            let mut c = self.colour;
            egui::ComboBox::from_id_salt("colour")
                .selected_text(match c { ColourBy::System => "Colour by system", ColourBy::Progress => "Colour by progress", ColourBy::Plain => "One colour" })
                .width(150.)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut c, ColourBy::System, "Colour by system");
                    ui.selectable_value(&mut c, ColourBy::Progress, "Colour by progress");
                    ui.selectable_value(&mut c, ColourBy::Plain, "One colour");
                });
            changed |= c != self.colour;
            self.colour = c;
            // Open the same way next time.
            if (self.display, self.colour) != (self.settings.display, self.settings.colour) {
                (self.settings.display, self.settings.colour) = (self.display, self.colour);
                self.save_settings();
            }
            let gone = self.hidden.len();
            if gone > 0 && ui.button(format!("Bring back {gone} hidden")).clicked() {
                self.hidden.clear();
                changed = true;
            }
            self.stale |= changed;
        });
        if (looks.height() - height).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tall, looks.height()));
            ui.ctx().request_repaint();
        }
        if self.colour == ColourBy::Progress {
            let mut y = rect.bottom() - low - 12.;
            for s in Status::ALL {
                ui.painter().circle_filled(egui::pos2(rect.left() + 20., y), 4.5, ink(s.rgb()));
                ui.painter().text(egui::pos2(rect.left() + 32., y), Align2::LEFT_CENTER, s.label(), FontId::proportional(13.), pal().text);
                y -= 20.;
            }
        }
    }

    fn right(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical().id_salt(("details", format!("{:?}", self.pick))).auto_shrink(false).show(ui, |ui| {
            ui.add_space(4.);
            match self.pick {
                Pick::Nothing => self.help(ui),
                Pick::Part(i) => self.part_details(ui, i),
                Pick::Wire(w) => self.wire_details(ui, w),
                Pick::Circuit(c) => self.circuit_details(ui, c),
            }
            ui.add_space(20.);
        });
    }

    fn help(&mut self, ui: &mut Ui) {
        self.home_card(ui);
        ui.label(RichText::new("Pick a part").font(heading(18.)));
        ui.label(format!("Click anything on the car, or {}. It lights up in orange, with everything it joins in gold.", if self.settings.left { "search for it on the left" } else { "press Ctrl and F to search" }));
        section(ui, "Moving around");
        egui::Grid::new("keys").num_columns(2).spacing(vec2(14., 6.)).show(ui, |ui| {
            for (k, v) in [
                ("Drag", "Turn the car"),
                ("Right drag", "Slide it sideways"),
                ("Wheel", "Zoom"),
                ("Click again", "Next part behind"),
                ("Right click", "List all parts there"),
                ("Double click", "Zoom to the part"),
                ("H", "Hide the part"),
                ("I", "Isolate it and what it joins"),
                ("W", "Wiring on or off"),
                ("1 to 7", "Fixed views"),
                ("L and R", "Side panels on or off"),
                ("Esc", "Clear the selection"),
            ] {
                ui.label(RichText::new(k).color(pal().gold));
                ui.label(v);
                ui.end_row();
            }
        });
        section(ui, "Circuits");
        ui.spacing_mut().item_spacing.y = 1.;
        for (c, name) in CIRCUITS.iter().enumerate() {
            let n = self.car.wires.iter().filter(|w| w.circuit == *name).count();
            if row(ui, false, |_| {}, name, &format!("{n} wires")).clicked() {
                self.go_to(Pick::Circuit(c));
            }
        }
        ui.spacing_mut().item_spacing.y = 6.;
        section(ui, "About the model");
        ui.label(RichText::new("Shapes are simplified. Sizes come from the published dimensions and the Haynes drawings. Parts marked \"position estimated\" are not located by the manual, so check them on the car.").color(pal().quiet));
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(!self.history.is_empty(), egui::Button::new("Back")).clicked() {
                self.back();
            }
            if ui.button("Zoom to").on_hover_text("Key F. Again to get closer").clicked() {
                self.tab = Tab::Car;
                self.focus();
            }
            if ui.selectable_label(self.isolate, "Isolate").on_hover_text("Hide everything it does not join. Key I").clicked() {
                self.isolate ^= true;
                self.tab = Tab::Car;
                self.stale = true;
            }
            if let Pick::Part(i) = self.pick {
                if ui.button("Hide").on_hover_text("Key H").clicked() {
                    self.hide(i);
                }
            }
            if ui.button("Close").clicked() {
                self.select(Pick::Nothing);
            }
        });
    }

    fn part_details(&mut self, ui: &mut Ui, i: usize) {
        let car = self.car.clone();
        let p = &car.parts[i];
        ui.label(RichText::new(p.system.label()).color(ink(self.system_rgb(p.system))));
        ui.label(RichText::new(&p.name).font(heading(23.)));
        ui.add_space(2.);
        self.toolbar(ui);
        ui.add_space(6.);
        if !p.about.is_empty() {
            ui.label(p.about);
        }
        ui.add_space(4.);
        egui::Grid::new("facts").num_columns(2).spacing(vec2(14., 5.)).show(ui, |ui| {
            let mut fact = |k: &str, v: String| {
                ui.label(RichText::new(k).color(pal().quiet));
                ui.add(egui::Label::new(v).wrap());
                ui.end_row();
            };
            fact("Where", p.place());
            if p.qty > 1 {
                fact("Quantity", if p.id.ends_with("_rh") || p.id.ends_with("_lh") { format!("{} on this side", p.qty) } else { p.qty.to_string() });
            }
            if p.page > 0 {
                fact("Haynes", format!("{}, page {}", p.figure, p.page));
            } else {
                fact("Haynes", "Not covered".into());
            }
        });
        if p.estimated {
            ui.label(RichText::new("Position estimated. Check it on the car.").color(pal().gold));
        }

        section(ui, "Progress");
        let now = self.store.status(&p.id);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4., 4.);
            for s in Status::ALL {
                let on = s == now;
                let b = egui::Button::new(RichText::new(s.label()).color(if on { INK } else { pal().text })).fill(if on { rgb(s.rgb()) } else { pal().raised });
                if ui.add(b).clicked() {
                    self.set_status(i, s);
                }
            }
        });
        let mut notes = self.store.notes(&p.id).to_owned();
        let edit = egui::TextEdit::multiline(&mut notes).hint_text("Notes: supplier, condition, what is missing").desired_rows(2).desired_width(f32::INFINITY).margin(Margin::same(8));
        if ui.add(edit).changed() {
            self.store.set(&p.id, |r| r.notes = notes);
            self.touched();
        }

        let joined = car.joined(i);
        if !joined.is_empty() {
            section(ui, "Joined to");
            ui.spacing_mut().item_spacing.y = 1.;
            let mut last: Option<Kind> = None;
            for (j, kind) in joined {
                if last != Some(kind) {
                    ui.add_space(4.);
                    ui.label(RichText::new(kind.label()).size(12.5).color(ink(kind.rgb())));
                    last = Some(kind);
                }
                self.part_row(ui, j, "");
            }
        }
        let wires: Vec<usize> = car.wires_on(i).collect();
        if !wires.is_empty() {
            section(ui, "Wires");
            ui.spacing_mut().item_spacing.y = 1.;
            for w in wires {
                self.wire_row(ui, w, Some(i));
            }
        }
    }

    /// A wire as seen from one of its ends, or as "from to" when no end is given.
    fn wire_row(&mut self, ui: &mut Ui, w: usize, seen_from: Option<usize>) {
        let car = self.car.clone();
        let wire = &car.wires[w];
        let text = match seen_from {
            Some(p) if wire.from.part() == Some(p) => format!("{}to {}", terminal(&wire.from), self.end_name(&wire.to)),
            Some(_) => format!("{}from {}", terminal(&wire.to), self.end_name(&wire.from)),
            None => self.wire_name(w),
        };
        let r = row(ui, self.pick == Pick::Wire(w), |ui| cable(ui, wire.code, 34.), &text, wire.code);
        if r.clicked() {
            self.select(Pick::Wire(w));
        }
        if r.hovered() && self.hover != Pick::Wire(w) {
            self.hover = Pick::Wire(w);
            self.stale = true;
        }
        r.on_hover_text(format!("{text}\n{}", cable_name(wire.code)));
    }

    fn wire_details(&mut self, ui: &mut Ui, w: usize) {
        let car = self.car.clone();
        let wire = &car.wires[w];
        ui.label(RichText::new("Wire").color(ink(System::Electrical.rgb())));
        ui.label(RichText::new(cable_name(wire.code)).font(heading(23.)));
        cable(ui, wire.code, 150.);
        ui.add_space(2.);
        self.toolbar(ui);
        section(ui, "Runs between");
        ui.spacing_mut().item_spacing.y = 1.;
        for e in [&wire.from, &wire.to] {
            match e {
                End::Part { part, terminal } => {
                    let extra = if terminal.is_empty() { String::new() } else { format!("terminal {terminal}") };
                    self.part_row(ui, *part, &extra);
                }
                End::Earth => {
                    row(ui, false, |_| {}, "Earth (the car body)", "");
                }
            }
        }
        ui.spacing_mut().item_spacing.y = 6.;
        if !wire.note.is_empty() {
            ui.add_space(4.);
            ui.label(wire.note);
        }
        section(ui, "Circuit");
        if row(ui, false, |_| {}, wire.circuit, "show it all").clicked() {
            let c = CIRCUITS.iter().position(|c| *c == wire.circuit).expect("listed circuit");
            self.go_to(Pick::Circuit(c));
        }
        ui.add_space(8.);
        ui.label(RichText::new("Haynes Fig 10.50, page 213. The colour is the original Lucas code, so check it against a car that has been rewired. The route follows the harness drawing on page 217.").size(12.5).color(pal().quiet));
    }

    fn circuit_details(&mut self, ui: &mut Ui, c: usize) {
        ui.label(RichText::new("Circuit").color(ink(System::Electrical.rgb())));
        ui.label(RichText::new(CIRCUITS[c]).font(heading(23.)));
        self.toolbar(ui);
        let wires: Vec<usize> = (0..self.car.wires.len()).filter(|&w| self.car.wires[w].circuit == CIRCUITS[c]).collect();
        section(ui, "Wires");
        ui.spacing_mut().item_spacing.y = 1.;
        for &w in &wires {
            self.wire_row(ui, w, None);
        }
        section(ui, "Units");
        let mut units: Vec<usize> = wires.iter().flat_map(|&w| [self.car.wires[w].from.part(), self.car.wires[w].to.part()]).flatten().collect();
        units.sort();
        units.dedup();
        for i in units {
            self.part_row(ui, i, "");
        }
        ui.add_space(8.);
        ui.label(RichText::new("The car is 12 volt with positive earth.").color(pal().gold));
    }

    fn inventory(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.allocate_ui(vec2(260., 30.), |ui| self.search_box(ui, "Search parts"));
            egui::ComboBox::from_id_salt("sys").width(190.).selected_text(self.filter_system.map_or("All systems", System::label)).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.filter_system, None, "All systems");
                for &s in System::ALL {
                    ui.selectable_value(&mut self.filter_system, Some(s), s.label());
                }
            });
            egui::ComboBox::from_id_salt("stat").width(130.).selected_text(self.filter_status.map_or("Any progress", Status::label)).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.filter_status, None, "Any progress");
                for s in Status::ALL {
                    ui.selectable_value(&mut self.filter_status, Some(s), s.label());
                }
            });
        });
        let car = self.car.clone();
        let ids: Vec<usize> = car.search(&self.query).into_iter()
            .filter(|&i| self.filter_system.is_none_or(|s| s == car.parts[i].system))
            .filter(|&i| self.filter_status.is_none_or(|s| s == self.store.status(&car.parts[i].id)))
            .collect();
        ui.label(RichText::new(format!("{} of {} parts. {}, double click to see it on the car.", ids.len(), car.parts.len(), if self.settings.right { "Click one for its details" } else { "Press R for the details panel" })).color(pal().quiet));
        if ids.is_empty() {
            ui.label("Nothing matches these filters.");
            return;
        }
        use egui_extras::{Column, TableBuilder};
        with_width(ui, 840., |ui, wide| {
            // What the fixed columns leave, keeping at least 110 for the notes.
            let share = ((wide - 529.) / 2.).min(wide * 0.24);
            TableBuilder::new(ui)
                .id_salt("inventory")
                .striped(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .column(Column::exact(118.))
                .column(Column::initial(share).resizable(true).clip(true))
                .column(Column::initial(165.).resizable(true).clip(true))
                .column(Column::exact(34.))
                .column(Column::initial(share).resizable(true).clip(true))
                .column(Column::exact(54.))
                .column(Column::remainder().clip(true))
                .header(26., |mut h| {
                    for t in ["Progress", "Part", "System", "Qty", "Where", "Haynes", "Notes"] {
                        h.col(|ui| {
                            ui.label(RichText::new(t).font(heading(14.)).color(pal().quiet));
                        });
                    }
                })
                .body(|body| {
                    body.rows(27., ids.len(), |mut r| {
                        let i = ids[r.index()];
                        let p = &car.parts[i];
                        r.set_selected(self.pick == Pick::Part(i));
                        let text = |ui: &mut Ui, t: RichText| { ui.add(egui::Label::new(t).truncate().selectable(false)); };
                        r.col(|ui| {
                            let mut s = self.store.status(&p.id);
                            let was = s;
                            status_dot(ui, s);
                            ui.spacing_mut().button_padding = vec2(4., 1.);
                            egui::ComboBox::from_id_salt(i).width(84.).selected_text(s.label()).show_ui(ui, |ui| {
                                for o in Status::ALL {
                                    ui.selectable_value(&mut s, o, o.label());
                                }
                            });
                            if s != was {
                                self.set_status(i, s);
                            }
                        });
                        r.col(|ui| text(ui, RichText::new(&p.name)));
                        r.col(|ui| text(ui, RichText::new(p.system.label()).color(ink(self.system_rgb(p.system)))));
                        r.col(|ui| text(ui, RichText::new(p.qty.to_string())));
                        r.col(|ui| text(ui, RichText::new(p.place()).color(pal().quiet)));
                        r.col(|ui| text(ui, RichText::new(if p.page > 0 { format!("p {}", p.page) } else { String::new() }).color(pal().quiet)));
                        r.col(|ui| text(ui, RichText::new(self.store.notes(&p.id).replace('\n', " ")).color(pal().quiet)));
                        let resp = r.response();
                        if resp.double_clicked() {
                            self.go_to(Pick::Part(i));
                        } else if resp.clicked() {
                            self.select(Pick::Part(i));
                        }
                    });
                });
        });
    }

    fn wiring(&mut self, ui: &mut Ui) {
        let current = self.circuit;
        let mut want = current;
        ui.horizontal_wrapped(|ui| {
            ui.allocate_ui(vec2(260., 30.), |ui| self.search_box(ui, "Search wires, e.g. horn or brown"));
            egui::ComboBox::from_id_salt("circuit").width(230.).height(500.).selected_text(current.map_or("All circuits", |c| CIRCUITS[c])).show_ui(ui, |ui| {
                ui.selectable_value(&mut want, None, "All circuits");
                for (c, name) in CIRCUITS.iter().enumerate() {
                    ui.selectable_value(&mut want, Some(c), *name);
                }
            });
            if let (Some(c), true) = (current, current.is_some() && ui.button("See it on the car").clicked()) {
                self.go_to(Pick::Circuit(c));
            }
            ui.add(egui::Label::new(RichText::new("12 volt, positive earth").color(pal().gold)).extend());
        });
        if want != current {
            self.circuit = want;
            self.select(want.map_or(Pick::Nothing, Pick::Circuit));
        }
        let car = self.car.clone();
        let q = self.query.trim().to_lowercase();
        let ids: Vec<usize> = (0..car.wires.len())
            .filter(|&w| want.is_none_or(|c| car.wires[w].circuit == CIRCUITS[c]))
            .filter(|&w| q.is_empty() || format!("{} {} {}", self.wire_name(w), cable_name(car.wires[w].code), car.wires[w].circuit).to_lowercase().contains(&q))
            .collect();
        ui.label(RichText::new(format!("{} of {} wires, from Haynes Fig 10.50. Double click one to see it on the car.", ids.len(), car.wires.len())).color(pal().quiet));
        if ids.is_empty() {
            ui.label("No wire matches your search.");
            return;
        }
        use egui_extras::{Column, TableBuilder};
        with_width(ui, 760., |ui, wide| {
            let share = ((wide - 426.) / 2.).min(wide * 0.23);
            TableBuilder::new(ui)
                .id_salt("wiring")
                .striped(true)
                .sense(Sense::click())
                .cell_layout(Layout::left_to_right(Align::Center))
                .column(Column::exact(56.))
                .column(Column::exact(38.))
                .column(Column::initial(172.).resizable(true).clip(true))
                .column(Column::initial(share).resizable(true).clip(true))
                .column(Column::initial(share).resizable(true).clip(true))
                .column(Column::remainder().clip(true))
                .header(26., |mut h| {
                    for t in ["Cable", "Code", "Colour", "From", "To", "Notes"] {
                        h.col(|ui| {
                            ui.label(RichText::new(t).font(heading(14.)).color(pal().quiet));
                        });
                    }
                })
                .body(|body| {
                    body.rows(27., ids.len(), |mut r| {
                        let w = ids[r.index()];
                        let wire = &car.wires[w];
                        r.set_selected(self.pick == Pick::Wire(w));
                        let text = |ui: &mut Ui, t: RichText| { ui.add(egui::Label::new(t).truncate().selectable(false)); };
                        r.col(|ui| cable(ui, wire.code, 44.));
                        r.col(|ui| text(ui, RichText::new(wire.code)));
                        r.col(|ui| text(ui, RichText::new(cable_name(wire.code)).color(pal().quiet)));
                        r.col(|ui| text(ui, RichText::new(self.end_name(&wire.from))));
                        r.col(|ui| text(ui, RichText::new(self.end_name(&wire.to))));
                        r.col(|ui| text(ui, RichText::new(wire.note).color(pal().quiet)));
                        let resp = r.response();
                        if resp.double_clicked() {
                            self.go_to(Pick::Wire(w));
                        } else if resp.clicked() {
                            self.select(Pick::Wire(w));
                        }
                    });
                });
        });
    }

    /// Carry out the parts of a command-line script that are not mouse or keyboard input.
    fn follow_script(&mut self, ctx: &egui::Context) {
        if self.script.running() {
            ctx.request_repaint();
        }
        match self.script.order() {
            Some(Step::Shot(path)) => ctx.request_screenshot(move |img| {
                let mut out = format!("P6 {} {} 255\n", img.width(), img.height()).into_bytes();
                out.extend(img.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]));
                if let Err(e) = std::fs::write(&path, out) {
                    eprintln!("{path}: {e}");
                }
            }),
            Some(Step::Say) => {
                let status = if let Pick::Part(i) = self.pick { self.store.status(&self.car.parts[i].id).label() } else { "" };
                println!(
                    "tab={:?} pick={:?} status={status:?} hover={:?} query={:?} yaw={:.0} pitch={:.0} dist={:.0} at={:.0} isolate={} wires={} hidden={}",
                    self.tab, self.pick_name(self.pick), self.pick_name(self.hover), self.query, self.cam.yaw.to_degrees(), self.cam.pitch.to_degrees(),
                    self.cam.dist, self.cam.target, self.isolate, self.wires, self.hidden.len()
                );
            }
            Some(Step::Quit) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Some(Step::Input(..) | Step::Wait(..)) | None => {}
        }
    }
}

fn terminal(e: &End) -> String {
    match e {
        End::Part { terminal, .. } if !terminal.is_empty() => format!("{terminal}: "),
        _ => String::new(),
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        self.script.feed(raw);
    }

    fn ui(&mut self, ui: &mut Ui, win: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keys(&ctx);
        self.retitle(&ctx);
        let was = self.hover;
        let frame = |m: Margin| egui::Frame::NONE.fill(pal().panel).inner_margin(m);
        if matches!(self.page, Page::Ready) {
            egui::Panel::top("top").exact_size(46.).frame(frame(Margin::symmetric(14, 0))).show(ui, |ui| self.top_bar(ui));
        }
        for n in 0..2 {
            let problem = if n == 0 { &mut self.store.problem } else { &mut self.trouble_saving };
            let Some(p) = problem.clone() else { continue };
            egui::Panel::top(("problem", n)).frame(egui::Frame::NONE.fill(pal().alert).inner_margin(Margin::symmetric(14, 8))).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(p);
                    if ui.button("Dismiss").clicked() {
                        *problem = None;
                    }
                });
            });
        }
        if !matches!(self.page, Page::Ready) {
            egui::Panel::left("setup").resizable(false).exact_size(430.).frame(frame(Margin::symmetric(28, 24))).show(ui, |ui| {
                if matches!(self.page, Page::Setup(_)) { self.setup(ui, win) } else { self.missing(ui, win) }
            });
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(pal().back)).show(ui, |ui| {
                if matches!(self.page, Page::Ready) {
                    // Setup has just closed. The car is drawn once the window has its usual layout.
                    ctx.request_repaint();
                    return;
                }
                let all = ui.max_rect();
                self.viewport(ui);
                self.signature(ui, all);
            });
            self.follow_script(&ctx);
            return;
        }
        // Leave most of a small window, or one with large text, to the car.
        let small = ui.available_width() < 900.;
        // The tables have their own filters, so they get the full width.
        // However wide the panels are dragged, the middle keeps enough room for its buttons.
        let middle = if self.tab == Tab::Car { 340. } else { 480. };
        let most = |left: f32, least: f32, limit: f32| (left - middle).clamp(least, limit);
        if self.tab == Tab::Car && self.settings.left {
            let room = ui.available_width() - if self.settings.right { self.right_width } else { 0. };
            egui::Panel::left(("left", small)).resizable(true).default_size(if small { 215. } else { 290. }).size_range(200.0..=most(room, 200., 460.)).frame(frame(Margin::symmetric(10, 6))).show(ui, |ui| self.left(ui));
        }
        if self.settings.right {
            let wide = most(ui.available_width(), 250., 520.);
            self.right_width = egui::Panel::right(("right", small)).resizable(true).default_size(if small { 265. } else { 340. }).size_range(250.0..=wide).frame(frame(Margin::symmetric(14, 6))).show(ui, |ui| self.right(ui)).response.rect.width();
        }
        match self.tab {
            Tab::Car => {
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(pal().back)).show(ui, |ui| self.viewport(ui));
            }
            t => {
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(pal().back).inner_margin(Margin::same(14))).show(ui, |ui| {
                    if t == Tab::Inventory { self.inventory(ui) } else { self.wiring(ui) }
                });
            }
        }
        if was != self.hover {
            ctx.request_repaint();
        }
        self.preferences(&ctx, win);
        // Someone may have worked on the same car from another PC while this window was behind.
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true)))) && self.store.refresh() {
            self.restyle(&ctx);
        }
        // Save shortly after typing stops, without waiting for the window to close.
        if let Some(t) = self.changed {
            let wait = Duration::from_millis(700);
            if t.elapsed() >= wait {
                self.changed = None;
                self.store.save();
            } else {
                ctx.request_repaint_after(wait - t.elapsed());
            }
        }
        self.follow_script(&ctx);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        pal().panel.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _: Option<&glow::Context>) {
        if self.store.dirty() {
            self.store.save();
        }
    }
}
