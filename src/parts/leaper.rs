//! The leaping jaguar on the bonnet, sculpted for this program from photographs of the 1955
//! pattern: head low and snarling, forepaws tucked under the chest, hind legs and tail
//! streaming behind. About 198 mm from nose to tail.
//!
//! Millimetres. x runs forward from the hind paws, y up from the bonnet, z to the side. Only
//! one side is described; the other is its reflection.

use crate::mesh::{Mesh, v};
use crate::sculpt::{carve, cuts, limb, melt, mesh, skin};
use glam::{Vec3, vec3};

/// Points along a limb, each with its thickness.
fn chain(p: Vec3, pts: &[(f32, f32, f32, f32)], wide: f32, k: f32) -> f32 {
    let at = |q: &(f32, f32, f32, f32)| v(q.0, q.1, q.2);
    pts.windows(2).map(|w| limb(p, at(&w[0]), at(&w[1]), w[0].3, w[1].3, wide)).reduce(|a, b| melt(a, b, k)).expect("two points or more")
}

fn head(p: Vec3) -> f32 {
    let blob = |x: f32, y: f32, z: f32, r: f32| p.distance(v(x, y, z)) - r;
    let skull = chain(p, &[(158., 64.5, 0., 12.6), (171., 65., 0., 10.8)], 0.95, 2.);
    // A long flat nose ending in a deep, square muzzle.
    let bridge = chain(p, &[(171., 66., 0., 7.8), (188., 61.5, 0., 5.2)], 0.95, 2.);
    let pads = limb(p, v(181., 58.8, 4.2), v(188.5, 58., 3.6), 5., 4.7, 1.);
    let cheek = limb(p, v(163., 56., 8.), v(173., 56.5, 6.8), 7.4, 5.2, 0.9);
    let mut d = melt(melt(skull, bridge, 4.), melt(cheek, pads, 3.), 3.);
    // Brow, over a sunken eye.
    d = melt(d, limb(p, v(180.5, 69., 4.6), v(170., 72.6, 8.2), 2.4, 2.8, 1.), 2.);
    d = carve(d, limb(p, v(181., 65.4, 8.), v(176., 65.4, 9.6), 2.4, 2.6, 1.), 1.2);
    d = d.min(blob(177.8, 65.6, 6.4, 2.3));
    // Open mouth, with the jaw dropped.
    let jaw = chain(p, &[(160., 51., 0., 7.), (172., 44.5, 0., 5.6), (182.5, 41.5, 0., 4.3)], 1.12, 2.);
    d = melt(d, jaw, 3.);
    d = carve(d, limb(p, v(172.5, 51., 0.), v(196., 48.8, 0.), 2., 5.2, 2.6), 1.2);
    d = melt(d, limb(p, v(170., 47.6, 0.), v(181., 46.6, 0.), 2.4, 1.8, 1.5), 1.);
    d = melt(d, limb(p, v(192., 61.6, 1.5), v(192.4, 60.4, 0.), 2.1, 2.1, 1.), 1.);
    let fangs = limb(p, v(189., 55.5, 4.2), v(188.2, 48.6, 4.), 2., 0.9, 1.).min(limb(p, v(183.6, 43.5, 3.6), v(184.8, 49.4, 3.4), 1.8, 0.8, 1.));
    d = melt(d, fangs, 0.8);
    // Ears laid flat.
    melt(d, limb(p, v(160.5, 73., 8.4), v(152., 73.8, 10.6), 3.4, 1.6, 0.8), 1.5)
}

fn body(p: Vec3) -> f32 {
    let mut d = chain(p, &[(46., 28., 0., 8.), (60., 33.5, 0., 11.), (80., 40.5, 0., 12.6), (102., 47.5, 0., 14.6), (122., 52.5, 0., 16.6), (138., 56.5, 0., 16.8), (150., 60., 0., 14.8), (162., 63., 0., 12.4)], 0.78, 1.5);
    // Shoulder, then the foreleg folded back at the elbow and forward to a hanging paw.
    d = melt(d, limb(p, v(140., 62., 7.5), v(127., 45., 11.2), 9., 9.2, 1.), 2.2);
    let foreleg = chain(p, &[(127., 45., 11.8, 8.8), (113.5, 33., 13.2, 6.6), (128., 30.5, 13.4, 6.2), (144., 30., 13., 4.5)], 1., 2.5);
    d = melt(d, foreleg, 2.);
    let toe = |x: f32, y: f32, z: f32| limb(p, v(x - 2., y + 5., z), v(x, y, z), 2.4, 2.7, 1.);
    let paw = chain(p, &[(144., 30., 13., 4.7), (150.5, 22.5, 12.8, 5.4)], 1.1, 2.);
    d = melt(d, melt(paw, toe(152.8, 17.6, 9.).min(toe(153.6, 16.6, 12.8)).min(toe(152.8, 17.6, 16.6)), 1.), 1.5);
    // Thigh, and the hind leg stretched out behind.
    d = melt(d, limb(p, v(65., 33., 7.5), v(49., 21., 10.4), 11.6, 8.4, 1.), 2.2);
    let hind = chain(p, &[(49., 20.5, 10.4, 7.8), (26., 15.5, 10.6, 4.1), (11., 7., 10.4, 3.4)], 1., 2.);
    let toe = |z: f32| limb(p, v(8., 5.4, z), v(1.8, 4.6, z), 2.6, 2.4, 1.);
    let sole = limb(p, v(12., 6.4, 10.4), v(5., 5.2, 10.4), 3.6, 3.9, 1.15);
    d = melt(d, melt(hind, melt(sole, toe(7.4).min(toe(10.4)).min(toe(13.4)), 1.), 2.), 3.);
    // Tail between the legs, with its tip turned up.
    let tail = chain(p, &[(52., 34., 0., 5.), (34., 26.5, 0., 3.6), (17., 20., 0., 3.1), (5., 18.5, 0., 2.9), (-2., 22., 0., 2.8), (-3.5, 28.5, 0., 2.7)], 1., 3.);
    d = melt(d, tail, 3.);
    // The head is out of reach from further back.
    if p.x > 135. { melt(d, head(p), 2.5) } else { d }
}

/// The foot it stands on: a short neck under the belly and a boat-shaped base.
fn foot(p: Vec3) -> f32 {
    let q = v((p.x - 72.) / 27., p.y / 8.5, p.z / 9.5);
    let base = (q.length() - 1.) * 8.;
    melt(base, limb(p, v(78., 30., 0.), v(72., 4., 0.), 7.5, 6.5, 0.7), 6.)
}

/// The mascot standing at `at`, on a surface that climbs towards the rear by `slope` degrees.
pub fn leaper(at: Vec3, slope: f32) -> Mesh {
    let whole = |p: Vec3| {
        let p = vec3(p.x, p.y, p.z.abs());
        melt(body(p), foot(p), 3.).max(-1. - p.y)
    };
    let tris = skin(whole, v(-9., -4., -26.), v(200., 84., 26.), 1.);
    // Slices across the body, closer together over the head, then along it.
    let (s, c) = 19f32.to_radians().sin_cos();
    let along = v(c, s, 0.);
    let every = |a: f32, b: f32, step: f32| (0..=((b - a) / step) as i32).map(|i| a + step * i as f32 + 0.013).collect::<Vec<_>>();
    let mut lines = cuts(&tris, along, &every(-4., 164., 7.));
    lines.extend(cuts(&tris, along, &every(168., 206., 3.5)));
    lines.extend(cuts(&tris, Vec3::Z, &[-10.01, -5.01, 0.01, 5.01, 10.01]));
    mesh(tris, lines).shift(v(-72., 0., 0.)).rot(Vec3::ZERO, Vec3::Z, -slope).shift(at)
}
