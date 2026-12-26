//! OpenGL drawing of the car. Geometry is uploaded once; what each part and wire looks like
//! lives in a small texture that is rewritten whenever the selection or colours change.

use crate::model::Car;
use eframe::glow::{self, HasContext};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};

/// How one part or wire should look this frame.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub line: [f32; 4],
    pub width: f32,
    /// Draw again over everything else, so it shows through whatever is in front.
    pub on_top: bool,
    /// Solid fill used only in the on-top pass.
    pub glow: f32,
    pub fill: [f32; 3],
    pub visible: bool,
    /// Second colour of a wire, drawn as dashes.
    pub tracer: Option<[f32; 3]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Display {
    SeeThrough,
    Outline,
    Solid,
}

pub struct Frame {
    pub mvp: Mat4,
    pub eye: Vec3,
    pub display: Display,
    pub background: [f32; 3],
    /// Colour that solid surfaces fall away to, and how strongly their own colour shows.
    pub shade: [f32; 3],
    pub gain: f32,
    /// Edging that keeps wires apart from what is behind them.
    pub halo: [f32; 3],
    pub pixels_per_point: f32,
}

pub struct Renderer {
    lines: glow::Program,
    fills: glow::Program,
    line_vao: glow::VertexArray,
    line_buffer: glow::Buffer,
    fill_vao: glow::VertexArray,
    looks: glow::Texture,
    part_lines: i32,
    all_lines: i32,
    fill_verts: i32,
    count: i32,
}

const LINE_VS: &str = r#"#version 330 core
layout(location=0) in vec3 a; layout(location=1) in vec3 b; layout(location=2) in vec2 id_s;
uniform mat4 mvp; uniform vec2 screen; uniform sampler2D looks; uniform float ppp; uniform int top; uniform float halo; uniform vec3 eye; uniform float fade;
out vec4 colour; out vec4 tracer; out float across; out float half_w; out float along;
void main() {
    int id = int(id_s.x);
    vec4 c = texelFetch(looks, ivec2(id, 0), 0);
    vec4 k = texelFetch(looks, ivec2(id, 1), 0);
    tracer = texelFetch(looks, ivec2(id, 2), 0);
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    colour = c; across = 0.0; half_w = 1.0; along = 0.0;
    if (k.w < 0.5 || (top == 1 && k.y < 0.5)) return;
    vec4 p = mvp * vec4(a, 1.0), q = mvp * vec4(b, 1.0);
    float near = 20.0;
    if (p.w < near && q.w < near) return;
    if (p.w < near) p = mix(p, q, (near - p.w) / (q.w - p.w));
    if (q.w < near) q = mix(q, p, (near - q.w) / (p.w - q.w));
    vec2 sp = p.xy / p.w * screen * 0.5, sq = q.xy / q.w * screen * 0.5;
    vec2 d = sq - sp; float len = length(d);
    d = len > 0.001 ? d / len : vec2(1.0, 0.0);
    vec2 n = vec2(-d.y, d.x);
    half_w = (k.x * 0.5 + halo) * ppp;
    float reach = half_w + 1.0;
    int v = gl_VertexID;
    float side = (v == 0 || v == 2 || v == 3) ? -1.0 : 1.0;
    bool far_end = (v == 2 || v == 3 || v == 5);
    vec4 e = far_end ? q : p;
    vec2 off = n * side * reach + d * (far_end ? half_w : -half_w) * 0.5;
    across = side * reach;
    along = id_s.y + (far_end ? distance(a, b) : 0.0);
    e.xy += off / screen * 2.0 * e.w;
    gl_Position = e;
    if (top == 0 && fade > 0.0) {
        // Things further away sit back a little, which keeps a see-through car readable.
        float t = clamp((distance(eye, (a + b) * 0.5) - (fade - 2300.0)) / 4600.0, 0.0, 1.0);
        colour.a *= mix(1.0, 0.42, t);
    }
}"#;

const LINE_FS: &str = r#"#version 330 core
in vec4 colour; in vec4 tracer; in float across; in float half_w; in float along;
uniform float halo; uniform vec3 halo_colour;
out vec4 frag;
void main() {
    float edge = 1.0 - smoothstep(half_w - 0.6, half_w + 0.6, abs(across));
    vec3 c = colour.rgb;
    if (tracer.a > 0.5 && mod(along, 90.0) < 38.0) c = tracer.rgb;
    if (halo > 0.0) c = halo_colour;
    float alpha = colour.a * edge;
    if (alpha < 0.004) discard;
    frag = vec4(c * alpha, alpha);
}"#;

const FILL_VS: &str = r#"#version 330 core
layout(location=0) in vec3 pos; layout(location=1) in float id;
uniform mat4 mvp; uniform sampler2D looks; uniform int top;
out vec3 world; flat out vec4 fill;
void main() {
    int i = int(id);
    vec4 k = texelFetch(looks, ivec2(i, 1), 0);
    vec4 f = texelFetch(looks, ivec2(i, 3), 0);
    world = pos; fill = vec4(f.rgb, k.z);
    bool show = k.w > 0.5 && (top == 0 || k.y > 0.5);
    gl_Position = show ? mvp * vec4(pos, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}"#;

const FILL_FS: &str = r#"#version 330 core
in vec3 world; flat in vec4 fill;
uniform int top; uniform int solid; uniform vec3 eye; uniform vec3 background; uniform vec3 shade; uniform float gain;
out vec4 frag;
void main() {
    vec3 n = normalize(cross(dFdx(world), dFdy(world)));
    vec3 l = normalize(eye - world);
    float d = abs(dot(n, l));
    if (top == 1) { float a = fill.a * (0.55 + 0.45 * (1.0 - d)); frag = vec4(fill.rgb * a, a); return; }
    if (solid == 0) { frag = vec4(background, 1.0); return; }
    float light = 0.22 + 0.5 * d + 0.28 * abs(n.y);
    frag = vec4(mix(shade, fill.rgb, 0.12 + gain * light), 1.0);
}"#;

fn bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and any byte pattern is a valid u8.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

impl Renderer {
    pub fn new(gl: &glow::Context, car: &Car) -> Result<Renderer, String> {
        let mut lines: Vec<f32> = vec![];
        let mut fills: Vec<f32> = vec![];
        for (i, part) in car.parts.iter().enumerate() {
            for [a, b] in &part.mesh.lines {
                lines.extend([a.x, a.y, a.z, b.x, b.y, b.z, i as f32, 0.]);
            }
            for q in part.mesh.tris.iter().flatten() {
                fills.extend([q.x, q.y, q.z, i as f32]);
            }
        }
        let part_lines = (lines.len() / 8) as i32;
        for (i, wire) in car.wires.iter().enumerate() {
            let mut s = 0.;
            for w in wire.path.windows(2) {
                lines.extend([w[0].x, w[0].y, w[0].z, w[1].x, w[1].y, w[1].z, (car.parts.len() + i) as f32, s]);
                s += w[0].distance(w[1]);
            }
        }
        let count = (car.parts.len() + car.wires.len()) as i32;
        // SAFETY: plain GL calls on the context eframe made current for this thread.
        unsafe {
            let attrib = |i: u32, n: i32, stride: i32, at: i32, div: u32| {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, stride * 4, at * 4);
                gl.vertex_attrib_divisor(i, div);
            };
            let line_vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(line_vao));
            let line_buffer = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(line_buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&lines), glow::STATIC_DRAW);
            attrib(0, 3, 8, 0, 1);
            attrib(1, 3, 8, 3, 1);
            attrib(2, 2, 8, 6, 1);
            let fill_vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(fill_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(gl.create_buffer()?));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&fills), glow::STATIC_DRAW);
            attrib(0, 3, 4, 0, 0);
            attrib(1, 1, 4, 3, 0);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            let looks = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(looks));
            for (k, val) in [
                (glow::TEXTURE_MIN_FILTER, glow::NEAREST),
                (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, val as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            Ok(Renderer {
                lines: program(gl, LINE_VS, LINE_FS)?,
                fills: program(gl, FILL_VS, FILL_FS)?,
                line_vao,
                line_buffer,
                fill_vao,
                looks,
                part_lines,
                all_lines: (lines.len() / 8) as i32,
                fill_verts: (fills.len() / 4) as i32,
                count,
            })
        }
    }

    /// Upload the look of every part, followed by every wire.
    pub fn set_looks(&self, gl: &glow::Context, looks: &[Look]) {
        assert_eq!(looks.len() as i32, self.count);
        let mut t: Vec<f32> = Vec::with_capacity(looks.len() * 16);
        looks.iter().for_each(|l| t.extend(l.line));
        looks.iter().for_each(|l| t.extend([l.width, l.on_top as u8 as f32, l.glow, l.visible as u8 as f32]));
        looks.iter().for_each(|l| { let c = l.tracer.unwrap_or_default(); t.extend([c[0], c[1], c[2], l.tracer.is_some() as u8 as f32]) });
        looks.iter().for_each(|l| t.extend([l.fill[0], l.fill[1], l.fill[2], 1.]));
        // SAFETY: the slice holds exactly count x 4 RGBA texels.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.looks));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA32F as i32, self.count, 4, 0, glow::RGBA, glow::FLOAT,
                glow::PixelUnpackData::Slice(Some(bytes(&t))));
        }
    }

    pub fn paint(&self, gl: &glow::Context, size: [f32; 2], f: &Frame) {
        let see_through = f.display == Display::SeeThrough;
        // SAFETY: plain GL calls; egui_glow resets the state it relies on after a callback.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.looks));
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.depth_func(glow::LEQUAL);
            gl.clear_depth_f32(1.);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);

            gl.use_program(Some(self.fills));
            let at = |p, n: &str| gl.get_uniform_location(p, n);
            let p = self.fills;
            gl.uniform_matrix_4_f32_slice(at(p, "mvp").as_ref(), false, &f.mvp.to_cols_array());
            gl.uniform_1_i32(at(p, "looks").as_ref(), 0);
            gl.uniform_1_i32(at(p, "solid").as_ref(), (f.display == Display::Solid) as i32);
            gl.uniform_3_f32_slice(at(p, "eye").as_ref(), &f.eye.to_array());
            gl.uniform_3_f32_slice(at(p, "background").as_ref(), &f.background);
            gl.uniform_3_f32_slice(at(p, "shade").as_ref(), &f.shade);
            gl.uniform_1_f32(at(p, "gain").as_ref(), f.gain);
            let p = self.lines;
            gl.use_program(Some(p));
            gl.uniform_matrix_4_f32_slice(at(p, "mvp").as_ref(), false, &f.mvp.to_cols_array());
            gl.uniform_1_i32(at(p, "looks").as_ref(), 0);
            gl.uniform_2_f32_slice(at(p, "screen").as_ref(), &size);
            gl.uniform_1_f32(at(p, "ppp").as_ref(), f.pixels_per_point);
            gl.uniform_3_f32_slice(at(p, "eye").as_ref(), &f.eye.to_array());
            gl.uniform_1_f32(at(p, "fade").as_ref(), if see_through { f.eye.distance(Vec3::new(-1450., 600., 0.)) } else { 0. });

            let fills = |top: i32| {
                gl.use_program(Some(self.fills));
                gl.uniform_1_i32(at(self.fills, "top").as_ref(), top);
                gl.bind_vertex_array(Some(self.fill_vao));
                gl.draw_arrays(glow::TRIANGLES, 0, self.fill_verts);
            };
            let lines = |top: i32, halo: f32, from: i32, to: i32| {
                gl.use_program(Some(self.lines));
                gl.uniform_1_i32(at(self.lines, "top").as_ref(), top);
                gl.uniform_1_f32(at(self.lines, "halo").as_ref(), halo);
                gl.uniform_3_f32_slice(at(self.lines, "halo_colour").as_ref(), &f.halo);
                gl.bind_vertex_array(Some(self.line_vao));
                // Instance ranges start at `from` by moving the attribute pointers.
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.line_buffer));
                for (i, n, o) in [(0, 3, 0), (1, 3, 3), (2, 2, 6)] {
                    gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, 32, from * 32 + o * 4);
                }
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, to - from);
            };

            if see_through {
                gl.disable(glow::DEPTH_TEST);
            } else {
                gl.enable(glow::POLYGON_OFFSET_FILL);
                gl.polygon_offset(1.5, 2.);
                fills(0);
                gl.disable(glow::POLYGON_OFFSET_FILL);
            }
            gl.depth_mask(false);
            lines(0, 0., 0, self.part_lines);
            // Whatever is selected, and its connections, over the top of everything.
            gl.disable(glow::DEPTH_TEST);
            fills(1);
            lines(1, 0., 0, self.part_lines);
            // Wires always show over the body, with a pale edge so black ones can be seen.
            lines(0, 0.9, self.part_lines, self.all_lines);
            lines(0, 0., self.part_lines, self.all_lines);

            gl.depth_mask(true);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
        }
    }
}

unsafe fn program(gl: &glow::Context, vs: &str, fs: &str) -> Result<glow::Program, String> {
    unsafe {
        let p = gl.create_program()?;
        for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let s = gl.create_shader(kind)?;
            gl.shader_source(s, src);
            gl.compile_shader(s);
            if !gl.get_shader_compile_status(s) {
                return Err(gl.get_shader_info_log(s));
            }
            gl.attach_shader(p, s);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            return Err(gl.get_program_info_log(p));
        }
        Ok(p)
    }
}
