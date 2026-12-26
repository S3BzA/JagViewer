//! Sculpting for shapes that are not made of flat sheets and round bars. A form is described
//! by how far any point is from its surface, so limbs can be melted into a body, and is then
//! skinned with triangles.

use crate::mesh::Mesh;
use glam::{Vec3, vec3};

/// Distance to a tapering limb from `a` to `b`. `wide` stretches it sideways, across the car.
pub fn limb(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32, wide: f32) -> f32 {
    let flat = |q: Vec3| vec3(q.x, q.y, q.z / wide);
    let (p, a, b) = (flat(p), flat(a), flat(b));
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0., 1.);
    ((p - a - ab * t).length() - (ra + (rb - ra) * t)) * wide.min(1.)
}

/// Join two forms, filling the corner between them over a distance `k`.
pub fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}

/// Cut `b` out of `a`, rounding the edge over a distance `k`.
pub fn carve(a: f32, b: f32, k: f32) -> f32 {
    -melt(-a, b, k)
}

/// Triangles over the surface where `f` is zero, inside the box `lo` to `hi`.
pub fn skin(f: impl Fn(Vec3) -> f32, lo: Vec3, hi: Vec3, step: f32) -> Vec<[Vec3; 3]> {
    const BLOCK: usize = 6;
    let n = ((hi - lo) / step).ceil().as_uvec3() + 1;
    let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
    let at = |i: usize, j: usize, k: usize| lo + vec3(i as f32, j as f32, k as f32) * step;
    let id = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    // Most of the box is nowhere near the surface, so look in coarse blocks first.
    let mut d = vec![f32::NAN; nx * ny * nz];
    let reach = BLOCK as f32 * step * 0.87 * 1.35;
    for bi in (0..nx).step_by(BLOCK) {
        for bj in (0..ny).step_by(BLOCK) {
            for bk in (0..nz).step_by(BLOCK) {
                let mid = f(at(bi, bj, bk) + Vec3::splat(BLOCK as f32 * step * 0.5));
                for i in bi..(bi + BLOCK).min(nx) {
                    for j in bj..(bj + BLOCK).min(ny) {
                        for k in bk..(bk + BLOCK).min(nz) {
                            d[id(i, j, k)] = if mid.abs() > reach { mid } else { f(at(i, j, k)) };
                        }
                    }
                }
            }
        }
    }
    // One vertex in every cell the surface passes through, pulled on to the surface.
    let slope = |p: Vec3| {
        let (e, here) = (0.1, f(p));
        (here, (vec3(f(p + Vec3::X * e), f(p + Vec3::Y * e), f(p + Vec3::Z * e)) - here) / e)
    };
    let mut vertex = vec![Vec3::NAN; nx * ny * nz];
    for i in 0..nx - 1 {
        for j in 0..ny - 1 {
            for k in 0..nz - 1 {
                let corner = |c: usize| (i + (c & 1), j + (c >> 1 & 1), k + (c >> 2 & 1));
                let val = |c: usize| { let (x, y, z) = corner(c); d[id(x, y, z)] };
                let inside = (0..8).filter(|&c| val(c) < 0.).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut m) = (Vec3::ZERO, 0.);
                for a in 0..8 {
                    for bit in [1, 2, 4] {
                        let b = a | bit;
                        if b != a && (val(a) < 0.) != (val(b) < 0.) {
                            let (pa, pb) = (corner(a), corner(b));
                            sum += at(pa.0, pa.1, pa.2).lerp(at(pb.0, pb.1, pb.2), val(a) / (val(a) - val(b)));
                            m += 1.;
                        }
                    }
                }
                let mut p = sum / m;
                let home = p;
                let (off, g) = slope(p);
                p -= g * (off / g.length_squared().max(0.05));
                vertex[id(i, j, k)] = home + (p - home).clamp_length_max(step * 0.6);
            }
        }
    }
    let mut tris = vec![];
    for i in 1..nx - 1 {
        for j in 1..ny - 1 {
            for k in 1..nz - 1 {
                let here = d[id(i, j, k)] < 0.;
                let mut face = |other: f32, q: [usize; 4]| {
                    if here != (other < 0.) {
                        let [a, b, c, e] = q.map(|q| vertex[q]);
                        // Split along the shorter diagonal, and face outwards.
                        let t = if a.distance_squared(c) < b.distance_squared(e) { [[a, b, c], [a, c, e]] } else { [[b, c, e], [b, e, a]] };
                        tris.extend(if here { t } else { t.map(|t| [t[0], t[2], t[1]]) });
                    }
                };
                face(d[id(i + 1, j, k)], [id(i, j - 1, k - 1), id(i, j, k - 1), id(i, j, k), id(i, j - 1, k)]);
                face(d[id(i, j + 1, k)], [id(i - 1, j, k - 1), id(i - 1, j, k), id(i, j, k), id(i, j, k - 1)]);
                face(d[id(i, j, k + 1)], [id(i - 1, j - 1, k), id(i, j - 1, k), id(i, j, k), id(i - 1, j, k)]);
            }
        }
    }
    tris.retain(|t| t.iter().all(|p| p.is_finite()));
    tris
}

/// Lines where the surface is cut by the planes `p . normal = level`.
pub fn cuts(tris: &[[Vec3; 3]], normal: Vec3, levels: &[f32]) -> Vec<[Vec3; 2]> {
    let mut out = vec![];
    for t in tris {
        let h = t.map(|p| p.dot(normal));
        let (lo, hi) = (h[0].min(h[1]).min(h[2]), h[0].max(h[1]).max(h[2]));
        for &l in levels.iter().filter(|&&l| l > lo && l <= hi) {
            let mut ends = (0..3).filter(|&i| (h[i] < l) != (h[(i + 1) % 3] < l)).map(|i| {
                let j = (i + 1) % 3;
                t[i].lerp(t[j], (l - h[i]) / (h[j] - h[i]))
            });
            if let (Some(a), Some(b)) = (ends.next(), ends.next()) {
                out.push([a, b]);
            }
        }
    }
    out
}

pub fn mesh(tris: Vec<[Vec3; 3]>, lines: Vec<[Vec3; 2]>) -> Mesh {
    Mesh { tris, lines }
}
