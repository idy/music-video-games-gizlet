//! The accelerator wall is made of alternating observation windows and
//! instrument decks. Locations are relative to the same beat as the arch.
use super::*;

const JOINT: u32 = 0x070c26;
const STEEL: u32 = 0x90accf;

pub(super) struct Bay {
    pub start: Vec3,
    pub along: Vec3,
    pub left: Vec3,
    pub across: Vec3,
    pub radius: f32,
    pub gap: f32,
    pub floor: u32,
    pub tint: u32,
    pub lamp: u32,
    pub relief: f32,
    pub detail: f32,
    pub pulse: f32,
    pub lane: usize,
    pub beat: i32,
}

impl Bay {
    // u runs across the wall, v runs down the tunnel. Positive height
    // projects towards the track. Keep both ends on the shared cross section.
    fn at(&self, u: f32, v: f32, height: f32) -> Vec3 {
        let u = self.gap + u * (1. - 2. * self.gap);
        self.start
            + self.along * v
            + (self.left + self.across * u) * (self.radius - height * self.relief)
    }

    // Outside the camera the nearest ring can occupy a whole beat of
    // geometry. Cull only if one plane rejects every corner of a bay.
    pub fn visible(&self, camera: Mat4) -> bool {
        let mut outside = 0xf;
        for v in [1., 0.] {
            for u in [0., 1.] {
                for h in [0.30, -0.30] {
                    let p = camera * self.at(u, v, h).extend(1.);
                    let edge = p.w * 1.03;
                    outside &= u8::from(p.x < -edge)
                        | (u8::from(p.x > edge) << 1)
                        | (u8::from(p.y < -edge) << 2)
                        | (u8::from(p.y > edge) << 3);
                    if outside == 0 {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn strip(&self, b: &mut Batch, u: [f32; 2], v: [f32; 2], h: f32, c: u32) {
        b.quad(
            self.at(u[0], v[0], h),
            self.at(u[1], v[0], h),
            self.at(u[1], v[1], h),
            self.at(u[0], v[1], h),
            c,
        );
    }

    // Chamfered ceramic collars bridge adjoining wall panels. Their
    // narrow bright faces stay outside the playable orbit.
    fn collar(&self, b: &mut Batch, shadow: u32, rim: u32) {
        let wide = self.lane.is_multiple_of(2);
        let lit = mix(rim, STEEL, 0.44 * self.relief);
        let deck = mix(shadow, self.tint, 0.17 * self.relief);
        let frame = [
            (0., 0.0, shadow),
            (0.023, 0.203, deck),
            (0.039, 0.203, lit),
            (0.046, 0.14, shadow),
        ];
        b.grid(
            4,
            2,
            [0., 1.]
                .into_iter()
                .flat_map(|u| frame.map(|(v, h, c)| (self.at(u, v, h), Vec3::ZERO, c))),
        );
        if wide && self.relief > 0.05 {
            // A colored edge along a raised track and a reflected stripe
            // in the adjacent slot. Break the strip at each beat.
            for side in [-1., 1.] {
                let at = |u: f32, v: f32, h: f32| self.at(0.5 + (0.5 - u) * side, v, h);
                let light = mix(rim, self.lamp, self.relief);
                let rail = [
                    (0., 0.04, shadow),
                    (0.018, 0.19, rim),
                    (0.061, 0.19, mix(light, ICE, 0.18 * self.relief)),
                    (0.085, 0.13, deck),
                ];
                b.grid(
                    4,
                    2,
                    [0.052, 0.967]
                        .into_iter()
                        .flat_map(|v| rail.map(|(u, h, c)| (at(u, v, h), Vec3::ZERO, c))),
                );
                let spark = mix(light, WHITE, 0.59 * self.detail);
                let v = if side > 0. { 0.19 } else { 0.57 };
                b.quad(
                    at(0.017, v, 0.2),
                    at(0.064, v, 0.2),
                    at(0.064, v + 0.24, 0.2),
                    at(0.017, v + 0.24, 0.2),
                    spark,
                );
            }
        }
    }

    pub fn draw(&self, b: &mut Batch) {
        let glass = self.lane % 2 == 1;
        let floor = self.floor;
        let panel = mix(floor, self.tint, 0.063 + 0.065 * self.pulse);
        let shadow = mix(floor, JOINT, 0.84);
        let rim = mix(floor, self.tint, 0.41);
        let shine = mix(self.lamp, 0xdbeaff, 0.63);
        let d = self.detail;
        // The narrow end of the tunnel only needs the tinted silhouettes.
        if self.relief < 0.005 {
            let wash = if glass {
                mix(floor, JOINT, 0.48)
            } else {
                panel
            };
            let lip = mix(wash, rim, 0.71);
            b.grid(
                3,
                2,
                [0., 0.99].into_iter().flat_map(|v| {
                    [
                        (self.at(0., v, 0.), Vec3::ZERO, lip),
                        (self.at(0.15, v, 0.), Vec3::ZERO, wash),
                        (self.at(1., v, 0.), Vec3::ZERO, shadow),
                    ]
                }),
            );
            return;
        }

        self.collar(b, shadow, mix(floor, rim, self.relief));
        let lip = mix(panel, mix(0x40538a, self.tint, 0.32), self.relief);
        let skirt = mix(shadow, panel, 0.55);
        if glass {
            // Recess the observation windows behind a polished octagonal frame.
            let face = [
                (0.22, 0.075),
                (0.78, 0.075),
                (0.885, 0.131),
                (0.885, 0.856),
                (0.78, 0.925),
                (0.22, 0.925),
                (0.115, 0.856),
                (0.115, 0.131),
            ];
            let outer = [
                (0., 0.006),
                (1., 0.006),
                (1., 0.065),
                (1., 0.935),
                (1., 0.994),
                (0., 0.994),
                (0., 0.935),
                (0., 0.065),
            ];
            let depth = -0.25;
            let rows = (0..=8).flat_map(|i| {
                let j = i % 8;
                let (x, y) = face[j];
                // Open gradually from a dark seam below the far arch.
                let x = 0.5 + (x - 0.5) * smooth(self.relief * 1.45);
                let (s, t) = outer[j];
                let factor = [0.92, 0.65, 0.74, 0.41, 0.13, 0.3, 0.84, 1.0][j];
                let ledge = mix(skirt, lip, factor * 0.72);
                let wall = mix(shadow, rim, (1. - factor) * 0.67);
                [
                    (self.at(s, t, 0.), Vec3::ZERO, shadow),
                    (
                        self.at(s + (x - s) * 0.61, t + (y - t) * 0.61, 0.128),
                        Vec3::ZERO,
                        ledge,
                    ),
                    (self.at(x, y, 0.128), Vec3::ZERO, mix(ledge, shadow, 0.32)),
                    (self.at(x, y, depth), Vec3::ZERO, wall),
                ]
            });
            b.grid(4, 9, rows);
        } else {
            // A single folded profile across the opaque decks. Share the
            // middle vertices between the brushed face and its bevels.
            let profile = [
                (0., 0., shadow),
                (0.061, 0.114, lip),
                (0.12, 0.114, skirt),
                (0.145, 0.035, mix(panel, self.tint, 0.12)),
                (0.855, 0.035, shadow),
                (0.88, 0.114, mix(skirt, lip, 0.46)),
                (0.939, 0.114, skirt),
                (1., 0., shadow),
            ];
            b.grid(
                profile.len(),
                2,
                [0.008, 0.988].into_iter().flat_map(|v| {
                    profile.map(|(u, h, c)| (self.at(u, v, h), Vec3::ZERO, mix(c, JOINT, 0.38 * v)))
                }),
            );
        }
        if d <= 0. {
            return;
        }
        // Recessed strips of glass are edged in the local spectral color.
        let hot = mix(lip, shine, d * 0.93);
        let low = mix(skirt, self.lamp, d * 0.37);
        if glass {
            for sign in [1., -1.] {
                let u = 0.5 + sign * 0.396;
                self.strip(b, [u, u + sign * 0.029], [0.135, 0.851], 0.142, low);
            }
            // Slanted reflections sit on the glass several centimetres
            // behind the lip, so the frame clips them as the camera rolls.
            let slope = if self.lane % 4 == 1 { 0.19 } else { -0.19 };
            for (y, w, strength) in [(0.46, 0.115, 0.115), (0.59, 0.022, 0.15)] {
                let extent = self.along * w;
                b.glow_strip(
                    [0.11, 0.89].into_iter().map(|u| {
                        let p = self.at(u, y + slope * (u - 0.5), -0.058);
                        (p, extent, mix(ICE, self.tint, 0.32), 0.)
                    }),
                    strength * d,
                );
            }
            // Three narrow latches along the short side of the window.
            for u in [0.26, 0.425, 0.59] {
                self.strip(
                    b,
                    [u, u + 0.133],
                    [0.921, 0.949],
                    0.158,
                    mix(skirt, hot, d * 0.81),
                );
            }
            return;
        }

        // A dark socket carries a bright bar and separate status lights.
        self.strip(
            b,
            [0.206, 0.794],
            [0.144, 0.223],
            0.052,
            mix(panel, shadow, d),
        );
        self.strip(b, [0.24, 0.76], [0.162, 0.198], 0.060, mix(panel, hot, d));
        let pos = self.at(0.5, 0.18, 0.185);
        b.glow(pos, 0.81, self.tint, (0.32 + 0.28 * self.pulse) * d);
        if self.lane.is_multiple_of(4) {
            // A row of raised fins, silhouetted against the recessed slot.
            self.strip(
                b,
                [0.238, 0.762],
                [0.35, 0.79],
                0.047,
                mix(panel, shadow, d),
            );
            for k in 0..5 {
                let v = 0.372 + k as f32 * 0.08;
                gradient(
                    b,
                    [
                        self.at(0.256, v, 0.057),
                        self.at(0.744, v + 0.025, 0.057),
                        self.at(0.744, v + 0.077, 0.113),
                        self.at(0.256, v + 0.054, 0.113),
                    ],
                    [
                        skirt,
                        shadow,
                        mix(skirt, lip, d * 0.37),
                        mix(panel, mix(lip, STEEL, 0.49), d),
                    ],
                );
            }
        } else {
            // Two inset guides flank the bank of spectrum lamps.
            for u in [0.196, 0.78] {
                self.strip(b, [u, u + 0.024], [0.32, 0.84], 0.054, low);
            }
            let row = match (self.lane as i32 + self.beat).rem_euclid(4) {
                0 => [0.24, 0.31, 0.42, 0.31, 0.21],
                1 => [0.20, 0.25, 0.35, 0.41, 0.24],
                2 => [0.37, 0.41, 0.30, 0.26, 0.20],
                _ => [0.25, 0.38, 0.26, 0.34, 0.24],
            };
            for (i, w) in row.into_iter().enumerate() {
                let v = 0.41 + i as f32 * 0.062;
                let half = w * (0.42 + 0.10 * self.pulse) * d;
                self.strip(
                    b,
                    [0.5 - half, 0.5 + half],
                    [v, v + 0.032],
                    0.059,
                    mix(panel, self.lamp, d * 0.85),
                );
            }
        }
        if d > 0.18 {
            for u in [0.178, 0.77] {
                self.strip(b, [u, u + 0.054], [0.826, 0.851], 0.051, low);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_bays_share_their_seam_and_only_offscreen_bays_are_culled() {
        let mut bay = Bay {
            start: vec3(0., 0., -6.),
            along: -Vec3::Z * SPACING,
            left: radial(-0.5),
            across: radial(0.5) - radial(-0.5),
            radius: 4.27,
            gap: 0.038,
            floor: 0,
            tint: 0,
            lamp: 0,
            relief: 1.,
            detail: 1.,
            pulse: 0.,
            lane: 0,
            beat: 0,
        };
        let ends = [bay.at(0., 1., 0.), bay.at(1., 1., 0.)];
        bay.start += bay.along;
        for (i, p) in ends.into_iter().enumerate() {
            assert!(bay.at(i as f32, 0., 0.).distance(p) < 1e-5);
        }
        for aspect in [1., 4. / 3., 16. / 9.] {
            let camera = Mat4::perspective_rh_gl(65_f32.to_radians(), aspect, 0.065, 340.);
            bay.start = vec3(0., 0., -6.);
            assert!(bay.visible(camera));
            bay.start = vec3(0., 0., -1.);
            // The near edge is out of frame but the far lip is visible.
            assert!(bay.visible(camera));
            bay.start = vec3(0., 0., 3.);
            assert!(!bay.visible(camera));
            bay.start = vec3(90., 0., -6.);
            assert!(!bay.visible(camera));
        }
    }
}
