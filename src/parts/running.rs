//! Clutch, gearbox, axle, suspension, steering, brakes and wheels.

use super::{CRANK_Y, FRONT_Z, HUB_Y, REAR_AXLE, REAR_Z};
use crate::mesh::{Mesh, v};
use crate::model::{Car, System::*, p};
use glam::Vec3;

pub fn add(car: &mut Car) {
    transmission(car);
    axle(car);
    front_suspension(car);
    rear_suspension(car);
    steering(car);
    brakes(car);
    wheels(car);
}

fn both(m: Mesh) -> Mesh {
    m.clone() + m.mirror()
}

fn transmission(car: &mut Car) {
    let t = Transmission;
    let y = CRANK_Y;
    let back = v(-1., 0., 0.);
    car.add(t, p("clutch_plate", "Clutch driven plate", "Fig 5.2", 105,
        "Borg and Beck single dry plate, 9.84 to 9.87 in outside diameter, six damper springs in the hub.",
        Mesh::annulus(v(-474., y, 0.), Vec3::X, 86., 125., 9.) + Mesh::annulus(v(-474., y, 0.), Vec3::X, 16., 60., 14.)));
    car.add(t, p("clutch_cover", "Clutch cover and pressure plate", "Fig 5.2", 105,
        "Borg and Beck 10A6-G with twelve thrust springs. Bolted and dowelled to the flywheel.",
        Mesh::ring(v(-480., y, 0.), back, &[(0., 90.), (0., 148.), (10., 150.), (46., 128.), (52., 60.), (44., 60.)])));
    car.add(t, p("release_bearing", "Clutch release bearing and fork", "Fig 5.2", 105,
        "Graphite faced ring carried in a fork. Check the graphite has not worn down to its holder.",
        Mesh::annulus(v(-548., y, 0.), Vec3::X, 28., 52., 18.) + Mesh::pipe(&[v(-556., y, 40.), v(-566., y - 10., 100.), v(-570., y - 30., 176.)], 9.)));
    car.add(t, p("bellhousing", "Clutch housing", "Fig 6.1", 121,
        "Joins the gearbox to the engine. Eight bolts hold it to the gearbox: two are wired, the rest have tab washers.",
        Mesh::lathe(v(-436., y, 0.), back, &[(0., 188.), (12., 188.), (16., 176.), (110., 166.), (190., 112.), (204., 112.)])));
    car.add(t, p("clutch_slave", "Clutch slave cylinder", "Fig 5.3", 105,
        "On the right-hand side of the clutch housing, with the bleed nipple.",
        Mesh::cyl(v(-500., 392., 196.), v(-590., 392., 196.), 19.) + Mesh::cyl(v(-590., 392., 196.), v(-622., 392., 190.), 5.)));
    car.add(t, p("clutch_hose", "Clutch hydraulic pipe and hose", "Fig 5.3", 105,
        "From the master cylinder on the bulkhead down to the slave cylinder.",
        Mesh::pipe(&[v(-440., 800., 268.), v(-420., 740., 262.), v(-440., 560., 245.), v(-480., 430., 215.), v(-498., 392., 198.)], 5.)));
    car.add(t, p("gearbox", "Gearbox", "Fig 6.1", 121,
        "Four speeds, synchromesh on second, third and top. Prefix GBN means it has the longer mainshaft for overdrive. Comes out with the engine as one unit. Number on the left rear corner and the top cover. Combined level and filler plug on the left.",
        Mesh::front(&[(-92., 330.), (92., 330.), (104., 430.), (96., 520.), (-96., 520.), (-104., 430.)], -640., -900.) + Mesh::cyl(v(-640., y, 0.), v(-462., y, 0.), 14.)));
    car.add(t, p("gearbox_cover", "Gearbox top cover and selectors", "Fig 6.1", 121,
        "Ten setscrews and two nuts on GB boxes. Put the lever in neutral before lifting it. The reverse and overdrive switches screw into it.",
        Mesh::front(&[(-88., 522.), (88., 522.), (70., 560.), (-70., 560.)], -648., -892.) + Mesh::cyl(v(-840., 560., 0.), v(-846., 600., 0.), 32.)));
    car.add(t, p("gear_lever", "Gear lever", "Ch 1, section 5", 21,
        "Unscrew the knob and take off the cover before lifting the gearbox dome.",
        Mesh::pipe(&[v(-845., 596., 0.), v(-870., 690., 0.), v(-990., 800., 0.)], 7.) + Mesh::ball(v(-998., 812., 0.), 21.)));
    car.add(t, p("overdrive", "Overdrive (Laycock de Normanville)", "Fig 6.28", 134,
        "Hydraulic epicyclic unit on the back of the gearbox, working on top gear only. It shares the gearbox oil.",
        Mesh::lathe(v(-900., y, 0.), back, &[(0., 98.), (70., 98.), (90., 112.), (210., 112.), (240., 92.), (330., 56.), (376., 44.)])
            + Mesh::block(v(-1060., 322., 0.), v(130., 40., 120.))));
    car.add(t, p("overdrive_solenoid", "Overdrive solenoid", "Fig 6.29", 135,
        "Works the operating valve lever on the side of the unit. The lever has a setting hole for a 3/16 in rod. Which side it faces is estimated.",
        Mesh::cyl(v(-1090., 372., -130.), v(-1010., 372., -130.), 26.) + Mesh::block(v(-1115., 380., -118.), v(40., 60., 14.))).est());
    car.add(t, p("speedo_cable", "Speedometer cable", "Ch 10, section 31", 208,
        "Flexible drive from the back of the overdrive to the speedometer.",
        Mesh::pipe(&[v(-1250., 452., 50.), v(-1240., 462., 120.), v(-1080., 480., 175.), v(-860., 560., 180.), v(-730., 740., 150.), v(-745., 868., 105.), v(-790., 876., 98.)], 5.)).est());
    car.add(t, p("propshaft", "Propeller shaft", "Fig 7.2", 152,
        "One-piece Hardy Spicer tube, 34 1/32 in (864.5 mm) for a 3.4 with overdrive, with a sliding spline at the front.",
        Mesh::cyl(v(-1520., 418., 0.), v(-2384., 350., 0.), 38.) + Mesh::cone(v(-1400., 427., 0.), v(-1520., 418., 0.), 24., 36.)));
    let joint = |x: f32, y: f32| {
        Mesh::cyl(v(x, y - 40., 0.), v(x, y + 40., 0.), 12.) + Mesh::cyl(v(x, y, -40.), v(x, y, 40.), 12.)
            + Mesh::annulus(v(x + 34., y, 0.), Vec3::X, 14., 48., 9.) + Mesh::block(v(x + 16., y, 0.), v(30., 24., 82.)) + Mesh::block(v(x - 16., y, 0.), v(30., 82., 24.))
    };
    car.add(t, p("uj_front", "Front universal joint", "Fig 7.2", 152,
        "Needle roller joint. Four bolts to the gearbox flange. Mark the flanges so they go back the same way.", joint(-1345., y)));
    car.add(t, p("uj_rear", "Rear universal joint", "Fig 7.2", 152,
        "Needle roller joint. Its yokes must line up with the front ones (Fig 7.16).",
        joint(2430., 347.).map(|q| v(-q.x, q.y, q.z))));
}

fn axle(car: &mut Car) {
    let t = Transmission;
    let c = v(REAR_AXLE, HUB_Y, 0.);
    car.add(t, p("diff", "Differential and axle casing", "Fig 8.1", 161,
        "Salisbury 4HA hypoid axle, 2 3/4 pints of oil. Drive gear and pinion are a matched pair: never change one alone. A Thornton Powr-Lok limited slip unit was an option.",
        Mesh::lathe(c + v(-135., 0., 0.), Vec3::X, &[(0., 70.), (22., 118.), (60., 138.), (160., 132.), (190., 84.), (236., 52.)])
            + both(Mesh::cyl(c + v(0., 0., 105.), c + v(0., 0., 560.), 36.))));
    car.add(t, p("crownwheel", "Crownwheel and pinion", "Fig 8.1", 161,
        "Backlash is etched on the drive gear, 0.004 in minimum. Set pinion depth with shims.",
        Mesh::annulus(c + v(0., 0., -42.), Vec3::Z, 55., 102., 24.) + Mesh::cone(c + v(72., 6., 0.), c + v(112., 6., 0.), 40., 34.) + Mesh::cyl(c + v(112., 6., 0.), c + v(240., 14., 0.), 17.)));
    car.add(t, p("pinion_flange", "Pinion flange and oil seal", "Fig 8.1", 161,
        "Pinion nut 120 to 130 lb ft. Mark the flange and nut before taking it off, so the bearing preload is kept.",
        Mesh::annulus(c + v(258., 14., 0.), Vec3::X, 16., 50., 12.) + Mesh::cyl(c + v(234., 14., 0.), c + v(254., 14., 0.), 30.)));
    car.pair(t, p("half_shaft", "Axle shaft", "Fig 8.1", 161,
        "Endfloat with disc brakes 0.003 to 0.005 in, set by shims at the brake caliper mounting.",
        Mesh::cyl(c + v(0., 0., 60.), c + v(0., 0., 600.), 16.) + Mesh::annulus(c + v(0., 0., 566.), Vec3::Z, 18., 40., 26.)));
}

fn front_suspension(car: &mut Car) {
    let s = Suspension;
    car.add(s, p("crossmember", "Front suspension crossmember", "Fig 11.2 (2)", 225,
        "Fabricated steel beam carrying the whole front suspension, with a turret for each spring. The complete assembly drops out on four rubber mountings.",
        Mesh::block(v(20., 235., 0.), v(110., 66., 660.))
            + both(Mesh::ring(v(12., 250., 440.), Vec3::Y, &[(0., 76.), (0., 92.), (150., 84.), (268., 56.), (274., 50.), (150., 78.)]))
            + both(Mesh::pipe(&[v(-20., 240., 320.), v(-160., 262., 345.), v(-330., 262., 362.)], 22.))));
    car.pair(s, p("subframe_mount", "Front subframe mountings", "Fig 11.2 (4, 6)", 225,
        "Rubber mountings between the suspension assembly and the body: one at the front and one at the rear on each side.",
        Mesh::cyl(v(82., 290., 345.), v(82., 340., 345.), 34.) + Mesh::block(v(-330., 262., 362.), v(70., 56., 66.))).qty(2));
    car.pair(s, p("upper_wishbone", "Front upper wishbone", "Fig 11.2 (7 to 9)", 225,
        "Pressed steel on earlier cars, forged on later ones, with rubber/steel bushes. Shims at the fulcrum set camber.",
        Mesh::pipe(&[v(110., 470., 340.), v(75., 472., 460.), v(14., 468., 588.)], 13.) + Mesh::pipe(&[v(-90., 470., 340.), v(-50., 472., 460.), v(2., 468., 588.)], 13.)
            + Mesh::cyl(v(130., 470., 336.), v(-110., 470., 336.), 11.)));
    car.pair(s, p("lower_wishbone", "Front lower wishbone", "Fig 11.2 (23)", 225,
        "One-piece fork on rubber/steel bushes. The spring seat pan bolts to it.",
        Mesh::pipe(&[v(150., 232., 235.), v(105., 222., 430.), v(16., 214., 618.)], 15.) + Mesh::pipe(&[v(-120., 232., 235.), v(-85., 222., 430.), v(4., 214., 618.)], 15.)
            + Mesh::cyl(v(172., 232., 232.), v(-142., 232., 232.), 11.)));
    car.pair(s, p("front_spring", "Front coil spring", "Fig 11.2 (28)", 225,
        "About 6 1/2 coils of 0.635 in bar. DANGER: held under heavy load. Follow the compressor method in section 5 and never undo the seat pan without it.",
        Mesh::coil(v(12., 222., 440.), v(12., 480., 440.), 62., 8., 6.5)));
    car.pair(s, p("spring_pan", "Front spring seat pan", "Fig 11.2 (27)", 225,
        "Bolted under the lower wishbone. The damper bracket fixes to it.", Mesh::lathe(v(12., 200., 440.), Vec3::Y, &[(0., 62.), (6., 88.), (22., 90.)])));
    car.pair(s, p("front_damper", "Front damper", "Fig 11.2 (34)", 225,
        "Telescopic, up the middle of the spring. Work it a few strokes upright before fitting to clear air.",
        Mesh::lathe(v(12., 176., 440.), Vec3::Y, &[(0., 12.), (22., 12.), (26., 25.), (230., 25.), (232., 7.), (366., 7.)])));
    car.pair(s, p("stub_axle_carrier", "Stub axle carrier", "Fig 11.2 (53)", 225,
        "Upright between the two ball joints, holding the stub axle. Swivel inclination differs between Mk 1 (6 3/4 degrees) and later cars (3 1/2), so do not mix them.",
        Mesh::pipe(&[v(8., 236., 626.), v(6., 330., 612.), v(8., 446., 594.)], 21.) + Mesh::cone(v(0., HUB_Y, 610.), v(0., HUB_Y, 726.), 24., 12.)));
    car.pair(s, p("upper_ball_joint", "Upper wishbone ball joint", "Fig 11.2 (16)", 225,
        "Bolted between the two wishbone levers. Replace as a unit.", Mesh::cyl(v(8., 446., 594.), v(8., 484., 590.), 23.)));
    car.pair(s, p("lower_ball_joint", "Lower wishbone ball joint", "Fig 11.2 (41 to 46)", 225,
        "Adjusted with shims under the cap. Has a grease nipple.", Mesh::cyl(v(10., 196., 624.), v(10., 238., 624.), 25.)));
    car.pair(s, p("front_hub", "Front wheel hub", "Fig 11.2 (60)", 225,
        "Two taper roller bearings. Splined outer end for wire wheels.",
        Mesh::lathe(v(0., HUB_Y, 640.), Vec3::Z, &[(0., 40.), (10., 72.), (20., 72.), (24., 42.), (56., 40.), (128., 38.), (130., 30.)])));
    car.add(s, p("anti_roll_bar", "Anti-roll bar", "Fig 11.15", 231,
        "Runs ahead of the axle between the lower wishbones. Tighten its bushes only with the car's weight on the wheels.",
        Mesh::pipe(&[v(40., 262., 520.), v(120., 268., 500.), v(275., 262., 440.), v(300., 255., 330.), v(300., 250., 0.), v(300., 255., -330.), v(275., 262., -440.), v(120., 268., -500.), v(40., 262., -520.)], 10.)));
    car.pair(s, p("anti_roll_link", "Anti-roll bar link and bracket", "Fig 11.15", 231,
        "Short link at the wishbone and a rubber-bushed bracket at the chassis member.",
        Mesh::cyl(v(40., 262., 520.), v(40., 218., 520.), 8.) + Mesh::block(v(296., 275., 360.), v(40., 50., 46.))));
}

fn rear_suspension(car: &mut Car) {
    let s = Suspension;
    let leaf = |k: i32| {
        let half = 400. - 72. * k as f32;
        let y = |x: f32| 262. - 9. * k as f32 - 40. * ((x + 2390.) / 400.).powi(2);
        let (x0, x1) = (-2390. + half, -2390. - half);
        Mesh::patch(5, 1, move |a, t| { let x = x0 + (x1 - x0) * a; v(x, y(x), 430. + 57. * (t - 0.5)) })
            + Mesh::patch(5, 1, move |a, t| { let x = x0 + (x1 - x0) * a; v(x, y(x) - 7., 430. + 57. * (t - 0.5)) })
    };
    car.pair(s, p("rear_spring", "Rear road spring", "Fig 11.20 (1)", 233,
        "Cantilever leaf spring, five leaves 2 1/4 in wide with rubber inserts. Clamped at the middle, eye bolted to the axle. Replace in pairs. Tighten the eye bolt only with the car's weight on the wheels.",
        (0..5).map(leaf).sum::<Mesh>() + Mesh::annulus(v(-2795., 222., 430.), Vec3::Z, 13., 22., 60.)));
    car.pair(s, p("spring_clamp", "Rear spring centre clamp plate", "Fig 11.20 (4)", 233,
        "Four bolts and bonded rubbers hold the middle of the spring in the chassis box section.",
        Mesh::block(v(-2390., 276., 430.), v(150., 12., 86.)) + Mesh::block(v(-2390., 208., 430.), v(150., 12., 86.))));
    car.pair(s, p("spring_front_pad", "Rear spring front mounting pad", "Fig 11.20 (2, 3)", 233,
        "Round rubber pad bearing on an inclined plate on the chassis.", Mesh::cyl(v(-2000., 206., 430.), v(-1995., 234., 430.), 28.)));
    car.pair(s, p("rear_damper", "Rear damper", "Fig 11.20 (13)", 233,
        "Telescopic. The top nuts are reached from the front of the boot floor. Includes the bump and rebound stops.",
        Mesh::lathe(v(-2705., 228., 520.), v(245., 392., 0.), &[(0., 10.), (30., 10.), (34., 30.), (290., 30.), (292., 36.), (420., 36.), (424., 8.), (462., 8.)])));
    car.pair(s, p("torque_arm", "Torque arm", "Fig 11.20 (5)", 233,
        "Links the top of the axle to the body crossmember behind the rear seat panel, with large rubber/steel bushes.",
        Mesh::cyl(v(-2735., 430., 390.), v(-2400., 398., 390.), 13.) + Mesh::annulus(v(-2735., 430., 390.), Vec3::Z, 10., 34., 50.) + Mesh::annulus(v(-2400., 398., 390.), Vec3::Z, 10., 34., 50.)));
    car.add(s, p("panhard_rod", "Panhard rod", "Fig 11.20 (6)", 233,
        "Locates the axle sideways, from the axle to the right-hand chassis member. Its length is adjustable to centre the axle (section 16).",
        Mesh::cyl(v(-2850., 300., 60.), v(-2850., 430., 420.), 11.) + Mesh::annulus(v(-2850., 300., 60.), Vec3::X, 8., 26., 36.) + Mesh::annulus(v(-2850., 430., 420.), Vec3::X, 8., 26., 36.)).est());
}

fn steering(car: &mut Car) {
    let s = Steering;
    let (hub, dir) = (v(-1060., 900., 370.), v(-1010., 440., 85.).normalize());
    car.add(s, p("steering_wheel", "Steering wheel", "Fig 11.25", 240,
        "On splines with a split cone and nut. Mark it before removal so the spokes go back straight.",
        Mesh::torus(hub, dir, 215., 11.) + Mesh::cyl(hub - dir * 6., hub + dir * 20., 40.)
            + [90f32, 210., 330.].iter().map(|&d| {
                let side = Vec3::Z;
                let up = dir.cross(side).normalize();
                let r = d.to_radians();
                Mesh::pipe(&[hub, hub + (side * r.cos() + up * r.sin()).normalize() * 205.], 9.)
            }).sum::<Mesh>()));
    let low = v(-110., 487., 290.);
    car.add(s, p("upper_column", "Upper steering column", "Fig 11.25", 240,
        "Clamped under the dash. Contains the horn contact and carries the flasher switch.",
        Mesh::cyl(hub.lerp(low, 0.02), hub.lerp(low, 0.42), 25.)));
    car.add(s, p("lower_column", "Lower steering column and joint", "Fig 11.25", 240,
        "Universal joint and rubber coupling down to the steering box.",
        Mesh::cyl(hub.lerp(low, 0.42), hub.lerp(low, 0.97), 11.) + Mesh::cyl(hub.lerp(low, 0.40), hub.lerp(low, 0.46), 24.) + Mesh::cyl(hub.lerp(low, 0.92), hub.lerp(low, 0.96), 34.)));
    car.add(s, p("steering_box", "Steering box", "Fig 11.22", 237,
        "Burman recirculating ball, four turns lock to lock on the Mk 1. The rocker shaft clearance is adjusted in the straight-ahead position only.",
        Mesh::block(v(-90., 445., 290.), v(100., 110., 74.)) + Mesh::cyl(low - v(40., -18., 0.), v(-40., 456., 290.), 34.) + Mesh::cyl(v(-90., 390., 290.), v(-90., 320., 290.), 17.)));
    car.add(s, p("idler", "Steering idler", "Fig 11.2 (83)", 225,
        "Mirrors the steering box on the passenger's side.",
        Mesh::cyl(v(-90., 335., -290.), v(-90., 480., -290.), 24.) + Mesh::block(v(-90., 420., -318.), v(80., 70., 40.))));
    car.add(s, p("drop_arm", "Drop arm", "Fig 11.32", 242,
        "Taper splined to the rocker shaft. Line up the marks in Fig 11.24 when refitting.",
        Mesh::prism(&[v(-68., 308., 272.), v(-68., 308., 308.), v(-215., 280., 300.), v(-215., 280., 272.)], v(0., 16., 0.))));
    car.add(s, p("idler_lever", "Idler lever", "Fig 11.31", 242,
        "Same 5 7/8 in length as the drop arm. Both must be straight ahead when the track rod goes back on.",
        Mesh::prism(&[v(-68., 308., -272.), v(-68., 308., -308.), v(-215., 280., -300.), v(-215., 280., -272.)], v(0., 16., 0.))));
    car.add(s, p("track_rod", "Track rod", "Fig 11.2 (67)", 225,
        "Adjustable tube joining the drop arm and idler lever.",
        Mesh::cyl(v(-205., 268., 270.), v(-205., 268., -270.), 12.)).est());
    car.pair(s, p("tie_rod", "Tie rod and ball joints", "Fig 11.2 (66)", 225,
        "From the track rod end to the steering arm. Toe-in on the Mk 1: parallel to 1/16 in. Turn both rods equally.",
        Mesh::cyl(v(-205., 266., 295.), v(-150., 262., 590.), 10.) + Mesh::ball(v(-205., 270., 292.), 19.) + Mesh::ball(v(-150., 264., 592.), 19.)));
    car.pair(s, p("steering_arm", "Steering arm", "Fig 11.30", 242,
        "Bolted to the stub axle carrier.", Mesh::pipe(&[v(-14., 262., 618.), v(-80., 268., 604.), v(-150., 280., 592.)], 13.)));
}

fn brakes(car: &mut Car) {
    let b = Brakes;
    let disc = |x: f32, z: f32, r: f32| Mesh::annulus(v(x, HUB_Y, z), Vec3::Z, 62., r, 12.7) + Mesh::annulus(v(x, HUB_Y, z + 12.), Vec3::Z, 40., 66., 12.);
    car.pair(b, p("front_disc", "Front brake disc", "Fig 9.3", 175,
        "11 in diameter, held to the hub by five nuts and bolts. Take off the caliper and hub first. Run-out must not exceed 0.006 in.", disc(0., 646., 139.7)));
    car.pair(b, p("rear_disc", "Rear brake disc", "Ch 9, section 10", 181,
        "11 3/8 in diameter, between the axle flange and the wheel hub.", disc(REAR_AXLE, 588., 144.5)));
    let caliper = |x: f32, y: f32, z: f32| {
        both_faces(x, y, z, 48., 26.) + Mesh::block(v(x, y, z), v(66., 118., 34.)) + Mesh::pipe(&[v(x, y + 60., z - 50.), v(x, y + 92., z - 24.), v(x, y + 92., z + 24.), v(x, y + 60., z + 50.)], 4.)
    };
    car.pair(b, p("front_caliper", "Front brake caliper", "Fig 9.15", 182,
        "Dunlop, one cylinder block each side of the disc joined by a bridge pipe. Behind the axle line. Check it is central on the disc when refitting.",
        caliper(-112., HUB_Y, 646.)));
    car.pair(b, p("rear_caliper", "Rear brake caliper", "Fig 9.4", 175,
        "Dunlop, bolted to the axle flange. It also supports the handbrake pad carriers. Its position round the disc is estimated.", caliper(REAR_AXLE + 116., HUB_Y, 588.)).est());
    let pads = |x: f32, z: f32| Mesh::block(v(x, HUB_Y, z - 15.), v(54., 54., 11.)) + Mesh::block(v(x, HUB_Y, z + 15.), v(54., 54., 11.));
    car.pair(b, p("front_pads", "Front brake pads", "Fig 9.13", 181,
        "Mintex M.33. Renew at 1/4 in (7 mm) including the backing plate. Lever the pistons fully back, square in the bore, before fitting new ones.", pads(-106., 646.)).qty(2));
    car.pair(b, p("rear_pads", "Rear brake pads", "Fig 9.13", 181,
        "Mintex M.33. Fitted the same way as the front ones.", pads(REAR_AXLE + 110., 588.)).qty(2).est());
    car.pair(b, p("handbrake_caliper", "Handbrake caliper and pads", "Fig 9.17", 184,
        "Separate from the hydraulic brake, with its own pads (Mintex M.34). Later cars have the self-adjusting type.",
        Mesh::block(v(REAR_AXLE + 84., HUB_Y + 98., 566.), v(72., 60., 20.)) + Mesh::block(v(REAR_AXLE + 84., HUB_Y + 98., 610.), v(72., 60., 20.)) + Mesh::pipe(&[v(REAR_AXLE + 100., HUB_Y + 128., 566.), v(REAR_AXLE + 60., HUB_Y + 150., 548.), v(REAR_AXLE - 10., HUB_Y + 140., 535.)], 7.)).est());
    car.add(b, p("brake_master", "Brake master cylinder", "Fig 9.20, 9.21", 186,
        "Mounted on the pedal block on the engine side of the bulkhead. Three makes were used: an early one like the clutch cylinder, then Dunlop, then Girling. The last two have a separate fluid reservoir, so check which one is fitted. Drawn as the early type.", master(338.)));
    car.add(b, p("clutch_master", "Clutch master cylinder", "Fig 5.5", 106,
        "Next to the brake master cylinder. The early ones look alike: Fig 5.5 shows how to tell them apart.", master(268.)));
    let pedal = |z: f32| {
        Mesh::pipe(&[v(-660., 800., z), v(-700., 650., z + 8.), v(-760., 480., z + 14.)], 8.) + Mesh::block(v(-768., 462., z + 14.), v(14., 62., 58.))
    };
    car.add(b, p("brake_pedal", "Brake pedal", "Ch 5, section 3", 106,
        "Pendant pedal sharing a mounting block and pivot with the clutch pedal.", pedal(338.)));
    car.add(b, p("clutch_pedal", "Clutch pedal", "Ch 5, section 3", 106, "Pendant pedal beside the brake pedal. Free travel 3/4 in, set at the pushrod on early cars.", pedal(268.)));
    car.add(b, p("pedal_box", "Pedal mounting block", "Ch 5, section 3", 106,
        "Seven nuts hold it to the bulkhead. It lifts out from the engine bay complete with both pedals and both master cylinders.", Mesh::block(v(-640., 806., 303.), v(76., 78., 150.))));
    car.add(b, p("accelerator", "Accelerator pedal", "Fig 3.13", 84,
        "Rods and a bell crank carry its movement through the bulkhead to the carburettors.",
        Mesh::pipe(&[v(-610., 640., 335.), v(-660., 600., 430.), v(-720., 480., 440.)], 6.) + Mesh::block(v(-742., 410., 440.), v(20., 150., 46.)).rot(v(-742., 410., 440.), Vec3::Z, 28.)));
    car.add(b, p("servo", "Brake vacuum servo", "Fig 9.22", 188,
        "Lockheed 6 7/8 in unit on disc brake cars. In the right front wheel arch, clamped to the wing valance: take off the wheel to reach its supporting cowl.",
        Mesh::lathe(v(-560., 560., 640.), Vec3::X, &[(0., 40.), (10., 86.), (110., 87.), (124., 60.), (130., 24.), (250., 22.)]) + Mesh::cyl(v(-450., 590., 640.), v(-450., 640., 640.), 34.)));
    car.add(b, p("vacuum_tank", "Vacuum reservoir and check valve", "Ch 9, section 21", 189,
        "In the front section of the right front wheel arch behind a stone guard, held by three nuts. Gives some assistance if the engine stalls. The check valve's lower connection goes to the inlet manifold and its upper one to the servo: mark the hoses.",
        Mesh::cyl(v(440., 480., 620.), v(440., 640., 610.), 76.) + Mesh::cyl(v(505., 510., 618.), v(545., 510., 618.), 15.)));
    car.add(b, p("servo_air_cleaner", "Servo air cleaner", "Fig 9.23", 188,
        "On a rubber pipe at the right-hand wing valance. Wash in methylated spirit, dry it, then wet the mesh with brake fluid.", Mesh::cyl(v(-190., 800., 580.), v(-190., 858., 580.), 40.) + Mesh::pipe(&[v(-190., 800., 580.), v(-230., 750., 610.), v(-400., 690., 650.), v(-450., 640., 640.)], 9.)));
    car.add(b, p("vacuum_pipe", "Vacuum pipe, manifold to servo", "Fig 9.6", 176,
        "Inlet manifold to the check valve and reservoir at the front of the wheel arch, then back to the servo. The route between them is estimated.",
        Mesh::pipe(&[v(120., 790., 285.), v(200., 700., 400.), v(420., 660., 480.), v(550., 560., 560.), v(545., 506., 618.)], 7.) + Mesh::pipe(&[v(545., 516., 618.), v(550., 680., 580.), v(400., 800., 500.), v(-100., 790., 520.), v(-420., 700., 580.), v(-450., 640., 640.)], 7.)));
    car.add(b, p("brake_pipe_master", "Brake pipe, master cylinder to servo", "Fig 9.6", 176,
        "Carries pedal pressure to the servo's slave cylinder.",
        Mesh::pipe(&[v(-430., 815., 338.), v(-410., 780., 370.), v(-370., 700., 480.), v(-320., 600., 570.), v(-312., 562., 632.)], 4.)));
    car.add(b, p("brake_pipe_front", "Brake pipes, servo to front brakes", "Fig 9.6", 176,
        "The servo feeds a four-way union on the right, with a cross pipe to the left front brake. Exact clip positions are estimated.",
        Mesh::pipe(&[v(-312., 556., 640.), v(-240., 470., 520.), v(-60., 440., 410.), v(-20., 440., 420.)], 4.)
            + Mesh::pipe(&[v(-60., 440., 410.), v(60., 300., 330.), v(80., 278., 0.), v(60., 300., -330.), v(-20., 440., -420.)], 4.)).est());
    car.pair(b, p("front_brake_hose", "Front brake hose", "Fig 9.10", 178,
        "Hold the hose hexagon while undoing the pipe union. Never twist the hose.",
        Mesh::pipe(&[v(-20., 440., 420.), v(-70., 420., 500.), v(-120., 420., 570.), v(-112., 400., 600.)], 7.)));
    car.add(b, p("brake_pipe_rear", "Brake pipe to rear axle", "Fig 9.6", 176,
        "Runs under the floor to the rear flexible hose.",
        Mesh::pipe(&[v(-60., 440., 410.), v(-300., 300., 440.), v(-520., 232., 458.), v(-2000., 215., 456.), v(-2350., 300., 380.), v(-2480., 440., 200.)], 4.)).est());
    car.add(b, p("rear_brake_hose", "Rear brake hose", "Fig 9.6", 176,
        "Single hose between the body and the axle three-way union.", Mesh::pipe(&[v(-2480., 440., 200.), v(-2560., 460., 190.), v(-2660., 400., 170.), v(-2700., 368., 160.)], 7.)).est());
    car.add(b, p("brake_pipe_axle", "Brake pipes along the axle", "Fig 9.6", 176,
        "From the union on the axle to each rear caliper.", Mesh::pipe(&[v(-2700., 372., 550.), v(-2700., 370., 160.), v(-2690., 480., 60.), v(-2690., 480., -60.), v(-2700., 370., -160.), v(-2700., 372., -550.)], 4.)).est());
    car.add(b, p("handbrake_lever", "Handbrake lever", "Fig 9.18 (1)", 184,
        "Turns a cross shaft under the floor. Which side of the driver's seat it sits on is not stated in the manual, so its position is estimated.",
        Mesh::pipe(&[v(-1120., 330., 655.), v(-1140., 420., 655.), v(-1100., 560., 655.)], 10.) + Mesh::block(v(-1130., 330., 655.), v(110., 50., 30.))).est());
    car.add(b, p("handbrake_shaft", "Handbrake cross shaft", "Fig 9.18 (2)", 184,
        "Carries lever movement inwards to the primary cable.", Mesh::cyl(v(-1130., 285., 655.), v(-1130., 285., 200.), 11.) + Mesh::block(v(-1130., 256., 200.), v(20., 70., 12.))).est());
    car.add(b, p("handbrake_cable", "Handbrake primary cable", "Fig 9.18 (7)", 184,
        "Adjusted at the fork end beside the differential (Fig 9.19, page 185).", Mesh::pipe(&[v(-1130., 226., 200.), v(-1700., 232., 185.), v(-2300., 226., 165.), v(-2560., 200., 165.), v(-2824., 250., 160.)], 5.)).est());
    car.add(b, p("handbrake_compensator", "Handbrake compensator and cables", "Fig 9.18 (12, 22, 23)", 184,
        "Balance lever beside the differential that shares the pull between the two rear calipers.",
        Mesh::cyl(v(-2830., 240., 160.), v(-2830., 360., 160.), 11.) + Mesh::pipe(&[v(-2830., 340., 160.), v(-2800., 410., 380.), v(-2737., 470., 533.)], 4.) + Mesh::pipe(&[v(-2830., 340., 160.), v(-2880., 350., -20.), v(-2830., 400., -330.), v(-2737., 470., -533.)], 4.)).est());
}

fn both_faces(x: f32, y: f32, z: f32, gap: f32, r: f32) -> Mesh {
    Mesh::lathe(v(x, y, z - gap - 14.), Vec3::Z, &[(0., 22.), (6., r + 14.), (38., r + 16.)]) + Mesh::lathe(v(x, y, z + gap + 14.), -Vec3::Z, &[(0., 22.), (6., r + 14.), (38., r + 16.)])
}

fn master(z: f32) -> Mesh {
    Mesh::cyl(v(-602., 815., z), v(-440., 815., z), 21.) + Mesh::cyl(v(-520., 834., z), v(-520., 890., z), 29.) + Mesh::cyl(v(-520., 890., z), v(-520., 902., z), 32.)
}

fn wheel(x: f32, y: f32, z: f32) -> Mesh {
    let c = v(x, y, z);
    let rim = Mesh::ring(c - v(0., 0., 72.), Vec3::Z, &[(0., 200.), (8., 192.), (26., 184.), (52., 166.), (92., 166.), (118., 184.), (136., 192.), (144., 200.), (118., 190.), (92., 172.), (52., 172.), (26., 190.)]);
    let barrel = Mesh::ring(c - v(0., 0., 52.), Vec3::Z, &[(0., 44.), (4., 62.), (12., 62.), (16., 48.), (92., 42.), (96., 50.), (102., 50.), (104., 40.)]);
    // Two rows of spokes, inner flange and outer flange, crossing in pairs.
    let spokes = (0..60).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 60.;
        let lead = if i % 2 == 0 { 0.42 } else { -0.42 };
        let (r, dz, rz) = if i % 4 < 2 { (61., -44., 14.) } else { (49., 46., -14.) };
        (c + v(r * (a + lead).cos(), r * (a + lead).sin(), dz), c + v(168. * a.cos(), 168. * a.sin(), rz))
    });
    let face = Mesh { lines: vec![], ..Mesh::annulus(c, Vec3::Z, 50., 168., 4.) };
    rim + barrel + Mesh::strokes(spokes) + face
}

fn tyre(c: Vec3) -> Mesh {
    let start = c - v(0., 0., 82.);
    Mesh::ring(start, Vec3::Z, &[(14., 196.), (2., 226.), (0., 262.), (8., 296.), (26., 320.), (54., 330.), (82., 332.), (110., 330.), (138., 320.), (156., 296.), (164., 262.), (162., 226.), (150., 196.)])
}

fn wheels(car: &mut Car) {
    let w = Wheels;
    car.pair(w, p("front_wheel", "Front wire wheel", "Ch 12, section 36", 273,
        "15 in centre-lock wheel on a splined hub. Early Mk 1 wheels have 60 or 72 spokes and must be used in complete sets of one kind. Drawn with 60.", wheel(0., HUB_Y, FRONT_Z)));
    car.pair(w, p("rear_wheel", "Rear wire wheel", "Ch 12, section 36", 273,
        "15 in centre-lock wheel. Take off the wheel cover before removing it.", wheel(REAR_AXLE, HUB_Y, REAR_Z)));
    car.pair(w, p("front_tyre", "Front tyre", "Ch 12, section 32", 273, "6.00/6.40 x 15. Wire wheels need tubed tyres. Pressures are on page 274.", tyre(v(0., HUB_Y, FRONT_Z))));
    car.pair(w, p("rear_tyre", "Rear tyre", "Ch 12, section 32", 273, "6.00/6.40 x 15. Wire wheels need tubed tyres. Pressures are on page 274.", tyre(v(REAR_AXLE, HUB_Y, REAR_Z))));
    let hub = |x: f32, z: f32| {
        Mesh::lathe(v(x, HUB_Y, z), Vec3::Z, &[(0., 52.), (16., 50.), (30., 36.), (36., 12.)]) + both_ears(x, z + 14.)
    };
    let text = "Two-eared knock-on hub cap. The thread is handed: undo left-hand wheels anticlockwise and right-hand wheels clockwise. Use a copper or hide mallet.";
    car.pair(w, p("front_spinner", "Front hub cap (spinner)", "Fig 12.36", 275, text, hub(0., FRONT_Z + 52.)));
    car.pair(w, p("rear_spinner", "Rear hub cap (spinner)", "Fig 12.36", 275, text, hub(REAR_AXLE, REAR_Z + 52.)));
    car.pair(w, p("rear_hub", "Rear splined hub", "Fig 8.2", 162,
        "Keyed to the taper on the axle shaft. Needs a puller, with the wheel and hub nut off.",
        Mesh::lathe(v(REAR_AXLE, HUB_Y, 600.), Vec3::Z, &[(0., 66.), (12., 66.), (16., 42.), (86., 39.), (90., 28.)])));
    car.add(w, p("spare_wheel", "Spare wheel", "Ch 12, section 36", 273, "Flat in its well under the boot floor, on the right.",
        { let turn = |m: Mesh| m.rot(Vec3::ZERO, Vec3::X, -90.).shift(v(-3225., 400., 215.)); turn(wheel(0., 0., 0.)) + turn(tyre(Vec3::ZERO)) }));
}

fn both_ears(x: f32, z: f32) -> Mesh {
    [1f32, -1.].iter().map(|&s| Mesh::prism(&[v(x - 22., HUB_Y + s * 40., z), v(x + 22., HUB_Y + s * 40., z), v(x + 14., HUB_Y + s * 88., z + 16.), v(x - 14., HUB_Y + s * 88., z + 16.)], v(0., 0., 10.))).sum()
}
