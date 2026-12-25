//! Replays mouse and keyboard input from the command line, to check the program by itself.
//!
//! `--script "click 700,400; type water pump; key Enter; wait 800; say; shot out.ppm"`
//! Positions are in points and waits in milliseconds. The window closes at the end.

use eframe::egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, TouchPhase, pos2, vec2};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub enum Step {
    Input(Vec<Event>),
    Wait(Duration),
    Shot(String),
    /// Print what is selected and shown.
    Say,
    Quit,
}

#[derive(Default)]
pub struct Script {
    steps: VecDeque<Step>,
    until: Option<Instant>,
}

impl Script {
    pub fn parse(text: &str) -> Result<Script, String> {
        let mut steps = VecDeque::new();
        let mut frame = |e: Vec<Event>| steps.push_back(Step::Input(e));
        // Let the window settle first.
        (0..8).for_each(|_| frame(vec![]));
        for line in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
            let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
            let bad = || format!("cannot read \"{line}\"");
            let nums = || rest.split(',').map(|n| n.trim().parse::<f32>().map_err(|_| bad())).collect::<Result<Vec<_>, _>>();
            let press = |p: Pos2, button, pressed| Event::PointerButton { pos: p, button, pressed, modifiers: Modifiers::NONE };
            let mut frame = |e: Vec<Event>| steps.push_back(Step::Input(e));
            match verb {
                "move" | "click" | "rclick" | "dclick" => {
                    let &[x, y] = &nums()?[..] else { return Err(bad()) };
                    let p = pos2(x, y);
                    frame(vec![Event::PointerMoved(p)]);
                    frame(vec![]);
                    let b = if verb == "rclick" { PointerButton::Secondary } else { PointerButton::Primary };
                    for _ in 0..match verb { "move" => 0, "dclick" => 2, _ => 1 } {
                        frame(vec![press(p, b, true)]);
                        frame(vec![press(p, b, false)]);
                    }
                }
                "drag" | "rdrag" => {
                    let &[x, y, x2, y2] = &nums()?[..] else { return Err(bad()) };
                    let (a, z) = (pos2(x, y), pos2(x2, y2));
                    let b = if verb == "rdrag" { PointerButton::Secondary } else { PointerButton::Primary };
                    frame(vec![Event::PointerMoved(a)]);
                    frame(vec![press(a, b, true)]);
                    (1..=10).for_each(|i| frame(vec![Event::PointerMoved(a.lerp(z, i as f32 / 10.))]));
                    frame(vec![press(z, b, false)]);
                }
                "wheel" => {
                    let &[x, y, n] = &nums()?[..] else { return Err(bad()) };
                    frame(vec![Event::PointerMoved(pos2(x, y))]);
                    frame(vec![Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(0., n), source: MouseWheelSource::Wheel, phase: TouchPhase::Move, modifiers: Modifiers::NONE }]);
                }
                "type" => frame(vec![Event::Text(rest.into())]),
                "key" => {
                    let (ctrl, name) = rest.strip_prefix("ctrl+").map_or((false, rest), |r| (true, r));
                    let key = Key::from_name(name).ok_or_else(bad)?;
                    let modifiers = if ctrl { Modifiers::CTRL | Modifiers::COMMAND } else { Modifiers::NONE };
                    for pressed in [true, false] {
                        let held = Event::ModifiersChanged(if pressed { modifiers } else { Modifiers::NONE });
                        frame(vec![held, Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }]);
                    }
                }
                "wait" => steps.push_back(Step::Wait(Duration::from_millis(rest.parse().map_err(|_| bad())?))),
                "shot" => steps.push_back(Step::Shot(rest.into())),
                "say" => steps.push_back(Step::Say),
                _ => return Err(bad()),
            }
            (0..3).for_each(|_| steps.push_back(Step::Input(vec![])));
        }
        steps.push_back(Step::Quit);
        Ok(Script { steps, until: None })
    }

    pub fn running(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Swap real input for the next scripted frame.
    pub fn feed(&mut self, raw: &mut RawInput) {
        if !self.running() {
            return;
        }
        raw.focused = true;
        raw.events.clear();
        if let Some(Step::Input(..)) = self.steps.front() {
            let Some(Step::Input(e)) = self.steps.pop_front() else { return };
            raw.events = e;
        }
    }

    /// The next thing for the program itself to do, once the input before it is used up.
    pub fn order(&mut self) -> Option<Step> {
        match self.steps.front() {
            None | Some(Step::Input(..)) => None,
            Some(Step::Wait(d)) => {
                if self.until.get_or_insert_with(|| Instant::now() + *d).elapsed() > Duration::ZERO {
                    self.until = None;
                    self.steps.pop_front();
                }
                None
            }
            _ => self.steps.pop_front(),
        }
    }
}
