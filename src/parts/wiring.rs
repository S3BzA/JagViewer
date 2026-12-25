//! Every wire on the Mk 1 diagram (Fig 10.50, page 213), and a route for each one along
//! the harness drawn in Fig 10.54 (page 217).

use crate::mesh::{smooth, v};
use crate::model::{Car, End, Part, Wire};
use glam::Vec3;

pub const CIRCUITS: &[&str] = &[
    "Battery and charging", "Starting", "Ignition and petrol pump", "Headlamps", "Side, tail and panel lamps", "Fog lamps",
    "Flashers", "Stop lamps", "Interior lights and lighter", "Horns", "Wipers", "Heater", "Petrol gauge", "Cold start",
    "Reversing lamp", "Overdrive", "Clock",
];

type Row = (&'static str, &'static str, &'static str, &'static str);

/// Ends are "part" or "part:terminal". `earth` is the car body.
#[rustfmt::skip]
const WIRES: &[(&str, &[Row])] = &[
    ("Battery and charging", &[
        ("battery:+", "earth", "", "Heavy lead to the body"),
        ("battery:-", "solenoid", "", "Heavy lead"),
        ("solenoid", "ammeter", "N", "Main feed to the car"),
        ("solenoid", "fuse_box:A1", "N", ""),
        ("control_box:B", "ammeter", "NW", ""),
        ("control_box:B", "lighting_switch:3", "NW", ""),
        ("dynamo:D", "control_box:D", "Y", ""),
        ("dynamo:F", "control_box:F", "YG", ""),
        ("dynamo", "earth", "", "Through its fixings"),
        ("control_box", "earth", "", "Through its fixings"),
        ("control_box:D", "ignition_light", "Y", "Snap connector"),
        ("ignition_light", "starter_push", "W", ""),
    ]),
    ("Starting", &[
        ("solenoid", "starter", "", "Heavy lead"),
        ("starter", "earth", "", "Through its fixings"),
        ("starter_push", "solenoid", "WR", ""),
        ("solenoid", "earth", "", "Through its fixings"),
        ("ignition_switch", "starter_push", "W", ""),
    ]),
    ("Ignition and petrol pump", &[
        ("lighting_switch:3", "ignition_switch", "NU", ""),
        ("ignition_switch", "fuse_box:A3", "W", ""),
        ("fuse_box:A3", "coil:SW", "W", ""),
        ("coil:CB", "distributor", "WB", ""),
        ("distributor", "earth", "", "Through its fixings"),
        ("coil", "distributor", "", "High tension lead, not on the diagram"),
        ("distributor", "spark_plugs", "", "Six high tension leads, not on the diagram"),
        ("starter_push", "fuel_pump", "W", ""),
        ("fuel_pump", "earth", "B", ""),
    ]),
    ("Headlamps", &[
        ("lighting_switch:13", "dip_switch", "U", ""),
        ("dip_switch", "main_beam_light", "UW", "Snap connector"),
        ("main_beam_light", "earth", "", "Through its fixings"),
        ("dip_switch", "headlamp_rh", "UW", "Main beam. Snap connector"),
        ("headlamp_rh", "headlamp_lh", "UW", "Main beam. Snap connector"),
        ("dip_switch", "headlamp_rh", "UR", "Dipped beam. Snap connector"),
        ("headlamp_rh", "headlamp_lh", "UR", "Dipped beam. Snap connector"),
        ("headlamp_rh", "earth", "B", "Drawn once for each beam"),
        ("headlamp_lh", "earth", "B", "Drawn once for each beam"),
    ]),
    ("Side, tail and panel lamps", &[
        ("lighting_switch:8", "sidelamp_rh", "R", "Snap connector"),
        ("sidelamp_rh", "sidelamp_lh", "R", "Snap connectors"),
        ("sidelamp_rh", "earth", "B", ""),
        ("sidelamp_lh", "earth", "B", ""),
        ("lighting_switch:8", "panel_switch", "R", ""),
        ("panel_switch", "panel_lights", "RW", "One lamp direct, three through a snap connector"),
        ("panel_lights", "earth", "", "Through its fixings"),
        ("lighting_switch:7", "tail_lamp_rh", "RG", "Tail filament. Snap connectors"),
        ("tail_lamp_rh", "tail_lamp_lh", "RG", "Tail filament. All three rear lamps share one snap connector"),
        ("tail_lamp_lh", "number_lamp", "RG", "From the same shared snap connector"),
        ("tail_lamp_rh", "earth", "B", ""),
        ("tail_lamp_lh", "earth", "B", ""),
        ("number_lamp", "earth", "B", ""),
    ]),
    ("Fog lamps", &[
        ("lighting_switch:11", "fog_lamp_rh", "RY", "Snap connector"),
        ("fog_lamp_rh", "fog_lamp_lh", "RY", "Snap connectors"),
        ("fog_lamp_rh", "earth", "B", ""),
        ("fog_lamp_lh", "earth", "B", ""),
    ]),
    ("Flashers", &[
        ("fuse_box:A4", "flasher_unit:B", "G", ""),
        ("flasher_unit:L", "flasher_switch", "GN", "Snap connector"),
        ("flasher_unit:P", "flasher_switch", "LG", "Snap connector"),
        ("flasher_switch", "flasher_light", "", "Joins the light green (LG) wire at the switch"),
        ("flasher_light", "earth", "", "Through its fixings"),
        ("flasher_switch", "front_flasher_rh", "GW", "Snap connectors"),
        ("flasher_switch", "front_flasher_lh", "GR", "Snap connectors"),
        ("flasher_switch", "tail_lamp_rh", "WN", "Combined flasher and stop feed. Snap connectors"),
        ("flasher_switch", "tail_lamp_lh", "WP", "Combined flasher and stop feed. Snap connectors"),
        ("front_flasher_rh", "earth", "B", ""),
        ("front_flasher_lh", "earth", "B", ""),
    ]),
    ("Stop lamps", &[
        ("fuse_box:A4", "stop_switch", "G", "Through a snap connector junction"),
        ("stop_switch", "flasher_switch", "GP", "Snap connector. The stop feed reaches the rear lamps through the flasher switch"),
    ]),
    ("Interior lights and lighter", &[
        ("fuse_box:A2", "cigar_lighter", "NG", ""),
        ("cigar_lighter", "earth", "", "Through its fixings"),
        ("fuse_box:A2", "interior_lights", "NG", "Snap connector"),
        ("interior_lights", "interior_switch", "PB", "Snap connector"),
        ("interior_switch", "earth", "B", ""),
        ("interior_lights", "courtesy_switch_rh", "PB", "Snap connector"),
        ("interior_lights", "courtesy_switch_lh", "PB", "Snap connector"),
        ("courtesy_switch_rh", "earth", "", "Through its fixings"),
        ("courtesy_switch_lh", "earth", "", "Through its fixings"),
    ]),
    ("Horns", &[
        ("fuse_box:A4", "horn_rh", "G", ""),
        ("fuse_box:A4", "horn_lh", "G", ""),
        ("horn_rh", "horn_push", "GB", "Snap connector"),
        ("horn_lh", "horn_rh", "GB", "Both horns meet at the horn ring's snap connector"),
        ("horn_push", "earth", "", "Through the steering column"),
    ]),
    ("Wipers", &[
        ("heater_switch", "wiper_motor", "G", "Feed. Snap connector"),
        ("wiper_switch:1", "earth", "B", ""),
        ("wiper_switch:10", "wiper_motor", "GW", "White at the motor, after a snap connector"),
        ("wiper_switch:13", "wiper_motor", "GR", "Red at the motor, after a snap connector"),
        ("wiper_switch:3", "wiper_motor", "GY", "Yellow at the motor, after a snap connector"),
        ("wiper_switch:5", "wiper_motor", "GN", "Brown at the motor, after a snap connector"),
        ("wiper_switch:8", "wiper_motor", "GU", "Blue at the motor, after a snap connector"),
    ]),
    ("Heater", &[
        ("fuel_gauge", "heater_switch", "G", ""),
        ("heater_switch", "heater_motor", "GN", "Snap connector"),
        ("heater_motor", "earth", "B", ""),
    ]),
    ("Petrol gauge", &[
        ("fuse_box:A4", "fuel_gauge", "G", ""),
        ("fuel_gauge", "tank_unit", "GB", "Snap connectors"),
        ("reserve_light", "tank_unit", "GY", "Snap connector"),
        ("reserve_light", "earth", "", "Through its fixings"),
        ("tank_unit", "earth", "B", ""),
    ]),
    ("Cold start", &[
        ("stop_switch", "aux_carb", "G", "Feed to the starting carburettor solenoid"),
        ("aux_carb", "choke_thermostat", "GB", ""),
        ("choke_thermostat", "earth", "", "Through its fixings"),
    ]),
    ("Reversing lamp", &[
        ("fuse_box:A4", "reverse_switch", "G", "Through a snap connector junction"),
        ("reverse_switch", "reverse_lamp", "GN", "Snap connectors"),
        ("reverse_lamp", "earth", "B", ""),
    ]),
    ("Overdrive", &[
        ("reverse_switch", "top_gear_switch", "G", ""),
        ("top_gear_switch", "overdrive_switch", "GP", "Snap connector"),
        ("top_gear_switch", "overdrive_relay:C2", "GP", "Snap connector"),
        ("overdrive_switch", "overdrive_relay:W1", "GY", ""),
        ("overdrive_switch", "earth", "B", "Indicator lamp"),
        ("overdrive_relay:C1", "overdrive_solenoid", "GB", "Snap connectors"),
        ("overdrive_solenoid", "earth", "", "Through its fixings"),
        ("overdrive_relay:W2", "earth", "B", "The terminal mark is unreadable in the print"),
    ]),
    ("Clock", &[
        ("ammeter", "clock", "N", "Always live"),
        ("clock", "earth", "", "Through its fixings"),
    ]),
];

/// Harness junctions, scaled from Fig 10.54.
#[rustfmt::skip]
const NODES: &[(&str, [f32; 3])] = &[
    ("lamps_r", [560., 720., 480.]), ("lamps_l", [560., 720., -480.]),
    ("front_r", [270., 860., 390.]), ("front", [525., 850., 0.]), ("front_l", [308., 860., -350.]),
    ("box", [-85., 850., -484.]), ("valance_l", [-357., 850., -590.]), ("bulkhead_l", [-560., 880., -420.]),
    ("bulkhead", [-580., 915., 72.]), ("dash", [-735., 905., 30.]), ("dash_r", [-740., 890., 350.]), ("dash_l", [-740., 890., -350.]),
    ("post_r", [-735., 800., 700.]), ("post_l", [-735., 800., -700.]), ("sill_fr", [-745., 335., 715.]), ("sill_fl", [-745., 335., -715.]),
    ("sill_mr", [-1660., 335., 730.]), ("sill_ml", [-1660., 335., -730.]), ("roof_r", [-1660., 1300., 610.]), ("roof_l", [-1660., 1300., -610.]),
    ("sill_rr", [-2240., 335., 700.]), ("sill_rl", [-2240., 335., -700.]), ("arch_r", [-2440., 790., 650.]), ("arch_l", [-2440., 790., -650.]),
    ("quarter_r", [-2440., 1150., 570.]), ("quarter_l", [-2440., 1150., -570.]),
    ("boot_r", [-2950., 820., 560.]), ("boot_l", [-2950., 820., -560.]), ("shelf", [-2850., 900., 0.]),
    ("tail_r", [-3420., 640., 500.]), ("tail_l", [-3420., 640., -500.]), ("lid", [-3300., 880., 60.]),
    ("tunnel", [-790., 640., 0.]), ("engine_r", [-380., 850., 330.]), ("battery", [-560., 940., 250.]), ("column", [-850., 850., 320.]),
];

#[rustfmt::skip]
const RUNS: &[(&str, &str)] = &[
    ("lamps_r", "front_r"), ("lamps_l", "front_l"), ("front_r", "front"), ("front", "front_l"), ("front_l", "box"), ("box", "valance_l"),
    ("valance_l", "bulkhead_l"), ("bulkhead_l", "bulkhead"), ("bulkhead", "dash"), ("bulkhead", "battery"), ("battery", "engine_r"), ("engine_r", "front_r"),
    ("dash", "dash_r"), ("dash", "dash_l"), ("dash_r", "post_r"), ("dash_l", "post_l"), ("dash_r", "column"), ("dash", "tunnel"),
    ("post_r", "sill_fr"), ("post_l", "sill_fl"), ("sill_fr", "sill_mr"), ("sill_fl", "sill_ml"), ("sill_mr", "sill_rr"), ("sill_ml", "sill_rl"),
    ("sill_mr", "roof_r"), ("sill_ml", "roof_l"), ("sill_rr", "arch_r"), ("sill_rl", "arch_l"), ("arch_r", "quarter_r"), ("arch_l", "quarter_l"),
    ("arch_r", "boot_r"), ("arch_l", "boot_l"), ("boot_r", "shelf"), ("shelf", "boot_l"), ("boot_r", "tail_r"), ("boot_l", "tail_l"), ("shelf", "lid"),
];

fn node(i: usize) -> Vec3 {
    Vec3::from_array(NODES[i].1)
}

/// Shortest run along the harness from near `a` to near `b`.
fn route(a: Vec3, b: Vec3) -> Vec<Vec3> {
    // Neighbouring units are joined directly.
    if a.distance(b) < 480. {
        let mid = (a + b) * 0.5 + v(18., 14., 0.);
        return vec![a, mid, b];
    }
    let near = |p: Vec3| (0..NODES.len()).min_by(|&i, &j| node(i).distance(p).total_cmp(&node(j).distance(p))).unwrap();
    let (s, t) = (near(a), near(b));
    let find = |n: &str| NODES.iter().position(|x| x.0 == n).expect("harness node");
    let runs: Vec<(usize, usize)> = RUNS.iter().map(|r| (find(r.0), find(r.1))).collect();
    let mut cost = vec![f32::MAX; NODES.len()];
    let mut prev = vec![usize::MAX; NODES.len()];
    cost[s] = 0.;
    // Few enough nodes that relaxing every run repeatedly is simplest.
    for _ in 0..NODES.len() {
        for &(i, j) in &runs {
            let d = node(i).distance(node(j));
            for (p, q) in [(i, j), (j, i)] {
                if cost[p] < f32::MAX && cost[p] + d < cost[q] {
                    cost[q] = cost[p] + d;
                    prev[q] = p;
                }
            }
        }
    }
    let mut path = vec![b, node(t)];
    let mut at = t;
    while at != s {
        at = prev[at];
        path.push(node(at));
    }
    path.push(a);
    path.reverse();
    path
}

/// Where a wire meets a part: its middle, or the nearest piece when it comes in
/// separate pieces with nothing in the middle, such as a pair of lamps.
fn anchor(p: &Part, other: Vec3) -> Vec3 {
    let c = p.centre();
    let points = || p.mesh.tris.iter().flatten().copied();
    if points().any(|q| q.distance(c) < 130.) {
        return c;
    }
    points().min_by(|a, b| a.distance(other).total_cmp(&b.distance(other))).unwrap_or(c)
}

pub fn add(car: &mut Car) {
    let mut n = 0;
    for (circuit, rows) in WIRES {
        for &(from, to, code, note) in rows.iter() {
            let end = |s: &'static str| {
                if s == "earth" {
                    return End::Earth;
                }
                let (id, terminal) = s.split_once(':').unwrap_or((s, ""));
                End::Part { part: car.id(id), terminal }
            };
            let (from, to) = (end(from), end(to));
            // Spread the wires over a small bundle so each can be followed.
            let turn = n as f32 * 2.399;
            let r = 3.2 * (n as f32 % 23.).sqrt();
            let spread = v(0.35 * r * turn.sin(), r * turn.cos(), r * turn.sin());
            let first = &car.parts[from.part().expect("wires start at a part")];
            let start = anchor(first, to.part().map_or(first.centre(), |b| car.parts[b].centre()));
            let path = match to.part() {
                Some(b) => {
                    let mut pts = route(start, anchor(&car.parts[b], start));
                    let last = pts.len() - 1;
                    pts[1..last].iter_mut().for_each(|p| *p += spread);
                    smooth(&pts)
                }
                None => {
                    // A short tail with the three bars of an earth symbol.
                    let q = start + v(0., -70., 0.) + spread;
                    vec![start, q]
                }
            };
            car.wires.push(Wire { circuit, from, to, code, note, path });
            n += 1;
        }
    }
}
