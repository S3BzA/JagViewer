//! Geometry primitives. Every shape yields solid triangles (used for picking and for
//! hiding lines behind surfaces) plus the feature lines that make up the wireframe.
//!
//! Units are millimetres. x points forward from the front axle, y up from the ground,
//! z to the car's right-hand side.

use glam::{Mat3, Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub tris: Vec<[Vec3; 3]>,
    pub lines: Vec<[Vec3; 2]>,
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, y, z)
}

/// Any two unit vectors that form a right-handed frame with `axis`.
fn frame(axis: Vec3) -> (Vec3, Vec3) {
    let a = axis.normalize();
    let helper = if a.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let u = helper.cross(a).normalize();
    (u, a.cross(u))
}

impl std::ops::Add for Mesh {
    type Output = Mesh;
    fn add(mut self, o: Mesh) -> Mesh {
        self.tris.extend(o.tris);
        self.lines.extend(o.lines);
        self
    }
}

impl std::iter::Sum for Mesh {
    fn sum<I: Iterator<Item = Mesh>>(iter: I) -> Mesh {
        iter.fold(Mesh::default(), |a, b| a + b)
    }
}

impl Mesh {
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        self.tris.push([a, b, c]);
        self.tris.push([a, c, d]);
    }

    pub fn map(mut self, f: impl Fn(Vec3) -> Vec3) -> Mesh {
        self.tris.iter_mut().flatten().for_each(|p| *p = f(*p));
        self.lines.iter_mut().flatten().for_each(|p| *p = f(*p));
        self
    }

    pub fn shift(self, d: Vec3) -> Mesh {
        self.map(|p| p + d)
    }

    /// Rotate about an axis through `pivot`, in degrees.
    pub fn rot(self, pivot: Vec3, axis: Vec3, deg: f32) -> Mesh {
        let m = Mat3::from_quat(Quat::from_axis_angle(axis.normalize(), deg.to_radians()));
        self.map(|p| pivot + m * (p - pivot))
    }

    /// Reflect to the other side of the car.
    pub fn mirror(self) -> Mesh {
        self.map(|p| v(p.x, p.y, -p.z))
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let pts = self.tris.iter().flatten().chain(self.lines.iter().flatten());
        pts.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        })
    }

    /// Lines only: wire spokes, stitching, slots.
    pub fn strokes(segs: impl IntoIterator<Item = (Vec3, Vec3)>) -> Mesh {
        Mesh { tris: vec![], lines: segs.into_iter().map(|(a, b)| [a, b]).collect() }
    }

    /// Axis-aligned box from its centre and full size.
    pub fn block(c: Vec3, size: Vec3) -> Mesh {
        let h = size * 0.5;
        Self::prism(
            &[v(-h.x, -h.y, 0.), v(h.x, -h.y, 0.), v(h.x, h.y, 0.), v(-h.x, h.y, 0.)]
                .map(|p| c + p - v(0., 0., h.z)),
            v(0., 0., size.z),
        )
    }

    /// A flat polygon pushed along `ext`. Convex or mildly concave outlines.
    pub fn prism(poly: &[Vec3], ext: Vec3) -> Mesh {
        let mut m = Mesh::default();
        let n = poly.len();
        let mid = poly.iter().copied().sum::<Vec3>() / n as f32;
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            m.tris.push([mid, a, b]);
            m.tris.push([mid + ext, b + ext, a + ext]);
            m.quad(a, b, b + ext, a + ext);
            m.lines.extend([[a, b], [a + ext, b + ext], [a, a + ext]]);
        }
        m
    }

    /// Outline in the side view (x, y) spanning z0..z1.
    pub fn side(poly: &[(f32, f32)], z0: f32, z1: f32) -> Mesh {
        let p: Vec<_> = poly.iter().map(|q| v(q.0, q.1, z0)).collect();
        Self::prism(&p, v(0., 0., z1 - z0))
    }

    /// Outline in the front view (z, y) spanning x0..x1.
    pub fn front(poly: &[(f32, f32)], x0: f32, x1: f32) -> Mesh {
        let p: Vec<_> = poly.iter().map(|q| v(x0, q.1, q.0)).collect();
        Self::prism(&p, v(x1 - x0, 0., 0.))
    }

    /// Outline in plan (x, z) spanning y0..y1.
    pub fn plan(poly: &[(f32, f32)], y0: f32, y1: f32) -> Mesh {
        let p: Vec<_> = poly.iter().map(|q| v(q.0, y0, q.1)).collect();
        Self::prism(&p, v(0., y1 - y0, 0.))
    }

    /// Surface of revolution. `profile` is (distance along axis, radius).
    pub fn lathe(origin: Vec3, axis: Vec3, profile: &[(f32, f32)]) -> Mesh {
        let a = axis.normalize();
        let (u, w) = frame(a);
        let rmax = profile.iter().fold(0f32, |m, p| m.max(p.1));
        let n = if rmax < 14. { 8 } else if rmax < 60. { 16 } else if rmax < 160. { 24 } else { 36 };
        let every = n / 4;
        let mut m = Mesh::default();
        let at = |i: usize, (d, r): (f32, f32)| {
            let t = TAU * i as f32 / n as f32;
            origin + a * d + (u * t.cos() + w * t.sin()) * r
        };
        for (k, &p) in profile.iter().enumerate() {
            for i in 0..n {
                if p.1 > 0.5 {
                    m.lines.push([at(i, p), at(i + 1, p)]);
                }
                if let Some(&q) = profile.get(k + 1) {
                    m.quad(at(i, p), at(i + 1, p), at(i + 1, q), at(i, q));
                    if i % every == 0 {
                        m.lines.push([at(i, p), at(i, q)]);
                    }
                }
            }
        }
        // Close the ends so a cylinder is solid to a click.
        for (p, end) in [(profile[0], 0), (profile[profile.len() - 1], 1)] {
            if p.1 > 0.5 {
                let c = origin + a * p.0;
                for i in 0..n {
                    let (b, d) = (at(i, p), at(i + 1, p));
                    m.tris.push(if end == 0 { [c, d, b] } else { [c, b, d] });
                }
            }
        }
        m
    }

    pub fn cyl(a: Vec3, b: Vec3, r: f32) -> Mesh {
        Self::lathe(a, b - a, &[(0., r), ((b - a).length(), r)])
    }

    pub fn cone(a: Vec3, b: Vec3, ra: f32, rb: f32) -> Mesh {
        Self::lathe(a, b - a, &[(0., ra), ((b - a).length(), rb)])
    }

    /// Sphere-like dome or ball.
    pub fn ball(c: Vec3, r: f32) -> Mesh {
        let pr: Vec<_> = (0..=6)
            .map(|i| {
                let t = PI * i as f32 / 6.;
                (-r * t.cos(), r * t.sin())
            })
            .collect();
        Self::lathe(c, Vec3::Y, &pr)
    }

    /// Hollow body of revolution: the profile is closed and the hole stays open to a click.
    pub fn ring(origin: Vec3, axis: Vec3, profile: &[(f32, f32)]) -> Mesh {
        let mut closed = profile.to_vec();
        closed.push(profile[0]);
        let mut m = Self::lathe(origin, axis, &closed);
        // `lathe` ends with two caps, each half as many triangles as one band.
        let bands = profile.len();
        let keep = m.tris.len() * bands / (bands + 1);
        m.tris.truncate(keep);
        m
    }

    /// Flat washer or disc with a hole.
    pub fn annulus(c: Vec3, axis: Vec3, r_in: f32, r_out: f32, t: f32) -> Mesh {
        let h = t * 0.5;
        Self::ring(c, axis, &[(-h, r_in), (-h, r_out), (h, r_out), (h, r_in)])
    }

    /// Torus: tyres, steering wheel rim, seals.
    pub fn torus(c: Vec3, axis: Vec3, big: f32, small: f32) -> Mesh {
        let a = axis.normalize();
        let (u, w) = frame(a);
        let (n, k) = (36, if small > 30. { 12 } else { 6 });
        let at = |i: usize, j: usize| {
            let (t, s) = (TAU * i as f32 / n as f32, TAU * j as f32 / k as f32);
            c + (u * t.cos() + w * t.sin()) * (big + small * s.cos()) + a * small * s.sin()
        };
        let mut m = Mesh::default();
        for i in 0..n {
            for j in 0..k {
                m.quad(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                if k == 6 && j % 3 == 0 || k == 12 && j % 2 == 0 {
                    m.lines.push([at(i, j), at(i + 1, j)]);
                }
                if i % 6 == 0 && k == 12 {
                    m.lines.push([at(i, j), at(i, j + 1)]);
                }
            }
        }
        m
    }

    /// Pipe or hose following `path`, with corners rounded off.
    pub fn pipe(path: &[Vec3], r: f32) -> Mesh {
        let pts = smooth(path);
        let k = if r < 14. { 6 } else { 10 };
        let every = if r < 14. { 3 } else { 5 };
        let mut m = Mesh::default();
        let dir = |i: usize| {
            let (a, b) = (pts[i.saturating_sub(1)], pts[(i + 1).min(pts.len() - 1)]);
            (b - a).normalize_or(Vec3::X)
        };
        // Parallel-transport the frame so the tube never twists.
        let mut u = frame(dir(0)).0;
        let mut rings: Vec<Vec<Vec3>> = vec![];
        for (i, p) in pts.iter().enumerate() {
            let d = dir(i);
            u = (u - d * u.dot(d)).normalize_or(frame(d).0);
            let w = d.cross(u);
            rings.push(
                (0..k)
                    .map(|j| {
                        let t = TAU * j as f32 / k as f32;
                        *p + (u * t.cos() + w * t.sin()) * r
                    })
                    .collect(),
            );
        }
        for i in 0..rings.len() {
            let ends = i == 0 || i == rings.len() - 1;
            for j in 0..k {
                let j2 = (j + 1) % k;
                if ends {
                    m.lines.push([rings[i][j], rings[i][j2]]);
                    m.tris.push([pts[i], rings[i][j], rings[i][j2]]);
                }
                if i + 1 < rings.len() {
                    m.quad(rings[i][j], rings[i][j2], rings[i + 1][j2], rings[i + 1][j]);
                    if j % every == 0 {
                        m.lines.push([rings[i][j], rings[i + 1][j]]);
                    }
                }
            }
        }
        m
    }

    /// Coil spring between two points.
    pub fn coil(a: Vec3, b: Vec3, big: f32, wire: f32, turns: f32) -> Mesh {
        let ax = b - a;
        let (u, w) = frame(ax);
        let n = (turns * 14.) as usize;
        let at = |i: usize, r: f32| {
            let f = i as f32 / n as f32;
            let t = TAU * turns * f;
            a + ax * f + (u * t.cos() + w * t.sin()) * r
        };
        let mut m = Mesh::default();
        for i in 0..n {
            let (o0, o1) = (at(i, big + wire), at(i + 1, big + wire));
            let (i0, i1) = (at(i, big - wire), at(i + 1, big - wire));
            m.quad(o0, o1, i1, i0);
            m.lines.extend([[o0, o1], [i0, i1]]);
        }
        m
    }

    /// Parametric surface over u, v in 0..1; every `nu`+1 by `nv`+1 iso-line is drawn.
    pub fn patch(nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3) -> Mesh {
        let sub = 3; // finer surface than the visible grid keeps curves smooth
        let (mu, mv) = (nu * sub, nv * sub);
        let p: Vec<Vec<Vec3>> = (0..=mu)
            .map(|i| (0..=mv).map(|j| f(i as f32 / mu as f32, j as f32 / mv as f32)).collect())
            .collect();
        let mut m = Mesh::default();
        for i in 0..=mu {
            for j in 0..=mv {
                if i < mu && j < mv {
                    m.quad(p[i][j], p[i + 1][j], p[i + 1][j + 1], p[i][j + 1]);
                }
                if i < mu && j % sub == 0 {
                    m.lines.push([p[i][j], p[i + 1][j]]);
                }
                if j < mv && i % sub == 0 {
                    m.lines.push([p[i][j], p[i][j + 1]]);
                }
            }
        }
        m.lines.retain(|l| l[0].distance_squared(l[1]) > 1e-3);
        m.tris.retain(|t| (t[1] - t[0]).cross(t[2] - t[0]).length_squared() > 1e-3);
        m
    }
}

/// Catmull-Rom through the points, with the end tangents kept straight.
pub fn smooth(path: &[Vec3]) -> Vec<Vec3> {
    if path.len() < 3 {
        return path.to_vec();
    }
    let mut out = vec![path[0]];
    for i in 0..path.len() - 1 {
        let p1 = path[i];
        let p2 = path[i + 1];
        let p0 = if i == 0 { p1 } else { path[i - 1] };
        let p3 = *path.get(i + 2).unwrap_or(&p2);
        // Tangents limited by the segment length stop long pipes overshooting short bends.
        let len = p1.distance(p2);
        let t1 = (p2 - p0).normalize_or(Vec3::ZERO) * len.min(p0.distance(p1).max(len * 0.35)) * 0.8;
        let t2 = (p3 - p1).normalize_or(Vec3::ZERO) * len.min(p2.distance(p3).max(len * 0.35)) * 0.8;
        for k in 1..=5 {
            let t = k as f32 / 5.;
            let (t_2, t_3) = (t * t, t * t * t);
            out.push(
                p1 * (2. * t_3 - 3. * t_2 + 1.)
                    + t1 * (t_3 - 2. * t_2 + t)
                    + p2 * (3. * t_2 - 2. * t_3)
                    + t2 * (t_3 - t_2),
            );
        }
    }
    out
}

/// Smooth interpolation of a table of (x, values) at `x`. The table may run in either direction.
pub fn table<const N: usize>(rows: &[(f32, [(f32, f32); N])], x: f32) -> [(f32, f32); N] {
    let sign = if rows[0].0 > rows[rows.len() - 1].0 { -1. } else { 1. };
    let key = |i: usize| rows[i].0 * sign;
    let xs = (x * sign).clamp(key(0), key(rows.len() - 1));
    let i = (0..rows.len() - 1).rfind(|&i| key(i) <= xs).unwrap_or(0);
    let h = key(i + 1) - key(i);
    let t = (xs - key(i)) / h;
    std::array::from_fn(|c| {
        let ev = |g: fn(&(f32, f32)) -> f32| {
            let y = |k: usize| g(&rows[k].1[c]);
            let slope = |k: usize| {
                let (a, b) = (k.saturating_sub(1), (k + 1).min(rows.len() - 1));
                (y(b) - y(a)) / (key(b) - key(a))
            };
            let (t2, t3) = (t * t, t * t * t);
            y(i) * (2. * t3 - 3. * t2 + 1.)
                + slope(i) * h * (t3 - 2. * t2 + t)
                + y(i + 1) * (3. * t2 - 2. * t3)
                + slope(i + 1) * h * (t3 - t2)
        };
        (ev(|p| p.0), ev(|p| p.1))
    })
}

/// Ray against triangle, returning the distance along the ray. Hits either face.
pub fn ray_tri(o: Vec3, d: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = (o - t[0]) / det;
    let u = s.dot(p);
    let q = s.cross(e1);
    let w = d.dot(q);
    let dist = e2.dot(q);
    (u >= 0. && w >= 0. && u + w <= 1. && dist > 0.).then_some(dist)
}

/// Slab test, for skipping parts the ray cannot touch.
pub fn ray_box(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let inv = d.recip();
    let (a, b) = ((lo - o) * inv, (hi - o) * inv);
    let near = a.min(b).max_element();
    let far = a.max(b).min_element();
    far >= near.max(0.)
}
