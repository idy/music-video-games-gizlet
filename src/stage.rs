//! An indexed stream of opaque geometry with a separate additive tail. Rotate
//! the vertex and element buffers together to avoid writing into in-flight draws.
use glam::{vec3, Mat3, Mat4, Quat, Vec3};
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
    ebo: u32,
    index_cap: usize,
}
impl Stream {
    unsafe fn bind(&mut self, v: &[Vertex], indices: &[u16]) {
        let size = std::mem::size_of_val(v);
        if self.vao == 0 {
            self.vao = r::rlLoadVertexArray();
        }
        if self.vao != 0 {
            r::rlEnableVertexArray(self.vao);
        }
        let layout_changed = self.vao == 0 || self.cap < size;
        if self.cap < size {
            if self.vbo != 0 {
                r::rlUnloadVertexBuffer(self.vbo);
            }
            self.cap = size.next_power_of_two();
            self.vbo = r::rlLoadVertexBuffer(std::ptr::null(), self.cap as i32, true);
        }
        r::rlUpdateVertexBuffer(self.vbo, v.as_ptr().cast(), size as i32, 0);
        if !indices.is_empty() {
            let bytes = std::mem::size_of_val(indices);
            if self.index_cap < bytes {
                if self.ebo != 0 {
                    r::rlUnloadVertexBuffer(self.ebo);
                }
                self.index_cap = bytes.next_power_of_two();
                self.ebo =
                    r::rlLoadVertexBufferElement(std::ptr::null(), self.index_cap as i32, true);
            }
            r::rlUpdateVertexBufferElements(self.ebo, indices.as_ptr().cast(), bytes as i32, 0);
        }
        // A VAO retains the layout across uploads to the same buffer.
        if !layout_changed {
            return;
        }
        self.layout(0);
    }

    unsafe fn layout(self, first: usize) {
        r::rlEnableVertexBuffer(self.vbo);
        let stride = std::mem::size_of::<Vertex>() as i32;
        for (idx, n, ty, off) in [
            (0, 3, r::RL_FLOAT, 0),
            (2, 3, r::RL_FLOAT, 12),
            (3, 4, r::RL_UNSIGNED_BYTE, 24),
        ] {
            r::rlSetVertexAttribute(
                idx,
                n,
                ty as i32,
                idx == 3,
                stride,
                (first as i32) * stride + off,
            );
            r::rlEnableVertexAttribute(idx);
        }
    }
}

fn shaders(menu: bool, halo: bool) -> u32 {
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
    let variant = if menu {
        "#define PLANET\n"
    } else if halo {
        "#define HALO\n"
    } else {
        ""
    };
    let vert = CString::new(format!("{vs}{variant}{}", include_str!("toy.vert"))).unwrap();
    let frag = CString::new(format!(
        "{fs}{variant}{}",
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
// Latitude/longitude cells are planar. Store their outward planes along with
// the vertices so each ellipsoid can reject its far side in object space.
struct Patch {
    normal: Vec3,
    offset: f32,
    first: u16,
}
struct Sphere {
    vertices: Vec<Vec3>,
    patches: Vec<Patch>,
    stride: u16,
}
impl Sphere {
    fn new(cols: usize, rows: usize) -> Self {
        let stride = cols + 1;
        let mut vertices = Vec::with_capacity(stride * (rows + 1));
        let mut patches = Vec::with_capacity(cols * rows);
        for j in 0..=rows {
            let (y, r) = (PI * (j as f32 / rows as f32 - 0.5)).sin_cos();
            for i in 0..=cols {
                let (x, z) = (TAU * i as f32 / cols as f32).sin_cos();
                vertices.push(vec3(x * r, y, z * r));
                if i > 0 && j > 0 {
                    let k = (j - 1) * stride + i - 1;
                    let a = vertices[k];
                    let b = vertices[k + 1];
                    let c = vertices[k + stride];
                    let d = vertices[k + stride + 1];
                    let normal = (d - a).cross(c - b).normalize_or_zero();
                    patches.push(Patch {
                        normal,
                        offset: normal.dot(a),
                        first: k as u16,
                    });
                }
            }
        }
        Self {
            vertices,
            patches,
            stride: stride as u16,
        }
    }
    fn indices(&self, out: &mut Vec<u16>, base: u16, eye: Vec3, planet: bool) {
        let inside = eye.length_squared() <= 1.001;
        let last = (self.vertices.len() as u16) - 2 * self.stride;
        out.reserve(self.patches.len() * 6);
        for cell in &self.patches {
            if !inside && cell.normal.dot(eye) < cell.offset - 0.001 {
                continue;
            }
            let a = base + cell.first;
            let b = a + 1;
            let c = a + self.stride;
            let d = c + 1;
            // Retain the original diagonals and skip the zero-area pole faces.
            if cell.first >= self.stride {
                out.extend(if planet { [a, d, b] } else { [a, b, c] });
            }
            if cell.first < last {
                out.extend(if planet { [a, c, d] } else { [b, d, c] });
            }
        }
    }
}

// rlgl uses GL_UNSIGNED_SHORT on all backends. Split exceptionally large
// scenes at primitive boundaries and rebase the vertex pointers, keeping
// 0xffff free for fixed-index primitive restart on WebGL 2.
#[derive(Default)]
struct Pages(Vec<(usize, usize)>);
impl Pages {
    fn base(&mut self, vertices: usize, indices: usize, count: usize) -> u16 {
        let local = vertices - self.0.last().map_or(0, |p| p.0);
        if local + count > u16::MAX as usize {
            self.0.push((vertices, indices));
            0
        } else {
            local as u16
        }
    }

    unsafe fn draw(&self, stream: Stream, count: usize) {
        let mut first = 0;
        for &(vertex, next) in &self.0 {
            if next > first {
                r::rlDrawVertexArrayElements(first as i32, (next - first) as i32, std::ptr::null());
            }
            stream.layout(vertex);
            first = next;
        }
        if count > first {
            r::rlDrawVertexArrayElements(first as i32, (count - first) as i32, std::ptr::null());
        }
        if !self.0.is_empty() {
            stream.layout(0);
        }
    }
}

// In the toy shader, opaque geometry uses the unused alpha byte as
// a material selector. Separate glow draws still use it for opacity.
#[repr(u8)]
pub enum Surface {
    Cloud = 64,
    Glass = 128,
    Charged = 192,
}

pub struct Batch {
    v: Vec<Vertex>,
    indices: Vec<u16>,
    pages: Pages,
    additive: Vec<Vertex>,
    eye: Vec3,
    at: Vec3,
    fov: f32,
    top: u32,
    bottom: u32,
    frame: usize,
    buffers: [Stream; 4],
    shader: u32,
    halo: u32,
    halo_mvp: i32,
    halo_power: i32,
    solar: u32,
    solar_mvp: i32,
    solar_eye: i32,
    solar_time: i32,
    clock: Option<f32>,
    mvp: i32,
    view: i32,
    ball_grid: Sphere,
    globes: [Sphere; 2],
    right: Vec3,
    up: Vec3,
    circle: [Vec3; 37],
}
impl Batch {
    pub fn new() -> Self {
        let shader = shaders(false, false);
        let solar = shaders(true, false);
        let halo = shaders(false, true);
        let halo_mvp = unsafe { r::rlGetLocationUniform(halo, c"mvp".as_ptr()) };
        let halo_power = unsafe { r::rlGetLocationUniform(halo, c"power".as_ptr()) };
        let solar_mvp = unsafe { r::rlGetLocationUniform(solar, c"mvp".as_ptr()) };
        let solar_eye = unsafe { r::rlGetLocationUniform(solar, c"eye".as_ptr()) };
        let solar_time = unsafe { r::rlGetLocationUniform(solar, c"age".as_ptr()) };
        let mvp = unsafe { r::rlGetLocationUniform(shader, c"mvp".as_ptr()) };
        let view = unsafe { r::rlGetLocationUniform(shader, c"eye".as_ptr()) };
        let circle = std::array::from_fn(|i| {
            let (s, c) = (i as f32 * TAU / 36.).sin_cos();
            vec3(c, s, 0.)
        });
        Self {
            v: Vec::with_capacity(24000),
            indices: Vec::with_capacity(45000),
            pages: Pages::default(),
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
            halo,
            halo_mvp,
            halo_power,
            solar_mvp,
            solar_eye,
            solar_time,
            clock: None,
            mvp,
            view,
            ball_grid: Sphere::new(10, 7),
            globes: [Sphere::new(24, 12), Sphere::new(44, 22)],
            right: Vec3::X,
            up: Vec3::Y,
            circle,
        }
    }
    pub fn globe(&mut self, p: Vec3, r: f32, hue: u32, seed: usize, time: f32, detailed: bool) {
        self.clock = Some(time);
        let mesh = &self.globes[detailed as usize];
        let base = self
            .pages
            .base(self.v.len(), self.indices.len(), mesh.vertices.len());
        let alpha = (seed % 200 + 5) as u8;
        self.v.extend(mesh.vertices.iter().map(|&n| {
            let mut vertex = vx(p + r * n, n, hue);
            vertex.col[3] = alpha;
            vertex
        }));
        mesh.indices(
            &mut self.indices,
            base,
            (self.eye - p) / r.max(0.00001),
            true,
        );
    }
    pub fn camera(&mut self, eye: Vec3, target: Vec3, fovy: f32) {
        self.eye = eye;
        self.at = target;
        self.fov = fovy;
        let forward = (target - eye).normalize_or_zero();
        self.right = forward.cross(Vec3::Y).normalize_or_zero();
        self.up = self.right.cross(forward);
    }
    pub fn sky(&mut self, a: u32, b: u32) {
        self.top = a;
        self.bottom = b;
    }
    #[inline]
    fn triangle(&mut self) {
        let i = self.pages.base(self.v.len(), self.indices.len(), 3);
        self.indices.extend([i, i + 1, i + 2]);
    }
    pub fn tri(&mut self, p: Vec3, q: Vec3, r: Vec3, c: u32) {
        self.triangle();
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
        let i = self.pages.base(self.v.len(), self.indices.len(), 4);
        self.v.extend([a, b, c, d]);
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn coated_grid(
        &mut self,
        surface: Surface,
        cols: usize,
        rows: usize,
        vertices: impl Iterator<Item = (Vec3, Vec3, u32)>,
    ) {
        let first = self.v.len();
        self.grid(cols, rows, vertices);
        let marker = surface as u8;
        for v in &mut self.v[first..] {
            v.col[3] = marker;
        }
    }
    /// Row-major colored vertices. Preserve the caller's order and diagonal
    /// so a deforming grid shades exactly like the same individual triangles.
    pub fn grid(
        &mut self,
        cols: usize,
        rows: usize,
        vertices: impl Iterator<Item = (Vec3, Vec3, u32)>,
    ) {
        if cols < 2 || rows < 2 {
            return;
        }
        let count = cols
            .checked_mul(rows)
            .filter(|&n| n <= u16::MAX as usize)
            .expect("grid exceeds a single index page");
        let start = self.v.len();
        let base = self.pages.base(start, self.indices.len(), count);
        self.v
            .extend(vertices.take(count).map(|(p, n, c)| vx(p, n, c)));
        assert_eq!(self.v.len() - start, count, "incomplete grid");
        let collapsed = |row: usize| {
            let offset = start + row * cols;
            self.v[offset + 1..offset + cols]
                .iter()
                .all(|v| v.pos == self.v[offset].pos)
        };
        let first_pole = collapsed(0);
        let last_pole = collapsed(rows - 1);
        self.indices.reserve(6 * (cols - 1) * (rows - 1));
        for y in 0..rows - 1 {
            for x in 0..cols - 1 {
                let a = base + (y * cols + x) as u16;
                let d = a + cols as u16;
                if y > 0 || !first_pole {
                    self.indices.extend([a, a + 1, d + 1]);
                }
                if y + 2 < rows || !last_pole {
                    self.indices.extend([a, d + 1, d]);
                }
            }
        }
    }

    pub fn gradient(&mut self, p: [Vec3; 3], n: [Vec3; 3], c: [u32; 3]) {
        self.triangle();
        self.v.extend([
            vx(p[0], n[0], c[0]),
            vx(p[1], n[1], c[1]),
            vx(p[2], n[2], c[2]),
        ]);
    }
    pub fn ball(&mut self, p: Vec3, r: Vec3, c: u32) {
        self.orb(p, r, Quat::IDENTITY, c);
    }
    pub fn orb(&mut self, p: Vec3, r: Vec3, q: Quat, c: u32) {
        let inv = r.abs().max(Vec3::splat(0.00001)).recip();
        let mesh = &self.ball_grid;
        let base = self
            .pages
            .base(self.v.len(), self.indices.len(), mesh.vertices.len());
        let rot = Mat3::from_quat(q);
        let local_eye = rot.transpose() * (self.eye - p) * inv;
        self.v.extend(
            mesh.vertices
                .iter()
                .map(|&n| vx(p + rot * (n * r), rot * (n * inv).normalize_or_zero(), c)),
        );
        mesh.indices(&mut self.indices, base, local_eye, false);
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
        let base = self.pages.base(self.v.len(), self.indices.len(), v.len());
        self.v.extend(v);
        self.indices.reserve(60);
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
            self.indices.extend([base + i, base + j, base + k]);
        }
    }
    pub fn cube(&mut self, p: Vec3, size: Vec3, q: Quat, c: u32) {
        let h = size * 0.5;
        let rot = Mat3::from_quat(q);
        let [x, y, z] = [rot.x_axis, rot.y_axis, rot.z_axis];
        let (a, b, d) = (x * h.x, y * h.y, z * h.z);
        let eye = self.eye - p;
        let inside = (rot.transpose() * eye).abs().cmple(h.abs()).all();
        for (n, v, r, s) in [(x, a, b, d), (y, b, d, a), (z, d, a, b)] {
            if inside || n.dot(eye - v) >= 0. {
                self.plane(
                    p + v - r - s,
                    p + v + r - s,
                    p + v + r + s,
                    p + v - r + s,
                    n,
                    c,
                );
            }
            if inside || n.dot(eye + v) <= 0. {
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
        let mut w = n.any_orthonormal_pair().0;
        let slope = (r - s) / h;
        let tilt = n * slope;
        let scale = (1. + slope * slope).sqrt().recip();
        let (sn, cs) = (TAU / N as f32).sin_cos();
        let eye = self.eye - a;
        let along = eye.dot(n);
        let inner =
            along >= 0. && along <= h && (eye - along * n).length_squared() < r.max(s).powi(2);
        let cap_a = r > 0. && (along <= 0. || inner);
        let cap_b = s > 0. && (along >= h || inner);
        let stride = 2 + cap_a as u16 + cap_b as u16;
        let count = 2 + (N + 1) * stride as usize;
        let base = self.pages.base(self.v.len(), self.indices.len(), count);
        self.v.reserve(count);
        self.indices.reserve(9 * N);
        self.v.extend([vx(a, -n, col), vx(b, n, col)]);
        let mut i = base + 2;
        for k in 0..=N {
            let x = a + r * w;
            let z = b + s * w;
            let normal = (w + tilt) * scale;
            self.v.extend([vx(x, normal, col), vx(z, normal, col)]);
            if cap_a {
                self.v.push(vx(x, -n, col));
            }
            if cap_b {
                self.v.push(vx(z, n, col));
            }
            if k == N {
                break;
            }
            let j = i + stride;
            if cap_a {
                self.indices.extend([base, i + 2, j + 2]);
            }
            if cap_b {
                self.indices.extend([base + 1, j - 1, j + stride - 1]);
            }
            let next = cs * w + sn * n.cross(w);
            // The side plane through both rims also works at a cone's apex.
            if inner || (w + next).dot(eye) >= (1. + cs) * (r - slope * along) - 0.0001 {
                if r > 0. {
                    self.indices.extend([i, j, j + 1]);
                }
                if s > 0. {
                    self.indices.extend([i, j + 1, i + 1]);
                }
            }
            w = next;
            i = j;
        }
    }
    pub fn ring(&mut self, p: Vec3, n: Vec3, r: f32, w: f32, c: u32) {
        let n = n.normalize_or_zero();
        if n == Vec3::ZERO {
            return;
        }
        let (u, v) = n.any_orthonormal_pair();
        let (i, o) = ((r - w * 0.5).max(0.), r + w * 0.5);
        let base = self.pages.base(self.v.len(), self.indices.len(), 74);
        self.v.reserve(74);
        self.indices.reserve(216);
        for (k, q) in self.circle.iter().enumerate() {
            let x = u * q.x + v * q.y;
            self.v
                .extend([vx(p + x * i, Vec3::ZERO, c), vx(p + x * o, Vec3::ZERO, c)]);
            if k > 0 {
                let a = base + 2 * k as u16 - 2;
                self.indices.extend([a, a + 1, a + 3]);
                if i > 0. {
                    self.indices.extend([a, a + 3, a + 2]);
                }
            }
        }
    }
    /// Camera-aligned sheet slightly in front of a point, preserving its
    /// projection. All geometry on the sheet has the same apparent scale.
    pub fn billboard(&self, at: Vec3) -> (Vec3, Vec3, Vec3) {
        (at.lerp(self.eye, 0.055), self.right, self.up)
    }

    /// Extrude the halo shader's transverse falloff along a strip. Adjacent
    /// segments share their edge, so bends don't accumulate bright dots.
    /// Each section carries center, half-width vector, color and the
    /// longitudinal halo UV (0 on the line, 1 beyond either end).
    pub fn glow_strip(
        &mut self,
        sections: impl Iterator<Item = (Vec3, Vec3, u32, f32)>,
        intensity: f32,
    ) {
        let mut previous: Option<[Vertex; 2]> = None;
        for (center, extent, tint, end) in sections {
            let [a, b] = [-1., 1.].map(|u| {
                let mut vert = vx(center + extent * u, vec3(u, end, 0.), tint);
                vert.col[3] = (intensity * 255.) as u8;
                vert
            });
            if let Some([c, d]) = previous {
                self.additive.extend([c, d, b, c, b, a]);
            }
            previous = Some([a, b]);
        }
    }

    pub fn glow(&mut self, p: Vec3, r: f32, c: u32, intensity: f32) {
        let alpha = (intensity * 255.) as u8;
        if alpha == 0 || r <= 0. {
            return;
        }
        // Beyond this radius the strongest possible contribution is less
        // than half of one 8-bit color step. Keep the original UV falloff.
        let extent = 1. - (0.33 / alpha as f32).sqrt();
        let x = self.right * r;
        let y = self.up * r;
        let vertex = |[u, v]: [f32; 2]| {
            let (u, v) = (u * extent, v * extent);
            let mut vert = vx(p + x * u + y * v, vec3(u, v, 0.), c);
            vert.col[3] = alpha;
            vert
        };
        if r * r > 0.004 * (p - self.eye).length_squared() {
            // Circumscribe large halos with an octagon; small sparks keep
            // the two-triangle path to avoid inflating the vertex stream.
            let k = std::f32::consts::SQRT_2 - 1.;
            let [a, b, c, d, e, f, g, h] = [
                [-k, -1.],
                [k, -1.],
                [1., -k],
                [1., k],
                [k, 1.],
                [-k, 1.],
                [-1., k],
                [-1., -k],
            ]
            .map(vertex);
            self.additive
                .extend([a, b, c, a, c, d, a, d, e, a, e, f, a, f, g, a, g, h]);
        } else {
            let [a, b, c, d] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(vertex);
            self.additive.extend([a, b, c, a, c, d]);
        }
    }
    pub fn triangles(&self) -> usize {
        (self.indices.len() + self.additive.len()) / 3
    }
    pub fn camera_matrix(&self, aspect: f32) -> Mat4 {
        let view = Mat4::look_at_rh(self.eye, self.at, Vec3::Y);
        let fy = 2. * ((self.fov.to_radians() * 0.5).tan() * (4. / 3. / aspect).max(1.)).atan();
        Mat4::perspective_rh_gl(fy, aspect, 0.065, 340.) * view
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
            let m = self.camera_matrix(w as f32 / h as f32);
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
            let menu = self.clock.is_some();
            let (shader, mvp, eye_loc) = if menu {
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
            self.buffers[self.frame % 4].bind(&self.v, &self.indices);
            if !self.indices.is_empty() {
                r::rlDisableColorBlend();
                self.pages
                    .draw(self.buffers[self.frame % 4], self.indices.len());
                r::rlEnableColorBlend();
            }
            if solid < self.v.len() {
                r::rlDisableDepthMask();
                r::rlSetBlendMode(1);
                r::rlEnableShader(self.halo);
                r::rlSetUniformMatrix(self.halo_mvp, matrix);
                let power: f32 = if menu { 0.45 } else { 0.8 };
                r::rlSetUniform(
                    self.halo_power,
                    (&power as *const f32).cast(),
                    r::rlShaderUniformDataType::RL_SHADER_UNIFORM_FLOAT as i32,
                    1,
                );
                let vao = self.buffers[self.frame % 4].vao;
                if vao != 0 {
                    r::rlEnableVertexArray(vao);
                } else {
                    // GLES 2 may not offer vertex array objects. The blend
                    // change can flush rlgl's own attributes over ours.
                    self.buffers[self.frame % 4].layout(0);
                }
                r::rlDrawVertexArray(solid as i32, (self.v.len() - solid) as i32);
                r::rlSetBlendMode(0);
                r::rlEnableDepthMask();
            }
            if self.buffers[self.frame % 4].vao == 0 {
                r::rlDisableVertexBufferElement();
            }
            r::rlDisableVertexArray();
            r::rlDisableVertexBuffer();
            r::rlDisableShader();
            r::rlDisableDepthTest();
            r::rlEnableBackfaceCulling();
        }
        self.frame += 1;
        self.v.clear();
        self.indices.clear();
        self.pages.0.clear();
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        unsafe {
            for x in self.buffers {
                if x.vao != 0 {
                    r::rlUnloadVertexArray(x.vao);
                }
                if x.ebo != 0 {
                    r::rlUnloadVertexBuffer(x.ebo);
                }
                if x.vbo != 0 {
                    r::rlUnloadVertexBuffer(x.vbo);
                }
            }
            r::rlUnloadShaderProgram(self.shader);
            r::rlUnloadShaderProgram(self.solar);
            r::rlUnloadShaderProgram(self.halo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_splits_keep_geometry_whole_and_avoid_restart_indices() {
        let mut pages = Pages::default();
        let mut count = 0;
        let mut elements = 0;
        for n in [65_531, 4, 1_035, 65_534, 88, 4] {
            let base = pages.base(count, elements, n);
            assert!((base as usize + n) <= u16::MAX as usize);
            assert_eq!(pages.0.last().map_or(0, |p| p.0) + base as usize, count);
            count += n;
            elements += n * 3;
        }
        assert_eq!(
            pages.0,
            [(65_535, 196_605), (66_570, 199_710), (132_104, 396_312)]
        );
    }

    #[test]
    fn sphere_culling_keeps_the_front_surface_and_both_poles() {
        for (cols, rows, planet) in [(10, 7, false), (24, 12, true), (44, 22, true)] {
            let sphere = Sphere::new(cols, rows);
            let mut faces = vec![];
            sphere.indices(&mut faces, 0, Vec3::ZERO, planet);
            assert_eq!(faces.len(), cols * (rows - 1) * 6);
            for direction in [Vec3::X, -Vec3::Y, Vec3::Z, vec3(1., 2., -3.).normalize()] {
                faces.clear();
                let base = u16::MAX - sphere.vertices.len() as u16;
                sphere.indices(&mut faces, base, direction * 6., planet);
                assert!(!faces.is_empty());
                assert!(faces.len() < cols * rows * 4);
                for tri in faces.as_chunks::<3>().0 {
                    let [a, b, c] = tri.map(|i| sphere.vertices[(i - base) as usize]);
                    assert!((b - a).cross(c - a).dot(direction).abs() > 1e-9);
                    assert!(direction.dot((a + b + c) / 3.) > 0.);
                }
            }
        }
    }
}
