//! First boot for Pulse Parade.
use raylib_sys as rl;

fn main() {
    unsafe {
        rl::SetConfigFlags(rl::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32);
        rl::InitWindow(1024, 768, c"Pulse Parade".as_ptr());
        rl::SetTargetFPS(60);
        let mut limit = std::env::var("PULSE_FRAMES")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(usize::MAX);
        while !rl::WindowShouldClose() && limit > 0 {
            let (w, h) = (rl::GetScreenWidth(), rl::GetScreenHeight());
            let unit = w.min(h).max(1) as f32;
            rl::BeginDrawing();
            rl::ClearBackground(rl::Color {
                r: 18,
                g: 14,
                b: 59,
                a: 255,
            });
            let t = rl::GetTime() as f32;
            for i in -4i32..=4 {
                let l = unit * (0.05 + 0.04 * (t * 5.0 + i as f32).sin());
                rl::DrawRectangle(
                    w / 2 + i * (unit * 0.04) as i32 - (unit * 0.01) as i32,
                    h / 2 - l as i32,
                    (unit * 0.02) as i32,
                    (l * 2.) as i32,
                    rl::Color {
                        r: 76,
                        g: 255,
                        b: 209,
                        a: 255,
                    },
                );
            }
            rl::EndDrawing();
            limit -= 1;
        }
        rl::CloseWindow();
    }
}
