use crate::camera::{Camera, VIEWS, corners, parts_under, wire_under};
use crate::model::{Car, End, System, cable_name};
use crate::parts::wiring::CIRCUITS;
use crate::app::{FolderField, PAINTS};
use crate::settings::{Accent, Settings};
use crate::store::{Details, Found, Paint, Status, Store};
use crate::theme;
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

fn named(name: &str) -> Details {
    Details { name: name.into(), ..Details::default() }
}

#[test]
fn a_car_keeps_its_name_and_old_files_still_open() {
    let dir = temp("name");
    std::fs::create_dir_all(&dir).unwrap();
    // As written by version 1, which had no car details.
    std::fs::write(dir.join("progress.json"), r#"{"version":1,"parts":{"bonnet":{"status":"Fitted"}}}"#).unwrap();
    assert_eq!(Store::look_in(&dir), Found::Car(None));
    let mut s = Store::open_in(&dir);
    assert!(s.details().is_none() && s.problem.is_none());
    s.set_details(Details { paint: Some(Paint { name: "Black".into(), rgb: [20, 20, 22] }), ..named("Grace") });
    s.save();
    assert_eq!(Store::look_in(&dir), Found::Car(Some("Grace".into())));
    let s = Store::open_in(&dir);
    assert_eq!(s.details().unwrap().paint.as_ref().unwrap().name, "Black");
    assert_eq!(s.status("bonnet"), Status::Fitted);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn two_pcs_sharing_a_folder_keep_both_sets_of_changes() {
    let dir = temp("shared");
    let mut a = Store::open_in(&dir);
    a.set_details(named("Grace"));
    a.set("bonnet", |r| r.status = Status::Removed);
    a.set("coil", |r| r.status = Status::OnOrder);
    a.save();
    let mut b = Store::open_in(&dir);
    b.set("dynamo", |r| r.status = Status::Fitted);
    b.set("bonnet", |r| r.notes = "At the paint shop".into());
    b.set("coil", |r| r.status = Status::ToDo);
    b.save();
    a.set("bonnet", |r| r.status = Status::Fitted);
    a.set("starter", |r| r.status = Status::Removed);
    a.save();
    for s in [&a, &Store::open_in(&dir)] {
        assert_eq!(s.status("bonnet"), Status::Fitted);
        assert_eq!(s.notes("bonnet"), "At the paint shop");
        assert_eq!(s.status("dynamo"), Status::Fitted);
        assert_eq!(s.status("starter"), Status::Removed);
        assert_eq!(s.status("coil"), Status::ToDo, "undone on the other PC");
        assert_eq!(s.details().unwrap().name, "Grace");
    }
    assert!(b.refresh() && !b.refresh());
    assert_eq!(b.status("starter"), Status::Removed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_car_can_move_to_a_new_folder_but_never_onto_another() {
    let (old, new) = (temp("old"), temp("new"));
    let mut s = Store::open_in(&old);
    s.set_details(named("Grace"));
    s.set("bonnet", |r| r.status = Status::Fitted);
    s.save();
    assert_eq!(Store::look_in(&new), Found::Nothing);
    let moved = s.copy_to(&new).unwrap();
    assert_eq!((moved.status("bonnet"), moved.folder()), (Status::Fitted, new.as_path()));
    assert_eq!(Store::look_in(&old), Found::Car(Some("Grace".into())), "the old copy stays");
    assert!(s.copy_to(&new).is_err());
    let blocked = temp("blocked2");
    std::fs::write(&blocked, "a file").unwrap();
    assert!(s.copy_to(&blocked).is_err());
    std::fs::remove_file(blocked).unwrap();
    std::fs::remove_dir_all(old).unwrap();
    std::fs::remove_dir_all(new).unwrap();
}

#[test]
fn a_missing_file_falls_back_to_the_previous_save() {
    let dir = temp("missing");
    let mut s = Store::open_in(&dir);
    s.set("bonnet", |r| r.status = Status::Removed);
    s.save();
    s.set("coil", |r| r.status = Status::Fitted);
    s.save();
    std::fs::remove_file(dir.join("progress.json")).unwrap();
    assert_eq!(Store::look_in(&dir), Found::Car(None));
    let s = Store::open_in(&dir);
    assert!(s.problem.is_some());
    assert_eq!(s.status("bonnet"), Status::Removed);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn preferences_survive_a_restart_and_damage() {
    let dir = temp("prefs");
    let file = dir.join("settings.json");
    assert_eq!(Settings::load(&file), (Settings::default(), None));
    let s = Settings { folder: Some(dir.clone()), light: true, accent: Accent::Paint, size: 115, left: false, ..Settings::default() };
    s.save(&file).unwrap();
    assert_eq!(Settings::load(&file), (s, None));
    // Written by a later or earlier version: anything missing takes its usual value.
    std::fs::write(&file, r#"{"light":true,"size":900,"something_new":1}"#).unwrap();
    let (s, problem) = Settings::load(&file);
    assert!(s.light && s.size == 150 && s.accent == Accent::Oxblood && problem.is_none());
    assert!(s.left && s.right, "both side panels are open until someone closes them");
    std::fs::write(&file, "{ half").unwrap();
    let (s, problem) = Settings::load(&file);
    assert!(s == Settings::default() && problem.is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_paint_can_be_read_and_seen() {
    let ctx = eframe::egui::Context::default();
    let paints = PAINTS.iter().map(|p| p.1).chain([[0; 3], [255; 3], [255, 255, 0], [0, 0, 255]]);
    for light in [false, true] {
        for c in paints.clone() {
            theme::apply(&ctx, &Settings { light, accent: Accent::Paint, ..Settings::default() }, Some(c));
            let p = theme::pal();
            assert_eq!(p.light, light);
            assert!(theme::contrast(theme::line_shade(c), p.back) >= 3., "{c:?} line, light {light}");
            assert!(theme::contrast(theme::ink(c), p.panel) >= 4.5, "{c:?} text, light {light}");
            assert!(theme::contrast(p.text, p.select) >= 5.5 && theme::contrast(p.quiet, p.select) >= 4., "{c:?} selected row, light {light}");
            assert!(theme::contrast(p.select, p.panel) >= 1.2, "{c:?} selection cannot be seen, light {light}");
        }
        let p = theme::palette(light, Accent::Oxblood.rgb(None));
        for (fg, bg) in [(p.text, p.panel), (p.text, p.back), (p.text, p.raised), (p.quiet, p.panel), (p.quiet, p.back), (p.gold, p.panel), (p.text, p.alert)] {
            assert!(theme::contrast(fg, bg) >= 4.5, "{fg:?} on {bg:?}");
        }
    }
}

#[test]
fn folders_are_checked_as_they_are_typed() {
    assert!(FolderField::check("Documents").is_err());
    assert!(FolderField::check("").is_err());
    assert_eq!(FolderField::check(" \"C:\\My Jaguar\" ").unwrap(), std::path::PathBuf::from("C:\\My Jaguar"));
    assert!(FolderField::check(&std::env::current_exe().unwrap().display().to_string()).is_err());
}

#[test]
fn the_mascot_is_whole_and_stands_clear_of_the_bonnet() {
    let start = std::time::Instant::now();
    let m = crate::parts::leaper::leaper(Vec3::ZERO, 0.);
    println!("mascot: {} triangles, {} lines, {:?}", m.tris.len(), m.lines.len(), start.elapsed());
    let (lo, hi) = m.bounds();
    let length = hi.x - lo.x;
    assert!((length - 198.).abs() < 6., "nose to tail {length}");
    assert!((lo.z + hi.z).abs() < 0.5, "both sides alike");
    // A closed skin: every edge is shared by exactly two triangles, running opposite ways.
    let key = |p: Vec3| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    let mut edges = std::collections::HashMap::new();
    for t in &m.tris {
        for i in 0..3 {
            *edges.entry((key(t[i]), key(t[(i + 1) % 3]))).or_insert(0) += 1;
        }
    }
    let open = edges.iter().filter(|(e, _)| !edges.contains_key(&(e.1, e.0))).count();
    assert_eq!(open, 0, "holes in the skin");
    // Outward facing: the enclosed volume comes out positive.
    let volume: f32 = m.tris.iter().map(|t| t[0].dot(t[1].cross(t[2])) / 6.).sum();
    assert!((80_000.0..200_000.).contains(&volume), "volume {volume}");
    // Only the foot touches the bonnet.
    let part = &CAR.parts[CAR.id("mascot")];
    for p in part.mesh.tris.iter().flatten() {
        let clear = p.y - crate::parts::body::hull(p.x, 7.).y;
        assert!(clear > -3., "sunk into the bonnet at {p}");
        assert!(clear > 0.8 || (430.0..512.).contains(&p.x), "touches the bonnet at {p}: {clear}");
    }
}

#[test]
fn the_bonnet_and_boot_close_without_gaps() {
    use crate::parts::body::hull;
    let first = |o: Vec3, d: Vec3| crate::camera::parts_under(&CAR, o, d, |_| true).first().map(|&i| CAR.parts[i].id.as_str()).unwrap_or("nothing");
    let mut seen = std::collections::BTreeMap::new();
    let mut look = |at: Vec3, d: Vec3, wanted: &[&str]| {
        let id = first(at - d * 600., d);
        if !wanted.iter().any(|w| id.starts_with(w)) {
            seen.entry(id).or_insert_with(Vec::new).push(at.round());
        }
    };
    let outside = ["bonnet", "front_wing", "scuttle", "mascot", "sidelamp", "headlamp", "wiper", "grille", "boot_lid", "rear_wing", "tail_panel", "tonneau", "boot_plinth", "number", "reverse", "fuel_flap"];
    // Along both joins, from above and from a little to each side.
    for (x0, x1) in [(-635, 650), (-3630, -2885)] {
        for x in (x0..x1).step_by(7) {
            let edge = hull(x as f32, 5.);
            for side in [-1., 1.] {
                for off in -16..=16 {
                    let at = Vec3::new(edge.x, edge.y, (edge.z + off as f32 * 0.5) * side);
                    for lean in [-0.5, 0., 0.5] {
                        look(at, Vec3::new(0., -1., lean).normalize(), &outside);
                    }
                }
            }
        }
    }
    // Over the top of the bonnet, for anything standing through it.
    for x in (-630..650).step_by(10) {
        for z in (-597..=600).step_by(10) {
            look(Vec3::new(x as f32, 900., z as f32), Vec3::NEG_Y, &outside);
        }
    }
    // Along its front edge, looking back and down over the grille.
    for z in -130..=130 {
        for y in (838..862).step_by(2) {
            look(Vec3::new(655., y as f32, z as f32), Vec3::new(-1., -0.35, 0.).normalize(), &outside);
        }
    }
    // Room underneath, or the outline of a part shows on the bonnet.
    for p in CAR.parts.iter().filter(|p| !outside.iter().any(|w| p.id.starts_with(w))) {
        for q in p.mesh.tris.iter().flatten().filter(|q| (-640.0..655.).contains(&q.x)) {
            let room = crate::parts::body::skin_over(q.x, q.z).map_or(99., |y| y - q.y);
            assert!(room > 8., "{} is {room:.1} mm under the bonnet at {q}", p.id);
        }
    }
    assert!(seen.is_empty(), "showing through: {:?}", seen.iter().map(|(k, v)| (k, v.len(), v[0], v[v.len() - 1])).collect::<Vec<_>>());
}

#[test]
fn the_sides_close_without_gaps() {
    use crate::parts::{HUB_Y, REAR_AXLE, body::hull};
    let outside = ["front_wing", "front_door", "rear_door", "rear_wing", "rear_spat", "a_post", "b_post", "sill", "waist", "rear_quarter", "fuel_flap", "front_tyre", "rear_tyre", "bonnet", "boot_lid", "sidelamp"];
    // Closely at the joins and round the wheels, then more widely over the panels.
    let joins = [-732., -1659., -2444.].into_iter().flat_map(|j| (-7..=7).map(move |i| j + i as f32 * 2. + 0.4));
    let wheels = [0., REAR_AXLE].into_iter().flat_map(|a| (0..16).flat_map(move |i| [a - 355. - i as f32 * 7., a + 355. + i as f32 * 7.]));
    let stations: Vec<f32> = joins.chain(wheels).chain((-105..18).map(|i| i as f32 * 29.)).collect();
    let look = |side: f32| {
        let mut seen = std::collections::BTreeMap::new();
        for &x in &stations {
            // Between the doors the side runs right up to the windows. Beyond them it curves over.
            let top = if (-2460.0..-700.).contains(&x) { 4.95 } else { 3.8 };
            let (low, high) = (hull(x, 0.4).y.max(306.), hull(x, top).y);
            for step in 0..((high - low) / 9.) as i32 {
                let y = low + step as f32 * 9. + 0.3;
                // The wheel openings themselves are meant to be open.
                if [(0., 377.), (REAR_AXLE, 354.)].iter().any(|(a, r)| Vec2::new(x - a, (y - HUB_Y).max(0.)).length() < *r) {
                    continue;
                }
                for lean in [-0.4, 0., 0.4] {
                    // A slanting look near a wheel passes into its opening.
                    if lean != 0. && [0., REAR_AXLE].iter().any(|a| (x - a).abs() < 460. && y < 800.) {
                        continue;
                    }
                    let d = Vec3::new(lean, 0., -side).normalize();
                    let o = Vec3::new(x, y, hull(x, 2.5).z * side) - d * 300.;
                    let id = parts_under(&CAR, o, d, |_| true).first().map(|&i| CAR.parts[i].id.as_str()).unwrap_or("nothing");
                    if !outside.iter().any(|w| id.starts_with(w)) {
                        seen.entry(id).or_insert_with(Vec::new).push((x, y, lean));
                    }
                }
            }
        }
        assert!(seen.is_empty(), "showing through: {:?}", seen.iter().map(|(k, v)| (k, v.len(), v[0], v[v.len() / 2], v[v.len() - 1])).collect::<Vec<_>>());
    };
    std::thread::scope(|s| {
        s.spawn(|| look(-1.));
        s.spawn(|| look(1.));
    });
}

#[test]
fn the_windows_close_without_gaps() {
    use crate::mesh::{ray_box, ray_tri};
    use crate::parts::body::{hull, rear_glass, roof, screen};
    let steps = |n: i32| (0..=n).map(move |i| i as f32 / n as f32);
    // Points over each window and a little past its edges, and which way is outwards.
    let mut looks: Vec<(&str, Vec3, Vec3)> = vec![];
    for a in steps(70) {
        for t in steps(26) {
            let (lo, hi) = (hull(-775. - 1650. * a, 5.), roof(-1100. - 1290. * a, 0.));
            let q = (lo - Vec3::Y * 12.).lerp(hi + Vec3::Y * 4., t);
            looks.push(("right side", q, Vec3::new(0., 0.35, 1.)));
            looks.push(("left side", q * Vec3::new(1., 1., -1.), Vec3::new(0., 0.35, -1.)));
        }
    }
    // An odd count, so that no look falls exactly on the seam down the middle of the car.
    for a in steps(61) {
        for t in steps(18) {
            looks.push(("windscreen", screen(-0.02 + 1.04 * a, -0.03 + 1.06 * t), Vec3::new(1., 0.8, 0.)));
            looks.push(("rear window", rear_glass(-0.06 + 1.12 * a, -0.04 + 1.1 * t), Vec3::new(-0.7, 1., 0.)));
        }
    }
    let outside = ["windscreen", "front_quarterlight", "front_door", "rear_door", "rear_window", "roof", "a_post", "b_post", "rear_quarter", "tonneau", "scuttle", "waist", "bonnet", "front_wing", "rear_wing", "boot_lid", "wiper", "wheelbox"];
    let leaks = |some: &[(&'static str, Vec3, Vec3)]| {
        let mut out = vec![];
        for &(window, at, face) in some {
            let across = face.cross(Vec3::Y).normalize();
            for (u, w) in [(0., 0.), (0.8, 0.), (-0.8, 0.), (0., 0.5), (0., -0.35)] {
                let back = (face.normalize() + across * u + Vec3::Y * w).normalize();
                let (o, d) = (at + back * 400., -back);
                let first = CAR.parts.iter().filter(|p| ray_box(o, d, p.lo, p.hi))
                    .filter_map(|p| p.mesh.tris.iter().filter_map(|t| ray_tri(o, d, t)).min_by(f32::total_cmp).map(|t| (t, p.id.as_str())))
                    .min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::MAX, "nothing"));
                // Reaching far past the window means it went through, whatever it then hit.
                if first.0 > 480. || !outside.iter().any(|w| first.1.starts_with(w)) {
                    out.push((window, first.1, at.round(), (u, w)));
                }
            }
        }
        out
    };
    let found: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = looks.chunks(looks.len() / 6 + 1).map(|c| s.spawn(move || leaks(c))).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    for window in ["right side", "left side", "windscreen", "rear window"] {
        let here: Vec<_> = found.iter().filter(|f| f.0 == window).collect();
        println!("{window}: {} leaks {:?}", here.len(), here.iter().step_by(here.len() / 12 + 1).map(|f| (f.1, f.2, f.3)).collect::<Vec<_>>());
    }
    assert!(found.is_empty(), "{} gaps round the windows", found.len());
}

#[test]
fn the_wipers_lie_on_the_outside_of_the_glass() {
    for id in ["wiper_arm_lh", "wiper_arm_rh"] {
        let part = CAR.parts.iter().find(|p| p.id == id).unwrap();
        for q in part.mesh.tris.iter().map(|t| (t[0] + t[1] + t[2]) / 3.) {
            // From just off the glass, looking back at it, the glass must still be ahead.
            let d = Vec3::new(-0.73, -0.68, 0.);
            let behind = parts_under(&CAR, q, d, |p| ["windscreen", "windscreen_seal", "scuttle", "scuttle_vent"].contains(&CAR.parts[p].id.as_str()));
            assert!(!behind.is_empty(), "{id} is behind the glass at {q}");
        }
    }
}

#[test]
fn headings_and_their_buttons_never_overlap() {
    use eframe::egui::{self, Shape};
    let ctx = egui::Context::default();
    theme::fonts(&ctx);
    theme::apply(&ctx, &Settings::default(), None);
    let mut rows = std::collections::BTreeSet::new();
    for width in (120..=460).step_by(5) {
        let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600., 300.))), ..Default::default() };
        let draw = |ui: &mut egui::Ui| {
            ui.set_max_width(width as f32);
            crate::app::head_with_buttons(ui, "Parts by system", &[("Hide all", ""), ("Show all", "")]);
        };
        // The fonts are ready from the second frame.
        ctx.run_ui(input(), draw).textures_delta.clear();
        let mut out = ctx.run_ui(input(), draw);
        out.textures_delta.clear();
        let words: Vec<egui::Rect> = out.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Text(t) => Some(t.galley.rect.translate(t.pos.to_vec2())),
            _ => None,
        }).collect();
        assert_eq!(words.len(), 3, "at {width}");
        for (i, a) in words.iter().enumerate() {
            assert!(a.right() <= width as f32 + 10., "runs off the panel at {width}");
            for b in &words[i + 1..] {
                assert!(!a.intersects(*b), "text overlaps at {width}: {a:?} {b:?}");
            }
        }
        rows.insert((words[0].center().y - words[1].center().y).abs() < 4.);
    }
    assert_eq!(rows.len(), 2, "one row when wide and two when narrow");
}
