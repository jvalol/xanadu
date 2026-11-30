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
use glam::vec3;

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
    let half = glam::vec2(
        (whole.max.x - whole.min.x) * 0.5,
        (whole.max.z - whole.min.z) * 0.5,
    );

    crate::world::drops_over(half.length() + OUT) + 0.5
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
    // **And nothing at all while the world is flat.** There is no gap to
    // fill then: the field's ground is two centimetres under the
    // building's pad everywhere and the rock would be a flush face in the
    // plane of it, which is the one thing this building has learned not to
    // build. `tests::the_clip_walks_the_whole_route` said so at once.
    if !crate::world::ROUND {
        return Vec::new();
    }

    let whole = around(room);
    let falls = falls(room);
    let step = OUT / COURSES as f32;
    let mut out = Vec::with_capacity(COURSES * 4);

    for course in 0..COURSES {
        let inner = course as f32 * step;
        let outer = inner + step;
        let top = -falls * course as f32 / COURSES as f32;
        let foot = top - falls - DEEP;
        let (near, far) = (
            vec3(whole.min.x - inner, 0.0, whole.min.z - inner),
            vec3(whole.max.x + inner, 0.0, whole.max.z + inner),
        );
        let (out_near, out_far) = (
            vec3(whole.min.x - outer, 0.0, whole.min.z - outer),
            vec3(whole.max.x + outer, 0.0, whole.max.z + outer),
        );

        // south and north, the full width so the corners are covered
        out.push(Aabb::new(
            vec3(out_near.x, foot, out_near.z),
            vec3(out_far.x, top, near.z),
        ));
        out.push(Aabb::new(
            vec3(out_near.x, foot, far.z),
            vec3(out_far.x, top, out_far.z),
        ));
        // and west and east, between them
        out.push(Aabb::new(
            vec3(out_near.x, foot, near.z),
            vec3(near.x, top, far.z),
        ));
        out.push(Aabb::new(
            vec3(far.x, foot, near.z),
            vec3(out_far.x, top, far.z),
        ));
    }

    out
}
