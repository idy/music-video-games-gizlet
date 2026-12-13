//! Each material uses the same 32 meridians. Switching state moves the
//! surface itself, including its normals. The four rest meshes are built
//! once, before the first frame. +Z is the back of a running character.
use super::*;
use crate::stage::Surface;
use std::sync::OnceLock;

const SECTORS: usize = 32;
const ROWS: usize = 17;
const STRIDE: usize = SECTORS + 1;
#[derive(Clone, Copy)]
struct Point {
    pos: Vec3,
    n: Vec3,
    color: u32,
}
fn cloud_sdf(p: Vec3) -> f32 {
    // The top billows into three lobes. A flatter base catches warm light
    // from below. Smooth unions avoid seams between the bubbles of steam.
    let p = p * vec3(1., 1., 1.14);
    let mut d = p.length() - 0.56;
    for (x, y, r) in [
        (-0.73, -0.067, 0.423),
        (0.77, -0.083, 0.39),
        (-0.135, 0.344, 0.548),
        (0.46, 0.194, 0.357),
        (-0.395, -0.19, 0.379),
        (0.36, -0.205, 0.368),
        (0., -0.26, 0.404),
    ] {
        let q = (p - vec3(x, y, 0.)).length() - r;
        let h = (0.061 - (d - q).abs()).max(0.);
        d = d.min(q) - h * h / (4. * 0.061);
    }
    d
}

fn surface(form: usize, row: usize, dir: Vec3, around: Vec3) -> Vec3 {
    match form {
        ICE => {
            let cube = dir / dir.abs().max_element();
            let inner = cube.clamp(Vec3::splat(-0.715), Vec3::splat(0.715));
            let rounded = inner + (cube - inner).normalize_or_zero() * 0.285;
            rounded * vec3(0.798, 0.733, 0.695)
        }
        WATER => {
            // A broad belly, pinched neck and swept point which bends backwards.
            let (radius, y) = [
                (0., -0.76),
                (0.235, -0.743),
                (0.445, -0.666),
                (0.619, -0.54),
                (0.731, -0.367),
                (0.78, -0.18),
                (0.776, 0.005),
                (0.721, 0.182),
                (0.627, 0.343),
                (0.51, 0.488),
                (0.385, 0.624),
                (0.27, 0.747),
                (0.171, 0.865),
                (0.096, 0.968),
                (0.05, 1.05),
                (0.023, 1.11),
                (0., 1.16),
            ][row];
            let tip = smooth((y - 0.32) / 0.92);
            around * vec3(radius, 0., radius * 0.93) + vec3(-0.255 * tip, y, 0.281 * tip)
        }
        VAPOR => {
            let mut low = 0.;
            let mut high = 1.32;
            for _ in 0..12 {
                let r = (low + high) * 0.5;
                if cloud_sdf(dir * r) < 0. {
                    low = r
                } else {
                    high = r
                }
            }
            dir * ((low + high) * 0.5)
        }
        _ => dir * 0.786,
    }
}
fn bake(form: usize) -> Vec<Point> {
    let mut mesh = Vec::with_capacity(ROWS * STRIDE);
    for row in 0..ROWS {
        let (sy, cy) = (PI * (row as f32 / (ROWS - 1) as f32 - 0.5)).sin_cos();
        for i in 0..=SECTORS {
            let (x, z) = (TAU * (i % SECTORS) as f32 / SECTORS as f32).sin_cos();
            let around = vec3(x, 0., z);
            let dir = if row == 0 {
                -Vec3::Y
            } else if row == ROWS - 1 {
                Vec3::Y
            } else {
                around * cy + Vec3::Y * sy
            };
            mesh.push(Point {
                pos: surface(form, row, dir, around),
                n: dir,
                color: 0,
            });
        }
    }
    for j in 0..ROWS {
        for i in 0..=SECTORS {
            let id = j * STRIDE + i;
            let p = mesh[id].pos;
            let n = if j == 0 || j == ROWS - 1 {
                mesh[id].n
            } else {
                let dx = mesh[j * STRIDE + (i + 1) % SECTORS].pos
                    - mesh[j * STRIDE + (i + SECTORS - 1) % SECTORS].pos;
                let dy = mesh[id + STRIDE].pos - mesh[id - STRIDE].pos;
                dx.cross(dy).normalize_or_zero()
            };
            let ramp =
                |low, mid, hi, y: f32| mix(mix(low, mid, smooth(y + 0.8)), hi, smooth(y * 1.48));
            let color = match form {
                ICE => ramp(0x1460dd, 0x3eaaff, 0xaffaff, p.y + 0.09 * n.y + 0.046 * p.x),
                WATER => ramp(0x028ada, 0x04dbb7, 0x6effea, p.y + 0.104 * n.y),
                VAPOR => ramp(
                    0xffac42,
                    0xffe399,
                    0xfffee8,
                    p.y + 0.265 * n.y + 0.064 * n.x,
                ),
                _ => ramp(0x42139d, 0x8622f2, 0xff59e0, p.y + 0.13 * n.y),
            };
            mesh[id] = Point { pos: p, n, color };
        }
    }
    mesh
}

static MESH: OnceLock<[Vec<Point>; 4]> = OnceLock::new();
fn meshes() -> &'static [Vec<Point>; 4] {
    MESH.get_or_init(|| [ICE, WATER, VAPOR, PLASMA].map(bake))
}
pub(super) fn prepare() {
    let _ = meshes();
}

impl Avatar {
    pub(super) fn skin(&self, b: &mut Batch, body: Node) {
        let [current, previous] = [self.form, self.previous].map(|i| &meshes()[i]);
        let u = self.transition;
        let inv = body.s.recip();
        let rotation = glam::Mat3::from_quat(body.q);
        let draw = |v: Point| {
            let color = if self.partner {
                mix(
                    mix(0xf27321, 0xffce3f, smooth(v.pos.y + 0.69)),
                    0xfff9bf,
                    smooth(v.pos.y * 1.45),
                )
            } else {
                v.color
            };
            (
                body.p + rotation * (body.s * v.pos),
                rotation * (inv * v.n).normalize_or_zero(),
                color,
            )
        };
        let material = if self.form == VAPOR {
            Surface::Cloud
        } else if self.form == PLASMA {
            Surface::Charged
        } else {
            Surface::Glass
        };
        if u >= 1. || self.form == self.previous {
            b.coated_grid(material, STRIDE, ROWS, current.iter().copied().map(draw));
        } else {
            b.coated_grid(
                material,
                STRIDE,
                ROWS,
                previous.iter().zip(current).map(|(a, c)| {
                    draw(Point {
                        pos: a.pos.lerp(c.pos, u),
                        n: a.n.lerp(c.n, u),
                        color: mix(a.color, c.color, u),
                    })
                }),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_shapes_have_real_volume_and_distinct_profiles() {
        let mut widths = Vec::new();
        for grid in meshes() {
            assert_eq!(grid.len(), STRIDE * ROWS);
            let mut signature = Vec::new();
            for ring in grid.chunks(STRIDE) {
                assert_eq!(ring[0].pos, ring[SECTORS].pos);
                for v in ring {
                    assert!(v.n.is_normalized() && v.pos.is_finite());
                }
                signature.push((ring[SECTORS / 4].pos.x * 100.).round() as i32);
            }
            assert!(!widths.contains(&signature));
            widths.push(signature);
        }
        assert!(widths[ICE][11] > 72 && widths[WATER][11] < 32 && widths[VAPOR][8] > 100);
    }
    #[test]
    fn all_morph_pairs_have_finite_normals_and_watertight_seams() {
        for a in meshes() {
            for b in meshes() {
                for (p, q) in a.iter().zip(b) {
                    assert!(p.n.dot(q.n) > -0.99);
                    assert!(p.pos.lerp(q.pos, 0.5).length() > 0.37);
                }
            }
        }
    }
}
