//! `EndCrystalRenderer`: the crystal's bob and the poses of its base, glass
//! and cube, as 1.21.1 renders them directly in `render`. There is no
//! `EndCrystalModel` in 1.21.1 and no `ModelPart.rotateBy`: both are 1.21.2,
//! where the renderer became a model with `setupAnim`.
use crate::mobs::{anim::Poses, Part};
use horizon_core::geometry::trig::Mth;

/// `EndCrystalRenderer.getY`: the crystal's bob below its resting height.
pub fn y(age: f32) -> f32 {
    let hh = (age * 0.2).msin() / 2.0 + 0.5;
    (hh * hh + hh) * 0.4 - 1.4
}

/// `EndCrystalRenderer.render`'s poses for the flat 1.21.1 layer (`glass`,
/// `cube` and `base` are root children): the base shown or not, the glass
/// raised by half the bob and turned, the cube turned again at 0.875 scale.
///
/// `render` drives the `PoseStack` itself: `scale(2)`, `translate(0, -0.5,
/// 0)` (both applied by the caller), then `translate(0, 1.5 + getY / 2, 0)`,
/// `mulPose(Y(g))`, `mulPose(tilt)` and the glass; `scale(0.875)`,
/// `mulPose(tilt)`, `mulPose(Y(g))` and the glass again (the inner glass);
/// `scale(0.875)` once more, `mulPose(tilt)`, `mulPose(Y(g))` and the cube,
/// where `g = age * 3` degrees and `tilt` is 60 degrees about
/// `(sin 45, 0, sin 45)`. The uniform 0.875 scales commute with the
/// rotations, so the cube's total scale is 0.875^2 and its rotation the
/// six-factor product below. One `Poses` draws each part once, so the inner
/// glass's second draw is not expressible here (defect 97: it needs a second
/// draw of the glass in the caller).
pub fn poses(model: &Part, age: f32, show_bottom: bool) -> Poses {
    let mut poses = Poses::new(model);
    poses.visible("base", show_bottom);
    let speed = age * 3.0;
    let sin45 = std::f32::consts::FRAC_PI_4.sin();
    let tilt = glam::Quat::from_axis_angle(
        glam::Vec3::new(sin45, 0.0, sin45),
        std::f32::consts::FRAC_PI_3,
    );
    let spin = glam::Quat::from_rotation_y(speed.to_radians());
    // `translate(0, 1.5 + getY / 2, 0)`, in model pixels.
    let lift = 24.0 + y(age) * 16.0 / 2.0;
    set_pose(&mut poses, "glass", lift, spin * tilt, 1.0);
    // `Y(g) * tilt * scale(0.875) * tilt * Y(g) * scale(0.875) * tilt * Y(g)`.
    set_pose(
        &mut poses,
        "cube",
        lift,
        spin * tilt * tilt * spin * tilt * spin,
        0.875 * 0.875,
    );
    poses
}

/// A part's pose: its Y offset in model pixels, its rotation as ZYX euler
/// angles (as `ModelPart.translateAndRotate` composes them), its uniform scale.
fn set_pose(poses: &mut Poses, part: &str, y: f32, rotation: glam::Quat, scale: f32) {
    let (z, y_rot, x) = rotation.to_euler(glam::EulerRot::ZYX);
    let pose = poses.get(part);
    pose[1] = y;
    pose[3] = x;
    pose[4] = y_rot;
    pose[5] = z;
    pose[6] = scale;
    pose[7] = scale;
    pose[8] = scale;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_model() -> Part {
        let part = |name: &str| Part {
            name: name.to_owned(),
            pose: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            polygons: Vec::new(),
            children: Vec::new(),
        };
        Part {
            name: "root".to_owned(),
            pose: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            polygons: Vec::new(),
            children: vec![part("glass"), part("cube"), part("base")],
        }
    }

    /// A part's matrix under the identity base, as `mobs::render::draw`
    /// composes it from the pose (`translate`, `rotate ZYX`, `scale`).
    fn matrix(poses: &Poses, part: &Part) -> glam::Mat4 {
        let p = poses.pose(part);
        glam::Mat4::from_translation(glam::Vec3::new(p[0], p[1], p[2]) / 16.0)
            * glam::Mat4::from_quat(glam::Quat::from_euler(
                glam::EulerRot::ZYX,
                p[5],
                p[4],
                p[3],
            ))
            * glam::Mat4::from_scale(glam::Vec3::new(p[6], p[7], p[8]))
    }

    fn assert_matrices(a: glam::Mat4, b: glam::Mat4, age: f32, what: &str) {
        for (i, (x, y)) in a
            .to_cols_array()
            .iter()
            .zip(b.to_cols_array().iter())
            .enumerate()
        {
            assert!((x - y).abs() < 1e-5, "{what} age {age} col {i}: {x} != {y}");
        }
    }

    #[test]
    fn get_y_matches_vanilla() {
        // `getY`: `Mth.sin(age * 0.2) / 2 + 0.5`, squared-plus-itself, `* 0.4 - 1.4`.
        for age in [0.0f32, 1.0, 10.0, 57.3, 123.5, 91234.5] {
            let hh = (f64::from(age) * 0.2).sin() / 2.0 + 0.5;
            let expected = ((hh * hh + hh) * 0.4 - 1.4) as f32;
            assert!(
                (y(age) - expected).abs() < 1e-6,
                "age {age}: {} != {expected}",
                y(age)
            );
        }
    }

    #[test]
    fn poses_match_the_1_21_1_render_chain() {
        // `EndCrystalRenderer.render`'s `PoseStack` chain, built directly.
        for age in [0.0f32, 10.0, 57.3, 123.5, 33.3, 91234.5] {
            let model = flat_model();
            let poses = poses(&model, age, true);
            let sin45 = std::f32::consts::FRAC_PI_4.sin();
            let tilt = glam::Mat4::from_quat(glam::Quat::from_axis_angle(
                glam::Vec3::new(sin45, 0.0, sin45),
                std::f32::consts::FRAC_PI_3,
            ));
            let spin = glam::Mat4::from_rotation_y((age * 3.0).to_radians());
            let lift = glam::Mat4::from_translation(glam::Vec3::new(0.0, 1.5 + y(age) / 2.0, 0.0));
            let scale = glam::Mat4::from_scale(glam::Vec3::splat(0.875));
            let glass = model.children.iter().find(|p| p.name == "glass").unwrap();
            let cube = model.children.iter().find(|p| p.name == "cube").unwrap();
            assert_matrices(matrix(&poses, glass), lift * spin * tilt, age, "glass");
            assert_matrices(
                matrix(&poses, cube),
                lift * spin * tilt * scale * tilt * spin * scale * tilt * spin,
                age,
                "cube",
            );
            assert!(!poses.is_hidden_named("base"));
        }
        assert!(poses(&flat_model(), 0.0, false).is_hidden_named("base"));
    }
}
