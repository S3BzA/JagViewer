//! Orbiting camera and picking.

use crate::mesh::{ray_box, ray_tri};
use crate::model::Car;
use glam::{Mat4, Vec2, Vec3, Vec4, vec2, vec3};

const FOV: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
}

/// Name, compass angle and height angle in degrees. Angle 0 looks at the front of the car.
pub const VIEWS: &[(&str, f32, f32)] = &[
    ("Three-quarter", 40., 20.),
    ("Front", 0., 4.),
    ("Rear", 180., 4.),
    ("Left", -90., 4.),
    ("Right", 90., 4.),
    ("Top", 90., 89.4),
    ("Underneath", 90., -89.4),
];

impl Camera {
    /// Look at a set of points from an angle, just far enough back to see all of them.
    pub fn framing(target: Vec3, points: impl Iterator<Item = Vec3>, yaw: f32, pitch: f32, aspect: f32) -> Camera {
        let mut cam = Camera { target, yaw, pitch, dist: 1. };
        let (right, up, back) = cam.axes();
        let (tv, th) = ((FOV * 0.5).tan() * 0.8, (FOV * 0.5).tan() * aspect.max(0.2) * 0.92);
        for q in points {
            let r = q - target;
            let z = r.dot(back);
            cam.dist = cam.dist.max(r.dot(right).abs() / th + z).max(r.dot(up).abs() / tv + z);
        }
        cam
    }

    /// Unit vectors to the right of the screen, up the screen, and towards the viewer.
    fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let back = vec3(cp * cy, sp, cp * sy);
        let right = vec3(sy, 0., -cy);
        (right, back.cross(right), back)
    }

    pub fn eye(&self) -> Vec3 {
        self.target + self.axes().2 * self.dist
    }

    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let near = (self.dist * 0.02).clamp(5., 60.);
        glam::camera::rh::proj::opengl::perspective(FOV, aspect, near, self.dist + 9000.)
            * glam::camera::rh::view::look_at_mat4(self.eye(), self.target, self.axes().1)
    }

    pub fn orbit(&mut self, d: Vec2) {
        self.yaw += d.x * 0.006;
        self.pitch = (self.pitch + d.y * 0.006).clamp(-1.56, 1.56);
    }

    /// Slide sideways by a drag measured in fractions of the view height.
    pub fn pan(&mut self, d: Vec2) {
        let (right, up, _) = self.axes();
        let k = 2. * self.dist * (FOV * 0.5).tan();
        self.target += (up * d.y - right * d.x) * k;
        self.target = self.target.clamp(vec3(-4500., -800., -1800.), vec3(1600., 2200., 1800.));
    }

    pub fn zoom(&mut self, factor: f32) {
        self.dist = (self.dist * factor).clamp(180., 24000.);
    }

    /// Move part of the way to another view. Returns true while still moving.
    pub fn ease(&mut self, to: &Camera, k: f32) -> bool {
        let turn = (to.yaw - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let left = turn.abs() + (to.pitch - self.pitch).abs() + (self.target.distance(to.target) + (to.dist - self.dist).abs()) / to.dist;
        if left < 0.002 {
            *self = *to;
            return false;
        }
        self.yaw += turn * k;
        self.pitch += (to.pitch - self.pitch) * k;
        self.dist += (to.dist - self.dist) * k;
        self.target += (to.target - self.target) * k;
        true
    }

    /// Ray through a point given in -1..1 screen coordinates.
    pub fn ray(&self, at: Vec2, aspect: f32) -> (Vec3, Vec3) {
        let (right, up, back) = self.axes();
        let t = (FOV * 0.5).tan();
        (self.eye(), (right * at.x * t * aspect + up * at.y * t - back).normalize())
    }
}

/// The eight corners of a box.
pub fn corners(lo: Vec3, hi: Vec3) -> impl Iterator<Item = Vec3> {
    (0..8).map(move |i| {
        let pick = |b: i32, l: f32, h: f32| if i & b == 0 { l } else { h };
        vec3(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z))
    })
}

/// Every visible part under the cursor, nearest first.
pub fn parts_under(car: &Car, o: Vec3, d: Vec3, visible: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut hits: Vec<(f32, usize)> = car
        .parts
        .iter()
        .enumerate()
        .filter(|(i, p)| visible(*i) && ray_box(o, d, p.lo, p.hi))
        .filter_map(|(i, p)| p.mesh.tris.iter().filter_map(|t| ray_tri(o, d, t)).min_by(f32::total_cmp).map(|t| (t, i)))
        .collect();
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    hits.into_iter().map(|h| h.1).collect()
}

/// The wire passing within `reach` pixels of the cursor, if any.
pub fn wire_under(car: &Car, mvp: Mat4, size: Vec2, at: Vec2, reach: f32, visible: impl Fn(usize) -> bool) -> Option<usize> {
    let project = |p: Vec3| -> Option<Vec2> {
        let c: Vec4 = mvp * p.extend(1.);
        (c.w > 1.).then(|| vec2((c.x / c.w * 0.5 + 0.5) * size.x, (0.5 - c.y / c.w * 0.5) * size.y))
    };
    let mut best = (reach, None);
    for (i, w) in car.wires.iter().enumerate().filter(|(i, _)| visible(*i)) {
        for s in w.path.windows(2) {
            let (Some(a), Some(b)) = (project(s[0]), project(s[1])) else { continue };
            let ab = b - a;
            let t = ((at - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0., 1.);
            let dist = at.distance(a + ab * t);
            if dist < best.0 {
                best = (dist, Some(i));
            }
        }
    }
    best.1
}
