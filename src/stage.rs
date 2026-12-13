//! One interleaved stream of lit geometry per frame, with a separate additive
//! tail. Rotating the streams lets the next frame start while the GPU is busy.
use glam::{vec3, Mat4, Quat, Vec3};
use raylib_sys as r;
use std::f32::consts::{PI, TAU};
use std::ffi::CString;

pub fn rgb(c: u32) -> r::Color {
    r::Color {
        r: (c >> 16) as u8,
        g: (c >> 8) as u8,
        b: c as u8,
        a: 255,
    }
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = |k: u32| {
        let x = ((a >> k) & 255) as f32;
        let y = ((b >> k) & 255) as f32;
        (x + (y - x) * t.clamp(0., 1.) + 0.5) as u32
    };
    f(16) << 16 | f(8) << 8 | f(0)
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
    pos: [f32; 3],
    n: [f32; 3],
    col: [u8; 4],
}
#[inline]
fn vx(p: Vec3, n: Vec3, c: u32) -> Vertex {
    Vertex {
        pos: p.to_array(),
        n: n.to_array(),
        col: [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255],
    }
}

#[derive(Default, Copy, Clone)]
struct Stream {
    vao: u32,
    vbo: u32,
    cap: usize,
}
impl Stream {
    unsafe fn bind(&mut self, v: &[Vertex]) {
        let size = std::mem::size_of_val(v);
        if self.vao == 0 {
            self.vao = r::rlLoadVertexArray();
        }
        if self.vao != 0 {
            r::rlEnableVertexArray(self.vao);
        }
        if self.cap < size {
            if self.vbo != 0 {
                r::rlUnloadVertexBuffer(self.vbo);
            }
            self.cap = size.next_power_of_two();
            self.vbo = r::rlLoadVertexBuffer(std::ptr::null(), self.cap as i32, true);
        }
        r::rlUpdateVertexBuffer(self.vbo, v.as_ptr().cast(), size as i32, 0);
        r::rlEnableVertexBuffer(self.vbo);
        for (idx, n, ty, off) in [
            (0, 3, r::RL_FLOAT, 0),
            (2, 3, r::RL_FLOAT, 12),
            (3, 4, r::RL_UNSIGNED_BYTE, 24),
        ] {
            r::rlSetVertexAttribute(idx, n, ty as i32, idx == 3, 28, off);
            r::rlEnableVertexAttribute(idx);
        }
    }
}

fn shaders(menu: bool) -> u32 {
    let version = unsafe { r::rlGetVersion() };
    let (vs, fs) = if version == r::rlGlVersion::RL_OPENGL_ES_20 as i32 {
        (
            "#version 100\n",
            "#version 100\nprecision mediump float;\n#define PIXEL gl_FragColor\n",
        )
    } else if version == r::rlGlVersion::RL_OPENGL_ES_30 as i32 {
        (
            "#version 300 es\n#define attribute in\n#define varying out\n",
            "#version 300 es\nprecision mediump float;\n#define varying in\nout vec4 PIXEL;\n",
        )
    } else {
        (
            "#version 330\n#define attribute in\n#define varying out\n",
            "#version 330\n#define varying in\nout vec4 PIXEL;\n",
        )
    };
    let vert = CString::new(format!("{}{}", vs, include_str!("toy.vert"))).unwrap();
    let frag = CString::new(format!(
        "{}{}",
        fs,
        if menu {
            include_str!("planet.frag")
        } else {
            include_str!("toy.frag")
        }
    ))
    .unwrap();
    let shader = unsafe { r::rlLoadShaderProgram(vert.as_ptr(), frag.as_ptr()) };
    assert!(
        shader != 0 && shader != unsafe { r::rlGetShaderIdDefault() },
        "3D shader could not link"
    );
    shader
}
pub struct Batch {
    v: Vec<Vertex>,
    additive: Vec<Vertex>,
    eye: Vec3,
    at: Vec3,
    fov: f32,
    top: u32,
    bottom: u32,
    frame: usize,
    buffers: [Stream; 4],
    shader: u32,
    solar: u32,
    solar_mvp: i32,
    solar_eye: i32,
    solar_time: i32,
    clock: Option<f32>,
    mvp: i32,
    view: i32,
    ball_grid: [Vec3; 88],
    circle: [Vec3; 37],
}
impl Batch {
    pub fn new() -> Self {
        let shader = shaders(false);
        let solar = shaders(true);
        let solar_mvp = unsafe { r::rlGetLocationUniform(solar, c"mvp".as_ptr()) };
        let solar_eye = unsafe { r::rlGetLocationUniform(solar, c"eye".as_ptr()) };
        let solar_time = unsafe { r::rlGetLocationUniform(solar, c"age".as_ptr()) };
        let mvp = unsafe { r::rlGetLocationUniform(shader, c"mvp".as_ptr()) };
        let view = unsafe { r::rlGetLocationUniform(shader, c"eye".as_ptr()) };
        let ball_grid = std::array::from_fn(|i| {
            let (y, c) = (PI * ((i / 11) as f32 / 7. - 0.5)).sin_cos();
            let (x, z) = (TAU * (i % 11) as f32 / 10.).sin_cos();
            vec3(x * c, y, z * c)
        });
        let circle = std::array::from_fn(|i| {
            let (s, c) = (i as f32 * TAU / 36.).sin_cos();
            vec3(c, s, 0.)
        });
        Self {
            v: Vec::with_capacity(45000),
            additive: Vec::with_capacity(900),
            eye: Vec3::Z,
            at: Vec3::ZERO,
            fov: 50.,
            top: 0,
            bottom: 0,
            frame: 0,
            buffers: [Stream::default(); 4],
            shader,
            solar,
            solar_mvp,
            solar_eye,
            solar_time,
            clock: None,
            mvp,
            view,
            ball_grid,
            circle,
        }
    }
    pub fn globe(&mut self, p: Vec3, r: f32, hue: u32, seed: usize, time: f32, detailed: bool) {
        self.clock = Some(time);
        let steps = if detailed { 44 } else { 24 };
        let mut previous = [vx(p, Vec3::Y, hue); 45];
        let mut row = previous;
        for y in 0..=steps / 2 {
            let (yy, rr) = (PI * (2. * y as f32 / steps as f32 - 0.5)).sin_cos();
            for (i, w) in row.iter_mut().enumerate().take(steps + 1) {
                let (x, z) = (TAU * i as f32 / steps as f32).sin_cos();
                let norm = vec3(x * rr, yy, z * rr);
                *w = vx(p + r * norm, norm, hue);
                w.col[3] = (seed % 200 + 5) as u8;
            }
            if y > 0 {
                for x in 0..steps {
                    self.v.extend([
                        previous[x],
                        row[x],
                        row[x + 1],
                        previous[x],
                        row[x + 1],
                        previous[x + 1],
                    ]);
                }
            }
            std::mem::swap(&mut row, &mut previous);
        }
    }
    pub fn camera(&mut self, eye: Vec3, target: Vec3, fovy: f32) {
        self.eye = eye;
        self.at = target;
        self.fov = fovy;
    }
    pub fn sky(&mut self, a: u32, b: u32) {
        self.top = a;
        self.bottom = b;
    }
    pub fn tri(&mut self, p: Vec3, q: Vec3, r: Vec3, c: u32) {
        self.v.extend([
            vx(p, Vec3::ZERO, c),
            vx(q, Vec3::ZERO, c),
            vx(r, Vec3::ZERO, c),
        ]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32) {
        self.plane(a, b, c, d, Vec3::ZERO, col);
    }
    fn plane(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, n: Vec3, col: u32) {
        let [a, b, c, d] = [a, b, c, d].map(|p| vx(p, n, col));
        self.v.extend([a, b, c, a, c, d]);
    }
    pub fn gradient(&mut self, p: [Vec3; 3], n: [Vec3; 3], c: [u32; 3]) {
        self.v.extend([
            vx(p[0], n[0], c[0]),
            vx(p[1], n[1], c[1]),
            vx(p[2], n[2], c[2]),
        ]);
    }
    pub fn face(&mut self, p: [Vec3; 3], n: [Vec3; 3], c: u32) {
        self.v
            .extend([vx(p[0], n[0], c), vx(p[1], n[1], c), vx(p[2], n[2], c)]);
    }
    pub fn ball(&mut self, p: Vec3, r: Vec3, c: u32) {
        self.orb(p, r, Quat::IDENTITY, c);
    }
    pub fn orb(&mut self, p: Vec3, r: Vec3, q: Quat, c: u32) {
        let inv = r.abs().max(Vec3::splat(0.00001)).recip();
        let a = self
            .ball_grid
            .map(|n| vx(p + q * (n * r), q * (n * inv).normalize_or_zero(), c));
        self.v.reserve(360);
        for j in 0..7 {
            for i in j * 11..j * 11 + 10 {
                if j != 0 {
                    self.v.extend([a[i], a[i + 1], a[i + 11]]);
                }
                if j != 6 {
                    self.v.extend([a[i + 1], a[i + 12], a[i + 11]]);
                }
            }
        }
    }
    pub fn dot(&mut self, p: Vec3, r: f32, c: u32) {
        // Icosahedron vertices on a unit sphere.
        let a = 0.5257311;
        let s = 0.8506508;
        let v = [
            vec3(-a, s, 0.),
            vec3(a, s, 0.),
            vec3(-a, -s, 0.),
            vec3(a, -s, 0.),
            vec3(0., -a, s),
            vec3(0., a, s),
            vec3(0., -a, -s),
            vec3(0., a, -s),
            vec3(s, 0., -a),
            vec3(s, 0., a),
            vec3(-s, 0., -a),
            vec3(-s, 0., a),
        ]
        .map(|n| vx(p + r * n, n, c));
        for [i, j, k] in [
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ] {
            self.v.extend([v[i], v[j], v[k]]);
        }
    }
    pub fn cube(&mut self, p: Vec3, size: Vec3, q: Quat, c: u32) {
        let h = size * 0.5;
        let (x, y, z) = (q * Vec3::X, q * Vec3::Y, q * Vec3::Z);
        let (a, b, d) = (x * h.x, y * h.y, z * h.z);
        for (n, v, r, s) in [(x, a, b, d), (y, b, d, a), (z, d, a, b)] {
            self.plane(
                p + v - r - s,
                p + v + r - s,
                p + v + r + s,
                p + v - r + s,
                n,
                c,
            );
            self.plane(
                p - v - r - s,
                p - v + r - s,
                p - v + r + s,
                p - v - r + s,
                -n,
                c,
            );
        }
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: u32) {
        self.taper::<8>(a, b, r, r, c);
    }
    pub fn cone(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: u32) {
        self.taper::<12>(a, b, r, s, c);
    }
    fn taper<const N: usize>(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, col: u32) {
        let h = (b - a).length();
        if h < 1e-6 {
            return;
        }
        let n = (b - a) / h;
        let (u, v) = n.any_orthonormal_pair();
        let tilt = n * ((r - s) / h);
        let (sn, cs) = (TAU / N as f32).sin_cos();
        let mut w = u;
        for _ in 0..N {
            let next = cs * w + sn * n.cross(w);
            let (x, y, z, t) = (a + r * w, a + r * next, b + s * next, b + s * w);
            let (i, j) = (
                (w + tilt).normalize_or_zero(),
                (next + tilt).normalize_or_zero(),
            );
            if r > 0. {
                self.face([a, x, y], [-n; 3], col);
                self.face([x, y, z], [i, j, j], col);
            }
            if s > 0. {
                self.face([b, t, z], [n; 3], col);
                self.face([x, z, t], [i, j, i], col);
            }
            w = next;
        }
        let _ = v;
    }
    pub fn ring(&mut self, p: Vec3, n: Vec3, r: f32, w: f32, c: u32) {
        let n = n.normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        let (u, v) = n.any_orthonormal_pair();
        let mut d = u;
        let (i, o) = ((r - w * 0.5).max(0.), r + w * 0.5);
        for k in 1..=36 {
            let q = self.circle[k];
            let x = u * q.x + v * q.y;
            self.quad(p + d * i, p + d * o, p + x * o, p + x * i, c);
            d = x;
        }
    }
    pub fn glow(&mut self, p: Vec3, r: f32, c: u32, intensity: f32) {
        if intensity < 0.003 || r <= 0. {
            return;
        }
        let fw = (self.at - self.eye).normalize_or_zero();
        let x = fw.cross(Vec3::Y).normalize_or_zero() * r;
        let y = x.cross(fw);
        let [a, b, c, d] = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(u, v)| {
            let mut vert = vx(p + x * u + y * v, vec3(u, v, -2.), c);
            vert.col[3] = (intensity * 255.) as u8;
            vert
        });
        self.additive.extend([a, b, c, a, c, d]);
    }
    pub fn triangles(&self) -> usize {
        (self.v.len() + self.additive.len()) / 3
    }
    // raylib's cached FBO dimensions can outlive a browser resize. The UI
    // knows the live display size and the exact size of an artwork target.
    pub fn flush(&mut self, width: f32, height: f32) {
        let solid = self.v.len();
        self.v.append(&mut self.additive);
        unsafe {
            let (w, h) = ((width as i32).max(1), (height as i32).max(1));
            r::DrawRectangleGradientV(0, 0, w, h, rgb(self.top), rgb(self.bottom));
            r::rlDrawRenderBatchActive();
            if self.v.is_empty() {
                return;
            }
            let view = Mat4::look_at_rh(self.eye, self.at, Vec3::Y);
            let aspect = w as f32 / h as f32;
            let fy = 2. * ((self.fov.to_radians() * 0.5).tan() * (4. / 3. / aspect).max(1.)).atan();
            let m = Mat4::perspective_rh_gl(fy, aspect, 0.065, 340.) * view;
            let a = m.to_cols_array();
            let matrix = r::Matrix {
                m0: a[0],
                m1: a[1],
                m2: a[2],
                m3: a[3],
                m4: a[4],
                m5: a[5],
                m6: a[6],
                m7: a[7],
                m8: a[8],
                m9: a[9],
                m10: a[10],
                m11: a[11],
                m12: a[12],
                m13: a[13],
                m14: a[14],
                m15: a[15],
            };
            r::rlDisableBackfaceCulling();
            r::rlEnableDepthTest();
            let (shader, mvp, eye_loc) = if self.clock.is_some() {
                (self.solar, self.solar_mvp, self.solar_eye)
            } else {
                (self.shader, self.mvp, self.view)
            };
            r::rlEnableShader(shader);
            if let Some(time) = self.clock.take() {
                r::rlSetUniform(
                    self.solar_time,
                    (&time as *const f32).cast(),
                    r::rlShaderUniformDataType::RL_SHADER_UNIFORM_FLOAT as i32,
                    1,
                );
            }
            r::rlSetUniformMatrix(mvp, matrix);
            r::rlSetUniform(
                eye_loc,
                self.eye.to_array().as_ptr().cast(),
                r::rlShaderUniformDataType::RL_SHADER_UNIFORM_VEC3 as i32,
                1,
            );
            self.buffers[self.frame % 4].bind(&self.v);
            r::rlDrawVertexArray(0, solid as i32);
            if solid < self.v.len() {
                r::rlDisableDepthMask();
                r::rlSetBlendMode(1);
                r::rlEnableShader(shader);
                let vao = self.buffers[self.frame % 4].vao;
                if vao != 0 {
                    r::rlEnableVertexArray(vao);
                }
                r::rlDrawVertexArray(solid as i32, (self.v.len() - solid) as i32);
                r::rlSetBlendMode(0);
                r::rlEnableDepthMask();
            }
            r::rlDisableVertexArray();
            r::rlDisableVertexBuffer();
            r::rlDisableShader();
            r::rlDisableDepthTest();
            r::rlEnableBackfaceCulling();
        }
        self.frame += 1;
        self.v.clear();
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        unsafe {
            for x in self.buffers {
                if x.vao != 0 {
                    r::rlUnloadVertexArray(x.vao);
                }
                if x.vbo != 0 {
                    r::rlUnloadVertexBuffer(x.vbo);
                }
            }
            r::rlUnloadShaderProgram(self.shader);
            r::rlUnloadShaderProgram(self.solar);
        }
    }
}
