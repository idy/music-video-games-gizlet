//! On the handheld, keep the expensive 3D pass separate from the native HUD.
//! Finish it before opening the screen pass so a tile GPU needn't store and
//! reload a half-drawn frame. Capture and benchmarks use this same path.
use super::*;
use crate::stage::Batch;

pub(super) struct Scene {
    texture: Option<r::RenderTexture2D>,
    output: Option<r::RenderTexture2D>,
    last_sky: Option<(usize, u32)>,
    cached: bool,
}
impl Scene {
    pub(super) fn new() -> Self {
        Self {
            texture: None,
            output: None,
            last_sky: None,
            cached: false,
        }
    }
}
impl Drop for Scene {
    fn drop(&mut self) {
        if let Some(tex) = self.texture {
            unsafe {
                r::UnloadRenderTexture(tex);
            }
        }
    }
}
fn dimensions(w: i32, h: i32) -> (i32, i32) {
    let factor = (512. / w as f32).min(384. / h as f32).min(1.);
    let side = |x: i32| (x as f32 * factor).round().max(1.) as i32;
    (side(w), side(h))
}
impl Ui {
    pub fn handheld(&mut self) {
        let (w, h) = dimensions(self.w as i32, self.h as i32);
        unsafe {
            let tex = r::LoadRenderTexture(w, h);
            if r::IsRenderTextureValid(tex) {
                r::SetTextureFilter(
                    tex.texture,
                    r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
                );
                self.scene.texture = Some(tex);
            }
        }
    }
    pub fn begin(&mut self, output: Option<r::RenderTexture2D>, sky: Option<(usize, u32)>) {
        self.scene.output = output;
        self.scene.cached =
            self.scene.texture.is_some() && sky.is_some() && sky == self.scene.last_sky;
        self.scene.last_sky = sky;
        if self.scene.texture.is_none() {
            self.begin_display();
        }
    }
    fn begin_display(&self) {
        unsafe {
            r::BeginDrawing();
            if let Some(output) = self.scene.output {
                r::BeginTextureMode(output);
            }
            r::ClearBackground(rgb(0x101636));
        }
    }
    pub fn cached_sky(&self) -> bool {
        self.scene.cached
    }
    pub fn draw_scene(&self, b: &mut Batch) {
        let Some(rt) = self.scene.texture else {
            b.flush(self.w, self.h);
            return;
        };
        let src = r::Rectangle {
            x: 0.,
            y: 0.,
            width: rt.texture.width as f32,
            height: -(rt.texture.height as f32),
        };
        unsafe {
            if !self.scene.cached {
                r::BeginTextureMode(rt);
                r::ClearBackground(rgb(0x101636));
                b.flush(src.width, -src.height);
                r::EndTextureMode();
            }
            self.begin_display();
            let dst = r::Rectangle {
                x: 0.,
                y: 0.,
                width: self.w,
                height: self.h,
            };
            r::rlDisableColorBlend();
            r::DrawTexturePro(rt.texture, src, dst, v2(0., 0.), 0., rgb(0xffffff));
            r::rlDrawRenderBatchActive();
            r::rlEnableColorBlend();
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn keeps_the_handheld_aspect_and_small_displays() {
        assert_eq!(super::dimensions(640, 480), (512, 384));
        assert_eq!(super::dimensions(1024, 768), (512, 384));
        assert_eq!(super::dimensions(320, 240), (320, 240));
        assert_eq!(super::dimensions(1280, 720), (512, 288));
    }
}
