//! What is through the door at the top of the bridge. Spec 0056.
//!
//! **Nothing here exists until the bridge does**, which is until every room
//! has given up what it asks: spec 0054's rule, read from the same list, so
//! somebody who never finds the trail cannot tell any of this is here.
//!
//! **A hall and its steading and not a hall alone.** The myth gives Valhalla
//! as one great building and Jake asked for somewhere village-like, and a
//! Norse settlement is both at once: a longhouse with smaller buildings
//! round it. Spec 0055 carries the argument.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use blitzkit::collision::Aabb;
use glam::{vec3, vec4, Vec3, Vec4};

use crate::trail::Trail;

/// How far the ground runs west from the landing's far edge, and how far
/// across.
///
/// **It used to be thirty-two of the thirty-five metres there were.** The
/// field drew a slab round the gate that stopped at `field::GROUND_REACH`
/// and the sky was a backdrop sized to clear that slab, so a place out past
/// it hung through the weather, and from the top of a hundred-metre run
/// there were thirty-five metres of room. Neither bound is there now: the
/// ground follows whoever looks at it, per `field::ground`, and what is
/// drawn out there is the ball itself. So this is thirty-two because the
/// steading wants thirty-two, and the run west of it is `bridge::RUN`'s own
/// question.
pub const DEEP: f32 = 32.0;
pub const SPAN: f32 = 46.0;

/// How thick its ground is, which is only what you see of the edge.
pub const GROUND_DEEP: f32 = 1.4;

/// How far its ground lies under the landing's.
///
/// **Because the two lap, and two tops at one height that lap is the fault
/// this building has fought six times.** The ground runs a metre back
/// under spec 0055's landing so that a walk across does not meet two faces
/// at the walking surface, and with both tops at 26.0 exactly that metre
/// was a 1 by 46 band of z-fighting: Jake stood at the top of the bridge
/// and saw it stippling.
///
/// Lapping is the right move when one face ends up buried. Flush and
/// lapped, neither is: they are both on show in one plane.
///
/// Two centimetres, which is `field::DROP` and is there for exactly this
/// reason, the field's ground under the garden's. What it costs is a two
/// centimetre step on the way through, which `walk` takes without
/// noticing.
pub const UNDER: f32 = 0.02;

/// The hall: how long, how wide, how high to the eaves and how high to the
/// ridge.
///
/// **Twenty-four by twelve.** Nine is a real longhouse and twelve is
/// not, and the hall was nine until Jake walked it: *the hall feels
/// too narrow which makes it hard to walk around.* What he was walking
/// was not the width. The benches take one and a tenth off each flank
/// and the posts stand just inside them, so of nine metres across,
/// four and a half were bench, post and hearth and the aisle each side
/// of the fire was one metre forty-five, with a post every three
/// metres pinching it. Three more metres across is three more metres
/// of aisle, half each side, and nothing in here gets smaller: space
/// is free up here and the things in the room were right.
pub const HALL_LONG: f32 = 24.0;
pub const HALL_WIDE: f32 = 12.0;
pub const HALL_EAVES: f32 = 3.4;
pub const HALL_RIDGE: f32 = 6.6;

/// How wide the hall's door is and how high.
pub const DOOR_WIDE: f32 = 2.4;
pub const DOOR_HIGH: f32 = 2.8;

/// Where the middle of this place is: west of the landing by half its own
/// depth, on the line you walk in on.
pub fn at(reaches: f32) -> Vec3 {
    let top = crate::bridge::top(reaches);

    vec3(
        top.x - crate::bridge::LANDING_OUT - DEEP * 0.5,
        top.y - UNDER,
        top.z,
    )
}

/// Its ground, as the one slab.
///
/// Lapped back under the landing by a stride, because two faces at the
/// walking surface stop a walk dead and `walk` reports nothing at all, and
/// [`UNDER`] below it over that lap, because two tops in one plane
/// stipple.
pub fn ground(reaches: f32) -> Aabb {
    let middle = at(reaches);
    let east = crate::bridge::top(reaches).x - crate::bridge::LANDING_OUT + 1.0;

    Aabb::new(
        vec3(
            middle.x - DEEP * 0.5,
            middle.y - GROUND_DEEP,
            middle.z - SPAN * 0.5,
        ),
        vec3(east, middle.y, middle.z + SPAN * 0.5),
    )
}

/// How big this place's own ball is, under spec 0298.
///
/// **A world of its own and not a shelf on the big one.** Jake, 2026-12-15:
/// *make valhalla its own sphere, planet, far above the world below but
/// self consistent.* The steading is 33 metres by 46, so the radius is
/// what decides whether that reads as a little planet or as a very slight
/// hill: at 80 the far side of the yard drops 6.7 metres and leans 24
/// degrees, at 160 it drops 3.4 and leans 12.
///
/// **80 is Jake's pick, 2026-12-15**, off four renders of the view out from
/// the landing at 80, 160, 400 and 1000. You stand on the ball and look a
/// little down, so a tighter one curves away under you faster and hands the
/// sky back; a bigger one holds its ground up near eye level and fills the
/// frame. What it costs is [`set_into`], which doubles as the radius halves.
pub const BALL: f32 = 80.0;

/// Where its ball touches the flat plan these coordinates are written in.
///
/// **At the foot of the rainbow, because that is the one point that cannot
/// move.** `domed` is the identity here, so the bridge still meets the
/// ground it always met; crowned anywhere else the landing sinks by the
/// drop over the distance, which crowned at the hall is two and a half
/// metres, and you step off the last tread into a hole you cannot climb
/// back out of.
///
/// It does mean the steading sits on one flank rather than round the
/// crown, which is a thing to spread out and not a thing to solve here.
pub fn crown(reaches: f32) -> Vec3 {
    let here = at(reaches);

    vec3(
        crate::bridge::top(reaches).x - crate::bridge::LANDING_OUT,
        here.y,
        here.z,
    )
}

/// The middle of that ball, in the same flat plan.
pub fn core(reaches: f32) -> Vec3 {
    crown(reaches) - Vec3::Y * BALL
}

/// A flat point of this place's plan, bent onto its own ball.
///
/// The same map the world is laid on, [`crate::world::onto`], about a
/// middle of our own and a hundredth of the radius. Still flat
/// coordinates on the way out: the carry onto the big world comes after,
/// in [`rides`].
pub fn domed(reaches: f32, flat: Vec3) -> Vec3 {
    let crown = crown(reaches);

    crown - Vec3::Y * BALL + crate::world::onto(BALL, flat - crown)
}

/// How far above its own ground this place's ball still holds you.
///
/// **Because a ball this small is not the world and should not pretend to
/// be.** Spec 0298. Standing on it your up is its own, which twenty
/// metres from the crown is fourteen degrees off the big world's; fly
/// away and it has to hand you back. Set over the hall's ridge with room
/// to spare, so nothing you can walk or stand on is outside it.
pub const HOLDS_UP_TO: f32 = 30.0;

/// Which way is up at a point, if that point is on this place's ball.
///
/// `None` anywhere else, which is the big world's answer and the caller's
/// to fall back on.
///
/// **Not out over the bridge, which height alone cannot tell you.** A
/// point sixty metres out along the deck is still within [`HOLDS_UP_TO`]
/// of a ball this small, because the ball has curved away underneath it,
/// and claiming it tipped the player's head forty degrees while they
/// stood on the rigid bridge. The bridge comes in from the east and is
/// the one built thing up here that is not on this ball, so the cut is
/// the east edge of the slab [`ground`] lays, which laps a metre under
/// the landing: the hand-off happens where the lane crosses the crown and
/// the two ups agree.
///
/// **And east is the whole of the question**, since [`patch_at`] made the
/// ground the ball rather than that slab. The other three edges were
/// refusing a body standing on this ball, and the big world answered for
/// it: twenty-nine degrees of tilt, leaning a different way out of each
/// edge. They are not far out, either. The slab's west edge is the hall's
/// own west gable, so one step past that wall was a step into the big
/// world's up. Jake, 2026-12-16: *i still walk slightly tilted to the
/// right or the left.*
///
/// **And the cut is only the crown's own side of the ball**, per
/// [`crowned`]. The flat reading comes east again round the back, which
/// cost nothing while the far side was unreachable and everything once it
/// was not: the walk reads this to know which way it falls, so the bottom
/// of the ball was a ring of ground that threw you off. The bridge is over
/// one hemisphere and the other cannot hold it.
pub fn up_at(reaches: f32, at: Vec3) -> Option<Vec3> {
    let up = stands(reaches, at)?;
    let out = at - carried_core(reaches);

    // **Set down in this ball's own frame and not the world's.** The two
    // are the rigid carry and the bending, and they part company by more
    // the higher this place stands: see [`sets_down`].
    if out.dot(crowned(reaches)) > 0.0 && over_the_lane(reaches, off_the_top(reaches, at)) {
        return None;
    }

    Some(up)
}

/// Which way is up at a point, if this ball holds that point at all.
///
/// The height alone, with nothing said about the bridge, which is what
/// the eye wants: it can ask what the feet are standing on and so does
/// not need a line drawn on the map. [`up_at`] is this and the lane.
pub fn stands(reaches: f32, at: Vec3) -> Option<Vec3> {
    let out = at - carried_core(reaches);
    let over = out.length() - BALL;

    (over > -GROUND_DEEP * 2.0 && over < HOLDS_UP_TO).then(|| out.normalize_or(Vec3::Y))
}

/// Whether a flat point is out over the bridge's own lane.
///
/// **A lane and not a half of the map.** The cut was every point east of
/// the slab, which is a line drawn clean across ball ground: walking home
/// from the north-west Jake crossed it twenty-seven metres north of the
/// bridge, standing on this ball with nothing above him, and the view
/// swung twenty-two degrees at the rate it turns. *the camera did a
/// rotation out of nowhere*, 2026-12-16.
///
/// So it is the deck's own width, and it stops where the ball has curved
/// [`HOLDS_UP_TO`] below the crown: past that nothing on the deck is near
/// enough for this ball to claim, and the lane would only be taking the
/// ball's own ground away from a body walking round underneath it.
fn over_the_lane(reaches: f32, here: Vec3) -> bool {
    let crown = crown(reaches);
    let east = (2.0 * BALL * HOLDS_UP_TO).sqrt();

    here.x > ground(reaches).max.x
        && here.x < crown.x + east
        && (here.z - crown.z).abs() < crate::bridge::LANDING_WIDE * 0.5
}

/// Which way the crown stands from this ball's middle, out where it hangs.
///
/// The ball's own north, and the half of it the bridge comes in over.
fn crowned(reaches: f32) -> Vec3 {
    let top = crate::bridge::rides_on_top(reaches, blitzkit::mesh::Transform::at(crown(reaches)))
        .position;

    (top - carried_core(reaches)).normalize_or(Vec3::Y)
}

/// This ball's middle, out where it actually hangs.
pub fn carried_core(reaches: f32) -> Vec3 {
    crate::bridge::rides_on_top(reaches, blitzkit::mesh::Transform::at(core(reaches))).position
}

/// How far a rigid thing of this span is set into the ball.
///
/// **Two thirds of what its ends would otherwise fly by.** Spec 0298. A
/// flat thing laid tangent on a ball touches at one point and rises away
/// from it as the square of the distance: the hall is twenty four metres
/// across, so tangent at its middle its ends stand 0.90 of a metre clear.
/// Sunk, it straddles instead, buried in the middle and proud at the
/// ends.
///
/// **And not half, which is where this started, because the ends are
/// where the door is.** Proud 0.45 at the gable plus the floor's own
/// depth is a rise of 0.509 into the hall against a `walk::STEP` of
/// 0.42, and that is a door you walk up to and stop at. Jake, 2026-12-16,
/// having done exactly that for sixteen seconds: *getting in is hard
/// now.* At two thirds the rise is 0.36 and the hall is 0.15 deeper in
/// its ground at the middle, which on a wall 3.4 to the eaves is nothing
/// to look at. A doorstep was the other way and cost more than it was
/// worth: raised in the opening it is a lump in the floor plan, where
/// the stone and the boards are in one frame; laid outside it is a step
/// the people walking the hall press into and cannot climb.
///
/// It is the whole thing that sinks and not each box, which is why
/// [`rides_from`] exists: nothing inside a building moves relative to
/// anything else in it.
pub fn set_into(span: f32) -> f32 {
    let half = span * 0.5;

    (half * half / (2.0 * BALL)) * 2.0 / 3.0
}

/// Where a building rides from: its own middle, on the plan.
pub fn sits(one: &Built) -> Vec3 {
    one.at
}

/// A point of a building, written where it stands and sunk by that
/// building's own [`set_into`].
///
/// **The bed belongs to the piece and not to the anchor.** This used to
/// be done by handing [`rides_from`] an anchor dropped by the bed, which
/// does nothing at all: that function measures the piece from the anchor
/// it is given and leans the offset, so a dropped anchor has the same
/// drop added straight back. Measured at both gables, the hall touched
/// the ball at its middle and flew 0.90 at its ends, which is the whole
/// fly rather than the half it was meant to straddle, and from eight
/// metres away you could see daylight under the wall. Jake, 2026-12-15:
/// *the building/houses don't lay on the curve.*
pub fn bedded(one: &Built, at: Vec3) -> Vec3 {
    at - Vec3::Y * set_into(one.wide.max(one.long))
}

/// A piece of a building, bedded into the ball and carried onto it.
pub fn rides_built(
    reaches: f32,
    one: &Built,
    stood: blitzkit::mesh::Transform,
) -> blitzkit::mesh::Transform {
    rides_from(
        reaches,
        sits(one),
        blitzkit::mesh::Transform {
            position: bedded(one, stood.position),
            ..stood
        },
    )
}

/// And back off the ball into the flat plan, the inverse of [`domed`].
///
/// **Read by the tests and by nothing else yet**, the way `solid` is: a
/// walk up here is set out in flat terms and has to be read back in them.
#[cfg(test)]
pub fn undomed(reaches: f32, on: Vec3) -> Vec3 {
    crown(reaches) + crate::world::off(BALL, on - core(reaches))
}

/// And the turn a levelled thing standing there wears.
pub fn leaning(reaches: f32, flat: Vec3) -> glam::Quat {
    let up = (domed(reaches, flat) - core(reaches)).normalize_or(Vec3::Y);

    glam::Quat::from_rotation_arc(Vec3::Y, up)
}

/// What everything up here is drawn through: bent onto this place's own
/// ball, then carried onto the big one.
///
/// **One function, because the two have to happen in that order and in
/// that frame.** Each draw used to call `bridge::rides_on_top` straight,
/// and the lesson of the roof pitches is that a turn applied after a
/// carry throws the carry away. So the lean goes in here, inside, where
/// nobody at a call site has to remember it.
pub fn rides(reaches: f32, stood: blitzkit::mesh::Transform) -> blitzkit::mesh::Transform {
    rides_from(reaches, stood.position, stood)
}

/// And the same for a thing that is part of something bigger, which stands
/// where that bigger thing stands.
///
/// **A building is rigid and the ground under it is not.** Spec 0297.
/// Bend each of a building's boxes about its own middle and the building
/// stops being one thing: the hall is twenty four metres long, so its
/// gable ends are flat chords that fly nearly half a metre off a ball this
/// size, which is more than `walk::STEP` and is a door you cannot get in
/// at. The posts inside it float by the same amount. So a building takes
/// one point, sits tangent there, and everything in it keeps the place it
/// always had relative to that point.
///
/// The ground is the opposite and wants each piece on its own, which is
/// what makes it a curve rather than a lid. That is `rides`, where the
/// anchor is the thing itself.
pub fn rides_from(
    reaches: f32,
    anchor: Vec3,
    stood: blitzkit::mesh::Transform,
) -> blitzkit::mesh::Transform {
    let on = domed(reaches, anchor);
    let lean = leaning(reaches, anchor);

    crate::bridge::rides_on_top(
        reaches,
        blitzkit::mesh::Transform {
            position: on + lean * (stood.position - anchor),
            rotation: lean * stood.rotation,
            scale: stood.scale,
        },
    )
}

/// How big a piece a floor up here is cut into, and how far the pieces
/// lap.
///
/// **Because a box cannot curve.** The floor was one slab, which is right
/// on a flat world and is a tilted lid on a round one: domed whole it
/// leans by the angle at its middle and leaves the far corners four
/// metres in the air. Cut into pieces, each piece sits on the ball where
/// it is and the chord under a piece this size is a centimetre and a
/// quarter, which is a thirtieth of a step.
///
/// **The yard's ground is not cut into these any more**, per `PATCH`: a
/// tile is tangent at its own middle rather than under your feet, so what
/// you walk on is one piece carried with you and the tiles are the
/// hall's floor alone.
///
/// They lap because two faces meeting at the walking surface stop a walk
/// dead and `walk` reports nothing at all, which this building has found
/// three times. A lap buries both of them inside the neighbour.
pub const GROUND_TILE: f32 = 4.0;
pub const GROUND_LAP: f32 = 0.6;

/// And the hall's floor, for the same reason and one more.
///
/// **A floor is laid to the ground and a building is not.** Spec 0297.
/// The walls and the roof are one rigid thing and sit tangent where the
/// hall sits, so its gable ends stand a little proud of the ball; the
/// floor cannot do that, because the threshold at the door is then the
/// hall's own step plus whatever the gable is flying by, and on a ball
/// this size that came to 0.46 against a `walk::STEP` of 0.42. Measured
/// at the door on 2026-12-15: you walked up to it and stopped.
///
/// Laid in pieces it follows the ball, the step at the door is the step
/// the hall always had, and the walls still meet it: half the sag down at
/// the gables puts their feet below the floor's top rather than above it.
pub fn floor_tiles(reaches: f32) -> Vec<Aabb> {
    tiled(floor(reaches))
}

/// A slab cut into pieces of about `tile`, lapping by `lap`.
fn tiled_by(slab: Aabb, tile: f32, lap: f32) -> Vec<Aabb> {
    let size = slab.max - slab.min;
    let across = (size.x / tile).ceil().max(1.0);
    let along = (size.z / tile).ceil().max(1.0);
    let mut out = Vec::new();

    for ix in 0..across as usize {
        for iz in 0..along as usize {
            let low = vec3(
                slab.min.x + ix as f32 * size.x / across - lap * 0.5,
                slab.min.y,
                slab.min.z + iz as f32 * size.z / along - lap * 0.5,
            );
            let high = vec3(
                slab.min.x + (ix + 1) as f32 * size.x / across + lap * 0.5,
                slab.max.y,
                slab.min.z + (iz + 1) as f32 * size.z / along + lap * 0.5,
            );

            // **The lap is between the pieces and not outside them.**
            // Clamped to the slab's own edge, or the outermost pieces
            // stand thirty centimetres proud all the way round, which at
            // the hall's gable is a pale apron laid out across the lane.
            out.push(Aabb::new(low.max(slab.min), high.min(slab.max)));
        }
    }

    out
}

/// A slab cut into the ground's own pieces.
fn tiled(slab: Aabb) -> Vec<Aabb> {
    tiled_by(slab, GROUND_TILE, GROUND_LAP)
}

/// How wide the piece of this ball you actually stand on is.
///
/// **Because the ground up here is the ball and not a slab on it.** What
/// you could walk on was `ground`, which is 33 by 46 and has an edge:
/// the ball is drawn whole, so past that edge there was ground to see and
/// none to stand on. Jake, 2026-12-16: *i walked past a building and fell
/// off the planet.* The slab's west edge is the hall's own west gable, so
/// there was nothing at all to stand on past that wall.
///
/// So it is the field's answer, per `field::PATCH`: one piece, tangent
/// where you are, carried with you. The error on a tangent patch is the
/// distance from its middle squared over twice the radius, which on a
/// ball of eighty is a centimetre and a half two metres out, where the
/// step probe and the sweep both read it, and twenty at its own corner,
/// which nothing stands on.
pub const PATCH: f32 = 8.0;

/// The ground under you up here, as the piece of it you are standing on.
pub fn patch_at(reaches: f32, at: Vec3) -> blitzkit::collision::Obb {
    let core = carried_core(reaches);
    let up = (at - core).normalize_or(Vec3::Y);
    let middle = core + up * (BALL - crate::room::THICK * 0.5);

    blitzkit::collision::Obb::new(
        middle,
        glam::Quat::from_rotation_arc(Vec3::Y, up),
        vec3(PATCH, crate::room::THICK, PATCH) * 0.5,
    )
}

/// How long one stone of a sill is, how far it laps the next, how far it
/// stands out from the wall it carries, and how far it goes down under
/// the ground so that its own foot is never a face you can see.
pub const SILL_STONE: f32 = 1.0;
pub const SILL_LAP: f32 = 0.2;
pub const SILL_OUT: f32 = 0.1;
pub const SILL_DEEP: f32 = 0.6;

/// How high the shell of a building stands over the ball at a point of
/// its plan.
///
/// Negative where the ground has already covered it, which is most of the
/// way along: a bedded building is buried by [`set_into`] at its middle
/// and stands the same clear at its ends.
pub fn proud(reaches: f32, one: &Built, at: Vec3) -> f32 {
    let foot = vec3(at.x, one.at.y, at.z);
    let core = carried_core(reaches);
    let rigid = rides_built(reaches, one, blitzkit::mesh::Transform::at(foot)).position;
    let ball = rides(reaches, blitzkit::mesh::Transform::at(foot)).position;

    (rigid - core).length() - (ball - core).length()
}

/// The stones under a building's walls, each laid on the ball.
///
/// **Because a rigid thing meets a ball in one place.** Bedded, the
/// hall's walls are buried 0.45 at its middle and stand 0.45 clear at its
/// ends, and from eight metres off that is a building with daylight under
/// it. Jake, 2026-12-15: *the building/houses don't lay on the curve.*
///
/// A sill is what is actually under a stave wall and it is the piece that
/// takes the ground's unevenness, so this is the honest answer rather
/// than a patch: laid in stones that each ride their own spot, rising to
/// the wall's own foot, thickest at the ends and gone by the middle.
/// Each stone takes the greater of its two ends, so the course never
/// leaves daylight under the wall; where it stands proud of the foot it
/// reads as the plinth it is.
pub fn sill(reaches: f32, one: &Built) -> Vec<Aabb> {
    // Each wall's footprint, and how high the course over it may stand.
    //
    // **Every wall of the hall and not only the ones that reach the
    // floor.** This filtered on `min.y`, which of the six boxes drops
    // exactly one: the lintel over the doorway. So the course broke
    // where the way in is, and that is the one stretch of the wall a
    // body walks across: the hall stood with daylight under its door and
    // the floor's edge hanging over it. Jake, 2026-12-16: *the hall's
    // floor floats above the ground.* A sill runs under a wall and a
    // doorway is a hole in the wall, not a hole in the ground.
    //
    // **And that stone stops at the floor.** Everywhere else the course
    // rises to the wall's foot plus what it stands proud, which is the
    // plinth the look wants; at the gable that is 0.43, and across a way
    // in it would be a step you cannot get over, since `walk::STEP` is
    // 0.42. A threshold is flush with the boards or it is a wall.
    let standing: Vec<(Aabb, Vec3, f32)> = match one.hall {
        true => hall_walls(reaches)
            .into_iter()
            .map(|wall| {
                // **Out across the wall's thickness and not along its
                // length.** `SILL_OUT` is how far a sill stands out from
                // the face it carries, and a course grown at its ends as
                // well reaches past the wall into whatever is beyond it.
                // At a corner that is the next wall's own course and
                // nobody can tell; at the doorway it is the way in, and
                // each jamb had 0.3 of plinth standing 0.43 high inside
                // the opening. That is the fault the well had the same
                // morning, a dead end down each side of a way through.
                let across = match wall.max.x - wall.min.x >= wall.max.z - wall.min.z {
                    true => vec3(0.0, 0.0, SILL_OUT),
                    false => vec3(SILL_OUT, 0.0, 0.0),
                };

                match wall.min.y > one.at.y + 0.01 {
                    true => (wall, across, one.at.y + FLOOR_UP),
                    false => (wall, across, f32::INFINITY),
                }
            })
            .collect(),
        // **All round for a house**, which is one box standing for the
        // whole outline rather than a run of wall: it has no length and
        // no thickness, so there is no end to leave alone. The steading
        // is what said so, its plinth 0.1 short at four corners.
        false => vec![(one.walls(), vec3(SILL_OUT, 0.0, SILL_OUT), f32::INFINITY)],
    };
    // **And anything else that lands under the way in is capped
    // too.** The rule above hangs off which wall a stone belongs to,
    // and the one it names is the lintel, because that is the wall the
    // fault was found on. A stone belongs to a jamb and still laps
    // into the opening: `SILL_OUT` carries it out across the wall and
    // `tiled_by` laps one stone over the next, so where the course
    // happens to break decides whether the doorway gets a step. It
    // broke harmlessly at nine metres across and at twelve it put a
    // stone 0.29 proud in the middle of the threshold, which is a
    // trip. The question is where a stone is, not which wall it came
    // off.
    let (door, door_wide, _) = doorway(reaches);
    let in_the_way = move |stone: &Aabb| {
        one.hall
            && stone.min.z <= door.z + door_wide * 0.5
            && stone.max.z >= door.z - door_wide * 0.5
            && stone.min.x <= door.x + SILL_OUT + 0.01
            && stone.max.x >= door.x - WALL_THICK - 0.01
    };
    let mut out = Vec::new();

    for (wall, across, highest) in standing {
        let slab = Aabb::new(
            vec3(wall.min.x, one.at.y - SILL_DEEP, wall.min.z) - across,
            vec3(wall.max.x, one.at.y, wall.max.z) + across,
        );

        for stone in tiled_by(slab, SILL_STONE, SILL_LAP) {
            let over = proud(reaches, one, vec3(stone.min.x, 0.0, stone.min.z))
                .max(proud(reaches, one, vec3(stone.max.x, 0.0, stone.max.z)))
                .max(proud(reaches, one, vec3(stone.min.x, 0.0, stone.max.z)))
                .max(proud(reaches, one, vec3(stone.max.x, 0.0, stone.min.z)));

            if over <= 0.0 {
                continue;
            }

            let top = match in_the_way(&stone) {
                true => highest.min(one.at.y + FLOOR_UP),
                false => highest,
            };

            out.push(Aabb::new(
                stone.min,
                vec3(stone.max.x, (one.at.y + over).min(top), stone.max.z),
            ));
        }
    }

    out
}

/// Where a point written in these coordinates actually stands, if it is up
/// here at all.
///
/// **Carried and not placed**, per spec 0136. Every other room is laid on
/// the ground plan and [`crate::world::placed`] is the map for it: a flat
/// `x` is a distance along the ground, and the map bends it onto the ball.
/// This hall is level and stays level, so it rides the ground rigidly from
/// the bridge's top, and its own coordinates are a local frame rather than
/// a plan.
///
/// The two answers agree while the anchor is near the ground and come apart
/// with its height, because placing stretches an arc by the radius plus the
/// height over the radius. At twenty-six metres up that was eight parts in
/// a thousand, and what it cost was the camera for `valhalla-hall` standing
/// on the hall's roof photographing its shingles. At fifteen hundred it is
/// half as much again: the same camera stood twenty-two metres west of the
/// hall with nothing under it.
///
/// `None` for a point that is not up here, which is every other pose in the
/// building.
pub fn carries_pose(reaches: f32, flat: Vec3) -> Option<Vec3> {
    if !up_here(reaches, flat) {
        return None;
    }

    // **And a pose indoors is carried by the hall and not by the
    // landing.** The two frames are anchored twelve metres apart on a
    // ball eighty across, which is nine degrees, and the hall is
    // twenty-four metres long: at the far end of it the two answers are
    // metres apart. The camera for `valhalla-hall` was written two
    // metres inside the door looking at a point at eye height down the
    // aisle, and what it looked at stood seven metres over the boards,
    // which is why that picture had been filling with ceiling. Measured,
    // 2026-12-16: the feet 0.585 over the boards, the look 7.072.
    //
    // The hall's own frame is the one the boards are in, so a pose
    // written at the floor line lands on the floor by construction,
    // bedding and all. — `tests::the_halls_pose_is_in_the_halls_own_frame`
    if indoors(reaches, flat) {
        let one = hall(reaches);

        return Some(rides_built(reaches, &one, blitzkit::mesh::Transform::at(flat)).position);
    }

    Some(crate::world::about(crate::bridge::top(reaches), flat))
}

/// Whether a flat point is in the hall's own room: its air, down to the
/// boards and up to the ridge.
///
/// **The flat reading of [`under_a_roof`]**, which asks the same question
/// of a point already placed. Both exist because the two callers hold the
/// point at different ends of the map.
pub fn indoors(reaches: f32, flat: Vec3) -> bool {
    let one = hall(reaches);
    let air = inside(reaches);

    Aabb::new(
        vec3(air.min.x, one.at.y - 0.5, air.min.z),
        vec3(air.max.x, one.at.y + HALL_RIDGE, air.max.z),
    )
    .contains_point(flat)
}

/// And back again, which is how a thing that asked [`carries_pose`] reads
/// its own answer.
///
/// **The same two maps, used the same way round.** A pose carried up here
/// and read back with [`crate::world::flattened`] comes back twenty-two
/// metres from where it was asked for, which is the placing's error seen
/// from the other side. `tests::stood` checks every pose it sets, so what
/// it checks against has to be the undoing of what it did.
///
/// **And the undoing itself is [`off_the_top`], which the game does ask.**
/// This was written test-only on the grounds that the error at the hall's
/// own height is two and a half metres. The height is twenty-six hundred
/// metres since 2026-12-17 and the error goes with it: a flat offset read
/// back through [`crate::world::flattened`] is stretched by the ratio of
/// the two radii, which up here is a factor of 1.8 and tens of metres.
/// [`up_at`] asked the lane question of a flattened point, and up here
/// that put the body's own yard inside the bridge's lane and dropped it
/// off the ball a second into a walk.
#[cfg(test)]
pub fn sets_down(reaches: f32, at: Vec3) -> Option<Vec3> {
    let flat = off_the_top(reaches, at);

    up_here(reaches, flat).then_some(flat)
}

/// The same undoing with nothing asked about where it lands.
///
/// **Because the frame and the footprint are two questions.** A body that
/// has walked west off the yard is off this place's map and still wants
/// reading in its frame, to say how far off it has got: asked through
/// [`sets_down`] it comes back as nothing, and asked through
/// `world::flattened` it comes back somewhere else entirely.
pub fn off_the_top(reaches: f32, at: Vec3) -> Vec3 {
    let top = crate::bridge::top(reaches);
    let (anchor, turn) = crate::world::riding(top);

    top + turn.inverse() * (at - anchor)
}

/// Whether a flat point is one of this hall's own.
///
/// Said once, because [`carries_pose`] and [`sets_down`] both ask it and
/// the two would be answering different questions the moment either moved.
fn up_here(reaches: f32, flat: Vec3) -> bool {
    let yard = ground(reaches);
    // east as far as the bridge's own top, so the landing you arrive on
    // counts: it rides from the same anchor the hall does
    let east = crate::bridge::top(reaches).x;

    (yard.min.x..=east).contains(&flat.x) && (yard.min.z..=yard.max.z).contains(&flat.z)
}

/// One building up here: where it stands, how big, and whether it is the
/// hall.
#[derive(Clone, Copy, Debug)]
pub struct Built {
    /// The middle of its footprint, on the ground.
    pub at: Vec3,
    /// How long it runs north and south, how wide east and west.
    pub long: f32,
    pub wide: f32,
    pub eaves: f32,
    pub ridge: f32,
    pub hall: bool,
}

impl Built {
    /// The box of its walls, which is what you walk round.
    pub fn walls(&self) -> Aabb {
        Aabb::from_center_size(
            self.at + Vec3::Y * self.eaves * 0.5,
            vec3(self.wide, self.eaves, self.long),
        )
    }

    /// And the box its roof fills, taken as the whole of it, which is what
    /// one building must not share with another.
    ///
    /// Only the tests want it: what is drawn is the walls and the two
    /// pitches, and what holds you up is the walls.
    #[cfg(test)]
    pub fn footprint(&self) -> Aabb {
        Aabb::from_center_size(
            self.at + Vec3::Y * self.ridge * 0.5,
            vec3(self.wide, self.ridge, self.long),
        )
    }
}

/// How thick the grass stands in the yard, in tufts to the square metre.
///
/// **Thinner than the field's**, which is half a tuft a metre over
/// hundreds of them. This is a yard people walk in rather than a meadow,
/// and what it wants is enough standing grass to say the ground is grass
/// and not enough to hide where anybody has walked.
pub const TUFTS_A_METRE: f32 = 0.90;

/// The grass standing in the yard: where each tuft is, how far round it
/// is turned, and how big it is.
///
/// **Standing grass on top of the ground's own picture, the way the field
/// does it.** Jake, 2026-12-18: *valhalla's ground should read more
/// naturally.* The ball carries `field::turf` now, which is grass seen
/// from above and is a flat sheet seen along; what makes a field read as
/// a field close up is the blades that stand off it, and this building
/// already has them in `field::tuft_mesh` and `field::blades`.
///
/// **Off the buildings and off the woodpile**, which is the field's own
/// footprint rule: grass growing up through a floor is what a scatter
/// does to anything it was not told about. Nothing is kept off the lane,
/// because the lane is spec 0302's path and takes its own strip out of
/// this.
pub fn tufts(reaches: f32) -> Vec<(Vec3, f32, f32)> {
    let slab = ground(reaches);
    let middle = at(reaches);
    let wide = slab.max.x - slab.min.x;
    let long = slab.max.z - slab.min.z;
    let many = (wide * long * TUFTS_A_METRE) as u32;
    let built = built(reaches);
    let pile = pile(reaches);
    let mut out = Vec::new();
    let mut seed = 0x51E7_u64;
    let mut roll = move || {
        seed ^= seed >> 30;
        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        seed ^= seed >> 27;
        seed = seed.wrapping_mul(0x94D0_49BB_1331_11EB);
        seed ^= seed >> 31;

        (seed >> 40) as f32 / (1u64 << 24) as f32
    };

    for _ in 0..many {
        let at = vec3(
            slab.min.x + roll() * wide,
            middle.y,
            slab.min.z + roll() * long,
        );
        let turn = roll() * std::f32::consts::TAU;
        let size = 0.7 + roll() * 0.7;
        let under = |box_: &Aabb| {
            at.x > box_.min.x && at.x < box_.max.x && at.z > box_.min.z && at.z < box_.max.z
        };

        if built.iter().any(|one| under(&one.walls())) || under(&pile) {
            continue;
        }

        out.push((at, turn, size));
    }

    out
}

/// The hall and its outbuildings.
///
/// **The hall faces the bridge**, so what you see on arriving is its door
/// and not its flank. The others stand off the line you walk in on, which
/// leaves that line open and gives the place a lane rather than a yard.
pub fn built(reaches: f32) -> Vec<Built> {
    let middle = at(reaches);
    let one =
        |off_x: f32, off_z: f32, long: f32, wide: f32, eaves: f32, ridge: f32, hall: bool| Built {
            at: vec3(middle.x + off_x, middle.y, middle.z + off_z),
            long,
            wide,
            eaves,
            ridge,
            hall,
        };

    vec![
        // the hall, laid across the way you come in so its gable end and
        // its door are what face you
        one(
            -4.0, 0.0, HALL_WIDE, HALL_LONG, HALL_EAVES, HALL_RIDGE, true,
        ),
        // and the steading, off the lane either side
        one(7.5, -13.0, 6.0, 8.0, 2.4, 4.0, false),
        one(6.0, 13.5, 5.0, 7.0, 2.2, 3.6, false),
        one(-10.0, -14.5, 7.0, 6.0, 2.3, 3.8, false),
    ]
}

/// Where the hall's door is, and how big.
///
/// Its own account, because the light that comes out of it and the walk
/// that goes in through it both ask, and two places saying where a door is
/// is the fault this building keeps making.
pub fn doorway(reaches: f32) -> (Vec3, f32, f32) {
    let hall = built(reaches)[0];

    (
        vec3(hall.at.x + hall.wide * 0.5, hall.at.y, hall.at.z),
        DOOR_WIDE,
        DOOR_HIGH,
    )
}

/// How deep an opening is set into its wall, and how far the jamb round it
/// stands proud.
///
/// **So that it is a hole and not a panel.** Set flush and lit, the hall's
/// door was a bright rectangle painted on a wall. Set back behind a dark
/// reveal, the same rectangle is a room you are not in.
pub const SET_BACK: f32 = 0.34;
pub const JAMB: f32 = 0.16;

/// How far a lit opening stands off the wall it is in, so the two are not
/// one surface, and how wide and high a window is.
pub const PROUD: f32 = 0.03;
pub const WINDOW_WIDE: f32 = 0.9;
pub const WINDOW_HIGH: f32 = 1.1;
pub const WINDOW_UP: f32 = 1.5;

/// One lit opening: where it is, how big, and which way it faces.
#[derive(Clone, Copy, Debug)]
pub struct Lit {
    /// Where the wall this is a hole in rides from, per spec 0298's
    /// `rides_from`. An opening lies all but flush with its wall, so the
    /// two have to be put on the ball by the same arithmetic or they
    /// fight for the same plane.
    pub sits: Vec3,
    pub at: Vec3,
    pub wide: f32,
    pub high: f32,
    pub looks: Vec3,
}

/// Every lit opening up here: the hall's door, and windows down the side of
/// everything.
///
/// **The light is in the openings and not on the walls.** The whole of spec
/// 0055's brief is that the source is out of frame: a wall that glows is a
/// lamp, and a window that glows is a room you are not in.
/// **And the hall's door is not one of them any more.** Spec 0060 made
/// the hall hollow, and a lit panel across the way in is a painted
/// rectangle where there is now a room: you walk up to the thing it was
/// standing in for. What comes out of that doorway is the fire.
pub fn lit(reaches: f32) -> Vec<Lit> {
    let mut out = Vec::new();
    let (door, wide, _) = doorway(reaches);

    for one in built(reaches) {
        // down the face that looks at the lane, which for everything here
        // is its east side
        let face = one.at.x + one.wide * 0.5 + PROUD;
        let count = ((one.long / 4.0).floor() as i32).max(1);

        for n in 0..count {
            let along = one.at.z + (n as f32 + 0.5) / count as f32 * one.long - one.long * 0.5;

            // not where the door is
            if one.hall && (along - door.z).abs() < wide {
                continue;
            }

            out.push(Lit {
                sits: sits(&one),
                at: bedded(&one, vec3(face - SET_BACK, one.at.y + WINDOW_UP, along)),
                wide: WINDOW_WIDE,
                high: WINDOW_HIGH,
                looks: Vec3::X,
            });
        }
    }

    out
}

/// How wide one stave is, the gap between two, and how far they stand proud.
///
/// **Upright, where the village's boards lie flat.** Spec 0068's cabins are
/// sawn boards laid in courses, which is what a pioneer builds with a saw
/// and a wagonload of planks. This is a longhouse: split staves stood on end
/// against a sill, which is what you build with an axe and a wood. The two
/// places have to read as two places, and the grain running the other way
/// does more of that than any colour would.
///
/// Boards rather than a picture of boards, for the reason the cellar's
/// panelling gives: a cube's corners run nought to one however big it is.
pub const STAVE: f32 = 0.26;
pub const STAVE_GAP: f32 = 0.03;
pub const STAVE_OUT: f32 = 0.05;

/// Every stave on this place: where it is, how big, and its own tone.
///
/// **Nothing across the doorway.** The hall is the one building up here you
/// walk into, and a stave wall drawn over its opening is a door painted on
/// a wall. Spec 0060 cut that opening and this leaves it alone.
pub fn staves(reaches: f32) -> Vec<(Vec3, Vec3, Vec3, f32, usize)> {
    let (door, door_wide, door_high) = doorway(reaches);
    let mut out = Vec::new();

    for one in built(reaches) {
        for (face, along, across) in [
            // the two long flanks, staves marching along z
            (
                vec3(one.wide * 0.5 + STAVE_OUT * 0.5, 0.0, 0.0),
                one.long,
                true,
            ),
            (
                vec3(-one.wide * 0.5 - STAVE_OUT * 0.5, 0.0, 0.0),
                one.long,
                true,
            ),
            // and the two gables, along x
            (
                vec3(0.0, 0.0, one.long * 0.5 + STAVE_OUT * 0.5),
                one.wide,
                false,
            ),
            (
                vec3(0.0, 0.0, -one.long * 0.5 - STAVE_OUT * 0.5),
                one.wide,
                false,
            ),
        ] {
            let many = ((along / (STAVE + STAVE_GAP)).floor() as usize).max(1);

            for n in 0..many {
                let off = ((n as f32 + 0.5) / many as f32 - 0.5) * along;
                let at = one.at
                    + face
                    + if across {
                        vec3(0.0, one.eaves * 0.5, off)
                    } else {
                        vec3(off, one.eaves * 0.5, 0.0)
                    };

                // the hall's doorway, which nothing is drawn over
                if one.hall
                    && (at.x - door.x).abs() < one.wide * 0.5
                    && (at.z - door.z).abs() < door_wide * 0.5 + STAVE
                    && at.x > one.at.x
                {
                    continue;
                }

                let seed = at.x * 2.3 + at.z * 5.1;
                let tone = 1.0 + (seed * 1.9).sin() * 0.08 + (seed * 0.43).sin() * 0.05;
                let size = if across {
                    vec3(STAVE_OUT, one.eaves, STAVE)
                } else {
                    vec3(STAVE, one.eaves, STAVE_OUT)
                };

                // **With the wall it stands against**, per spec 0298's
                // `rides_from`. A stave is a hand's breadth across and
                // riding on its own middle sits tangent there, so a row
                // of them splays and the wall shows daylight between
                // every pair.
                out.push((
                    sits(&one),
                    bedded(&one, at),
                    size,
                    tone,
                    crate::carpet::pick(seed),
                ));
            }
        }
    }

    let _ = door_high;

    out
}

/// How deep one course of turf is up a pitch, and how far it stands proud.
///
/// **Turf and not shingle**, which is the other half of telling the two
/// places apart: the village is sawn and nailed and this is cut and laid.
/// Deeper courses than the village's, because a turf is a spade's width and
/// a shingle is a hand's.
/// How thick a pitch is, which is the slab the courses lie on.
///
/// **Here rather than only where it is drawn**, for the reason spelt out
/// at `village::PITCH_DEEP`: the courses came off the pitch's middle line
/// and the pitch has a thickness of its own, so every course of turf on
/// this roof was inside the slab it was laid on.
pub const PITCH_DEEP: f32 = 0.22;

/// How deep one course of turf is up the slope, the gap to the next, and
/// how far each stands proud of the pitch.
pub const TURF_COURSE: f32 = 0.62;
pub const TURF_GAP: f32 = 0.02;
pub const TURF_OUT: f32 = 0.12;

/// How far one course laps over its neighbours up the pitch.
///
/// **Because a gap up the slope is not a roof.** `TURF_GAP` was taken both
/// ways, so every course stood `TURF_GAP` clear of the one above it as well
/// as of the sod beside it, and a sod is `TURF_OUT` thick: each one showed
/// all four of its own edges, lit on two and shadowed on two, with the dark
/// pitch in the trench between. From anywhere but straight on that is
/// paving slabs laid loose on a plank. Jake, 2026-12-15: *these roofs all
/// look broken.*
///
/// A joint across the slope is a joint and belongs there, which is what
/// `roofing::coursed` is for. A joint up the slope is a hole, because that
/// is the way the water runs, and nobody has ever laid a roof with one. So
/// the courses lap instead, and what you see of a course is its butt edge
/// and its face, which is what a laid roof is.
pub const TURF_LAP: f32 = 0.09;

/// And how much proud of its neighbours an alternate course sits.
///
/// **Because a lap at one depth is two top faces in one plane**, which is
/// this building's oldest fault and has been found nine times. Lapped flat
/// the overlap was the same plane drawn twice and flickered as you moved.
/// Every other course stands this much further out, so in each lap there is
/// a course over and a course under and nothing is coplanar with anything.
///
/// And small on purpose: a hair over a tenth of the sod's own thickness. It
/// does the depth-buffer's job and it also does a little of the eye's, cut
/// turf being laid by hand and never flat.
pub const TURF_STEP: f32 = 0.014;

/// And how wide one sod is across the roof.
///
/// **Because a course in one piece is a plank**, which is what the village's
/// roofs were and what `roofing::coursed` is for. Wider than a shingle and a
/// little wider than a course is deep, because sod is cut with a spade and
/// carried by hand where a shingle is split off a block.
pub const TURF_WIDE: f32 = 0.78;

/// The courses on one roof: where each sits, how big, its lean and its tone.
pub fn turfing(one: &Built) -> Vec<(Vec3, Vec3, f32, f32)> {
    let run = slope_run(one);
    let rise = one.ridge - one.eaves;
    let slope = (rise / (one.wide * 0.5)).atan();
    let over = one.long * 0.52;
    let courses = ((run / TURF_COURSE).floor() as usize).max(2);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        let eaves = vec3(one.at.x + side * one.wide * 0.5, one.at.y + one.eaves, 0.0);
        let ridge = vec3(one.at.x, one.at.y + one.ridge, 0.0);

        for course in 0..courses {
            let along = (course as f32 + 0.5) / courses as f32;
            let on = eaves + (ridge - eaves) * along;
            // half the pitch and half the course, so the course sits on
            // the pitch's face rather than inside it
            let deep = (PITCH_DEEP + TURF_OUT) * 0.5 + (course % 2) as f32 * TURF_STEP;
            let up = vec3(side * slope.sin() * deep, slope.cos() * deep, 0.0);
            // **Across the roof in sods, not in one band**, which is the
            // same cutting the village's shingles get.
            let long = over * 2.0 - 0.04;

            for (at_z, wide) in crate::roofing::coursed(long, TURF_WIDE, TURF_GAP, course) {
                let at_z = one.at.z + at_z;
                let seed = along * 17.0 + side * 3.0 + at_z * 1.3;
                let tone = 1.0 + (seed * 2.1).sin() * 0.1 + (seed * 0.61).sin() * 0.07;

                out.push((
                    vec3(on.x + up.x, on.y + up.y, at_z),
                    vec3(run / courses as f32 + TURF_LAP, TURF_OUT, wide),
                    -side * slope,
                    tone,
                ));
            }
        }
    }

    out
}

/// The fire out in the lane, and the woodpile that feeds it. Spec 0067.
///
/// **Because an errand needs somewhere to be an errand to.** The people had
/// rounds before these existed and the rounds were legible as walking and
/// not as doing: a figure that stops in an empty yard, turns, and goes back
/// is a figure on a track. Jake asked for walking from the house to the
/// outside firepit and for getting food, and the shortest way to all of it
/// is to put the two ends of one errand on the ground where you can see
/// them.
///
/// The ring is stones round a dish of coals, low enough to step over and
/// wide enough to stand round. The pile is split wood stacked against the
/// south store's gable, which is the wall that faces the lane.
pub const RING_WIDE: f32 = 2.2;
pub const RING_HIGH: f32 = 0.34;
pub const RING_STONES: usize = 11;

/// Where the fire in the lane is.
///
/// Off the middle line for the same reason nobody stands on it: the lane is
/// what you arrive along, and `tests::nothing_stands_in_the_way_in` holds
/// that for everything that stands in it, this included.
///
/// **Halfway across the yard, and not seven metres out into it.** The yard
/// is the nine metres between the hall's door and the east edge of the
/// slab, and seven of them put the ring a metre from a twenty-six metre
/// drop. The fire itself looked fine there; what did not was the man who
/// tends it, who has to stand clear of it on some side and had only air on
/// that one. Jake, 2026-11-13: this person is walking on air.
///
/// So it is written off the yard rather than off the door, and there is
/// room to stand all the way round it by construction.
/// `tests::nobody_walks_on_air` holds the rest.
pub fn ring(reaches: f32) -> Vec3 {
    let (door, _, _) = doorway(reaches);
    let edge = ground(reaches).max.x;

    vec3((door.x + edge) * 0.5, door.y, door.z - 6.5)
}

/// The stones round it, each a lump of its own.
pub fn ring_stones(reaches: f32) -> Vec<(Vec3, f32)> {
    let middle = ring(reaches);

    (0..RING_STONES)
        .map(|n| {
            let round = n as f32 / RING_STONES as f32 * TAU;
            // not evenly, because a ring of eleven even stones is a wheel
            let out = RING_WIDE * 0.5 * (0.94 + 0.12 * (round * 3.0).sin());

            (
                vec3(
                    middle.x + round.cos() * out,
                    middle.y + RING_HIGH * 0.5,
                    middle.z + round.sin() * out,
                ),
                round,
            )
        })
        .collect()
}

/// How much of a ring's width its bed of coals takes, and how thick
/// that bed is.
///
/// **Written here rather than at each ring**, because the yard's and
/// the lane's were 0.46 and 0.12 and 0.46 and 0.14, which is two
/// places saying the same thing and disagreeing by two centimetres for
/// no reason anybody could give.
pub const RING_BED: f32 = 0.46;
pub const RING_COALS: f32 = 0.14;

/// How hard the fire in the yard burns, in kilowatts.
///
/// **Picked for the height, the way the trench's 330 was.** A fire you
/// stand round wants to come up to about the chest of the man tending
/// it, and at a bed a metre across this stands 1.07. The trench's own
/// number would put four metres of flame in a yard.
///
/// The lane's firepit has its own, because the two fires are for
/// different things: see `village::RING_KILOWATTS`. They share
/// [`SOOT`], which is one question with one answer until something
/// says otherwise.
pub const RING_KILOWATTS: f32 = 240.0;

/// What a fire in a ring of stones is made of: the bed it sits on,
/// where it stands and how wide it burns, the wood on it, and the
/// cinders under that.
///
/// **Taken as a middle and a width rather than off the yard**, because
/// the lane's firepit is this same fire two tenths wider and the
/// village already reaches into this module for `FLAME_WIDE`. Two
/// copies of a campfire is two campfires to fix the next time Jake
/// looks at one.
///
/// Everything here is in whichever frame the middle came in, since it
/// is all local arithmetic: the yard's ring rides the globe with
/// `valhalla::rides` and the lane's with `village::rides`, and neither
/// of those is this function's business.
pub fn ring_coals(middle: Vec3, wide: f32) -> Aabb {
    let out = wide * RING_BED * 0.5;

    Aabb::new(
        vec3(middle.x - out, middle.y, middle.z - out),
        vec3(middle.x + out, middle.y + RING_COALS, middle.z + out),
    )
}

/// Where its flame stands, which is on top of the wood and not on the
/// coals, and how wide it burns.
///
/// **Told how thick the wood is rather than reading `LOG_THICK`.**
/// That is a billet for a two metre ring, and the lift off the coals
/// was written in billets. Spec 0428 put a brazier half a metre across
/// in the waystation and it came out with cordwood in it and a flame
/// floating a third of a metre over the top, which is the thing Jake
/// saw: *almost a believable fire in a sconce.* How wide the bed is
/// and how thick the wood on it is are two questions, since a brazier
/// burns kindling and a yard fire burns logs.
pub fn ring_burns(middle: Vec3, wide: f32, thick: f32) -> (Vec3, f32) {
    let bed = ring_coals(middle, wide);

    (
        vec3(middle.x, bed.max.y + thick * 1.5, middle.z),
        bed.size().x,
    )
}

/// The wood on it: where the middle of each billet is, how long, how
/// far round it is turned, and how hot it has got, which is the shape
/// [`wood`] hands back for the trench so one draw serves both.
///
/// **Crossed and not laid in a row.** A trench is fed along its length
/// and a campfire is built: three billets over each other at a third
/// of a turn apart, each a little higher than the last, which is the
/// thing anybody who has lit one outdoors has made with their hands.
/// Laid parallel on a round bed they read as a pallet.
pub fn ring_wood(middle: Vec3, wide: f32, thick: f32) -> Vec<(Vec3, f32, f32, f32)> {
    let bed = ring_coals(middle, wide);
    let long = bed.size().x * 0.94;

    (0..RING_LOGS)
        .map(|n| {
            let mut hash = (n as u32 + 7).wrapping_mul(0x9e37_79b9);

            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x85eb_ca6b);
            hash ^= hash >> 13;

            let aside = (hash & 0x3ff) as f32 / 1023.0 - 0.5;
            let along = ((hash >> 10) & 0x3ff) as f32 / 1023.0 - 0.5;
            let heat = ((hash >> 20) & 0xff) as f32 / 255.0;
            // a third of a turn each, which crosses them, and a nudge
            // off it so the three are not a tidy asterisk
            let turn = n as f32 / RING_LOGS as f32 * PI + along * 0.5;

            (
                vec3(
                    middle.x + aside * thick,
                    bed.max.y + thick * (0.5 + n as f32 * 0.55),
                    middle.z + along * thick,
                ),
                long * (0.86 + heat * 0.28),
                turn,
                0.45 + heat * 0.55,
            )
        })
        .collect()
}

/// The cinders lying on its bed: where each is, how big, and a roll
/// that decides whether it is still alight. Same shape as [`embers`].
pub fn ring_cinders(middle: Vec3, wide: f32) -> Vec<(Vec3, f32, f32)> {
    let bed = ring_coals(middle, wide);
    let out = bed.size().x * 0.5 - COAL_WIDE;

    (0..RING_CINDERS)
        .map(|n| {
            let mut hash = (n as u32 + 23).wrapping_mul(0x9e37_79b9);

            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x85eb_ca6b);
            hash ^= hash >> 13;

            // round and out rather than x and z, so they fill a disc
            // and not the square the bed happens to be
            let round = (hash & 0xffff) as f32 / 65535.0 * TAU;
            let far = (((hash >> 16) & 0x3ff) as f32 / 1023.0).sqrt() * out;
            let size = COAL_WIDE * (0.6 + ((hash >> 26) & 0x1f) as f32 / 31.0 * 0.7);

            (
                vec3(
                    middle.x + round.cos() * far,
                    bed.max.y + size * 0.2,
                    middle.z + round.sin() * far,
                ),
                size,
                ((hash >> 8) & 0xff) as f32 / 255.0,
            )
        })
        .collect()
}

/// How many billets are crossed on a ring's fire, and how many cinders
/// lie under it.
pub const RING_LOGS: usize = 3;
pub const RING_CINDERS: usize = 9;

/// Glasir, the one gold tree, which stands in this yard. Spec 0299.
///
/// **Where the fire is not.** Jake, 2026-12-17, with a painting of his
/// own: *there should be one special tree that looks like this*, and
/// *a tree like that feels like it should live in valhalla, minas tirith
/// style*. The yard already has a fire south of the lane, so the tree
/// takes the north of it, and the two stand either side of the way in
/// with the hall's door between them.
///
/// **Out at the rim rather than in the middle.** Its crown is gold and so
/// is the sky up here, per spec 0297, so a tree in the middle of the yard
/// is gold on gold. Stood four metres from the eastern lip it has the
/// drop behind it and, since 2026-12-17, black space behind that: the
/// contrast the painting is built on is only available at the edge.
///
/// **And its crown over the lane.** The branches reach the lane's north
/// edge at five metres up, so walking in off the bridge takes you under
/// it. A tree you pass beside is scenery; a tree you walk under is a
/// gate.
pub const GLASIR_OUT: f32 = 13.5;
pub const GLASIR_ASIDE: f32 = 12.0;
pub const GLASIR_TALL: f32 = 15.0;
pub const GLASIR_WIDE: f32 = 14.0;

/// How far up its own height the light it throws sits, which is under
/// the crown rather than in it: a lamp inside the leaves lights the
/// leaves and nothing else.
pub const GLASIR_LIT: f32 = 0.56;

pub fn glasir(reaches: f32) -> crate::garden::Tree {
    let middle = at(reaches);

    crate::garden::Tree {
        at: vec3(middle.x + GLASIR_OUT, middle.y, middle.z + GLASIR_ASIDE),
        tall: GLASIR_TALL,
        wide: GLASIR_WIDE,
        // **Leaning over the yard and not off the edge**, which is the
        // one way round a tree on a lip can lean: away, and it reads as
        // falling.
        leans: glam::vec2(-1.0, -0.35).normalize(),
        kind: crate::garden::Kind::Glasir,
        seed: 0x61A5,
    }
}

/// How big the woodpile is, and where.
pub const PILE_LONG: f32 = 2.6;
pub const PILE_HIGH: f32 = 1.1;
pub const PILE_DEEP: f32 = 0.8;

/// The woodpile, against the lane-facing wall of the store to the south.
pub fn pile(reaches: f32) -> Aabb {
    let store = built(reaches)[1];
    let face = store.at.z + store.long * 0.5;

    Aabb::from_center_size(
        vec3(
            store.at.x,
            store.at.y + PILE_HIGH * 0.5,
            face + PILE_DEEP * 0.5,
        ),
        vec3(PILE_LONG, PILE_HIGH, PILE_DEEP),
    )
}

/// Each split log in it, so it reads as wood rather than as a block.
pub fn logs(reaches: f32) -> Vec<(Vec3, f32)> {
    let box_ = pile(reaches);
    let rows = 5usize;
    let along = 6usize;
    let high = (box_.max.y - box_.min.y) / rows as f32;
    let wide = (box_.max.x - box_.min.x) / along as f32;

    (0..rows)
        .flat_map(|row| {
            (0..along).map(move |n| {
                // every other row laid back a little, which is how a stack
                // of split wood sits and what stops it reading as brick
                let back = if row % 2 == 0 { 0.0 } else { 0.06 };
                let seed = (row * 7 + n * 13) as f32;

                (
                    vec3(
                        box_.min.x + (n as f32 + 0.5) * wide,
                        box_.min.y + (row as f32 + 0.5) * high,
                        box_.min.z + (box_.max.z - box_.min.z) * 0.5 + back,
                    ),
                    (seed * 1.7).sin() * 0.25,
                )
            })
        })
        .collect()
}

/// How far clear of a wall somebody stands when their errand is at it.
///
/// A body is 0.9 across and the walk wants about 1.05 clear of everything,
/// per the room-furnishing rules. This is that and a little, so a figure at
/// a door is at the door rather than in it.
pub const CLEAR_OF: f32 = 1.6;

/// What the people here are doing, as a round apiece. Spec 0067.
///
/// **Nobody is fighting and nobody is waiting for a war.** Spec 0055: keep
/// the figures, drop the rest of what the myth puts in this hall. What they
/// do instead is live here, which Jake asked for: walking from the house to
/// the fire, to the stores and back, which is what a steading is.
///
/// **Laid over the lane rather than across the buildings.** The hall runs
/// 24 east and west and 9 north and south, and the three outbuildings stand
/// off the line you walk in on, so the open ground is the band east of the
/// hall's door and the strips north and south of it. Every stop below is in
/// that band and `tests::nobody_walks_through_a_wall` holds it, because a
/// figure that clips a gable is the one thing here nobody would forgive.
///
/// **Zero is a corner and not a stop.** A stop that stays no time is walked
/// straight through, which is how a round turns without the turn being a
/// pause: see `people::doing`.
pub fn rounds(reaches: f32) -> Vec<Vec<crate::people::Stop>> {
    use crate::gesture::Errand;
    use crate::people::Stop;

    let middle = at(reaches);
    let (door, _, _) = doorway(reaches);
    let yard = door.x + CLEAR_OF * 1.6;
    let stores = built(reaches);
    // the north face of the one to the south, and the south face of the one
    // to the north, which are the sides that look onto the lane
    let north = stores[2];
    let behind = stores[3];
    let stop = |at: Vec3, facing: f32, stays: f32| Stop {
        at,
        facing,
        stays,
        doing: Errand::Wait,
        carries: None,
        sits: None,
        puts_at: None,
        takes_at: None,
    };
    // **A stop that is at something looks at it, worked out and not
    // written.** Every facing below that had a thing to be about was
    // written by hand and three of the four had the sign the wrong way,
    // so the man at the woodpile, the one at the north store and the one
    // round the back all stood with their backs to the errand they had
    // just walked to. `people::facing` is the one account of which way
    // round it goes.
    let looking_at = |at: Vec3, thing: Vec3, stays: f32, doing: Errand| Stop {
        at,
        facing: crate::people::facing(at, thing),
        stays,
        doing,
        carries: None,
        sits: None,
        puts_at: None,
        takes_at: None,
    };
    // the same, leaving with something in hand. Spec 0073.
    let carrying =
        |at: Vec3, thing: Vec3, stays: f32, doing: Errand, carries: crate::people::Load| Stop {
            carries: Some(carries),
            ..looking_at(at, thing, stays, doing)
        };
    // and the same, putting down what it came with onto the thing it is
    // at. Spec 0078.
    // **Two points, because where you look and where you reach are not
    // the same.** You look at the fire and you lay the wood on the edge of
    // it nearest you: laid at the middle instead, a log goes into the
    // flames and is a brown sliver behind a stone.
    let onto = |at: Vec3, looks_at: Vec3, puts_at: Vec3, stays: f32| Stop {
        puts_at: Some(puts_at),
        ..looking_at(at, looks_at, stays, Errand::Stoop)
    };
    // and the same, sat down on something. Spec 0074.
    let sitting = |at: Vec3, thing: Vec3, stays: f32, seat: f32| Stop {
        sits: Some(seat),
        ..looking_at(at, thing, stays, Errand::Wait)
    };
    let fire = ring(reaches);
    // the long fire down the hall, named here because `fire` is taken by
    // the ring out in the lane
    let trench = crate::valhalla::fire(reaches);
    let wood = pile(reaches);
    // where somebody stands to take wood off the pile: clear of it, on the
    // lane side of it, with the pile in front of them
    let at_the_wood = vec3(
        (wood.min.x + wood.max.x) * 0.5,
        door.y,
        wood.max.z + CLEAR_OF,
    );
    // **How far from the middle of a fire 2.2 across somebody stands who
    // is clear of it**, which is the one number the whole of this errand
    // is laid out on.
    let clear_of_the_fire = RING_WIDE * 0.5 + CLEAR_OF;

    vec![
        // **One who keeps the door.** Out of the hall, up the lane to the
        // store to the north, and back with whatever was in it. The longest
        // stay is at the door, looking out at the climb, which is what spec
        // 0055's one figure was doing standing still.
        vec![
            // off the middle line, because the lane you arrive along is
            // the one place up here nobody may stand: spec 0056, and
            // `tests::nothing_stands_in_the_way_in`
            // and looking east, down the climb, which is what the comment
            // above has always said and what the facing did not: a minus
            // here points at the hall's door, with the whole of Bifrost
            // behind them
            // **Still holding the wood when they go in.** Spec 0073's
            // rule is that a stop says what you leave it holding, and the
            // yard is a stop with a stay between the store and the door,
            // so without this the log is put down out here.
            Stop {
                carries: Some(crate::people::Load::Log),
                ..stop(vec3(yard, door.y, door.z + 2.4), FRAC_PI_2, 7.0)
            },
            // **And in through it, which is spec 0072.** Every round
            // here was outside until then, so the one who keeps the door
            // was the one person in this building who never went through
            // the door they keep.
            //
            // **Four corners and not one, because a leg is a straight
            // line.** From the yard to the fire runs through the gable,
            // and from the yard to the opening runs through the jamb: the
            // first build did the second and clipped the north reveal by
            // two centimetres, which `tests::no_round_walks_through_a_wall`
            // found. So the last stretch outside and the first inside are
            // both on the door's own centre line, and the turn happens
            // out in the open where there is room for it. Every other
            // worked door in this building is approached the same way and
            // for the same reason.
            //
            // The inside one carries `FLOOR_UP`, because the hall's floor
            // is a slab of its own standing that much above the steading's
            // and a body in the doorway is on it.
            stop(vec3(door.x + 1.4, door.y, door.z), -FRAC_PI_2, 0.0),
            stop(
                vec3(door.x - 1.4, door.y + FLOOR_UP, door.z),
                -FRAC_PI_2,
                0.0,
            ),
            // **At the foot of the long fire, on the door's own line.**
            // Spec 0060 laid the trench down the length of the hall and
            // put the high seat at the far gable, so the view from here is
            // the one the room is built around: you come in at the east
            // end and the fire runs away from you.
            //
            // Beside it rather than at its foot was the first try, and the
            // walk to it cut the corner of the trench, which is a body in
            // the coals. `FIRE_KERB` is there so you cannot ride over one.
            // On the line there is no corner to cut, because the way in
            // and the fire are the same straight run.
            // **And it goes on this fire**, which is why they carried it
            // in. `Stir` is a hand over a pot and the trench is a bed of
            // coals at ankle height, so this is a stoop like the one at
            // the ring outside. Spec 0077. They leave empty, which is what
            // `carries` being unset here says.
            onto(
                vec3(trench.max.x + CLEAR_OF, door.y + FLOOR_UP, door.z),
                vec3(trench.center().x, door.y, door.z),
                // the near end of a trench sixteen metres long, not its
                // middle, which is eight metres out of reach
                vec3(
                    trench.max.x - 0.5,
                    door.y + FLOOR_UP + FIRE_KERB,
                    trench.center().z,
                ),
                9.0,
            ),
            // **And then they sit down.** Spec 0074. Spec 0060 put a
            // bench down both flanks of this hall, and until now the only
            // thing anybody did in here was stand at the fire. The north
            // one, facing the trench, which is what a bench down the flank
            // of a hall with a fire down its middle is aimed at.
            //
            // The height comes off `benches` rather than being written
            // again, because two accounts of how high a bench is come
            // apart the day somebody raises it.
            // **North clear of the trench's end before turning down the
            // hall.** Spec 0074. The fire is stood at on the door's own
            // line and the bench is down one flank, so the straight line
            // between them cuts the corner of a trench that `FIRE_KERB`
            // exists to stop you walking into. One corner either side of
            // the sit takes it round the end instead, and the same point
            // serves going and coming back.
            {
                let seat = benches(reaches)[1];
                // out into the aisle on the bench's own side, between the
                // trench and the posts, which is the only strip in this
                // room anybody walks down
                let toward = (trench.center().z - seat.center().z).signum();

                stop(
                    vec3(
                        trench.max.x + CLEAR_OF,
                        door.y + FLOOR_UP,
                        trench.center().z - toward * POST_ASIDE * 0.55,
                    ),
                    0.0,
                    0.0,
                )
            },
            {
                let seat = benches(reaches)[1];
                // **Between two posts, because the colonnade stands
                // between the aisle and the benches**, 0.19 clear of the
                // bench face, which is not a gap anybody walks along. The
                // bay nearest the door, which is the one somebody coming
                // in would take, and its middle so the walk threads it.
                let bays = post_line(reaches);
                let along = (bays[bays.len() - 1] + bays[bays.len() - 2]) * 0.5;
                // **On the edge of it and not in the middle.** A bench
                // here is 1.1 deep, which is a thing you could sleep on,
                // and somebody sat in the middle of one has their shins
                // inside it: a thigh is 0.50 long, so the knee lands short
                // of the front and the shin drops behind the face. The
                // hips go a hand's width onto the edge nearer the fire,
                // and the legs hang in the open.
                //
                // **How far back is `people::SITS_BACK` and not a number
                // written here**, since spec 0405. It was 0.26, which is
                // further back than a thigh gets off the plank before it
                // dips below the top of it, so the last seventy
                // millimetres of each thigh were inside the bench.
                let toward = (trench.center().z - seat.center().z).signum();
                let edge = if toward < 0.0 { seat.min.z } else { seat.max.z };

                sitting(
                    vec3(
                        along,
                        door.y + FLOOR_UP,
                        edge - toward * crate::people::SITS_BACK,
                    ),
                    vec3(along, door.y, trench.center().z),
                    11.0,
                    BENCH_HIGH,
                )
            },
            {
                let seat = benches(reaches)[1];
                // out into the aisle on the bench's own side, between the
                // trench and the posts, which is the only strip in this
                // room anybody walks down
                let toward = (trench.center().z - seat.center().z).signum();

                stop(
                    vec3(
                        trench.max.x + CLEAR_OF,
                        door.y + FLOOR_UP,
                        trench.center().z - toward * POST_ASIDE * 0.55,
                    ),
                    0.0,
                    0.0,
                )
            },
            stop(
                vec3(door.x - 1.4, door.y + FLOOR_UP, door.z),
                FRAC_PI_2,
                0.0,
            ),
            stop(vec3(door.x + 1.4, door.y, door.z), FRAC_PI_2, 0.0),
            stop(
                vec3(yard + 1.2, door.y, north.at.z - north.long * 0.5 - 2.0),
                0.0,
                0.0,
            ),
            // **And what is in the store is firewood.** Jake, 2026-11-14.
            // Spec 0073 left this stop empty-handed because what a store
            // holds is not a thing arithmetic can answer, and the comment
            // at the head of this round has promised since spec 0067 that
            // they come back with whatever was in it.
            carrying(
                vec3(north.at.x, door.y, north.at.z - north.long * 0.5 - CLEAR_OF),
                north.at,
                4.5,
                Errand::Lift,
                crate::people::Load::Log,
            ),
            stop(
                vec3(yard + 1.2, door.y, north.at.z - north.long * 0.5 - 2.0),
                0.0,
                0.0,
            ),
        ],
        // **One who keeps the fire.** The pile is against the south store's
        // gable and the ring is out in the lane, so this is the errand Jake
        // named: from the house to the outside firepit and back for more
        // wood, with something to see at both ends of it.
        vec![
            // **And the wood goes with them.** Spec 0073: this is the
            // other errand whose name already says what is in the hand at
            // the end of it, and the leg out of here ends at the fire.
            carrying(
                at_the_wood,
                vec3(at_the_wood.x, door.y, (wood.min.z + wood.max.z) * 0.5),
                4.0,
                Errand::Lift,
                crate::people::Load::Log,
            ),
            // **Clear of the ring and not clear of its middle.** Standing
            // `CLEAR_OF` from the middle of a fire 2.2 across puts a body
            // in the coals, which is what `tests::nobody_walks_through_a_wall`
            // said the first time this was written.
            //
            // **On the fire's south side and not its east.** East is where
            // the woodpile is walked from and would be the shorter errand,
            // and it is also a stride and a half from an unrailed
            // twenty-six metre drop. South is fourteen metres of slab and
            // the walk from the pile is one straight leg, so the corner
            // that used to swing round the ring is gone with it.
            // **And they bend to it, because what they are carrying goes
            // on the ground.** Spec 0077. `Stir` is a hand over a pot and
            // there is no pot here: this one arrives with a log off the
            // pile, per spec 0073, and a log goes onto a fire of eleven
            // stones at ankle height.
            onto(
                vec3(fire.x, door.y, fire.z - clear_of_the_fire),
                fire,
                fire + Vec3::Y * RING_HIGH - Vec3::Z * RING_WIDE * 0.3,
                6.5,
            ),
        ],
        // **And one round the back**, past the gable to the third store and
        // round again. It is the only round that leaves the lane, and what
        // it is for is that somebody is always arriving from somewhere you
        // were not looking.
        vec![
            looking_at(
                vec3(
                    behind.at.x,
                    door.y,
                    behind.at.z + behind.long * 0.5 + CLEAR_OF,
                ),
                behind.at,
                5.5,
                Errand::Lift,
            ),
            stop(vec3(middle.x - 2.0, door.y, middle.z - 7.5), 0.0, 0.0),
            // **Written off the fire and not off the lane**, because the
            // yard has a fire in the middle of it now. Six metres south of
            // the way in used to be open ground and is the ring's west rim:
            // what moved the fire is what should say where this went.
            looking_at(
                vec3(fire.x - clear_of_the_fire, door.y, fire.z - 1.5),
                door,
                4.0,
                Errand::Wait,
            ),
            stop(vec3(middle.x - 2.0, door.y, middle.z - 7.5), 0.0, 0.0),
        ],
    ]
}

/// Where the people stand when nothing is moving them, which is the first
/// stop of each round.
///
/// Only the tests want it: what draws is `rounds` through `people::doing`.
#[cfg(test)]
pub fn people(reaches: f32) -> Vec<(Vec3, f32)> {
    rounds(reaches)
        .iter()
        .filter_map(|round| round.first().map(|stop| (stop.at, stop.facing)))
        .collect()
}

/// What you cannot walk through up here.
///
/// **The hall is hollow and the outbuildings are not.** Spec 0060: the
/// hall is the one you are meant to arrive in, so its walls are six
/// boxes with a way through them and the other three stay the solid
/// lumps they have always been.
/// What stops you, carried with the landing this hall stands on. Spec
/// 0136, and `bridge::rides_on_top` for why it is that cluster's.
pub fn solid_turned(reaches: f32, trail: &Trail) -> Vec<blitzkit::collision::Obb> {
    solid_anchored(reaches, trail)
        .iter()
        .map(|(anchor, bed, box_)| {
            // **Through `rides`, the same as the drawing.** Spec 0297.
            // What you see and what stops you are one question asked
            // twice, and two answers to it drift: before this the boxes
            // were carried here and the meshes somewhere else, which is
            // a floor you fall through.
            let stood = rides_from(
                reaches,
                *anchor,
                blitzkit::mesh::Transform::at(box_.center() - Vec3::Y * *bed)
                    .with_scale(box_.size()),
            );

            blitzkit::collision::Obb::new(stood.position, stood.rotation, stood.scale * 0.5)
        })
        .collect()
}

/// The same with the ground under your feet on the end of it, which is
/// what the game asks for.
///
/// **Because the ground up here follows you**, per [`patch_at`]. The ball
/// is drawn whole and what holds you up is the piece of it you are
/// standing on, so this list is a different list wherever you stand,
/// while `solid_turned` above is the built things and is the same list
/// from anywhere. Only while you are near enough to be on it: the patch
/// is one box, and asked for from the arcade it would hang six hundred
/// metres up over nobody.
/// Whether a placed point is up here at all: within reach of this ball.
///
/// **Placed and not flat**, unlike [`up_here`], which asks the same of a
/// point still on the plan. A body is always placed, so everything that
/// asks about one asks this: what the ground under you is, and whether
/// the watchman has already let you through.
/// Where the glory's fill light stands: under the little planet, on the
/// line from the world's middle through this place. Spec 0305.
///
/// **Under, because the sun is over.** The steading is on top of the ball
/// and the sun is above that, so the face the field sees takes no sun at
/// all. What lights it is the raft of cloud it stands in, and the part of
/// that raft which can see the underside is the ring past the limb. This
/// is that ring's own axis, which at three kilometres is the same thing.
///
/// Its own function so the test below can ask where it is, a sign error
/// here being a lamp over the roofs rather than under the floor and
/// nothing in a picture of a grey dot to say which.
pub fn lit_from(reaches: f32) -> Vec3 {
    let core = carried_core(reaches);

    core - crate::world::up_at(core) * (BALL + GLORY_UNDER)
}

/// The light the glory throws up at the underside of this planet, and
/// what colour it is. Spec 0305.
///
/// **Here and not in `aim`, where every other colour in the building
/// lives.** `aim` is a signed copy file, so a constant added to it costs
/// Jake a reading of its prose before anything can be pushed: twice on
/// 2026-12-18 for two lines that are not copy and never will be. Jake's
/// call, the second time. A colour that belongs to one place can live in
/// that place.
///
/// **The cloud's own gold, brought down to a light.** [`crate::glory::GOLD`]
/// is (2.55, 1.46, 0.46), a colour past one in its red so the lumps glow
/// with no light on them; divided by its own brightest channel it is the
/// same hue at a light's scale.
///
/// **Twenty, where the hearth is three and Glasir two and a half**, which
/// are things you stand beside and this is a thing three kilometres off.
/// The falloff is `(1 - d/range)` squared, so a third of this survives
/// the hundred and twenty metres down to the ball, and the ball's own
/// colour is dark. Measured against the same frame with no fill: at 1.1
/// it moved four pixels in a hundred thousand, which is nothing, and past
/// about forty the highlight on wet ground reads as a lamp rather than a
/// sky.
pub const GLORY_FILL: Vec3 = vec3(1.0, 0.57, 0.18);
pub const GLORY_THROWS: f32 = 20.0;

/// How far under the ball that light stands.
///
/// **Far enough to be a sky and not a spotlight.** Against the ball's 80
/// this opens the cone past the limb, so the underside comes up as a lit
/// body rather than as a disc with a bright patch in the middle.
pub const GLORY_UNDER: f32 = 120.0;

pub fn on_the_ball(reaches: f32, at: Vec3) -> bool {
    (at - carried_core(reaches)).length() < BALL + HOLDS_UP_TO
}

pub fn stops_you(reaches: f32, trail: &Trail, at: Vec3) -> Vec<blitzkit::collision::Obb> {
    let mut out = solid_turned(reaches, trail);

    if crate::bridge::whole(trail) && !under_a_roof(reaches, at) && on_the_ball(reaches, at) {
        out.push(patch_at(reaches, at));
    }

    out
}

/// Whether you are standing in the hall rather than out on its ball.
///
/// **Because indoors you stand on the floor and not on the planet.** The
/// hall's floor is flat and rides with the hall, and this ball's surface
/// crosses it: bedded by [`set_into`] the ball stands 0.45 over the
/// boards at the hall's middle and 0.43 under them at its gables. Held
/// up by the ball everywhere, the floor in the middle of the room is a
/// thing you walk over rather than on.
///
/// The hall's own air, so the doorway is still outside it: crossing the
/// threshold you keep the yard under you until the floor's edge is a
/// step you take, which is what the doorstep is for.
fn under_a_roof(reaches: f32, at: Vec3) -> bool {
    let one = hall(reaches);
    let air = inside(reaches);

    // **Down to the floor's own underside and up to the ridge**, because
    // a body standing on the boards has its feet on the bottom of this
    // and the question is asked of its feet.
    let room = Aabb::new(
        vec3(air.min.x, one.at.y - 0.5, air.min.z),
        vec3(air.max.x, one.at.y + HALL_RIDGE, air.max.z),
    );

    // **Placed, not flattened, and bedded like the floor.** `sets_down`
    // is the placing undone and carries its error: read back at this
    // height it put the body two and a half metres from where it stood,
    // which as a doorway is a threshold that moves. The hall's air is
    // one of the hall's own boxes, so carry it the way the hall is
    // carried and ask the box.
    let stood = rides_built(
        reaches,
        &one,
        blitzkit::mesh::Transform::at(room.center()).with_scale(room.size()),
    );

    blitzkit::collision::Obb::new(stood.position, stood.rotation, stood.scale * 0.5)
        .contains_point(at)
}

/// **Read by tests and no longer by the game**, which takes
/// `stops_you` above.
#[cfg(test)]
pub fn solid(reaches: f32, trail: &Trail, at: Vec3) -> Vec<Aabb> {
    stops_you(reaches, trail, at)
        .iter()
        .map(|box_| box_.bounds())
        .collect()
}

/// **Read by the room's own floor-plan tests and by nothing else**, since
/// the game takes `solid_turned`. The anchors are dropped here because a
/// plan is a plan: what it wants is where the boxes are, flat.
///
/// **And the bed with them.** A building's bed is how it straddles its
/// ball, which is a thing the placing does and the plan knows nothing
/// about: sunk here, the hall's floor reads as a pit half a metre inside
/// its own doorway, and `room::tests::no_room_lets_you_in_and_not_out`
/// says so. Flat, the floor is where it is written, a finger over the
/// yard.
#[cfg(test)]
pub(crate) fn solid_flat(reaches: f32, trail: &Trail) -> Vec<Aabb> {
    solid_anchored(reaches, trail)
        .into_iter()
        .map(|(_, _, box_)| box_)
        .collect()
}

/// The same, with the point each box rides from beside it, per
/// [`rides_from`], and how far it is bedded before it goes there, per
/// [`bedded`]: a building's own middle and its own bed for everything
/// that is part of it, and the box itself and no bed for everything that
/// is not.
pub(crate) fn solid_anchored(reaches: f32, trail: &Trail) -> Vec<(Vec3, f32, Aabb)> {
    if !crate::bridge::whole(trail) {
        return Vec::new();
    }

    let built_hall = hall(reaches);
    let hall = sits(&built_hall);
    let bed = set_into(built_hall.wide.max(built_hall.long));
    // **One frame, bedded, for the whole hall**, per spec 0298. The
    // shell was bedded and what stood on the floor was not, because the
    // floor followed the ball; with the floor the hall's own, the two
    // differ by `set_into` and that is the half metre the furniture
    // floated over.
    let shell = |box_: Aabb| (hall, bed, box_);
    let mut out: Vec<(Vec3, f32, Aabb)> = Vec::new();

    out.extend(
        built(reaches)
            .iter()
            .filter(|one| !one.hall)
            .map(|one| (sits(one), set_into(one.wide.max(one.long)), one.walls())),
    );
    out.extend(hall_walls(reaches).into_iter().map(shell));
    // **And the sill, so the gap under a wall is not a way in.** At the
    // hall's ends the wall's foot stands 0.45 over the ball, which is
    // inside `walk::STEP`: without this you step up under the wall and
    // out the other side.
    out.extend(
        built(reaches)
            .iter()
            .flat_map(|one| sill(reaches, one))
            .map(|stone| (stone.center(), 0.0, stone)),
    );
    out.extend(floor_tiles(reaches).into_iter().map(shell));
    out.push(shell(fire(reaches)));
    out.extend(hearth(reaches).into_iter().map(shell));
    // the yard's fire and its wood, per spec 0067. A fire you can walk
    // through is not a fire, and the ring is given the trench's own kerb
    // height for the same reason the trench has one: below that `walk`
    // rides over it and you stand in the coals.
    let kerb = Aabb::from_center_size(
        ring(reaches) + Vec3::Y * FIRE_KERB * 0.5,
        vec3(RING_WIDE, FIRE_KERB, RING_WIDE),
    );

    out.push((kerb.center(), 0.0, kerb));
    out.push((pile(reaches).center(), 0.0, pile(reaches)));
    // and Glasir's trunk, which is three metres through at the roots:
    // the one thing in this yard you would walk into
    let bole = crate::garden::trunk_box(&glasir(reaches));

    out.push((bole.center(), 0.0, bole));
    // Asgard's wall, spec 0304, which is the steading's own edge: on the
    // ball where each piece of it is, like the sill and the ring, since
    // it follows the ground rather than standing rigid on it.
    out.extend(
        crate::asgard::solid(reaches)
            .into_iter()
            .map(|box_| (box_.center(), 0.0, box_)),
    );
    out.extend(posts(reaches).into_iter().map(shell));
    out.extend(ties(reaches).into_iter().map(shell));
    out.extend(benches(reaches).into_iter().map(shell));
    out.push(shell(high_seat(reaches)));

    out
}

/// Where the light that spills out of each building sits.
///
/// **One a building and not one a window.** The lamp is inside and the
/// openings are holes in the same room, so a light per hole is the same
/// room lit four times. Just outside the face the openings are in, so what
/// it throws lands on the lane rather than inside a wall.
pub fn lamps(reaches: f32) -> Vec<(Vec3, Vec3)> {
    built(reaches)
        .into_iter()
        .map(|one| {
            // and where the wall it shines out of rides from, spec 0298
            // well out from the face and low, and further out than looks
            // right written down. Close in it shone back into the opening
            // it was supposed to be coming out of and burnt a white core
            // into the panel, and it lit the wall harder than the ground,
            // which washed a daubed wall to cream. Out here the wall is
            // five metres from it and the lane is one, and a light falls
            // off with the square of that.
            (
                sits(&one),
                bedded(
                    &one,
                    vec3(one.at.x + one.wide * 0.5 + 5.0, one.at.y + 1.0, one.at.z),
                ),
            )
        })
        .collect()
}

/// A box from two corners, which is what most of the inside is written
/// as. `Aabb::from_center_size` wants a middle and a size, and every
/// piece of a room is easier to say as the two faces it runs between.
fn corners(from: Vec3, to: Vec3) -> Aabb {
    Aabb::from_center_size((from + to) * 0.5, to - from)
}

/// The hall itself, named once.
///
/// **Because four things ask where it is.** The doorway, the walls, the
/// inside and the roof's hole all read it, and `built(reaches)[0]` in
/// four places is four chances to point at an outbuilding.
pub fn hall(reaches: f32) -> Built {
    built(reaches)[0]
}

/// How thick the hall's walls are.
///
/// **Daub on a frame, so not thin.** It is also the number that decides
/// how far the inside is from the outside, and a wall you can see the
/// thickness of through a doorway is most of what says you went in.
pub const WALL_THICK: f32 = 0.45;

/// How far the hall's floor stands above the yard outside it.
///
/// **Not flush, because flush is two faces in one plane.** The ground up
/// here is one slab under everything and a floor laid level with it
/// z-fights over the whole hall. A threshold is also just true. Well
/// under `walk::STEP`, so walking in is not a climb.
pub const FLOOR_UP: f32 = 0.06;

/// How high the ground is under a body standing here, which is the
/// hall's floor inside and the steading's own slab out in the yard.
///
/// **Jake, 2026-12-31:** *the figure's feet go through the floor while
/// walking up into the hall.* `people::doing` walks a straight line in
/// three dimensions between one stop and the next, so a leg that ends
/// `FLOOR_UP` higher than it starts raises the body by six centimetres
/// smoothly over the whole 2.8 metres of it. The ground does not do
/// that. It is flat, then a step, then flat: outside the floor the body
/// floated up to 39 millimetres over the grass and inside it sank up to
/// 17 into the planks, which is what he could see.
///
/// A step and not a ramp, then, because the floor is a step. It is
/// `FLOOR_UP`, well under `walk::STEP`, so a body crossing it rises by
/// what a threshold is and not by what a stair is.
/// **And the floor is not the only thing with a top on it.** Spec
/// 0407. Written as the slab alone this missed the sill, which is the
/// course under each of the hall's walls and runs `SILL_OUT` out past
/// the floor's own edge, flush with the boards where it crosses the
/// doorway because a threshold is flush or it is a wall. So the step
/// up is at the sill's outer edge and this put it at the slab's: a
/// body walking past the door stood 60 millimetres low with its leg
/// through the stone. Two accounts of where the floor stops, and the
/// colliders held the other one.
///
/// It reads the boxes now, which is the account walking reads, and
/// takes the highest top under the body that is a step rather than a
/// wall. Jake, 2026-12-31: *as a baseline surfaces should be
/// physically impenetrable to figures.*
/// **Read by the tests and by nothing else**, since the game stands a
/// whole round up at once and `stand_them_up` works the boxes out
/// once for all of them. It is the independent account those tests
/// ask, the way `solid` is for `solid_turned`.
#[cfg(test)]
pub fn stands_at(reaches: f32, trail: &Trail, at: Vec3) -> f32 {
    stood_on(reaches, at, &underfoot(reaches, trail))
}

/// The boxes a body in the yard could be standing on, worked out once
/// for a whole round rather than once a body.
fn underfoot(reaches: f32, trail: &Trail) -> Vec<Aabb> {
    let yard = hall(reaches).at.y;

    solid_anchored(reaches, trail)
        .into_iter()
        .map(|(_, _, box_)| box_)
        .filter(|box_| box_.max.y > yard && box_.max.y <= yard + crate::walk::STEP)
        .collect()
}

/// How high the ground is under a body standing here, which is the
/// yard unless something you can step onto is under it.
///
/// **And a little before it is under them.** A middle crosses a
/// threshold half a stride after the foot that is swinging over it
/// does, so a body that rises when its middle arrives puts that boot
/// through the stone's outer face: measured at the hall's own door,
/// 57 millimetres in. A body rises as it reaches a threshold, which
/// is what taking a step up is.
///
/// Only onto a threshold, though, and never onto anything taller than
/// one. A rule written as "the highest thing under the whole
/// footprint" carries a body half a metre up the side of the woodpile
/// as it walks past, and the woodpile is a thing you walk round:
/// `tests::nobody_walks_through_a_wall` is what keeps bodies out of
/// those, and this is only for the ones they walk over.
fn stood_on(reaches: f32, at: Vec3, boxes: &[Aabb]) -> f32 {
    let yard = hall(reaches).at.y;
    let under = |by: f32| {
        boxes
            .iter()
            .filter(|box_| {
                at.x >= box_.min.x - by
                    && at.x <= box_.max.x + by
                    && at.z >= box_.min.z - by
                    && at.z <= box_.max.z + by
            })
            .map(|box_| box_.max.y)
            .fold(yard, f32::max)
    };
    let now = under(0.0);
    let soon = under(crate::people::REACHES_AHEAD);

    // a millimetre of slack, because the hall is written 2600 metres
    // from the middle of the world and a float that far out is a
    // quarter of a millimetre wide
    match soon - now <= FLOOR_UP + 0.001 {
        true => soon,
        false => now,
    }
}

/// Put a round's bodies on the ground under them.
///
/// **After `people::apart`,** which pushes two bodies apart along the
/// line between them and so moves them in three dimensions: one on the
/// floor and one in the yard are 60 millimetres apart in height before
/// anything else, and the push shares that out between them.
pub fn stand_them_up(reaches: f32, trail: &Trail, where_they_are: &mut [Vec3]) {
    let boxes = underfoot(reaches, trail);

    for at in where_they_are.iter_mut() {
        at.y = stood_on(reaches, *at, &boxes);
    }
}

/// The clear air inside the hall.
pub fn inside(reaches: f32) -> Aabb {
    let one = hall(reaches);

    corners(
        vec3(
            one.at.x - one.wide * 0.5 + WALL_THICK,
            one.at.y + FLOOR_UP,
            one.at.z - one.long * 0.5 + WALL_THICK,
        ),
        vec3(
            one.at.x + one.wide * 0.5 - WALL_THICK,
            one.at.y + one.eaves,
            one.at.z + one.long * 0.5 - WALL_THICK,
        ),
    )
}

/// The hall's walls, which used to be one box and are now six.
///
/// **The flanks run the whole length and the gables fit between them.**
/// Mitred, the two would meet face to face in one plane down every
/// corner. Run through, the gable's ends are buried inside the flanks and
/// there is nothing in a plane with anything.
///
/// **And the east flank is in three pieces**, because the door is in it:
/// the run each side and the lintel over it. The lintel is above head
/// height and could be left out of the colliders without anybody
/// noticing, which is the reason to put it in.
pub fn hall_walls(reaches: f32) -> Vec<Aabb> {
    let one = hall(reaches);
    let (door, wide, high) = doorway(reaches);
    let (foot, head) = (one.at.y, one.at.y + one.eaves);
    let (west, east) = (one.at.x - one.wide * 0.5, one.at.x + one.wide * 0.5);
    let (south, north) = (one.at.z - one.long * 0.5, one.at.z + one.long * 0.5);

    vec![
        corners(
            vec3(west, foot, south),
            vec3(west + WALL_THICK, head, north),
        ),
        corners(
            vec3(east - WALL_THICK, foot, south),
            vec3(east, head, door.z - wide * 0.5),
        ),
        corners(
            vec3(east - WALL_THICK, foot, door.z + wide * 0.5),
            vec3(east, head, north),
        ),
        corners(
            vec3(east - WALL_THICK, foot + high, door.z - wide * 0.5),
            vec3(east, head, door.z + wide * 0.5),
        ),
        corners(
            vec3(west + WALL_THICK, foot, south),
            vec3(east - WALL_THICK, head, south + WALL_THICK),
        ),
        corners(
            vec3(west + WALL_THICK, foot, north - WALL_THICK),
            vec3(east - WALL_THICK, head, north),
        ),
    ]
}

/// The floor you stand on in there, which is boards and not the yard.
pub fn floor(reaches: f32) -> Aabb {
    let one = hall(reaches);
    let air = inside(reaches);

    corners(
        vec3(air.min.x, one.at.y - 0.5, air.min.z),
        vec3(air.max.x, one.at.y + FLOOR_UP, air.max.z),
    )
}

/// The fire down the middle: how far it runs, how far across, and how
/// high its kerb stands.
///
/// **A trench down the length and not a hearth at one end.** You come
/// in at the east gable and the hall runs twenty-four metres away from
/// you, so a fire at the far end is a bright wall with a dark walk to
/// it. A trench is what you walk along, and it is what a longhouse has.
///
/// **Along `wide` and not along `long`.** The hall's `wide` is its
/// twenty-four metres and its `long` is its nine, which is the other
/// way round from what those names say and is the first thing this room
/// was built wrong: a sixteen metre fire laid along `long` runs out
/// through both walls.
pub const FIRE_LONG: f32 = 16.0;
pub const FIRE_WIDE: f32 = 1.3;

/// How high the kerb round it stands, which is **higher than a body gets
/// over**, by either of the two ways a body gets over things.
///
/// It was 0.22, and you walked up onto the hearth and along the length of
/// the fire through the flames. Jake, with a recording, 2026-11-11: in the
/// hall i can walk on the candles.
///
/// **There are two gates and it has to clear both.** `in_the_way` keeps a
/// box out of the walls until it stands `rides` over your feet, and `rides`
/// grows with distance, so a box this low is still ground when the body's
/// own sphere is already touching it, and the sphere is then pushed up and
/// over. That gate is `RIDES` plus `RAMPS` across a body's radius, which is
/// 0.37. The other is `over_a_step`, which lifts a body onto anything up to
/// `walk::STEP` whole and in one frame, and that gate is 0.42.
///
/// It was written against the first alone, as 0.37 and a little, and the
/// little brought it to 0.42: the second gate's own number, to the digit. So
/// it cleared one gate by five centimetres and tied the other, and a tie is
/// settled by the last digit of whatever carried the box onto the round
/// world. With the bridge 1500 up, the trench read 0.42000 in the body's own
/// frame and stopped you; at 600 the same trench read 0.41988 and you
/// climbed it and walked the length of the fire. Nothing said so, because
/// the test that held this asked about the first gate
/// only. — `tests::you_cannot_walk_up_onto_the_fire`
///
/// So it is written against `walk::STEP`, which is the higher of the two as
/// both now stand. They are separate numbers that happen to run in this
/// order, so the test asks about both rather than about whichever is written
/// here.
pub const FIRE_KERB: f32 = crate::walk::STEP + 0.05;

/// The courses the hearth stands on, from the floor up: how high each
/// one is and how far it reaches out past the trench on every side.
///
/// **Because a fire laid in the floor is a fire on the floor.** The
/// trench's rim was flush with the boards, so down the length of the
/// hall what you saw was flames standing on a dark plane with nothing
/// under them. Jake, 2026-12-16: *bring the fire place or pit, whatever
/// you call it, up so the middle isn't just on the ground.*
///
/// **They step in going up**, which is what makes it masonry rather
/// than a box. Jake picked this one off four, 2026-12-16, against a
/// plain plinth and a two course version: it is the arced container he
/// asked about, cut as steps.
///
/// **The lowest course is the one that keeps you off the fire**, and it
/// is the only one that could be. It stands `FIRE_KERB`, which clears
/// both of walking's gates; the thin courses over it are out of reach
/// because of it rather than on their own account. Narrow was tried
/// first, on the idea that a ledge too shallow to stand on refuses by
/// itself: at 0.30 high and 0.22 out a body walked up it and clean over
/// the fire, and at 0.22 it stood on the masonry and stayed there. A
/// course under the gate is a step however little of it there is.
/// — `tests::you_cannot_walk_up_onto_the_fire`
pub const HEARTH_COURSES: &[(f32, f32)] =
    &[(FIRE_KERB, 0.34), (0.07, 0.24), (0.07, 0.15), (0.07, 0.07)];

/// How far the trench's own rim stands over the boards, which is what
/// those courses come to.
pub fn hearth_up() -> f32 {
    HEARTH_COURSES.iter().map(|(high, _)| high).sum()
}

/// Those courses as boxes, widest and lowest first.
pub fn hearth(reaches: f32) -> Vec<Aabb> {
    let one = hall(reaches);
    let mut foot = one.at.y + FLOOR_UP;
    let mut out = Vec::new();

    for (high, past) in HEARTH_COURSES.iter().copied() {
        out.push(corners(
            vec3(
                one.at.x - FIRE_LONG * 0.5 - past,
                foot,
                one.at.z - FIRE_WIDE * 0.5 - past,
            ),
            vec3(
                one.at.x + FIRE_LONG * 0.5 + past,
                foot + high,
                one.at.z + FIRE_WIDE * 0.5 + past,
            ),
        ));

        foot += high;
    }

    out
}

/// How high the rim round the trench stands over the courses under it.
///
/// **It is a lip and not the barrier it used to be.** Flush with the
/// boards, the kerb was the only thing between you and the coals and so
/// had to clear both of walking's gates on its own. Standing on a course
/// that already clears them, it is free to be the height a rim round a
/// fire looks like.
pub const FIRE_RIM: f32 = 0.25;

/// The trench, which is what you cannot walk into.
///
/// **The whole box and not the stones round it.** What is drawn is a rim
/// with an open middle; what stops you is the lot, because the open
/// middle is a fire.
pub fn fire(reaches: f32) -> Aabb {
    let one = hall(reaches);
    let foot = one.at.y + FLOOR_UP + hearth_up();

    corners(
        vec3(one.at.x - FIRE_LONG * 0.5, foot, one.at.z - FIRE_WIDE * 0.5),
        vec3(
            one.at.x + FIRE_LONG * 0.5,
            foot + FIRE_RIM,
            one.at.z + FIRE_WIDE * 0.5,
        ),
    )
}

/// How wide the stones round the rim are.
pub const RAIL_WIDE: f32 = 0.3;

/// The four stones round the rim, which is what is drawn of the kerb.
///
/// **A rim round a hole, not a lid on a box.** The first build drew the
/// whole trench as one stone with the coals laid over its top, which is
/// a raised block with a glowing lid: no trench, no depth, and the two
/// tops in one plane stippling down the length of the hall.
pub fn fire_rails(reaches: f32) -> Vec<Aabb> {
    let whole = fire(reaches);

    vec![
        corners(
            whole.min,
            vec3(whole.max.x, whole.max.y, whole.min.z + RAIL_WIDE),
        ),
        corners(
            vec3(whole.min.x, whole.min.y, whole.max.z - RAIL_WIDE),
            whole.max,
        ),
        // **The ends run between the sides and not across them.** Run
        // through, the two lap at each corner and their tops are two
        // exposed faces at one height: a thirty centimetre square of
        // stipple at each end of the trench.
        corners(
            vec3(whole.min.x, whole.min.y, whole.min.z + RAIL_WIDE),
            vec3(
                whole.min.x + RAIL_WIDE,
                whole.max.y,
                whole.max.z - RAIL_WIDE,
            ),
        ),
        corners(
            vec3(
                whole.max.x - RAIL_WIDE,
                whole.min.y,
                whole.min.z + RAIL_WIDE,
            ),
            vec3(whole.max.x, whole.max.y, whole.max.z - RAIL_WIDE),
        ),
    ]
}

/// The bed of coals inside the rim.
///
/// **Under the rim's top and not level with it.** Level, the two faces
/// fight; under, the rim throws a shadow line along the coals, which is
/// the thing that says there is a trench.
pub fn coals(reaches: f32) -> Aabb {
    let whole = fire(reaches);

    corners(
        vec3(
            whole.min.x + RAIL_WIDE,
            whole.min.y,
            whole.min.z + RAIL_WIDE,
        ),
        vec3(
            whole.max.x - RAIL_WIDE,
            whole.max.y - 0.07,
            whole.max.z - RAIL_WIDE,
        ),
    )
}

/// A flame, turned rather than boxed.
///
/// How many lights the fire is and how high above the kerb they sit.
///
/// **Three, because sixteen metres lit from a point in the middle is a
/// hearth with a long dark trench either side.** Few enough that the
/// three read as one fire and the falloff between them is the length of
/// the hall rather than three lamps in a row.
pub const FIRES: usize = 3;
/// How hard the trench burns, in kilowatts, and how much of its own
/// light it takes back.
///
/// **Picked for the height it comes out at.** Everything the eye can
/// measure about the engine's fire follows from how wide the bed is,
/// how far it runs and this, so the one number a game chooses is the
/// power and the one thing it is chosen against is the flame. At the
/// bed below this stands a metre, which is a fire you see the length
/// of a hall and half the height of the ties over it.
///
/// Sixty-six cone meshes stood here before, between 0.18 and 0.67 each,
/// spaced closer than the narrowest of them was wide so that no two left
/// a gap. All of that was a drawing of what the march now does: Jake,
/// with a recording, 2026-11-11, had already had to ask for them closer
/// together, which is the fault a row of separate flames has however
/// many you use.
pub const KILOWATTS: f32 = 330.0;
pub const SOOT: f32 = 0.55;

/// How thick a log on the fire is, how long before its own size, and
/// how close together they lie as a share of their own length.
///
/// **A fire has to be burning something.** The trench had a bed of
/// coals and nothing on it, so what stood in it was a flame coming out
/// of a floor. Jake, on the first clip of the marched fire: *there's no
/// logs or coals either.* The coals were there and under an opaque
/// fire; the wood was not there at all.
pub const LOG_THICK: f32 = 0.22;
pub const LOG_LONG: f32 = 1.3;
pub const LOG_LAPS: f32 = 0.72;

/// How far off the trench's own line one may be turned, in radians.
///
/// **Because a row of them square to the trench is a railway.** Wood
/// goes on a fire by being thrown at it.
pub const LOG_SKEW: f32 = 0.5;

/// The wood on the fire: where the middle of each log is, how long it
/// is, how far round it is turned, and how hot it has got.
///
/// **The last of those because a log in a fire is not brown.** Wood
/// that has been in a 330 kW trench for an hour is charred black where
/// the flame has left it and glowing where the flame is on it, and
/// drawn in `aim::LOG` the whole row came out as grey slabs lying in a
/// gutter. The heat is what the one is lerped to the other by.
///
/// Off a hash rather than a table, the way `flame_sits` is, so no two
/// are alike and the row is the same from one frame to the next.
pub fn wood(reaches: f32) -> Vec<(Vec3, f32, f32, f32)> {
    let bed = coals(reaches);
    let room = (bed.size().x - LOG_LONG).max(0.0);
    let many = (room / (LOG_LONG * LOG_LAPS)).ceil() as usize;

    (0..many)
        .map(|n| {
            let mut hash = (n as u32 + 1).wrapping_mul(0x9e37_79b9);

            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x85eb_ca6b);
            hash ^= hash >> 13;

            let aside = (hash & 0x3ff) as f32 / 1023.0 - 0.5;
            let round = ((hash >> 10) & 0x3ff) as f32 / 1023.0 - 0.5;
            let lift = ((hash >> 20) & 0xff) as f32 / 255.0;
            let heat = ((hash >> 28) & 0xf) as f32 / 15.0;
            let long = LOG_LONG * (0.78 + lift * 0.44);
            let turn = round * LOG_SKEW;
            // how far off the middle it may lie and still be in the
            // trench, which is what the turn has eaten into
            let over = (bed.size().z - LOG_THICK - long * turn.sin().abs()).max(0.0);

            (
                vec3(
                    bed.min.x + LOG_LONG * 0.5 + (n as f32 + 0.5) / many as f32 * room,
                    bed.max.y + LOG_THICK * (0.5 + lift * 0.5),
                    bed.center().z + aside * over,
                ),
                long,
                turn,
                heat,
            )
        })
        .collect()
}

/// What a log in the trench is made of.
///
/// **Darker than `aim::COAL`, which is already dark.** Charcoal
/// reflects a few per cent of what falls on it, and three lamps a
/// metre away are enough that a sixteenth still comes back as bright
/// salmon: the first row of these was lit like pink dowelling. Its own
/// constant rather than a colour added to `aim`, because that file is
/// under the signature and a palette entry is not worth a ceremony.
pub const CHARRED: Vec4 = vec4(0.045, 0.028, 0.022, 1.0);

/// How many ways round a log is built and how many along it, how far
/// its flutes wind over its length in turns, and how many knots it
/// carries.
const LOG_ROUND: u32 = 10;
const LOG_ALONG: u32 = 22;
const LOG_TWIST: f32 = 0.38;
const LOG_KNOTS: usize = 3;

/// How many faces a split billet has, and how far the nearest of them
/// may lie from the middle as a share of the roundest it could be.
const LOG_FACES: usize = 5;
const LOG_SPLIT: f32 = 0.42;

/// A log: a bowed, fluted, knotted billet lying along y, a unit long
/// and half a unit across, so it is scaled the way the peg it replaces
/// was.
///
/// **Because a cylinder is a dowel.** Jake, on the hall: *the logs are
/// too smooth and cylindrical, logs have knots and twists.* A turn is
/// a profile swept round, so the only shape it can carry is rings: a
/// swelling all the way round, which is a turned bead and not a knot.
/// This is a surface instead, and the radius reads the way round as
/// well as the way along, so a knot is a lump on one side of one place
/// and the flutes wind as they run.
///
/// Three of these are built with different seeds and the row takes
/// them in turn, because six of one log is six of one log however they
/// are laid.
pub fn log_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::{PI, TAU};

    // the flat ends, as `cellar::lidded` does them: a log is sawn
    const LID: f32 = 0.055;

    let knots: Vec<(f32, f32, f32)> = (0..LOG_KNOTS)
        .map(|k| {
            let mut hash = seed
                .wrapping_mul(0x9e37_79b9)
                .wrapping_add((k as u32 + 1).wrapping_mul(0x85eb_ca6b));

            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0xc2b2_ae35);
            hash ^= hash >> 13;

            (
                (hash & 0x3ff) as f32 / 1023.0,
                0.16 + ((hash >> 10) & 0x3ff) as f32 / 1023.0 * 0.68,
                0.45 + ((hash >> 20) & 0xff) as f32 / 255.0 * 0.55,
            )
        })
        .collect();

    // **The faces it was split along.** A radius that reads only the
    // way round and the way along is still a circle in section, and a
    // circle in section a metre long is a dowel whatever is bumped on
    // to it. Firewood is split: it has flats that meet at ridges, and
    // that is most of what says it is not a pole. Each face is a
    // distance and a direction, and the section is as near the middle
    // as the nearest face lets it be.
    let faces: Vec<(f32, f32)> = (0..LOG_FACES)
        .map(|f| {
            let mut hash = seed
                .wrapping_mul(0x27d4_eb2d)
                .wrapping_add((f as u32 + 1).wrapping_mul(0x9e37_79b9));

            hash ^= hash >> 16;
            hash = hash.wrapping_mul(0x7feb_352d);
            hash ^= hash >> 15;

            (
                // where it faces, scattered round rather than even, so
                // the billet is not a cut gemstone
                (f as f32 + (hash & 0x3ff) as f32 / 1023.0 * 0.8) / LOG_FACES as f32,
                // **Two of them deep and the rest barely there.** A
                // billet off a round log is a wedge: two flats where
                // the axe went and the bark round the back of it.
                // Five faces all cut to a hashed depth gave a
                // fifty-sided coin, near enough round whatever the
                // numbers were.
                0.5 * (1.0
                    - LOG_SPLIT
                        * match f < 2 {
                            true => 0.72 + ((hash >> 10) & 0x3ff) as f32 / 1023.0 * 0.28,
                            false => ((hash >> 10) & 0x3ff) as f32 / 1023.0 * 0.12,
                        }),
            )
        })
        .collect();

    let fat = move |u: f32, v: f32| {
        let wind = (u + v * LOG_TWIST) * TAU;
        // the taper and the grain, before the faces take their share
        let round = 0.5 * (1.0 - 0.16 * v) + 0.022 * (wind * 7.0).sin();
        let mut out = round;

        for (way, deep) in &faces {
            // and the faces wind with the length, because a split
            // billet is not split along a straight line either
            let off = (u - way - v * LOG_TWIST) * TAU;
            let facing = off.cos();

            if facing > 0.2 {
                out = out.min(deep / facing);
            }
        }

        for (round, along, big) in &knots {
            let way = (u - round + 1.5).fract() - 0.5;
            let down = v - along;
            let near = (way / 0.11) * (way / 0.11) + (down / 0.07) * (down / 0.07);

            out += 0.19 * big * (-near).exp();
        }

        out
    };

    let mut mesh = blitzkit::mesh::MeshData::surface(LOG_ROUND, LOG_ALONG, move |u, v| {
        let (along, share) = if v < LID {
            (0.0, v / LID)
        } else if v > 1.0 - LID {
            (1.0, (1.0 - v) / LID)
        } else {
            ((v - LID) / (1.0 - 2.0 * LID), 1.0)
        };
        let round = -u * TAU;
        let out = fat(u, along) * share;
        // and a bow in it, because wood off a tree is not straight
        let bow = 0.075 * ((along - 0.5) * PI).cos();

        vec3(round.cos() * out + bow, along - 0.5, round.sin() * out)
    });
    mesh.compute_normals();

    // **And faceted, which is the half that makes the rest show.**
    // Averaged normals shade a ten sided prism as the cylinder it is
    // an approximation of, so the split faces, the knots and the
    // flutes all went in and the thing stayed a dowel. `garden::faceted`
    // gives every triangle its own normal, and then the faces are
    // faces.
    crate::garden::faceted(mesh)
}

/// How many ways round a cinder is built and how many along it.
const CINDER_ROUND: u32 = 7;
const CINDER_ALONG: u32 = 5;

/// A cinder: a lumpy, faceted nugget a unit across.
///
/// **Because a disc is a coin.** Jake, on the hall: *the embers look
/// like glowing coins*, which is what a squat cylinder seen from above
/// is. Few enough steps that the facets show, and a radius that reads
/// the way round and the way over, so no two sides of one are alike.
pub fn cinder_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::{PI, TAU};

    let off = seed as f32 * 1.37;
    let mut mesh = blitzkit::mesh::MeshData::surface(CINDER_ROUND, CINDER_ALONG, move |u, v| {
        let round = -u * TAU;
        let over = (v - 0.5) * PI;
        let out = 0.5
            * (1.0
                + 0.22 * (round * 2.0 + off).sin()
                + 0.16 * (over * 3.0 + off * 1.7).sin()
                + 0.12 * (round * 3.0 - over * 2.0 + off).sin());

        vec3(
            round.cos() * over.cos() * out,
            over.sin() * out,
            round.sin() * over.cos() * out,
        )
    });
    mesh.compute_normals();

    crate::garden::faceted(mesh)
}

/// How big a coal on the bed is and how far apart they lie.
pub const COAL_WIDE: f32 = 0.11;
pub const COAL_APART: f32 = 0.19;

/// The coals on the bed: where each one is, how big it is, and a roll
/// of its own between nought and one, which is what decides whether it
/// is alight.
///
/// **Because a slab is a hot plate.** The bed was one box in
/// `aim::HEARTH_COALS`, which under three lamps came out as fifteen
/// metres of polished copper and was the brightest thing in the hall
/// the moment the fire stopped hiding it. Coals are small, uneven and
/// mostly dark, and the few that are not are what the eye calls a
/// fire. Spec 0280 had already found this in a cabin; the hall is the
/// same lesson at twenty times the length.
pub fn embers(reaches: f32) -> Vec<(Vec3, f32, f32)> {
    let bed = coals(reaches);
    let many = (bed.size().x / COAL_APART).ceil() as usize;

    (0..many)
        .map(|n| {
            let mut hash = (n as u32 + 7).wrapping_mul(0x9e37_79b9);

            hash ^= hash >> 15;
            hash = hash.wrapping_mul(0x85eb_ca6b);
            hash ^= hash >> 13;

            let aside = (hash & 0x3ff) as f32 / 1023.0 - 0.5;
            let big = ((hash >> 10) & 0x3ff) as f32 / 1023.0;
            let roll = ((hash >> 20) & 0x3ff) as f32 / 1023.0;
            let wide = COAL_WIDE * (0.7 + big * 0.7);

            (
                vec3(
                    bed.min.x + (n as f32 + 0.5) / many as f32 * bed.size().x,
                    bed.max.y,
                    bed.center().z + aside * (bed.size().z - wide),
                ),
                wide,
                roll,
            )
        })
        .collect()
}

/// Where the fire stands, which is on the wood and not on the coals.
///
/// **On what is alight.** A fire whose base is under its own fuel has
/// its root hidden and its flames coming up out of the floor beside the
/// logs, which is what `chess::burns` says about a hearth the size of a
/// washing basket and is no less true of sixteen metres of trench.
pub fn burns(reaches: f32) -> Vec3 {
    let bed = coals(reaches);

    // the top of the tallest log `wood` lays, which is where what is
    // alight is
    Vec3::new(bed.center().x, bed.max.y + LOG_THICK * 1.5, bed.center().z)
}

/// How wide its bed is, across the trench.
pub fn burns_wide(reaches: f32) -> f32 {
    coals(reaches).size().z
}

/// How far it runs, along the trench.
///
/// **The bed less its own width.** A fire with a length is drawn round a
/// line of that length with a round end on each, so a line as long as
/// the coals puts half a width of fire out over the stone at either end.
/// Taking the width off leaves the whole footprint on the bed, which is
/// what `tests::the_fire_is_on_the_coals_and_nowhere_else` asks.
pub fn burns_long(reaches: f32) -> f32 {
    (coals(reaches).size().x - burns_wide(reaches)).max(0.0)
}

/// **Up at the flames and not down on the coals.** At a hand above the
/// bed, the three lamps lit the bed itself harder than anything else in
/// the room and it came out white: a sixteen metre lightbox. A fire
/// gives its light off from its flames.
pub const FIRE_UP: f32 = 0.62;

pub fn fires(reaches: f32) -> Vec<Vec3> {
    let one = hall(reaches);
    // off the trench's own rim, so the courses under it carry the light
    // up with them
    let foot = fire(reaches).max.y + FIRE_UP;

    (0..FIRES)
        .map(|n| {
            let along = (n as f32 + 0.5) / FIRES as f32 - 0.5;

            vec3(one.at.x + along * FIRE_LONG, foot, one.at.z)
        })
        .collect()
}

/// The posts that carry the roof: how far either side of the middle, how
/// thick, how many bays they make, and how high the beam across them sits.
///
/// **Seven bays and so eight posts a side, which is an even number.** A
/// longhouse is a nave and two aisles and the posts are what makes the
/// length read as length, and they are what the firelight has to fall
/// across: a room lit off the floor with nothing standing up in it is a
/// lit floor. An odd count puts one of them in the middle, which is dead
/// in front of the door.
///
/// **Moved out with the walls and not left where it was.** The posts
/// stand just inside the benches, which stand against the walls, so
/// widening the hall without moving them would have put them in the
/// middle of the new aisle with a two metre strip of nothing behind
/// each one. The width went up by three and this went up by half of
/// it, which keeps the strip behind a post the same hand's breadth it
/// has always been and gives the whole of the three metres to the
/// aisle.
pub const POST_ASIDE: f32 = 4.1;
pub const POST_THICK: f32 = 0.32;
pub const BAYS: usize = 7;

/// How high the ties cross, which is its own number and not the door's.
///
/// **Over the head of the way in, with room to see it is over.** This was
/// 2.8 and so was `DOOR_HIGH`, and the two were never the same question:
/// one is how high a beam crosses a hall and the other is how tall a door
/// is. They agreed by accident, which put every tie's underside in the
/// lintel's own plane and the last of them a metre and a fifth inside the
/// opening, so looking out through the door you got a bar across the top
/// of it. Jake, 2026-12-15: *there's something in the way of this door.*
///
/// Squeezed from both sides, and both sides have a test rather than a
/// sum: it clears the door's head by a quarter of a metre, and its top
/// stays nine centimetres under the hall's own `eaves`, where the wall
/// stops and the roof starts. Written down rather than derived, because
/// a shorter door should not drop the beams of the hall, and a lower
/// roof should not either.
pub const TIE_UP: f32 = 3.05;
pub const TIE_DEEP: f32 = 0.26;

/// Where each post stands along the hall, which is along `wide`.
fn post_line(reaches: f32) -> Vec<f32> {
    let one = hall(reaches);
    let run = one.wide - WALL_THICK * 2.0 - POST_THICK * 2.0 - 1.2;

    (0..=BAYS)
        .map(|n| one.at.x + (n as f32 / BAYS as f32 - 0.5) * run)
        .collect()
}

pub fn posts(reaches: f32) -> Vec<Aabb> {
    let one = hall(reaches);
    let foot = one.at.y + FLOOR_UP;
    let head = one.at.y + TIE_UP;
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        for along in post_line(reaches) {
            let middle = vec3(along, (foot + head) * 0.5, one.at.z + side * POST_ASIDE);

            out.push(Aabb::from_center_size(
                middle,
                vec3(POST_THICK, head - foot, POST_THICK),
            ));
        }
    }

    out
}

/// The beams across the hall, one on each pair of posts.
pub fn ties(reaches: f32) -> Vec<Aabb> {
    let one = hall(reaches);

    post_line(reaches)
        .into_iter()
        .map(|along| {
            Aabb::from_center_size(
                vec3(along, one.at.y + TIE_UP + TIE_DEEP * 0.5, one.at.z),
                vec3(POST_THICK, TIE_DEEP, POST_ASIDE * 2.0 + POST_THICK),
            )
        })
        .collect()
}

/// The benches down each wall, and the one seat that is not a bench.
pub const BENCH_HIGH: f32 = 0.52;
pub const BENCH_DEEP: f32 = 1.1;

/// **Down both flanks, and nothing in the way of the door.** The door is
/// in the east gable, so a bench against either flank is beside it and
/// not across it, and both run the whole length. They fill the aisle
/// from the wall to just short of the posts, which is a strip narrower
/// than a body and was never anywhere to walk.
pub fn benches(reaches: f32) -> Vec<Aabb> {
    let one = hall(reaches);
    let air = inside(reaches);
    let foot = one.at.y + FLOOR_UP;
    let head = foot + BENCH_HIGH;
    let seat = high_seat(reaches);

    [-1.0f32, 1.0]
        .iter()
        .copied()
        .map(|side| {
            let wall = one.at.z + side * (one.long * 0.5 - WALL_THICK);
            let in_to = wall - side * BENCH_DEEP;

            corners(
                vec3(seat.max.x + 0.2, foot, wall.min(in_to)),
                vec3(air.max.x - 0.5, head, wall.max(in_to)),
            )
        })
        .collect()
}

/// The high seat at the west gable, which is the one thing in here that
/// is somewhere rather than somewhere to sit.
///
/// **At the far end, which is what you walk towards.** You come in at
/// the east gable and the fire runs away from you down the length; the
/// thing at the end of it is what the walk is for.
pub fn high_seat(reaches: f32) -> Aabb {
    let one = hall(reaches);
    let air = inside(reaches);
    let foot = one.at.y + FLOOR_UP;

    corners(
        vec3(air.min.x, foot, one.at.z - 1.7),
        vec3(air.min.x + 1.2, foot + BENCH_HIGH + 0.3, one.at.z + 1.7),
    )
}

/// How far along the slope a pitch runs, which is the one number the
/// roof's pieces are cut out of.
pub fn slope_run(one: &Built) -> f32 {
    (one.wide * 0.5).hypot(one.ridge - one.eaves)
}

/// The pieces one pitch of a roof is drawn in: how far along the slope
/// each runs, from the eaves at nought to the ridge at one, and the two
/// ends of it along the building.
///
/// **One piece, and the roof is whole again.** It was three, with a
/// louvre cut out of the ridge and a painted night hung under the hole.
/// Spec 0063's note on that room applies to a hole as well as to a room:
/// a small rectangle of sky in a dark ceiling reads as a panel with
/// something playing on it, whatever is painted on it. Jake, 2026-11-11,
/// twice: it looks like a rectangle of swirling colour, and then a small
/// rectangle doesn't land, just make it the whole ceiling.
///
/// So the night is the ceiling now, per [`night_pitches`], and the roof
/// over it has nothing cut out of it.
pub fn pitch_pieces(one: &Built) -> Vec<(f32, f32, f32, f32)> {
    // the gable overhang, which is what the length was being multiplied
    // by before any of this
    let over = one.long * 0.52;

    vec![(0.0, 1.0, -over, over)]
}

/// How far under the roof the night hangs.
///
/// **Under it and not in it.** Two faces in one plane is the fault this
/// building has hit eight times, and the roof's own boards are what the
/// sky sees from outside. Clear of the pitch's own half thickness, which
/// is 0.11.
pub const NIGHT_UNDER: f32 = 0.12;

/// How deep a rafter is, and how far under the night it hangs.
///
/// **Under the night and not through it**, which is what makes the
/// rafters read as beams across a sky rather than as lines drawn on one.
/// The night is a plane and a rafter is a box, and a plane that passes
/// through a box leaves a seam along it: at 0.16 under the pitch the
/// night at 0.12 cut every rafter in the hall lengthways.
///
/// Written as the sum so the two cannot drift back together.
pub const RAFTER_DEEP: f32 = 0.13;
pub const RAFTER_UNDER: f32 = NIGHT_UNDER + RAFTER_DEEP * 0.5 + 0.02;

/// Said at build time rather than in a test, the way `back::GAUGE_UP`
/// says its own: a rafter cut lengthways by the sky is a thing you see
/// rather than a thing you measure, and this refuses to compile instead.
const _: () = assert!(RAFTER_UNDER - RAFTER_DEEP * 0.5 > NIGHT_UNDER);

/// The painted night, as the two slopes of the roof seen from inside:
/// where each one's middle is, how big its quad is, and how far it is
/// rolled.
///
/// **The whole ceiling and not a hole in it.** What a longhouse gives you
/// when you lie on a bench is the whole underside of its roof, and if
/// that is night then the room is open to it. A rectangle in the middle
/// is a skylight, and a skylight is a thing in a ceiling rather than the
/// ceiling being gone.
///
/// Drawn rather than opened, because from outside this has to stay a
/// roof: the building reads from the top of the bridge by its roofline
/// and one lantern.
pub fn night_pitches(reaches: f32) -> Vec<(Vec3, Vec3, f32)> {
    let one = hall(reaches);
    let rise = one.ridge - one.eaves;
    let slope = (rise / (one.wide * 0.5)).atan();
    let along = slope_run(&one);

    [-1.0f32, 1.0]
        .iter()
        .copied()
        .map(|side| {
            let eaves = vec3(
                one.at.x + side * one.wide * 0.5,
                one.at.y + one.eaves,
                one.at.z,
            );
            let ridge = vec3(one.at.x, one.at.y + one.ridge, one.at.z);
            let middle = (eaves + ridge) * 0.5 - Vec3::Y * NIGHT_UNDER;

            (middle, vec3(along, 1.0, one.long), -side * slope)
        })
        .collect()
}

/// The triangle over each gable wall, between the eaves and the roof.
///
/// **Open until somebody could get inside.** The walls stop at the eaves
/// and the roof rises past them to the ridge, which from outside is a
/// gap tucked under an overhang and from inside is a triangle of night
/// sky at each end of the hall. Nobody could be inside until spec 0060,
/// so nobody had seen it.
///
/// A tent in a unit square: `x` from minus one to one, `y` from nought
/// at the eaves to one at the apex, flat in `z`. Scaled to the half
/// width and the rise, it is the shape the two pitches leave.
///
/// **Flat and drawn twice.** It is one surface and has one side, so each
/// gable gets two: one facing in and one facing out, the second turned
/// about `y` rather than scaled by a negative, which is the thing that
/// turns a mesh inside out quietly.
pub fn gable_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(28, 10, |u, v| {
        let across = u * 2.0 - 1.0;

        vec3(across, v * (1.0 - across.abs()), 0.0)
    });

    mesh.compute_normals();
    mesh
}

/// How far either side of the gable's middle plane its two faces sit.
pub const GABLE_APART: f32 = 0.16;

/// How fine the painted night is drawn.
pub const NIGHT_TEXELS: u32 = 512;

/// The eddies the sky turns about: where each one is, how many times the
/// band goes round it, and how far its pull reaches.
const EDDIES: [(f32, f32, f32, f32); 3] = [
    (0.32, 0.38, 3.0, 2.6),
    (0.70, 0.60, -2.0, 3.4),
    (0.52, 0.80, 2.0, 4.2),
];

/// How many stars there are, how wide the widest one's halo is, how faint
/// the faintest burns, and how steeply the bright ones thin out.
///
/// **Seven was the whole of the trouble.** Seven hand placed stars over a
/// swirl leaves the swirl carrying the picture, and a swirl carrying a
/// picture is a pattern rather than a sky: Jake, 2026-11-11, is it supposed
/// to be the northern lights, it looks like a rectangle of swirling colour.
/// What a night has is a great many faint ones and a few that catch you.
///
/// `STAR_FEW` is the exponent the pick is raised to, so most come out near
/// the faint end and the bright ones are rare without being listed.
pub const STARS: usize = 54;
const STAR_HALO: f32 = 0.055;
const STAR_FAINT: f32 = 0.18;
const STAR_FEW: f32 = 3.0;

/// Where one of them is, how far its halo reaches and how hard it burns.
///
/// Off a hash rather than a table, the way `flame_sits` is: fifty-four
/// stars written out is fifty-four rows nobody can check, and the thing
/// worth saying about them is the distribution and not the places.
fn star_at(which: usize) -> (f32, f32, f32, f32) {
    let mut hash = (which as u32).wrapping_mul(0x9e37_79b9);

    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;

    let u = (hash & 0x3ff) as f32 / 1023.0;
    let v = ((hash >> 10) & 0x3ff) as f32 / 1023.0;
    let pick = ((hash >> 20) & 0x3ff) as f32 / 1023.0;
    let hard = STAR_FAINT + pick.powf(STAR_FEW) * (1.0 - STAR_FAINT);

    (u, v, STAR_HALO * (0.4 + hard * 0.8), hard)
}

/// How much of the swirl survives into the colour.
///
/// **It was the subject and it wants to be the ground.** At its full
/// strength the bands are what you read, which is the whole of why the
/// panel looked like a screen with something playing on it rather than a
/// hole with a night behind it.
const SWIRL: f32 = 0.42;

/// A night painted rather than photographed, for the hole in the ridge.
///
/// **It is a panel in the hall and not the sky.** Spec 0056 parked the
/// aurora because the weather moves by sliding the sky's own picture and
/// there is one sky for the whole building, so anything painted into it
/// turns up over the zen garden. A picture under a hole owes nothing to
/// any of that.
///
/// **Swirl, then stars, in that order.** The swirl is the ground and the
/// stars are laid over it, which is the way round the painting is made
/// and the way round that keeps a star from being half a band.
///
/// The stars are a bright core inside a wide halo rather than bright
/// dots. This canvas clips at one, so a star that is only brighter is a
/// white dot with a hard edge, which is the fault the runestone's carving
/// spent a day on.
pub fn night_sky() -> blitzkit::texture::TextureData {
    let n = NIGHT_TEXELS;
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    // the two ends of the sky's own colour, which the bands run between
    // **Deep, because the panel is multiplied past one.** At the colour
    // a night sky looks on paper, every band of it clipped and the
    // whole thing came out light blue with white blotches in it.
    // **Far darker than it was.** It ran to a cobalt that clipped in blue
    // once `NIGHT_BURNS` had multiplied it, so the hole in the ridge was a
    // lit rectangle in a dark ceiling. A night sky is nearly black and what
    // you see in it is the stars.
    let deep = vec3(0.008, 0.016, 0.055);
    let pale = vec3(0.030, 0.085, 0.210);
    let star = vec3(1.0, 0.74, 0.26);

    for down in 0..n {
        for across in 0..n {
            let u = (across as f32 + 0.5) / n as f32;
            let v = (down as f32 + 0.5) / n as f32;
            let mut band = ((u * 11.0).sin() + (v * 9.3).cos()) * 0.17;

            for (at_u, at_v, turn, reach) in EDDIES {
                let (du, dv) = (u - at_u, v - at_v);
                let away = (du * du + dv * dv).sqrt().max(1e-3);

                // round the eddy and out from it at once, which is what
                // makes a band curl rather than ring
                band += (dv.atan2(du) * turn + away * 24.0).sin() * (-(away * reach)).exp();
            }

            let mut colour = deep + (pale - deep) * (band * SWIRL * 0.5 + 0.5).clamp(0.0, 1.0);

            for (at_u, at_v, reach, hard) in (0..STARS).map(star_at) {
                let away = (u - at_u).hypot(v - at_v);
                let near = 1.0 - (away / reach).min(1.0);
                // the halo, and a core inside it that goes white
                let halo = near * near * near;
                let core = (1.0 - (away / (reach * 0.26)).min(1.0)).powi(2);

                colour += star * hard * halo + Vec3::ONE * hard * core;
            }

            let at = ((down * n + across) * 4) as usize;

            for (c, one) in colour.to_array().iter().copied().enumerate() {
                pixels[at + c] = (one.clamp(0.0, 1.0) * 255.0).round() as u8;
            }

            pixels[at + 3] = 255;
        }
    }

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REACHES: f32 = 20.0;

    /// Spec 0060: the sill runs under the doorway too, and lies flat there.
    ///
    /// **Both halves, because each is a way to get it wrong.** Left out,
    /// the course breaks where the way in is and the hall stands with
    /// daylight under its door: Jake, 2026-12-16, *the hall's floor
    /// floats above the ground*. Laid like the rest of the course, it
    /// rises as far proud of the foot as the gable does, which at 0.43
    /// is a step past `walk::STEP` and a door you cannot walk through.
    ///
    /// Sampled across the whole east wall rather than at the doorway
    /// alone, so the question is asked of the course and not of the one
    /// piece this was about.
    #[test]
    fn the_sill_runs_under_the_doorway_and_lies_flat_there() {
        let reaches = REACHES;
        let one = hall(reaches);
        let (door, wide, _) = doorway(reaches);
        let stones = sill(reaches, &one);
        let east = one.at.x + one.wide * 0.5 - WALL_THICK * 0.5;
        let (south, north) = (one.at.z - one.long * 0.5, one.at.z + one.long * 0.5);
        let mut asked = 0;

        for n in 0..=40 {
            let z = south + (north - south) * n as f32 / 40.0;
            let at = vec3(east, 0.0, z);
            let over = proud(reaches, &one, at);

            if over <= 0.0 {
                continue;
            }

            asked += 1;

            let under: Vec<&Aabb> = stones
                .iter()
                .filter(|s| s.min.x <= east && s.max.x >= east && s.min.z <= z && s.max.z >= z)
                .collect();

            assert!(
                under
                    .iter()
                    .any(|s| s.min.y <= one.at.y - over && s.max.y >= one.at.y),
                "the wall stands {:.3} clear of the ball at z {:.2} and no \
                 stone there reaches from the ground to its foot",
                over,
                z - door.z
            );

            if (z - door.z).abs() > wide * 0.5 {
                continue;
            }

            for stone in under {
                assert!(
                    stone.max.y <= one.at.y + FLOOR_UP + 1e-3,
                    "a stone in the doorway tops out {:.3} over the floor, \
                     and `walk::STEP` is {}",
                    stone.max.y - one.at.y - FLOOR_UP,
                    crate::walk::STEP
                );
            }
        }

        assert!(
            asked > 20,
            "only {} of the samples stood clear of the ball, so this test \
             asked almost nothing",
            asked
        );
    }

    /// Spec 0068: a roof is pieces, and two courses do not line up.
    ///
    /// **Which is a look, so this holds the two things under it.** A course
    /// in one piece has no vertical joint anywhere in it, and that is a
    /// sawn board however many you stack; courses that line up are a seam
    /// running up the pitch. Jake, 2026-11-13: make the village roofs read
    /// as shingle, not planks.
    ///
    /// Where the pieces fall is `roofing::coursed`'s own business and its
    /// own tests. What this holds is that `turfing` asks for them and hands
    /// it the course it is on.
    #[test]
    fn a_roof_is_pieces_and_two_courses_do_not_line_up() {
        for one in built(REACHES) {
            // one pitch of it, since both carry the same courses at the
            // same heights and merging them says nothing
            let mut courses: Vec<(f32, Vec<f32>)> = Vec::new();

            for (at, _, _, _) in turfing(&one).into_iter().filter(|one| one.2 < 0.0) {
                match courses.iter_mut().find(|(up, _)| (up - at.y).abs() < 1e-3) {
                    Some((_, along)) => along.push(at.z),
                    None => courses.push((at.y, vec![at.z])),
                }
            }

            courses.sort_by(|a, b| a.0.total_cmp(&b.0));

            for (_, along) in courses.iter() {
                assert!(
                    along.len() > 1,
                    "a course of a {:.1} by {:.1} roof is one piece across the whole of it",
                    one.wide,
                    one.long
                );
            }

            for pair in courses.windows(2) {
                assert!(
                    pair[0].1.len() != pair[1].1.len()
                        || pair[0]
                            .1
                            .iter()
                            .zip(pair[1].1.iter())
                            .any(|(under, over)| (under - over).abs() > 1e-3),
                    "two courses next to each other have their pieces in the same places"
                );
            }
        }
    }

    /// Spec 0068: the courses lap, so there is no hole up the pitch.
    ///
    /// **Because the gap was taken both ways.** One number said how far a
    /// piece stood from its neighbour across the slope, which is a joint,
    /// and how far a course stood from the one above it, which is a hole:
    /// the water's own way down the roof had a TURF_GAP gap in it every course,
    /// and a sod is TURF_OUT thick, so each one showed all four of its edges with
    /// the dark pitch in the trench between. Jake, 2026-12-15: *these roofs
    /// all look broken.*
    ///
    /// Asked of the laying rather than of the constant, because what
    /// decides it is the course's length against the course's spacing and
    /// either can move. `roofing::worst_gap_up_the_pitch` does the
    /// measuring for both roofs, two copies of it being two copies that
    /// drift.
    #[test]
    fn the_courses_lap_rather_than_leave_a_hole() {
        for one in built(REACHES) {
            let worst = crate::roofing::worst_gap_up_the_pitch(&turfing(&one));

            assert!(
                worst < -1e-3,
                "a roof leaves {:.3} of its pitch open between two courses, \
                 which is a hole the way the water runs",
                worst
            );
        }
    }

    /// Spec 0068: a course lies on the face of its pitch, not inside it.
    ///
    /// **Because the course and the pitch were written in two places.**
    /// The pitch's thickness lived where it was drawn and the courses came
    /// off the pitch's middle line, so every course of turf on every roof was
    /// buried in the slab it was laid on and the roofs read as two smooth
    /// planes. Nothing in either file was wrong on its own.
    #[test]
    fn every_course_stands_proud_of_its_pitch() {
        for one in built(REACHES) {
            let slope = ((one.ridge - one.eaves) / (one.wide * 0.5)).atan();

            for (at, size, lean, _) in turfing(&one) {
                // which pitch it is on, which its own lean says
                let side = if lean < 0.0 { 1.0f32 } else { -1.0 };
                let eaves = vec3(one.at.x + side * one.wide * 0.5, one.at.y + one.eaves, 0.0);
                let normal = vec3(side * slope.sin(), slope.cos(), 0.0);
                let off = (vec3(at.x, at.y, 0.0) - eaves).dot(normal);

                assert!(
                    off - size.y * 0.5 >= PITCH_DEEP * 0.5 - 1e-3,
                    "a course's underside is {:.3} off the pitch's middle and the pitch is {:.3} thick",
                    off - size.y * 0.5,
                    PITCH_DEEP
                );
                assert!(
                    off + size.y * 0.5 >= PITCH_DEEP * 0.5 + TURF_OUT - 1e-3,
                    "a course stands {:.3} proud of the pitch's face",
                    off + size.y * 0.5 - PITCH_DEEP * 0.5
                );
            }
        }
    }

    /// Everything you can walk into up here, which is this place and the
    /// bridge it stands on the end of.
    /// The bridge and the hall, as boxes that can be turned, which is what
    /// a walk wants: spec 0136 stands both of them on the ground.
    fn everything_turned(at: Vec3) -> Vec<blitzkit::collision::Obb> {
        let mut out = crate::bridge::solid_turned(REACHES, crate::bridge::reach(&done()), &done());
        out.extend(stops_you(REACHES, &done(), at));
        out
    }

    /// And the flat reading of the same thing, for the tests that ask
    /// where things are on a floor plan rather than walking them.
    ///
    /// **The flat account and not the bounds of the turned one.** Spec
    /// 0136 carries this hall onto the ground rigidly, anchored at the
    /// bridge's top, so out here a box's own coordinates are a hundred
    /// metres and twenty six up from the middle of the world and nothing
    /// like the numbers the hall is written in. Read as bounds it answers
    /// about where the hall ended up; read flat it answers about what the
    /// hall is, which is what a plan asks.
    fn everything() -> Vec<Aabb> {
        let mut out = crate::bridge::solid_flat(REACHES, crate::bridge::reach(&done()), &done());

        out.extend(solid_flat(REACHES, &done()));
        out
    }

    /// Where a flat spot in the hall stands once the hall is on the
    /// ground, and back again. Spec 0136.
    ///
    /// **Carried and not placed.** `world::placed` maps each point on its
    /// own, which bends what it is handed; this hall is level and stays
    /// level, so it rides the ground from one anchor at the bridge's top.
    /// A walk that placed its start would begin where the floor is not.
    fn carried(flat: Vec3) -> Vec3 {
        // **Through `rides`, which domes before it carries.** Spec 0297.
        // `carries_pose` is the rigid carry alone and was right while
        // this place was a slab; it now lands a flat point where the
        // ground used to be rather than where it is.
        rides(REACHES, blitzkit::mesh::Transform::at(flat)).position
    }

    fn set_down(at: Vec3) -> Vec3 {
        let top = crate::bridge::top(REACHES);
        let (anchor, turn) = crate::world::riding(top);

        // not `super::sets_down`, which answers `None` off the hall's own
        // ground: a walk that leaves it still has to be read back
        undomed(REACHES, top + turn.inverse() * (at - anchor))
    }

    /// A body walked from one flat place in the hall toward another, and
    /// where it finished, also flat.
    ///
    /// The wish is a direction on the hall's own floor, so it is worked
    /// out flat and turned onto the ground the hall is carried onto before
    /// the walk sees it.
    /// **Asked again every frame**, because the ground up here is one
    /// patch carried with you per [`patch_at`] and a list taken once
    /// leaves it where the walk started.
    fn walked(
        from: Vec3,
        to: Vec3,
        seconds: f32,
        solid: impl Fn(Vec3) -> Vec<blitzkit::collision::Obb>,
    ) -> Vec3 {
        set_down(walked_to(from, to, seconds, solid))
    }

    /// The same walk, left where it stands rather than read back into the
    /// plan, for the questions that are about height. `set_down` is the
    /// placing undone and carries its error, which at this height is
    /// metres; what the body is standing on is not a thing to ask of it.
    fn walked_to(
        from: Vec3,
        to: Vec3,
        seconds: f32,
        solid: impl Fn(Vec3) -> Vec<blitzkit::collision::Obb>,
    ) -> Vec3 {
        let (_, turn) = crate::world::riding(crate::bridge::top(REACHES));
        let step = 1.0 / 60.0;
        let mut at = carried(from);
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            let solid = solid(at);
            let solid = &solid[..];
            let here = set_down(at);
            let way = vec3(to.x - here.x, 0.0, to.z - here.z);
            let wish = if way.length_squared() > 1e-4 {
                turn * (way.normalize() * crate::SPEED)
            } else {
                Vec3::ZERO
            };
            let (next, fell) = crate::world::walked(REACHES, at, wish, falling, step, solid, true);

            at = next;
            falling = fell;
        }

        at
    }

    fn done() -> Trail {
        Trail::done()
    }

    /// Spec 0067: nobody on a round walks through a wall.
    ///
    /// **Walked rather than measured**, which is this repo's own rule and
    /// the reason the baths' steps passed four legal rises while being one
    /// solid block. A stop that is clear and a stop after it that is clear
    /// say nothing about the gable between them.
    ///
    /// So this samples the whole of every round, at a step shorter than a
    /// body is wide, and asks the thing that actually stops you: whether a
    /// body that size at that place overlaps anything solid up here.
    #[test]
    fn nobody_walks_through_a_wall() {
        let solid = everything();
        let seats = benches(REACHES);
        let body = vec3(
            crate::RADIUS * 2.0,
            crate::people::TALL,
            crate::RADIUS * 2.0,
        );

        for (n, round) in rounds(REACHES).into_iter().enumerate() {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(i, stop)| {
                    stop.stays
                        + stop.at.distance(round[(i + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();
            let steps = (whole / 0.15).ceil() as usize;

            for step in 0..steps {
                let doing = crate::people::doing(&round, whole * step as f32 / steps as f32);
                let stands =
                    Aabb::from_center_size(doing.at + Vec3::Y * crate::people::TALL * 0.5, body);

                for one in solid.iter() {
                    // the ground they walk on is solid and is meant to be
                    if one.max.y <= doing.at.y + 0.05 {
                        continue;
                    }

                    // **And a bench is not a wall.** Spec 0074. The
                    // colonnade stands 0.19 clear of the bench face, which
                    // `benches` own comment calls a strip narrower than a
                    // body and never anywhere to walk, so a bench can only
                    // be reached by occupying it, which is what sitting on
                    // one is. What these two tests are for is walls.
                    if seats.iter().any(|seat| seat == one) {
                        continue;
                    }

                    assert!(
                        !stands.intersects(one),
                        "round {} is inside {:?} at {:?}",
                        n,
                        one,
                        doing.at
                    );
                }
            }
        }
    }

    /// Spec 0407: and no part of anybody up here is inside anything.
    ///
    /// **Jake, 2026-12-31:** *no part of any figure should ever cross a
    /// surface like that, flat rule. not just this clip. i can see a
    /// future where there's a reason so never say never but as a
    /// baseline surfaces should be physically impenetrable to
    /// figures.* `nobody_walks_through_a_wall` above asks whether the
    /// column a body occupies overlaps a wall, which is the question
    /// walking asks and is blind to everything a body does with its
    /// limbs: it steps over the ground on purpose and over the benches
    /// on purpose, and those are the two surfaces every fault of this
    /// kind has gone through. This asks the other question, of the
    /// skin rather than the column, against every box up here and the
    /// floor included.
    ///
    /// A millimetre of slack, because a sole standing on a floor is a
    /// point in the plane of its top face.
    #[test]
    fn no_part_of_anybody_is_inside_anything() {
        let solid = everything();
        let mut worst = (
            0.0f32,
            0usize,
            "",
            Vec3::ZERO,
            Aabb::new(Vec3::ZERO, Vec3::ZERO),
        );
        let rounds = rounds(REACHES);

        for (n, round) in rounds.iter().enumerate() {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(i, stop)| {
                    stop.stays
                        + stop.at.distance(round[(i + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();
            let steps = (whole / 0.25).ceil() as usize;

            for step in 0..steps {
                let since = whole * step as f32 / steps as f32;
                // the draw's own order: every round worked out
                // together, pushed apart, then stood on the ground
                let mut doings: Vec<crate::people::Doing> = rounds
                    .iter()
                    .enumerate()
                    .map(|(i, one)| crate::people::doing(one, since + i as f32 * 4.3))
                    .collect();
                let mut where_they_are: Vec<Vec3> = doings.iter().map(|doing| doing.at).collect();

                crate::people::apart(&mut where_they_are);
                stand_them_up(REACHES, &done(), &mut where_they_are);

                let doing = &mut doings[n];
                doing.at = where_they_are[n];

                let build = crate::people::built(n);
                let stance = crate::gesture::stance_of(
                    n,
                    doing.walked,
                    doing.stopped,
                    doing.seated,
                    doing.holding,
                );
                let rise = match (doing.walked, doing.seated) {
                    (_, Some(seat)) => crate::people::sat_at(&build, seat, &stance),
                    (Some(walked), _) => {
                        (crate::people::hips(walked) - crate::people::LEG_TALL) * build.tall
                            + stance.rise
                    }
                    _ => stance.rise,
                };
                let facing = doing.facing + stance.turn;
                let side = vec3(facing.cos(), 0.0, facing.sin());
                let ahead = vec3(facing.sin(), 0.0, -facing.cos());

                for (on, what) in crate::people::skin(&build, &stance, doing.walked, rise) {
                    let at = doing.at + side * on.x + Vec3::Y * on.y - ahead * on.z;

                    for one in solid.iter() {
                        if !(at.cmpge(one.min).all() && at.cmple(one.max).all()) {
                            continue;
                        }

                        let into = (one.max - at).min(at - one.min).min_element();

                        if into > worst.0 {
                            worst = (into, n, what, at, *one);
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 < 0.001,
            "round {} has {} {:.4} inside {:?} at {:?}",
            worst.1,
            worst.2,
            worst.0,
            worst.4,
            worst.3
        );
    }

    /// Spec 0056: a hall in the sky over a field with no way up to it is
    /// worse than nothing, so it is there exactly when the bridge is.
    #[test]
    fn nothing_until_the_bridge_is_there() {
        let stood = carried(at(REACHES));

        assert!(solid(REACHES, &Trail::new(), stood).is_empty());
        assert!(!solid(REACHES, &done(), stood).is_empty());
    }

    /// Spec 0056: stepping through is stepping across and not up, and the
    /// two do not share a plane while they are at it.
    ///
    /// **This test asked for the fault.** It said the tops were equal and
    /// that the slabs lapped, which together is a metre by forty-six of
    /// two exposed faces in one plane: Jake saw it stippling from the top
    /// of the bridge. Lapping only works where one face ends up buried.
    #[test]
    fn the_ground_is_flush_with_the_landing() {
        let ours = ground(REACHES);
        let landing = crate::bridge::landing(REACHES, crate::bridge::reach(&done()))[0];
        let under = landing.max.y - ours.max.y;

        assert!(
            under > 1e-4,
            "its ground and the landing are both at {:.3}, so the metre \
             they lap over is two faces in one plane",
            ours.max.y
        );
        assert!(
            under < crate::walk::STEP,
            "its ground is {:.3} under the landing, which is a step and \
             not a lap",
            under
        );
        assert!(
            ours.max.x > landing.min.x + 1e-3,
            "it stops at {:.3} and the landing starts at {:.3}, which is \
             two faces in one plane at the walking surface",
            ours.max.x,
            landing.min.x
        );
    }

    /// Spec 0056: and you can actually get across.
    /// Spec 0060: the hearth stops you rather than carrying you.
    ///
    /// **Walked at and not measured.** The kerb was 0.22 against a step of
    /// 0.25 and every number in that trench was right: it was the right
    /// width, the right length, drawn as a rim with an open middle, and
    /// solid all the way across so that nobody could get into the fire.
    /// What it was not was taller than a stride, so you walked up onto it
    /// and the whole length of the fire was a path. A test of the boxes
    /// would have passed.
    /// Spec 0359: what is burning stands on the coals and nowhere
    /// else.
    ///
    /// **The base and not the box.** The box the engine marches holds
    /// the plume as well, which opens out past the ends of a trench
    /// the way it opens out over the sides of one: that is air and it
    /// is meant to overhang. What has to be on the bed is the burning
    /// footprint, which is the line with a round end of half a width
    /// on each.
    ///
    /// The old cones could not get this wrong, each of the sixty-six
    /// being placed one at a time against the trench. One fire derived
    /// from the bed can, and silently.
    #[test]
    fn the_fire_is_on_the_coals_and_nowhere_else() {
        let bed = coals(REACHES);
        let wide = burns_wide(REACHES);
        let at = burns(REACHES);

        // a thousandth and not a ten thousandth: the hall stands 2600
        // out from the middle of the world, where a float's own step
        // is three ten thousandths
        assert!(
            (at.y - bed.max.y - LOG_THICK * 1.5).abs() < 1e-3,
            "the fire stands at {:.3} and the top of the wood is at {:.3}",
            at.y,
            bed.max.y + LOG_THICK * 1.5
        );

        // **And covers it, which is the half that bites the other
        // way.** A footprint short of the bed leaves bare coals at
        // the end of the trench nearest the door, which is the end
        // you stand at.
        assert!(
            (burns_long(REACHES) + wide) >= bed.size().x - 1e-3,
            "the fire burns {:.3} of a bed {:.3} long",
            burns_long(REACHES) + wide,
            bed.size().x
        );

        for (name, over, room) in [
            (
                "along the trench",
                (burns_long(REACHES) + wide) * 0.5,
                bed.size().x * 0.5,
            ),
            ("across it", wide * 0.5, bed.size().z * 0.5),
        ] {
            assert!(
                over <= room + 1e-4,
                "the fire burns {:.3} {} and the coals reach {:.3}",
                over,
                name,
                room
            );
        }
    }

    /// Spec 0359: everything a ring of stones holds is inside the
    /// stones.
    ///
    /// **Asked of both rings and not only the yard's**, because the
    /// lane's is the same four functions at a different width and the
    /// whole point of writing them once is that one test covers both.
    #[test]
    fn a_ring_holds_everything_that_burns_in_it() {
        for (what, middle, wide) in [
            ("the yard", ring(REACHES), RING_WIDE),
            (
                "the lane",
                crate::village::ring(REACHES),
                crate::village::RING_WIDE,
            ),
        ] {
            // the inside of the stones, which stand on the ring's own
            // circle and are a stone's half-width thick either side
            let inside = wide * 0.5 * 0.94 - 0.21;
            let bed = ring_coals(middle, wide);

            assert!(
                bed.size().x * 0.5 <= inside,
                "{}: a bed {:.2} across is wider than the {:.2} inside its stones",
                what,
                bed.size().x,
                inside * 2.0
            );

            for (n, (at, size, _)) in ring_cinders(middle, wide).into_iter().enumerate() {
                let out = ((at.x - middle.x).powi(2) + (at.z - middle.z).powi(2)).sqrt();

                assert!(
                    out + size * 0.5 <= bed.size().x * 0.5 + 1e-3,
                    "{}: cinder {} reaches {:.2} and the bed stops at {:.2}",
                    what,
                    n,
                    out + size * 0.5,
                    bed.size().x * 0.5
                );
                assert!(
                    at.y >= bed.max.y - 1e-3,
                    "{}: cinder {} is sunk into the bed at {:.3}",
                    what,
                    n,
                    at.y - bed.max.y
                );
            }

            for (n, (at, long, turn, _)) in
                ring_wood(middle, wide, LOG_THICK).into_iter().enumerate()
            {
                // the two ends of it, laid along the turn
                for end in [-0.5f32, 0.5] {
                    let tip = vec3(
                        at.x + turn.cos() * long * end,
                        at.y,
                        at.z - turn.sin() * long * end,
                    );
                    let out = ((tip.x - middle.x).powi(2) + (tip.z - middle.z).powi(2)).sqrt();

                    assert!(
                        out + LOG_THICK * 0.5 <= inside,
                        "{}: billet {} reaches {:.2} and the stones are at {:.2}",
                        what,
                        n,
                        out + LOG_THICK * 0.5,
                        inside
                    );
                }

                assert!(
                    at.y - LOG_THICK * 0.5 >= bed.max.y - 1e-3,
                    "{}: billet {} is sunk into the bed",
                    what,
                    n
                );
            }
        }
    }

    /// Spec 0359: each ring's fire is the size of the job it is for.
    ///
    /// **The lane's is held under its pot and the yard's is held to a
    /// standing chest.** One number does not serve both: at the yard's
    /// power the lane's fire swallowed the pot that hangs over it, and
    /// at the lane's the yard would have a candle in a two metre ring
    /// of stones.
    #[test]
    fn a_ring_fire_is_the_size_of_its_job() {
        let (yard, across) = ring_burns(ring(REACHES), RING_WIDE, LOG_THICK);
        let tall = blitzkit::renderer::flame::tall_of(across, 0.0, RING_KILOWATTS);
        let stands = yard.y - ring(REACHES).y + tall;

        assert!(
            (1.0..1.6).contains(&stands),
            "the yard's fire tops out at {:.2} over the ground, and a chest is 1.3",
            stands
        );

        let lane = crate::village::ring(REACHES);
        let (foot, across) = ring_burns(lane, crate::village::RING_WIDE, LOG_THICK);
        let tall = blitzkit::renderer::flame::tall_of(across, 0.0, crate::village::RING_KILOWATTS);
        let under = lane.y + crate::village::POT_UP - crate::village::POT_WIDE * 0.5;

        assert!(
            foot.y + tall <= under,
            "the lane's fire tops out at {:.2} and the pot's underside is at {:.2}",
            foot.y + tall,
            under
        );
        // and it reaches the pot, or the tripod is over nothing
        assert!(
            foot.y + tall >= under - 0.4,
            "the lane's fire stops {:.2} short of the pot",
            under - foot.y - tall
        );
    }

    /// Spec 0060: two can pass in the aisle, either side of the fire.
    ///
    /// **Because one could, and that was not enough.** Jake, walking
    /// it: *the hall feels too narrow which makes it hard to walk
    /// around.* Nothing was in his way. The aisle between the posts
    /// and the hearth's widest course was one metre forty-five, which
    /// a body 0.9 across gets down and cannot get down beside anybody
    /// else, with a post every three metres to squeeze past. A room
    /// you walk through in single file reads as a corridor whatever
    /// its length.
    ///
    /// Measured at the posts, which are the pinch: anywhere else the
    /// aisle is the post's own thickness wider.
    #[test]
    fn two_can_pass_in_the_aisle() {
        // two bodies across and a hand's breadth, which is what a
        // hall is for and a corridor is not
        let wants = crate::RADIUS * 4.0 + 0.2;
        let one = hall(REACHES);
        let widest = hearth(REACHES)
            .iter()
            .map(|course| course.max.z - one.at.z)
            .fold(0.0f32, f32::max);

        for post in posts(REACHES) {
            // the ties span the aisle overhead and are not in it
            if post.max.z - post.min.z > POST_THICK * 2.0 {
                continue;
            }

            let aside = (post.min.z - one.at.z)
                .abs()
                .min((post.max.z - one.at.z).abs());

            assert!(
                aside - widest >= wants,
                "the aisle is {:.2} between a post {:.2} off the middle and a                  hearth {:.2} across it, and two bodies and a gap is {:.2}",
                aside - widest,
                aside,
                widest,
                wants
            );
        }
    }

    /// Spec 0359: nothing in the trench is turned on a lathe.
    ///
    /// **Because twice it was, and twice Jake said so.** The logs were
    /// `cellar::peg_mesh` and read as dowelling; the cinders were the
    /// same peg squashed flat and read as coins. A turn sweeps a
    /// profile round an axis, so whatever the profile says, every
    /// section of what comes out is a circle. These two are surfaces
    /// whose radius reads the way round as well as the way along, so
    /// a section of one is not.
    ///
    /// Measured round the middle of each: the widest way out from the
    /// middle of that ring against the narrowest. A turn gives one.
    #[test]
    fn nothing_in_the_trench_is_turned() {
        let round_the_middle = |mesh: &blitzkit::mesh::MeshData, band: f32| {
            let ring: Vec<(f32, f32)> = mesh
                .vertices
                .iter()
                .filter(|one| one.position[1].abs() < band)
                .map(|one| (one.position[0], one.position[2]))
                .collect();

            assert!(ring.len() > 8, "a ring of {} is not a ring", ring.len());

            // from the middle of the ring and not from the axis: a log
            // is bowed, so a whole ring of it sits off to one side and
            // that offset is not a shape
            let many = ring.len() as f32;
            let mid = (
                ring.iter().map(|one| one.0).sum::<f32>() / many,
                ring.iter().map(|one| one.1).sum::<f32>() / many,
            );
            let out: Vec<f32> = ring
                .iter()
                .map(|one| ((one.0 - mid.0).powi(2) + (one.1 - mid.1).powi(2)).sqrt())
                .collect();

            out.iter().copied().fold(0.0f32, f32::max)
                / out.iter().copied().fold(f32::MAX, f32::min)
        };

        for seed in 0..3 {
            let how = round_the_middle(&log_mesh(seed), 0.04);

            assert!(
                how > 1.2,
                "log {} is {:.3} times as wide one way round as the other, which is a dowel",
                seed,
                how
            );
        }

        // a wider band for a cinder: it is five rings tall and the
        // nearest two to its waist sit a sixth of the way either side
        for seed in 0..2 {
            let how = round_the_middle(&cinder_mesh(seed), 0.22);

            assert!(
                how > 1.2,
                "cinder {} is {:.3} times as wide one way round as the other, which is a coin",
                seed,
                how
            );
        }
    }

    /// Spec 0359: every log lies in the trench, on the coals and
    /// inside the stones round them.
    ///
    /// **The turn is what makes this worth asking.** A log laid along
    /// the trench fits it with room to spare; one thrown half a radian
    /// off square reaches `long * sin(turn)` across as well, which at
    /// the longest and the most turned is more than the bed is wide.
    #[test]
    fn the_wood_lies_in_the_trench() {
        // the bed and not the trench: the coals are what the stones
        // round the rim leave, so a log on the bed is inside them
        let bed = coals(REACHES);
        let laid = wood(REACHES);

        assert!(
            laid.len() >= 10,
            "fifteen metres of trench has {} logs in it",
            laid.len()
        );

        for (at, long, turn, _) in laid {
            let out = long * 0.5 * turn.sin().abs() + LOG_THICK * 0.5;
            let end = long * 0.5 * turn.cos().abs() + LOG_THICK * 0.5;

            assert!(
                at.z - out >= bed.min.z - 1e-3 && at.z + out <= bed.max.z + 1e-3,
                "a log reaches {:.3} to {:.3} across a bed of {:.3} to {:.3}",
                at.z - out,
                at.z + out,
                bed.min.z,
                bed.max.z
            );
            assert!(
                at.x - end >= bed.min.x - 1e-3 && at.x + end <= bed.max.x + 1e-3,
                "a log reaches {:.3} to {:.3} along a bed of {:.3} to {:.3}",
                at.x - end,
                at.x + end,
                bed.min.x,
                bed.max.x
            );
            assert!(
                at.y - LOG_THICK * 0.5 >= bed.max.y - 1e-3,
                "a log at {:.3} is sunk into coals whose top is {:.3}",
                at.y,
                bed.max.y
            );
            assert!(
                at.y + LOG_THICK * 0.5 <= burns(REACHES).y + 1e-3,
                "a log tops out at {:.3} and the fire stands on the wood at {:.3}",
                at.y + LOG_THICK * 0.5,
                burns(REACHES).y
            );
        }
    }

    /// Spec 0359: the fire stands high enough to be seen down the hall
    /// and low enough to be under the ties.
    ///
    /// **Because the power is the only number picked by eye here.** The
    /// height is Heskestad's off the bed and the power, so this is what
    /// holds the one choice: at 330 kW it stands a metre, and the ties
    /// cross at `TIE_UP`.
    #[test]
    fn the_trench_stands_a_metre() {
        let tall =
            blitzkit::renderer::flame::tall_of(burns_wide(REACHES), burns_long(REACHES), KILOWATTS);

        assert!(
            (tall - 1.0).abs() < 0.1,
            "the trench stands {:.2} and a metre was the point of 330 kW",
            tall
        );
        assert!(
            tall * 1.35 < TIE_UP,
            "a fire marched to {:.2} reaches the ties at {:.2}",
            tall * 1.35,
            TIE_UP
        );
    }

    #[test]
    fn you_cannot_walk_up_onto_the_fire() {
        let trench = fire(REACHES);
        // both gates, and by a margin a float cannot close: a kerb written
        // against one of them came out level with the other, and whether it
        // stopped you turned on the fourth decimal of the carry
        // **The first riser up from the floor and not the kerb.** The
        // kerb was the whole of it while the trench lay in the boards;
        // with courses under it, what a body meets is the lowest of
        // them, and the kerb above is a lip on a thing already out of
        // reach.
        let riser = HEARTH_COURSES[0].0;

        for (gate, how) in [
            (crate::walk::rides(crate::RADIUS), "rides over"),
            (crate::walk::STEP, "steps up"),
        ] {
            assert!(
                riser > gate + 0.01,
                "the first course up off the floor is {} against a body that {} {}",
                riser,
                how,
                gate
            );
        }

        // from beside it, straight at it, from three places down its own
        // length. Off the trench and not off the hall's middle, which is
        // not the same point: the fire sits where `hall` puts it.
        //
        // **And off the floor rather than off the trench's own foot**,
        // which stopped being the same thing when the hearth got courses
        // under it: dropped at the rim's foot the body starts up on the
        // masonry, and a walk that begins on the hearth says nothing
        // about getting onto it.
        let floor = hall(REACHES).at.y + FLOOR_UP;
        let outer = hearth(REACHES).first().copied().unwrap_or(trench);

        for along in [0.2, 0.5, 0.8] {
            let x = trench.min.x + along * (trench.max.x - trench.min.x);
            let start = vec3(x, floor + 0.4, outer.min.z - 1.6);
            let want = vec3(x, floor, outer.max.z + 1.6);
            let ended = walked(start, want, 6.0, everything_turned);

            assert!(
                ended.z < outer.min.z,
                "walked to {:?}, which is in or past the fire",
                ended
            );
            assert!(
                ended.y < trench.min.y,
                "ended {:.2} up, which is standing on the hearth",
                ended.y
            );
        }
    }

    /// Spec 0305: the glory's fill stands under the ball, not over it.
    ///
    /// **Because the one thing it must not be is on the steading's own
    /// side.** The sun is already there, and a second light beside it
    /// would read as a second sun on the roofs while the face the field
    /// sees stayed exactly as grey as it was. The sign is the whole of
    /// the risk here and a picture of a twenty-pixel dot cannot show it.
    #[test]
    fn the_glory_lights_it_from_underneath() {
        let core = carried_core(REACHES);
        let under = lit_from(REACHES);
        let up = crate::world::up_at(core);
        let down = (under - core).normalize();

        assert!(
            down.dot(up) < -0.99,
            "the fill stands {:?} off the ball's middle, where up is {:?}",
            down,
            up
        );

        let out = (under - core).length();

        assert!(
            out > BALL + 1.0,
            "the fill stands {:.1} from the middle of a ball {:.1} across, \
             so it is inside it",
            out,
            BALL
        );
        assert!(
            out < BALL + crate::glory::PILES,
            "the fill stands {:.1} out and the cloud it stands for reaches \
             {:.1}, so it is outside its own glory",
            out,
            BALL + crate::glory::PILES
        );
    }

    /// Spec 0298: the ground up here is the ball, so there is nowhere to
    /// walk off.
    ///
    /// **Jake, 2026-12-16: *i walked past a building and fell off the
    /// planet.*** What held you up was `ground`, one slab 33 by 46, while
    /// what was drawn was the whole ball: past the slab's edge there was
    /// ground to see and none to stand on. `patch_at` is the piece of the
    /// ball under your own feet, so the edge is gone.
    ///
    /// The control is the distance: a walk that stops short of where the
    /// slab ended never asked the question.
    #[test]
    fn you_cannot_walk_off_the_edge_of_the_world() {
        let middle = at(REACHES);
        let slab = ground(REACHES);
        let start = vec3(middle.x - 2.0, middle.y + 0.4, middle.z - 8.0);
        let want = vec3(middle.x - 60.0, middle.y, middle.z - 8.0);
        let ended = walked(start, want, 30.0, everything_turned);

        assert!(
            ended.x < slab.min.x - 8.0,
            "the walk only got to {:.2} and the ground used to end at \
             {:.2}, so this never left it",
            ended.x,
            slab.min.x,
        );
        assert!(
            (ended.y - middle.y).abs() < 0.6,
            "it walked out to {:.2} and ended {:.2} up, where the ball is \
             at {:.2}",
            ended.x,
            ended.y,
            middle.y,
        );
    }

    #[test]
    fn walked_from_the_landing_into_valhalla() {
        let landing = crate::bridge::landing(REACHES, crate::bridge::reach(&done()))[0];
        let middle = at(REACHES);
        let start = vec3(landing.max.x - 1.5, landing.max.y + 0.4, middle.z);
        // in along the lane, which is east of the hall
        let want = vec3(middle.x + 9.0, middle.y, middle.z);
        let ended = walked(start, want, 14.0, everything_turned);

        assert!(
            ended.x < landing.min.x - 1.0,
            "it got to {:.2} and the landing ends at {:.2}, so it never \
             crossed",
            ended.x,
            landing.min.x
        );
        assert!(
            (ended.y - middle.y).abs() < 0.6,
            "it ended {:.2} up and the ground is at {:.2}",
            ended.y,
            middle.y
        );
    }

    /// Spec 0060: everything built inside the hall is inside the hall.
    ///
    /// **Written because the names lie.** `Built::wide` is the hall's
    /// twenty-four and `Built::long` is its nine, which is the wrong way
    /// round from what they say, and the first build of this room was
    /// written to the names: a sixteen metre fire through both walls and
    /// benches across the door. Nothing failed. It drew, it was solid,
    /// and it was a hall with its furniture outside it.
    #[test]
    fn everything_inside_is_inside() {
        let air = inside(REACHES);
        let mut every = vec![fire(REACHES), floor(REACHES), high_seat(REACHES)];

        every.extend(posts(REACHES));
        every.extend(ties(REACHES));
        every.extend(benches(REACHES));

        for one in every {
            assert!(
                one.min.x >= air.min.x - 1e-3 && one.max.x <= air.max.x + 1e-3,
                "something runs from {:.2} to {:.2} across a hall that is \
                 {:.2} to {:.2}",
                one.min.x,
                one.max.x,
                air.min.x,
                air.max.x
            );
            assert!(
                one.min.z >= air.min.z - 1e-3 && one.max.z <= air.max.z + 1e-3,
                "something runs from {:.2} to {:.2} along a hall that is \
                 {:.2} to {:.2}",
                one.min.z,
                one.max.z,
                air.min.z,
                air.max.z
            );
        }

        for at in fires(REACHES) {
            assert!(
                air.contains_point(at),
                "a light of the fire is at {:?}, which is not in the hall",
                at
            );
        }
    }

    /// Spec 0060: nothing drawn inside the hall shares a plane with
    /// anything else drawn inside it.
    ///
    /// **Eight times in this building, and the first room anybody could
    /// stand in the middle of.** The floor is laid on the yard, the
    /// coals sit in a stone rim, the benches stand against the walls and
    /// the rafters hang under the pitches: four chances to put two
    /// exposed faces at one height, and the stipple only shows up from
    /// inside.
    #[test]
    fn nothing_inside_is_in_one_plane_with_anything() {
        use blitzkit::renderer::coplanar::Fights;

        let looking = blitzkit::renderer::depth::Depth::of(&blitzkit::camera::Camera::default());
        let air = inside(REACHES);
        let mut drawn = vec![floor(REACHES), coals(REACHES), ground(REACHES)];

        drawn.extend(hall_walls(REACHES));
        drawn.extend(fire_rails(REACHES));
        drawn.extend(posts(REACHES));
        drawn.extend(ties(REACHES));
        drawn.extend(benches(REACHES));
        drawn.push(high_seat(REACHES));

        // a little outside the clear air, because a fight against the
        // wall's own inner face has its patch in the wall
        let room = Aabb::new(air.min - Vec3::splat(0.6), air.max + Vec3::splat(0.6));

        for fight in Fights::of(drawn, 0, 0, &looking).fights.iter() {
            let at = fight.patch.center();

            assert!(
                !room.contains_point(at),
                "two drawn faces share a plane at {:?}, over {:.2} by {:.2}",
                at,
                fight.patch.size().x.max(fight.patch.size().y),
                fight.patch.size().z.max(fight.patch.size().y)
            );
        }
    }

    /// Spec 0060: you can get in through the door, and out again.
    /// Spec 0302: and nothing grows up through a floor.
    ///
    /// The field's own scatter rule, which it learned from flowers coming
    /// up through a cart's bed: a scatter puts things on everything it
    /// was not told about. The hall is hollow and its door is open, so a
    /// tuft inside it is one you can see from the yard.
    #[test]
    fn nothing_grows_through_a_floor() {
        let reaches = crate::room::Room::of(crate::games()).reaches;
        let pile = pile(reaches);
        let tufts = tufts(reaches);

        assert!(tufts.len() > 100, "the yard has {} tufts", tufts.len());

        for (at, _, _) in tufts.iter() {
            for one in built(reaches) {
                let walls = one.walls();

                assert!(
                    at.x <= walls.min.x
                        || at.x >= walls.max.x
                        || at.z <= walls.min.z
                        || at.z >= walls.max.z,
                    "a tuft at {:?} stands inside a building",
                    at
                );
            }

            assert!(
                at.x <= pile.min.x
                    || at.x >= pile.max.x
                    || at.z <= pile.min.z
                    || at.z >= pile.max.z,
                "a tuft at {:?} stands in the woodpile",
                at
            );
        }
    }

    #[test]
    fn the_hall_is_a_way_in_and_a_way_out() {
        let one = hall(REACHES);
        let (door, _, _) = doorway(REACHES);
        let outside = vec3(door.x + 3.0, door.y + 0.4, door.z);
        let in_to = vec3(one.at.x + 6.0, one.at.y, door.z);
        // **Carried and not placed.** The hall and the landing it opens
        // onto both ride the ground from one anchor at the bridge's top,
        // so `walked` here is the hall's own, which carries. The bridge's
        // places each point on its own: fifteen hundred metres up that
        // stretches an arc by half again, and a door fifteen metres west
        // of the anchor was handed to the walk twenty two metres west.
        // The body began inside the hall's floor slab and stood there for
        // ten seconds. It read as a wall two metres short of the door.
        let got = walked(outside, in_to, 10.0, everything_turned);

        assert!(
            got.x < door.x - 0.6,
            "it got to {:.2} and the door is at {:.2}, so it never went in",
            got.x,
            door.x
        );

        let back = walked(
            vec3(got.x, got.y + 0.3, got.z),
            vec3(door.x + 4.0, door.y, door.z),
            10.0,
            everything_turned,
        );

        assert!(
            back.x > door.x + 0.6,
            "it got back to {:.2} and the door is at {:.2}, so it is shut in",
            back.x,
            door.x
        );
    }

    /// Spec 0136: a pose indoors is carried by the hall's own frame.
    ///
    /// **Because the error is in the lever and not in the height.** The
    /// landing's frame and the hall's are anchored twelve metres apart
    /// on a ball eighty across, so a pose written at the floor line
    /// stands the bed over the boards where it is anchored and metres
    /// over them at the far end of the room. Both ends are asked here:
    /// one is the bedding, which a constant would catch, and the other
    /// is the turn, which only a lever shows.
    #[test]
    fn the_halls_pose_is_in_the_halls_own_frame() {
        let one = hall(REACHES);
        let (door, _, _) = doorway(REACHES);
        let floor = one.at.y + FLOOR_UP;

        for (which, flat, over) in [
            ("near the door", vec3(door.x - 2.0, floor, door.z), 0.0),
            (
                "down the aisle",
                vec3(one.at.x - one.wide * 0.4, floor + 1.69, door.z),
                1.69,
            ),
        ] {
            let placed = carries_pose(REACHES, flat).expect("a pose up here");
            let boards = rides_built(
                REACHES,
                &one,
                blitzkit::mesh::Transform::at(vec3(flat.x, floor, flat.z)),
            );
            let stands = (placed - boards.position).dot(boards.rotation * Vec3::Y);

            assert!(
                (stands - over).abs() < 0.01,
                "{}, a pose written {:.2} over the floor line stands {:.3} over the boards",
                which,
                over,
                stands,
            );
        }
    }

    /// Spec 0298: and the way in is a step you can take.
    ///
    /// **Arithmetic and not a walk, because a walk is one approach.**
    /// `the_hall_is_a_way_in_and_a_way_out` walks straight at the door
    /// from three metres out and got in over a rise of 0.509 against a
    /// `walk::STEP` of 0.42, by the margin a run-up buys. Jake came down
    /// off the bridge and shuffled in front of the same door for sixteen
    /// seconds: *getting in is hard now.* The rise itself is the thing to
    /// hold, and it is the same number at every radius.
    #[test]
    fn the_way_in_is_a_step_you_can_take() {
        let one = hall(REACHES);
        let (door, _, _) = doorway(REACHES);
        let core = carried_core(REACHES);
        let over = |p: Vec3| (p - core).length() - BALL;
        let boards = rides_built(
            REACHES,
            &one,
            blitzkit::mesh::Transform::at(vec3(door.x, one.at.y + FLOOR_UP, door.z)),
        )
        .position;
        let rise = over(boards);

        // a tenth of the step in hand, since a body arrives at the door
        // with whatever the bridge left of its climbing and not with a
        // clean budget
        assert!(
            rise > 0.0 && rise < crate::walk::STEP * 0.9,
            "the boards at the door stand {:.3} over the ball, and `walk::STEP` is {:.2}",
            rise,
            crate::walk::STEP
        );
    }

    /// Spec 0298: and what holds you up in there is the hall's own floor,
    /// not the ball it stands on.
    ///
    /// **Because the two cross.** The floor rides from the hall's one
    /// point and the ball curves away under it, so bedded by `set_into`
    /// the ball stands 0.45 over the boards at the hall's middle and 0.43
    /// under them at its gables. Held up by the ball indoors, the floor
    /// in the middle of the room is a thing you walk over rather than on,
    /// and the furniture standing on it is a hand's breadth under your
    /// feet. Jake, 2026-12-16: *fixtures in the building still seem to
    /// float.*
    #[test]
    fn the_halls_boards_are_what_holds_you_up() {
        let one = hall(REACHES);
        let (door, _, _) = doorway(REACHES);
        let start = vec3(door.x - 1.2, door.y + 0.4, door.z);
        // bedded, the way the floor itself is laid
        let laid = rides_built(
            REACHES,
            &one,
            blitzkit::mesh::Transform::at(vec3(one.at.x, one.at.y + FLOOR_UP, one.at.z)),
        );
        let boards = laid.position;
        let up = laid.rotation * Vec3::Y;
        let mut asked = 0;

        // either side of the fire, which runs down the middle and is
        // what `the_hall_is_hollow` walks round too
        for (along, side) in [(-9.0f32, -2.6f32), (-4.0, 2.6), (0.0, -2.6), (4.0, 2.6)] {
            let got = walked_to(
                start,
                vec3(one.at.x + along, one.at.y, door.z + side),
                14.0,
                everything_turned,
            );

            // only where it got well inside, since this is a question
            // about height and not about getting there
            if set_down(got).x > door.x - 5.0 {
                continue;
            }

            asked += 1;

            assert!(
                (got - boards).dot(up).abs() < 0.12,
                "asked {:+.0} along the hall it stands {:+.3} over the boards, \
                 which is the ball holding it up and not them",
                along,
                (got - boards).dot(up)
            );
        }

        assert!(asked >= 3, "only {} of the spots were walked into", asked);
    }

    /// Spec 0060: and the hall is hollow rather than a box with a hole in
    /// the front of it.
    #[test]
    fn the_hall_is_hollow() {
        let air = inside(REACHES);
        let (door, _, _) = doorway(REACHES);
        let start = vec3(door.x - 1.2, door.y + 0.4, door.z);

        for side in [-1.0f32, 1.0] {
            let want = vec3(air.min.x + 2.0, door.y, door.z + side * 2.6);
            let got = walked(start, want, 14.0, everything_turned);

            assert!(
                got.x < air.max.x - 8.0,
                "from the door it got to {:.2} going to {:?}, and the hall \
                 runs back to {:.2}",
                got.x,
                want,
                air.min.x
            );
        }
    }

    /// Spec 0060: and nothing stands in the doorway.
    ///
    /// **Everything the hall stands up, and not a list of two.** This
    /// asked the posts and the seats and stopped, and the ties went
    /// straight over the opening with their undersides in the lintel's
    /// own plane, a beam across the top of the door a metre and a fifth
    /// inside it. Jake, 2026-12-15: *there's something in the way of this
    /// door.* The question the name asks is about the way in and not
    /// about posts, so it asks it of all of them.
    /// Spec 0299: Glasir stands in the yard and in nothing that is in it.
    ///
    /// **A bole and not a point.** Its foot is four and a half metres
    /// through, which is wider than the gap between two of the
    /// outbuildings: asked as a position this would pass standing inside
    /// a wall. The lane is in the list because a tree you cannot walk
    /// past is a gate, and the way in is the one thing up here that has
    /// to stay clear.
    #[test]
    fn glasir_stands_in_the_yard_and_clear_of_what_is_already_in_it() {
        let reaches = REACHES;
        let tree = glasir(reaches);
        let bole = crate::garden::trunk_box(&tree);
        let yard = ground(reaches);

        assert!(
            bole.min.x > yard.min.x
                && bole.max.x < yard.max.x
                && bole.min.z > yard.min.z
                && bole.max.z < yard.max.z,
            "{}",
            format_args!("the bole {bole:?} is not inside the yard {yard:?}")
        );

        let mut in_the_way: Vec<String> = Vec::new();
        let flat = |box_: &Aabb| {
            bole.min.x < box_.max.x
                && bole.max.x > box_.min.x
                && bole.min.z < box_.max.z
                && bole.max.z > box_.min.z
        };

        for one in built(reaches) {
            if flat(&one.walls()) {
                in_the_way.push(format!("a building at {:?}", one.at));
            }
        }

        for (what, box_) in [
            (
                "the fire",
                Aabb::from_center_size(ring(reaches), vec3(RING_WIDE, 1.0, RING_WIDE)),
            ),
            ("the woodpile", pile(reaches)),
            (
                "the way in",
                // **As wide as the road and not as wide as the
                // landing.** Those two were both ten until spec 0428
                // grew the landing to twenty-two so a waystation could
                // stand on it, and a way in twenty-two across takes in
                // ground nobody walks over: Glasir stood in it at once.
                // A way is as wide as the road that makes it, which is
                // `bridge::WIDE`, and a landing is wide for what stands
                // on it. Two questions that happened to have one answer.
                Aabb::from_center_size(
                    vec3(yard.max.x, yard.max.y, at(reaches).z),
                    vec3(DEEP * 2.0, 1.0, crate::bridge::WIDE * 2.0),
                ),
            ),
        ] {
            if flat(&box_) {
                in_the_way.push(what.to_string());
            }
        }

        assert!(
            in_the_way.is_empty(),
            "{}",
            format_args!("Glasir's bole stands in {in_the_way:?}")
        );
    }

    /// Spec 0299: and its crown passes over the roofs it reaches across.
    ///
    /// **Because a crown is wider than the yard has free.** Fourteen
    /// metres of it over a yard thirty-two deep reaches the store to the
    /// north whatever is done about where the trunk goes, so what has to
    /// be true is that the lowest leaves are over the ridge rather than
    /// through it. The control is the crown's own bottom: dropped to the
    /// eaves it fails on that store.
    #[test]
    fn the_crown_of_glasir_passes_over_what_it_reaches_across() {
        let reaches = REACHES;
        let tree = glasir(reaches);
        let lowest = crate::garden::masses(&tree)
            .iter()
            .map(|(middle, across)| middle.y - across * 0.5)
            .fold(f32::INFINITY, f32::min);
        let reach = crate::garden::masses(&tree)
            .iter()
            .map(|(middle, across)| {
                (
                    middle.x - across * 0.5,
                    middle.x + across * 0.5,
                    middle.z - across * 0.5,
                    middle.z + across * 0.5,
                )
            })
            .collect::<Vec<_>>();

        for one in built(reaches) {
            let walls = one.walls();
            let over = reach.iter().any(|(min_x, max_x, min_z, max_z)| {
                *min_x < walls.max.x
                    && *max_x > walls.min.x
                    && *min_z < walls.max.z
                    && *max_z > walls.min.z
            });

            if over {
                let ridge = one.at.y + one.ridge;

                assert!(
                    lowest > ridge,
                    "{}",
                    format_args!(
                        "the crown hangs to {lowest:.2} over a roof whose ridge is {ridge:.2}"
                    )
                );
            }
        }
    }

    /// Spec 0298: this ball holds you up over its own ground and nowhere
    /// else.
    ///
    /// **Because height on its own claims the bridge.** A point sixty
    /// metres out along the deck is twenty-two metres over a ball this
    /// small, which is well inside [`HOLDS_UP_TO`], and taking this
    /// ball's up out there tipped the player's head forty degrees while
    /// they stood on rigid stone.
    #[test]
    fn this_ball_holds_you_up_over_its_own_ground_and_not_out_over_the_bridge() {
        let crown = crown(REACHES);
        // **Carried and not bent.** This place rides rigidly on the
        // bridge's top and `world::placed` bends a flat point onto the big
        // world instead: at six hundred metres the two answers were a few
        // metres apart and this read as the deck, and at twenty-six
        // hundred the bending stretches the sixty metres to a hundred and
        // nine and the point is off the ball altogether.
        let out = crate::bridge::rides_on_top(
            REACHES,
            blitzkit::mesh::Transform::at(crown + Vec3::X * 60.0),
        )
        .position;

        // the control, and the whole reason the footprint is asked at
        // all: out here the height test on its own says yes.
        let over = (out - carried_core(REACHES)).length() - BALL;
        assert!(
            over > -GROUND_DEEP * 2.0 && over < HOLDS_UP_TO,
            "{:.2} over the ball, so height alone already refuses this point \
             and the test is asking nothing",
            over,
        );

        assert!(
            up_at(REACHES, out).is_none(),
            "the ball claims a point sixty metres out along the deck",
        );
        assert!(
            up_at(REACHES, carried(crown - Vec3::X * 6.0)).is_some(),
            "the ball does not claim its own ground six metres in",
        );
    }

    /// Spec 0298: a rigid building straddles its ground rather than
    /// perching on the one point it touches.
    ///
    /// **Written because the bed was doing nothing and nothing said so.**
    /// `sits` handed [`rides_from`] an anchor dropped by [`set_into`],
    /// which measures the piece from that same anchor and leans the
    /// offset, so the drop came straight back. The hall touched at its
    /// middle and flew 0.90 at both ends, twice what it was meant to, and
    /// what it looked like from the yard was a building with daylight
    /// under it.
    ///
    /// The control is the middle: perched, it reads nought there, and
    /// nought is what this refuses.
    ///
    /// **And it does not straddle evenly**, per [`set_into`]: the bed is
    /// two thirds of the fly, because the ends are where the door is and
    /// half left a rise of 0.509 into the hall. So what the end stands
    /// proud is the third that is left, and the fly is worked out here
    /// from the span rather than read back off the bed, or this says
    /// nothing about how deep the bed is.
    #[test]
    fn a_building_straddles_its_ground() {
        for one in built(REACHES) {
            let span = one.wide.max(one.long);
            let fly = span * span * 0.25 / (2.0 * BALL);
            let bed = set_into(span);
            let out = if one.wide > one.long {
                Vec3::X * one.wide * 0.5
            } else {
                Vec3::Z * one.long * 0.5
            };

            for (which, at, want) in [("middle", one.at, -bed), ("end", one.at + out, fly - bed)] {
                let rigid = rides_built(REACHES, &one, blitzkit::mesh::Transform::at(at)).position;
                let ball = rides(REACHES, blitzkit::mesh::Transform::at(at)).position;
                let core = carried_core(REACHES);
                let over = (rigid - core).length() - (ball - core).length();

                assert!(
                    (over - want).abs() < 0.01,
                    "the {:.0} by {:.0} is {:.3} over its ground at its {}, \
                     where a thing bedded by {:.3} of a fly of {:.3} would be {:.3}",
                    one.wide,
                    one.long,
                    over,
                    which,
                    bed,
                    fly,
                    want,
                );
            }
        }
    }

    #[test]
    fn nothing_stands_in_the_doorway() {
        let (door, wide, high) = doorway(REACHES);
        let way = Aabb::from_center_size(
            vec3(door.x - 1.5, door.y + high * 0.5, door.z),
            vec3(3.0, high, wide),
        );
        let seats: Vec<_> = benches(REACHES)
            .into_iter()
            .chain([high_seat(REACHES)])
            .collect();

        for (what, standing) in [
            ("a post", posts(REACHES)),
            ("something to sit on", seats),
            ("a tie", ties(REACHES)),
        ] {
            for one in standing {
                assert!(
                    !one.intersects(&way),
                    "{} at {:?} stands in the way in",
                    what,
                    one.center()
                );
            }
        }
    }

    /// Spec 0060: and the ties stay under the roof they tie.
    ///
    /// The other half of what squeezes `TIE_UP`. Raising it off the
    /// doorway walks it toward the eaves, where the wall stops, and a
    /// beam's top in that plane is the oldest fault this building has.
    #[test]
    fn no_tie_runs_out_through_the_eaves() {
        let one = hall(REACHES);
        let eaves = one.at.y + one.eaves;

        for tie in ties(REACHES) {
            assert!(
                tie.max.y < eaves - 0.05,
                "a tie tops out at {:.3} and the wall stops at {:.3}",
                tie.max.y,
                eaves
            );
        }
    }

    /// Spec 0060: the fire is the only light in there.
    #[test]
    fn the_fire_is_the_only_light_in_here() {
        let air = inside(REACHES);
        let kerb = fire(REACHES);

        for (_, at) in lamps(REACHES) {
            assert!(
                !air.contains_point(at),
                "a lamp of the steading is at {:?}, which is inside the hall",
                at
            );
        }

        for at in fires(REACHES) {
            assert!(
                at.x > kerb.min.x && at.x < kerb.max.x,
                "a light of the fire is at {:.2} and the trench runs {:.2} \
                 to {:.2}",
                at.x,
                kerb.min.x,
                kerb.max.x
            );
        }

        assert_eq!(fires(REACHES).len(), FIRES);
    }

    /// Spec 0060: the night is the whole ceiling.
    ///
    /// **Not a rectangle in it.** It was a louvre in the ridge with a
    /// painted night hung under the hole, and a small lit rectangle in a
    /// dark ceiling reads as a panel with something on it however it is
    /// painted. Jake, 2026-11-11: a small rectangle doesn't land, just
    /// make it the whole ceiling.
    ///
    /// Asked of the two quads against the room they are the ceiling of,
    /// rather than of either on its own.
    #[test]
    fn the_night_is_the_whole_ceiling() {
        let one = hall(REACHES);
        let pitches = night_pitches(REACHES);
        let air = inside(REACHES);

        assert_eq!(pitches.len(), 2, "a roof has two slopes");

        for (at, size, roll) in pitches.iter().copied() {
            assert!(
                (size.x - slope_run(&one)).abs() < 1e-3,
                "a slope is {:.2} long and the quad on it is {:.2}",
                slope_run(&one),
                size.x
            );
            assert!(
                size.z >= air.max.z - air.min.z,
                "the quad is {:.2} along the hall and the room is {:.2}",
                size.z,
                air.max.z - air.min.z
            );
            assert!(
                roll.abs() > 0.05,
                "the quad lies flat, so it is a lid and not a pitch"
            );
            assert!(
                at.y < one.at.y + one.ridge && at.y > one.at.y + one.eaves,
                "the night hangs at {:.2}, and the roof runs {:.2} to {:.2}",
                at.y,
                one.at.y + one.eaves,
                one.at.y + one.ridge
            );
        }

        // and the two of them lie either side of the ridge
        assert!(
            pitches[0].0.x < one.at.x && pitches[1].0.x > one.at.x,
            "both slopes are on the same side of the ridge"
        );
    }

    /// Spec 0060: and the roof over it is whole.
    ///
    /// **Because the night is drawn and not opened.** From outside this
    /// has to stay a roof: the building reads from the top of the bridge
    /// by its roofline and one lantern, and a hole in the ridge with a
    /// night under it was a hole in that too.
    #[test]
    fn the_roof_is_one_piece_down_each_slope() {
        let one = hall(REACHES);
        let pieces = pitch_pieces(&one);

        assert_eq!(pieces.len(), 1, "a pitch is one piece");
        assert!(
            pieces[0].0 == 0.0 && pieces[0].1 == 1.0,
            "the pitch runs {:.2} to {:.2} rather than eaves to ridge",
            pieces[0].0,
            pieces[0].1
        );
    }

    /// Spec 0060: the painted night is dark, and the stars are the only
    /// thing in it that burns.
    ///
    /// **Which is the whole of what it got wrong.** The sky ran to a cobalt
    /// that clipped in blue once `NIGHT_BURNS` had multiplied it, so the
    /// hole in the ridge was a lit rectangle in a dark ceiling with a
    /// pattern moving on it. Jake, 2026-11-11: is it supposed to be the
    /// northern lights, it looks like a rectangle of swirling colour.
    ///
    /// Asked of the picture and not of the two colours it is mixed from,
    /// because what reads is what comes out: the swirl and the stars are
    /// laid over that mix and either of them could put it back.
    #[test]
    fn the_night_is_dark_and_only_its_stars_burn() {
        let sky = night_sky();
        let level = sky.levels.first().expect("the full size picture");
        let mut lit: Vec<f32> = Vec::new();

        for texel in level.pixels.as_chunks::<4>().0 {
            let (r, g, b) = (texel[0] as f32, texel[1] as f32, texel[2] as f32);

            lit.push((r * 0.2126 + g * 0.7152 + b * 0.0722) / 255.0);
        }

        lit.sort_by(f32::total_cmp);

        let middle = lit[lit.len() / 2];
        let burning = lit.iter().filter(|one| **one > 0.5).count() as f32 / lit.len() as f32;

        assert!(
            middle < 0.1,
            "the middle of the sky is {:.3}, which is a lit panel",
            middle
        );
        assert!(
            burning > 0.0005,
            "{:.4} of it burns, so there is nothing to look at",
            burning
        );
        assert!(
            burning < 0.05,
            "{:.4} of it burns, which is not a night",
            burning
        );
    }

    /// Spec 0067: nobody on a round is ever standing on nothing.
    ///
    /// **Up here the wrong place is off the side.** Every other room in
    /// the building is walled, so a stop in the wrong place is a stop
    /// inside a wall and `nobody_walks_through_a_wall` says so. Jake,
    /// 2026-11-13, looking west from the top of the climb: this person is
    /// walking on air. The one who keeps the fire stood four metres out
    /// past the east edge for six and a half seconds of every round,
    /// twenty-six metres up.
    ///
    /// **And the ball itself counts as ground, per spec 0298.** It did
    /// not when this was written, because what you could stand on was one
    /// slab with an edge. The ball is ground everywhere now, which in
    /// these flat coordinates is the plan's own level, so what is left
    /// for this to catch is somebody at the wrong height: on a roof, over
    /// the fire, or in the air above the hall's floor.
    #[test]
    fn nobody_walks_on_air() {
        let solid = everything();

        for (n, round) in rounds(REACHES).into_iter().enumerate() {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(i, stop)| {
                    stop.stays
                        + stop.at.distance(round[(i + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();
            let steps = (whole / 0.15).ceil() as usize;

            for step in 0..steps {
                let doing = crate::people::doing(&round, whole * step as f32 / steps as f32);
                // what holds them up: a top at their own feet, under the
                // place they are standing
                let held = (doing.at.y - at(REACHES).y).abs() < crate::walk::RIDES
                    || solid.iter().any(|one| {
                        doing.at.x >= one.min.x
                            && doing.at.x <= one.max.x
                            && doing.at.z >= one.min.z
                            && doing.at.z <= one.max.z
                            && (one.max.y - doing.at.y).abs() < crate::walk::RIDES
                    });

                assert!(
                    held,
                    "round {} stands on nothing at {:.2} {:.2} {:.2}",
                    n, doing.at.x, doing.at.y, doing.at.z
                );
            }
        }
    }

    /// Spec 0056: what you see on arriving is the door and not a flank.
    #[test]
    fn the_hall_faces_the_way_you_come_in() {
        let hall = built(REACHES)[0];
        let (door, _, _) = doorway(REACHES);

        assert!(hall.hall, "the first building is not the hall");
        assert!(
            door.x > hall.at.x,
            "the door at {:.2} is on the far side of a hall at {:.2}",
            door.x,
            hall.at.x
        );
        // and it is on the line you walk in on
        assert!(
            (door.z - at(REACHES).z).abs() < 1.0,
            "the door is {:.2} off the way in",
            (door.z - at(REACHES).z).abs()
        );
    }

    /// Spec 0056: nothing stands in the lane you arrive along.
    #[test]
    fn nothing_stands_in_the_way_in() {
        let middle = at(REACHES);
        let (door, _, _) = doorway(REACHES);
        let body = crate::RADIUS * 2.0;

        for one in built(REACHES) {
            if one.hall {
                continue;
            }

            let box_ = one.footprint();
            // the lane runs from the landing west to the hall's door, on
            // the middle line
            let across = box_.min.z - body < middle.z && box_.max.z + body > middle.z;
            let along = box_.max.x > door.x && box_.min.x < middle.x + DEEP * 0.5;

            assert!(
                !(across && along),
                "a building stands in the lane: {:?} to {:?}",
                box_.min,
                box_.max
            );
        }

        // **Every stop on every round, and not only where they begin.**
        // Spec 0067 set them walking, so the first stop of a round is one
        // of four places each of them stands. Crossing the lane is fine and
        // is what a lane is for; standing in it is not.
        for round in rounds(REACHES) {
            for where_ in round
                .iter()
                .filter(|stop| stop.stays > 0.0)
                .map(|stop| stop.at)
            {
                let off = (where_.z - middle.z).abs();

                assert!(
                    off > crate::RADIUS || where_.x < door.x,
                    "somebody stands in the doorway at {:?}",
                    where_
                );
            }
        }
    }

    /// Spec 0056: and no two of them are in the same place.
    #[test]
    fn no_two_buildings_share_a_space() {
        let all = built(REACHES);

        for (n, one) in all.iter().enumerate() {
            for other in all[n + 1..].iter() {
                let (a, b) = (one.footprint(), other.footprint());
                let apart = a.min.x > b.max.x
                    || b.min.x > a.max.x
                    || a.min.z > b.max.z
                    || b.min.z > a.max.z;

                assert!(apart, "two buildings overlap: {:?} and {:?}", a.min, b.min);
            }
        }
    }

    /// Spec 0056: the light is in the openings, and an opening is a hole
    /// in a wall rather than a panel on one.
    #[test]
    fn every_light_is_in_an_opening() {
        let all = built(REACHES);

        for one in lit(REACHES) {
            let found = all.iter().any(|built| {
                let walls = built.walls();

                // behind the face it is in, by the set-back and no more.
                // On the face it is a panel painted on a wall, and this
                // test said on the face until the day it stopped being
                // true.
                one.at.x < walls.max.x + 1e-3
                    && one.at.x > walls.max.x - SET_BACK - 0.1
                    && one.at.z > walls.min.z
                    && one.at.z < walls.max.z
                    && one.at.y + one.high * 0.5 < built.at.y + built.eaves
            });

            assert!(found, "a light hangs in the air at {:?}", one.at);
        }
    }

    /// Spec 0074: somebody sits on the bench, and sits on it rather than
    /// beside it.
    ///
    /// **The bench this hall has had since spec 0060 and nobody has ever
    /// used.** The seat it reports is the bench's own height, and where
    /// they sit is over the bench's own footprint, so neither can drift
    /// from the furniture.
    #[test]
    fn somebody_sits_down_in_the_hall() {
        let round = &rounds(REACHES)[0];
        let seats = benches(REACHES);
        let mut sat = 0;

        for step in 0..4_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);
            let Some(seat) = doing.seated else {
                continue;
            };

            assert!(
                (seat - BENCH_HIGH).abs() < 1e-5,
                "they sit on something {:.3} high and the benches are {:.3}",
                seat,
                BENCH_HIGH
            );

            // **Once they are down on it, and not on the way.** Spec
            // 0407: a seat is two places, where you stand to reach it
            // and where you sit, and the stay slides between them, so
            // for the first second of it they are a stand-off in
            // front of the bench and over nothing at all.
            let Some((_, stood, stays)) = doing.stopped else {
                continue;
            };

            if crate::gesture::sat_by(stood, stays) < 0.999 {
                continue;
            }

            sat += 1;

            assert!(
                seats.iter().any(|one| {
                    doing.at.x > one.min.x
                        && doing.at.x < one.max.x
                        && doing.at.z > one.min.z
                        && doing.at.z < one.max.z
                }),
                "they sit at {:?}, which is not over a bench",
                doing.at
            );
        }

        assert!(sat > 0, "nobody ever sits all the way down");
    }

    /// Spec 0078: and the wood ends up on the fire rather than vanishing
    /// off a hand.
    ///
    /// **Both fires, because both were a transfer that did not transfer.**
    /// The one in the hall and the ring out in the lane each take a log
    /// somebody carried to them.
    #[test]
    fn the_wood_ends_up_on_the_fires() {
        let trench = fire(REACHES);
        let ring = ring(REACHES);

        for (which, round, near) in [
            ("the hall", &rounds(REACHES)[0], trench.center()),
            ("the ring", &rounds(REACHES)[1], ring),
        ] {
            let mut laid = None;

            for step in 0..4_000 {
                if let Some((load, at)) = crate::people::doing(round, step as f32 * 0.05).left {
                    laid = Some((load, at));
                    break;
                }
            }

            let Some((load, at)) = laid else {
                panic!("nothing is ever put down at {}", which);
            };

            assert_eq!(
                load,
                crate::people::Load::Log,
                "{} takes the wrong thing",
                which
            );
            assert!(
                at.distance(vec3(near.x, at.y, near.z)) < 9.0,
                "{} has the wood laid at {:?}, which is nowhere near it",
                which,
                at
            );
        }
    }

    /// Jake, 2026-11-14: the store has firewood. So it gets from there to
    /// the hall's own fire, which is what the comment at the head of that
    /// round has promised since spec 0067.
    ///
    /// **The whole way, which is the part that can fail.** A load is put
    /// down at the first stop with a stay that does not say otherwise, and
    /// there is one of those between the store and the door.
    #[test]
    fn the_firewood_gets_from_the_store_to_the_hall() {
        let round = &rounds(REACHES)[0];
        let air = inside(REACHES);
        let store = built(REACHES)[2];
        let mut at_the_store = false;
        let mut indoors = false;

        for step in 0..4_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);

            if doing.holding != Some(crate::people::Load::Log) {
                continue;
            }

            at_the_store |= doing.at.distance(vec3(store.at.x, doing.at.y, store.at.z)) < 5.0;
            indoors |= doing.at.x > air.min.x
                && doing.at.x < air.max.x
                && doing.at.z > air.min.z
                && doing.at.z < air.max.z;
        }

        assert!(at_the_store, "the wood is never picked up at the store");
        assert!(
            indoors,
            "the wood never gets inside, so it is put down in the yard"
        );
    }

    /// Spec 0073: and the wood gets from the pile to the fire.
    ///
    /// **The two ends of it, because carrying is a thing between two
    /// places.** Somewhere near the pile with it and somewhere near the
    /// ring with it, which is the errand Jake named: from the house to the
    /// outside firepit.
    #[test]
    fn the_wood_gets_from_the_pile_to_the_fire() {
        let round = &rounds(REACHES)[1];
        let heap = pile(REACHES);
        let heap = (heap.min + heap.max) * 0.5;
        let ring = ring(REACHES);
        let mut at_the_pile = false;
        let mut at_the_fire = false;

        for step in 0..4_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);

            if doing.holding != Some(crate::people::Load::Log) {
                continue;
            }

            at_the_pile |= doing.at.distance(vec3(heap.x, doing.at.y, heap.z)) < 3.0;
            at_the_fire |= doing.at.distance(vec3(ring.x, doing.at.y, ring.z)) < 3.0;
        }

        assert!(at_the_pile, "the wood is never picked up at the pile");
        assert!(at_the_fire, "the wood never reaches the fire");
    }

    /// Spec 0072: somebody goes in through the door and comes out again.
    ///
    /// **Both halves, because either on its own is a different fault.**
    /// A round that never goes in is the thing this spec is about, and one
    /// that goes in and stays is a steading one person short for ever.
    #[test]
    fn somebody_goes_into_the_hall() {
        let air = inside(REACHES);
        let rounds = rounds(REACHES);
        let indoors =
            |at: Vec3| at.x > air.min.x && at.x < air.max.x && at.z > air.min.z && at.z < air.max.z;

        let mut went_in = false;
        let mut came_out = false;

        for step in 0..4_000 {
            let since = step as f32 * 0.1;
            let inside_now = rounds
                .iter()
                .enumerate()
                .any(|(n, round)| indoors(crate::people::doing(round, since + n as f32 * 4.3).at));

            if inside_now {
                went_in = true;
            } else if went_in {
                came_out = true;
            }
        }

        let share = (0..4_000)
            .filter(|step| {
                let since = *step as f32 * 0.1;
                rounds.iter().enumerate().any(|(n, round)| {
                    indoors(crate::people::doing(round, since + n as f32 * 4.3).at)
                })
            })
            .count() as f32
            / 4_000.0;

        // **And not for most of the round.** Three people live up here and
        // one of them is now sometimes invisible, so a stay indoors that
        // grew would empty the lane without anything saying so.
        assert!(
            (0.08..0.45).contains(&share),
            "somebody is indoors {:.0}% of the time, and three people live here",
            share * 100.0
        );

        assert!(
            went_in,
            "nobody goes into the hall over four hundred seconds"
        );
        assert!(
            came_out,
            "somebody goes into the hall and never comes out of it"
        );
    }

    /// Spec 0403: nobody walks into the hall through its floor.
    ///
    /// **Jake, 2026-12-31:** *the figure's feet go through the floor
    /// while walking up into the hall.* A leg is a straight line in
    /// three dimensions, so the one that ends `FLOOR_UP` higher than
    /// it began raises the body smoothly over its whole 2.8 metres
    /// while the ground under it is flat, a step, and flat again.
    ///
    /// The first half of this is the control, and it is the half with
    /// the teeth: a body put straight on `stands_at` is on the ground
    /// by construction, so the test only says anything if the walk it
    /// corrects was off it to begin with.
    #[test]
    fn nobody_walks_into_the_hall_through_its_floor() {
        let reaches = 1.0;
        let rounds = rounds(reaches);
        let mut adrift = 0.0f32;
        let mut stood = 0.0f32;

        for round in &rounds {
            // the whole cycle, finer than a pace
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(n, stop)| {
                    stop.stays
                        + stop.at.distance(round[(n + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();

            for n in 0..4000 {
                let doing = crate::people::doing(round, whole * n as f32 / 4000.0);

                adrift = adrift.max((doing.at.y - stands_at(reaches, &done(), doing.at)).abs());

                let mut them = [doing.at];

                stand_them_up(reaches, &done(), &mut them);
                stood = stood.max((them[0].y - stands_at(reaches, &done(), them[0])).abs());
            }
        }

        // **And the stops are the oracle for the step itself.** Each
        // was written by hand at `door.y` outside and `door.y +
        // FLOOR_UP` in, which is an account of the ground that owes
        // nothing to `stands_at`: without it a `stands_at` that put
        // everybody on the hall's floor, the whole yard included,
        // passed both the checks below.
        let mut wrong = (0.0f32, Vec3::ZERO);

        for round in &rounds {
            for stop in round {
                let off = (stop.at.y - stands_at(reaches, &done(), stop.at)).abs();

                if off > wrong.0 {
                    wrong = (off, stop.at);
                }
            }
        }

        assert!(
            wrong.0 < 1e-4,
            "the stop at {:?} was written {:.4} m off the ground `stands_at` gives it",
            wrong.1,
            wrong.0
        );

        // 39 millimetres over the grass before the threshold and 17
        // into the planks after it, which is what he could see
        assert!(
            adrift > 0.01,
            "a walk already on the ground to {:.4} m needs no standing up, so this test \
             proves nothing; either the rounds no longer climb or `stands_at` has \
             stopped being a step",
            adrift
        );
        assert!(
            stood < 1e-4,
            "stood up, a body is still {:.4} m off the ground under it",
            stood
        );
    }

    /// Spec 0072: and the way in is the doorway.
    ///
    /// **A leg is a straight line between two stops**, so a stop inside
    /// the hall with nothing in the opening before it is a body walking
    /// through a gable. This is the whole risk of going indoors and it is
    /// arithmetic, so it is here rather than in a picture.
    ///
    /// Shaped on the village's `being_moved_apart_never_puts_anybody_in_a_wall`,
    /// and it asks the same question after `people::apart` has had its say,
    /// because being pushed off somebody else is how a body gets into a wall
    /// it was never walked into.
    #[test]
    fn no_round_walks_through_a_wall() {
        // **What you could step onto is skipped, and that is not the same
        // as skipping the ground.** The hall's floor is a second slab,
        // raised `FLOOR_UP` above the steading's, and a body standing on
        // either of them touches it. It also clips the slab's east edge by
        // three millimetres on the way in, because the rise is spread over
        // the leg and the body reaches the edge before it finishes
        // stepping up. `walk::RIDES` is the game's own account of what a
        // body walks over rather than into, which is what a doorstep is. A
        // wall is still a wall, because a wall is tall.
        let solid = everything();
        let seats = benches(REACHES);
        let rounds = rounds(REACHES);
        let body = vec3(
            crate::RADIUS * 2.0,
            crate::people::TALL,
            crate::RADIUS * 2.0,
        );

        for step in 0..8_000 {
            let since = step as f32 * 0.05;
            let mut here: Vec<Vec3> = rounds
                .iter()
                .enumerate()
                .map(|(n, round)| crate::people::doing(round, since + n as f32 * 4.3).at)
                .collect();

            crate::people::apart(&mut here);

            for (n, at) in here.iter().enumerate() {
                let stands =
                    Aabb::from_center_size(*at + Vec3::Y * crate::people::TALL * 0.5, body);

                for one in solid.iter() {
                    if one.max.y <= at.y + crate::walk::RIDES {
                        continue;
                    }

                    // and a bench is not a wall either, for the reason
                    // `nobody_walks_through_a_wall` gives. Spec 0074.
                    if seats.iter().any(|seat| seat == one) {
                        continue;
                    }

                    assert!(
                        !stands.intersects(one),
                        "round {} is inside {:?} to {:?} at {:.2} seconds, standing at {:?}",
                        n,
                        one.min,
                        one.max,
                        since,
                        at
                    );
                }
            }
        }
    }

    /// Spec 0056: and everybody is standing on the ground.
    ///
    /// **Outdoors, until spec 0072.** It reads the first stop of each
    /// round, and the hall's inside is a legal place to stand now, so a
    /// first stop in there would be a body in a wall by this test and is
    /// not one. None of the three starts indoors and `people` is the one
    /// account of where they start.
    #[test]
    fn everybody_stands_on_the_ground() {
        let floor = ground(REACHES);
        let all = built(REACHES);

        for (where_, _) in people(REACHES) {
            assert!(
                (where_.y - floor.max.y).abs() < 1e-3,
                "somebody stands at {:.3} and the ground is at {:.3}",
                where_.y,
                floor.max.y
            );
            assert!(
                where_.x > floor.min.x && where_.x < floor.max.x,
                "somebody stands off the edge at {:?}",
                where_
            );

            for one in all.iter() {
                let walls = one.walls();
                let inside = where_.x > walls.min.x - crate::RADIUS
                    && where_.x < walls.max.x + crate::RADIUS
                    && where_.z > walls.min.z - crate::RADIUS
                    && where_.z < walls.max.z + crate::RADIUS;

                assert!(!inside, "somebody stands in a wall at {:?}", where_);
            }
        }
    }
}
