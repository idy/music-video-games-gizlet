//! Slow dust lanes and background stars glimpsed through the observation bays.
use super::*;

fn seed(i: u32) -> f32 {
    let n = i.wrapping_mul(0x9e3779b1);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    let n = n ^ (n >> 15);
    (n.wrapping_mul(0x79a51ac5) >> 8) as f32 * (1. / 16777216.)
}

pub(super) fn draw(b: &mut Batch, f: &Frame, field: &Field) {
    // The night and sunrise take over the entire sky, including the windows.
    if field.night > 0. || field.end > 0. {
        return;
    }
    let cue = field.cue;
    let amount = (1. - smooth((cue - 121.7) / 0.98))
        + smooth((cue - 141.) / 0.8) * (1. - smooth((cue - 144.53) / 0.83));
    if amount <= 0. {
        return;
    }
    let base = 0x0c1036;
    let point = |x: f32, y: f32, z: f32| vec3(x * z / 355., y * z / 355. - 0.38, -z);
    let tilt = 0.25 + 0.08 * (f.t * 0.061).cos();
    let drift = 24. * (f.t * 0.117).sin();
    // A curved bank of luminous gas just above the equator. Distinct
    // angular speeds give the bright crest and foreground dust parallax.
    const N: usize = 32;
    let sheet = (0..=N).flat_map(|k| {
        let x = k as f32 * 36. - 576.;
        let a = 0.017 * x + 0.18 * f.t;
        let ridge = x * tilt + drift + a.sin() * 31. + (a * 1.71).cos() * 14.;
        let w = 0.74 + seed(k as u32 + 27) * 0.4;
        let tone = mix(0x3a2f98, 0x1166ba, (0.5 + 0.5 * (a * 0.34).sin()) * w);
        let bright = mix(0xc16dff, 0x42dcff, (a * 0.36).cos() * 0.5 + 0.5);
        let fill = amount * smooth((x.abs() - 65.) / 118.);
        [
            (-380., base),
            (-152. * w, 0x1c164f),
            (-45. * w, tone),
            (-11. * w, mix(tone, bright, 0.24 * w)),
            (5. * w, mix(0x201460, tone, 0.44)),
            (33. * w, mix(tone, bright, 0.13)),
            (95. * w, 0x292461),
            (202. * w, 0x121339),
            (390., base),
        ]
        .map(|(y, c)| (point(x, ridge + y, 312.), Vec3::ZERO, mix(base, c, fill)))
    });
    b.grid(9, N + 1, sheet);
    for i in 0..344u32 {
        let x = seed(i * 7 + 1) * 764. - 382. + (0.085 * f.t).sin() * 19.;
        let y = seed(i * 7 + 3) * 514. - 257. + (0.055 * f.t).cos() * 27.;
        if x.abs() < 107. && y.abs() < 90. {
            continue;
        }
        let p = point(x, y, 264.);
        let r = 0.60 + seed(i * 7 + 2).powi(3) * 0.86;
        let c = mix(
            base,
            if i % 4 == 0 { 0xffc3ed } else { 0xaddfff },
            (0.42 + seed(i * 7 + 4) * 0.57) * amount,
        );
        if i % 11 == 0 {
            sparkle(b, p, 2.6 * r, c, 0.21);
            b.glow(p, 7.8 * r, 0x72c5ff, 0.62 * amount);
        } else {
            let x = Vec3::X * r;
            let y = Vec3::Y * r;
            b.quad(p - x, p - y, p + x, p + y, c);
        }
    }
}
