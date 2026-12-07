//! The world border wall (1.21.1: `LevelRenderer.renderWorldBorder` —
//! 1.21.2 extracted it into `WorldBorderRenderer` with no behaviour
//! change): which border the camera is near, the wall's fade and status
//! colour, the cached vertex buffer of the four walls, the scrolling
//! texture transform and which walls are drawn. Kept free of GPU types so
//! the parity fixture can compare every value with vanilla's renderer.
use crate::worldborder::{WorldBorder, jclamp, jmax, jmin, status_color};

/// `LevelRenderer.renderWorldBorder` puts the walls exactly on the border
/// planes: there is no inset in 1.21.1 (no offset constant anywhere in the
/// method), so the buffer is built from the exact bounds.

/// `WorldBorderRenderState`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BorderRenderState {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
    /// `BorderStatus.getColor`, set only when the wall is visible.
    pub tint: u32,
    pub alpha: f64,
}
impl BorderRenderState {
    /// The four walls by distance from (x, z), nearest first (a stable sort
    /// of north, south, west, east), as `Direction.get2DDataValue` side
    /// indices and distances.
    pub fn closest_border(&self, x: f64, z: f64) -> [(usize, f64); 4] {
        let mut sides = [
            (2, z - self.min_z),
            (0, self.max_z - z),
            (1, x - self.min_x),
            (3, self.max_x - x),
        ];
        // Comparator.comparingDouble: Double.compare order, stable.
        sides.sort_by(|a, b| java_double_compare(a.1, b.1));
        sides
    }
}
/// `Double.compare`.
fn java_double_compare(a: f64, b: f64) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    if a < b {
        Less
    } else if a > b {
        Greater
    } else {
        let bits = |v: f64| {
            if v.is_nan() {
                0x7ff8_0000_0000_0000u64 as i64
            } else {
                v.to_bits() as i64
            }
        };
        bits(a).cmp(&bits(b))
    }
}

/// `LevelRenderer.renderWorldBorder`: the fade and status colour for this
/// frame.
pub fn extract(
    border: &WorldBorder,
    partial: f32,
    camera: [f64; 3],
    render_distance: f64,
    state: &mut BorderRenderState,
) {
    let [min_x, min_z, max_x, max_z] = border.bounds_at(partial);
    state.min_x = min_x;
    state.max_x = max_x;
    state.min_z = min_z;
    state.max_z = max_z;
    let (x, z) = (camera[0], camera[2]);
    // `renderWorldBorder` returns early only when the camera is deep inside
    // the border; outside it the wall is drawn at full fade — the distance
    // is negative out there, so `1.0 - distance / render_distance` is above
    // 1 and clamps to 1. There is no far-outside early-out in 1.21.1.
    let deep_inside = x < max_x - render_distance
        && x > min_x + render_distance
        && z < max_z - render_distance
        && z > min_z + render_distance;
    if !deep_inside {
        let alpha = 1.0 - border.distance(x, z) / render_distance;
        state.alpha = jclamp(horizon_core::jmath::pow(alpha, 4.0), 0.0, 1.0);
        state.tint = status_color(border.status());
    } else {
        state.alpha = 0.0;
    }
}

/// One `POSITION_TEX` vertex of the wall buffer: position relative to the
/// buffer origin and texture coordinates.
pub type BorderVertex = [f32; 5];

/// What the per-frame part of `renderWorldBorder` writes: the colour
/// modulator, the model offset of the buffer origin from the camera and
/// the texture matrix translation (both u and v).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderTransforms {
    pub color: [f32; 4],
    pub model_offset: [f32; 3],
    pub texture_offset: f32,
}

/// `WorldBorderRenderer`'s cached wall buffer.
#[derive(Clone, Debug)]
pub struct BorderRenderer {
    needs_rebuild: bool,
    /// Set when `prepare` rebuilt the buffer (cleared by [`Self::take_rebuilt`]).
    rebuilt: bool,
    last_min_x: f64,
    last_min_z: f64,
    last_border: [f64; 4],
    /// The camera, render distance and depth far the buffer was built for:
    /// 1.21.1 has no cached buffer — it emits the wall from the current
    /// camera every frame — so a moved camera rebuilds too, not just a
    /// moved border.
    last_camera: [f64; 3],
    last_render_distance: f64,
    last_depth_far: f32,
    /// Four quads: south, west, north, east (`get2DDataValue` order).
    pub vertices: [BorderVertex; 16],
}
impl Default for BorderRenderer {
    fn default() -> Self {
        Self {
            needs_rebuild: true,
            rebuilt: false,
            last_min_x: 0.0,
            last_min_z: 0.0,
            last_border: [0.0; 4],
            last_camera: [0.0; 3],
            last_render_distance: 0.0,
            last_depth_far: 0.0,
            vertices: [[0.0; 5]; 16],
        }
    }
}
/// `Mth.floor(double)`.
fn floor(v: f64) -> i32 {
    let i = v as i32;
    if v < f64::from(i) { i - 1 } else { i }
}
/// `Mth.ceil(double)`.
fn ceil(v: f64) -> i32 {
    let i = v as i32;
    if v > f64::from(i) { i + 1 } else { i }
}
/// `Mth.frac(double)`.
fn frac(v: f64) -> f64 {
    v - v.floor()
}
impl BorderRenderer {
    /// `invalidate`: rebuild on the next prepare (e.g. after a resource reload).
    pub fn invalidate(&mut self) {
        self.needs_rebuild = true;
    }
    /// `prepare`: rebuilds the buffer when the border or the camera moved;
    /// returns whether the wall is drawn this frame.
    pub fn prepare(
        &mut self,
        state: &BorderRenderState,
        camera: [f64; 3],
        render_distance: f64,
        depth_far: f32,
    ) -> bool {
        if state.alpha <= 0.0 {
            return false;
        }
        let half_height = depth_far;
        let v0 = (-frac(camera[1] * 0.5)) as f32;
        let v1 = v0 + half_height;
        let border = [state.min_x, state.min_z, state.max_x, state.max_z];
        // 1.21.1 has no cached buffer: it emits the wall from the current
        // camera every frame. Rebuild whenever any input the vertices depend
        // on changed — the border, the camera (the clamped ranges and the
        // texture's vertical phase track it) or the depth far.
        if self.needs_rebuild
            || border != self.last_border
            || camera != self.last_camera
            || render_distance != self.last_render_distance
            || depth_far != self.last_depth_far
        {
            self.rebuild(
                state,
                render_distance,
                camera[2],
                camera[0],
                half_height,
                v1,
                v0,
            );
            self.last_camera = camera;
            self.last_render_distance = render_distance;
            self.last_depth_far = depth_far;
        }
        true
    }
    /// The wall buffer, rebuilt from the current camera and border.
    #[allow(clippy::too_many_arguments)]
    fn rebuild(
        &mut self,
        state: &BorderRenderState,
        render_distance: f64,
        camera_z: f64,
        camera_x: f64,
        h: f32,
        v1: f32,
        v0: f32,
    ) {
        let border_min_x = state.min_x;
        let border_max_x = state.max_x;
        let border_min_z = state.min_z;
        let border_max_z = state.max_z;
        let min_z = jmax(f64::from(floor(camera_z - render_distance)), border_min_z);
        let max_z = jmin(f64::from(ceil(camera_z + render_distance)), border_max_z);
        let u0z = (floor(min_z) & 1) as f32 * 0.5;
        let u1z = (max_z - min_z) as f32 / 2.0;
        let min_x = jmax(f64::from(floor(camera_x - render_distance)), border_min_x);
        let max_x = jmin(f64::from(ceil(camera_x + render_distance)), border_max_x);
        let u0x = (floor(min_x) & 1) as f32 * 0.5;
        let u1x = (max_x - min_x) as f32 / 2.0;
        let (dx, dz) = ((max_x - min_x) as f32, (max_z - min_z) as f32);
        let south = (border_max_z - min_z) as f32;
        let east = (border_max_x - min_x) as f32;
        self.vertices = [
            [0.0, -h, south, u0x, v1],
            [dx, -h, south, u1x + u0x, v1],
            [dx, h, south, u1x + u0x, v0],
            [0.0, h, south, u0x, v0],
            [0.0, -h, 0.0, u0z, v1],
            [0.0, -h, dz, u1z + u0z, v1],
            [0.0, h, dz, u1z + u0z, v0],
            [0.0, h, 0.0, u0z, v0],
            [dx, -h, 0.0, u0x, v1],
            [0.0, -h, 0.0, u1x + u0x, v1],
            [0.0, h, 0.0, u1x + u0x, v0],
            [dx, h, 0.0, u0x, v0],
            [east, -h, dz, u0z, v1],
            [east, -h, 0.0, u1z + u0z, v1],
            [east, h, 0.0, u1z + u0z, v0],
            [east, h, dz, u0z, v0],
        ];
        self.last_border = [state.min_x, state.min_z, state.max_x, state.max_z];
        self.last_min_x = min_x;
        self.last_min_z = min_z;
        self.needs_rebuild = false;
        self.rebuilt = true;
    }
    /// Whether the buffer was rebuilt since the last call (it must be
    /// uploaded again).
    pub fn take_rebuilt(&mut self) -> bool {
        std::mem::take(&mut self.rebuilt)
    }
    /// The colour, model offset and texture scroll at `Util.getMillis()` =
    /// `millis`.
    pub fn transforms(
        &self,
        state: &BorderRenderState,
        camera: [f64; 3],
        millis: i64,
    ) -> BorderTransforms {
        let channel = |shift: u32| ((state.tint >> shift) & 0xFF) as f32 / 255.0;
        let offset = (millis % 3000) as f32 / 3000.0;
        BorderTransforms {
            color: [channel(16), channel(8), channel(0), state.alpha as f32],
            model_offset: [
                (self.last_min_x - camera[0]) as f32,
                // 1.21.1 centres the wall on the camera height (its vertices
                // are `±depthFar` around the camera), so the buffer's height
                // origin is the camera and the y offset is zero — not
                // `-camera.y`, which would centre the wall on world y = 0.
                0.0,
                (self.last_min_z - camera[2]) as f32,
            ],
            texture_offset: offset,
        }
    }
    /// The walls to draw, nearest first, as side indices into
    /// [`Self::vertices`] (four vertices each). A wall is drawn only when the
    /// camera's render-distance window overlaps the border along it —
    /// `renderWorldBorder` emits a wall's quads only while its clamped range
    /// is non-empty — so a camera far outside on one axis draws just the wall
    /// it faces, and one far outside on both axes draws none.
    pub fn sides(state: &BorderRenderState, camera: [f64; 3], render_distance: f64) -> Vec<usize> {
        let (x, z) = (camera[0], camera[2]);
        let z_lo = jmax(f64::from(floor(z - render_distance)), state.min_z);
        let z_hi = jmin(f64::from(ceil(z + render_distance)), state.max_z);
        let x_lo = jmax(f64::from(floor(x - render_distance)), state.min_x);
        let x_hi = jmin(f64::from(ceil(x + render_distance)), state.max_x);
        // South (0) and north (2) run along x, west (1) and east (3) along z.
        let overlaps = |side: usize| match side {
            0 | 2 => x_lo < x_hi,
            _ => z_lo < z_hi,
        };
        state
            .closest_border(x, z)
            .into_iter()
            .filter(|&(side, d)| d < render_distance && overlaps(side))
            .map(|(side, _)| side)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_wall_is_drawn_and_tinted() {
        let mut border = WorldBorder::default();
        border.set_size(100.0);
        let mut state = BorderRenderState::default();
        let camera = [40.0, 64.0, 0.0];
        extract(&border, 0.0, camera, 128.0, &mut state);
        assert!(state.alpha > 0.0);
        assert_eq!(state.tint, 0x20A0FF);
        let mut r = BorderRenderer::default();
        assert!(r.prepare(&state, camera, 128.0, 512.0));
        // East wall first (10 blocks away), then north and south, then west.
        assert_eq!(
            BorderRenderer::sides(&state, camera, 128.0),
            vec![3, 2, 0, 1]
        );
        let t = r.transforms(&state, camera, 4500);
        assert_eq!(t.texture_offset, 0.5);
        // Far inside a huge border, nothing is drawn.
        border.set_size(10_000.0);
        extract(&border, 0.0, camera, 128.0, &mut state);
        assert_eq!(state.alpha, 0.0);
        assert!(!r.prepare(&state, camera, 128.0, 512.0));
    }

    /// 1.21.1 has no far-outside early-out: east of the border the wall is
    /// drawn at full fade, and it sits exactly on the border plane.
    #[test]
    fn far_outside_one_axis_draws_the_facing_wall_at_full_fade() {
        let mut border = WorldBorder::default();
        border.set_size(100.0); // bounds -50..50
        let mut state = BorderRenderState::default();
        // 256 blocks east of the east wall, level with the border in z.
        let camera = [306.0, 64.0, 0.0];
        extract(&border, 0.0, camera, 128.0, &mut state);
        assert_eq!(state.alpha, 1.0);
        assert_eq!(state.tint, 0x20A0FF);
        let mut r = BorderRenderer::default();
        assert!(r.prepare(&state, camera, 128.0, 512.0));
        // Only the east wall (side 3): the north/south walls' along-ranges
        // are empty this far out.
        assert_eq!(BorderRenderer::sides(&state, camera, 128.0), vec![3]);
        let t = r.transforms(&state, camera, 0);
        // East wall, camera-relative x: maxX - camera.x = -256, on the exact
        // border plane (no 0.01 inset), centred on the camera height.
        assert_eq!(r.vertices[12][0] + t.model_offset[0], -256.0);
        assert_eq!(r.vertices[12][1], -512.0);
        assert_eq!(r.vertices[14][1], 512.0);
        assert_eq!(t.model_offset[1], 0.0);
    }

    /// Far outside on both axes, no wall's range overlaps the camera window,
    /// so nothing is drawn — but the fade is still full (vanilla emits no
    /// quads rather than fading out).
    #[test]
    fn far_outside_both_axes_draws_no_wall() {
        let mut border = WorldBorder::default();
        border.set_size(100.0);
        let mut state = BorderRenderState::default();
        let camera = [306.0, 64.0, 306.0];
        extract(&border, 0.0, camera, 128.0, &mut state);
        assert_eq!(state.alpha, 1.0);
        let mut r = BorderRenderer::default();
        assert!(r.prepare(&state, camera, 128.0, 512.0));
        assert!(BorderRenderer::sides(&state, camera, 128.0).is_empty());
    }

    /// The walls sit exactly on the border planes and the wall is centred on
    /// the camera height, as `renderWorldBorder` emits them.
    #[test]
    fn walls_sit_on_the_border_planes_around_the_camera() {
        let mut border = WorldBorder::default();
        border.set_size(100.0);
        let mut state = BorderRenderState::default();
        let camera = [40.0, 64.0, 0.0];
        extract(&border, 0.0, camera, 128.0, &mut state);
        let mut r = BorderRenderer::default();
        assert!(r.prepare(&state, camera, 128.0, 512.0));
        let t = r.transforms(&state, camera, 0);
        // South wall at maxZ - camera.z = 50, east wall at maxX - camera.x = 10.
        assert_eq!(r.vertices[0][2] + t.model_offset[2], 50.0);
        assert_eq!(r.vertices[12][0] + t.model_offset[0], 10.0);
        assert_eq!(t.model_offset[1], 0.0);
    }

    /// 1.21.1 emits the wall from the current camera every frame: moving the
    /// camera one block up inside the same section must rebuild the buffer,
    /// or the texture's vertical phase goes stale.
    #[test]
    fn camera_move_within_a_section_rebuilds() {
        let mut border = WorldBorder::default();
        border.set_size(100.0);
        let mut state = BorderRenderState::default();
        let mut r = BorderRenderer::default();
        let camera = [40.0, 64.0, 0.0];
        extract(&border, 0.0, camera, 128.0, &mut state);
        assert!(r.prepare(&state, camera, 128.0, 512.0));
        assert!(r.take_rebuilt());
        assert_eq!(r.vertices[0][4], 512.0);
        let moved = [40.0, 65.0, 0.0];
        extract(&border, 0.0, moved, 128.0, &mut state);
        assert!(r.prepare(&state, moved, 128.0, 512.0));
        assert!(r.take_rebuilt());
        // v0 = -frac(65 * 0.5) = -0.5, so the top v is 511.5, not 512.
        assert_eq!(r.vertices[0][4], 511.5);
    }
}
