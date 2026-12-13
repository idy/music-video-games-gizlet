//! One white alpha mask for the frequently repeated HUD circles, panel
//! corners and rating stars. No textures are created in the frame loop.
use super::*;
const SIDE: usize = 128;
pub(super) struct Shapes(r::Texture2D);
impl Shapes {
    pub(super) fn new() -> Self {
        let mut pixels = vec![rgba(0xffffff, 0); SIDE * SIDE * 2];
        let points: [Vec2; 10] = std::array::from_fn(|k| {
            let radius = if k % 2 == 0 { 62. } else { 62. * 0.48 };
            Vec2::from_angle(std::f32::consts::TAU * (k as f32 * 0.1 - 0.25)) * radius
        });
        for y in 0..SIDE {
            for x in 0..SIDE {
                let p = Vec2::new(x as f32 - 63.5, y as f32 - 63.5);
                let i = y * SIDE * 2 + x;
                pixels[i].a = ((63.5 - p.length()).clamp(0., 1.) * 255.) as u8;
                // Every ray through a centred star meets just one edge.
                if (0..10).any(|j| {
                    let a = points[j];
                    let b = points[(j + 1) % 10];
                    a.perp_dot(p) >= 0. && p.perp_dot(b) >= 0. && (b - a).perp_dot(p - a) >= 0.
                }) {
                    pixels[i + SIDE].a = 255;
                }
            }
        }
        unsafe {
            let tex = r::LoadTextureFromImage(r::Image {
                data: pixels.as_mut_ptr().cast(),
                width: (SIDE * 2) as i32,
                height: SIDE as i32,
                mipmaps: 1,
                format: r::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            });
            r::SetTextureFilter(tex, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            Self(tex)
        }
    }
    // The centre stretches as a single opaque cell. The four corners
    // retain the requested radius even on a very long, narrow progress bar.
    pub(super) fn draw(&self, dst: r::Rectangle, rad: f32, color: r::Color, star: bool) {
        let r = rad.min(dst.width * 0.5).min(dst.height * 0.5);
        let axis = |p: f32, w: f32| [p, p + r, p + w - r, p + w];
        let xs = axis(dst.x, dst.width);
        let ys = axis(dst.y, dst.height);
        let uv = [0., 0.5, 0.5, 1.];
        let left = if star { 0.5 } else { 0. };
        unsafe {
            r::rlSetTexture(self.0.id);
            r::rlBegin(r::RL_QUADS as i32);
            r::rlColor4ub(color.r, color.g, color.b, color.a);
            let vertex = |x: usize, y: usize| {
                r::rlTexCoord2f(left + uv[x] * 0.5, uv[y]);
                r::rlVertex2f(xs[x], ys[y]);
            };
            if star || (r * 2. == dst.width && r * 2. == dst.height) {
                vertex(0, 0);
                vertex(0, 3);
                vertex(3, 3);
                vertex(3, 0);
            } else {
                for y in 0..3 {
                    if ys[y + 1] <= ys[y] {
                        continue;
                    }
                    for x in 0..3 {
                        if xs[x + 1] <= xs[x] {
                            continue;
                        }
                        vertex(x, y);
                        vertex(x, y + 1);
                        vertex(x + 1, y + 1);
                        vertex(x + 1, y);
                    }
                }
            }
            r::rlEnd();
            r::rlSetTexture(0);
        }
    }
}
impl Drop for Shapes {
    fn drop(&mut self) {
        unsafe {
            r::UnloadTexture(self.0);
        }
    }
}
