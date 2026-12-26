//! Body shell, underframe, glass, brightwork and cabin.
//! Outline scaled from the side and plan drawings in Fig 10.54 and the published
//! overall dimensions (length 180.75 in, width 66.75 in, height 57.5 in).

use super::{HUB_Y, REAR_AXLE};
use super::leaper::leaper;
use crate::mesh::{Mesh, table, v};
use crate::model::{Car, System::*, p};
use glam::Vec3;

type Row = (f32, [(f32, f32); 8]);

/// Cross-sections of the right half, nose to tail. Each is eight (z, y) points running
/// from the bottom edge, up the flank, over the shoulder and in to the centreline.
#[rustfmt::skip]
const HULL: &[Row] = &[
    (705.,  [(250.,345.),(300.,430.),(320.,560.),(305.,680.),(250.,755.),(120.,790.),(60.,800.),(0.,800.)]),
    (660.,  [(470.,330.),(530.,430.),(555.,570.),(540.,690.),(470.,790.),(135.,842.),(70.,855.),(0.,860.)]),
    (560.,  [(640.,320.),(700.,420.),(730.,570.),(715.,720.),(620.,835.),(190.,880.),(95.,900.),(0.,906.)]),
    (400.,  [(740.,305.),(795.,420.),(815.,580.),(800.,760.),(690.,875.),(270.,915.),(135.,938.),(0.,945.)]),
    (150.,  [(790.,290.),(835.,430.),(843.,600.),(825.,790.),(715.,915.),(420.,945.),(210.,975.),(0.,985.)]),
    (-150., [(800.,270.),(842.,430.),(848.,620.),(828.,810.),(725.,935.),(560.,965.),(280.,1005.),(0.,1017.)]),
    (-500., [(795.,250.),(840.,430.),(848.,640.),(826.,830.),(745.,955.),(680.,985.),(340.,1030.),(0.,1043.)]),
    (-735., [(785.,240.),(838.,430.),(848.,640.),(826.,840.),(770.,960.),(735.,985.),(370.,1040.),(0.,1055.)]),
    (-1200.,[(785.,235.),(838.,430.),(846.,640.),(826.,840.),(775.,965.),(740.,985.),(370.,1040.),(0.,1055.)]),
    (-1660.,[(780.,235.),(834.,430.),(842.,640.),(822.,835.),(770.,960.),(735.,980.),(370.,1035.),(0.,1050.)]),
    (-2100.,[(772.,238.),(824.,430.),(832.,640.),(812.,830.),(758.,945.),(718.,965.),(360.,1025.),(0.,1045.)]),
    (-2450.,[(755.,245.),(808.,430.),(818.,640.),(798.,820.),(738.,925.),(690.,948.),(345.,1015.),(0.,1040.)]),
    (-2727.,[(735.,255.),(785.,430.),(795.,630.),(775.,800.),(705.,900.),(620.,935.),(310.,1010.),(0.,1030.)]),
    (-3000.,[(700.,270.),(748.,430.),(755.,610.),(732.,770.),(650.,870.),(500.,935.),(250.,1000.),(0.,1018.)]),
    (-3250.,[(645.,290.),(690.,430.),(695.,590.),(668.,735.),(580.,825.),(430.,890.),(215.,940.),(0.,955.)]),
    (-3450.,[(570.,315.),(612.,430.),(612.,570.),(582.,690.),(490.,770.),(370.,820.),(185.,858.),(0.,870.)]),
    (-3580.,[(450.,340.),(480.,430.),(480.,550.),(450.,640.),(380.,705.),(290.,745.),(145.,775.),(0.,785.)]),
    (-3640.,[(300.,365.),(320.,430.),(320.,530.),(300.,600.),(250.,650.),(190.,680.),(95.,695.),(0.,700.)]),
];

/// Roof line: cant rail, shoulder, centre.
#[rustfmt::skip]
const ROOF: &[(f32, [(f32, f32); 3])] = &[
    (-1085.,[(525.,1330.),(330.,1368.),(0.,1385.)]),
    (-1300.,[(585.,1375.),(350.,1420.),(0.,1435.)]),
    (-1660.,[(600.,1395.),(360.,1447.),(0.,1461.)]),
    (-2050.,[(590.,1380.),(355.,1435.),(0.,1450.)]),
    (-2350.,[(555.,1335.),(335.,1385.),(0.,1400.)]),
    (-2580.,[(490.,1245.),(300.,1295.),(0.,1312.)]),
];

/// Point on the hull at station `x`; `s` runs 0 (bottom) to 7 (centreline).
pub fn hull(x: f32, s: f32) -> Vec3 {
    let c = table(HULL, x);
    let i = (s.floor() as usize).min(6);
    let t = s - i as f32;
    let get = |k: i32| c[k.clamp(0, 7) as usize];
    let (a, b, d, e) = (get(i as i32 - 1), get(i as i32), get(i as i32 + 1), get(i as i32 + 2));
    let cr = |a: f32, b: f32, c: f32, d: f32| {
        0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t)
    };
    v(x, cr(a.1, b.1, d.1, e.1), cr(a.0, b.0, d.0, e.0))
}

pub fn roof(x: f32, s: f32) -> Vec3 {
    let c = table(ROOF, x);
    let (a, b, d) = (c[0], c[1], c[2]);
    // Quadratic through the three points, flat at the centreline.
    let q = |a: f32, b: f32, d: f32| a * (1. - s) * (1. - 2. * s) + b * 4. * s * (1. - s) + d * s * (2. * s - 1.);
    v(x, q(a.1, b.1, d.1), q(a.0, b.0, d.0))
}

/// Height of the outer skin above a point under the bonnet, `z` from the centreline. None if
/// the point is outside it.
pub fn skin_over(x: f32, z: f32) -> Option<f32> {
    let (mut lo, mut hi) = (4., 7.);
    if z.abs() > hull(x, lo).z {
        return None;
    }
    for _ in 0..18 {
        let m = (lo + hi) * 0.5;
        if hull(x, m).z > z.abs() { lo = m } else { hi = m }
    }
    Some(hull(x, lo).y)
}

/// Section position on the flank where the hull reaches height `y`.
fn at_height(x: f32, y: f32) -> f32 {
    let (mut lo, mut hi) = (0., 4.);
    for _ in 0..18 {
        let m = (lo + hi) * 0.5;
        if hull(x, m).y < y { lo = m } else { hi = m }
    }
    lo
}

/// Lower edge of a wing, cut by a wheel arch of radius `r` centred on the hub.
fn arch(x: f32, cx: f32, r: f32) -> f32 {
    let d = r * r - (x - cx) * (x - cx);
    if d <= 0. { 0. } else { at_height(x, HUB_Y + d.sqrt()) }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hull patch between two stations and two section limits that may vary along the length.
fn panel(x0: f32, x1: f32, nu: usize, nv: usize, s0: impl Fn(f32) -> f32, s1: impl Fn(f32) -> f32) -> Mesh {
    Mesh::patch(nu, nv, |a, b| {
        let x = lerp(x0, x1, a);
        hull(x, lerp(s0(x), s1(x), b))
    })
}

/// The turned-in lip along the top of a wing that the bonnet or boot lid closes on. Solid
/// only: the join itself is already drawn by the panels either side.
fn lip(x0: f32, x1: f32, nu: usize) -> Mesh {
    let m = Mesh::patch(nu, 1, |a, t| {
        let q = hull(lerp(x0, x1, a), lerp(4.96, 5.3, t));
        v(q.x, q.y - lerp(0.5, 9., t), q.z)
    });
    Mesh { lines: vec![], ..m }
}

/// The step behind an upright door join, just inside the skin. Solid only, like `lip`.
fn jamb(x0: f32, x1: f32, s0: impl Fn(f32) -> f32) -> Mesh {
    let m = Mesh::patch(1, 6, |a, t| {
        let x = lerp(x0, x1, a);
        hull(x, lerp(s0(x), 5., t)) - v(0., 0., 4.)
    });
    Mesh { lines: vec![], ..m }
}

/// The rolled edge round a wheel opening centred at `cx`, just inside the skin.
fn wheel_lip(cx: f32, r0: f32, r1: f32) -> Mesh {
    let m = Mesh::patch(14, 2, |a, t| {
        // Up from the sill, over the wheel and down again.
        let (leg, r) = (0.1, lerp(r0, r1, t));
        let (x, y) = if a < leg {
            (r, HUB_Y - 60. * (1. - a / leg))
        } else if a > 1. - leg {
            (-r, HUB_Y - 60. * (1. - (1. - a) / leg))
        } else {
            let th = std::f32::consts::PI * (a - leg) / (1. - 2. * leg);
            (r * th.cos(), HUB_Y + r * th.sin())
        };
        hull(cx + x, at_height(cx + x, y)) - v(0., 0., 4.)
    });
    Mesh { lines: vec![], ..m }
}

/// The ledge along the top of a door that the window glass rises through. Solid only.
fn ledge(x0: f32, x1: f32) -> Mesh {
    let m = Mesh::patch(8, 1, |a, t| hull(lerp(x0, x1, a), 5.) + v(0., 20., -18.) * t);
    Mesh { lines: vec![], ..m }
}

/// The roof turned down along the cant rail, behind the tops of the side windows. Solid only.
fn cant_lip() -> Mesh {
    let m = Mesh::patch(18, 1, |a, t| roof(lerp(-1090., -2575., a), 0.) - v(0., 24., 11.) * t);
    Mesh { lines: vec![], ..m }
}

/// Solid-only strip on the right-hand side, from the edge of a panel to the edge of the
/// windscreen or rear window it surrounds. `half` is half the width of the glass there.
fn surround(from: impl Fn(f32) -> Vec3, half: f32, to: impl Fn(f32) -> Vec3) -> Mesh {
    let m = Mesh::patch(8, 1, |a, t| {
        let q = from(a);
        q.lerp(to(0.5 + 0.5 * (q.z / half).min(1.)), t)
    });
    Mesh { lines: vec![], ..m }
}

fn both(m: Mesh) -> Mesh {
    m.clone() + m.mirror()
}

/// Lift a surface off the hull a little so trim does not flicker against the panel.
fn proud(mut q: Vec3, by: f32) -> Vec3 {
    q.z += by * q.z.signum();
    q
}

pub fn add(car: &mut Car) {
    outer(car);
    underframe(car);
    glass(car);
    trim(car);
    cabin(car);
}

/// Right-hand edge of the tall oval grille at a given height.
fn grille_edge(y: f32, out: f32) -> Vec3 {
    let s = ((y - 620.) / 232.).clamp(-1., 1.);
    v(742. - 0.2 * (y - 390.), y, (128. + 16. * s) * (1. - s * s).sqrt() + out)
}

/// Rear window: `a` runs left to right, `t` bottom to top.
pub fn rear_glass(a: f32, t: f32) -> Vec3 {
    let s = lerp(-1., 1., a);
    let bow = 1. - s * s;
    v(-2820. - 28. * bow, 1072. + 10. * bow, 430. * s).lerp(v(-2590. - 18. * bow, 1262. + 34. * bow, 400. * s), t)
}

/// Windscreen: `a` runs left to right, `t` bottom to top.
pub fn screen(a: f32, t: f32) -> Vec3 {
    let s = lerp(-1., 1., a);
    let bow = 1. - s * s;
    v(-772. + 60. * bow, 992. + 60. * bow, 690. * s).lerp(v(-1088. + 40. * bow, 1328. + 45. * bow, 512. * s), t)
}

/// Back edge of the scuttle, following the foot of the windscreen.
fn scuttle_edge(t: f32) -> Vec3 {
    let s = lerp(5., 7., t);
    let foot = screen(0.5 + 0.5 * (hull(-730., s).z / 690.).min(1.), 0.);
    hull(foot.x.max(-745.), s)
}

fn outer(car: &mut Car) {
    let b = Body;
    car.add(b, p("bonnet", "Bonnet", "Fig 12.1, section 23", 258,
        "Hinged at the rear, with the catch at the front. Mark the hinge positions first, then undo the two setscrews at each hinge with a helper taking the weight.",
        both(panel(655., -640., 8, 3, |_| 5.03, |_| 7.)
            // Front edge, turned down behind the grille shell.
            + Mesh { lines: vec![], ..Mesh::patch(1, 3, |a, t| {
                let q = hull(655., lerp(4.97, 7., t));
                v(lerp(655., 641., a), lerp(q.y, 830., a), q.z)
            }) })));
    car.add(b, p("scuttle", "Scuttle panel", "Fig 12.1", 258,
        "Panel between the bonnet and windscreen, carrying the wiper wheelboxes and the fresh-air vent.",
        both(Mesh::patch(1, 6, |a, t| hull(lerp(-645., scuttle_edge(t).x, a), lerp(5.03, 7., t)))
            + surround(scuttle_edge, 690., |a| screen(a, 0.))
            // The step the back edge of the bonnet closes on.
            + { let m = Mesh::patch(1, 8, |a, t| hull(lerp(-625., -660., a), lerp(5., 7., t)) - v(0., 5., 0.)); Mesh { lines: vec![], ..m } })));
    car.add(b, p("scuttle_vent", "Scuttle ventilator", "Ch 10, section 34", 209,
        "Opening fresh-air flap. Its lever knob comes off before the dash casing can be lowered.",
        Mesh::patch(1, 2, |a, t| { let q = hull(lerp(-652., -696., a), 7.); v(q.x, q.y + 6., lerp(-130., 130., t)) })).est());
    car.pair(b, p("front_wing", "Front wing", "Fig 12.1", 258,
        "Outer front wing, from the headlamp nacelle back to the front door. Carries the sidelamp, headlamp and flasher.",
        panel(705., -725., 13, 5, |x| arch(x, 0., 372.), |_| 5.)
            // The nose, curving in to meet the grille shell.
            + Mesh::patch(2, 6, |a, t| {
                let edge = if t < 0.8 { hull(705., lerp(0.6, 5., t / 0.8)) } else { hull(lerp(705., 657., (t - 0.8) * 5.), 5.) };
                edge.lerp(grille_edge(edge.y, 3.), a)
            })
            + lip(658., -725., 13) + wheel_lip(0., 370., 412.)));
    car.pair(b, p("front_door", "Front door", "Fig 12.1, section 9", 258,
        "Mark the hinge positions, then undo the six bolts holding the hinges to the door. The check strap has a split pin and clevis pin.",
        panel(-738., -1652., 5, 5, |_| 0.35, |_| 5.) + ledge(-738., -1660.)));
    car.pair(b, p("rear_door", "Rear door", "Fig 12.1, section 10", 258,
        "Trim comes off first: three bolts hold the bottom hinge and four cross-headed screws the top one.",
        panel(-1666., -2440., 5, 5, |x| arch(x, REAR_AXLE, 420.).max(0.35), |_| 5.) + ledge(-1658., -2440.)));
    car.pair(b, p("rear_wing", "Rear wing", "Fig 12.1", 258,
        "Rear quarter from the back door to the tail lamp.",
        panel(-2448., -3640., 10, 5, |x| arch(x, REAR_AXLE, 372.), |_| 5.) + lip(-2835., -3640., 9)
            // Reaching behind the wheel cover.
            + wheel_lip(REAR_AXLE, 350., 450.) + jamb(-2426., -2462., |x| arch(x, REAR_AXLE, 380.))));
    car.pair(b, p("rear_spat", "Rear wheel cover (nave plate)", "Ch 12, section 36", 273,
        "Cut-away spat over the rear wheel. Open the back door, undo two quick-release fasteners, lower it, then pull it forward off its rear peg.",
        Mesh::patch(6, 2, |a, t| {
            let x = REAR_AXLE + lerp(366., -366., a);
            let top = arch(x, REAR_AXLE, 366.);
            proud(hull(x, lerp(arch(x, REAR_AXLE, 292.).max(0.45), top.max(0.46), t)), 5.)
        })));
    car.add(b, p("boot_lid", "Boot lid", "Ch 12, section 24", 269,
        "Two hinges, each held by four setscrews. Disconnect the reverse and number plate lamp wiring before removing it.",
        both(panel(-2880., -3640., 6, 3, |_| 5.03, |_| 7.))));
    car.add(b, p("tail_panel", "Tail panel", "Fig 12.2", 258,
        "Closes the shell below the boot lid, behind the rear bumper.",
        Mesh::patch(6, 5, |a, t| {
            // Edge to edge between the wings, the top following the boot lid.
            let s = lerp(-1., 1., a);
            let edge = hull(-3640., 5. * t);
            v(-3640. - 10. * (1. - s * s) * (1. - t), edge.y + 20. * (1. - s * s) * t.powi(4), edge.z * s)
        })));
    car.add(b, p("tonneau_panel", "Rear parcel shelf panel", "Fig 12.2", 258,
        "Between the rear window and the boot opening.",
        both(panel(-2835., -2875., 1, 3, |_| 5.03, |_| 7.)
            + Mesh::patch(3, 1, |a, t| hull(-2840., lerp(7., 5.03, a)).lerp(rear_glass(lerp(0.5, 1., a), 0.), t))
            // The step the front edge of the boot lid closes on.
            + { let m = Mesh::patch(1, 8, |a, t| hull(lerp(-2860., -2900., a), lerp(5., 7., t)) - v(0., 5., 0.)); Mesh { lines: vec![], ..m } })));
    car.add(b, p("roof", "Roof panel", "Fig 12.1", 258,
        "Single pressing from the windscreen header to the rear window, welded to the cant rails.",
        both(Mesh::patch(9, 3, |a, t| roof(lerp(-1090., -2575., a), t)) + cant_lip()
            + surround(|a| roof(-1090., a), 512., |a| screen(a, 1.))
            + surround(|a| roof(-2575., a), 400., |a| rear_glass(a, 1.)))));
    car.pair(b, p("rear_quarter", "Rear roof quarter", "Fig 12.1", 258,
        "The thick rear pillar that tells a Mk 1 from a Mk 2.",
        Mesh::patch(4, 3, |a, t| {
            let lower = hull(lerp(-2400., -2850., a), 5.);
            let upper = roof(lerp(-2360., -2575., a), 0.);
            let q = lower.lerp(upper, t);
            v(q.x, q.y, q.z + 26. * (t * (1. - t)) * 4. * (1. - a))
        }) + Mesh::patch(1, 3, |a, t| hull(-2850., 5.).lerp(roof(-2575., 0.), t).lerp(rear_glass(1., t), a))));
    car.pair(b, p("a_post", "Windscreen pillar (A-post)", "Fig 12.1", 258,
        "The Mk 1 has thicker window pillars than the Mk 2. The door light switch sits in the bottom hinge recess.",
        Mesh::pipe(&[v(-731., 240., 755.), v(-731., 640., 800.), v(-740., 940., 750.), v(-790., 1030., 712.), v(-930., 1170., 640.), v(-1088., 1330., 527.)], 24.) + jamb(-712., -752., |_| 0.35)
            + {
                // The flange the windscreen rubber sits on.
                let post = [v(-752., 985., 732.), v(-790., 1030., 712.), v(-930., 1170., 640.), v(-1088., 1330., 527.)];
                let m = Mesh::patch(3, 1, |a, t| {
                    let q = post[(a * 3.).round() as usize];
                    q.lerp(screen(1., (q.y - 992.) / 336.), t)
                });
                Mesh { lines: vec![], ..m }
            }));
    car.pair(b, p("b_post", "Centre pillar (B-post)", "Fig 12.1", 258,
        "Carries the front door striker and the rear door hinges, so the hinge screws are reached from both door openings.",
        Mesh::pipe(&[v(-1659., 250., 760.), v(-1659., 640., 800.), v(-1659., 965., 745.), v(-1659., 1200., 675.), v(-1659., 1388., 594.)], 22.) + jamb(-1638., -1680., |_| 0.35)));
    car.pair(b, p("sill", "Sill", "Fig 12.1", 258,
        "Structural box between the wheel arches. A common place for rust on a car without a separate chassis.",
        Mesh::prism(&[v(-400., 235., 690.), v(-400., 235., 782.), v(-400., 305., 800.), v(-400., 330., 690.)], v(-1960., 0., 0.))));
    car.add(b, p("front_valance", "Front lower panel", "Fig 12.1", 258,
        "Joins the wings beneath the radiator grille, behind the front bumper.",
        Mesh::patch(8, 2, |a, t| {
            let s = lerp(-1., 1., a);
            v(700. - 60. * s * s, lerp(330., 440., t), s * lerp(430., 490., t))
        })));
    car.add(b, p("fuel_flap", "Petrol filler lid", "Fig 12.28", 270,
        "Sprung lid in the left rear wing. Release the strong return spring before undoing the two hinge setscrews.",
        panel(-2985., -3125., 1, 1, |_| 3.45, |_| 4.05).map(|q| proud(q, 5.)).mirror()));
}

fn underframe(car: &mut Car) {
    let s = Structure;
    car.add(s, p("floor", "Main floor", "Fig 12.2", 258,
        "Ribbed floor pressing welded to the sills and chassis members.",
        Mesh::patch(8, 6, |a, t| v(lerp(-700., -2250., a), 300. + 25. * ((a * 8. * 3.14).sin().abs() * 0.3), lerp(-690., 690., t)))));
    car.add(s, p("tunnel", "Transmission tunnel", "Fig 12.2", 258,
        "Raised centre of the floor over the overdrive and propeller shaft.",
        Mesh::patch(6, 4, |a, t| {
            let th = std::f32::consts::PI * t;
            v(lerp(-960., -2250., a), 300. + lerp(290., 170., a) * th.sin(), lerp(190., 120., a) * th.cos())
        })));
    car.add(s, p("bulkhead", "Engine bulkhead", "Fig 12.2", 258,
        "Separates engine bay and cabin. Pedal box, heater, battery tray and main grommets are all fixed to it.",
        Mesh::patch(6, 4, |a, t| {
            let z = lerp(-745., 745., a);
            let recess = (1. - (z.abs() / 260.).min(1.)) * (1. - t) * 130.;
            v(-600. - recess, lerp(300., 940., t), z)
        })));
    car.add(s, p("gearbox_dome", "Gearbox dome cover", "Ch 1, section 5", 21,
        "Removable cover over the gearbox, held by eleven screws. Take it off to reach the reverse and overdrive switches.",
        Mesh::patch(3, 4, |a, t| {
            let th = std::f32::consts::PI * t;
            v(lerp(-740., -960., a), 300. + 300. * th.sin(), 235. * th.cos())
        })));
    let rail = |z: f32| {
        [(610., 330.), (300., 345.), (120., 400.), (-120., 400.), (-420., 270.), (-1000., 235.), (-2050., 235.), (-2330., 300.),
         (-2560., 470.), (-2850., 480.), (-3100., 440.), (-3560., 420.)]
            .map(|q| v(q.0, q.1, if q.0 > -300. { z - 40. } else { z }))
    };
    car.pair(s, p("chassis_rail", "Chassis side member", "Fig 12.2", 258,
        "Box section running the length of the shell. Front subframe, rear springs and bumpers all bolt to it.",
        Mesh::pipe(&rail(400.), 34.)));
    car.pair(s, p("inner_wing", "Wing valance (inner wing)", "Fig 12.2", 258,
        "Inner panel of the engine bay. The left one carries the control box and fuses, the right one the wiper motor and brake servo.",
        Mesh::patch(6, 3, |a, t| {
            let x = lerp(560., -600., a);
            let edge = hull(x, 5.);
            let z = edge.z.max(300.) - 8.;
            let top = skin_over(x, z).unwrap_or(edge.y).min(edge.y) - 14.;
            v(x, lerp(430., top, t), lerp(470., z, t * t))
        })));
    car.pair(s, p("front_arch", "Front wheel arch", "Fig 12.2", 258,
        "Closing panel above the front wheel. The right-hand one hides the brake servo and vacuum reservoir.",
        Mesh::patch(8, 2, |a, t| {
            let th = std::f32::consts::PI * a;
            v(395. * th.cos(), HUB_Y + 395. * th.sin(), lerp(500., 790., t))
        })));
    car.pair(s, p("rear_arch", "Rear wheel arch", "Fig 12.2", 258,
        "Inner arch welded to the rear wing. The rear damper top mounting is above it, inside the car.",
        Mesh::patch(8, 2, |a, t| {
            let th = std::f32::consts::PI * a;
            v(REAR_AXLE + 392. * th.cos(), HUB_Y + 392. * th.sin(), lerp(500., 735., t))
        })));
    car.add(s, p("seat_pan", "Rear seat pan", "Fig 12.2", 258,
        "Raised floor under the rear seat, clearing the axle and propeller shaft.",
        Mesh::patch(5, 5, |a, t| v(lerp(-2100., -2700., a), lerp(400., 520., (a * 1.3).min(1.)), lerp(-640., 640., t)))));
    car.add(s, p("boot_floor", "Boot floor", "Fig 12.2", 258,
        "Lifts to reach the spare wheel. The petrol tank hangs underneath on the left.",
        Mesh::patch(4, 5, |a, t| {
            let x = lerp(-2700., -3590., a);
            let w = hull(x, 1.).z - 60.;
            v(x, 520., lerp(-w, w, t))
        })));
    car.add(s, p("spare_well", "Spare wheel well", "Fig 12.2", 258,
        "Round pan under the boot floor. Check it for standing water.",
        Mesh::lathe(v(-3225., 300., 215.), Vec3::Y, &[(0., 40.), (0., 330.), (215., 352.)])));
    car.add(s, p("radiator_panel", "Radiator surround and bonnet catch channel", "Ch 1, ordering spares", 7,
        "Cross-panel ahead of the radiator. The car number is stamped in the bonnet catch channel, forward of the header tank.",
        Mesh::block(v(545., 834., 0.), v(46., 34., 620.)) + both(Mesh::block(v(545., 640., 300.), v(30., 420., 34.)))));
}

fn glass(car: &mut Car) {
    let g = Glass;
    car.add(g, p("windscreen", "Windscreen", "Fig 12.17", 266,
        "On the Mk 1 the rubber goes on the glass first and the screen is fitted from inside the car, top edge first.",
        Mesh::patch(6, 3, screen)));
    car.add(g, p("windscreen_seal", "Windscreen rubber and finisher", "Fig 12.17", 266,
        "Flat side of the rubber faces the rear, with the join at the bottom. Reuse it only if it is in perfect condition.",
        {
            let edge: Vec<Vec3> = (0..=10).map(|i| screen(i as f32 / 10., 0.)).collect();
            let top: Vec<Vec3> = (0..=10).map(|i| screen(i as f32 / 10., 1.)).collect();
            Mesh::pipe(&edge, 9.) + Mesh::pipe(&top, 9.)
                + Mesh::pipe(&[edge[0], top[0]], 9.) + Mesh::pipe(&[edge[10], top[10]], 9.)
        }));
    car.add(g, p("rear_window", "Rear window", "Ch 12, section 19", 267,
        "The small Mk 1 screen. The wrap-round Mk 2 glass does not fit.",
        Mesh::patch(5, 2, rear_glass)));
    let side = |x0: f32, x1: f32, tx0: f32, tx1: f32, curve: f32| {
        Mesh::patch(4, 2, move |a, t| {
            let lo = hull(lerp(x0, x1, a), 5.);
            let hi = roof(lerp(tx0, tx1, a), 0.);
            let mut q = v(lo.x, lo.y + 12., lo.z - 12.).lerp(v(hi.x, hi.y - 14., hi.z - 4.), t);
            q.x -= curve * a * (1. - (2. * t - 0.6).powi(2)).max(0.);
            q.z += 60. * t * (1. - t);
            q
        })
    };
    car.pair(g, p("front_quarterlight", "Front quarterlight", "Ch 12, section 13", 262,
        "No-draught ventilator. On the Mk 1 it adjusts through a small aperture in the door, under the glued covering.", side(-778., -1010., -1092., -1150., 0.)));
    car.pair(g, p("front_door_glass", "Front door glass", "Ch 12, section 12", 262,
        "Comes out with the window frame. Note the packing pieces under each frame screw and put them back in the same place.", side(-1010., -1652., -1150., -1652., 0.)));
    car.pair(g, p("rear_door_glass", "Rear door glass", "Ch 12, section 12", 262,
        "The Mk 1 has no opening rear quarterlight. Wind the glass up about a third before refitting the frame.", side(-1666., -2400., -1666., -2390., 45.)));
}

fn trim(car: &mut Car) {
    let t = Trim;
    car.add(t, p("grille", "Radiator grille", "Fig 12.23", 268,
        "Take off the bonnet catch striker plate, the setscrew at the top, then five nuts and angle brackets on a Mk 1.",
        {
            let edge = |s: f32| {
                // Tall oval, wider above the middle.
                let th = std::f32::consts::TAU * s;
                let q = grille_edge(620. + 232. * th.sin(), 0.);
                v(q.x, q.y, q.z * if th.cos() < 0. { -1. } else { 1. })
            };
            let ring: Vec<Vec3> = (0..=28).map(|i| edge(i as f32 / 28.)).collect();
            let slats = (-4..=4).flat_map(|i| {
                let z = i as f32 * 27.;
                let h = 226. * (1. - (z / 144.) * (z / 144.)).max(0.05).sqrt();
                let (y0, y1) = (620. - h, 620. + h);
                [(v(736. - 0.2 * (y0 - 390.), y0, z), v(736. - 0.2 * (y1 - 390.), y1, z))]
            });
            Mesh::pipe(&ring, 10.) + Mesh::strokes(slats)
                + Mesh { lines: vec![], ..Mesh::patch(4, 4, |a, b| {
                    let e = edge(a);
                    v(676., 620., 0.).lerp(v(e.x - 14., e.y, e.z), b)
                }) }
        }));
    car.add(t, p("grille_badge", "Radiator badge", "", 0,
        "Badge at the top of the grille shell.", Mesh::cyl(v(655., 872., 0.), v(672., 870., 0.), 24.)).est());
    car.add(t, p("mascot", "Bonnet mascot", "", 0,
        "The leaping jaguar, about 7.8 in (198 mm) from nose to tail, on its foot on the bonnet centreline. An optional fitting on some cars.",
        {
            let (a, b) = (hull(520., 7.), hull(420., 7.));
            leaper(hull(470., 7.), ((b.y - a.y) / (a.x - b.x)).atan().to_degrees())
        }).est());
    let bumper = |x: f32, y: f32, dir: f32, w: f32, wrap: f32| {
        Mesh::patch(12, 2, move |a, b| {
            let s = lerp(-1., 1., a);
            let bulge = (std::f32::consts::PI * b).sin() * 26.;
            v(x + dir * (bulge - wrap * s.powi(4) - 40. * s * s), y + lerp(-52., 52., b), s * w)
        })
    };
    car.add(t, p("front_bumper", "Front bumper", "Fig 12.26", 269,
        "Slotted blade bolted to chassis brackets and side angle brackets.", bumper(776., 440., 1., 770., 190.)));
    car.add(t, p("rear_bumper", "Rear bumper", "Fig 12.27", 270,
        "Setscrews at two side brackets and two large setscrews into rubber mountings.", bumper(-3710., 455., -1., 725., 260.)));
    car.pair(t, p("front_overrider", "Front over-rider", "Fig 12.26", 269,
        "On the Mk 1 the over-rider nuts also hold the bumper to its inner bracket.",
        Mesh::lathe(v(796., 360., 330.), Vec3::Y, &[(0., 12.), (30., 28.), (95., 32.), (150., 26.), (178., 10.)])));
    car.pair(t, p("rear_overrider", "Rear over-rider", "Fig 12.27", 270,
        "Held by a single nut from behind the bumper.",
        Mesh::lathe(v(-3734., 370., 380.), Vec3::Y, &[(0., 12.), (30., 28.), (95., 32.), (150., 26.), (178., 10.)])));
    car.pair(t, p("front_door_handle", "Front door handle", "Fig 12.15", 264,
        "Push-button handle, stamped N.S. or O.S. on the plunger housing. Set 1/32 in (0.8 mm) clearance between plunger and lock contactor.",
        Mesh::pipe(&[v(-1480., 850., 828.), v(-1500., 852., 852.), v(-1590., 852., 850.), v(-1610., 850., 824.)], 8.)));
    car.pair(t, p("rear_door_handle", "Rear door handle", "Fig 12.15", 264,
        "Works like the front handle but uses a rigid connecting link.",
        Mesh::pipe(&[v(-2160., 842., 818.), v(-2180., 844., 842.), v(-2270., 842., 836.), v(-2290., 840., 812.)], 8.)));
    car.pair(t, p("waist_moulding", "Waist moulding", "Ch 12, section 12", 262,
        "Chrome strip below the side windows.",
        {
            let pts: Vec<Vec3> = (0..=10).map(|i| { let q = hull(lerp(-745., -2430., i as f32 / 10.), 4.6); v(q.x, q.y + 6., q.z + 3.) }).collect();
            Mesh::pipe(&pts, 6.)
        }));
    car.add(t, p("boot_plinth", "Number plate and reverse lamp plinth", "Ch 12, section 24", 269,
        "Housing on the boot lid with the number plate lamp and reverse lamp behind one cover.",
        Mesh::side(&[(-3560., 800.), (-3590., 806.), (-3660., 745.), (-3625., 735.)], -130., 130.)));
}

fn cabin(car: &mut Car) {
    let i = Interior;
    car.add(i, p("dash_top", "Screen rail capping", "Ch 10, section 21", 202,
        "Veneered rail below the windscreen. One hidden nut at each end; lift it off to reach the flasher unit and map light.",
        Mesh::patch(8, 2, |a, t| {
            let s = lerp(-1., 1., a);
            v(lerp(-745., -835., t) + 70. * (1. - s * s), 985. - 14. * t, s * 690.)
        })));
    car.add(i, p("centre_facia", "Centre facia panel", "Fig 10.42", 210,
        "Mk 1 veneered panel over the instruments. Remove the thumb screws, cigar lighter, light switch lever and wiper knob first.",
        Mesh::block(v(-838., 862., 0.), v(10., 190., 480.))));
    car.add(i, p("instrument_panel", "Instrument panel", "Fig 10.43", 210,
        "Metal panel behind the centre facia. Three bolts: mark their position first. Take care with the water temperature capillary.",
        Mesh::block(v(-822., 862., 0.), v(6., 200., 500.))));
    car.add(i, p("facia_right", "Facia panel, right", "Ch 12, section 20", 268,
        "Driver's side facia. The right-hand wiper wheelbox is behind it.", Mesh::block(v(-832., 880., 470.), v(18., 150., 420.))));
    car.add(i, p("facia_left", "Glove box and facia, left", "Ch 12, section 20", 268,
        "Passenger's side facia. The left-hand wiper wheelbox is behind it.",
        Mesh::block(v(-832., 880., -470.), v(18., 150., 420.)) + Mesh::block(v(-846., 880., -470.), v(6., 110., 300.))));
    car.add(i, p("dash_casing", "Dash casing", "Ch 10, section 34", 209,
        "Lower trim beneath the steering column. Screws out, then draws downwards.",
        Mesh::side(&[(-800., 790.), (-830., 790.), (-780., 720.), (-740., 735.)], -680., 680.)));
    car.add(i, p("heater_console", "Heater cover and console", "Ch 1, section 5", 21,
        "Between the front seats and the facia. Serrated nut at the back, screws at the front.",
        Mesh::side(&[(-790., 770.), (-850., 760.), (-960., 610.), (-1300., 560.), (-1300., 500.), (-790., 500.)], -105., 105.)));
    let seat = |x: f32| {
        Mesh::side(&[(x, 430.), (x + 10., 530.), (x - 60., 560.), (x - 470., 500.), (x - 470., 420.)], 130., 620.)
            + Mesh::side(&[(x - 400., 520.), (x - 520., 980.), (x - 590., 990.), (x - 520., 480.)], 140., 610.)
    };
    car.pair(i, p("front_seat", "Front seat", "Ch 12, section 1", 257,
        "Leather bucket seat, adjustable for height and reach.", seat(-1210.)));
    car.pair(i, p("seat_runner", "Front seat runner", "Ch 1, section 5", 21,
        "Captive nut at the front and a screw at the rear of each slide. Oil the adjuster every 5,000 miles.",
        Mesh::block(v(-1450., 345., 200.), v(480., 24., 30.)) + Mesh::block(v(-1450., 345., 550.), v(480., 24., 30.))).qty(2));
    car.add(i, p("rear_cushion", "Rear seat cushion", "Ch 12, section 1", 257,
        "Lifts out to give access to the seat pan.",
        Mesh::side(&[(-2060., 440.), (-2050., 560.), (-2120., 590.), (-2540., 560.), (-2540., 520.)], -630., 630.)));
    car.add(i, p("rear_squab", "Rear seat squab", "Ch 12, section 1", 257,
        "Leather backrest with a folding centre armrest.",
        Mesh::side(&[(-2470., 580.), (-2590., 960.), (-2680., 965.), (-2590., 560.)], -620., 620.)));
    car.pair(i, p("front_trim", "Front door trim casing", "Fig 12.7", 261,
        "The window and lock handles come off first: each is held by a retaining pin.",
        Mesh::patch(3, 2, |a, t| { let q = hull(lerp(-770., -1630., a), lerp(1.2, 4.2, t)); v(q.x, q.y, q.z - 62.) })));
    car.pair(i, p("rear_trim", "Rear door trim casing", "Fig 12.7", 261,
        "Fixed the same way as the front casing.",
        Mesh::patch(3, 2, |a, t| { let q = hull(lerp(-1690., -2330., a), lerp(1.8, 4.2, t)); v(q.x, q.y, q.z - 62.) })));
    let winder = |x: f32| {
        Mesh::pipe(&[v(x, 640., 765.), v(x + 70., 700., 765.), v(x - 60., 780., 762.), v(x - 160., 868., 740.)], 9.) + Mesh::block(v(x - 160., 878., 736.), v(260., 20., 14.))
            + Mesh::cyl(v(x, 640., 750.), v(x, 640., 775.), 34.)
    };
    car.pair(i, p("front_winder", "Front window winding mechanism", "Fig 12.13", 263,
        "Four screws hold the regulator and four more its spring. The trim, window frame and glass come out first.", winder(-1180.)));
    car.pair(i, p("rear_winder", "Rear window winding mechanism", "Fig 12.14", 263,
        "Same method as the front.", winder(-1900.)));
    let lock = |x: f32, z: f32| Mesh::block(v(x, 800., z), v(60., 150., 26.));
    car.pair(i, p("front_lock", "Front door lock", "Fig 12.15", 264,
        "Mk 1 lock, held by four cross-headed screws in the door edge. The remote control has three more.", lock(-1600., 765.)));
    car.pair(i, p("rear_lock", "Rear door lock", "Fig 12.15", 264, "Mk 1 lock. A shorter screw goes in the front elongated hole of the remote control.", lock(-2300., 745.)));
    car.add(i, p("mirror", "Interior mirror", "", 0,
        "Mounted at the top centre of the windscreen.", Mesh::block(v(-1090., 1300., 0.), v(14., 50., 190.))).est());
    car.add(i, p("carpets", "Carpets and sound-proofing felt", "Ch 1, section 5", 21,
        "Felt is stuck to the gearbox dome: lift it carefully before removing the dome screws.",
        both(Mesh::patch(4, 3, |a, t| v(lerp(-760., -2040., a), 322., lerp(210., 670., t))))));
}
