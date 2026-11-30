//! The rock the building stands on. Spec 0136.
//!
//! **Because a level building on a round world stands on an edge.** Jake,
//! 2026-11-28: *the ground can curve and the building or anything else
//! that needs level ground can have a rock base added like the base of the
//! rainbow bridge.* The building does not follow the curve and never will:
//! its floors are at nought and its cellar at minus three, and every room
//! in it is written that way. The field does follow it, so at the
//! building's own edge the ground has fallen away by its distance squared
//! over twice the radius, which out at the far corner of the footprint is
//! two metres.
//!
//! What that leaves is a two metre lip round the whole building with
//! nothing under it. Walking east from the field a body passed beneath the
//! wall and came up inside; walking west out of the garden it stepped off
//! into nothing. Spec 0117's ballast is the same idea at the bridge's
//! foot: earth and granite thrown up so the deck has something to spring
//! from.
//!
//! **An apron and not a cliff.** A wall round the building would stop the
//! body and would also shut the field off from the garden's own way out,
//! which is a door spec 0040 is built on. So the rock falls away in
//! courses, each under a step, at a gradient `walk` carries you up: you
//! walk down it into the field and back up it to the wall, and what stops
//! you going further is the wall, which is where it has always been.

use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How far past the building the rock reaches.
///
/// Eight metres, which is what makes the fall walkable: the ground at the
/// far corner of this footprint is two metres down and a little more
/// eight metres further out, so the apron's own gradient is about a third
/// and `walk::RAMPS` is 0.6.
pub const OUT: f32 = 8.0;

/// How many courses it falls in.
///
/// Ten, so no course is a step: the whole fall is under three metres and a
/// tenth of that is a quarter, against `walk::STEP` of 0.42. Built as one
/// slope it would be a turned box per side and four corners that do not
/// meet; built as courses it is the same arithmetic the pond's verge uses.
pub const COURSES: usize = 10;

/// How far below its own top each course reaches, past the ground it has
/// to meet.
pub const DEEP: f32 = 2.0;

/// The footprint the rock skirts.
///
/// **The plan's footprint, cut off at the garden's west wall.**
/// `plan::footprint` is the union of the building's lids and the cuts
/// through two of its storeys, which is the right answer for a drawing and
/// reaches sixteen metres past the garden's own wall: skirted eight metres
/// further out it buries Bifröst's foot, which stands at -36.85, and the
/// climb starts inside rock. The field begins at the garden's west wall
/// and the rock has to stop where the field starts, which is one number
/// and `field::starts` is it.
pub fn around(room: &crate::room::Room) -> Aabb {
    let whole = crate::plan::footprint(room);
    let west = crate::field::starts(room.reaches);

    Aabb::new(
        vec3(whole.min.x.max(west), whole.min.y, whole.min.z),
        vec3(whole.max.x.max(west), whole.max.y, whole.max.z),
    )
}

/// How far the rock falls from the building's pad to its outer edge.
///
/// **Measured off the world and not written down.** It is the drop at the
/// outer corner of the apron, which is where the ground is lowest that the
/// rock has to meet, with half a metre over it so the outermost course is
/// buried rather than flush.
pub fn falls(room: &crate::room::Room) -> f32 {
    let whole = around(room);
    let (near, far) = (
        glam::vec2(whole.min.x - OUT, whole.min.z - OUT),
        glam::vec2(whole.max.x + OUT, whole.max.z + OUT),
    );
    // **From the middle of the world and not from the middle of the
    // building.** The ground falls by its distance from the world's own
    // centre, and this footprint is nowhere near that: measured off its
    // own half diagonal the rock came out nine tenths of a metre short of
    // the ground it is there to meet.
    let out = [
        glam::vec2(near.x, near.y),
        glam::vec2(near.x, far.y),
        glam::vec2(far.x, near.y),
        glam::vec2(far.x, far.y),
    ]
    .iter()
    .fold(0.0f32, |most, corner| most.max(corner.length()));

    crate::world::drops_over(out) + 0.5
}

/// The rock itself: a frame of courses round the building, each a step
/// lower than the one inside it.
///
/// **Square, like the building it carries.** Everything outdoors leans
/// with the ground under it and this does not, because what it is for is
/// to be the building's own level ground where the world's has gone.
///
/// **And hollow.** The courses are frames and not slabs: under the
/// footprint is the building, whose cellar floor is three metres down, and
/// a slab there would be rock where the wine is.
pub fn solid(room: &crate::room::Room) -> Vec<Aabb> {
    let mut out = Vec::with_capacity(COURSES * 4);

    for (top, _, inner, outer) in courses(room) {
        let foot = top - falls(room) - DEEP;

        // south and north, the full width so the corners are covered
        out.push(Aabb::new(
            vec3(outer.min.x, foot, outer.min.z),
            vec3(outer.max.x, top, inner.min.z),
        ));
        out.push(Aabb::new(
            vec3(outer.min.x, foot, inner.max.z),
            vec3(outer.max.x, top, outer.max.z),
        ));
        // and west and east, between them
        out.push(Aabb::new(
            vec3(outer.min.x, foot, inner.min.z),
            vec3(inner.min.x, top, inner.max.z),
        ));
        out.push(Aabb::new(
            vec3(inner.max.x, foot, inner.min.z),
            vec3(outer.max.x, top, inner.max.z),
        ));
    }

    out
}

/// How many metres of rock one tile of the picture covers.
///
/// Two, which is the stone the bridge is founded on at the size it is cut:
/// `bridge::ballast` is a bed of gravel and loose stone, and a bed of
/// gravel the size of a room is a grey wall.
pub const TILE: f32 = 2.0;

/// The faces of it anybody can see: the top of each course and the face it
/// drops over.
///
/// **Only those two.** A course is a box and a box has six faces, four of
/// which are buried: the inner one is inside the course above it, the two
/// ends meet their neighbours round the corner, and the bottom is three
/// metres down. Drawing all six is drawing the four nobody can reach, and
/// two faces of two boxes in one plane is the fault this building has made
/// more times than any other.
///
/// Laid in the world's own metres rather than nought to one over each
/// face, since a face here is forty metres long and one tile stretched
/// over that is a grey wall. Spec 0012.
pub fn mesh(room: &crate::room::Room) -> blitzkit::mesh::MeshData {
    let mut out = blitzkit::mesh::MeshData::default();

    for (top, foot, inner, outer) in courses(room) {
        let (near, far) = (
            vec3(inner.min.x, top, inner.min.z),
            vec3(inner.max.x, top, inner.max.z),
        );
        let (out_near, out_far) = (
            vec3(outer.min.x, top, outer.min.z),
            vec3(outer.max.x, top, outer.max.z),
        );

        // the tread, as four strips round the course
        for (one, two) in [
            (
                vec3(out_near.x, top, out_near.z),
                vec3(out_far.x, top, near.z),
            ),
            (
                vec3(out_near.x, top, far.z),
                vec3(out_far.x, top, out_far.z),
            ),
            (vec3(out_near.x, top, near.z), vec3(near.x, top, far.z)),
            (vec3(far.x, top, near.z), vec3(out_far.x, top, far.z)),
        ] {
            lay(&mut out, one, two);
        }

        // and the riser it drops over, which is the outer face only
        for (one, two, way) in [
            (
                vec3(out_near.x, top, out_near.z),
                vec3(out_far.x, foot, out_near.z),
                Vec3::NEG_Z,
            ),
            (
                vec3(out_near.x, top, out_far.z),
                vec3(out_far.x, foot, out_far.z),
                Vec3::Z,
            ),
            (
                vec3(out_near.x, top, out_near.z),
                vec3(out_near.x, foot, out_far.z),
                Vec3::NEG_X,
            ),
            (
                vec3(out_far.x, top, out_near.z),
                vec3(out_far.x, foot, out_far.z),
                Vec3::X,
            ),
        ] {
            stand(&mut out, one, two, way);
        }
    }

    out
}

/// Each course: how high its top is, how far its face drops, and the two
/// rectangles it lies between.
///
/// **One account, read by the rock and by the picture.** `solid` builds
/// the boxes and `mesh` draws the faces of them, and two walks of the same
/// arithmetic come apart.
fn courses(room: &crate::room::Room) -> Vec<(f32, f32, Aabb, Aabb)> {
    // **And there is no rock at all while the world is flat.** There is
    // no gap to fill then: the field's ground is two centimetres under
    // the building's pad everywhere and the rock would be a flush face in
    // the plane of it, which is the one thing this building has learned
    // not to build. `tests::the_clip_walks_the_whole_route` said so of
    // what it stops, and `tests::the_baths_are_drawn` of what it draws.
    if !crate::world::ROUND {
        return Vec::new();
    }

    let whole = around(room);
    let falls = falls(room);
    let step = OUT / COURSES as f32;

    (0..COURSES)
        .map(|course| {
            let inner = course as f32 * step;
            let outer = inner + step;
            let top = -falls * course as f32 / COURSES as f32;
            // the face drops to the next course's top, and the last one
            // drops to where the ground has got to out there
            let under = -falls * (course + 1) as f32 / COURSES as f32;

            (
                top,
                under,
                Aabb::new(
                    vec3(whole.min.x - inner, 0.0, whole.min.z - inner),
                    vec3(whole.max.x + inner, 0.0, whole.max.z + inner),
                ),
                Aabb::new(
                    vec3(whole.min.x - outer, 0.0, whole.min.z - outer),
                    vec3(whole.max.x + outer, 0.0, whole.max.z + outer),
                ),
            )
        })
        .collect()
}

/// A level strip of it, face up.
fn lay(out: &mut blitzkit::mesh::MeshData, one: glam::Vec3, two: glam::Vec3) {
    let (lo, hi) = (one.min(two), one.max(two));

    quad(
        out,
        [
            vec3(lo.x, one.y, hi.z),
            vec3(hi.x, one.y, hi.z),
            vec3(hi.x, one.y, lo.z),
            vec3(lo.x, one.y, lo.z),
        ],
        Vec3::Y,
    );
}

/// And an upright one, facing `way`.
fn stand(out: &mut blitzkit::mesh::MeshData, one: glam::Vec3, two: glam::Vec3, way: glam::Vec3) {
    let (lo, hi) = (one.min(two), one.max(two));
    let across = if way.x.abs() > 0.5 {
        [
            vec3(one.x, hi.y, lo.z),
            vec3(one.x, hi.y, hi.z),
            vec3(one.x, lo.y, hi.z),
            vec3(one.x, lo.y, lo.z),
        ]
    } else {
        [
            vec3(hi.x, hi.y, one.z),
            vec3(lo.x, hi.y, one.z),
            vec3(lo.x, lo.y, one.z),
            vec3(hi.x, lo.y, one.z),
        ]
    };

    quad(out, across, way);
}

/// One face, with its picture laid in the world's own metres.
fn quad(out: &mut blitzkit::mesh::MeshData, corners: [glam::Vec3; 4], normal: glam::Vec3) {
    let first = out.vertices.len() as u32;
    // the two ways across the face, whichever two of the three axes they
    // happen to be
    let (along, down) = (corners[1] - corners[0], corners[3] - corners[0]);

    for (n, at) in corners.iter().enumerate() {
        let from = *at - corners[0];

        out.vertices.push(blitzkit::mesh::Vertex {
            position: [at.x, at.y, at.z],
            normal: [normal.x, normal.y, normal.z],
            uv: [
                from.dot(along.normalize_or_zero()) / TILE,
                from.dot(down.normalize_or_zero()) / TILE,
            ],
        });

        let _ = n;
    }

    out.indices
        .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn building() -> crate::room::Room {
        crate::room::Room::of(crate::games())
    }

    /// Spec 0136: no course is a step, so the rock is walked rather than
    /// climbed.
    ///
    /// **Which is the whole of why it is courses.** A wall would stop a
    /// body coming in from the field and would also shut the field off
    /// from the garden's own way out, and that door is what spec 0040 is
    /// built on.
    #[test]
    fn the_rock_is_walked_down_and_back_up() {
        let room = building();
        let courses = courses(&room);

        if !crate::world::ROUND {
            assert!(
                courses.is_empty(),
                "a flat world built rock it has no gap for"
            );

            return;
        }

        assert_eq!(
            courses.len(),
            COURSES,
            "the rock is not the courses it says"
        );

        for (n, (top, foot, _, _)) in courses.iter().enumerate() {
            assert!(
                top - foot <= crate::walk::STEP,
                "course {} drops {:.3}, against a step of {}",
                n,
                top - foot,
                crate::walk::STEP
            );
        }

        // and the whole fall, over the whole width, is a gradient the walk
        // carries you up rather than one it charges you to climb
        let whole = courses[0].0 - courses[COURSES - 1].1;

        assert!(
            whole / OUT < crate::walk::RAMPS,
            "the rock falls {:.2} over {:.2}, which is {:.2} against a ramp of {}",
            whole,
            OUT,
            whole / OUT,
            crate::walk::RAMPS
        );
    }

    /// Spec 0136: the rock meets the ground it is there to meet.
    ///
    /// **Its outermost course is under the world, not on it.** What the
    /// rock is for is the gap between a building that does not follow the
    /// curve and a field that does, and a rock that stops short of the
    /// field leaves the gap where it was.
    #[test]
    fn the_rock_reaches_the_ground() {
        let room = building();

        if !crate::world::ROUND {
            return;
        }

        let whole = around(&room);
        let courses = courses(&room);
        let (last, foot, _, outer) = courses[COURSES - 1];

        assert!(
            last <= 0.0,
            "the rock's top course stands {:.3} over the pad",
            last
        );

        // the ground at the far corner of the apron, which is the lowest
        // the rock has to meet
        let corner = vec3(outer.min.x, 0.0, outer.min.z);
        let under = crate::world::flattened(crate::world::placed(corner)).y
            - crate::world::drops_over(glam::vec2(corner.x, corner.z).length());

        assert!(
            foot <= under,
            "the rock's foot is at {:.3} and the ground at its outer corner is {:.3}",
            foot,
            under
        );
        // and it is a frame round the building rather than a lid over it
        for box_ in solid(&room) {
            assert!(
                box_.min.x <= whole.min.x
                    || box_.max.x >= whole.max.x
                    || box_.min.z <= whole.min.z
                    || box_.max.z >= whole.max.z,
                "a course lies inside the footprint, where the cellar is"
            );
        }
    }
}
