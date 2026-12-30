//! Putting two carved shapes together.
//!
//! **Where the knight's two lines went when a second thing wanted
//! them.** Spec 0379 carved a chess piece out of a distance field and
//! wrote [`welded`] and [`hollowed`] in `chess`, which was honest while
//! a chess piece was the only carved thing in the building. A head is
//! the second. Copying them is the fault this repo keeps finding under
//! other names: two accounts of one thing drift, and a fillet that
//! rounds one way in a knight's throat and another way in an eye socket
//! is a difference nobody would ever go looking for.

use glam::Vec3;

/// The nearer of two fields, rounded off over `round` where they meet.
///
/// This is the whole reason anything here is a field. Two surfaces that
/// pass through each other meet along a curve carrying no shading of its
/// own: one side of it is one surface's normals and the other side is
/// the other's, so the brightness steps rather than turns. Two fields
/// welded meet in a fillet, which has a slope all the way across it and
/// reads as carved.
pub fn welded(a: f32, b: f32, round: f32) -> f32 {
    let how_far = (0.5 + 0.5 * (b - a) / round.max(1e-6)).clamp(0.0, 1.0);

    b + (a - b) * how_far - round * how_far * (1.0 - how_far)
}

/// `solid` with `hollow` taken out of it, the cut rounded the same way.
pub fn hollowed(solid: f32, hollow: f32, round: f32) -> f32 {
    -welded(-solid, hollow, round)
}

/// How far `point` is from a rod: the line from `from` to `to` with a
/// round end at either end, `near` thick at the first and `far` at the
/// second, in a frame stretched by `section` so that a section can be
/// an ellipse rather than a circle. `section` is how many times the
/// thickness the rod measures across, up and fore and aft, so
/// `vec3(0.7, 1.0, 1.2)` is the blade a muzzle is.
///
/// Not a true distance once `section` is not all ones, since a
/// stretched frame does not measure distances. What comes back is
/// scaled so it is never further than the truth, which is all a
/// carving asks of a field.
pub fn rod(point: Vec3, from: Vec3, to: Vec3, near: f32, far: f32, section: Vec3) -> f32 {
    let section = section.max(Vec3::splat(0.05));
    let squash = Vec3::ONE / section;
    let (point, from, to) = (point * squash, from * squash, to * squash);

    let along = to - from;
    let how_far = match along.length_squared() > 1e-12 {
        true => ((point - from).dot(along) / along.length_squared()).clamp(0.0, 1.0),
        false => 0.0,
    };
    let thick = near + (far - near) * how_far;

    ((point - from).distance(along * how_far) - thick) * section.min_element().min(1.0)
}

/// How far `point` is from an egg: a ball at `at` with its three
/// half-widths given, so a socket can be wider than it is deep.
///
/// Not a true distance once the three differ, for `rod`'s reason, and
/// short of the truth the same way.
pub fn egg(point: Vec3, at: Vec3, semi: Vec3) -> f32 {
    let semi = semi.max(Vec3::splat(1e-4));

    ((point - at) / semi).length().mul_add(1.0, -1.0) * semi.min_element()
}

#[cfg(test)]
mod tests {
    /// A weld is nearer than either part, and nearest where they meet.
    ///
    /// **Which is the fillet.** Taking the plain nearer of two fields
    /// leaves the surfaces crossing in a curve with no slope across it:
    /// see the doc above. The weld has to pull the surface out past
    /// both of them there, by a quarter of the rounding where the two
    /// are equal, and leave them alone where one is well clear.
    #[test]
    fn a_weld_is_nearer_than_either_part_and_most_so_where_they_meet() {
        const ROUND: f32 = 0.01;

        for step in -20..=20 {
            let apart = step as f32 * ROUND * 0.2;
            let (a, b) = (0.0, apart);
            let welded = super::welded(a, b, ROUND);

            assert!(
                welded <= a.min(b) + 1e-6,
                "two fields {:.4} apart weld to {:.4}, outside the nearer of them",
                apart,
                welded
            );
        }

        let flush = super::welded(0.0, 0.0, ROUND);

        assert!(
            (flush + ROUND * 0.25).abs() < 1e-6,
            "two fields level with each other weld to {:.4} and not to a quarter of {}",
            flush,
            ROUND
        );

        let clear = super::welded(0.0, ROUND * 4.0, ROUND);

        assert!(
            clear.abs() < 1e-6,
            "a field with nothing near it welds to {:.4} rather than to itself",
            clear
        );
    }
}
