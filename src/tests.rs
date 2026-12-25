use crate::camera::{Camera, VIEWS, corners, parts_under, wire_under};
use crate::model::{Car, End, System, cable_name};
use crate::parts::wiring::CIRCUITS;
use crate::store::{Status, Store};
use glam::{Vec2, Vec3};
use std::sync::LazyLock;

static CAR: LazyLock<Car> = LazyLock::new(Car::build);

#[test]
fn every_part_is_described_and_joined_to_something() {
    for (i, p) in CAR.parts.iter().enumerate() {
        assert!(!p.about.is_empty(), "{} has no description", p.id);
        assert!(p.page <= 278, "{} refers to page {}", p.id, p.page);
        assert_eq!(p.page == 0, p.figure.is_empty(), "{} needs both a figure and a page", p.id);
        assert!(!CAR.joined(i).is_empty() || CAR.wires_on(i).next().is_some(), "{} is joined to nothing", p.id);
    }
    for s in System::ALL {
        assert!(CAR.parts.iter().any(|p| p.system == *s), "{s:?} is empty");
    }
}

#[test]
fn names_are_unique() {
    let mut names: Vec<_> = CAR.parts.iter().map(|p| &p.name).collect();
    names.sort();
    let n = names.len();
    names.dedup();
    assert_eq!(n, names.len());
}

#[test]
fn geometry_is_sound_and_fits_the_real_car() {
    for p in &CAR.parts {
        assert!(!p.mesh.tris.is_empty(), "{} cannot be clicked", p.id);
        assert!(!p.mesh.lines.is_empty(), "{} has no outline", p.id);
        let pts = p.mesh.tris.iter().flatten().chain(p.mesh.lines.iter().flatten());
        assert!(pts.clone().all(|q| q.is_finite()), "{} has a bad coordinate", p.id);
        assert!(p.lo.y > -20. && p.hi.y < 1480. && p.lo.x > -3830. && p.hi.x < 860. && p.hi.z < 900. && p.lo.z > -900., "{} sticks out: {} {}", p.id, p.lo, p.hi);
    }
    let lo = CAR.parts.iter().map(|p| p.lo).reduce(Vec3::min).unwrap();
    let hi = CAR.parts.iter().map(|p| p.hi).reduce(Vec3::max).unwrap();
    let size = hi - lo;
    // Published: 180.75 in long, 66.75 in wide, 57.5 in high.
    assert!((size.x - 4591.).abs() < 60., "length {}", size.x);
    assert!((size.z - 1695.).abs() < 60., "width {}", size.z);
    assert!((size.y - 1461.).abs() < 40., "height {}", size.y);
}

#[test]
fn right_and_left_parts_are_on_their_own_side() {
    for p in &CAR.parts {
        let z = p.centre().z;
        assert!(!p.id.ends_with("_rh") || z > 0., "{} is at z {z}", p.id);
        assert!(!p.id.ends_with("_lh") || z < 0., "{} is at z {z}", p.id);
    }
    // Right-hand drive, inlet side on the right, exhaust on the left, dynamo front left.
    for (id, right) in [("steering_wheel", true), ("carb_front", true), ("battery", true), ("starter", true), ("exhaust_manifold_front", false), ("dynamo", false), ("fuel_tank", false), ("control_box", false)] {
        assert_eq!(CAR.parts[CAR.id(id)].centre().z > 0., right, "{id}");
    }
}

#[test]
fn connected_parts_are_near_each_other() {
    // Parts said to touch should have boxes that meet, or nearly so.
    let mut far = vec![];
    for l in &CAR.links {
        let (a, b) = (&CAR.parts[l.a], &CAR.parts[l.b]);
        let gap = (a.lo - b.hi).max(b.lo - a.hi).max(Vec3::ZERO).length();
        if gap > 130. {
            far.push(format!("{} - {} {:?}: {gap:.0} mm", a.id, b.id, l.kind));
        }
        assert_ne!(l.a, l.b, "{} joined to itself", a.id);
    }
    assert!(far.is_empty(), "{} gaps:\n{}", far.len(), far.join("\n"));
}

#[test]
fn wires_are_complete() {
    for w in &CAR.wires {
        assert!(CIRCUITS.contains(&w.circuit), "{} is not listed", w.circuit);
        assert!(w.code.chars().all(|c| "BUNRPGSWYKL".contains(c)) && w.code.len() <= 2, "code {}", w.code);
        assert!(!cable_name(w.code).contains("unknown"), "code {}", w.code);
        assert!(w.path.len() >= 2 && w.path.iter().all(|p| p.is_finite()));
        let from = w.from.part().unwrap();
        let gap = |i: usize, q: Vec3| CAR.parts[i].mesh.tris.iter().flatten().map(|p| p.distance(q)).fold(f32::MAX, f32::min);
        assert!(gap(from, w.path[0]) < 130., "wire hangs in the air at {}", CAR.parts[from].id);
        if let End::Part { part, .. } = w.to {
            assert!(gap(part, *w.path.last().unwrap()) < 130., "wire hangs in the air at {}", CAR.parts[part].id);
            assert_ne!(part, from);
        }
        for p in &w.path {
            assert!(p.x < 860. && p.x > -3830. && p.z.abs() < 860. && p.y > 60. && p.y < 1460., "{} wire leaves the car at {p}", w.circuit);
        }
    }
    for c in CIRCUITS {
        assert!(CAR.wires.iter().any(|w| w.circuit == *c), "{c} is empty");
    }
}

/// The diagram prints B only on earths made by cable. The rest go through the fixing bolts.
#[test]
fn earths_match_the_diagram() {
    let mut cable: Vec<&str> = CAR.wires.iter().filter(|w| matches!(w.to, End::Earth) && w.code == "B").map(|w| CAR.parts[w.from.part().unwrap()].id.as_str()).collect();
    cable.sort();
    assert_eq!(cable, [
        "fog_lamp_lh", "fog_lamp_rh", "front_flasher_lh", "front_flasher_rh", "fuel_pump", "headlamp_lh", "headlamp_rh", "heater_motor",
        "interior_switch", "number_lamp", "overdrive_relay", "overdrive_switch", "reverse_lamp", "sidelamp_lh", "sidelamp_rh",
        "tail_lamp_lh", "tail_lamp_rh", "tank_unit", "wiper_switch",
    ]);
    assert_eq!(CAR.wires.len(), 110);
}

/// Follow the wires from the battery: every electrical unit must be reachable.
#[test]
fn every_wired_unit_gets_back_to_the_battery() {
    let mut seen = vec![false; CAR.parts.len()];
    let mut todo = vec![CAR.id("battery")];
    while let Some(i) = todo.pop() {
        if !std::mem::replace(&mut seen[i], true) {
            for w in CAR.wires_on(i) {
                todo.extend([CAR.wires[w].from.part(), CAR.wires[w].to.part()].into_iter().flatten());
            }
        }
    }
    let lost: Vec<_> = (0..CAR.parts.len()).filter(|&i| !seen[i] && CAR.wires_on(i).next().is_some()).map(|i| &CAR.parts[i].id).collect();
    assert!(lost.is_empty(), "not connected: {lost:?}");
}

#[test]
fn search_finds_parts_by_everyday_names() {
    let first = |q: &str| CAR.search(q).first().map(|&i| CAR.parts[i].id.clone()).unwrap_or_default();
    assert_eq!(first("bonnet"), "bonnet");
    assert_eq!(first("HOOD"), "bonnet");
    assert_eq!(first("generator"), "dynamo");
    assert_eq!(first("fuel pump"), "fuel_pump");
    assert_eq!(first("petrol pump"), "fuel_pump");
    assert_eq!(first("shock front left"), "front_damper_lh");
    assert_eq!(first("calliper"), first("caliper"));
    assert!(first("caliper").contains("caliper"));
    assert_eq!(first("driveshaft"), "propshaft");
    assert_eq!(first("water pump"), "water_pump");
    assert_eq!(first("starter motor"), "starter");
    assert_eq!(first("distributor"), "distributor");
    for p in &CAR.parts {
        assert_eq!(first(&p.name), p.id, "searching for {:?}", p.name);
    }
    assert_eq!(CAR.search("").len(), CAR.parts.len());
    assert!(CAR.search("zzzz").is_empty());
}

#[test]
fn clicking_the_middle_of_a_view_hits_the_right_part() {
    let hit = |yaw: f32, pitch: f32, target: Vec3, hide: &[System]| {
        let cam = Camera { target, yaw: yaw.to_radians(), pitch: pitch.to_radians(), dist: 6000. };
        let (o, d) = cam.ray(Vec2::ZERO, 1.5);
        parts_under(&CAR, o, d, |i| !hide.contains(&CAR.parts[i].system)).into_iter().map(|i| CAR.parts[i].id.as_str()).collect::<Vec<_>>()
    };
    assert_eq!(hit(90., 0., Vec3::new(-1200., 700., 0.), &[])[0], "front_door_rh");
    assert_eq!(hit(-90., 0., Vec3::new(-1200., 700., 0.), &[])[0], "front_door_lh");
    assert_eq!(hit(90., 89.4, Vec3::new(-1700., 1400., 0.), &[])[0], "roof");
    let down = hit(90., 89.4, Vec3::new(0., 700., 0.), &[]);
    assert_eq!(down[0], "bonnet");
    assert!(down.contains(&"head") && down.contains(&"block") && down.contains(&"crankshaft"), "{down:?}");
    assert_ne!(hit(90., 89.4, Vec3::new(0., 700., 0.), &[System::Body])[0], "bonnet");
}

#[test]
fn a_point_on_screen_and_its_ray_agree() {
    for &(_, yaw, pitch) in VIEWS {
        let cam = Camera { target: Vec3::new(-1000., 600., 100.), yaw: yaw.to_radians(), pitch: pitch.to_radians(), dist: 5000. };
        let q = Vec3::new(-300., 900., -400.);
        let c = cam.matrix(1.7).project_point3(q);
        let (o, d) = cam.ray(Vec2::new(c.x, c.y), 1.7);
        assert!((q - o).cross(d).length() < 2., "view {yaw} {pitch}");
    }
}

#[test]
fn views_show_the_whole_car_the_right_way_round() {
    let at = |yaw: f32, pitch: f32, p: Vec3| {
        let points = CAR.parts.iter().flat_map(|p| corners(p.lo, p.hi));
        let cam = Camera::framing(Vec3::new(-1475., 580., 0.), points, yaw.to_radians(), pitch.to_radians(), 1.4);
        for q in CAR.parts.iter().flat_map(|p| corners(p.lo, p.hi)) {
            let c = cam.matrix(1.4).project_point3(q);
            assert!(c.x.abs() <= 1. && c.y.abs() <= 1. && c.z.abs() <= 1., "{q} is off screen at {yaw} {pitch}");
        }
        cam.matrix(1.4).project_point3(p)
    };
    let nose = Vec3::new(700., 600., 0.);
    let right_side = Vec3::new(-1000., 600., 800.);
    assert!(at(90., 4., nose).x > 0.5, "from the right the nose points right");
    assert!(at(-90., 4., nose).x < -0.5, "from the left it points left");
    assert!(at(0., 4., right_side).x < -0.2, "from the front the driver's side is on your left");
    assert!(at(180., 4., right_side).x > 0.2, "from behind it is on your right");
    assert!(at(90., 89.4, nose).x > 0.5);
    assert!(at(90., -89.4, nose).x > 0.5);
    assert!(at(40., 20., nose).x.abs() < 1.);
}

#[test]
fn wires_can_be_picked() {
    let w = CAR.wires.iter().position(|w| w.circuit == "Petrol gauge" && w.code == "GB").unwrap();
    let cam = Camera { target: Vec3::new(-1500., 700., 0.), yaw: 1.2, pitch: 0.3, dist: 7000. };
    let m = cam.matrix(1.6);
    let size = Vec2::new(1600., 1000.);
    let mid = CAR.wires[w].path[CAR.wires[w].path.len() / 2];
    let c = m.project_point3(mid);
    let at = Vec2::new((c.x * 0.5 + 0.5) * size.x, (0.5 - c.y * 0.5) * size.y);
    assert_eq!(wire_under(&CAR, m, size, at, 5., |i| i == w), Some(w));
    assert_eq!(wire_under(&CAR, m, size, at + Vec2::new(0., 300.), 5., |i| i == w), None);
}

fn temp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("jagviewer-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn progress_survives_a_restart() {
    let dir = temp("save");
    let mut s = Store::open_in(&dir);
    assert!(s.problem.is_none());
    s.set("bonnet", |r| r.status = Status::Fitted);
    s.set("dynamo", |r| r.notes = "Sent off \"12 V\"\nback in März".into());
    s.set("coil", |r| r.status = Status::Removed);
    s.set("coil", |r| r.status = Status::ToDo);
    s.save();
    assert!(!s.dirty() && s.problem.is_none());
    let s = Store::open_in(&dir);
    assert_eq!(s.status("bonnet"), Status::Fitted);
    assert_eq!(s.notes("dynamo"), "Sent off \"12 V\"\nback in März");
    assert_eq!(s.status("coil"), Status::ToDo);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_damaged_file_falls_back_to_the_previous_save() {
    let dir = temp("damaged");
    let mut s = Store::open_in(&dir);
    s.set("bonnet", |r| r.status = Status::Removed);
    s.save();
    s.set("bonnet", |r| r.status = Status::Fitted);
    s.save();
    std::fs::write(dir.join("progress.json"), "{ half a fi").unwrap();
    let mut s = Store::open_in(&dir);
    assert!(s.problem.is_some());
    assert_eq!(s.status("bonnet"), Status::Removed);
    assert!(dir.join("progress.unreadable.json").exists());
    // Saving again must not replace the good backup with the damaged file.
    s.set("coil", |r| r.status = Status::Fitted);
    s.save();
    assert_eq!(Store::open_in(&dir).status("coil"), Status::Fitted);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_that_cannot_be_written_is_reported() {
    let dir = temp("blocked");
    std::fs::write(&dir, "a file where the folder should be").unwrap();
    let mut s = Store::open_in(&dir);
    s.set("bonnet", |r| r.status = Status::Fitted);
    s.save();
    assert!(s.dirty(), "unsaved work must stay marked unsaved");
    assert!(s.problem.is_some());
    std::fs::remove_file(dir).unwrap();
}
