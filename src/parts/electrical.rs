//! Electrical units, instruments, switches and lamps.

use super::BORES;
use crate::mesh::{Mesh, v};
use crate::model::{Car, System::Electrical as E, p};
use glam::Vec3;

/// Front face of the instrument panel.
const DASH_X: f32 = -845.;

fn both(m: Mesh) -> Mesh {
    m.clone() + m.mirror()
}

fn dial(y: f32, z: f32, r: f32) -> Mesh {
    Mesh::lathe(v(DASH_X - 4., y, z), Vec3::X, &[(0., r + 5.), (8., r + 5.), (9., r), (88., r * 0.94)])
        + Mesh::strokes((0..9).map(|i| {
            let a = (-40. + 32.5 * i as f32).to_radians();
            let q = |k: f32| v(DASH_X - 5., y + r * k * a.sin(), z + r * k * a.cos());
            (q(0.78), q(0.95))
        }))
}

fn knob(y: f32, z: f32) -> Mesh {
    Mesh::lathe(v(DASH_X - 26., y, z), Vec3::X, &[(0., 10.), (14., 10.), (16., 6.), (26., 6.), (27., 15.), (62., 13.)])
}

fn bulb(y: f32, z: f32) -> Mesh {
    Mesh::lathe(v(DASH_X - 6., y, z), Vec3::X, &[(0., 4.), (4., 8.), (34., 7.)])
}

pub fn add(car: &mut Car) {
    supply(car);
    ignition(car);
    dash(car);
    lamps(car);
    accessories(car);
}

fn supply(car: &mut Car) {
    car.add(E, p("battery", "Battery", "Ch 10, section 2", 191,
        "12 volt with POSITIVE EARTH: the positive terminal goes to the body. Lucas GT9A, GTZ9A or GTW9A, 58 ampere hour. On a tray at the right-hand end of the engine bulkhead. Lift it clear of the master cylinder pipes.",
        Mesh::block(v(-500., 880., 500.), v(170., 170., 250.)) + Mesh::cyl(v(-470., 965., 410.), v(-470., 984., 410.), 9.) + Mesh::cyl(v(-470., 965., 590.), v(-470., 984., 590.), 9.)));
    car.add(E, p("battery_tray", "Battery tray and clamp", "Ch 10, section 2", 193,
        "Two bolts hold the retaining band. Keep it clean: spilt acid eats the bulkhead.", Mesh::block(v(-510., 788., 500.), v(200., 14., 280.))));
    car.add(E, p("solenoid", "Starter solenoid", "Ch 10, section 11", 198,
        "Heavy switch near the battery, worked by the starter push.",
        Mesh::cyl(v(-590., 880., 205.), v(-525., 880., 205.), 26.) + Mesh::block(v(-592., 880., 205.), v(10., 74., 60.))));
    car.add(E, p("starter", "Starter motor", "Ch 10, section 11", 198,
        "Lucas M45G on the right-hand rear of the engine, with a pinion that engages the flywheel ring.",
        Mesh::lathe(v(-436., 398., 196.), Vec3::X, &[(0., 34.), (20., 40.), (24., 56.), (196., 56.), (204., 40.)]) + Mesh::cyl(v(-436., 398., 196.), v(-468., 398., 196.), 15.)));
    car.add(E, p("dynamo", "Dynamo", "Ch 10, section 6", 194,
        "Lucas C45 PVS.5, belt driven at the front left of the engine. 22 amps maximum. Swing it on its mounting bolts to set the belt.",
        Mesh::lathe(v(320., 575., -262.), v(-1., 0., 0.), &[(0., 40.), (8., 57.), (208., 57.), (214., 30.)]) + Mesh::lathe(v(354., 575., -262.), v(-1., 0., 0.), &[(0., 44.), (8., 34.), (16., 44.), (24., 20.), (34., 14.)])));
    car.add(E, p("dynamo_bracket", "Dynamo mounting bracket and adjusting link", "Fig RM.3", 11,
        "Two pivot bolts below and a slotted link above.", Mesh::block(v(215., 500., -205.), v(200., 24., 84.)) + Mesh::pipe(&[v(300., 632., -270.), v(300., 690., -200.), v(276., 700., -90.)], 6.)));
    car.add(E, p("control_box", "Voltage and current control box", "Ch 10, section 18", 201,
        "Lucas RB310 on the left-hand wing valance. Holds the cut-out, current regulator and voltage regulator.",
        Mesh::block(v(-85., 800., -505.), v(150., 100., 60.)) + Mesh::block(v(-85., 744., -495.), v(130., 16., 40.))));
    car.add(E, p("fuse_box", "Fuse unit", "Fig 10.23", 202,
        "Lucas SF6 with two live fuses and two spares. 35 amp feeds A2: interior lights and cigar lighter. 50 amp feeds A4: heater, flashers, stop lamps, fuel gauge, overdrive, reverse lamp, wipers and horns.",
        Mesh::block(v(-235., 800., -510.), v(74., 74., 40.)) + Mesh::cyl(v(-255., 790., -484.), v(-255., 826., -484.), 5.) + Mesh::cyl(v(-215., 790., -484.), v(-215., 826., -484.), 5.)));
}

fn ignition(car: &mut Car) {
    car.add(E, p("coil", "Ignition coil", "Ch 4", 97,
        "White wire from the ignition feed on SW, white and black to the distributor on CB. The manual does not show where it mounts, so its position is estimated.",
        Mesh::cyl(v(60., 700., 470.), v(60., 830., 470.), 29.) + Mesh::cyl(v(60., 830., 470.), v(60., 852., 470.), 12.)).est());
    car.add(E, p("distributor", "Distributor", "Fig 4.4", 98,
        "Lucas, on the right-hand front of the engine. Points gap 0.014 to 0.016 in. Firing order 1 5 3 6 2 4.",
        Mesh::lathe(v(150., 548., 140.), v(0., 1., 0.36), &[(0., 14.), (30., 14.), (36., 34.), (86., 36.), (90., 40.), (128., 38.), (140., 24.)])));
    let cap = v(150., 676., 186.);
    car.add(E, p("plug_leads", "High tension leads", "Ch 4", 97,
        "Coil to distributor, then distributor to plugs in the order 1 5 3 6 2 4. Number 1 is the back cylinder.",
        Mesh::pipe(&[cap, v(130., 760., 240.), v(80., 860., 400.), v(60., 852., 470.)], 4.)
            + BORES.iter().map(|&x| Mesh::pipe(&[cap, v(150., 770., 150.), v((x + 150.) / 2., 900., 30.), v(x, 900., 20.), v(x, 862., 0.)], 4.)).sum::<Mesh>())
        .qty(7));
}

fn dash(car: &mut Car) {
    car.add(E, p("speedometer", "Speedometer", "Fig 10.43", 210,
        "Large dial nearest the driver. Three screws. Holds two warning lamp bulbs and its cable screws on behind.", dial(872., 95., 60.)));
    car.add(E, p("rev_counter", "Revolution counter", "Fig 10.43", 210,
        "Large dial towards the passenger. Mk 1 cars have either a flexible drive or an electrical one from a generator at the back of the inlet camshaft: check which is fitted.", dial(872., -95., 60.)));
    car.add(E, p("clock", "Electric clock", "Fig 10.41", 208,
        "Set in the lower part of the revolution counter and taken out from behind it. A small screw adjusts the rate.", Mesh::lathe(v(DASH_X - 8., 842., -95.), Vec3::X, &[(0., 18.), (4., 20.), (100., 18.)])));
    car.add(E, p("ammeter", "Ammeter", "Fig 10.43", 210,
        "Small dial at the top centre of the panel. All charging current passes through it.", dial(920., 0., 25.)));
    car.add(E, p("fuel_gauge", "Petrol gauge", "Fig 10.43", 210,
        "Small dial on the passenger's side.", dial(888., -196., 27.)));
    car.add(E, p("oil_water_gauge", "Oil pressure and water temperature gauge", "Fig 10.43", 211,
        "Combined on the Mk 1, on the driver's side. Not electric: it has an oil pipe and a sealed capillary tube. Never cut or kink the capillary.", dial(888., 196., 27.)));
    car.add(E, p("temp_capillary", "Water temperature capillary and bulb", "Ch 10, section 34", 209,
        "Sealed tube from the inlet manifold water jacket to the gauge, through the oil pipe's grommet. Drain some coolant before unscrewing the bulb.",
        Mesh::cyl(v(-372., 812., 255.), v(-398., 812., 255.), 9.) + Mesh::pipe(&[v(-398., 812., 255.), v(-480., 790., 240.), v(-600., 806., 238.), v(-700., 862., 215.), v(-762., 888., 198.)], 3.)));
    car.add(E, p("rev_drive", "Revolution counter drive", "Ch 10, section 33", 209,
        "At the back of the right-hand (inlet) camshaft. Shown as a small generator with its lead: earlier cars may have a flexible cable instead.",
        Mesh::cyl(v(-424., 888., 118.), v(-486., 888., 118.), 23.) + Mesh::pipe(&[v(-486., 888., 118.), v(-560., 900., 60.), v(-680., 890., -40.), v(-760., 872., -95.)], 4.)));
    let low = 790.;
    car.add(E, p("lighting_switch", "Lighting switch", "Fig 10.42", 210,
        "Centre lever for side, head and fog lamps. Push in the small plunger to free the lever.",
        Mesh::cyl(v(DASH_X + 4., 822., 0.), v(DASH_X + 60., 822., 0.), 24.) + Mesh::cone(v(DASH_X, 822., 0.), v(DASH_X - 34., 822., 0.), 14., 9.) + Mesh::cyl(v(DASH_X - 28., 822., 0.), v(DASH_X - 36., 856., 0.), 4.)));
    car.add(E, p("ignition_switch", "Ignition switch", "Ch 10, section 35", 209, "Key switch held by a locking ring. Undo the ring and push the switch out to the back.", knob(low, 78.)).est());
    car.add(E, p("cigar_lighter", "Cigar lighter", "Ch 10, section 35", 211, "Fed from fuse A2. Must come out before the centre facia will move.", knob(low, 128.)).est());
    car.add(E, p("starter_push", "Starter push", "Ch 10, section 35", 211, "Only works with the ignition on. Nut at the front, then out through the back.", knob(low, 178.)).est());
    car.add(E, p("wiper_switch", "Wiper switch", "Fig 10.27", 204, "Lucas 79SA: park, normal and high speed. Terminal 1 on the switch is earthed.", knob(low, -78.)).est());
    car.add(E, p("panel_switch", "Panel light switch", "Fig 10.50", 213, "Fed from the side lamp circuit, so the dials light only with the side lamps on.", knob(low, -128.)).est());
    car.add(E, p("heater_switch", "Heater fan switch", "Ch 10, section 29", 207, "Chrome bezel in front of the panel, three tags behind.", knob(low, -178.)).est());
    car.add(E, p("interior_switch", "Interior light switch", "Fig 10.50", 213, "Earths the interior light circuit by hand, the same way the door switches do.", knob(low, -222.)).est());
    car.add(E, p("ignition_light", "Ignition warning light", "Ch 10, section 35", 211, "2.2 watt bulb. Goes out when the dynamo is charging.", bulb(808., 48.)).est());
    car.add(E, p("reserve_light", "Petrol reserve warning light", "Fig 10.50", 213, "Lit by a second contact in the tank unit when petrol is low.", bulb(846., -196.)).est());
    car.add(E, p("main_beam_light", "Main beam warning light", "Fig 10.50", 213, "2.2 watt bulb.", bulb(926., 95.)).est());
    car.add(E, p("panel_lights", "Panel lights", "Ch 10, section 35", 211, "Four bulbs, 2.2 watt, in holders pushed into the backs of the instruments.",
        [(872., 95.), (872., -95.), (888., -196.), (888., 196.)].iter().map(|&(y, z)| Mesh::cyl(v(-770., y + 14., z), v(-740., y + 14., z), 7.)).sum()).qty(4));
    car.add(E, p("overdrive_switch", "Overdrive switch", "Ch 10, section 32", 209, "On the facia by the steering column. Has a 1.6 watt sub-miniature lamp.", knob(838., 268.)).est());
    car.add(E, p("horn_push", "Horn ring", "Fig 11.25", 240, "Earths the horns through a slip ring on the inner column. A worn slip ring is a known cause of silent horns.",
        Mesh::torus(v(-1072., 905., 371.), v(-1010., 440., 85.), 120., 4.)));
    car.add(E, p("flasher_switch", "Flasher switch", "Ch 10, section 32", 209, "Lever on the steering column under a two-piece cover. Seven wires join the harness at snap connectors on its left.",
        Mesh::block(v(-1002., 874., 364.), v(60., 60., 70.)) + Mesh::cyl(v(-1002., 880., 400.), v(-1012., 900., 540.), 4.)));
    car.add(E, p("flasher_light", "Flasher warning light", "Ch 10, section 32", 209, "In the upper column cover. 1.6 watt bulb.", Mesh::cyl(v(-1010., 908., 364.), v(-1018., 922., 364.), 7.)));
    car.add(E, p("dip_switch", "Dip switch", "Fig 10.50", 213, "Foot operated. Blue in, blue and white out for main beam, blue and red for dip. Its exact place on the floor is estimated.",
        Mesh::cyl(v(-735., 400., 160.), v(-760., 420., 160.), 24.) + Mesh::cyl(v(-760., 420., 160.), v(-776., 433., 160.), 10.)).est());
}

fn lamps(car: &mut Car) {
    car.pair(E, p("headlamp", "Headlamp", "Fig 10.29", 205,
        "60/36 watt bulb, Lucas 404. Screw at the bottom of the rim, then turn the light unit anticlockwise against its three springs.",
        Mesh::lathe(v(586., 706., 495.), v(1., -0.02, 0.05), &[(0., 40.), (24., 78.), (74., 90.), (84., 98.), (96., 96.), (112., 70.), (120., 6.)])));
    car.pair(E, p("sidelamp", "Side lamp", "Fig 10.31", 205,
        "6 watt, in a nacelle on top of the wing. Undo the screw on top and turn the rim clockwise.",
        Mesh::lathe(v(300., 912., 640.), v(1., -0.1, -0.04), &[(0., 2.), (90., 14.), (170., 22.), (200., 22.), (216., 12.)])));
    car.pair(E, p("front_flasher", "Front flasher lamp", "Fig 10.32", 205,
        "21 watt. Three screws into the front wing, hidden by the rim.",
        Mesh::lathe(v(636., 568., 505.), v(1., 0., 0.2), &[(0., 30.), (26., 36.), (40., 34.), (52., 12.)])));
    car.pair(E, p("fog_lamp", "Fog lamp", "Fig 10.35", 206,
        "48 watt, on a stem. Slacken the stem nut to aim it.",
        Mesh::lathe(v(690., 566., 325.), Vec3::X, &[(0., 16.), (24., 60.), (54., 76.), (64., 76.), (78., 40.)]) + Mesh::cyl(v(714., 492., 325.), v(714., 440., 325.), 10.)));
    car.pair(E, p("tail_lamp", "Tail, stop and flasher lamp", "Fig 10.33", 206,
        "Stop and tail bulb 21/6 watt, flasher bulb 21 watt. The boot trim comes off to free its plinth.",
        Mesh::lathe(v(-3570., 560., 455.), v(0.12, 1., -0.05), &[(0., 14.), (20., 34.), (80., 38.), (120., 28.), (165., 6.)])));
    car.add(E, p("reverse_lamp", "Reversing lamp", "Ch 12, section 24", 269, "21 watt, in the boot lid plinth.", Mesh::cyl(v(-3650., 758., 50.), v(-3664., 740., 50.), 24.)));
    car.add(E, p("number_lamp", "Number plate lamp", "Ch 12, section 24", 269, "6 watt, in the boot lid plinth.", Mesh::block(v(-3652., 750., -40.), v(20., 26., 90.))));
    car.add(E, p("interior_lights", "Interior lights", "Fig 10.54", 217, "On the centre pillars and rear quarters. Fused at A2 and switched on the earth side.",
        both(Mesh::block(v(-1659., 1318., 588.), v(34., 60., 18.))) + both(Mesh::cyl(v(-2440., 1180., 566.), v(-2440., 1180., 552.), 34.))).qty(4));
}

fn accessories(car: &mut Car) {
    car.pair(E, p("horn", "Horn", "Fig 10.38", 208,
        "Lucas HF1748, one high note and one low, either side below the radiator. Draws 3.5 to 4 amps when set correctly.",
        Mesh::lathe(v(545., 372., 225.), Vec3::X, &[(0., 30.), (20., 52.), (40., 56.), (56., 40.), (64., 12.)])));
    car.add(E, p("flasher_unit", "Flasher unit", "Fig 10.24", 202, "Small can under the screen rail capping. Terminals B (feed), L (lamps) and P (warning light).",
        Mesh::cyl(v(-775., 930., 150.), v(-775., 972., 150.), 16.)));
    car.add(E, p("wiper_motor", "Wiper motor", "Fig 10.26", 203, "Lucas DR3, two speeds, self parking. Three nuts in the right-hand wing valance.",
        Mesh::cyl(v(-330., 690., 590.), v(-330., 800., 580.), 40.) + Mesh::block(v(-340., 822., 580.), v(120., 44., 84.))));
    car.add(E, p("wiper_rack", "Wiper cable rack and tube", "Ch 10, section 24", 203, "Flexible rack inside a tube, driving both wheelboxes. No bend tighter than 9 in radius. The path is estimated.",
        Mesh::pipe(&[v(-400., 826., 580.), v(-560., 900., 640.), v(-690., 950., 560.), v(-712., 965., 330.), v(-690., 975., 0.), v(-712., 965., -330.), v(-712., 965., -380.)], 6.)).est());
    car.pair(E, p("wheelbox", "Wiper wheelbox", "Fig 10.28", 204, "Behind the facia panel. The large outside nut, spacer and rubber seal come off first.",
        Mesh::block(v(-712., 965., 330.), v(44., 34., 80.)) + Mesh::cyl(v(-712., 965., 330.), v(-704., 1058., 330.), 9.)));
    car.pair(E, p("wiper_arm", "Wiper arm and blade", "Ch 10, section 24", 203, "Press the catch and pull the arm off its spindle. The Mk 1 fitting pressure on the glass depends on the spring type: 4.5 to 7.5 oz.",
        {
            // Laid on the outside of the glass: `z` across the car, `t` up the screen.
            let on = |z: f32, t: f32, off: f32| super::body::screen(0.5 + z / (1380. - 356. * t), t) + v(0.73, 0.68, 0.) * off;
            Mesh::pipe(&[v(-704., 1058., 330.), on(230., 0.09, 20.), on(130., 0.14, 16.)], 5.)
                + Mesh::pipe(&[on(268., 0.08, 9.), on(130., 0.14, 9.), on(-5., 0.2, 9.)], 4.)
        }).est());
    car.add(E, p("washer_bottle", "Windscreen washer bottle", "Fig 10.37", 206, "Vacuum operated on early cars, electric on later ones. Remove it for better access to the servo. The Mk 1 wiring diagram shows no washer motor.",
        Mesh::cyl(v(-60., 690., 545.), v(-60., 840., 545.), 48.)).est());
    car.add(E, p("tank_unit", "Petrol tank unit", "Fig 3.1", 74, "Float and sender in the top of the tank, reached under the boot floor. Second contact works the reserve light.",
        Mesh::cyl(v(-3250., 500., -330.), v(-3250., 512., -330.), 32.) + Mesh::pipe(&[v(-3250., 500., -330.), v(-3270., 430., -330.), v(-3360., 380., -330.)], 4.)).est());
    car.add(E, p("stop_switch", "Stop lamp switch", "Fig 10.50", 213, "Hydraulic pressure switch in the brake line. Works with the ignition on. The manual does not show its place, so it is drawn on the pipe near the front union.",
        Mesh::cyl(v(-90., 452., 415.), v(-120., 480., 425.), 13.)).est());
    car.add(E, p("choke_thermostat", "Auxiliary carburettor thermostatic switch", "Fig 3.32", 92, "In the water rail. Closes when the engine is cold and earths the starting carburettor solenoid.",
        Mesh::cyl(v(20., 876., 208.), v(20., 912., 208.), 15.)));
    car.pair(E, p("courtesy_switch", "Door light switch", "Fig 10.50", 213, "In the recess of the front door's bottom hinge. Earths the interior lights when the door opens.",
        Mesh::cyl(v(-742., 440., 748.), v(-742., 440., 776.), 9.)));
    car.add(E, p("reverse_switch", "Reversing lamp switch", "Ch 6", 121, "Screwed into the gearbox top cover. Reached with the gearbox dome off.", Mesh::cyl(v(-700., 556., 40.), v(-700., 592., 40.), 13.)));
    car.add(E, p("top_gear_switch", "Overdrive top gear switch", "Fig 10.50", 213, "In the gearbox top cover. Lets overdrive engage in top only.", Mesh::cyl(v(-760., 556., -40.), v(-760., 592., -40.), 13.)));
    car.add(E, p("overdrive_relay", "Overdrive relay", "Fig 10.50", 213, "Fed on C2, switched on W1 and earthed on W2. C1 feeds the solenoid. The manual does not show its place, so it is estimated.",
        Mesh::block(v(-586., 830., -460.), v(34., 60., 56.))).est());
}
