//! Vanilla 26.3 MeshData.SortState / VertexSorting.byDistance.
//! Keep vertex order intact; only the quad indices change as the camera moves.

/// MeshData.decodeQuadCentroids uses the opposite corners, not all four vertices.
pub fn quad_center(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| (a[i] + b[i]) / 2.0)
}

#[derive(Default)]
pub struct Sorter {
    order: Vec<(u32, f32)>,
    indices: Vec<u32>,
}

impl Sorter {
    pub fn sort(&mut self, centers: &[[f32; 3]], camera: [f32; 3]) -> &[u32] {
        self.order.clear();
        self.order.extend(centers.iter().enumerate().map(|(i, c)| {
            let [x, y, z] = std::array::from_fn(|j| camera[j] - c[j]);
            (i as u32, x * x + y * y + z * z)
        }));
        // VertexSorting uses a stable merge sort, preserving mesh order for ties.
        self.order.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.indices.clear();
        for &(quad, _) in &self.order {
            let v = quad * 4;
            self.indices.extend([v, v + 1, v + 2, v + 2, v + 3, v]);
        }
        &self.indices
    }
}

pub struct SortState {
    centers: Vec<[f32; 3]>,
    /// (Camera block, camera section) of the last sort. `update_lod` only
    /// reads the block; `update` only reads the section.
    last: Option<([i32; 3], [i32; 3])>,
    /// Exact camera position of the last sort: re-sorting with an identical
    /// camera reproduces identical indices, so that call is skipped outright.
    last_camera: Option<[f64; 3]>,
}

impl SortState {
    pub fn new(centers: Vec<[f32; 3]>) -> Self {
        Self {
            centers,
            last: None,
            last_camera: None,
        }
    }

    pub fn is_sorted(&self) -> bool {
        self.last.is_some()
    }

    /// Large tiles cannot use the section viewpoint shortcut: the camera may
    /// cross a quad's plane while remaining on the same side of the first 16³.
    pub fn update_lod<'a>(
        &mut self,
        camera: [f64; 3],
        origin: [i32; 3],
        sorter: &'a mut Sorter,
    ) -> Option<&'a [u32]> {
        let block = camera.map(|v| v.floor() as i32);
        if self.last.is_some_and(|(last, _)| last == block) {
            return None;
        }
        self.last = Some((block, block.map(|v| v >> 4)));
        Some(sorter.sort(
            &self.centers,
            std::array::from_fn(|i| (camera[i] - f64::from(origin[i])) as f32),
        ))
    }

    /// 1.21.1 `LevelRenderer` re-sorts a section when the camera crossed a
    /// section boundary, or the section is axis-aligned with the camera
    /// section (`RenderSection.isAxisAlignedWith`: the camera section
    /// equals the section's on any axis); otherwise the old order stands.
    /// There is no `TranslucencyPointOfView` in 1.21.1: the clamped
    /// point-of-view dedup (diagonal views keep their order until the
    /// point of view changes) is 1.21.2's (`ResortTransparencyTask.doTask`
    /// + `scheduleTranslucentSectionResort`), and it would also keep a
    /// stale order when the camera moves two or more sections away on a
    /// diagonal, or within one block of an axis-aligned view. A camera
    /// that has not moved at all re-sorts to identical indices, so that
    /// call is skipped outright.
    pub fn update<'a>(
        &mut self,
        camera: [f64; 3],
        origin: [i32; 3],
        sorter: &'a mut Sorter,
    ) -> Option<&'a [u32]> {
        if self.last_camera == Some(camera) {
            return None;
        }
        let block = camera.map(|v| v.floor() as i32);
        let section = block.map(|v| v >> 4);
        let origin_section = origin.map(|v| v >> 4);
        let aligned = section
            .iter()
            .zip(origin_section.iter())
            .any(|(a, b)| a == b);
        if let Some((_, last_section)) = self.last
            && last_section == section
            && !aligned
        {
            return None;
        }
        self.last = Some((block, section));
        self.last_camera = Some(camera);
        Some(sorter.sort(
            &self.centers,
            std::array::from_fn(|i| (camera[i] - f64::from(origin[i])) as f32),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_distances_keep_mesh_order_and_triangle_winding() {
        let mut sorter = Sorter::default();
        assert_eq!(
            sorter.sort(
                &[[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [4.0, 0.0, 0.0]],
                [0.0; 3]
            ),
            &[8, 9, 10, 10, 11, 8, 0, 1, 2, 2, 3, 0, 4, 5, 6, 6, 7, 4]
        );
        assert!(sorter.sort(&[], [0.0; 3]).is_empty());
    }

    #[test]
    fn movement_reverses_faces_without_moving_vertices() {
        let centers = [[0.5, 0.5, 0.0], [0.5, 0.5, 1.0]];
        let mut sorter = Sorter::default();
        assert_eq!(sorter.sort(&centers, [0.5, 0.5, -2.0])[0], 4);
        assert_eq!(sorter.sort(&centers, [0.5, 0.5, 3.0])[0], 0);
    }

    /// 1.21.1: the camera sits in the section itself, so the view is
    /// axis-aligned and every move re-sorts; only a camera that has not
    /// moved at all skips the upload. Negative and far-from-origin
    /// coordinates still floor and shift correctly.
    #[test]
    fn cached_viewpoint_handles_negative_and_large_coordinates() {
        let origin = [-30_000_000, -64, 30_000_000];
        let mut state = SortState::new(vec![[0.5; 3]]);
        let mut sorter = Sorter::default();
        let camera = [-29_999_999.5, -63.5, 30_000_000.5];
        assert!(state.update(camera, origin, &mut sorter).is_some());
        assert!(state.update(camera, origin, &mut sorter).is_none());
        assert!(
            state
                .update([-29_999_999.1, -63.1, 30_000_000.9], origin, &mut sorter)
                .is_some()
        );
        assert!(
            state
                .update([-29_999_998.9, -63.1, 30_000_000.9], origin, &mut sorter)
                .is_some()
        );
    }

    /// 1.21.1 `LevelRenderer`: a diagonal view keeps its order while the
    /// camera stays in one section, but a section-boundary crossing
    /// re-sorts even when the 1.21.2 point of view (clamped to -1..1)
    /// would not have changed.
    #[test]
    fn diagonal_views_keep_order_until_the_camera_section_changes() {
        let origin = [0; 3];
        let mut state = SortState::new(vec![[0.5; 3]]);
        let mut sorter = Sorter::default();
        // Camera in section (1, 1, 1): diagonal to the section at the origin.
        let camera = [20.5, 20.5, 20.5];
        assert!(state.update(camera, origin, &mut sorter).is_some());
        assert!(state.update(camera, origin, &mut sorter).is_none());
        // Sub-block movement in a diagonal view: still no resort.
        assert!(
            state
                .update([21.5, 20.5, 20.5], origin, &mut sorter)
                .is_none()
        );
        // Crossing a block boundary inside the same section: still diagonal.
        assert!(
            state
                .update([31.5, 20.5, 20.5], origin, &mut sorter)
                .is_none()
        );
        // Crossing a section boundary: the order is rebuilt.
        assert!(
            state
                .update([36.5, 20.5, 20.5], origin, &mut sorter)
                .is_some()
        );
    }

    /// 1.21.1 re-sorts an axis-aligned section on every camera move, even
    /// inside one block: the sort key is the exact camera position, so two
    /// quads can swap order without the camera crossing a block boundary.
    /// (1.21.2's point-of-view dedup would have kept the stale order here.)
    #[test]
    fn aligned_views_resort_on_sub_block_movement() {
        let origin = [0; 3];
        let mut state = SortState::new(vec![[0.5, 0.5, -0.6], [0.5, 0.5, 0.2]]);
        let mut sorter = Sorter::default();
        // Camera in the same section as the quads: axis-aligned on all axes.
        let first = state.update([0.5, 0.5, -0.9], origin, &mut sorter).unwrap();
        assert_eq!(first[0], 4, "farther quad (z=0.2) first");
        // The camera has not moved: identical indices, no upload.
        assert!(
            state
                .update([0.5, 0.5, -0.9], origin, &mut sorter)
                .is_none()
        );
        // Still inside block -1, but past the midpoint between the quads:
        // the order flips, so the section must be re-sorted.
        let second = state.update([0.5, 0.5, -0.1], origin, &mut sorter).unwrap();
        assert_eq!(second[0], 0, "nearer quad (z=-0.6) first");
    }
    #[test]
    fn large_tiles_resort_inside_the_same_section_viewpoint() {
        let mut state = SortState::new(vec![[32.0, 0.0, 0.0], [96.0, 0.0, 0.0]]);
        let mut sorter = Sorter::default();
        assert_eq!(
            state
                .update_lod([48.0, 20.0, 20.0], [0; 3], &mut sorter)
                .unwrap()[0],
            4
        );
        assert!(
            state
                .update_lod([48.5, 20.0, 20.0], [0; 3], &mut sorter)
                .is_none()
        );
        // Both views have positive x/y/z signs relative to the first section,
        // so the section-sized shortcut would incorrectly keep the old order.
        assert_eq!(
            state
                .update_lod([80.0, 20.0, 20.0], [0; 3], &mut sorter)
                .unwrap()[0],
            0
        );
    }
}
