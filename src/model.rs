//! What the car is made of: parts, how they join, and the wires between them.

use crate::mesh::Mesh;
use glam::Vec3;
use std::collections::HashMap;

macro_rules! named_enum {
    ($(#[$m:meta])* $name:ident { $($var:ident = $label:expr, $rgb:expr;)* }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
        pub enum $name { $($var),* }
        impl $name {
            #[allow(dead_code)] // only `System` is listed in full
            pub const ALL: &'static [$name] = &[$($name::$var),*];
            pub fn label(self) -> &'static str { match self { $($name::$var => $label),* } }
            pub fn rgb(self) -> [u8; 3] { match self { $($name::$var => $rgb),* } }
        }
    };
}

named_enum!(System {
    Body = "Body panels", [150, 164, 156];
    Structure = "Underframe", [120, 134, 140];
    Glass = "Glass", [150, 196, 206];
    Trim = "Brightwork and trim", [206, 208, 200];
    Interior = "Interior", [196, 152, 110];
    Engine = "Engine", [222, 196, 128];
    Cooling = "Cooling and heater", [104, 176, 206];
    Fuel = "Fuel and air", [206, 168, 74];
    Exhaust = "Exhaust", [184, 126, 98];
    Transmission = "Clutch, gearbox and axle", [150, 178, 122];
    Suspension = "Suspension", [122, 158, 206];
    Steering = "Steering", [170, 146, 206];
    Brakes = "Brakes", [214, 116, 116];
    Wheels = "Wheels and tyres", [150, 150, 158];
    Electrical = "Electrical", [226, 214, 92];
});

named_enum!(Kind {
    Fixed = "Fixed to", [176, 180, 170];
    Drive = "Drives or driven by", [150, 178, 122];
    Control = "Cable or linkage", [170, 146, 206];
    Coolant = "Coolant", [104, 176, 206];
    Oil = "Oil", [222, 196, 128];
    Fuel = "Fuel", [206, 168, 74];
    Hydraulic = "Brake or clutch fluid", [214, 116, 116];
    Vacuum = "Vacuum", [186, 160, 190];
    Gas = "Air or exhaust", [184, 126, 98];
});

pub struct Part {
    pub id: String,
    pub name: String,
    pub system: System,
    pub qty: u32,
    /// Figure or section in the Haynes manual, blank if the manual does not cover it.
    pub figure: &'static str,
    pub page: u32,
    pub about: &'static str,
    /// True when the position is a judgement rather than something the manual shows or states.
    pub estimated: bool,
    pub mesh: Mesh,
    pub lo: Vec3,
    pub hi: Vec3,
    /// Lower-case text that search looks through.
    pub haystack: String,
}

impl Part {
    pub fn centre(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
    /// A plain-language description of where to look on the car.
    pub fn place(&self) -> String {
        let c = self.centre();
        let along = match c.x {
            x if x > 520. => "Front of the car",
            x if x > -560. => "Engine bay",
            x if x > -1000. => "Bulkhead and dashboard area",
            x if x > -1900. => "Front half of the cabin",
            x if x > -2560. => "Rear half of the cabin",
            x if x > -2950. => "Over the rear axle",
            _ => "Boot and tail",
        };
        let span = self.hi.z - self.lo.z;
        let side = match c.z {
            z if z.abs() < 60. && span > 900. => "full width",
            z if z.abs() < 60. => "on the centreline",
            z if z > 0. => "right-hand (driver's) side",
            _ => "left-hand (passenger's) side",
        };
        let height = match c.y {
            y if y < 330. => "low down, reached from underneath",
            y if y < 700. => "mid height",
            _ => "high up, reached from above",
        };
        format!("{along}, {side}, {height}")
    }
}

#[derive(Clone)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub kind: Kind,
}

/// Where a wire ends: a part and the terminal marking printed on the diagram.
#[derive(Clone)]
pub enum End {
    Part { part: usize, terminal: &'static str },
    Earth,
}

impl End {
    pub fn part(&self) -> Option<usize> {
        match self {
            End::Part { part, .. } => Some(*part),
            End::Earth => None,
        }
    }
}

pub struct Wire {
    pub circuit: &'static str,
    pub from: End,
    pub to: End,
    /// Lucas colour code as printed, e.g. "NW". Empty where the diagram prints none.
    pub code: &'static str,
    pub note: &'static str,
    pub path: Vec<Vec3>,
}

/// One entry under construction. See `p`.
pub struct Draft {
    id: &'static str,
    name: &'static str,
    figure: &'static str,
    page: u32,
    about: &'static str,
    mesh: Mesh,
    qty: u32,
    estimated: bool,
}

pub fn p(
    id: &'static str,
    name: &'static str,
    figure: &'static str,
    page: u32,
    about: &'static str,
    mesh: Mesh,
) -> Draft {
    Draft { id, name, figure, page, about, mesh, qty: 1, estimated: false }
}

impl Draft {
    pub fn qty(mut self, n: u32) -> Self {
        self.qty = n;
        self
    }
    /// Mark the position as an estimate.
    pub fn est(mut self) -> Self {
        self.estimated = true;
        self
    }
}

#[derive(Default)]
pub struct Car {
    pub parts: Vec<Part>,
    pub links: Vec<Link>,
    pub wires: Vec<Wire>,
    index: HashMap<String, usize>,
}

impl Car {
    pub fn build() -> Car {
        let mut car = Car::default();
        crate::parts::body::add(&mut car);
        crate::parts::engine::add(&mut car);
        crate::parts::running::add(&mut car);
        crate::parts::electrical::add(&mut car);
        crate::parts::links::add(&mut car);
        crate::parts::wiring::add(&mut car);
        car
    }

    fn insert(&mut self, system: System, d: &Draft, id: String, name: String, mesh: Mesh) {
        let (lo, hi) = mesh.bounds();
        let haystack = format!("{name} {} {}", system.label(), d.about).to_lowercase();
        let prev = self.index.insert(id.clone(), self.parts.len());
        assert!(prev.is_none(), "duplicate part id {id}");
        self.parts.push(Part {
            id,
            name,
            system,
            qty: d.qty,
            figure: d.figure,
            page: d.page,
            about: d.about,
            estimated: d.estimated,
            mesh,
            lo,
            hi,
            haystack,
        });
    }

    pub fn add(&mut self, system: System, d: Draft) {
        let mesh = d.mesh.clone();
        self.insert(system, &d, d.id.into(), d.name.into(), mesh);
    }

    /// Add a right-hand part and its mirror image. `d.mesh` is the right-hand one.
    pub fn pair(&mut self, system: System, d: Draft) {
        let mesh = d.mesh.clone();
        self.insert(system, &d, format!("{}_rh", d.id), format!("{}, right", d.name), mesh.clone());
        self.insert(system, &d, format!("{}_lh", d.id), format!("{}, left", d.name), mesh.mirror());
    }

    pub fn find(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }

    pub fn id(&self, id: &str) -> usize {
        self.find(id).unwrap_or_else(|| panic!("no part with id {id}"))
    }

    /// Join parts. An id that names a left/right pair joins like side to like side.
    pub fn link(&mut self, kind: Kind, pairs: &[(&str, &str)]) {
        for (a, b) in pairs {
            let paired = |s: &str| self.find(s).is_none();
            let sides: &[&str] = if paired(a) || paired(b) { &["_rh", "_lh"] } else { &[""] };
            for side in sides {
                let get = |s: &str| self.find(s).unwrap_or_else(|| self.id(&format!("{s}{side}")));
                let (a, b) = (get(a), get(b));
                self.links.push(Link { a, b, kind });
            }
        }
    }

    /// Everything joined to a part mechanically or by pipe: (other part, kind).
    pub fn joined(&self, part: usize) -> Vec<(usize, Kind)> {
        let mut out: Vec<_> = self
            .links
            .iter()
            .filter_map(|l| match (l.a == part, l.b == part) {
                (true, _) => Some((l.b, l.kind)),
                (_, true) => Some((l.a, l.kind)),
                _ => None,
            })
            .collect();
        out.sort_by_key(|(i, k)| (*k, *i));
        out.dedup();
        out
    }

    pub fn wires_on(&self, part: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.wires.len()).filter(move |&w| {
            let w = &self.wires[w];
            w.from.part() == Some(part) || w.to.part() == Some(part)
        })
    }

    /// Search by name first, then description. Every word typed must appear.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let q = query.to_lowercase();
        // Each word as typed, and what the manual calls it.
        let words: Vec<[&str; 2]> = q.split_whitespace().map(|w| [w, synonym(w)]).collect();
        let within = |text: &str, w: &[&str; 2]| w.iter().any(|w| text.contains(w));
        if words.is_empty() {
            return (0..self.parts.len()).collect();
        }
        let mut hits: Vec<(i32, usize, usize)> = vec![];
        for (i, part) in self.parts.iter().enumerate() {
            let name = part.name.to_lowercase();
            if !words.iter().all(|w| within(&part.haystack, w)) {
                continue;
            }
            let in_name = words.iter().filter(|w| within(&name, w)).count() as i32;
            let starts = words[0].iter().any(|w| name.starts_with(w)) as i32;
            // Then the shortest name, so "distributor" comes before "distributor drive".
            let length = name.split(',').next().unwrap_or(&name).len();
            let phrase = name.starts_with(q.trim()) as i32;
            hits.push((-(phrase * 100 + in_name * 10 + starts * 5), length, i));
        }
        hits.sort();
        hits.into_iter().map(|h| h.2).collect()
    }
}

/// Everyday and American words for what the manual calls something else.
fn synonym(word: &str) -> &str {
    match word {
        "generator" | "alternator" => "dynamo",
        "hood" => "bonnet",
        "calliper" | "callipers" | "calipers" => "caliper",
        "trunk" => "boot",
        "fender" | "fenders" => "wing",
        "muffler" => "silencer",
        "windshield" => "windscreen",
        "gas" | "gasoline" => "petrol",
        "shock" | "shocks" => "damper",
        "driveshaft" => "propeller",
        "tachometer" | "tacho" => "revolution",
        "regulator" => "control",
        "blinker" | "indicator" | "indicators" => "flasher",
        "transmission" => "gearbox",
        "carb" | "carbs" | "carburetor" => "carburettor",
        "tire" | "tires" => "tyre",
        w => w,
    }
}

/// Lucas cable code letters to colours. The first is the main colour, the second the tracer.
pub fn cable_colours(code: &str) -> ([u8; 3], Option<[u8; 3]>) {
    // "LG" is the one place L means a shade, light green, rather than a tracer pair.
    if code == "LG" {
        return ([136, 214, 120], None);
    }
    let mut it = code.chars().map(letter_rgb);
    (it.next().unwrap_or([150, 150, 150]), it.next())
}

fn letter_rgb(c: char) -> [u8; 3] {
    match c {
        'B' => [34, 34, 36],
        'U' => [52, 104, 214],
        'N' => [134, 82, 42],
        'R' => [212, 48, 42],
        'P' => [142, 70, 176],
        'G' => [34, 142, 70],
        'S' => [120, 130, 142],
        'W' => [240, 240, 236],
        'Y' => [244, 208, 44],
        'K' => [240, 150, 176],
        _ => [150, 150, 150],
    }
}

pub fn cable_name(code: &str) -> String {
    if code.is_empty() {
        return "Colour not marked".into();
    }
    if code == "LG" {
        return "Light green".into();
    }
    let names: Vec<&str> = code
        .chars()
        .map(|c| match c {
            'B' => "black",
            'U' => "blue",
            'N' => "brown",
            'R' => "red",
            'P' => "purple",
            'G' => "green",
            'S' => "slate",
            'W' => "white",
            'Y' => "yellow",
            'K' => "pink",
            _ => "unknown",
        })
        .collect();
    let mut s = names.join(" with ");
    if names.len() > 1 {
        s.push_str(" tracer");
    }
    s[..1].to_uppercase() + &s[1..]
}
