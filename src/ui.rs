//! The HUD uses 640 by 480 design coordinates with a responsive safe area.
//! The scene behind it is full bleed even in wide or tall windows.
mod scene;
mod shapes;
use crate::stage::rgb;
use glam::Vec2;
use raylib_sys as r;
use std::ffi::CString;
use std::path::PathBuf;

pub const INK: u32 = 0x101636;
pub const MILK: u32 = 0xfffbf0;
pub const GOLD: u32 = 0xffdc62;
pub const MINT: u32 = 0x6df6df;
pub const CORAL: u32 = 0xff668d;
fn rgba(c: u32, a: u8) -> r::Color {
    r::Color { a, ..rgb(c) }
}
fn v2(x: f32, y: f32) -> r::Vector2 {
    r::Vector2 { x, y }
}
fn load(path: PathBuf, points: &[i32], height: i32) -> r::Font {
    let name = CString::new(path.to_string_lossy().as_bytes()).unwrap();
    unsafe {
        let f = r::LoadFontEx(
            name.as_ptr(),
            height,
            points.as_ptr().cast_mut(),
            points.len() as i32,
        );
        assert!(r::IsFontValid(f), "Font unavailable: {}", path.display());
        r::SetTextureFilter(f.texture, 1);
        f
    }
}
pub struct Ui {
    scene: scene::Scene,
    shapes: shapes::Shapes,
    latin: r::Font,
    cjk: r::Font,
    pub scale: f32,
    ox: f32,
    oy: f32,
    pub w: f32,
    pub h: f32,
}
impl Ui {
    pub fn new(capture: Option<(i32, i32)>) -> Self {
        let cps: Vec<i32> = (32..=126)
            .chain([
                0x00b7, 0x00d7, 0x00b0, 0x2019, 0x2014, 0x2013, 0x2018, 0x201c, 0x201d, 0x2026,
            ])
            .collect();
        let latin = load(
            "assets/fonts/SpaceGrotesk-Bold.ttf".into(),
            &cps,
            if capture.is_some_and(|(w, _)| w > 1400) {
                192
            } else {
                96
            },
        );
        let os = std::env::var_os("GIZLET_FONT_DIR")
            .map(PathBuf::from)
            .map(|p| p.join("GizletSans-Bold.ttf"))
            .filter(|p| p.is_file());
        let mut chinese = Vec::<i32>::new();
        if os.is_some() {
            chinese.push(63);
        }
        chinese.extend(
            include_str!("glyphs.txt")
                .chars()
                .filter(|&x| x as u32 >= 0x2e80)
                .map(|x| x as i32),
        );
        chinese.sort_unstable();
        chinese.dedup();
        let cjk = load(
            os.unwrap_or_else(|| "assets/fonts/DroidSansFallbackFull.ttf".into()),
            &chinese,
            62,
        );
        let mut ui = Self {
            scene: scene::Scene::new(),
            shapes: shapes::Shapes::new(),
            latin,
            cjk,
            scale: 1.,
            ox: 0.,
            oy: 0.,
            w: 640.,
            h: 480.,
        };
        if let Some((w, h)) = capture {
            ui.size(w as f32, h as f32)
        } else {
            ui.fit()
        }
        ui
    }
    pub fn fit(&mut self) {
        self.size(
            unsafe { r::GetScreenWidth() }.max(1) as f32,
            unsafe { r::GetScreenHeight() }.max(1) as f32,
        );
    }
    fn size(&mut self, w: f32, h: f32) {
        self.w = w;
        self.h = h;
        self.scale = (self.w / 640.).min(self.h / 480.);
        self.ox = (self.w - self.scale * 640.) * 0.5;
        self.oy = (self.h - self.scale * 480.) * 0.5;
    }
    pub fn left(&self) -> f32 {
        -self.ox / self.scale
    }
    pub fn right(&self) -> f32 {
        640. - self.left()
    }
    pub fn top(&self) -> f32 {
        -self.oy / self.scale
    }
    pub fn bottom(&self) -> f32 {
        480. - self.top()
    }
    fn xy(&self, x: f32, y: f32) -> r::Vector2 {
        v2(self.ox + x * self.scale, self.oy + y * self.scale)
    }
    pub fn side_shade(&self, c: u32) {
        let edge = self.xy(70., 0.).x.max(0.).round() as i32;
        let stop = self.xy(384., 0.).x.round() as i32;
        unsafe {
            r::DrawRectangle(0, 0, edge, self.h as i32, rgba(c, 222));
            r::DrawRectangleGradientH(
                edge,
                0,
                stop - edge,
                self.h as i32,
                rgba(c, 222),
                rgba(c, 0),
            );
        }
    }
    pub fn shade_below(&self, from: f32, to: f32, c: u32, alpha: u8) {
        let start = self.xy(0., from).y.round() as i32;
        let end = self.xy(0., to).y.round() as i32;
        let color = rgba(c, alpha);
        unsafe {
            r::DrawRectangleGradientV(0, start, self.w as i32, end - start, rgba(c, 0), color);
            r::DrawRectangle(0, end, self.w as i32, self.h as i32 - end, color);
        }
    }
    pub fn tint(&self, col: u32, a: u8) {
        unsafe {
            r::DrawRectangle(0, 0, self.w as i32, self.h as i32, rgba(col, a));
        }
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, c: u32) {
        self.panel(x, y, w, h, radius, c, 255)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, c: u32, a: u8) {
        if w <= 0. || h <= 0. {
            return;
        }
        let p = self.xy(x, y);
        let rec = r::Rectangle {
            x: p.x,
            y: p.y,
            width: w * self.scale,
            height: h * self.scale,
        };
        if radius <= 0. {
            unsafe {
                r::DrawRectangleRec(rec, rgba(c, a));
            }
        } else {
            self.shapes
                .draw(rec, radius * self.scale, rgba(c, a), false);
        }
    }
    pub fn disc(&self, x: f32, y: f32, r: f32, c: u32) {
        self.rect(x - r, y - r, r * 2., r * 2., r, c)
    }
    pub fn star(&self, x: f32, y: f32, r: f32, c: u32) {
        let p = self.xy(x - r, y - r);
        let side = r * 2. * self.scale;
        self.shapes.draw(
            r::Rectangle {
                x: p.x,
                y: p.y,
                width: side,
                height: side,
            },
            0.,
            rgb(c),
            true,
        );
    }
    pub fn line(&self, x: f32, y: f32, to_x: f32, to_y: f32, w: f32, c: u32) {
        unsafe {
            r::DrawLineEx(self.xy(x, y), self.xy(to_x, to_y), w * self.scale, rgb(c));
        }
    }
    pub fn tri(&self, a: Vec2, b: Vec2, c: Vec2, color: u32) {
        let (b, c) = if (b - a).perp_dot(c - a) > 0. {
            (c, b)
        } else {
            (b, c)
        };
        unsafe {
            r::DrawTriangle(
                self.xy(a.x, a.y),
                self.xy(b.x, b.y),
                self.xy(c.x, c.y),
                rgb(color),
            );
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&self, x: f32, y: f32, rad: f32, w: f32, from: f32, to: f32, c: u32) {
        if rad <= 0. || w <= 0. || to <= from {
            return;
        }
        unsafe {
            r::DrawRing(
                self.xy(x, y),
                ((rad - w * 0.5) * self.scale).max(0.),
                (rad + w * 0.5) * self.scale,
                from.to_degrees(),
                to.to_degrees(),
                ((to - from) * (rad * self.scale * 0.65).sqrt())
                    .ceil()
                    .clamp(6., 80.) as i32,
                rgb(c),
            );
        }
    }
    fn label(&self, x: f32, y: f32, size: f32, text: &str, c: u32, show: bool) -> f32 {
        let mut w = 0.;
        let mut t = text;
        while !t.is_empty() {
            let chinese = t.chars().next().unwrap() as u32 >= 0x2e80;
            let cut = t
                .char_indices()
                .find(|&(_, ch)| (ch as u32 >= 0x2e80) != chinese)
                .map_or(t.len(), |p| p.0);
            let (part, tail) = t.split_at(cut);
            t = tail;
            // The common path needs only a trailing NUL for raylib.
            let mut buf = [0u8; 256];
            let long;
            let ptr = if part.len() < buf.len() {
                buf[..part.len()].copy_from_slice(part.as_bytes());
                buf.as_ptr().cast()
            } else {
                long = CString::new(part).unwrap();
                long.as_ptr()
            };
            let (font, s) = if chinese {
                (self.cjk, 0.96 * size)
            } else {
                (self.latin, size)
            };
            let tracking = s * 0.012;
            let width = if !show || !tail.is_empty() {
                unsafe { r::MeasureTextEx(font, ptr, s, tracking) }.x
            } else {
                0.
            };
            if show {
                let at = self.xy(x + w, y + (size - s) * 0.5);
                unsafe {
                    r::DrawTextEx(
                        font,
                        ptr,
                        v2(at.x.round(), at.y.round()),
                        s * self.scale,
                        tracking * self.scale,
                        rgb(c),
                    );
                }
            }
            w += width;
        }
        w
    }
    pub fn width(&self, size: f32, t: &str) -> f32 {
        self.label(0., 0., size, t, 0, false)
    }
    pub fn print(&self, x: f32, y: f32, size: f32, t: &str, c: u32) {
        self.label(x, y, size, t, c, true);
    }
    pub fn text(&self, x: f32, y: f32, size: f32, t: &str, c: u32) {
        self.print(x - self.width(size, t) * 0.5, y, size, t, c)
    }
    pub fn fit_text(&self, x: f32, y: f32, size: f32, max_w: f32, t: &str, c: u32) {
        let width = self.width(size, t);
        let k = (max_w / width.max(0.1)).min(1.);
        let s = size * k;
        self.print(x - width * k * 0.5, y + (size - s) * 0.5, s, t, c);
    }
    pub fn key(&self, x: f32, y: f32, key: &str, label: &str, c: u32) {
        let w = (self.width(17., key) + 15.).max(23.);
        self.rect(x, y + 2., w, 21., 7., 0x080b26);
        self.rect(x, y, w, 21., 7., c);
        self.text(x + w * 0.5, y + 1., 18., key, INK);
        self.print(x + w + 6., y, 19., label, MILK);
    }
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            r::UnloadFont(self.latin);
            r::UnloadFont(self.cjk);
        }
    }
}
