//! Engine, cooling, heater, fuel and exhaust. The XK engine has its inlet side on the
//! car's right and exhaust side on the left; number 1 cylinder is at the back.

use super::{BORES, CRANK_Y};
use crate::mesh::{Mesh, v};
use crate::model::{Car, System::*, p};
use glam::Vec3;

const HEAD_Y: f32 = 745.;
const CAM_Y: f32 = 888.;
const CAM_Z: f32 = 118.;

fn each_bore(f: impl Fn(f32) -> Mesh) -> Mesh {
    BORES.iter().map(|&x| f(x)).sum()
}

pub fn add(car: &mut Car) {
    bottom_end(car);
    top_end(car);
    timing(car);
    lubrication(car);
    mounts(car);
    cooling(car);
    fuel(car);
    exhaust(car);
}

fn bottom_end(car: &mut Car) {
    let e = Engine;
    car.add(e, p("block", "Cylinder block", "Fig 1.12 (1)", 38,
        "Chromium iron, cast in one with the crankcase. Bore 83 mm, stroke 106 mm, 3,442 cc. The engine number is stamped on the right-hand side above the oil filter.",
        Mesh::front(&[(-150., 380.), (150., 380.), (168., 470.), (112., 520.), (108., HEAD_Y), (-108., HEAD_Y), (-112., 520.), (-168., 470.)], 212., -432.)
            + each_bore(|x| Mesh::cyl(v(x, 560., 0.), v(x, HEAD_Y + 1., 0.), 41.5))));
    let crank = {
        let throws = [0f32, 120., 240., 240., 120., 0.];
        let mut m = Mesh::cyl(v(285., CRANK_Y, 0.), v(200., CRANK_Y, 0.), 24.);
        for x in [199., 99., -3., -110., -217., -319., -421.] {
            m = m + Mesh::cyl(v(x + 17., CRANK_Y, 0.), v(x - 17., CRANK_Y, 0.), 35.);
        }
        for (x, t) in BORES.iter().zip(throws) {
            let r = t.to_radians();
            let c = v(*x, CRANK_Y + 53. * r.cos(), 53. * r.sin());
            m = m + Mesh::cyl(c + v(15., 0., 0.), c - v(15., 0., 0.), 26.5);
            for dx in [22., -22.] {
                m = m + Mesh::block(v(x + dx, CRANK_Y, 0.), v(12., 150., 84.)).rot(v(0., CRANK_Y, 0.), Vec3::X, t);
            }
        }
        m
    };
    car.add(e, p("crankshaft", "Crankshaft", "Fig 1.12 (25)", 38,
        "Counterbalanced, seven main bearings, end thrust taken at the centre. Main journals 2.750 in, crankpins 2.086 in. Remove only with the engine out of the car.", crank));
    car.add(e, p("main_bearings", "Main bearing shells", "Fig 1.12 (29, 30)", 38,
        "Seven pairs of steel-backed white metal shells. Main bearing bolts: 83 lb ft.",
        [199., 99., -3., -110., -217., -319., -421.].iter().map(|&x| Mesh::annulus(v(x, CRANK_Y, 0.), Vec3::X, 35., 39., 28.)).sum()).qty(7));
    car.add(e, p("con_rods", "Connecting rods", "Fig 1.12 (44)", 38,
        "7.75 in between centres on the 3.4. Mark each rod and cap to its cylinder. Con rod bolts: 37 lb ft.",
        BORES.iter().zip([0f32, 120., 240., 240., 120., 0.]).map(|(&x, t)| {
            let r = t.to_radians();
            let big = v(x, CRANK_Y + 53. * r.cos(), 53. * r.sin());
            let small = v(x, big.y + (196.8f32.powi(2) - big.z * big.z).sqrt(), 0.);
            Mesh::annulus(big, Vec3::X, 27., 40., 28.) + Mesh::annulus(small, Vec3::X, 11., 19., 27.)
                + Mesh::cone(big.lerp(small, 0.2), big.lerp(small, 0.9), 14., 10.)
        }).sum()).qty(6));
    car.add(e, p("pistons", "Pistons, rings and gudgeon pins", "Fig 1.19", 45,
        "Brico semi-split skirt, two compression rings and one oil control ring. Ring gap 0.015 to 0.020 in for compression rings.",
        BORES.iter().zip([0f32, 120., 240., 240., 120., 0.]).map(|(&x, t)| {
            let r = t.to_radians();
            let y = CRANK_Y + 53. * r.cos() + (196.8f32.powi(2) - (53. * r.sin()).powi(2)).sqrt();
            Mesh::lathe(v(x, y - 36., 0.), Vec3::Y, &[(0., 40.5), (52., 40.5), (54., 38.), (58., 41.), (66., 41.), (68., 38.), (72., 41.), (86., 41.), (92., 30.), (95., 0.4)])
        }).sum()).qty(6));
    car.add(e, p("flywheel", "Flywheel and starter ring", "Fig 1.12 (46)", 38,
        "Ten bolts with a tabbed locking plate. Keep the balance mark B lined up with the clutch.",
        Mesh::lathe(v(-446., CRANK_Y, 0.), v(-1., 0., 0.), &[(0., 45.), (0., 158.), (4., 166.), (18., 166.), (22., 150.), (26., 40.)])));
    car.add(e, p("damper", "Crankshaft damper", "Fig 1.12 (31)", 38,
        "Rubber-bonded torsional vibration damper on a split cone. The ignition timing scale is on its rim.",
        Mesh::lathe(v(282., CRANK_Y, 0.), Vec3::X, &[(0., 26.), (0., 92.), (18., 92.), (18., 30.)])));
    car.add(e, p("crank_pulley", "Crankshaft pulley", "Fig 1.12 (38)", 38,
        "Drives the fan, water pump and dynamo with one belt.",
        Mesh::lathe(v(302., CRANK_Y, 0.), Vec3::X, &[(0., 72.), (8., 60.), (16., 72.), (20., 30.)])));
}

fn top_end(car: &mut Car) {
    let e = Engine;
    car.add(e, p("head", "Cylinder head", "Fig 1.7 (1)", 34,
        "Aluminium alloy, B type on the 3.4, with hemispherical chambers. Head nuts: 54 lb ft, slackened and tightened in the order of Fig 1.8. Stand it on wood blocks, as the valves stick out.",
        Mesh::front(&[(-108., HEAD_Y + 2.), (108., HEAD_Y + 2.), (158., 792.), (172., 868.), (70., 868.), (40., 812.), (-40., 812.), (-70., 868.), (-172., 868.), (-158., 792.)], 250., -430.)));
    car.add(e, p("head_gasket", "Cylinder head gasket", "Fig 1.7 (10)", 34,
        "Always fit a new one.",
        Mesh::plan(&[(212., -108.), (212., 108.), (-432., 108.), (-432., -108.)], HEAD_Y - 1., HEAD_Y + 1.)
            + each_bore(|x| Mesh::annulus(v(x, HEAD_Y, 0.), Vec3::Y, 42., 45., 2.))));
    let cover = |z: f32| {
        Mesh::front(&[(z - 44., 870.), (z + 44., 870.), (z + 44., 902.), (z + 22., 930.), (z - 22., 930.), (z - 44., 902.)], 246., -424.)
            + Mesh::cyl(v(246., 880., z), v(280., 880., z), 40.)
    };
    car.add(e, p("inlet_cover", "Inlet camshaft cover", "Fig 1.7 (42)", 34,
        "Right-hand polished cover, held by dome nuts with copper washers.", cover(CAM_Z)));
    car.add(e, p("exhaust_cover", "Exhaust camshaft cover", "Fig 1.7 (44)", 34,
        "Left-hand polished cover, with the oil filler cap.", cover(-CAM_Z)));
    let cam = |z: f32| {
        let mut m = Mesh::cyl(v(235., CAM_Y, z), v(-415., CAM_Y, z), 12.7);
        for x in BORES {
            for d in [16f32, -16.] {
                m = m + Mesh::cyl(v(x + d + 6., CAM_Y + 6., z), v(x + d - 6., CAM_Y + 6., z), 19.);
            }
        }
        m
    };
    car.add(e, p("inlet_cam", "Inlet camshaft", "Fig 1.7 (25)", 34,
        "Four bearings. The rear end drives the revolution counter. Do not turn one camshaft while the other is fitted: the valves can foul.", cam(CAM_Z)));
    car.add(e, p("exhaust_cam", "Exhaust camshaft", "Fig 1.7 (26)", 34,
        "Four bearings, plugged at the rear. Bearing caps are numbered to the head. Bearing nuts on the Mk 1: 15 lb ft.", cam(-CAM_Z)));
    let valves = |z: f32, r: f32| {
        each_bore(|x| {
            let top = v(x, 868., z);
            let seat = v(x, 772., z * 0.28);
            Mesh::cyl(top, seat, 4.) + Mesh::cone(seat, seat + (seat - top).normalize() * 8., 8., r)
                + Mesh::coil(top, top.lerp(seat, 0.36), 15., 2., 4.)
        })
    };
    car.add(e, p("inlet_valves", "Inlet valves, springs and tappets", "Fig 1.7 (16 to 24)", 34,
        "Head 1.75 in, seat 45 degrees, double springs. Clearance 0.004 in, set by pads under the tappets. Keep each set together.", valves(CAM_Z, 22.2)).qty(6));
    car.add(e, p("exhaust_valves", "Exhaust valves, springs and tappets", "Fig 1.7 (17 to 24)", 34,
        "Head 1.625 in, seat 45 degrees, double springs. Clearance 0.006 in, set by pads under the tappets.", valves(-CAM_Z, 20.6)).qty(6));
    car.add(e, p("inlet_manifold", "Inlet manifold", "Fig 1.7 (71)", 34,
        "Aluminium casting on the right-hand side with a water jacket. The brake servo vacuum pipe and temperature gauge bulb join it.",
        Mesh::pipe(&[v(150., 812., 255.), v(-370., 812., 255.)], 27.)
            + each_bore(|x| Mesh::pipe(&[v(x, 812., 160.), v(x, 812., 235.)], 22.))
            + Mesh::block(v(-8., 812., 285.), v(80., 76., 16.)) + Mesh::block(v(-216., 812., 285.), v(80., 76., 16.))));
    let manifold = |xs: [f32; 3]| {
        let mid = xs[1];
        xs.iter().map(|&x| Mesh::pipe(&[v(x, 812., -160.), v(x, 806., -205.), v((x + mid) / 2., 760., -240.), v(mid, 700., -245.)], 21.)).sum::<Mesh>()
            + Mesh::block(v(mid, 690., -245.), v(74., 12., 74.))
    };
    car.add(e, p("exhaust_manifold_front", "Exhaust manifold, front", "Fig 1.7 (64)", 34,
        "Serves the front three cylinders and its own downpipe.", manifold([150., 48., -54.])));
    car.add(e, p("exhaust_manifold_rear", "Exhaust manifold, rear", "Fig 1.7 (65)", 34,
        "Serves the rear three cylinders and its own downpipe.", manifold([-166., -268., -370.])));
    car.add(e, p("breather", "Front cover and breather housing", "Fig 1.7 (53)", 34,
        "On the front of the head with a gauze filter behind it. Take it off to reach the top timing chain adjuster.",
        Mesh::lathe(v(250., 846., 0.), Vec3::X, &[(0., 52.), (10., 52.), (16., 40.), (34., 34.)]) + Mesh::pipe(&[v(280., 846., 0.), v(300., 860., 20.), v(300., 905., 45.)], 13.)));
    car.add(e, p("breather_pipe", "Breather pipe", "Fig 1.7 (59)", 34,
        "Flexible pipe from the breather housing to the air intake.",
        Mesh::pipe(&[v(300., 905., 45.), v(285., 938., 70.), v(190., 941., 190.), v(110., 925., 300.)], 12.)));
    car.add(e, p("oil_filler", "Oil filler cap", "Fig 1.7 (48)", 34,
        "On the exhaust camshaft cover, with a fibre washer.", Mesh::cyl(v(160., 930., -CAM_Z), v(160., 950., -CAM_Z), 28.)));
    car.add(e, p("spark_plugs", "Spark plugs", "Chapter 1 specifications", 18,
        "Champion N5 for the 3.4 Mk 1, gap 0.025 in. Firing order 1 5 3 6 2 4 with number 1 at the rear.",
        each_bore(|x| Mesh::lathe(v(x, 800., 0.), Vec3::Y, &[(0., 7.), (20., 7.), (22., 12.), (34., 12.), (36., 6.), (66., 5.)]))).qty(6));
}

fn timing(car: &mut Car) {
    let e = Engine;
    car.add(e, p("timing_cover", "Front timing cover", "Fig 1.27 (30)", 51,
        "Closes the chain case at the front of the block. The water pump bolts to it and the front oil seal sits in its lower end.",
        Mesh::front(&[(-120., 385.), (120., 385.), (140., 560.), (118., HEAD_Y), (-118., HEAD_Y), (-140., 560.)], 250., 262.)));
    let sprocket = |x: f32, y: f32, z: f32, r: f32| Mesh::annulus(v(x, y, z), Vec3::X, 14., r, 12.);
    car.add(e, p("crank_sprocket", "Crankshaft sprocket", "Fig 1.12 (35)", 38, "21 teeth, keyed to the crankshaft nose.", sprocket(232., CRANK_Y, 0., 32.)));
    car.add(e, p("intermediate_sprockets", "Intermediate sprockets", "Fig 1.27 (15, 16)", 51,
        "28 teeth for the bottom chain and 20 for the top chain, on one shaft.",
        sprocket(232., 690., 0., 43.) + sprocket(216., 690., 0., 31.)));
    car.pair(e, p("cam_sprocket", "Camshaft sprocket", "Fig 1.27 (1)", 51,
        "30 teeth. Two wired bolts hold it. Hold it up on its slide so the chain cannot drop into the sump.", sprocket(216., CAM_Y, CAM_Z, 46.)));
    car.add(e, p("idler_sprocket", "Top chain idler sprocket", "Fig 1.27 (9)", 51,
        "21 teeth on an eccentric shaft. Turning the serrated plate adjusts the top chain.", sprocket(216., 822., 0., 32.)));
    let loop_ = |x: f32, pts: &[(f32, f32)]| {
        let mut q: Vec<Vec3> = pts.iter().map(|a| v(x, a.1, a.0)).collect();
        q.push(q[0]);
        Mesh::pipe(&q, 5.)
    };
    car.add(e, p("bottom_chain", "Bottom timing chain", "Fig 1.27 (25)", 51,
        "Duplex, 0.375 in pitch, 82 pitches on the 3.4.",
        loop_(232., &[(0., 398.), (30., 418.), (42., 690.), (22., 726.), (-22., 726.), (-42., 690.), (-30., 418.)])));
    car.add(e, p("top_chain", "Top timing chain", "Fig 1.27 (20)", 51,
        "Duplex, 0.375 in pitch, 100 pitches. Correct tension leaves slight flexibility on both outer sides below the camshaft sprockets.",
        loop_(216., &[(0., 660.), (30., 684.), (152., 860.), (150., 922.), (112., 936.), (74., 900.), (28., 818.), (0., 792.), (-28., 818.), (-74., 900.), (-112., 936.), (-150., 922.), (-152., 860.), (-30., 684.)])));
    car.add(e, p("chain_tensioner", "Hydraulic chain tensioner", "Fig 1.27 (27)", 51,
        "Oil-pressure tensioner on the bottom chain. Clean the small filter gauze behind it.", Mesh::block(v(232., 560., -62.), v(26., 60., 28.))));
    car.add(e, p("chain_dampers", "Timing chain dampers", "Fig 1.27 (21 to 26)", 51,
        "Left and right top dampers, the bottom damper, and an intermediate damper used only on the 3.4.",
        Mesh::block(v(232., 560., 52.), v(20., 150., 8.)) + Mesh::block(v(216., 770., 108.), v(18., 90., 8.)).rot(v(216., 770., 108.), Vec3::X, 35.)
            + Mesh::block(v(216., 770., -108.), v(18., 90., 8.)).rot(v(216., 770., -108.), Vec3::X, -35.) + Mesh::block(v(216., 745., 0.), v(18., 12., 40.))));
}

fn lubrication(car: &mut Car) {
    let e = Engine;
    car.add(e, p("sump", "Oil sump", "Fig 1.12 (57)", 38,
        "Pressed around a deeper rear well. Drain plug at the right-hand rear corner.",
        Mesh::side(&[(212., 380.), (212., 330.), (150., 300.), (-190., 296.), (-215., 222.), (-400., 222.), (-430., 380.)], -138., 138.)));
    car.add(e, p("sump_filter", "Sump filter basket", "Fig 1.12 (63)", 38,
        "Gauze basket under a round cover in the bottom of the sump. Clean it at each oil change.",
        Mesh::cyl(v(-305., 216., 0.), v(-305., 262., 0.), 58.)));
    car.add(e, p("oil_pump", "Oil pump", "Fig 1.28", 52,
        "Eccentric rotor pump at the front of the sump, driven with the distributor. Rotor to body clearance 0.010 in maximum. Oil pressure 40 lb per sq in hot at 3,000 rpm.",
        Mesh::cyl(v(160., 320., 60.), v(160., 380., 60.), 38.) + Mesh::block(v(160., 312., 60.), v(84., 14., 84.))));
    car.add(e, p("oil_pipes", "Oil suction and delivery pipes", "Fig 1.28 (18, 20)", 52,
        "Suction pipe from the rear well to the pump, delivery pipe up to the block gallery. Renew both O-rings.",
        Mesh::pipe(&[v(160., 318., 20.), v(40., 318., -30.), v(-180., 312., -30.), v(-290., 262., 0.)], 14.)
            + Mesh::pipe(&[v(140., 350., 95.), v(40., 350., 110.), v(-20., 372., 112.)], 11.)));
    car.add(e, p("oil_pump_drive", "Distributor and oil pump drive", "Fig 1.28 (8, 11)", 52,
        "Shaft and helical gear off the front of the crankshaft. Its slot must be offset as shown in Fig 1.38 with number 6 piston at top dead centre.",
        Mesh::cyl(v(168., 370., 62.), v(150., 545., 138.), 11.) + Mesh::cyl(v(166., 400., 74.), v(163., 428., 86.), 24.)));
    car.add(e, p("oil_filter", "Oil filter", "Fig 1.15, 1.16", 42,
        "Full-flow filter on the right-hand side of the block with a relief and balance valve in the head. Renew the round rubber seal with every element.",
        Mesh::lathe(v(-20., 500., 215.), v(0.12, 1., 0.25), &[(0., 20.), (6., 46.), (150., 46.), (156., 52.), (180., 52.)]) + Mesh::block(v(-10., 664., 208.), v(110., 46., 100.))));
    car.add(e, p("dipstick", "Dipstick", "Fig 1.12 (68)", 38,
        "On the left-hand side of the block. Fill to the MAX mark.",
        Mesh::pipe(&[v(-250., 360., -120.), v(-250., 520., -178.), v(-250., 790., -300.)], 5.) + Mesh::torus(v(-250., 800., -304.), Vec3::X, 12., 3.)));
    car.add(e, p("cam_oil_pipe", "Camshaft oil feed pipe", "Fig 1.7 (50)", 34,
        "External pipe up the back of the engine from the main gallery to both camshafts. Fit new copper washers at the banjo bolts.",
        Mesh::pipe(&[v(-436., 520., 120.), v(-446., 700., 130.), v(-446., 850., 118.)], 5.) + Mesh::pipe(&[v(-446., 850., 118.), v(-450., 862., 0.), v(-446., 850., -118.)], 5.)));
    car.add(e, p("oil_gauge_pipe", "Oil pressure gauge pipe", "Fig 1.12 (69 to 71)", 38,
        "Flexible and copper pipe from the oil filter head to the combined gauge. The Mk 1 gauge is mechanical, so this pipe carries oil under pressure.",
        Mesh::pipe(&[v(-40., 672., 262.), v(-160., 700., 330.), v(-420., 760., 330.), v(-596., 800., 250.), v(-700., 850., 215.), v(-812., 866., 190.)], 5.)));
}

fn mounts(car: &mut Car) {
    let e = Engine;
    car.pair(e, p("engine_mount", "Front engine mounting", "Fig 1.12 (72 to 76)", 38,
        "Rubber mounting between the engine bracket and the front crossmember bracket.",
        Mesh::cyl(v(120., 400., 215.), v(120., 446., 235.), 34.) + Mesh::prism(&[v(80., 446., 160.), v(80., 456., 262.), v(80., 520., 166.)], v(80., 0., 0.))
            + Mesh::block(v(120., 368., 232.), v(76., 66., 60.))));
    car.add(e, p("rear_mount", "Rear engine mounting", "Fig 1.12 (83 to 87)", 38,
        "Coil spring and rubber bush in a channel under the gearbox. Pin the spigot with a 1/8 in rod before unbolting it, and note the packing washers.",
        Mesh::prism(&[v(-900., 262., -210.), v(-900., 250., -120.), v(-900., 250., 120.), v(-900., 262., 210.), v(-900., 278., 210.), v(-900., 266., 120.), v(-900., 266., -120.), v(-900., 278., -210.)], v(-90., 0., 0.))
            + Mesh::coil(v(-945., 266., 0.), v(-945., 312., 0.), 36., 5., 3.)));
    car.add(e, p("stabiliser", "Engine stabiliser", "Fig 1.12 (77 to 82)", 38,
        "Vertical link from the clutch housing to the bulkhead that stops the engine rocking.",
        Mesh::cyl(v(-560., 640., 30.), v(-560., 800., 30.), 8.) + Mesh::cyl(v(-560., 800., 30.), v(-560., 822., 30.), 26.) + Mesh::block(v(-560., 632., 30.), v(50., 26., 36.))));
}

fn cooling(car: &mut Car) {
    let c = Cooling;
    car.add(c, p("radiator", "Radiator", "Ch 2, section 5", 65,
        "Cross-panel mounting: setscrews at the sides and two nuts below. Note the plain and rubber washers. Store it upright.",
        Mesh::block(v(470., 590., 0.), v(62., 440., 480.)) + Mesh::block(v(470., 838., 0.), v(80., 56., 480.)) + Mesh::block(v(470., 352., 0.), v(76., 36., 480.))
            + Mesh::strokes((1..12).map(|i| { let z = -240. + 40. * i as f32; (v(502., 370., z), v(502., 810., z)) }))));
    car.add(c, p("radiator_cap", "Radiator filler cap", "Ch 2, section 2", 64,
        "Pressure cap. Never remove it hot.", Mesh::cyl(v(470., 866., 90.), v(470., 884., 90.), 32.)).est());
    car.add(c, p("fan_cowl", "Fan cowl", "Ch 2, section 5", 65,
        "Four nuts. The top left one also holds the drain tap rod bracket. Hang it over the fan before lifting the radiator.",
        Mesh::lathe(v(432., 625., 0.), v(-1., 0., 0.), &[(0., 238.), (24., 222.), (52., 214.)])));
    let fan = {
        let mut m = Mesh::cyl(v(372., 625., 0.), v(380., 625., 0.), 58.);
        for i in 0..12 {
            m = m + Mesh::prism(&[v(374., 680., -10.), v(380., 680., 10.), v(384., 822., 22.), v(366., 822., -22.)], v(3., 0., 0.)).rot(v(0., 625., 0.), Vec3::X, 30. * i as f32);
        }
        m
    };
    car.add(c, p("fan", "Cooling fan", "Fig 2.4", 67,
        "Twelve blades in one piece, held by four setscrews. Mark fan, balance pieces and hub together to keep the balance.", fan));
    car.add(c, p("water_pump", "Water pump", "Fig 2.8", 69,
        "Centrifugal pump on the front timing cover, sharing the fan spindle.",
        Mesh::lathe(v(262., 625., 0.), Vec3::X, &[(0., 72.), (30., 66.), (40., 34.), (96., 26.)]) + Mesh::pipe(&[v(290., 625., 40.), v(292., 600., 110.), v(330., 560., 150.)], 21.)));
    car.add(c, p("fan_pulley", "Fan pulley", "Fig 2.8 (15)", 69,
        "Bolted to the pump spindle with the fan.", Mesh::lathe(v(346., 625., 0.), Vec3::X, &[(0., 62.), (8., 50.), (16., 62.)])));
    car.add(c, p("fan_belt", "Fan belt", "Ch 2, section 10", 68,
        "Runs over the crankshaft, fan and dynamo pulleys. About 1/2 in of movement midway between fan and dynamo. Never lever it on or off.",
        {
            let pts = [v(320., 362., 0.), v(320., 390., 58.), v(340., 610., 60.), v(352., 684., 14.), v(352., 684., -40.), v(346., 612., -262.), v(340., 540., -264.), v(322., 372., -40.)];
            Mesh::pipe(&[&pts[..], &pts[..1]].concat(), 7.)
        }));
    car.add(c, p("thermostat", "Thermostat and housing", "Fig 2.3", 67,
        "On the front of the water rail, ahead of the carburettors, under the outlet elbow. Fit a new gasket.",
        Mesh::cyl(v(200., 858., 235.), v(258., 858., 235.), 38.)));
    car.add(c, p("water_rail", "Water outlet pipe (water rail)", "Fig 1.7 (89)", 34,
        "Collects hot water along the inlet side of the head.", Mesh::pipe(&[v(200., 858., 235.), v(60., 862., 208.), v(-380., 862., 206.)], 17.)));
    car.add(c, p("top_hose", "Top radiator hose", "Ch 2, section 5", 65,
        "From the thermostat elbow to the header tank.", Mesh::pipe(&[v(258., 858., 235.), v(320., 858., 228.), v(380., 845., 190.), v(430., 838., 150.)], 21.)));
    car.add(c, p("bottom_hose", "Bottom radiator hose", "Ch 2, section 5", 65,
        "From the radiator bottom tank to the water pump inlet.", Mesh::pipe(&[v(330., 560., 150.), v(350., 480., 168.), v(390., 380., 172.), v(432., 356., 168.)], 22.)));
    car.add(c, p("bypass_hose", "Water pump bypass hose", "Fig 2.8 (16)", 69,
        "Short hose from the thermostat housing down to the pump.", Mesh::pipe(&[v(228., 822., 235.), v(236., 740., 210.), v(278., 660., 120.), v(290., 636., 50.)], 13.)));
    car.add(c, p("radiator_drain", "Radiator drain tap", "Fig 2.1", 64,
        "Worked by a remote rod with a split pin.", Mesh::cyl(v(440., 344., -170.), v(415., 340., -170.), 9.) + Mesh::pipe(&[v(415., 345., -170.), v(415., 600., -236.), v(420., 850., -236.)], 4.)));
    car.add(c, p("block_drain", "Cylinder block drain tap", "Fig 2.2", 65,
        "Left-hand rear of the block, below the exhaust manifold.", Mesh::cyl(v(-400., 560., -112.), v(-400., 556., -146.), 9.)));
    car.add(c, p("heater", "Heater unit", "Fig 12.29", 270,
        "On the bulkhead behind the engine. Two bolts and three nuts on studs. Fitting the demister hoses needs sealing compound.",
        Mesh::block(v(-655., 800., -110.), v(120., 230., 340.))));
    car.add(c, p("heater_motor", "Heater fan and motor", "Ch 10, section 29", 207,
        "Three setscrews with rubber washers. The heater must come out first.",
        Mesh::cyl(v(-540., 810., -290.), v(-650., 810., -290.), 105.) + Mesh::cyl(v(-510., 810., -290.), v(-540., 810., -290.), 46.)));
    car.add(c, p("heater_tap", "Heater water control tap", "Fig 12.29", 270,
        "On the heater body with a rubber sealing washer. Set to HOT before draining or filling the system.",
        Mesh::cyl(v(-592., 742., -70.), v(-592., 780., -70.), 16.) + Mesh::block(v(-588., 762., -48.), v(26., 20., 26.))));
    car.add(c, p("heater_hoses", "Heater hoses", "Ch 1, section 5", 21,
        "Two pipes clipped at the rear of the engine.",
        Mesh::pipe(&[v(-380., 862., 206.), v(-470., 830., 170.), v(-540., 770., 20.), v(-585., 760., -50.)], 11.)
            + Mesh::pipe(&[v(-600., 700., -160.), v(-520., 640., -60.), v(-440., 600., 160.), v(-200., 610., 180.), v(180., 610., 180.), v(292., 600., 120.)], 11.)));
    car.add(c, p("demister_ducts", "Demister hoses", "Fig 12.30", 271,
        "From the heater to the windscreen slots.",
        [1f32, -1.].iter().map(|&s| Mesh::pipe(&[v(-690., 880., -110. + 60. * s), v(-720., 930., 120. * s), v(-745., 955., 330. * s)], 26.)).sum()).qty(2));
}

fn fuel(car: &mut Car) {
    let f = Fuel;
    let carb = |x: f32| {
        Mesh::block(v(x, 812., 322.), v(84., 80., 66.))
            + Mesh::lathe(v(x, 846., 326.), Vec3::Y, &[(0., 50.), (24., 50.), (30., 40.), (66., 38.), (74., 14.), (92., 12.)])
            + Mesh::cyl(v(x, 740., 326.), v(x, 772., 326.), 24.)
    };
    car.add(f, p("carb_front", "Front carburettor (SU HD6)", "Fig 3.13 (1)", 84,
        "1.75 in SU. Standard needles: TM with 7:1 compression and a paper filter, CI with 8:1 or 9:1, SC with an oil bath cleaner. Check which is fitted.", carb(-8.)));
    car.add(f, p("carb_rear", "Rear carburettor (SU HD6)", "Fig 3.13 (2)", 84,
        "Matches the front one. Top up the dampers with SAE 20 oil.", carb(-216.)));
    let float = |x: f32| Mesh::lathe(v(x, 742., 372.), Vec3::Y, &[(0., 34.), (74., 36.), (80., 40.), (88., 38.), (100., 10.)]);
    car.add(f, p("float_chambers", "Float chambers", "Fig 3.13 (17)", 84,
        "One per carburettor. Clean the filter behind each banjo bolt every 5,000 miles.", float(76.) + float(-300.)).qty(2));
    car.add(f, p("aux_carb", "Auxiliary starting carburettor", "Fig 3.13 (30), Fig 3.32", 92,
        "Solenoid-operated cold start device beside the front carburettor. The wiring diagram calls its coil the choke solenoid.",
        Mesh::cyl(v(-100., 742., 350.), v(-100., 800., 350.), 15.) + Mesh::cyl(v(-100., 800., 350.), v(-100., 856., 350.), 21.)));
    car.add(f, p("throttle_linkage", "Throttle linkage", "Fig 3.13 (74 to 81)", 84,
        "Couplings between the two spindles, bell crank, link rod and return spring.",
        Mesh::cyl(v(40., 776., 350.), v(-264., 776., 350.), 5.) + Mesh::cyl(v(-112., 776., 350.), v(-300., 700., 330.), 4.)
            + Mesh::pipe(&[v(-300., 700., 330.), v(-460., 690., 330.), v(-600., 640., 330.)], 4.) + Mesh::coil(v(-112., 760., 340.), v(-30., 690., 270.), 6., 1., 10.)));
    car.add(f, p("starting_pipes", "Starting pipes", "Fig 1.7 (84 to 86)", 34,
        "Carry the cold start mixture from the auxiliary carburettor to the inlet manifold.",
        Mesh::pipe(&[v(-100., 742., 350.), v(-108., 712., 290.), v(50., 736., 262.), v(100., 782., 262.)], 7.) + Mesh::pipe(&[v(-108., 712., 290.), v(-270., 736., 262.), v(-320., 782., 262.)], 7.)));
    car.add(f, p("intake_pipe", "Air intake pipe", "Ch 1, section 5", 21,
        "Two bolts to each carburettor.",
        Mesh::pipe(&[v(60., 830., 398.), v(-270., 830., 398.)], 40.) + Mesh::pipe(&[v(-112., 850., 398.), v(-118., 905., 330.), v(-126., 945., 200.), v(-130., 945., 40.), v(-130., 942., -120.)], 30.)));
    car.add(f, p("air_cleaner", "Air cleaner", "Fig RM.6", 11,
        "Early 3.4s had a wire mesh or oil bath cleaner, later ones paper. Drawn here as the oil bath type: wing nut on top, engine oil to the arrow.",
        Mesh::lathe(v(-130., 868., -285.), Vec3::Y, &[(0., 140.), (62., 142.), (72., 146.), (84., 120.), (88., 10.)])).est());
    car.add(f, p("fuel_filter", "Petrol filter", "Fig RM.8", 12,
        "Glass bowl and gauze in the feed line. Undo the nut below and swing the clip aside, holding the bowl.",
        Mesh::lathe(v(-420., 690., 420.), Vec3::Y, &[(0., 14.), (8., 28.), (62., 30.), (66., 38.), (84., 36.)])));
    car.add(f, p("fuel_pipe_carbs", "Petrol feed pipe, filter to carburettors", "Fig 3.1 (27)", 74,
        "Banjo unions at the float chambers. Note the fibre sealing washers.",
        Mesh::pipe(&[v(-388., 766., 420.), v(-330., 790., 440.), v(-300., 834., 404.)], 5.) + Mesh::pipe(&[v(-330., 790., 440.), v(-100., 760., 446.), v(60., 790., 440.), v(76., 834., 404.)], 5.)));
    car.add(f, p("fuel_pipe_main", "Petrol pipe, tank to filter", "Fig 3.1 (16, 17, 23)", 74,
        "Rear, front and intermediate pipes joined by unions along the underside of the car.",
        Mesh::pipe(&[v(-3150., 660., -505.), v(-3050., 500., -500.), v(-2900., 440., -470.), v(-2400., 262., -455.), v(-2000., 215., -455.), v(-1000., 212., -455.), v(-620., 240., -440.), v(-560., 285., -250.), v(-560., 285., 250.), v(-540., 400., 430.), v(-480., 640., 450.), v(-450., 762., 420.)], 5.)).est());
    car.add(f, p("fuel_tank", "Petrol tank", "Fig 3.1 (1)", 74,
        "Flat tank under the boot floor, 12 gallons (54.5 litres), vented through the filler cap. Rubber pads at the mountings. The curved edge clears the spare wheel well.",
        Mesh::plan(&{
            let mut q = vec![(-2990., -150.), (-2960., -520.), (-3060., -585.), (-3400., -540.), (-3520., -420.), (-3540., -120.)];
            q.extend((0..=6).map(|i| { let a = (205f32 + 21. * i as f32).to_radians(); (-3225. + 368. * a.cos(), 215. + 368. * a.sin()) }));
            q
        }, 335., 500.)));
    car.add(f, p("tank_filter", "Petrol tank filter and drain", "Fig 3.1 (4)", 74,
        "Screws into the underside of the tank.", Mesh::cyl(v(-3300., 306., -400.), v(-3300., 380., -400.), 18.)));
    car.add(f, p("fuel_filler", "Petrol filler neck and cap", "Fig 3.1 (2, 3)", 74,
        "Under the lid in the left rear wing. The tank breathes through the cap.",
        Mesh::pipe(&[v(-3090., 500., -480.), v(-3070., 640., -560.), v(-3055., 745., -665.)], 27.) + Mesh::cyl(v(-3055., 745., -665.), v(-3053., 757., -684.), 36.)));
    car.add(f, p("fuel_pump", "Petrol pump (SU electric)", "Fig 3.2", 75,
        "In the boot on the left. Two self-locking nuts with rubber grommets: perished grommets make the pump noisy.",
        Mesh::cyl(v(-3185., 690., -505.), v(-3275., 690., -505.), 30.) + Mesh::block(v(-3160., 690., -505.), v(50., 74., 70.))));
    car.add(f, p("fuel_flex", "Flexible petrol pipes at the pump", "Fig 3.1 (12, 13)", 74,
        "One from the tank to the pump, one from the pump to the main pipe.",
        Mesh::pipe(&[v(-3160., 720., -480.), v(-3200., 620., -430.), v(-3230., 500., -400.)], 7.) + Mesh::pipe(&[v(-3150., 660., -505.), v(-3110., 600., -520.), v(-3050., 505., -500.)], 7.)).qty(2));
}

fn exhaust(car: &mut Car) {
    let x = Exhaust;
    car.add(x, p("downpipe_front", "Front downpipe", "Fig 12.34 (1)", 272,
        "Copper sealing ring at the manifold flange. Use a new one every time. Route behind the engine is estimated.",
        Mesh::pipe(&[v(48., 684., -245.), v(40., 480., -240.), v(-60., 262., -225.), v(-430., 205., -190.), v(-640., 200., 20.), v(-860., 200., 240.), v(-1300., 200., 262.), v(-1480., 215., 262.)], 22.)).est());
    car.add(x, p("downpipe_rear", "Rear downpipe", "Fig 12.34 (2)", 272,
        "Copper sealing ring at the manifold flange. Route behind the engine is estimated.",
        Mesh::pipe(&[v(-268., 684., -245.), v(-285., 480., -240.), v(-360., 290., -240.), v(-520., 205., -170.), v(-700., 200., 70.), v(-880., 200., 330.), v(-1300., 200., 342.), v(-1480., 215., 352.)], 22.)).est());
    let silencer = |z: f32| Mesh::lathe(v(-1480., 225., z), v(-1., 0., 0.), &[(0., 22.), (50., 24.), (62., 52.), (560., 52.), (572., 24.), (620., 22.)]);
    car.add(x, p("silencer_inner", "Inner silencer", "Fig 12.34 (9)", 272,
        "The 3.4 Mk 1 has two separate silencers joined by straps.", silencer(242.)).est());
    car.add(x, p("silencer_outer", "Outer silencer", "Fig 12.34 (10)", 272,
        "Shares its rubber mountings with the inner one.", silencer(356.)).est());
    let tail = |z: f32| Mesh::pipe(&[v(-2100., 225., z), v(-2330., 300., z + 20.), v(-2560., 520., z + 60.), v(-2760., 540., z + 70.), v(-3000., 330., z + 210.), v(-3400., 262., z + 190.), v(-3700., 258., z + 180.)], 19.);
    car.add(x, p("tail_pipes", "Tail pipes", "Fig 12.34 (15)", 272,
        "The manual puts the Mk 1 tail pipe bracket under the right-hand end of the rear bumper; the Mk 2 moved it to the left.", tail(242.) + tail(312.)).qty(2).est());
    car.add(x, p("exhaust_mounts", "Exhaust rubber mountings", "Fig 12.34 (13, 21)", 272,
        "Check for perished rubber if the system knocks.",
        Mesh::block(v(-1640., 292., 300.), v(40., 26., 60.)) + Mesh::block(v(-1960., 292., 300.), v(40., 26., 60.)) + Mesh::block(v(-3520., 300., 470.), v(30., 40., 90.))).qty(3).est());
}
