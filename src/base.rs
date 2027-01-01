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
//! **It is the rock, and its parts are courses.** Jake, 2026-11-29:
//! *it's important to be specific because to me the rainbow bridge has a
//! similar concept at its base.* He is right, and the word was already
//! taken: `bridge::BANK_APRON` is the gravel skirt that spreads past
//! Bifröst's deck, and spec 0117's ballast is the heap it springs from.
//! Two things at two feet with one word between them is the fault this
//! building keeps making with numbers, made with a name instead. So
//! nothing here is an apron: this is the rock, what it is cut into are
//! courses, and the bridge's own are its ballast and its bank.
//!
//! **Steps and not a cliff.** A wall round the building would stop the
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
/// eight metres further out, so the rock's own gradient is about a third
/// and `walk::RAMPS` is 0.6.
pub const OUT: f32 = 8.0;

/// How far short of Bifröst's foot the rock stops.
///
/// **Because the skirt is eight metres and the room for it is one.** The
/// pad follows the building west to -35.45 and the bridge's foot stands at
/// -36.85, so a full run buries the foot by 6.6 metres and the climb
/// starts inside rock, which is what `around`'s old cut was written to
/// stop and stopped at the wrong end.
///
/// So the west face is a bluff rather than a ramp. Nothing needs to walk up
/// it: the way in from the field is the garden's gap, and the way up out of
/// the field is the bridge this is keeping clear of.
///
/// Half a metre, which is exactly one of the bridge's own treads and
/// enough that no course of rock is under the first riser. It was four of
/// them until spec 0296: a tread was 0.12 while the deck was something you
/// walked up, and it is 0.5 now that nothing walks on them.
pub const CLEAR_OF_THE_BRIDGE: f32 = 0.5;

/// How many courses it falls in.
///
/// Ten, so no course is a step: the whole fall is under three metres and a
/// tenth of that is a quarter, against `walk::STEP` of 0.42. Built as one
/// slope it would be a turned box per side and four corners that do not
/// meet; built as courses it is the same arithmetic the pond's verge uses.
pub const COURSES: usize = 10;

/// How far below the ground each course reaches.
///
/// **Below the ground and not below its own top.** It hung from the top
/// until the pad followed the building west: a course's top is its own
/// share of the fall, so an inner course's foot was barely under the pad
/// while the ground beneath it had gone on falling. At 42.5 metres out the
/// innermost course had its foot at -2.283 over a ground at -2.827, half a
/// metre of daylight under the rock, which `tests::the_rock_reaches_the_
/// ground` caught. Measured from the ground every piece reaches it by the
/// same margin wherever it is.
pub const DEEP: f32 = 2.0;

/// The footprint the rock skirts.
///
/// **The plan's footprint, west end and all.**
/// `plan::footprint` is the union of the building's lids and the cuts
/// through two of its storeys, and it reaches sixteen metres past the
/// garden's own wall, to -35.45, because the cellar and the baths run west
/// under the field.
///
/// **It was cut off at the garden's west wall and that was the fault.**
/// The cut was `.max(field::starts)`, written because the pad skirted
/// eight metres further out buries Bifröst's foot at -36.85 and the climb
/// starts inside rock. True, and it fixed the wrong end: it stopped the
/// pad at -18.85 while leaving sixty-two of the building's own boxes out
/// to the west of it, from 4.45 metres down to 4.20 up. The skirt then
/// fell from -18.85 across the rooms underneath, 158 overlaps at up to
/// 0.80 metres, and from outside the cellar and the baths stood out of the
/// hillside with their floors in open air wherever the curve dropped away.
///
/// So the pad follows the building and the foot is kept clear at the other
/// end, in `solid` and `mesh`, which is where the skirt's own run is.
pub fn around(room: &crate::room::Room) -> Aabb {
    let whole = crate::plan::footprint(room);
    let west = crate::field::starts(room.reaches);
    // **And the garden's own ground, which the plan's footprint does not
    // reach.** Jake, 2026-11-29: *the footprint should be the garden's
    // ground too.* The plan is cut at waist height, so a floor with no
    // wall standing on it is not in it: the garden's ground runs to z 23.1
    // where the plan stops at 11.3, and a body walking off its north edge
    // found the field a metre and a quarter below with nothing in between.
    let garden = crate::garden::ground(room.reaches);

    Aabb::new(
        vec3(
            whole.min.x.min(garden.min.x),
            whole.min.y,
            whole.min.z.min(garden.min.z),
        ),
        vec3(
            whole.max.x.max(garden.max.x).max(west),
            whole.max.y,
            whole.max.z.max(garden.max.z),
        ),
    )
}

/// How thick the floor the rock lays for itself is.
///
/// A floor's thickness, `room::THICK`, because that is what it is.
pub const SHELF: f32 = crate::room::THICK;

/// The floor the rock lays where its pad reaches past the building's own.
///
/// **Because the pad follows the building and the building's floors do
/// not.** West of the garden's west wall the plan is the cellar and the
/// baths, four metres down, and nothing of it comes up to the pad's level.
/// With the pad cut at that wall the skirt covered the strip; with the pad
/// following the building the strip is held and empty, and a body let
/// loose a metre west of the way out fell through it to the cellar's roof
/// and wandered under the garden. `field::tests::a_body_let_loose_outdoors_
/// stays_in_the_world` caught it.
///
/// **Turf on the top of it, and stone on the steps**, which is Jake's
/// call, 2026-12-04. It replaces an earlier one of his, that this be stone
/// throughout because the field has plenty of grass, and what moved it is
/// what the stone turned out to cover: the top of this is not an edge seen
/// from the field, it is the ground the whole west side stands on, so in
/// stone it laid a grey floor where the garden's grass, its reeds and its
/// lily pads are, in every outdoor picture of that side. The steps keep
/// the stone, and they are where the rock reads as a rock.
///
/// Laid `field::DROP` under the garden's own floor, the same two
/// centimetres and for the same reason that number already exists: where
/// the two meet, the garden's floor is the one you walk on and nothing
/// shares a plane with anything.
/// **In pieces round the pond, and that is spec 0201's doing.** This was
/// one box. The pad it covers was ten metres of ground over the cellar and
/// the old baths; the baths is seventy nine long now and spec 0129's pond
/// stands on it, so the one box was laid straight over the water and the
/// picture from the pond's rim came back as a field with no pond in it.
/// Four pieces round a hole is what `spa::floors` already does for the
/// pool, and for the same reason: one slab with a hole in it is not a
/// thing a box can be.
/// How high the pad's own floor lies.
///
/// **Named here because two places ask it now.** The floor the rock lays
/// is one height all over, and since 2026-12-18 the field asks the same
/// number so it can sow the lawn on the roof at the height the lawn
/// actually is. Written twice it is two accounts of one plane, and the
/// one that drifts is the one nobody is standing on.
pub fn top(reaches: f32) -> f32 {
    crate::garden::ground(reaches).max.y - crate::field::DROP
}

pub fn shelf(room: &crate::room::Room) -> Vec<Aabb> {
    let top = top(room.reaches);
    let flat = |box_: Aabb| {
        Aabb::new(
            vec3(box_.min.x, 0.0, box_.min.z),
            vec3(box_.max.x, 1.0, box_.max.z),
        )
    };
    let mut out = vec![flat(around(room))];

    for cut in holes(room) {
        out = out
            .iter()
            .flat_map(|piece| crate::room::minus(*piece, flat(cut)))
            .collect();
    }

    out.into_iter()
        .map(|piece| {
            Aabb::new(
                vec3(piece.min.x, top - SHELF, piece.min.z),
                vec3(piece.max.x, top, piece.max.z),
            )
        })
        .collect()
}

/// What the floor is not laid under: everything on the pad that has a
/// ground of its own.
///
/// The rooms, by their lids, since a lid is one room's own plan and the
/// footprint is the bounding box of all of them. The garden, whose ground
/// is its own and is not a lid. And the pond, which is a hole rather than
/// a floor: spec 0201, and `spa::floors` does the same round the pool,
/// because one slab with a hole in it is not a thing a box can be.
fn holes(room: &crate::room::Room) -> Vec<Aabb> {
    let reaches = room.reaches;
    let cellar = crate::cellar::ground(reaches);
    let mut out = vec![
        crate::pond::footprint(reaches),
        crate::garden::ground(reaches),
        // **The way down, which is a hole in this plane and not a
        // floor.** The stair climbs from `cellar::stair_foot` east to
        // the nook's back wall, and the floor laid over it is a lid on
        // the stairwell: the planner lost every way from the hall to the
        // cellar and to the baths the first time this was filled in.
        // Read off the cellar's own numbers, since it owns them.
        Aabb::new(
            vec3(crate::cellar::stair_foot(), 0.0, cellar.min.z),
            vec3(crate::cellar::back(), 0.0, cellar.max.z),
        ),
        // **And the space beyond the door, which has ground of its own.**
        // That room is a region rather than a room and follows the
        // world's curve, per spec 0136; a flat slab laid over its western
        // end stands a foot over its own floor. What the pad's rectangle
        // covers of it is its business and not the rock's.
        crate::behind::floor(reaches),
    ];

    out.extend(room.lids());
    out
}

/// Each piece of the rock: the box it fills and which way it faces out.
///
/// **Every piece meets the ground at its own distance.** The first build
/// fell the same depth all the way round, measured at the rock's furthest
/// corner, and that is only tolerable while the footprint is small: taken
/// out to the garden's own ground it overshot by nearly two metres at the
/// way out, so a body walking down the courses went below the field and into
/// a trench with the grass over its head. The ground falls by distance
/// squared over twice the radius and the distance round a rectangle is not
/// one number.
///
/// So each course is cut into pieces along its own length, each one falling
/// from the pad at its inner edge to the ground at its outer, and `pieces`
/// is the one account of them that the rock and its picture both read.
fn pieces(room: &crate::room::Room) -> Vec<(Aabb, Vec3)> {
    let clear = [
        clear_of_the_bridge(room.reaches),
        clear_of_the_street(room.reaches),
    ];

    courses(around(room), Vec3::ZERO, None)
        .into_iter()
        .flat_map(|(piece, way)| {
            clear
                .iter()
                .fold(vec![piece], |bits, cut| {
                    bits.into_iter()
                        .flat_map(|bit| crate::room::minus(bit, *cut))
                        .collect()
                })
                .into_iter()
                .map(move |bit| (bit, way))
        })
        .collect()
}

/// The room the village's street needs, which no course of rock may stand
/// in. Spec 0411.
///
/// **Because a street is a made surface and the rock is the ground.** The
/// west skirt runs from -58.45 to the pad at -50.45 and the track runs
/// from -110.85 to -38.85, so the street's east end crosses the whole of
/// it. Both are level to within a few centimetres and both are turf on
/// top, so what Jake saw was slabs of grass lying on the setts with a
/// straight edge through the middle of a stone.
///
/// **And no lip, because the street brings its own ground.** That is the
/// thing `clear_of_the_bridge` had to be told twice: rock taken out from
/// under a rim leaves a floor you walk under. The track is in
/// `village::footings` and has a footing of its own down to the ground,
/// and it is in the village's solid, so what this takes away is a second
/// surface over one that was already there.
///
/// The paved surface exactly and not the kerbs: a kerb stands 0.11 proud
/// of the street, so rock under one is rock under a solid and hidden,
/// while rock over the paving is the fault.
fn clear_of_the_street(reaches: f32) -> Aabb {
    let track = crate::village::track(reaches);
    let deep = DEEP * 4.0;

    Aabb::new(
        vec3(track.min.x, -deep, track.min.z),
        vec3(track.max.x, deep, track.max.z),
    )
}

/// The room Bifröst's foot needs, which no course of rock may stand in.
///
/// **A window at the foot and not a line down the whole west side,
/// 2026-12-18.** `courses` takes a line the west face may not pass, and
/// this used to hand it the bridge's. That was right when the pad's west
/// edge was -35.45, a metre and a half from the foot: the line took off
/// the west face and nothing else. Spec 0201 took the baths to thirty
/// three metres wide and the pad's west edge with them, out to -50.45,
/// and the line stayed where the bridge is. What it cut then was every
/// course west of the foot on all three of those sides: a hundred and
/// nine metres of skirt, for a foot six metres wide.
///
/// What that leaves is a pad with its floor out at the rim and no rock
/// under it, which is a lip you walk under. Jake, on a clip this
/// morning: *somehow fell off the world.* He walked south over the pad's
/// north edge at x -39, under the terrace, and fell: the field is not
/// offered to a body with the building over its head, and there was
/// nothing else there. He was falling at terminal speed when the clip
/// ended.
///
/// So it is a box round the foot now, as wide as the deck and half a
/// metre clear at each side, running west from the foot to past where any
/// course could reach. Everything else gets its stair.
fn clear_of_the_bridge(reaches: f32) -> Aabb {
    let foot = crate::bridge::foot(reaches);
    let half = crate::bridge::WIDE * 0.5 + CLEAR_OF_THE_BRIDGE;
    let deep = DEEP * 4.0;

    Aabb::new(
        vec3(foot.x - OUT * 4.0, -deep, foot.z - half),
        vec3(foot.x + CLEAR_OF_THE_BRIDGE, deep, foot.z + half),
    )
}

/// The courses that carry any flat pad down to the ground it stands on.
///
/// **One account of it, because the building is not the only cluster.**
/// `world::riding` says why a cluster is carried rigidly and what a base is
/// for: the village is 81 metres out, 58 long, and laid tangent it leaves
/// its barn standing 2.98 metres clear of the ground at one corner. The
/// same courses close that gap as close the building's, so they are written
/// here once and the village asks for them rather than growing a second
/// copy.
///
/// `anchor` is the flat spot the cluster is carried from, which is what the
/// fall is measured out from: the world's middle for the building, the
/// village's own middle for the village. `stops` is a line the west face
/// may not pass, or nothing.
pub fn courses(pad: Aabb, anchor: Vec3, stops: Option<f32>) -> Vec<(Aabb, Vec3)> {
    let whole = pad;
    let step = OUT / COURSES as f32;
    let stops = stops.unwrap_or(f32::MIN);
    let mut out = Vec::new();

    for course in 0..COURSES {
        let inner = course as f32 * step;
        let outer = inner + step;
        let near = vec3((whole.min.x - outer).max(stops), 0.0, whole.min.z - outer);
        let far = vec3(whole.max.x + outer, 0.0, whole.max.z + outer);
        let held = Aabb::new(
            vec3((whole.min.x - inner).max(stops), 0.0, whole.min.z - inner),
            vec3(whole.max.x + inner, 0.0, whole.max.z + inner),
        );

        // the four sides of this course, each the full width so the
        // corners are covered twice rather than not at all
        for (side, way) in [
            (Aabb::new(near, vec3(far.x, 0.0, held.min.z)), Vec3::NEG_Z),
            (Aabb::new(vec3(near.x, 0.0, held.max.z), far), Vec3::Z),
            (
                Aabb::new(
                    vec3(near.x, 0.0, held.min.z),
                    vec3(held.min.x, 0.0, held.max.z),
                ),
                Vec3::NEG_X,
            ),
            (
                Aabb::new(
                    vec3(held.max.x, 0.0, held.min.z),
                    vec3(far.x, 0.0, held.max.z),
                ),
                Vec3::X,
            ),
        ] {
            // **A side the clamp has closed is no side.** West of `stops`
            // there is nothing to lay, so the courses out there come out
            // with no width at all, and a box with no width is a thing
            // with two faces in one plane rather than a piece of rock.
            if side.size().x <= 0.0 || side.size().z <= 0.0 {
                continue;
            }

            out.extend(along(&side, way, course, anchor));
        }
    }

    out
}

/// One side of one course, cut into pieces short enough that the ground
/// under each is the same depth all along it.
fn along(side: &Aabb, way: Vec3, course: usize, anchor: Vec3) -> Vec<(Aabb, Vec3)> {
    let size = side.size();
    let long = size.x.max(size.z);
    let many = (long / SEGMENT).ceil().max(1.0) as usize;
    let step = if size.x > size.z { Vec3::X } else { Vec3::Z };
    let each = long / many as f32;

    (0..many)
        .map(|n| {
            let from = side.min + step * (n as f32 * each);
            let to = from + step * each + (size - step * long);
            let middle = (from + to) * 0.5;
            // how far this piece is from the spot its cluster is carried
            // from, which is what says how far the ground under it has
            // fallen away from the pad's own plane
            let away = glam::vec2(middle.x - anchor.x, middle.z - anchor.z).length();
            let falls = crate::world::drops_over(away);
            let top = -falls * course as f32 / COURSES as f32;
            // down to `DEEP` under the ground under this piece, whichever
            // course it is. See `DEEP`.
            let foot = -falls - DEEP;

            (
                Aabb::new(vec3(from.x, foot, from.z), vec3(to.x, top, to.z)),
                way,
            )
        })
        .collect()
}

/// How long a piece of a course is cut.
///
/// Six metres, which puts the ground's own fall along one piece under a
/// tenth of what a step is out where the rock stands.
pub const SEGMENT: f32 = 6.0;

/// How far a riser is drawn past the top of the course outside it.
///
/// **Because the course outside is a shade lower than this one's own
/// fall says.** A piece works out its step from the fall at its own
/// distance, and the piece beyond it is further out, so its top sits
/// a centimetre or two under where the one inside would put it. Drawn
/// to the arithmetic they part by that much and the gap is a hairline
/// of meadow seen through the stair.
const LAP: f32 = 0.05;

/// How many metres of rock one tile of the picture covers.
///
/// Two, which is the stone the bridge is founded on at the size it is cut:
/// `bridge::ballast` is a bed of gravel and loose stone, and a bed of
/// gravel the size of a room is a grey wall.
pub const TILE: f32 = 2.0;

/// The rock itself, as what stops you.
pub fn solid(room: &crate::room::Room) -> Vec<Aabb> {
    pieces(room)
        .into_iter()
        .map(|(box_, _)| box_)
        .chain(shelf(room))
        .collect()
}

/// The faces of the steps anybody can see: the top of each piece and the
/// face it drops over.
///
/// **Only those two.** A piece is a box and a box has six faces, four of
/// which are buried: the inner one is inside the course above it, the two
/// ends meet their neighbours along the side, and the bottom is metres
/// down. Drawing all six is drawing the four nobody can reach, and two
/// faces of two boxes in one plane is the fault this building has made
/// more times than any other.
///
/// Laid in the world's own metres rather than nought to one over each
/// face, since a face here is six metres long and one tile stretched over
/// that is a grey wall.
///
/// **And the two come out as two meshes**, because grass over the treads
/// and stone on the risers is Jake's call, 2026-12-18, and a draw carries
/// one picture. It is the same call he made about the terrace on
/// 2026-12-04, asked again by what the rock looks like from the field on
/// the sides the building is nowhere near: the pad reaches eight metres
/// past the walls all round, so north and east it leaves a band of
/// gravel lying in the meadow with a right angle in it and a square end.
/// Jake, flying over it: *this path looks like an unfinished thought.*
/// The flat of it is ground, which is grass; the drop is rock, which is
/// stone.
///
/// The terrace is not in here; it is `level`, and it is turf.
pub fn steps(room: &crate::room::Room) -> blitzkit::mesh::MeshData {
    let mut out = blitzkit::mesh::MeshData::default();

    for (piece, way) in pieces(room) {
        // and the face it drops over, which is the outward one.
        //
        // **As far as the course outside it and not as far as the box
        // goes.** A piece reaches `DEEP` below the ground it meets, so
        // that it has something to stand in; what shows of it is the
        // step down to its neighbour, which is this piece's own share of
        // the fall. Drawn to the foot of the box, each of the ten
        // courses hung a two metre wall below a step of a tenth of a
        // metre, and the rock read from the field as ten concentric
        // walls lying across the grass. Spec 0136, and Jake saw it in
        // the first daylight picture of the west side.
        //
        // **Its own share and not the whole fall, 2026-12-18.** That is
        // what the paragraph above says and it is not what this line
        // did: `piece.min.y + DEEP` is the ground under the piece, so
        // the innermost course, whose top is the pad plane, hung a face
        // the whole 1.28 metres down to the meadow. Each one is buried
        // in the course outside it from most angles, which is why it
        // took a camera standing at the west end of the north skirt,
        // where the courses are cut off and nothing is outside them, to
        // show what they are: Jake, flying there, *the steps read very
        // awkwardly.* What they read as is ten slabs on edge.
        let foot = piece.min.y + DEEP;
        let drops = (piece.max.y - -foot / COURSES as f32 - LAP).max(foot);
        let (one, two) = if way.x.abs() > 0.5 {
            let x = if way.x > 0.0 {
                piece.max.x
            } else {
                piece.min.x
            };

            (
                vec3(x, piece.max.y, piece.min.z),
                vec3(x, drops, piece.max.z),
            )
        } else {
            let z = if way.z > 0.0 {
                piece.max.z
            } else {
                piece.min.z
            };

            (
                vec3(piece.min.x, piece.max.y, z),
                vec3(piece.max.x, drops, z),
            )
        };

        stand(&mut out, one, two, way, TILE);
    }

    out
}

/// The tread of each course, which is the ground on top of the rock.
///
/// Laid in the field's own tile rather than the rock's, for the reason
/// `level` is: what a tread continues is the grass either side of it.
pub fn treads(room: &crate::room::Room) -> blitzkit::mesh::MeshData {
    let mut out = blitzkit::mesh::MeshData::default();

    for (piece, _) in pieces(room) {
        lay(
            &mut out,
            vec3(piece.min.x, piece.max.y, piece.min.z),
            vec3(piece.max.x, piece.max.y, piece.max.z),
            crate::field::TILE,
        );
    }

    out
}

/// And the terrace, which is one face: its top, and nothing else.
///
/// **Its own mesh and not part of `steps`.** Turf on the level and stone
/// on the steps is Jake's call, 2026-12-04, and a draw carries one
/// picture, so two pictures are two meshes.
///
/// Laid in the field's own tile rather than the rock's, since what it
/// continues is the ground either side of it.
pub fn level(room: &crate::room::Room) -> blitzkit::mesh::MeshData {
    let mut out = blitzkit::mesh::MeshData::default();

    // only its top: every side of it abuts either the first course of the
    // skirt or the garden's own ground, so a face drawn on one would be a
    // face inside rock. See `shelf`.
    for shelf in shelf(room) {
        lay(
            &mut out,
            vec3(shelf.min.x, shelf.max.y, shelf.min.z),
            vec3(shelf.max.x, shelf.max.y, shelf.max.z),
            crate::field::TILE,
        );
    }

    out
}

/// A level strip of it, face up.
fn lay(out: &mut blitzkit::mesh::MeshData, one: glam::Vec3, two: glam::Vec3, tile: f32) {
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
        tile,
    );
}

/// And an upright one, facing `way`.
fn stand(
    out: &mut blitzkit::mesh::MeshData,
    one: glam::Vec3,
    two: glam::Vec3,
    way: glam::Vec3,
    tile: f32,
) {
    let (lo, hi) = (one.min(two), one.max(two));
    let mut across = if way.x.abs() > 0.5 {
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

    // **And wound the way it faces.** Both of those lists are written
    // out for a face looking along positive x or positive z, and a face
    // looking the other way is the same four corners in the other order:
    // the normal a vertex carries is what lights it, but what decides
    // whether it is drawn at all is the order its corners come in. Taken
    // as written, the rock's south and west risers were wound inward and
    // the renderer threw away 172 of its 742 triangles. Nothing caught
    // it because a riser is a tenth of a metre tall and what shows
    // through the hole is the grass that would have been behind it.
    // Found on 2026-12-18, hunting for what the steps are for.
    if way.x < -0.5 || way.z < -0.5 {
        across.reverse();
    }

    quad(out, across, way, tile);
}

/// One face, with its picture laid in the world's own metres.
///
/// `tile` is how many metres one tile of that picture covers, which is a
/// parameter and not `TILE` because the steps wear stone and the terrace
/// wears the field's own turf, cut at different sizes.
fn quad(
    out: &mut blitzkit::mesh::MeshData,
    corners: [glam::Vec3; 4],
    normal: glam::Vec3,
    tile: f32,
) {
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
                from.dot(along.normalize_or_zero()) / tile,
                from.dot(down.normalize_or_zero()) / tile,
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

    /// Spec 0136: no piece of the rock is a step, so it is walked rather
    /// than climbed.
    ///
    /// **Which is the whole of why it is courses.** A wall would stop a
    /// body coming in from the field and would also shut the field off
    /// from the garden's own way out, and that door is what spec 0040 is
    /// built on.
    #[test]
    fn the_rock_is_walked_down_and_back_up() {
        let room = building();
        let pieces = pieces(&room);

        assert!(!pieces.is_empty(), "the rock is not there at all");

        // every piece's own fall, which is its course's share of the
        // ground's fall where it stands
        for (piece, _) in pieces.iter() {
            let away = glam::vec2(piece.center().x, piece.center().z).length();
            let fell = crate::world::drops_over(away) / COURSES as f32;

            assert!(
                fell <= crate::walk::STEP,
                "a piece {:.1} out drops {:.3}, against a step of {}",
                away,
                fell,
                crate::walk::STEP
            );
            assert!(
                fell / (OUT / COURSES as f32) < crate::walk::RAMPS,
                "a piece {:.1} out falls at {:.2}, against a ramp of {}",
                away,
                fell / (OUT / COURSES as f32),
                crate::walk::RAMPS
            );
        }
    }

    /// Spec 0136: nothing drawn of the rock hangs below the ground.
    ///
    /// **Because a piece reaches `DEEP` under the ground on purpose and
    /// its face was drawn to the foot of it.** What shows of a course is
    /// the step down to the one outside it, which is its own share of
    /// the fall and is about a tenth of a metre. Drawn two metres tall,
    /// each of the ten courses hung a wall below a step, and the rock
    /// read from the field as ten concentric walls lying across the
    /// grass. Jake saw it in the first daylight picture of the west
    /// side.
    #[test]
    fn nothing_drawn_of_the_rock_hangs_below_the_ground() {
        let room = building();
        // both meshes of it, the steps and the terrace on top: the fault
        // this guards is about where a corner is, and either could put one
        // under the ground.
        let drawn: Vec<blitzkit::mesh::Vertex> = steps(&room)
            .vertices
            .into_iter()
            .chain(level(&room).vertices)
            .collect();

        assert!(!drawn.is_empty(), "the rock is not drawn at all");

        for vertex in drawn.iter() {
            let at = vertex.position;
            let away = glam::vec2(at[0], at[2]).length();
            let ground = -crate::world::drops_over(away);

            assert!(
                at[1] >= ground - crate::walk::STEP,
                "a corner of the rock is drawn at {:.2}, which is {:.2} \
                 under the ground at {:.1} out",
                at[1],
                ground - at[1],
                away
            );
        }
    }

    /// Spec 0136: every piece of the rock meets the ground under it.
    ///
    /// **Which is what the first build got wrong.** It fell the same depth
    /// all the way round, measured at the rock's furthest corner, so at
    /// the garden's own way out it overshot by nearly two metres and a
    /// body walking down it went into a trench with the grass overhead.
    /// Spec 0302: grass over the treads, stone on the risers.
    ///
    /// **Both halves, because either alone passes while the rock is
    /// wrong.** Drop `treads` and the flats are gone and the rock is a
    /// stack of floating risers; leave the tops in `steps` as well and
    /// the gravel is still there, under the grass, in the one plane with
    /// it, which is this building's oldest fault.
    #[test]
    fn every_course_wears_grass_and_stone() {
        let room = crate::room::Room::of(crate::games());
        let many = pieces(&room).len();
        let treads = treads(&room);
        let steps = steps(&room);

        assert!(many > 0, "the rock has no courses at all");
        assert_eq!(
            treads.vertices.len(),
            many * 4,
            "{} courses want {} tread corners, not {}",
            many,
            many * 4,
            treads.vertices.len()
        );
        assert_eq!(
            steps.vertices.len(),
            many * 4,
            "{} courses want {} riser corners, not {}",
            many,
            many * 4,
            steps.vertices.len()
        );

        for vertex in treads.vertices.iter() {
            assert!(
                vertex.normal[1] > 0.99,
                "a tread faces {:?}, which is not up",
                vertex.normal
            );
        }

        for vertex in steps.vertices.iter() {
            assert!(
                vertex.normal[1].abs() < 0.01,
                "a riser faces {:?}, so a flat is still drawn in stone",
                vertex.normal
            );
        }

        // and the grass is laid where the rock's own tops are, rather
        // than somewhere a reader of two lists would have to check
        for (piece, _) in pieces(&room) {
            assert!(
                treads
                    .vertices
                    .iter()
                    .any(|vertex| (vertex.position[1] - piece.max.y).abs() < 1e-4
                        && (vertex.position[0] - piece.min.x).abs() < 1e-4
                        && (vertex.position[2] - piece.min.z).abs() < 1e-4),
                "no tread corner stands at {:?}",
                piece.min
            );
        }
    }

    /// Every face of the rock is wound the way it faces.
    ///
    /// **Because the renderer culls by winding and lights by normal, and
    /// the two are set in different places.** A face can carry the right
    /// normal, light correctly in every calculation, and never be drawn.
    /// That is what the south and west risers did from the day the rock
    /// was built until 2026-12-18: `stand` writes its corners for a face
    /// looking along positive x or positive z, and the other two sides
    /// took the same order. A riser is a tenth of a metre tall, so the
    /// hole showed the grass that would have been behind it and nobody
    /// saw a thing.
    #[test]
    fn every_face_is_wound_the_way_it_faces() {
        let room = building();

        for (what, mesh) in [
            ("the steps", steps(&room)),
            ("the treads", treads(&room)),
            ("the terrace", level(&room)),
        ] {
            assert!(!mesh.indices.is_empty(), "{} has no faces at all", what);

            for tri in mesh.indices.chunks(3) {
                let at = |n: usize| {
                    let one = &mesh.vertices[tri[n] as usize];
                    vec3(one.position[0], one.position[1], one.position[2])
                };
                let said = mesh.vertices[tri[0] as usize].normal;
                let said = vec3(said[0], said[1], said[2]);
                let wound = (at(1) - at(0)).cross(at(2) - at(0)).normalize_or_zero();

                assert!(
                    wound.dot(said) > 0.0,
                    "a face of {} says {:?} and winds {:?}, so it is culled",
                    what,
                    said,
                    wound
                );
            }
        }
    }

    /// **No riser is taller than the step it is the face of**, which is
    /// what the paragraph on [`steps`] promises and did not hold.
    ///
    /// Measured off the drawn triangles rather than off the boxes,
    /// because what went wrong was the drawing and the boxes were
    /// right. The bound is the deepest piece's own share of the fall,
    /// read from the same pieces, so a rock that grows or a world that
    /// curves harder does not have to be remembered here.
    #[test]
    fn no_riser_stands_taller_than_its_step() {
        let room = building();
        let deepest = pieces(&room)
            .iter()
            .map(|(piece, _)| -(piece.min.y + DEEP))
            .fold(0.0f32, f32::max);
        let most = deepest / COURSES as f32 + LAP + 0.01;
        let mesh = steps(&room);
        let mut worst = 0.0f32;

        for face in mesh.indices.chunks(3) {
            let (mut low, mut high) = (f32::MAX, f32::MIN);

            for corner in face {
                let y = mesh.vertices[*corner as usize].position[1];

                low = low.min(y);
                high = high.max(y);
            }

            worst = worst.max(high - low);
        }

        assert!(
            worst <= most,
            "the tallest riser drawn is {:.2} metres and one step down \
             is {:.2}, so the rock is walls and not stairs",
            worst,
            most
        );
    }

    /// **You cannot walk under the pad**, which is how Jake fell off the
    /// world on 2026-12-18.
    ///
    /// Walked in from outside at a dozen places round the rim rather
    /// than at the one he found, because the lip was a hundred and nine
    /// metres long and the spot that catches it next will not be his.
    /// A body that ends up more than five metres under the pad has gone
    /// through the ground: there is nothing down there to land on, and
    /// his was still gaining speed when the clip ended.
    #[test]
    fn nowhere_round_the_rim_drops_a_body_through_the_world() {
        let room = building();
        let pad = around(&room);
        let out = OUT + 6.0;
        let mut fell = Vec::new();
        let mut from = Vec::new();
        let mut along = pad.min.x + 2.0;

        while along <= pad.max.x - 2.0 {
            from.push((
                vec3(along, 2.0, pad.max.z + out),
                vec3(0.0, 0.0, -3.0),
                along,
            ));
            from.push((
                vec3(along, 2.0, pad.min.z - out),
                vec3(0.0, 0.0, 3.0),
                along,
            ));
            along += 6.0;
        }

        // **Under the pad and not through the world**, which is the
        // line a machine can draw. Jake's own fall had nothing under it
        // at all and was still gaining speed when the clip ended, but a
        // body that walks in under the lip anywhere else lands on
        // whatever that stretch of the building has down there: the
        // bath house's roof slab at -3.3 is what these walks found. Both
        // are the same fault and neither is a floor you meant to be on.
        // The garden's own lawn sits half a metre under the pad, so the
        // line is below that and well above the slab.
        let under = top(room.reaches) - 1.5;

        for (at, wish, _) in &from {
            let ended = walked(&room, *at, *wish, 1200);

            if ended.y < under {
                fell.push((at.x, at.z, ended.y));
            }
        }

        assert!(
            fell.is_empty(),
            "{} of {} walks into the rock ended under the pad, the first \
             from {:.1} {:.1} and down at {:.2}, where the floor is {:.2}",
            fell.len(),
            from.len(),
            fell[0].0,
            fell[0].1,
            fell[0].2,
            top(room.reaches)
        );
    }

    /// Spec 0302: the pad is a floor you walk on, not a bank round a
    /// hole.
    ///
    /// **Dropped, walked off and walked back**, because each of the
    /// three is a different way for this to be wrong. Nothing to stand
    /// on and a body falls past the pad to the field a metre below.
    /// Nothing to climb and the rim is a wall from the inside, which is
    /// what it was: a body walked north from the middle of the
    /// rectangle fell to -1.08 and stopped dead against the innermost
    /// course.
    #[test]
    fn the_terrace_is_walked_on_and_off() {
        let room = building();
        // the middle of the quarter the picture is of: north of the
        // garden, inside the pad, and the piece of it that had nothing
        // in it at all. Read off the two rather than written down, so a
        // garden that grows north does not quietly move this somewhere
        // that was never empty.
        let pad = around(&room);
        let garden = crate::garden::ground(room.reaches);
        let spot = vec3(
            (garden.min.x + garden.max.x) * 0.5,
            0.0,
            (garden.max.z + pad.max.z) * 0.5,
        );
        let wide = shelf(&room)
            .into_iter()
            .find(|piece| {
                piece.min.x <= spot.x
                    && piece.max.x >= spot.x
                    && piece.min.z <= spot.z
                    && piece.max.z >= spot.z
            })
            .unwrap_or_else(|| {
                panic!(
                    "no floor is laid at {:.1} {:.1}, which is the middle of \
                     the empty quarter",
                    spot.x, spot.z
                )
            });
        let top = wide.max.y;
        let middle = vec3(spot.x, top + 3.0, spot.z);
        let stood = walked(&room, middle, Vec3::ZERO, 300);

        assert!(
            (stood.y - top).abs() < 0.05,
            "dropped on the terrace at {:.1} {:.1} a body came to rest at              {:.2}, where the floor is {:.2}",
            middle.x,
            middle.z,
            stood.y,
            top
        );

        // off the north rim, down the steps and out into the field
        let out = walked(&room, stood, vec3(0.0, 0.0, 3.0), 1800);

        assert!(
            out.z > wide.max.z + 9.0,
            "walking north off the terrace got to {:.2} {:.2}, and the              rim is at {:.2}",
            out.y,
            out.z,
            wide.max.z
        );

        // **And not back up them, which is not this spec's doing.** A
        // body walked south from the field stops at the rock's outer
        // courses and stands on the field's own patch inside them, and
        // it does that with this floor and without it: the same walk
        // against the clamped shelf ends at the same spot, to the
        // centimetre. The rock is walkable down and not up, which is
        // its own fault and wants its own fix. What this says is that
        // filling the pad did not cause it.
    }

    /// A body let loose with the walk the game uses, against everything
    /// that holds one up outdoors.
    fn walked(room: &crate::room::Room, from: Vec3, wish: Vec3, steps: usize) -> Vec3 {
        let reaches = room.reaches;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..steps {
            let mut out = room.without_the_far_room();

            out.extend(crate::roof::solid(room));
            out.extend(solid(room));

            let mut all = crate::walk::upright(&out);

            all.extend(crate::field::things_turned(reaches, at));

            if crate::field::underfoot(&out, at) {
                all.push(crate::field::ground_turned(at));
            }

            let (went, fell) =
                crate::walk::walk_turned(at, wish, falling, 0.45, 1.0 / 60.0, &all, true);

            at = went;
            falling = fell;
        }

        at
    }

    /// Spec 0307: the rock is walked up as well as down.
    ///
    /// **Out in the field and inward**, which is the direction nobody
    /// tested. `the_terrace_is_walked_on_and_off` walks off the north rim
    /// and out, and a body that can get down a flight can be stopped
    /// halfway back up it by one riser: that is what this was.
    ///
    /// Asked of the whole north face a body can reach, because the one
    /// that stalled was at two x of the six first tried and the five
    /// round it were fine. A riser seven millimetres over the walk's
    /// reach is not a place, it is a coincidence of where the body's feet
    /// were when it arrived.
    #[test]
    fn the_rock_is_walked_up_from_the_field() {
        let room = building();
        let pad = around(&room);
        let top = top(room.reaches);

        for x in [
            -45.0f32, -40.0, -35.0, -30.0, -25.0, -20.0, -15.0, -10.0, -5.0,
        ] {
            let out = vec3(x, 0.0, pad.max.z + 12.0);
            let away = glam::vec2(out.x, out.z).length();
            let stood = walked(
                &room,
                vec3(out.x, -crate::world::drops_over(away) + 2.0, out.z),
                Vec3::ZERO,
                240,
            );
            let went = walked(&room, stood, -Vec3::Z * 3.0, 600);

            assert!(
                went.y > top - 0.15,
                "walking south out of the field at x {:.1} the body got to \
                 {:.2} {:.2} and stopped {:.2} under the rock's own floor \
                 at {:.2}",
                x,
                went.z,
                went.y,
                top - went.y,
                top
            );
            assert!(
                went.z < pad.max.z,
                "at x {:.1} the body never reached the rim at {:.2}: it is \
                 at {:.2}",
                x,
                pad.max.z,
                went.z
            );
        }
    }

    #[test]
    fn the_rock_reaches_the_ground() {
        let room = building();
        let pieces = pieces(&room);

        for (piece, _) in pieces.iter() {
            let middle = piece.center();
            let away = glam::vec2(middle.x, middle.z).length();
            let ground = -crate::world::drops_over(away);

            assert!(
                piece.max.y <= 0.0,
                "a piece stands {:.3} over the building's pad",
                piece.max.y
            );
            assert!(
                piece.max.y >= ground - crate::walk::STEP,
                "a piece {:.1} out tops at {:.3} where the ground is {:.3}",
                away,
                piece.max.y,
                ground
            );
            assert!(
                piece.min.y <= ground,
                "a piece {:.1} out has its foot at {:.3}, over a ground at {:.3}",
                away,
                piece.min.y,
                ground
            );
        }

        // and it is a frame round the building rather than a lid over it
        let whole = around(&room);

        for (piece, _) in pieces.iter() {
            assert!(
                piece.min.x <= whole.min.x
                    || piece.max.x >= whole.max.x
                    || piece.min.z <= whole.min.z
                    || piece.max.z >= whole.max.z,
                "a piece lies inside the footprint, where the cellar is"
            );
        }
    }

    /// Spec 0411: no course of rock stands where the street is paved.
    #[test]
    fn no_course_of_rock_stands_in_the_street() {
        let room = building();
        let track = crate::village::track(room.reaches);
        let mut worst: Option<(Aabb, f32)> = None;

        for (piece, _) in pieces(&room) {
            let over = (piece.max.x.min(track.max.x) - piece.min.x.max(track.min.x))
                .min(piece.max.z.min(track.max.z) - piece.min.z.max(track.min.z));

            if over > 1e-3 && worst.is_none_or(|(_, was)| over > was) {
                worst = Some((piece, over));
            }
        }

        assert!(
            worst.is_none(),
            "a course of rock stands {:?} into the street, which runs {:?} to {:?}",
            worst.map(|(piece, over)| (piece.min, piece.max, over)),
            track.min,
            track.max
        );
    }

    /// Spec 0411: and the street brings its own ground, so the cut is not
    /// a hole.
    ///
    /// **The footing and not the rock.** `village::footings` gives every
    /// thing out there a footing down to the ground under it, and the
    /// track is one of them. What this asks is that the footing reaches
    /// the whole of what the cut took, since a footing narrower than the
    /// street would leave the rim the rock used to hold.
    #[test]
    fn the_street_keeps_its_own_footing_where_the_rock_is_cut() {
        let room = building();
        let reaches = room.reaches;
        let track = crate::village::track(reaches);
        let under = crate::village::footings(reaches)
            .into_iter()
            .find(|one| {
                one.min.x <= track.min.x
                    && one.max.x >= track.max.x
                    && one.min.z <= track.min.z
                    && one.max.z >= track.max.z
            })
            .expect("the street has no footing of its own under it");

        assert!(
            under.max.y >= track.min.y - 1e-3,
            "the street's footing stops at {:.3} and the street's own slab \
             starts at {:.3}, so there is air between them",
            under.max.y,
            track.min.y
        );
        assert!(
            under.size().y > 0.0,
            "the street's footing has no depth to it"
        );
    }

    /// Spec 0411: and the skirt closes again beside the street, so what
    /// was cut is the street's own width and not a gap in the rock.
    ///
    /// **North of it and not south.** The street is ten metres wide and
    /// the skirt is eight, so over the nineteen metres where they meet
    /// the street covers the whole of the south band and arrives at the
    /// pad's own south west corner, which is what it is supposed to do.
    /// What has to still be rock is the west skirt past the kerb.
    #[test]
    fn the_rock_closes_again_beside_the_street() {
        let room = building();
        let track = crate::village::track(room.reaches);
        let pieces = pieces(&room);
        let pad = around(&room);
        let covered = |at: glam::Vec2| {
            pieces.iter().any(|(piece, _)| {
                at.x >= piece.min.x
                    && at.x <= piece.max.x
                    && at.y >= piece.min.z
                    && at.y <= piece.max.z
            })
        };
        let mut asked = 0;

        for past in [0.5f32, 2.0, 5.0] {
            for n in 0..=8 {
                let at = glam::vec2(
                    pad.min.x - OUT + (OUT - 0.2) * (n as f32 / 8.0) + 0.1,
                    track.max.z + past,
                );

                asked += 1;

                assert!(
                    covered(at),
                    "no rock stands at {:?}, which is {:.1} metres north of \
                     the street and inside the west skirt",
                    at,
                    past
                );
            }
        }

        assert_eq!(asked, 27, "the sweep did not walk the skirt");
    }
}
