//! The wall round the steading at the top of the bridge. Spec 0304.
//!
//! **Because the place at the top had no edge.** Jake, 2026-12-18, asked
//! where Asgard fits in a world that already has Bifröst at one end and
//! Valhalla at the other. It fits by being named: the myth gives Valhalla
//! as Odin's hall *inside* Asgard rather than as a place beside it, and
//! what stands up here is a longhouse with its steading round it on a ball
//! of its own. That is Asgard, and `valhalla` is the hall in the middle of
//! it.
//!
//! What a realm has that a farmstead does not is a boundary, and this one
//! is famous for not being finished. The giant mason who built Asgard's
//! wall was to have it up in a winter, and was cheated of his payment with
//! three days and the gateway still to go.
//!
//! **So the wall is the bridge's own story told in stone.** This building
//! already hangs on a crossing you see unfinished from the first minute,
//! with a debt behind it; the wall says the same thing at the far end of
//! it, and says it without a sign, which is what spec 0036 asks of
//! everything here. You arrive through the one hole the mason never
//! closed.
//!
//! **And it reads as unfinished rather than as ruined**, which is the
//! whole of the difference from spec 0303's hall and is the reason the two
//! are worth having in one world. A ruin ends broken, weathered at every
//! corner, with its stone lying where it fell. This ends in courses
//! stepping cleanly down to the gateway, square at every corner, with the
//! next blocks stacked and squared beside the gap, waiting for a mason who
//! is not coming back.
//!
//! **And the far side is open, which is the other thing a winter runs out
//! of.** The steading stands on a ball of its own that you can walk right
//! round, per spec 0298, and a closed ring would have made the rest of
//! that ball a thing to look at rather than a thing to walk on. Jake
//! picked the open west end over sealing it on 2026-12-18. So each run
//! comes from its east corner and dies out before the far edge, in the
//! same stair of courses the gateway ends in: the wall reads unfinished
//! in two places instead of one, and the way out onto the planet is where
//! the mason never got to.
//!
//! **The same course as the hall on the terrace**, off
//! `carpet::stonework` through `carpet::stone_box`. Two walls built out of
//! one picture is the point rather than a coincidence: the gods and the
//! people who left that hall cut stone to the same size.

use blitzkit::collision::Aabb;
use blitzkit::mesh::MeshData;
use glam::{vec3, Vec3};

/// How high the wall stands and how thick it is, in courses.
///
/// **Sixteen courses, which is 5.07 and over a body twice.** The myth's
/// wall keeps out giants and this one has to read as a boundary from the
/// gate, thirty metres away across a ball that curves down: at the far
/// side the ground has already dropped 6.4, so anything shorter than this
/// is a kerb seen from the landing.
///
/// Four courses through, 1.27. A rampart is read by its top, and the top
/// of a wall you can see over is as wide as the wall is thick.
pub const WALL_UP: f32 = crate::carpet::COURSE * 16.0;
pub const THICK: f32 = crate::carpet::COURSE * 4.0;

/// How long a piece of it is and how far the pieces lap.
///
/// **Because a box cannot curve**, which is `valhalla::GROUND_TILE`'s
/// argument and is sharper here: a run of wall is forty-six metres long,
/// and laid as one box on a ball of eighty it would stand three metres
/// clear of the ground at its ends. Cut into pieces, each piece sits on
/// the ball where it is.
///
/// Twelve courses to a piece, which is 3.8 and is also the bay the ruined
/// hall is set out on. They lap because two pieces tilted a bay apart on
/// a ball this tight open a wedge at the joint, 2.7 degrees at 5 metres,
/// which is 0.24 of daylight at the top of the wall.
pub const PIECE: f32 = crate::carpet::COURSE * 12.0;
pub const LAP: f32 = 0.6;

/// How much thinner every other piece is.
///
/// **Because a lap of two boxes the same size is not a lap.** The pieces
/// overlap so the wedge between two of them on the ball is covered, and
/// the first build had every piece the same section: inside the overlap
/// both outer faces stood in one plane and both tops in another, which is
/// the fault this building has found seven times and which showed here as
/// a speckled line up the wall every 3.8 metres.
///
/// So every other piece is a hair smaller on both faces and on its top,
/// and a lap is then one box inside another with nothing of the inner one
/// on show. Four millimetres, which is `ruin::HAIR` and is under a
/// twentieth of a joint.
pub const HAIR: f32 = 0.004;

/// How wide the gateway is.
///
/// **Wider than what comes through it.** `bridge::LANDING_WIDE` is 10 and
/// the landing laps a metre in over this ground, so a gap of exactly the
/// landing would put a jamb under the end of it. Twelve leaves a metre of
/// daylight each side, which is what says the gap is a gap and not a
/// doorway built to a size.
pub const GATE: f32 = crate::bridge::LANDING_WIDE + 2.0;

/// The gateway's unfinished ends: how many steps the courses come down
/// in, how long a step is, how much each drops, and what is left standing
/// at the jamb.
///
/// **Stepping down and not broken off.** A wall left by a mason who
/// stopped ends in a stair of courses, because that is how a course is
/// laid: each one runs a little shorter than the one beneath it so there
/// is something to stand on while the next goes up. A clean vertical stop
/// would read as a wall somebody knocked a hole in.
///
/// Six steps of four courses, dropping two courses each, which takes the
/// sixteen down to four at the gate: a stub at the knee rather than
/// nothing at all, so the gateway has jambs you can see were begun.
pub const STEPS: usize = 6;
pub const STEP_LONG: f32 = crate::carpet::COURSE * 4.0;
pub const STEP_DOWN: f32 = crate::carpet::COURSE * 2.0;
pub const JAMB_UP: f32 = WALL_UP - STEPS as f32 * STEP_DOWN;

/// The stone that was never laid: how big a block is, how many to a pile,
/// and how many piles.
///
/// **Squared and stacked, which is the whole argument.** The ruined hall
/// sheds its stone and the stone lies where it fell, weathered at every
/// corner. Nothing has fallen off this wall. What is beside it is the
/// next course, cut to size and stacked the way a mason stacks it, and
/// the two readings are only a few centimetres of geometry apart: a block
/// on its own in the grass is rubble, and the same block squared up on
/// five of its fellows is work in hand.
pub const BLOCK_LONG: f32 = crate::carpet::COURSE * 3.0;
pub const BLOCK_DEEP: f32 = crate::carpet::COURSE * 2.0;
pub const BLOCK_UP: f32 = crate::carpet::COURSE;
pub const IN_A_PILE: usize = 5;
pub const PILES: usize = 3;

/// How far the pile's middle stands in from the inner face of the wall.
///
/// **Tight against it, because the lane is not theirs.** At 2.4 they
/// stood a body's width out from the wall, which is where somebody
/// walking the yard walks: `valhalla::tests::nobody_walks_through_a_wall`
/// had a round going straight through a pile. Stone waiting to be laid is
/// stacked against the work, not left in the way of it.
pub const PILES_IN: f32 = BLOCK_LONG * 0.5 + 0.12;

/// Where the gateway's middle is: on the line you walk in on, which is
/// the landing's own.
pub fn gate(reaches: f32) -> Vec3 {
    let top = crate::bridge::top(reaches);
    let ground = crate::valhalla::ground(reaches);

    vec3(ground.max.x, ground.max.y, top.z)
}

/// Every piece of the wall, in the flat plan, each one a box on the
/// ground.
///
/// **Outer face on the brink.** The steading's ground is the one slab
/// `valhalla::ground` answers, and the wall stands on its edge rather
/// than set in from it: a wall with a ledge outside it is a parapet with
/// a walk nobody should be on, over a drop onto a ball that is already
/// curving away.
pub fn wall(reaches: f32) -> Vec<Aabb> {
    let ground = crate::valhalla::ground(reaches);
    let floor = ground.max.y;
    let gate = gate(reaches);
    let mut out = Vec::new();
    let (south, north) = (ground.min.z + THICK, ground.max.z - THICK);

    // the two that run in x, which take the corners, so the two that run
    // in z fill between them and no corner is built twice. Each comes
    // from its east corner and dies out at the west end, where the
    // winter ran out.
    for z in [ground.min.z, ground.max.z] {
        let near = if z < gate.z { z } else { z - THICK };

        for (from, to, high, hair) in run(ground.max.x, ground.min.x) {
            out.push(Aabb::new(
                vec3(from, floor, near + hair),
                vec3(to, floor + high, near + THICK - hair),
            ));
        }
    }

    // and the east run, which is the one with the gateway in it: from
    // each corner, and the steps down to the jamb
    let (west, east) = (ground.max.x - THICK, ground.max.x);

    for (corner, way) in [(south, 1.0f32), (north, -1.0f32)] {
        for (from, to, high, hair) in run(corner, gate.z - way * GATE * 0.5) {
            out.push(Aabb::new(
                vec3(west + hair, floor, from),
                vec3(east - hair, floor + high, to),
            ));
        }
    }

    out
}

/// One run of it, from a corner out to the place it stops: full height
/// for most of its length and a stair of courses for the last stretch.
///
/// Each span comes back with the height it stands and the [`HAIR`] it is
/// thinned by.
fn run(from: f32, stops_at: f32) -> Vec<(f32, f32, f32, f32)> {
    let way = (stops_at - from).signum();
    let foot = stops_at - way * STEPS as f32 * STEP_LONG;
    let mut out = Vec::new();

    for (nth, (a, b)) in in_pieces(from.min(foot), from.max(foot))
        .into_iter()
        .enumerate()
    {
        let hair = thinned(nth);

        out.push((a, b, WALL_UP - hair, hair));
    }

    for step in 0..STEPS {
        // lapped into the step below it, which is shorter, so the joint
        // is buried in the taller of the two
        let at = foot + way * step as f32 * STEP_LONG;
        // the last one does not lap, there being nothing past it to bury
        // the joint in: lapped, it ran 0.6 beyond the end of the run,
        // which off the far corner was wall standing on no ground and at
        // the gateway was most of the daylight either side of the
        // landing
        let laps = if step + 1 < STEPS { LAP } else { 0.0 };
        let to = at + way * (STEP_LONG + laps);
        let high = JAMB_UP + (STEPS - 1 - step) as f32 * STEP_DOWN;
        let hair = thinned(step);

        out.push((at.min(to), at.max(to), high - hair, hair));
    }

    out
}

/// How much to take off the nth piece of a run, so that where two of
/// them lap the inner one is wholly buried. See [`HAIR`].
fn thinned(nth: usize) -> f32 {
    if nth % 2 == 1 {
        HAIR
    } else {
        0.0
    }
}

/// A run cut into lapping pieces.
fn in_pieces(from: f32, to: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let mut at = from;

    while at < to - 1e-3 {
        let end = (at + PIECE + LAP).min(to);

        out.push((at, end));
        at += PIECE;
    }

    out
}

/// The blocks stacked beside the gateway, waiting for the course that was
/// never laid.
///
/// **Inside the gap and to one side of it**, where a mason working the
/// jamb would have them: in the yard rather than out on the landing, and
/// clear of the gateway itself, which is the way through.
pub fn stacked(reaches: f32) -> Vec<Aabb> {
    let ground = crate::valhalla::ground(reaches);
    let floor = ground.max.y;
    let gate = gate(reaches);
    let mut out = Vec::new();

    for pile in 0..PILES {
        // ranked along the wall inside the south jamb, a pile's own
        // width apart
        let along = gate.z - GATE * 0.5 - BLOCK_LONG * (0.8 + pile as f32 * 1.6);
        let aside = gate.x - THICK - PILES_IN;

        for course in 0..IN_A_PILE {
            // turned a quarter every other course, the way a stack of
            // dressed stone is built so it does not walk apart
            let turned = course % 2 == 1;
            let (long, deep) = if turned {
                (BLOCK_DEEP, BLOCK_LONG)
            } else {
                (BLOCK_LONG, BLOCK_DEEP)
            };
            let up = floor + course as f32 * BLOCK_UP;

            out.push(Aabb::new(
                vec3(aside - deep * 0.5, up, along - long * 0.5),
                vec3(aside + deep * 0.5, up + BLOCK_UP, along + long * 0.5),
            ));
        }
    }

    out
}

/// Everything of it that stops you.
pub fn solid(reaches: f32) -> Vec<Aabb> {
    let mut out = wall(reaches);

    out.extend(stacked(reaches));
    out
}

/// The whole of it as one mesh, bent onto this place's ball and written
/// about `bridge::top`.
///
/// **One mesh and not one a piece.** Every other thing up here is pushed
/// through `valhalla::rides` at draw time, which is right for a handful
/// of boxes and is sixty draws for a wall. `rides_on_top` is a rigid map
/// of the whole flat plan, so the doming can be done once here, per box,
/// and the carry onto the big world left to one transform at the draw.
/// The vertices come out written from `bridge::top`, which is the point
/// that map is hung on.
pub fn mesh(reaches: f32) -> MeshData {
    let mut out = MeshData::default();

    for box_ in solid(reaches) {
        laid(&mut out, reaches, box_);
    }

    out
}

/// One box, stood on the ball where it is and written from
/// `bridge::top`.
fn laid(out: &mut MeshData, reaches: f32, box_: Aabb) {
    let mut one = MeshData::default();

    crate::carpet::stone_box(
        &mut one,
        Aabb::from_center_size(Vec3::ZERO, box_.size()),
        0.0,
    );

    let middle = box_.center();
    let lean = crate::valhalla::leaning(reaches, middle);
    let sits = crate::valhalla::domed(reaches, middle) - crate::bridge::top(reaches);
    let first = out.vertices.len() as u32;

    for vertex in &one.vertices {
        out.vertices.push(blitzkit::mesh::Vertex::new(
            (sits + lean * Vec3::from_array(vertex.position)).to_array(),
            (lean * Vec3::from_array(vertex.normal)).to_array(),
            vertex.uv,
        ));
    }

    out.indices
        .extend(one.indices.iter().map(|index| index + first));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// **The way in is open.** The wall stands on the edge the landing
    /// laps over, so a run laid straight across it would put stone where
    /// the bridge arrives and leave the top of a thousand-metre climb at
    /// a blank face.
    #[test]
    fn the_bridge_lands_in_the_gap() {
        let reaches = reaches();
        let top = crate::bridge::top(reaches);
        let wide = crate::bridge::LANDING_WIDE;

        // the way in: the landing's own width, from the brink the wall
        // stands on and a stride into the yard
        let ground = crate::valhalla::ground(reaches);
        let way_in = Aabb::new(
            vec3(ground.max.x - THICK - 1.0, ground.max.y, top.z - wide * 0.5),
            vec3(ground.max.x, ground.max.y + WALL_UP, top.z + wide * 0.5),
        );

        for box_ in solid(reaches) {
            let clear = box_.min.x > way_in.max.x
                || box_.max.x < way_in.min.x
                || box_.min.z > way_in.max.z
                || box_.max.z < way_in.min.z;

            assert!(
                clear,
                "a piece of Asgard's wall runs {:.2} to {:.2} across the \
                 way in, which is {:.2} to {:.2} at x {:.2} to {:.2}",
                box_.min.z, box_.max.z, way_in.min.z, way_in.max.z, way_in.min.x, way_in.max.x
            );
        }
    }

    /// **And all of it is on the steading's ground.** The ground is read
    /// off the bridge's own top and can move; a wall written to it has
    /// to move with it rather than hang off the brink.
    #[test]
    fn none_of_it_hangs_off_the_ground() {
        let reaches = reaches();
        let ground = crate::valhalla::ground(reaches);

        for box_ in solid(reaches) {
            assert!(
                box_.min.x >= ground.min.x - 1e-3
                    && box_.max.x <= ground.max.x + 1e-3
                    && box_.min.z >= ground.min.z - 1e-3
                    && box_.max.z <= ground.max.z + 1e-3,
                "a piece of Asgard's wall runs {:?} to {:?} and the ground \
                 is {:?} to {:?}",
                box_.min,
                box_.max,
                ground.min,
                ground.max
            );
        }
    }

    /// **It comes down to the gateway in courses.** What tells an
    /// unfinished wall from a broken one is the stair of courses at the
    /// end of it, so this asks for the stair: the piece at each jamb is
    /// the lowest, and nothing between it and full height skips a step.
    #[test]
    fn the_courses_step_down_to_the_gateway() {
        let reaches = reaches();
        let gate = gate(reaches);
        let ground = crate::valhalla::ground(reaches);
        let floor = ground.max.y;

        for way in [1.0f32, -1.0] {
            let jamb = gate.z - way * GATE * 0.5;
            let mut steps: Vec<(f32, f32)> = wall(reaches)
                .into_iter()
                // the east run's own, and not the stair each of the
                // other two dies out in at the far end
                .filter(|box_| box_.min.x > ground.max.x - THICK - 1e-3)
                // a step and not a full-height piece thinned by a
                // [`HAIR`], which is why this is half a drop and not an
                // epsilon
                .filter(|box_| (box_.max.y - floor) < WALL_UP - STEP_DOWN * 0.5)
                .filter(|box_| (box_.center().z - jamb) * -way > 0.0)
                .map(|box_| ((box_.center().z - jamb) * -way, box_.max.y - floor))
                .collect();

            steps.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

            assert_eq!(
                steps.len(),
                STEPS,
                "the gateway's {:+} side has {} steps and wants {}",
                way,
                steps.len(),
                STEPS
            );

            for (n, (_, high)) in steps.iter().enumerate() {
                let wants = JAMB_UP + n as f32 * STEP_DOWN;

                assert!(
                    (high - wants).abs() < HAIR * 1.5,
                    "step {} from the gateway stands {:.3} and the stair \
                     wants {:.3}",
                    n,
                    high,
                    wants
                );
            }
        }
    }

    /// **And the far side is open**, which is what keeps the ball under
    /// this place a thing you can walk on. Spec 0298 made the whole ball
    /// hold you up after Jake walked past a building and fell off it,
    /// and a wall closed right round the steading would have put every
    /// metre of that out of reach. So the two runs that could have met
    /// at the west end stop short of it, and this asks for the gap they
    /// leave.
    #[test]
    fn the_far_side_is_open() {
        let reaches = reaches();
        let ground = crate::valhalla::ground(reaches);
        let middle = (ground.min.z + ground.max.z) * 0.5;
        // a way out as wide as the way in, on the ground's west edge
        let way_out = Aabb::new(
            vec3(ground.min.x, ground.max.y, middle - GATE * 0.5),
            vec3(
                ground.min.x + THICK + 1.0,
                ground.max.y + WALL_UP,
                middle + GATE * 0.5,
            ),
        );

        for box_ in solid(reaches) {
            let clear = box_.min.x > way_out.max.x
                || box_.max.x < way_out.min.x
                || box_.min.z > way_out.max.z
                || box_.max.z < way_out.min.z;

            assert!(
                clear,
                "a piece of Asgard's wall runs {:.2} to {:.2} across the \
                 way out, which is {:.2} to {:.2} at x {:.2} to {:.2}",
                box_.min.z, box_.max.z, way_out.min.z, way_out.max.z, way_out.min.x, way_out.max.x
            );
        }
    }

    /// **And every piece of it is laid in whole courses**, the ruined
    /// hall's rule asked of the wall that is still up: a wall is built
    /// out of blocks, so no top of it stops halfway through one.
    #[test]
    fn it_is_laid_in_whole_courses() {
        let reaches = reaches();
        let floor = crate::valhalla::ground(reaches).max.y;

        for box_ in solid(reaches) {
            let courses = (box_.max.y - floor) / crate::carpet::COURSE;

            // to within the [`HAIR`] every other piece is shrunk by,
            // which is a hundredth of a course and is there so a lap
            // buries rather than fights
            assert!(
                (courses - courses.round()).abs() < HAIR * 1.5 / crate::carpet::COURSE,
                "a piece of Asgard's wall stands {:.3} courses high",
                courses
            );
        }
    }
}
