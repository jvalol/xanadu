//! The room over the nook, and the glass sphere standing in the middle of it.
//! Spec 0064.
//!
//! **What it demonstrates is refraction**, which is the one thing this engine
//! can show that spec 0061's corridor cannot. Those two walls are a render to
//! texture from a fixed plane, so they can only show what a second camera
//! could see. A sphere shows the parts of the room nothing is pointed at, and
//! upside down.
//!
//! **The shape of the room is the spike's and not the spec's.** A sphere
//! squeezes a wide cone of the world into a disc, so what it needs behind it
//! is depth and variety with angle rather than objects: a quiet room with one
//! thing in it came back as a flat disc on a flat wall, four placements
//! running. What worked was length with something repeating down it, which is
//! why this is a colonnade and why the plinth stands in the middle rather
//! than at an end. The record is in the spec.

use blitzkit::collision::Aabb;
use blitzkit::mesh::Transform;
use blitzkit::renderer::scene::{MeshId, Scene};
use glam::{vec3, Vec3};

use crate::room::{self, THICK};

/// The top of this room's floor, which is the nook's ceiling plus a slab.
///
/// Named off the room below rather than written down, because the one thing
/// a storey over another storey must not do is float or overlap it.
pub const UP: f32 = room::TALL + THICK;

/// And how much headroom it has, which is the nook's own.
///
/// The same as every room on the ground storey. This one is not a cellar and
/// not a hall; it is a room you walk the length of, and the hall's height is
/// what that reads as.
pub const TALL: f32 = room::TALL;

/// The stair, in the terms spec 0007's already uses, because a second account
/// of what a stair is would come apart from the first.
///
/// `cellar::RISER` and `cellar::TREAD` are 0.25 and 0.3, which walks: that
/// flight is in the building and has been climbed since spec 0007. Fourteen
/// risers is `UP` exactly, and the going is 4.2 metres.
pub const STEPS: usize = (UP / crate::cellar::RISER) as usize;

pub const GOING: f32 = STEPS as f32 * crate::cellar::TREAD;

/// How wide the flight is, which is the cellar's passage again.
pub const FLIGHT: f32 = crate::cellar::PASSAGE;

/// How far the wing runs south of the wall it shares with the nook.
///
/// **The room left the nook's ceiling on 2026-11-17, per spec 0114.** Six
/// walks in one night failed to place a stair inside the nook, and the
/// reason is arithmetic rather than taste: a straight flight that lands you
/// facing the sphere climbs towards it, so its head is on the far side of
/// the room from the sphere; the sphere stands four metres off an end wall
/// by the bar this room already had; and the nook is sixteen long. Those
/// three put the flight in the middle of the library whichever way it
/// faces.
///
/// Sixteen, which is what this room has had since it was built, so nothing
/// inside it had to be resized to move it.
pub const SPAN: f32 = 16.0;

/// What the room is drawn and walked inside, as the nook's own footprint less
/// a wall all round.
///
/// Off the nook's floor slab, which is the thing that says where the nook
/// actually is. Spec 0022's gallery and this room have both been built by
/// reading a neighbour's numbers and both were wrong the first time.
pub fn inside(reaches: f32) -> Aabb {
    let (at, size) = room::nook_floor(reaches);
    let half = size.x * 0.5 - THICK;
    // the south face of the wall this wing shares with the nook, which is
    // that slab's own south edge
    let shut = at.z - size.z * 0.5;

    Aabb::new(
        vec3(at.x - half, UP, shut - SPAN),
        vec3(at.x + half, UP + TALL, shut),
    )
}

/// How wide the cut in the floor is: the flight, and a balustrade each side
/// of it.
pub const WELL_WIDE: f32 = FLIGHT + GUARD * 2.0;

/// The wing's own ground storey, which is what this room stands on.
///
/// **A rectangle, and it used to be an L.** Spec 0022's gallery was 10.4
/// wide because its row of shapes was, which put its west wall 2.8 metres
/// inside this footprint: the wing took the ground west of that wall for
/// the gallery's own six metres and the full width south of it, in two
/// slabs rather than one that overlaps the gallery's, since two floors in
/// a plane is the fault this building has found five times. The room above
/// was the whole rectangle and overhung the result.
///
/// The gallery's exhibits went down its sides and it is the hall's width
/// now, which is this room's east face. So there is no notch, one slab
/// does it, and the wall between the two rooms is one wall.
///
/// Checked and not assumed: the gallery's west face is read here rather
/// than taken as read, so a gallery that widens again comes back as a
/// floor overlapping another room's, which
/// `no_two_rooms_leave_a_hole_between_their_floors` and its neighbours
/// would say.
pub fn under(reaches: f32) -> [Aabb; 1] {
    let room = inside(reaches);
    let (west, east) = (room.min.x - THICK, room.max.x + THICK);
    let (south, north) = (room.min.z - THICK, room.max.z);
    let (at, size) = room::gallery(reaches);

    debug_assert!(
        at.x - size.x * 0.5 >= east - 1e-3,
        "the gallery's west face is at {:.2} and the wing's east at {:.2}, \
         so this slab laps the gallery's floor",
        at.x - size.x * 0.5,
        east
    );

    [Aabb::new(vec3(west, -THICK, south), vec3(east, 0.0, north))]
}

/// The wing's own walls on the ground storey.
///
/// Three and not four. The north one is the wall it shares with the nook,
/// which is spec 0022's far end carried across the nook and is built there
/// with this wing's way cut in it.
///
/// The east one stops at the gallery's south face, because from there north
/// the gallery's own west wall is this wing's east side: a second box in the
/// same place is two surfaces in one plane.
pub fn wing_walls(reaches: f32) -> Vec<Aabb> {
    let room = inside(reaches);
    let tall = room::TALL;
    let (west, east) = (room.min.x - THICK, room.max.x + THICK);
    let south = room.min.z - THICK;

    vec![
        Aabb::new(vec3(west, 0.0, south), vec3(room.min.x, tall, room.max.z)),
        Aabb::new(vec3(west, 0.0, south), vec3(east, tall, room.min.z)),
        Aabb::new(
            vec3(room.max.x, 0.0, south),
            vec3(east, tall, room::gallery_wall(reaches) - THICK),
        ),
    ]
}

/// The two faces this wing has only because of what stands next to it,
/// built for the copy that has nothing standing next to it.
///
/// **Three walls, because at home three is right.** The north face is
/// the nook's wall and the east face north of the gallery's south wall
/// is the gallery's own, so [`wing_walls`] leaves both out: a second box
/// in either place is two surfaces in one plane, which is the fault this
/// building has found seven times.
///
/// Spec 0133 then stands this wing on a shore by itself, where there is
/// no nook and no gallery, and what was a shared wall is a hole. The
/// storey above sat on air along its whole north edge. Jake, on the sand
/// looking at it: *the building from the elysium side is floating.*
///
/// **With the stair's bay left open.** The flight comes down heading
/// north and `elysium::tests::the_stair_comes_down_on_the_near_shore`
/// is the whole arrival, so the one thing this must not do is wall the
/// way out. A jamb either side of the flight and the bay open to the
/// soffit, which is a building you walk out of rather than a doorway cut
/// in a slab.
pub fn borrowed_walls(reaches: f32) -> Vec<Aabb> {
    let room = inside(reaches);
    let (west, east) = (room.min.x - THICK, room.max.x + THICK);
    let (face, out) = (room.max.z, room.max.z + THICK);
    let tall = room::TALL;
    let flight = treads(reaches)[0];
    let (bay_west, bay_east) = (flight.min.x - JAMB, flight.max.x + JAMB);

    vec![
        // the gallery's, which has nothing through it
        Aabb::new(
            vec3(room.max.x, 0.0, room::gallery_wall(reaches) - THICK),
            vec3(east, tall, face),
        ),
        // and the nook's, either side of the way out
        Aabb::new(vec3(west, 0.0, face), vec3(bay_west, tall, out)),
        Aabb::new(vec3(bay_east, 0.0, face), vec3(east, tall, out)),
    ]
}

/// How much daylight the bay keeps either side of the flight.
///
/// **A hand's width and not a body's.** The flight is already what you
/// are walking down; the jambs are there to say the wall stopped rather
/// than to be squeezed past.
pub const JAMB: f32 = 0.15;

/// The shades over the wing's ground storey.
///
/// **A room with a floor, a ceiling and no light in it is a dark shell**,
/// and spec 0114 leaves what goes in this one to a later spec rather than
/// leaving it unlit. The nook's own grid and pitch, on each of the two
/// slabs `under` lays, so the storey under this room is lit the way the
/// room beside it is.
///
/// None over the stair, which is solid from the floor up: a shade there
/// hangs inside the flight.
pub fn under_shades(reaches: f32) -> Vec<Vec3> {
    use crate::study::{pendants, PENDANT_DROP, PENDANT_ROWS, PENDANT_SHADE};

    let up = room::soffit() - PENDANT_DROP;
    let flight = Aabb::new(
        vec3(treads(reaches)[0].min.x, 0.0, well(reaches).min.z),
        vec3(treads(reaches)[0].max.x, UP, well(reaches).max.z),
    );
    let half = PENDANT_SHADE * 0.5;
    let mut out = Vec::new();

    for slab in under(reaches) {
        let (from, to) = (slab.min.x + THICK, slab.max.x - THICK);

        for n in 0..PENDANT_ROWS {
            let across = from + (to - from) * ((n as f32 + 0.5) / PENDANT_ROWS as f32);

            for along in pendants(slab.min.z + THICK, slab.max.z - THICK) {
                let at = vec3(across, up, along);

                if at.x + half.x > flight.min.x
                    && at.x - half.x < flight.max.x
                    && at.z + half.z > flight.min.z
                    && at.z - half.z < flight.max.z
                {
                    continue;
                }

                out.push(at);
            }
        }
    }

    out
}

/// The whole wing, both storeys, as one box.
///
/// For the sun, which gets one map over whatever it is given and wants as
/// little of it spent on rooms with no sky in them as possible.
pub fn the_whole_wing(reaches: f32) -> Aabb {
    let room = inside(reaches);

    Aabb::new(
        vec3(room.min.x - THICK, -THICK, room.min.z - THICK),
        vec3(room.max.x + THICK, room.max.y + THICK, room.max.z + THICK),
    )
}

/// The well: the slot the flight comes down, on the room's own axis.
///
/// It is a stairwell and not an opened ceiling. Spec 0064 rules the second
/// out as its own room, and the difference is that this one is as wide as the
/// stair and no wider.
///
/// **A slot down the middle and not the whole north end.** The first build
/// took the north strip of the floor across the full width, because the
/// flight crossed it. A flight running along the room needs 4.2 metres of
/// its length, and taking that at the full width would cost the colonnade
/// two bays and leave a nine metre cliff edge with a rail along all of it.
/// Cut as a slot instead it costs the room nothing but the slot: the floor
/// wraps round three sides of it and the colonnade, which stands well
/// outside it, runs the room's whole length.
pub fn well(reaches: f32) -> Aabb {
    let room = inside(reaches);
    let middle = (room.min.x + room.max.x) * 0.5;

    Aabb::new(
        vec3(middle - WELL_WIDE * 0.5, -THICK, stair_head(reaches).z),
        vec3(middle + WELL_WIDE * 0.5, room.max.y, room.max.z),
    )
}

/// The floor you walk on up here, which is the nook's footprint with the
/// slot cut out of it: three slabs rather than one.
pub fn floors(reaches: f32) -> Vec<Aabb> {
    let room = inside(reaches);
    let well = well(reaches);
    let (under, top) = (room::TALL, UP);
    let (south, north) = (room.min.z - THICK, room.max.z + THICK);

    vec![
        // west of the stair, the room's whole length
        Aabb::new(
            vec3(room.min.x - THICK, under, south),
            vec3(well.min.x, top, north),
        ),
        // east of it, the same
        Aabb::new(
            vec3(well.max.x, under, south),
            vec3(room.max.x + THICK, top, north),
        ),
        // the width of the stair south of it, which is the room you step
        // off into and the whole of its length
        Aabb::new(
            vec3(well.min.x, under, south),
            vec3(well.max.x, top, well.min.z),
        ),
        // and north of it, which is the strip the end wall stands on
        Aabb::new(
            vec3(well.min.x, under, well.max.z),
            vec3(well.max.x, top, north),
        ),
    ]
}

/// Where the flight stands: its foot, with the flight climbing north away
/// from it to the room's far end.
///
/// **It runs along the room now and not across it.** Jake walked it on
/// 2026-11-12: *it should be a linear way out, not a left turn.* Crossing
/// the room meant you walked its whole length to the north end and then
/// turned ninety degrees to go down, which is what a fire escape does and
/// not what the way out of a room with one thing in it should do.
///
/// **And it climbs away from the way in, which it did not.** Jake walked it
/// again on 2026-11-17: *not something I have to walk around to in order to
/// walk up.* A flight climbing south met you with its blank flank and its
/// high end: you passed it down one side, walked the room's whole length,
/// and turned through a hundred and eighty degrees to climb back the way
/// you had come.
///
/// **And it is at the far end and not in the middle.** Turned round it was
/// still a flight standing in open floor with carpet on all four sides, and
/// Jake read that off the same walk: *it's still in the middle of the room
/// which makes it feel cramped, far wall would be better.* At the north end
/// it divides nothing. Ten metres of library are clear in front of it and
/// the way up is the end of the walk rather than something standing in it.
///
/// Not against a long wall, which was the other reading of that and is not
/// available. The nook's west wall carries the cellar's swinging bookcase
/// and the way into the hall of mirrors, and the 5.5 metres between them is
/// less than the going plus anywhere to stand at its foot.
///
/// On the middle of the width, which is the plinth's own line, so coming up
/// the stair and turning puts the sphere straight down the room.
pub fn stair_foot(reaches: f32) -> Vec3 {
    let room = inside(reaches);

    vec3((room.min.x + room.max.x) * 0.5, 0.0, room.max.z)
}

/// **Nothing is left past the top of the stair, and nothing needs to be.**
/// Two constants stood here while the stair was one straight flight: how
/// much floor there was past the top tread before the end wall, and how
/// much well was left past the bottom one. The stair turns back on itself
/// now, so the thing against the end wall is the half landing, whose own
/// depth is the room to turn in, and the thing you step off onto at the top
/// is the room's whole length.
///
/// The treads, as the boxes you actually stand on.
///
/// Each one is a slab from the floor up to its own top, rather than a step
/// floating over nothing: spec 0007 found that what is in front of your foot
/// is a question about the floor, asked straight down, so a tread with
/// daylight under it is a tread you fall through.
///
/// **The top one is level with the floor it leaves.** Fourteen risers of
/// 0.25 is 3.5, which is this floor, so the last tread is the floor and
/// there is no step at the head of the flight at all. That is the fault the
/// first build had: the gap in the rail was 1.3 wide and only its first 0.3
/// was at floor level, so walking through it anywhere but the top tread
/// dropped you three risers. Jake found it by walking at the stairs.
pub fn treads(reaches: f32) -> Vec<Aabb> {
    let foot = stair_foot(reaches);
    let going = crate::cellar::TREAD;
    let riser = crate::cellar::RISER;
    let half = FLIGHT * 0.5;

    (0..STEPS)
        .map(|n| {
            let top = riser * (n + 1) as f32;
            let south = foot.z - going * (n + 1) as f32;

            Aabb::new(
                vec3(foot.x - half, -THICK, south),
                vec3(foot.x + half, top, south + going),
            )
        })
        .collect()
}

/// How thick a step is where it is drawn.
pub const STEP_THICK: f32 = 0.3;

/// The steps as they are drawn, which is not how they are walked.
///
/// **A tread is a slab from the floor up, and that is a wall.** Spec 0007
/// asks what is in front of your foot straight down, so a tread with
/// daylight under it is a tread you fall through, and every tread in
/// `treads` runs to the floor for that reason. Running along the room, the
/// top of the flight is 3.5 high and its south end faces the nook: the room
/// below got a blank pale slab standing in the middle of it, with the way
/// up hidden behind it.
///
/// So the steps are drawn a step thick and the underside of the flight is a
/// stepped rake, which is what a stair looks like from below. Consecutive
/// boards overlap by five centimetres, so there is no daylight through it
/// either.
pub fn tread_boards(reaches: f32) -> Vec<Aabb> {
    treads(reaches)
        .into_iter()
        .map(|tread| {
            Aabb::new(
                vec3(tread.min.x, tread.max.y - STEP_THICK, tread.min.z),
                tread.max,
            )
        })
        .collect()
}

/// Where the stair arrives, which is beside where it starts: the second
/// flight comes back down the room and steps off on the same line across it
/// as the first flight's bottom tread.
pub fn stair_head(reaches: f32) -> Vec3 {
    let foot = stair_foot(reaches);

    vec3(foot.x, UP, foot.z - GOING)
}

/// The nosing a tread carries, which is the lip that throws the shadow line.
///
/// **A flight of plain slabs reads as a ramp with lines on it.** What tells
/// you a stair is a stair from across a room is the row of shadows under the
/// nosings, and a tread whose front is flush with its riser has none. Drawn
/// and not walked: thirty five millimetres is well under `reach::STEP`, so
/// nothing here is a ledge.
pub const NOSING_OUT: f32 = 0.035;
pub const NOSING_TALL: f32 = 0.045;

pub fn nosings(reaches: f32) -> Vec<Aabb> {
    treads(reaches)
        .into_iter()
        .map(|tread| {
            Aabb::new(
                vec3(tread.min.x, tread.max.y - NOSING_TALL, tread.max.z),
                vec3(tread.max.x, tread.max.y, tread.max.z + NOSING_OUT),
            )
        })
        .collect()
}

/// How thick the balustrade is, how far up the rail sits over the rake, and
/// what it is made of.
///
/// There is one to each side of the flight, because a flight down the middle
/// of a room is open on both. They stand outside the going, so the stair is
/// as wide to walk as `FLIGHT` says it is: taking a hand's breadth off the
/// nook's own passage for a rail is the thing this project keeps being told
/// not to do.
pub const GUARD: f32 = 0.14;
/// And how thick the joinery standing in that gap is.
///
/// **Thinner than the gap, so neither of its faces is in a plane with
/// anything.** Filling the gap exactly put the string's inner face on the
/// treads' own edge and its outer face on the floor slab's cut edge, which
/// is two faces in one plane twice over: `aloft`'s check caught a patch
/// three and a half metres square. Two centimetres of air each side costs
/// nothing and is not a gap a body can find, since a body is 0.9 across.
pub const BALUSTRADE: f32 = 0.1;
pub const HANDRAIL: f32 = 0.08;
pub const HANDRAIL_UP: f32 = 0.9;
pub const STRING_OVER: f32 = 0.08;
pub const STRING_DEEP: f32 = 0.34;
pub const BALUSTER: f32 = 0.055;
pub const NEWEL: f32 = 0.12;

/// Which side of the flight a balustrade is on: west is -1 and east is +1.
pub const SIDES: [f32; 2] = [-1.0, 1.0];

/// The line one side's joinery is set out from: the stair's own pitch, taken
/// through the nosings.
///
/// **Through the nosings and not along the corners of the flight.** Those are
/// two lines with similar answers, which this building has a rule about: the
/// flight's own diagonal runs from the floor to the floor above and the
/// nosing line runs a riser higher at the bottom and lands on the top tread,
/// so a rail set out from the first drifts a quarter of a step away from the
/// steps by the top.
pub fn rake(reaches: f32, side: f32) -> (Vec3, Vec3) {
    let foot = stair_foot(reaches);
    let going = crate::cellar::TREAD;
    let riser = crate::cellar::RISER;
    let across = foot.x + side * (FLIGHT * 0.5 + GUARD * 0.5);

    (
        vec3(across, riser, foot.z),
        vec3(
            across,
            riser * STEPS as f32,
            foot.z - going * (STEPS - 1) as f32,
        ),
    )
}

/// The point on that line at a given place along the room.
///
/// The rail and the string both run past the rake's own two ends, because
/// those are nosings and the posts they die into are not over nosings.
pub fn rake_at(reaches: f32, side: f32, z: f32) -> Vec3 {
    let (low, high) = rake(reaches, side);
    let share = (z - low.z) / (high.z - low.z);

    vec3(low.x, low.y + (high.y - low.y) * share, z)
}

/// Where each baluster stands: one to a tread, at the nosing.
pub fn balusters(reaches: f32, side: f32) -> Vec<Vec3> {
    let (low, _) = rake(reaches, side);
    let going = crate::cellar::TREAD;
    let riser = crate::cellar::RISER;

    (0..STEPS)
        .map(|n| {
            vec3(
                low.x,
                riser * (n + 1) as f32 + STRING_OVER,
                low.z - going * n as f32,
            )
        })
        .collect()
}

/// How tall one is: from the string it stands on to the underside of the
/// rail. The same for every one of them, because the rail is parallel to the
/// string.
pub fn baluster_tall() -> f32 {
    HANDRAIL_UP - STRING_OVER - HANDRAIL * 0.5
}

/// The two posts one side's balustrade is hung between.
///
/// The one at the head stands on the floor it arrives at and carries the
/// step from the flight's rail to the landing's, which stand at different
/// heights because a rail you hold going up is not a rail you lean on
/// standing still. The one at the foot stands on the nook's floor.
pub fn newels(reaches: f32, side: f32) -> Vec<Aabb> {
    let (low, high) = rake(reaches, side);
    let half = NEWEL * 0.5;

    vec![
        Aabb::new(
            vec3(low.x - half, -THICK, low.z + NOSING_OUT),
            vec3(
                low.x + half,
                low.y + HANDRAIL_UP + 0.12,
                low.z + NOSING_OUT + NEWEL,
            ),
        ),
        Aabb::new(
            vec3(high.x - half, UP, high.z - crate::cellar::TREAD),
            vec3(
                high.x + half,
                UP + RAIL_UP + 0.12,
                high.z - crate::cellar::TREAD + NEWEL,
            ),
        ),
    ]
}

/// What the balustrades stop, as boxes.
///
/// **A flight down the middle of a room is open on both sides.** The rail is
/// drawn along the rake, which is one turned box and no use to a walk: what
/// a body meets has to be an upright box, so it is one to a tread, stepping
/// up with them.
pub fn guard(reaches: f32) -> Vec<Aabb> {
    let mut out = Vec::new();

    for side in SIDES {
        let (low, _) = rake(reaches, side);

        out.extend(treads(reaches).into_iter().map(|tread| {
            Aabb::new(
                vec3(low.x - BALUSTRADE * 0.5, tread.max.y, tread.min.z),
                vec3(
                    low.x + BALUSTRADE * 0.5,
                    tread.max.y + HANDRAIL_UP,
                    tread.max.z,
                ),
            )
        }));
        out.extend(newels(reaches, side));
    }

    out
}

/// How high the balustrade round the well stands.
///
/// **There was a `WAY_UP` here and it was the fault Jake walked into.** It
/// was the gap in the old rail across the head of the stair, 1.3 wide
/// "because what has to pass through it is a body and not a step". A body
/// does need 1.3, and only the first 0.3 of that gap had the top tread under
/// it: the rest was open over treads a riser, two risers and three risers
/// down. Walking at the stair anywhere but dead on the top tread dropped
/// you three quarters of a metre.
///
/// The question was never how wide a body is. It is what is under the gap,
/// and the answer now is that the way in is the whole width of the flight
/// and every bit of it has the top tread under it, which is level with the
/// floor.
pub const RAIL_UP: f32 = 1.05;

/// And the balustrades that stand level rather than on a rake: round the
/// well on the floor above, and along the half landing's two open sides.
///
/// **Named here since spec 0064 and never built.** `RAIL_UP` has said all
/// along how high the balustrade round the well stands, and the head newel
/// is made tall enough for a level rail to die into it, and nothing ever
/// stood one up. The upper floor's edge along the well was open for its
/// whole length. Walked across at the well's middle it dropped you onto the
/// treads two and a half metres down, and from the head the sphere is
/// straight down the slot, so walking at it walked you back down the
/// stairs. That is what Jake found on 2026-11-17: *now it's hard to get to
/// the sphere.* It was not hard, it was a hole.
///
/// Three runs and not four. The north end is where the flight arrives and
/// is the way through.
///
/// On the flight's own balustrade line rather than on the floor's cut
/// edge, which is the whole reason `BALUSTRADE` is thinner than the gap it
/// stands in. A rail whose outer face is in the plane of the slab's cut
/// edge is two faces in one plane, and `aloft`'s check finds exactly that.
pub fn level_rails(reaches: f32) -> Vec<Aabb> {
    let well = well(reaches);
    let half = BALUSTRADE * 0.5;
    let (low, high) = (UP, UP + RAIL_UP);

    // The two long sides and no run across either end. The north one is the
    // wing's own wall, and the south one is where the flight arrives and is
    // the way through.
    SIDES
        .map(|side| {
            let at = rake(reaches, side).0.x;

            Aabb::new(
                vec3(at - half, low, well.min.z),
                vec3(at + half, high, well.max.z),
            )
        })
        .to_vec()
}

/// Which way one of those runs lies, and how long it is.
fn run_along(run: &Aabb) -> (Vec3, f32) {
    if run.size().x > run.size().z {
        (Vec3::X, run.size().x)
    } else {
        (Vec3::Z, run.size().z)
    }
}

/// The frames down the long walls, as where each one stands and how big it
/// is.
///
/// **At the corridor's own pitch**, because the one thing the spike found is
/// that a sphere wants something repeating with depth behind it, and this
/// building already owns a rhythm that works: `mirrors::PITCH`.
/// **Columns standing free in the room, and that took three goes.** They
/// were 0.12 deep on the wall first, which is a painting of a colonnade: it
/// read as one slab with lines on it and the glass did not see it at all.
/// Then they were piers a third of a metre proud, which reads in the room
/// and still not in the ball, and painting every traced box a colour of its
/// own showed why: the sphere was finding five surfaces, the floor, the
/// ceiling, the end wall and the two long ones, because that is all a room
/// with flat walls has.
///
/// Spec 0064 says it and the spike said it first. What works is the hall's
/// aisle, which is two rows of cabinets standing in the room with floor
/// behind, under and between them. A column a stride in from the wall is
/// that. A pilaster on the wall is the wall.
pub const FRAME_WIDE: f32 = 0.55;
pub const FRAME_TALL: f32 = TALL;
pub const FRAME_UP: f32 = 0.0;
pub const FRAME_DEEP: f32 = 0.55;

/// How far in from the wall each row stands, which is what puts floor and
/// wall behind them.
pub const FRAME_IN: f32 = 1.5;

pub fn frames(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let room = inside(reaches);
    // **The room's whole length, because the well no longer takes its north
    // end.** The colonnade stands well outside the slot the flight comes
    // down, so nothing about the stair shortens it: cut as a full width well
    // it would have lost two bays, and the rhythm is what the sphere is for.
    let long = room.max.z - room.min.z - FRAME_WIDE;
    let bays = (long / crate::mirrors::PITCH) as usize;
    // centred on the run, so the two ends match
    let first = room.min.z + (long - crate::mirrors::PITCH * (bays - 1) as f32) * 0.5;
    let mut out = Vec::with_capacity(bays * 2);

    for n in 0..bays {
        let z = first + crate::mirrors::PITCH * n as f32;

        for side in [room.min.x + FRAME_IN, room.max.x - FRAME_IN] {
            out.push((
                vec3(side, UP + FRAME_UP + FRAME_TALL * 0.5, z),
                vec3(FRAME_DEEP, FRAME_TALL, FRAME_WIDE),
            ));
        }
    }

    out
}

/// A lit panel over each frame, which is this room's whole lighting and the
/// only thing the glass can show that gives light.
///
/// **Because the tracer has no lamps.** Spec 0098's shader knows the ambient
/// and one directional light and nothing else, so a point light in this room
/// lights the room and not the room inside the ball. A box whose colour is
/// past one does both: the raster draws it bright and the trace reads it
/// bright, which is what `aim` means by a colour over one everywhere else in
/// this building.
/// What a bay comes to, whatever hour it is outside.
///
/// **Through `gives_off`, because this room is indoors and the sky is not.**
/// A colour here is a multiplier on the light, and the one light the engine
/// hands a scene is the world's: at noon the fill is 0.15 and at midnight it
/// is 0.03, so a bay written as a flat 3.4 was five times brighter by day
/// than by night. From the field at night the glazing was all but out, which
/// is the opposite of what a lit room looks like from outside.
///
/// The same answer `aim::MOON`, the runestone and Valhalla's hearth all
/// reached. See `sky::gives_off`.
/// What a sconce bowl on the flight comes to, which is what lands and not
/// what it is multiplied by: `sky::gives_off` again.
pub fn lit_sconce(since: f32, eye: Vec3) -> glam::Vec4 {
    crate::sky::gives_off(crate::aim::GLASS_SCONCE.truncate(), since, eye).extend(1.0)
}

pub fn lit(since: f32, eye: Vec3) -> glam::Vec4 {
    crate::sky::gives_off(crate::aim::GLASS_LAMP.truncate(), since, eye).extend(1.0)
}

pub const LAMP: Vec3 = vec3(0.1, 2.3, 0.75);
pub const LAMP_UP: f32 = 1.45;

/// What one of them throws into the room: its colour, how hard, and how far.
///
/// Warm against the cool stone, and short, so that the room is a run of
/// pools of light with dark between them rather than an evenly lit box. The
/// dark between is half of what the sphere has to show.
pub const LAMP_COLOUR: Vec3 = vec3(1.0, 0.94, 0.84);
pub const LAMP_LIT: f32 = 0.9;
pub const LAMP_RANGE: f32 = 4.5;

/// One in the middle of every bay, which is between two piers.
pub fn lamps(reaches: f32) -> Vec<Vec3> {
    let room = inside(reaches);
    let frames = frames(reaches);
    let mut out = Vec::new();

    for side in [room.min.x, room.max.x] {
        let mut along: Vec<f32> = frames
            .iter()
            .filter(|(at, _)| (at.x - side).abs() < FRAME_IN + FRAME_DEEP)
            .map(|(at, _)| at.z)
            .collect();

        along.sort_by(|a, b| a.partial_cmp(b).unwrap());

        for pair in along.windows(2) {
            let into = if side < -8.0 { LAMP.x } else { -LAMP.x };

            out.push(vec3(side + into, UP + LAMP_UP, (pair[0] + pair[1]) * 0.5));
        }
    }

    out
}

/// A slot of glazing on the outside of every bay, cut right through.
///
/// **Because the room was a blank box on the roof.** Seen from the field it
/// was the tallest thing on the building and had nothing on any of its four
/// faces, which reads as a plant room. Every other roofline here has
/// something; this one had the honest excuse that the room is about what is
/// inside it, and that is not an excuse a stranger in the field can hear.
///
/// **Cut through and not painted on.** A lit panel on the outside of a solid
/// wall is light coming out of nothing, and this building has a rule about
/// two accounts of one thing that covers it. A real opening costs the walls
/// being four pieces instead of one each, and buys three things: the room's
/// own light leaves the building at night, the bays read as a rhythm by day,
/// and the glass has somewhere with depth behind it to look.
///
/// Set high enough that it is a clerestory rather than a window, which is
/// what a room with one thing in it wants: 0.9 is over the step anything
/// here can ride, so nothing can walk out of one.
pub const SLOT_UP: f32 = 0.9;
pub const SLOT_TALL: f32 = 1.5;
pub const SLOT_WIDE: f32 = 0.5;

pub fn slots(reaches: f32) -> Vec<Aabb> {
    let room = inside(reaches);

    lamps(reaches)
        .into_iter()
        .map(|at| {
            let side = if at.x < (room.min.x + room.max.x) * 0.5 {
                room.min.x - THICK
            } else {
                room.max.x
            };

            Aabb::new(
                vec3(side - 0.01, UP + SLOT_UP, at.z - SLOT_WIDE * 0.5),
                vec3(
                    side + THICK + 0.01,
                    UP + SLOT_UP + SLOT_TALL,
                    at.z + SLOT_WIDE * 0.5,
                ),
            )
        })
        .collect()
}

/// The band round the top of it, which is what every other roofline in this
/// building has and this one did not.
pub const CORNICE: f32 = 0.22;
pub const CORNICE_OUT: f32 = 0.14;

pub fn cornice(reaches: f32) -> Aabb {
    let room = inside(reaches);

    Aabb::new(
        vec3(
            room.min.x - THICK - CORNICE_OUT,
            room.max.y - CORNICE,
            room.min.z - THICK - CORNICE_OUT,
        ),
        vec3(
            room.max.x + THICK + CORNICE_OUT,
            room.max.y + THICK,
            room.max.z + THICK + CORNICE_OUT,
        ),
    )
}

/// The plinth, and the ball on it.
///
/// **In the middle of the room's length.** A sphere shows what is behind it,
/// so a plinth at the end wall puts the room's length behind your eye instead
/// of behind the glass: the spike's first one came back as a flat disc in a
/// corner. In the middle there is length behind it whichever end you come
/// from, and the walk is the same either way.
pub const PLINTH: f32 = 0.9;
pub const PLINTH_UP: f32 = 1.0;
pub const BALL: f32 = 0.62;

pub fn plinth(reaches: f32) -> Aabb {
    let room = inside(reaches);
    let middle = middle(reaches);

    Aabb::new(
        vec3(middle.x - PLINTH * 0.5, room.min.y, middle.z - PLINTH * 0.5),
        vec3(
            middle.x + PLINTH * 0.5,
            room.min.y + PLINTH_UP,
            middle.z + PLINTH * 0.5,
        ),
    )
}

/// The middle of the room's own length, which is the floor's and not the
/// nook's: the well is not part of the walk.
pub fn middle(reaches: f32) -> Vec3 {
    let room = inside(reaches);

    vec3(
        (room.min.x + room.max.x) * 0.5,
        UP,
        (room.min.z + stair_head(reaches).z) * 0.5,
    )
}

/// The ball: where its middle is and how big it is.
///
/// At the eye's own height over the floor, so that walking at it is walking
/// into it rather than up at it.
pub fn ball(reaches: f32) -> (Vec3, f32) {
    let plinth = plinth(reaches);

    (
        vec3(
            (plinth.min.x + plinth.max.x) * 0.5,
            plinth.max.y + BALL,
            (plinth.min.z + plinth.max.z) * 0.5,
        ),
        BALL,
    )
}

/// Everything up here a body stops against.
pub fn solid(reaches: f32) -> Vec<Aabb> {
    let room = inside(reaches);
    let mut out = floors(reaches);

    out.extend(wing_walls(reaches));

    out.push(plinth(reaches));
    // and spec 0122's stand beside it, which is a thing in the way the same
    // as the plinth is
    out.extend(crate::plasma::solid(reaches));

    out.extend(treads(reaches));
    out.extend(guard(reaches));
    out.extend(level_rails(reaches));
    // **The colonnade is solid and not only drawn.** A pilaster you walk
    // through is a painting of a pilaster, and there is a second reason
    // here: what the glass traces is `solid`, so a frame that is only drawn
    // is a frame the sphere cannot see. The first build of this room had
    // them drawn, and the ball came back as three flat bands of floor, wall
    // and ceiling, which is the thing the colonnade exists to stop.
    out.extend(column_boxes(reaches).into_iter().map(|(box_, _)| box_));
    out.extend(
        lamps(reaches)
            .into_iter()
            .map(|at| Aabb::new(at - LAMP * 0.5, at + LAMP * 0.5)),
    );

    // the four walls, each standing on the floor slab's own edge, with the
    // bays' slots taken out of the two long ones
    let slots = slots(reaches);

    for (low, high) in [
        (
            vec3(room.min.x - THICK, UP, room.min.z - THICK),
            vec3(room.min.x, UP + TALL, room.max.z),
        ),
        (
            vec3(room.max.x, UP, room.min.z - THICK),
            vec3(room.max.x + THICK, UP + TALL, room.max.z),
        ),
        (
            vec3(room.min.x - THICK, UP, room.min.z - THICK),
            vec3(room.max.x + THICK, UP + TALL, room.min.z),
        ),
        (
            vec3(room.min.x - THICK, UP, room.max.z),
            vec3(room.max.x + THICK, UP + TALL, room.max.z + THICK),
        ),
    ] {
        let mut pieces = vec![Aabb::new(low, high)];

        for slot in slots.iter() {
            pieces = pieces
                .into_iter()
                .flat_map(|piece| crate::room::minus(piece, *slot))
                .collect();
        }

        out.extend(pieces);
    }

    // **No rail across the head of the stair any more.** There was one, in
    // two pieces with a gap to walk through, because the well was the room's
    // whole north end and the floor stopped at a nine metre cliff. The well
    // is a slot now: the only edges up here are the slot's own two sides and
    // they are what the balustrades stand on, so a rail across the width
    // would be a rail across the way out.
    out
}

/// The glazing in the slots, which is drawn and not solid: what stops you is
/// the sill, which is higher than anything here can ride.
///
/// **In the opening, since 2026-11-13.** It sat a little proud of the
/// building's skin for a day, because `Room::outside` sampled columns and
/// asked what was over each one, so it knew walls and did not know
/// openings and plastered straight over this. A pane set inside the
/// opening was a pane behind the plaster, which is how this was built
/// first and why the elevation came back blank.
///
/// That face reads the wall's own spans now and leaves the hole alone, so
/// the glazing goes where glazing goes: in the middle of the wall's
/// thickness, with a reveal either side of it.
pub const PANE_THICK: f32 = 0.04;

pub fn panes(reaches: f32) -> Vec<Aabb> {
    slots(reaches)
        .into_iter()
        .map(|slot| {
            let middle = (slot.min.x + slot.max.x) * 0.5;

            Aabb::new(
                vec3(middle - PANE_THICK * 0.5, slot.min.y, slot.min.z),
                vec3(middle + PANE_THICK * 0.5, slot.max.y, slot.max.z),
            )
        })
        .collect()
}

/// The lid over it.
pub fn lid(reaches: f32) -> Aabb {
    let room = inside(reaches);

    Aabb::new(
        vec3(room.min.x - THICK, room.max.y, room.min.z - THICK),
        vec3(room.max.x + THICK, room.max.y + THICK, room.max.z + THICK),
    )
}

/// The coffering on the lid's underside: how wide a rib is, how far it
/// hangs, and how far the panel between them is set up into the dark.
///
/// **`BEAM` is taken**, by the glazing's own frames a few hundred lines
/// down, so these say what they are for rather than what they are.
pub const COFFER_RIB: f32 = 0.22;
pub const COFFER_DOWN: f32 = 0.30;
pub const COFFER_SUNK: f32 = 0.05;
pub const COFFER_PANEL: f32 = 0.04;

/// The ribs across the lid and the panels between them.
///
/// **Coffered because the ball showed it.** The upper half of a sphere
/// reflects what is over it, and what was over this one was a single flat
/// untextured slab the length of the room: the top of the glass came back
/// as one smooth cap with nothing in it. A ceiling is the surface nobody
/// spends anything on, and this room is a colonnade with a sphere in the
/// middle of it, which is a room that wants one.
///
/// **On the colonnade's own bays, read off `frames` rather than counted
/// again.** A rib landing halfway along a bay is a ceiling belonging to a
/// different building from the columns holding it up, and a second count of
/// the same rhythm is the fault this project has written down under five
/// other names. `frames` puts a column at both ends of every bay, so each z
/// arrives twice and is taken once.
///
/// Across the width the ribs are at the bays' own pitch as well, so a
/// coffer comes out square rather than a long slot.
pub fn ceiling(reaches: f32) -> (Vec<crate::cellar::Timber>, Vec<crate::cellar::Timber>) {
    let room = inside(reaches);
    let face = room.max.y;

    let mut zs: Vec<f32> = Vec::new();

    for (at, _) in frames(reaches) {
        if !zs.iter().any(|one| (one - at.z).abs() < 1e-3) {
            zs.push(at.z);
        }
    }

    zs.sort_by(f32::total_cmp);

    let wide = room.max.x - room.min.x;
    let count = (wide / crate::mirrors::PITCH).round().max(1.0);
    let step = wide / count;
    let xs: Vec<f32> = (0..=count as usize)
        .map(|n| room.min.x + n as f32 * step)
        .collect();

    if zs.len() < 2 || xs.len() < 2 {
        return (Vec::new(), Vec::new());
    }

    let (from, to) = (zs[0], zs[zs.len() - 1]);
    let down = face - COFFER_DOWN * 0.5;
    let mut ribs = Vec::new();

    for z in &zs {
        ribs.push((
            vec3((room.min.x + room.max.x) * 0.5, down, *z),
            vec3(wide, COFFER_DOWN, COFFER_RIB),
        ));
    }

    for x in &xs {
        ribs.push((
            vec3(*x, down, (from + to) * 0.5),
            vec3(COFFER_RIB, COFFER_DOWN, to - from),
        ));
    }

    let mut panels = Vec::new();

    for pair in zs.windows(2) {
        for side in xs.windows(2) {
            panels.push((
                vec3(
                    (side[0] + side[1]) * 0.5,
                    face - COFFER_SUNK,
                    (pair[0] + pair[1]) * 0.5,
                ),
                vec3(
                    side[1] - side[0] - COFFER_RIB,
                    COFFER_PANEL,
                    pair[1] - pair[0] - COFFER_RIB,
                ),
            ));
        }
    }

    (ribs, panels)
}

/// Where the room stands over, which is the nook and nothing else.
#[cfg(test)]
pub fn over(reaches: f32) -> Aabb {
    let room = inside(reaches);

    Aabb::new(
        vec3(room.min.x - THICK, 0.0, room.min.z - THICK),
        vec3(room.max.x + THICK, UP, room.max.z + THICK),
    )
}

/// The wing's own footprint, walls and all, for the test that this room
/// stands over it and over nothing else.
#[cfg(test)]
pub fn the_wing(reaches: f32) -> Aabb {
    let room = inside(reaches);

    Aabb::new(
        vec3(room.min.x - THICK, 0.0, room.min.z - THICK),
        // north to the far face of the wall it shares with the nook, which
        // this room's own north wall stands on
        vec3(room.max.x + THICK, UP, room.max.z + THICK),
    )
}

/// How far from the ball a box has to be before the glass cannot show it.
///
/// **Because the tracer has a cap and the building has 635 boxes.** Spec
/// 0098 holds a thousand and twenty four, so the whole building fits, but
/// most of it is behind walls the first bounce never leaves. What the sphere
/// can show is what the room holds plus whatever is through the well, and
/// twenty-five metres reaches both with room to spare.
pub const SEES: f32 = 25.0;

/// What colour a box of the building is, asked once for the room and for the
/// glass both.
///
/// **By what the box is rather than by what room it is in.** Nothing in
/// `solid` says what it is made of, and a list that said so would be that
/// second account again. A flat box over your head is a ceiling, a flat one
/// under your feet is a floor, a tall thin one on a wall is a frame, and
/// everything else is the wall itself, which is what a room looks like from
/// inside a marble.
///
/// **One function for both, which the first build was not.** The drawing had
/// a frame's colour and the trace did not, so the colonnade was the wall's
/// own colour inside the glass and the ball came back as a flat grey disc.
/// The whole point of the room is that the frames read in it.
/// The pieces of this room whose colour no shape can tell.
///
/// **`colour` reads a box's shape, and that is right for a room of walls,
/// floors and columns.** It cannot tell timber from stone: the balustrade
/// is a run of upright boxes a column's width, so the glass showed Jake a
/// stone handrail over a timber one, and a tread is a tall slab, which that
/// function calls a wall.
///
/// **Not a second account.** The objection to a list of what things are
/// made of is that it drifts from the thing it describes. These boxes are
/// `guard` and `treads` themselves, asked by name, so there is nothing here
/// to drift.
pub fn named(reaches: f32) -> Vec<(Aabb, glam::Vec4)> {
    // **The blocks at a column's ends, which shape gets badly wrong.** An
    // abacus is a flat wide box over your head, which `colour` calls a
    // ceiling, so the glass put a dark slab on top of every column while
    // the room had a pale capital. The plinth under it came out as floor
    // for the same reason. Jake went up to the ball and said there is
    // something dark at the top.
    column_boxes(reaches)
        .into_iter()
        .filter(|(_, round)| !*round)
        .map(|(box_, _)| (box_, crate::aim::GLASS_TRIM))
        .chain(
            guard(reaches)
                .into_iter()
                .map(|box_| (box_, crate::aim::GLASS_STRING)),
        )
        .chain(
            treads(reaches)
                .into_iter()
                .map(|box_| (box_, crate::aim::GLASS_PIER)),
        )
        .chain(crate::plasma::named(reaches))
        .collect()
}

fn colour(box_: Aabb, named: &[(Aabb, glam::Vec4)], up: f32, since: f32, eye: Vec3) -> glam::Vec4 {
    if let Some((_, said)) = named.iter().find(|(one, _)| *one == box_) {
        return *said;
    }

    let size = box_.size();
    let flat = size.y < 0.5 && size.x.min(size.z) > 0.5;

    if (size - LAMP).abs().max_element() < 1e-3 {
        lit(since, eye)
    } else if size.y > 0.2 && size.x.max(size.z) <= FRAME_DEEP.max(FRAME_WIDE) + ABACUS_OUT * 2.0 {
        // **A column is a stack of short bands now, not one tall box.** The
        // height this asked for was a metre, which was right while a shaft
        // was one box and calls every band of a turned one a wall.
        crate::aim::GLASS_PIER
    } else if flat && box_.center().y > up {
        crate::aim::GLASS_CEIL
    } else if flat {
        crate::aim::GLASS_FLOOR
    } else {
        crate::aim::GLASS_WALL
    }
}

/// The lights on the flight, as the middle of each sconce bowl.
///
/// **The stair had none and was not meant to.** It climbed under the nook's
/// own ceiling, so it borrowed a pendant from the grid up there, and spec
/// 0064 then cut that ceiling away for the well: the pendant was left
/// hanging from nothing in the middle of the flight and the flight was left
/// dark when it went. A stair that borrows its light from the room it leaves
/// is dark halfway up whatever is done to either room.
///
/// Two of them, a third and two thirds of the way up. One at the bottom
/// leaves the top dark and one at the top is a light you climb toward, and
/// what a flight wants is to be lit the whole way.
pub const SCONCE_WIDE: f32 = 0.34;
pub const SCONCE_LIT: f32 = 0.8;
pub const SCONCE_RANGE: f32 = 4.0;

pub fn stair_sconces(reaches: f32) -> Vec<Vec3> {
    // **On the newels, because there is no wall beside this flight.** The
    // first pair were bowls on the nook's north wall, which is where the
    // stair ran when it crossed the room. Down the middle it has open air
    // on both sides and the only thing standing at the right height is the
    // post at each end of it.
    //
    // **One on every post, which is four.** The first go put one at the
    // head and one at the foot on opposite sides, reasoning that the light
    // would cross the steps rather than run down them. Standing at the head
    // of the stair that is a lamp on one post and a bare post facing it,
    // and Jake asked why there was a light on the right and not on the
    // left. A pair of newels is a pair.
    //
    // **On the outer post of each flight, which is the corner posts and
    // four lamps still.** The stair turns back on itself, so there are
    // eight posts now and the inner pair at each end stands 0.14 apart
    // across the gap between the flights. A bowl is 0.34 across: lit on
    // every post, those two sat inside each other, which is what Jake saw
    // on 2026-11-17. The four that are left are the four corners of the
    // stairwell, which is where a lamp on a stair belongs anyway.
    let posts: Vec<Aabb> = SIDES
        .iter()
        .flat_map(|side| newels(reaches, *side))
        .collect();

    posts
        .iter()
        .map(|post| {
            vec3(
                post.center().x,
                post.max.y + SCONCE_WIDE * 0.3,
                post.center().z,
            )
        })
        .collect()
}

/// And the light in each, which is the bowl itself.
///
/// Off the sconces rather than worked out again, so there is no lamp up here
/// that is not in a fitting and nobody has to remember. The baths' pair is
/// what this copies.
pub fn stair_lamps(reaches: f32) -> Vec<Vec3> {
    stair_sconces(reaches)
        .into_iter()
        .map(|at| at + Vec3::Y * 0.04)
        .collect()
}

/// One column of the colonnade, turned.
///
/// **A box with two bands on it is a pier, and this room wanted a
/// colonnade.** Jake, 2026-11-12: *the room should be more ornate and
/// decorated.* The lathe has been in this building since the cellar's
/// barrels and it is what the difference is made of.
///
/// Tuscan, roughly: a torus at the foot, a shaft with a little entasis so
/// it is not a tube, a necking, and an echinus flaring out under the
/// abacus. The square blocks at either end are boxes, because an abacus and
/// a plinth are square and a lathe cannot be.
pub fn column_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(18, 30, |v| (v - 0.5, column_waist(v)))
}

/// How fat the column is at a given height, as a share of its widest.
///
/// **One account of the profile**, because the lathe is not the only thing
/// that needs it: spec 0098's tracer knows boxes and nothing else, so what
/// the sphere shows of a turned column is whatever boxes stand in for it.
/// Jake saw twelve flat piers in the glass while the room had a colonnade.
/// `column_boxes` samples this same curve.
pub fn column_waist(v: f32) -> f32 {
    if v < 0.035 {
        1.0
    } else if v < 0.07 {
        // the torus, falling into the shaft
        1.0 - 0.14 * ((v - 0.035) / 0.035)
    } else if v < 0.88 {
        // entasis: fattest a third of the way up and tapering away, so
        // the shaft reads as carried rather than extruded
        let along = (v - 0.07) / 0.81;
        0.86 + 0.03 * (along * std::f32::consts::PI).sin() - 0.14 * along
    } else if v < 0.9 {
        0.70
    } else if v < 0.965 {
        // the echinus
        0.70 + 0.32 * ((v - 0.9) / 0.065)
    } else {
        1.02
    }
}

/// The column as a body meets it and as the glass sees it: a stack of
/// boxes following the turned profile.
///
/// **Not one box the shaft's full width.** That is what was here, and in
/// the sphere it read as a flat pier with no base and no capital while the
/// room had a column with both. The bands are wide enough to hold the lathe
/// inside them, so nothing of the turning pokes out of what you walk into.
pub fn column_boxes(reaches: f32) -> Vec<(Aabb, bool)> {
    // **The profile's own joints, not an even slicing of its height.** Ten
    // equal bands put the necking and the echinus in one band together, and
    // a band is as wide as the widest thing in it, so the top of the shaft
    // came out as wide as its foot and the taper disappeared. Jake, looking
    // at the ball: the columns in the room have wider and thinner bases,
    // the reflection doesn't match.
    //
    // Cut where the lathe changes instead: the torus, five down the shaft,
    // the necking on its own, and the echinus. Same count of boxes, a
    // column instead of a tube.
    const BANDS: [(f32, f32); 8] = [
        (0.0, 0.07),
        (0.07, 0.23),
        (0.23, 0.39),
        (0.39, 0.56),
        (0.56, 0.72),
        (0.72, 0.88),
        (0.88, 0.9),
        (0.9, 1.0),
    ];

    frames(reaches)
        .into_iter()
        .flat_map(|(at, size)| {
            let low = at.y - size.y * 0.5;
            let tall = size.y - ABACUS * 2.0;
            let round = size.x.max(size.z);
            let blocks = [
                (low, low + ABACUS),
                (at.y + size.y * 0.5 - ABACUS, at.y + size.y * 0.5),
            ]
            .map(|(from, to)| {
                let half = (round + ABACUS_OUT * 2.0) * 0.5;

                Aabb::new(
                    vec3(at.x - half, from, at.z - half),
                    vec3(at.x + half, to, at.z + half),
                )
            });

            let shaft = BANDS.iter().copied().map(move |(from, to)| {
                // the widest the lathe gets anywhere in this band, so the
                // box holds it
                let widest = (0..=8)
                    .map(|k| column_waist(from + (to - from) * k as f32 / 8.0))
                    .fold(0.0f32, f32::max);
                let half = widest * round * 0.5;

                Aabb::new(
                    vec3(at.x - half, low + ABACUS + tall * from, at.z - half),
                    vec3(at.x + half, low + ABACUS + tall * to, at.z + half),
                )
            });

            // the blocks are square and the shaft is turned, which is what
            // the second of each pair says. The glass reads it; the walk
            // does not, because a round collider buys nothing a box does
            // not already give.
            let mut out: Vec<(Aabb, bool)> = blocks.iter().map(|one| (*one, false)).collect();

            out.extend(shaft.map(|one| (one, true)));
            out
        })
        .collect()
}

/// How much of a column's height the blocks at either end take.
pub const ABACUS: f32 = 0.11;
pub const ABACUS_OUT: f32 = 0.06;

/// One baluster, turned.
///
/// **A box would have been four more boxes in a room that is already boxes.**
/// The one thing this room has to do is give a sphere something with shape in
/// it to show, and fourteen square sticks are fourteen more rectangles. The
/// lathe is already here for the cellar's barrels and the people's limbs.
pub fn baluster_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(12, 26, |v| {
        let waist = if v < 0.07 {
            1.0
        } else if v < 0.13 {
            0.58
        } else if v < 0.44 {
            // the vase, fattest just over the foot and falling away
            0.96 - 0.5 * ((v - 0.13) / 0.31)
        } else if v < 0.88 {
            0.40
        } else if v < 0.94 {
            0.74
        } else {
            0.92
        };

        (v - 0.5, waist)
    })
}

/// The joinery on the open side of the flight.
///
/// The string and the rail are one box each, turned to the stair's pitch,
/// because a raked board is a raked board and a staircase of little boxes
/// pretending to be one is the thing this building keeps being told reads as
/// a painting of a thing.
///
/// What a body meets is `guard`, which is upright boxes, and those are not
/// drawn. Two accounts of one balustrade, which this project has a rule
/// about, and the rule's own test is whether they would still agree if one
/// requirement changed: they would not. A collider wants to be axis aligned
/// and a rail wants to be at the stair's angle, and that is two questions
/// with similar answers. So the rake is named once, in `rake`, and both of
/// them are set out from it.
pub fn draw_the_stair(
    scene: &mut Scene,
    reaches: f32,
    since: f32,
    eye: Vec3,
    place: Placed,
    meshes: Meshes,
    sconce: MeshId,
) {
    // **The three it wants come out of the set rather than one at a time.**
    // The hour needs a place to be asked from since spec 0136, and the
    // argument that carries it is the one that put this over the eight
    // clippy allows.
    let Meshes { cube, baluster, .. } = meshes;

    // **Set out in the room's own numbers and drawn `off` from them.**
    // Spec 0133 stands a copy of this room on its own layer, where it has
    // the same three coordinates and is turned end for end, and it is this
    // room: one list of pieces, drawn twice. Everything below
    // reads `reaches` as if it were at home, so a tread added here is a
    // tread on that stair and there is no second account to drift.
    let moved = |at: Vec3| Transform::at(place.of(at)).with_rotation(place.turn());

    // **Newel to newel, and not the rake plus a post's width.** A board
    // runs from the middle of one post to the middle of the other, which is
    // where joinery meets a post. The rake's own two ends are the bottom and
    // top nosings and neither is under a newel, so a board set out from the
    // rake overshoots at one end and falls short at the other. Jake's
    // picture of the stair head, 2026-11-12.
    for side in SIDES {
        let Rake {
            middle,
            turn,
            long,
            upright,
        } = raked(reaches, side, place);
        let posts = newels(reaches, side);
        // **A turned board's top edge is further from its middle than half
        // its depth, not nearer.** Two lines at the stair's pitch half a
        // depth apart square to the board are half a depth *divided by* the
        // cosine of that pitch apart measured straight up. Dropping the
        // string by a plain half depth put its top edge over the line the
        // balusters stand on and ate their feet; multiplying by the cosine,
        // which was the first guess at the fix, buried them twice as deep.
        for (up, deep, thick, colour) in [
            (
                STRING_OVER - STRING_DEEP * 0.5 / upright,
                STRING_DEEP,
                BALUSTRADE,
                crate::aim::GLASS_STRING,
            ),
            (
                HANDRAIL_UP,
                HANDRAIL,
                HANDRAIL * 1.4,
                crate::aim::GLASS_RAIL,
            ),
        ] {
            scene.push_material(
                cube,
                &moved(middle + Vec3::Y * up)
                    .with_rotation(turn)
                    .with_scale(vec3(thick, deep, long)),
                colour,
                crate::aim::MATTE,
            );
        }

        for post in posts {
            scene.push_material(
                cube,
                &moved(post.center()).with_scale(post.size()),
                crate::aim::GLASS_STRING,
                crate::aim::MATTE,
            );
            // the cap, which says a post ended rather than ran out
            let cap = 0.07;

            scene.push_material(
                cube,
                &moved(vec3(
                    post.center().x,
                    post.max.y - cap * 0.5,
                    post.center().z,
                ))
                .with_scale(vec3(NEWEL + 0.05, cap, NEWEL + 0.05)),
                crate::aim::GLASS_RAIL,
                crate::aim::MATTE,
            );
        }

        if let Some(baluster) = baluster {
            let tall = baluster_tall();

            for at in balusters(reaches, side) {
                scene.push_material(
                    baluster,
                    &moved(at + Vec3::Y * tall * 0.5).with_scale(vec3(BALUSTER, tall, BALUSTER)),
                    crate::aim::GLASS_BALUSTER,
                    crate::aim::MATTE,
                );
            }
        }
    }

    // and the level balustrade round the well, which is the same joinery
    // standing on the floor instead of on a rake. One handrail a run, and
    // balusters at the going, so the two read as one balustrade turning
    // the corner at the head.
    for run in &level_rails(reaches) {
        let (along, long) = run_along(run);
        let across = Vec3::X + Vec3::Z - along;
        let middle = run.center();
        let tall = RAIL_UP - HANDRAIL * 0.5;

        scene.push_material(
            cube,
            &moved(vec3(middle.x, run.max.y - HANDRAIL * 0.5, middle.z))
                .with_scale(along * long + across * (HANDRAIL * 1.4) + Vec3::Y * HANDRAIL),
            crate::aim::GLASS_RAIL,
            crate::aim::MATTE,
        );

        if let Some(baluster) = baluster {
            let gap = crate::cellar::TREAD;
            let count = (long / gap).floor().max(1.0);
            let from = middle - along * (count * gap * 0.5);

            for n in 0..=count as u32 {
                let at = from + along * (n as f32 * gap);

                scene.push_material(
                    baluster,
                    &moved(vec3(at.x, run.min.y + tall * 0.5, at.z))
                        .with_scale(vec3(BALUSTER, tall, BALUSTER)),
                    crate::aim::GLASS_BALUSTER,
                    crate::aim::MATTE,
                );
            }
        }
    }

    // the steps, in the stair's own stone.
    //
    // **Not through `colour`, which reads a box's shape.** A step drawn a
    // step thick is flat and wide, which that function calls a floor, so the
    // whole underside of the flight came out the glass room's navy and hung
    // over the nook's toy tables as a dark wedge. A stair is masonry and the
    // nosings on it are already this stone.
    for board in tread_boards(reaches) {
        scene.push_material(
            cube,
            &moved(board.center()).with_scale(board.size()),
            crate::aim::GLASS_PIER,
            crate::aim::MATTE,
        );
    }

    // the bowls on the newel caps, which are this flight's only light
    for at in stair_sconces(reaches) {
        scene.push_material(
            sconce,
            &moved(at).with_scale(Vec3::splat(SCONCE_WIDE)),
            lit_sconce(since, eye),
            crate::aim::VOID,
        );
    }

    for nosing in nosings(reaches) {
        scene.push_material(
            cube,
            &moved(nosing.center()).with_scale(nosing.size()),
            crate::aim::GLASS_PIER,
            crate::aim::MATTE,
        );
    }
}

/// How deep a base or a capital is, how far it stands out from the shaft,
/// and the bead that necks the two together.
pub const CAP: f32 = 0.16;
pub const BEAD_OUT: f32 = 0.025;

/// How proud of the floor the border and the panel are laid, and how wide
/// the margin between them is.
pub const LAID: f32 = 0.025;
pub const MARGIN: f32 = 0.34;

/// How far the skirting stands off the wall and how high it runs.
pub const SKIRT: f32 = 0.06;
pub const SKIRT_UP: f32 = 0.22;

fn middle_x(room: Aabb) -> f32 {
    (room.min.x + room.max.x) * 0.5
}

fn middle_z(room: Aabb) -> f32 {
    (room.min.z + room.max.z) * 0.5
}

/// How deep the beams across the ceiling are and how far they come down.
pub const BEAM: f32 = 0.2;
pub const BEAM_DOWN: f32 = 0.16;

/// What makes the room worked stone rather than a box with boxes in it.
///
/// **Everything here is drawn and nothing is walked.** A base is a hand's
/// breadth of overhang at ankle height and a capital is over your head, so
/// neither is a thing a body meets; what a body meets is the shaft, which is
/// already in `solid` and already what the glass traces. Adding them to the
/// walk would be a ring of ledges round every column for no gain.
pub fn draw_the_room(
    scene: &mut Scene,
    reaches: f32,
    place: Placed,
    cube: MeshId,
    column: Option<MeshId>,
) {
    // **Set out in the room's own numbers and drawn `off` from them.**
    // Spec 0133 stands a copy of this room on its own layer, where it has
    // the same three coordinates and is turned end for end, and it is this
    // room: one list of pieces, drawn twice. Everything below
    // reads `reaches` as if it were at home, so a tread added here is a
    // tread on that stair and there is no second account to drift.
    let moved = |at: Vec3| Transform::at(place.of(at)).with_rotation(place.turn());

    let room = inside(reaches);
    // **The border stops at the stairwell rather than running over it.** It
    // is laid between the two colonnades and the slot is between them too,
    // so a border run the room's whole length would be a rug over a hole.
    let floor = Aabb::new(
        vec3(room.min.x, UP, room.min.z),
        vec3(room.max.x, UP, well(reaches).min.z - 0.3),
    );

    // the floor, as a border with a panel laid on it. Proud and not sunk:
    // a border cut into a floor is two faces in one plane, which is the
    // fault this building has made four times.
    let inner = (
        room.min.x + FRAME_IN + FRAME_DEEP * 0.5 + 0.1,
        room.max.x - FRAME_IN - FRAME_DEEP * 0.5 - 0.1,
    );

    for (shrink, up, colour) in [
        (0.0, LAID, crate::aim::GLASS_BORDER),
        (MARGIN, LAID * 2.0, crate::aim::GLASS_PANEL),
    ] {
        let low = vec3(inner.0 + shrink, UP, floor.min.z + 0.5 + shrink);
        let high = vec3(inner.1 - shrink, UP + up, floor.max.z - 0.5 - shrink);
        let box_ = Aabb::new(low, high);

        scene.push_material(
            cube,
            &moved(box_.center()).with_scale(box_.size()),
            colour,
            crate::aim::MATTE,
        );
    }

    // a turned column on every one of the colonnade's places, with a square
    // block at each end of it.
    //
    // **The box in `frames` is what a body walks into and what the glass
    // traces; this is what you look at.** The same split the stair's
    // balustrade and the plinth are drawn under. A lathe cannot be traced
    // by spec 0098, which knows boxes, and a box is what the sphere needs
    // to find anyway: what it reads is the rhythm of something standing out
    // from the wall, and the turning is for the eye in the room.
    for (at, size) in frames(reaches) {
        let low = at.y - size.y * 0.5;
        let high = at.y + size.y * 0.5;

        for middle in [low + ABACUS * 0.5, high - ABACUS * 0.5] {
            let round = size.x.max(size.z);

            scene.push_material(
                cube,
                &moved(vec3(at.x, middle, at.z)).with_scale(vec3(
                    round + ABACUS_OUT * 2.0,
                    ABACUS,
                    round + ABACUS_OUT * 2.0,
                )),
                crate::aim::GLASS_TRIM,
                crate::aim::MATTE,
            );
        }

        if let Some(column) = column {
            let tall = size.y - ABACUS * 2.0;

            scene.push_material(
                column,
                &moved(vec3(at.x, at.y, at.z)).with_scale(vec3(
                    size.x.max(size.z),
                    tall,
                    size.x.max(size.z),
                )),
                crate::aim::GLASS_PIER,
                // **No highlight at all on a turned shaft.** A point lamp
                // on a vertical cylinder puts its highlight where the
                // normals are squarest to it, which is a horizontal band at
                // the lamp's own height, running across every column at
                // once. The lamp is behind the column that wears it, so it
                // reads as a bright smear with nothing to account for it:
                // Jake asked what the streak was, and it was this.
                //
                // The garden's ground has the same note for the same
                // reason. Stone is not polished.
                crate::aim::VOID,
            );
        }
    }

    // **A frame round every bay, which is four pieces and not one.**
    //
    // The first go was one slab the size of the opening and a margin, stood
    // a bead proud of the wall. That is not a frame, it is a panel over the
    // window: edge on down the room it read as a bright horizontal streak
    // at the slot's own height, on both walls at once, and Jake asked what
    // the light with no source was. It was this.
    for slot in slots(reaches) {
        let west = slot.center().x < (room.min.x + room.max.x) * 0.5;
        let face = if west { room.min.x } else { room.max.x };
        let out = if west { BEAD_OUT } else { -BEAD_OUT };
        let at = vec3(face + out * 0.5, slot.center().y, slot.center().z);
        let (tall, wide) = (slot.size().y, slot.size().z);

        for (middle, size) in [
            // the head and the sill
            (
                vec3(at.x, at.y + (tall + CAP) * 0.5, at.z),
                vec3(BEAD_OUT.abs(), CAP, wide + CAP * 2.0),
            ),
            (
                vec3(at.x, at.y - (tall + CAP) * 0.5, at.z),
                vec3(BEAD_OUT.abs(), CAP, wide + CAP * 2.0),
            ),
            // and a jamb each side
            (
                vec3(at.x, at.y, at.z + (wide + CAP) * 0.5),
                vec3(BEAD_OUT.abs(), tall, CAP),
            ),
            (
                vec3(at.x, at.y, at.z - (wide + CAP) * 0.5),
                vec3(BEAD_OUT.abs(), tall, CAP),
            ),
        ] {
            scene.push_material(
                cube,
                &moved(middle).with_scale(size),
                crate::aim::GLASS_TRIM,
                crate::aim::MATTE,
            );
        }
    }

    // and a beam over every bay, on the colonnade's own pitch. The ceiling
    // is the largest flat thing in any view of this room after the floor
    // and it was one dark slab.
    let mut along: Vec<f32> = frames(reaches).into_iter().map(|(at, _)| at.z).collect();

    along.sort_by(|a, b| a.partial_cmp(b).unwrap());
    along.dedup_by(|a, b| (*a - *b).abs() < 1e-3);

    for z in along {
        scene.push_material(
            cube,
            &moved(vec3(
                (room.min.x + room.max.x) * 0.5,
                room.max.y - BEAM_DOWN * 0.5,
                z,
            ))
            .with_scale(vec3(room.max.x - room.min.x, BEAM_DOWN, BEAM)),
            crate::aim::GLASS_TRIM,
            crate::aim::MATTE,
        );
    }

    // and ribs the other way, which is what turns a run of beams into
    // coffers. Beams one way alone are stripes.
    //
    // On the colonnade's lines and the room's middle, so the ceiling is
    // divided by what is standing under it rather than by a spacing of its
    // own: three ribs make four rows of coffers across a room nine metres
    // wide.
    for x in [
        room.min.x + FRAME_IN,
        (room.min.x + room.max.x) * 0.5,
        room.max.x - FRAME_IN,
    ] {
        scene.push_material(
            cube,
            &moved(vec3(
                x,
                room.max.y - BEAM_DOWN * 0.5,
                (room.min.z + room.max.z) * 0.5,
            ))
            .with_scale(vec3(BEAM, BEAM_DOWN, room.max.z - room.min.z)),
            crate::aim::GLASS_TRIM,
            crate::aim::MATTE,
        );
    }

    // a skirting where the wall meets the floor, which every other room in
    // this building has and this one did not
    for (at, size) in [
        (
            vec3(
                room.min.x + SKIRT * 0.5,
                UP + SKIRT_UP * 0.5,
                middle_z(room),
            ),
            vec3(SKIRT, SKIRT_UP, room.max.z - room.min.z),
        ),
        (
            vec3(
                room.max.x - SKIRT * 0.5,
                UP + SKIRT_UP * 0.5,
                middle_z(room),
            ),
            vec3(SKIRT, SKIRT_UP, room.max.z - room.min.z),
        ),
        (
            vec3(
                middle_x(room),
                UP + SKIRT_UP * 0.5,
                room.min.z + SKIRT * 0.5,
            ),
            vec3(room.max.x - room.min.x, SKIRT_UP, SKIRT),
        ),
        (
            vec3(
                middle_x(room),
                UP + SKIRT_UP * 0.5,
                room.max.z - SKIRT * 0.5,
            ),
            vec3(room.max.x - room.min.x, SKIRT_UP, SKIRT),
        ),
    ] {
        scene.push_material(
            cube,
            &moved(at).with_scale(size),
            crate::aim::GLASS_TRIM,
            crate::aim::MATTE,
        );
    }

    for (piece, colour) in plinth_pieces(reaches) {
        scene.push_material(
            cube,
            &moved(piece.center()).with_scale(piece.size()),
            colour,
            crate::aim::MATTE,
        );
    }
}

/// The plinth as it is drawn: a base, a die and a cap, with what each is.
///
/// **The die stops short of the cap rather than running up to it.** The
/// first go laid the mouldings round the plinth's own box and left the two
/// topping out at the same height, which is two faces in one plane with both
/// on show. Jake's picture of the ball on its plinth came back with a patch
/// of blocky squares on top where they were fighting, and it read as a
/// shadow.
///
/// Named rather than built where it is pushed, so the engine's own coplanar
/// check can be pointed at it. The box in `plinth` is what a body walks into
/// and what the ball stands on, and it is not this.
pub fn plinth_pieces(reaches: f32) -> Vec<(Aabb, glam::Vec4)> {
    plinth_courses(plinth(reaches))
}

/// The same courses on any die, which is what spec 0122's pedestal reads.
///
/// **Takes the box rather than the room.** There are two plinths in here now,
/// the ball's and the globe's, and how a plinth in this room is cut is one
/// question. Written twice they would be two lists of one thing, which is the
/// fault under most of the others in this building.
///
/// **And the oversails are a share of the die, not metres.** They were 0.13,
/// 0.08, 0.11 and 0.06, written when there was one plinth in here and it was
/// 0.9 across. On a die of 0.52 the same metres are half again as much
/// oversail and what they drew was a base wider than the thing standing on
/// it. Divided by `PLINTH`, so the ball's own plinth is the course it has
/// always been.
pub fn plinth_courses(die: Aabb) -> Vec<(Aabb, glam::Vec4)> {
    let wide = die.size().x;
    let at = die.center();

    [
        (
            die.min.y,
            die.min.y + 0.1,
            0.13 / PLINTH,
            crate::aim::GLASS_TRIM,
        ),
        (
            die.min.y + 0.1,
            die.min.y + 0.16,
            0.08 / PLINTH,
            crate::aim::GLASS_TRIM,
        ),
        (die.min.y + 0.16, die.max.y - 0.14, 0.0, crate::aim::STAND),
        (
            die.max.y - 0.14,
            die.max.y - 0.05,
            0.11 / PLINTH,
            crate::aim::GLASS_TRIM,
        ),
        (
            die.max.y - 0.05,
            die.max.y,
            0.06 / PLINTH,
            crate::aim::GLASS_TRIM,
        ),
    ]
    .iter()
    .copied()
    .map(|(from, to, out, colour)| {
        let half = wide * (1.0 + out * 2.0) * 0.5;

        (
            Aabb::new(
                vec3(at.x - half, from, at.z - half),
                vec3(at.x + half, to, at.z + half),
            ),
            colour,
        )
    })
    .collect()
}

/// The boxes of [`solid`] this room draws as something else, which the loop
/// over `solid` has to leave alone.
///
/// **A list rather than a line of `&&`s, because leaving one off is
/// invisible.** Spec 0122's pedestal went into `solid` and nobody added it
/// here, so the room drew its box as a plain cube and `plasma::draw` drew its
/// courses over it: the die's sides landed exactly on the cube's, which is
/// two exposed faces in one plane and the eighth time in this building. What
/// it looks like is a checkerboard of lit and shadowed squares, which reads
/// like a coarse shadow map and is not one.
///
/// The colonnade is not in here because whether it is drawn as a lathe
/// depends on whether the lathe has been uploaded yet, and that is the one
/// thing on this list that is not a fact about the room.
pub fn drawn_otherwise(reaches: f32) -> Vec<Aabb> {
    let mut out = vec![plinth(reaches)];

    out.extend(guard(reaches));
    out.extend(level_rails(reaches));
    out.extend(treads(reaches));
    out.extend(crate::plasma::solid(reaches));

    out
}

/// Draws the room, and the ball in it.
/// What this room is drawn out of.
///
/// **One thing rather than six arguments.** The room gained a turned
/// baluster, a sconce bowl and a turned column in one afternoon and the
/// draw ran past what clippy will take, which is the right moment to stop
/// adding parameters. Each is an option because a mesh is only there once
/// the renderer has it.
/// Where a drawing of this room stands in the world.
///
/// **Because spec 0133's copy is turned end for end, not slid sideways.**
/// It was slid: every box offset, which puts the copy's stairwell at the
/// same end of the room as this one's. You walk from the stair to the ball,
/// so the stair is behind you, and it was still behind you on the far side.
/// A half turn of the camera on arrival fixed that and bought a worse
/// thing. Jake, having watched it through a black frame and seen it
/// anyway: why is a turn/rotation necessary.
///
/// It is not. Turn the room instead and the stair is where you are already
/// looking, with nothing rotating at any point.
///
/// **Its own inverse while `shift.y` is nought**, which is the whole of why
/// one of these serves both ways across: `of(of(p))` gives back `p`, so the
/// way home is the way out read again.
#[derive(Clone, Copy)]
pub struct Placed {
    /// Whether the room stands end for end from the way it was built: half
    /// a turn about a vertical axis, which is the only turn this wants.
    pub turned: bool,
    /// Where the room's own origin lands. Under a turn this is twice the
    /// axis rather than a distance, which is what makes `of` a reflection.
    pub shift: Vec3,
}

impl Placed {
    /// The room where it was built, which is what spec 0064 wants.
    pub fn home() -> Self {
        Placed {
            turned: false,
            shift: Vec3::ZERO,
        }
    }

    /// A point of the room, in the world.
    pub fn of(self, at: Vec3) -> Vec3 {
        match self.turned {
            true => vec3(
                self.shift.x - at.x,
                at.y + self.shift.y,
                self.shift.z - at.z,
            ),
            false => at + self.shift,
        }
    }

    /// And a box of it.
    ///
    /// **Still a box.** A half turn about a vertical axis takes an
    /// axis-aligned box to an axis-aligned box; what it does is swap which
    /// corner is which, so the two are sorted again rather than trusted.
    pub fn box_of(self, box_: Aabb) -> Aabb {
        let (a, b) = (self.of(box_.min), self.of(box_.max));

        Aabb::new(a.min(b), a.max(b))
    }

    /// Which way a mesh drawn under it faces.
    ///
    /// Nothing for most of what is here, every box and every turned shaft
    /// being its own half turn already, and not nothing for the rest.
    pub fn turn(self) -> glam::Quat {
        match self.turned {
            true => glam::Quat::from_rotation_y(std::f32::consts::PI),
            false => glam::Quat::IDENTITY,
        }
    }
}

/// What the ball is doing while spec 0133's crossing runs.
///
/// **Three numbers and not three parameters.** `draw` is already at the
/// count clippy will take, and these three always move together: they are
/// one gesture read three ways, which is what a struct is for.
#[derive(Clone, Copy)]
pub struct Fold {
    /// What the glass bends by. At or under nought it is a mirror.
    pub index: f32,
    /// How much wider than its rest size the ball is drawn.
    pub swell: f32,
    /// How far the glass has stopped passing the room, nought to one.
    pub dark: f32,
}

#[derive(Clone, Copy)]
pub struct Meshes {
    pub cube: MeshId,
    pub sphere: Option<MeshId>,
    pub baluster: Option<MeshId>,
    pub sconce: Option<MeshId>,
    pub column: Option<MeshId>,
}

/// How a board lying on the stair's rake is set: where its middle is in
/// the room, which way it is turned in the world, and how long it runs.
///
/// **Newel to newel, and not the rake plus a post's width.** A board runs
/// from the middle of one post to the middle of the other, which is where
/// joinery meets a post. The rake's own two ends are the bottom and top
/// nosings and neither is under a newel, so a board set out from the rake
/// overshoots at one end and falls short at the other. Jake's picture of
/// the stair head, 2026-11-12.
///
/// **The room's own turn is in the answer.** The flight runs along z and
/// climbs in y, so a board on it turns about x, the box's own length
/// being its z. Spec 0133 then stands a copy of this room end for end and
/// `draw` carries that as a rotation on the transform, which setting the
/// rake alone threw away: on that copy the string and the handrail
/// climbed against their own stair while the newels and the balusters,
/// which only ever scale, stood right. Jake, on the Elysium shore looking
/// up at it: *the rails here go the wrong way.*
///
/// **One account, since the test needs it too.** The rake and the turn
/// were worked out inside `draw`, where nothing but a picture could see
/// them.
pub fn raked(reaches: f32, side: f32, place: Placed) -> Rake {
    let posts = newels(reaches, side);
    let low = rake_at(reaches, side, posts[0].center().z);
    let high = rake_at(reaches, side, posts[1].center().z);
    let run = high - low;
    let long = (run.y * run.y + run.z * run.z).sqrt();

    Rake {
        middle: (low + high) * 0.5,
        turn: place.turn() * glam::Quat::from_rotation_x((-run.y).atan2(run.z)),
        long,
        upright: run.z.abs() / long,
    }
}

/// A board on the rake: see [`raked`].
#[derive(Clone, Copy)]
pub struct Rake {
    /// Its middle, in the room's own numbers.
    pub middle: Vec3,
    /// Which way it is turned, in the world.
    pub turn: glam::Quat,
    /// How far it runs, newel to newel.
    pub long: f32,
    /// The cosine of the stair's pitch, which is what a depth measured
    /// square to the board has to be divided by to be a height.
    pub upright: f32,
}

/// Draws the room, with the ball at whatever index it is holding.
///
/// **The index is handed in rather than read.** It is [`INDEX`] standing
/// still, and spec 0133 winds it off that while somebody is pushing into
/// the glass: an index at or under nought is a mirror and a positive one
/// bends what is behind it, so winding between them is the room letting go
/// of its reflection and swallowing the one in front of it. Nothing else
/// in here cares what it is.
pub fn draw(
    scene: &mut Scene,
    reaches: f32,
    since: f32,
    eye: Vec3,
    fold: Fold,
    place: Placed,
    meshes: Meshes,
) {
    let Meshes {
        cube,
        sphere,
        sconce,
        column,
        ..
    } = meshes;
    let Fold { index, swell, dark } = fold;
    // **Set out in the room's own numbers and drawn `off` from them.**
    // Spec 0133 stands a copy of this room on its own layer, where it has
    // the same three coordinates and is turned end for end, and it is this
    // room: one list of pieces, drawn twice. Everything below
    // reads `reaches` as if it were at home, so a tread added here is a
    // tread on that stair and there is no second account to drift.
    let moved = |at: Vec3| Transform::at(place.of(at)).with_rotation(place.turn());

    // the balustrade stands in `solid` as upright boxes and is drawn as
    // joinery; the two plinths stand there as one box each and are drawn as a
    // base, a die and a cap. What is walked into here is not what is looked
    // at, and `drawn_otherwise` is the list of which.
    //
    // the colonnade stands in `solid` as boxes, for the walk and for the
    // glass, and is drawn as turned columns
    let shafts: Vec<Aabb> = column_boxes(reaches)
        .into_iter()
        .map(|(box_, _)| box_)
        .collect();
    let named = named(reaches);
    let otherwise = drawn_otherwise(reaches);

    for piece in solid(reaches)
        .into_iter()
        .chain([lid(reaches), cornice(reaches)])
        .filter(|piece| !otherwise.contains(piece) && !(column.is_some() && shafts.contains(piece)))
    {
        scene.push_material(
            cube,
            &moved(piece.center()).with_scale(piece.size()),
            colour(piece, &named, UP + TALL * 0.5, since, eye),
            crate::aim::MATTE,
        );
    }

    // the coffering under the lid, which is what the ball shows of it
    //
    // **Pushed after the lid and under it, never into it.** The panel sits
    // `COFFER_SUNK` below the lid's own face and the ribs hang lower still,
    // so no face of either shares a plane with the slab above: two exposed
    // faces in one plane is the fault this building has found seven times.
    {
        let (ribs, panels) = ceiling(reaches);

        for (at, size) in &panels {
            scene.push_material(
                cube,
                &moved(*at).with_scale(*size),
                crate::aim::GLASS_PIER,
                crate::aim::MATTE,
            );
        }

        for (at, size) in &ribs {
            scene.push_material(
                cube,
                &moved(*at).with_scale(*size),
                crate::aim::GLASS_TRIM,
                crate::aim::MATTE,
            );
        }
    }

    // and the glazing in the bays, which is what the room shows the field
    for pane in panes(reaches) {
        scene.push_material(
            cube,
            &moved(pane.center()).with_scale(pane.size()),
            lit(since, eye),
            crate::aim::VOID,
        );
    }

    draw_the_room(scene, reaches, place, cube, column);

    if let Some(sconce) = sconce {
        draw_the_stair(scene, reaches, since, eye, place, meshes, sconce);
    }

    let Some(sphere) = sphere else {
        return;
    };
    let (middle, across) = ball(reaches);

    scene.lens(
        sphere,
        // **Wider while it is swallowing you**, per `elysium::swelling`. At
        // rest `swell` is one and this is the ball on its plinth; walking
        // into it grows the sphere until it has closed over the eye, which
        // is what winding the index alone could not say.
        &moved(middle).with_scale(Vec3::splat(across * 2.0 * swell)),
        // **And the glass going out, which is what makes it a hole.** Per
        // `elysium::darkens`: the tint falls to `aim::HORIZON` as the fold
        // closes, so the room is bent and wrapped round you and then the
        // thing bending it stops passing any of it. Nought at rest, where
        // this is `silvered` exactly and the ball is a mirror with a room
        // in it.
        silvered(since).lerp(crate::aim::HORIZON, dark.clamp(0.0, 1.0)),
        index,
    );
}

/// What the glass multiplies the world it traces by.
///
/// **Because the tracer has no lamps.** Spec 0098's shader shades what a ray
/// meets with the ambient and the one directional light, which is the sun,
/// and this room is indoors where the sun does not reach and the light comes
/// from lamps. So the room inside the glass came back at the room's colours
/// times the ambient alone, which is a fifth of what the same wall reads as
/// outside the glass: the first build of this was a dark disc with a pale
/// rim and nothing in it.
///
/// **A flat multiplier was a fudge and it carried the world's own colour
/// with it.** The ambient the tracer shades by is `sky::filled`, which
/// is the sky's: at night it is three hundredths red against nine
/// hundredths blue, so everything the ball showed came back blue over a
/// room of warm stone. Jake saw that before he saw anything else about it.
///
/// It was divided out through `sky::gives_off` for an afternoon, which
/// is the move the sky, the moon and this room's own bays all make and was
/// the wrong one here. Dividing the fill out was standing in for the lamps,
/// and the tracer has the lamps now, per the engine's spec 0098: the room
/// inside the ball is lit by the same bays and newel lamps that light the
/// room outside it, with the same falloff. Kept on, the division counted
/// that light twice and the ball washed out to white.
///
/// So this is a plain tint again, and what a mirror is worth is the only
/// thing in it.
///
/// **And it is what the ball gives back face on, not everywhere.** The
/// engine's spec 0098 carries it to all of the light at a grazing angle
/// now, which is what makes a ball read as a ball: the rim is a bright ring
/// and the face is not. At ninety two hundredths there was no ring to see,
/// because there was nowhere left for the edge to climb to. This is the
/// number that sets how much of one there is.
pub const SILVER: f32 = 0.7;

pub fn silvered(_since: f32) -> glam::Vec4 {
    Vec3::splat(SILVER).extend(1.0)
}

/// What the glass bends light by.
///
/// Crown glass, which is what a paperweight is. **No dial**, per spec 0064:
/// an index on the arrow keys is the first thing anybody would reach for and
/// it is the mistake aleph is parked for.
pub const INDEX: f32 = MIRROR;

/// What the engine takes for a mirror rather than a lens, per its spec
/// 0098: an index at or under nought, which no glass has.
///
/// **The ball was a lens and read as a smear.** Jake, 2026-11-12: the
/// reflections aren't accurate, and the colour could look a lot more like a
/// mirror instead of the blue, which isn't accurate for the room either.
/// Both are the lens: it bends the room twice, turns it over and squeezes
/// it into a disc, and what fills most of a sphere's view in here is the
/// floor, so the disc came out the floor's own navy over a room of warm
/// stone. A mirror shows the room the right way up and in the colours it
/// actually has.
pub const MIRROR: f32 = -1.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0064: the coffering hangs under the lid and never into it.
    ///
    /// **Because two exposed faces in one plane fight**, and a panel laid on
    /// the slab rather than under it is exactly that. This building has
    /// found that fault seven times and every one of them was found by
    /// somebody walking the room and seeing it flicker.
    #[test]
    fn the_coffering_hangs_under_the_lid() {
        let reaches = reaches();
        let face = inside(reaches).max.y;
        let (ribs, panels) = ceiling(reaches);

        assert!(!ribs.is_empty() && !panels.is_empty(), "it coffers nothing");

        for (what, these) in [("a rib", &ribs), ("a panel", &panels)] {
            for (at, size) in these.iter() {
                let top = at.y + size.y * 0.5;

                assert!(
                    top <= face + 1e-4,
                    "{} reaches {} and the lid's face is at {}",
                    what,
                    top,
                    face
                );
                assert!(
                    top > face - COFFER_DOWN - 1e-3,
                    "{} hangs clear of the lid altogether, its top at {}",
                    what,
                    top
                );
            }
        }
    }

    /// Spec 0064: and a rib stands over every bay of the colonnade.
    ///
    /// The grid is read off `frames`, so this holds that it goes on being
    /// read off it. A ceiling counted again from a pitch of its own would
    /// pass every other test here and land its ribs halfway along the bays.
    #[test]
    fn a_rib_stands_over_every_bay() {
        let reaches = reaches();
        let (ribs, _) = ceiling(reaches);
        let wide = inside(reaches).max.x - inside(reaches).min.x;
        // the ribs that run across, which are the ones over the columns
        let across: Vec<f32> = ribs
            .iter()
            .filter(|(_, size)| (size.x - wide).abs() < 1e-3)
            .map(|(at, _)| at.z)
            .collect();

        for (at, _) in frames(reaches) {
            assert!(
                across.iter().any(|z| (z - at.z).abs() < 1e-3),
                "a column at z {} has no rib over it",
                at.z
            );
        }
    }

    /// And a coffer is a square rather than a slot.
    #[test]
    fn a_coffer_is_about_square() {
        let (_, panels) = ceiling(reaches());

        for (at, size) in panels.iter() {
            let long = size.x.max(size.z);
            let short = size.x.min(size.z);

            assert!(
                long / short < 1.6,
                "a panel at {:?} is {} by {}, which is a slot",
                at,
                size.x,
                size.z
            );
        }
    }

    /// Walks a body with the game's own `walk`, through the whole building,
    /// and says where it got to.
    ///
    /// The whole building and not this room's boxes: a walk that only knows
    /// one room walks through the wall it shares with the next.
    fn walked(from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let solid = crate::room::Room::of(crate::games()).solid();
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * crate::SPEED
            } else {
                Vec3::ZERO
            };
            let (next, fell) =
                crate::walk::walk(at, wish, falling, crate::RADIUS, step, &solid, true);

            at = next;
            falling = fell;
        }

        at
    }

    /// And a ray that leaves the glass and meets nothing comes back as the
    /// room's own ambient rather than as a hole.
    ///
    /// **Which is a question about the light and not about the shader.**
    /// Spec 0098's `shade` returns `tracing.ambient` on a miss, so what
    /// decides whether a miss is a hole is whether this room is ever handed
    /// a black ambient. `sky::filled` is never nought, for spec 0019's
    /// own reason, and this holds that where the glass depends on it.
    #[test]
    fn a_ray_that_hits_nothing_is_not_a_hole() {
        for n in 0..24 {
            let since = crate::sky::when(n as f32 / 24.0);
            let fill = crate::sky::filled(since, crate::world::standing());

            assert!(
                fill.min_element() > 0.01,
                "at hour {:.2} the fill is {:?}, which is a hole in the glass",
                crate::sky::hour(since),
                fill
            );
        }
    }

    /// Spec 0064: the building's skin leaves the bays open.
    ///
    /// **It plastered straight over them for a day.** `Room::outside`
    /// samples a column of each face and asks what is over the spot, which
    /// tells it where a wall is and nothing about where a hole in one is,
    /// so the elevation came back blank and the glazing had to stand proud
    /// of the skin to be seen at all. That face reads the wall's own spans
    /// now.
    ///
    /// Asked of the middle of each slot, because an edge is where the
    /// plaster is meant to stop and a test on an edge is a test on a
    /// rounding.
    #[test]
    fn the_skin_leaves_the_bays_open() {
        let room = crate::room::Room::of(crate::games());
        let faces = room.outside();

        for slot in slots(room.reaches) {
            let middle = slot.center();
            // **A face is a plane, and its plane stands at the wall's outer
            // face rather than in the middle of the wall.** Asked at the
            // slot's own middle this found nothing whatever the skin did,
            // and passed its own control. What it has to ask is whether a
            // face anywhere in the wall's thickness crosses the hole.
            let over = faces.iter().find(|(face, _)| {
                face.min.x >= slot.min.x - 0.01
                    && face.max.x <= slot.max.x + 0.01
                    && face.min.y < middle.y
                    && face.max.y > middle.y
                    && face.min.z < middle.z
                    && face.max.z > middle.z
            });

            assert!(
                over.is_none(),
                "the skin covers the bay at {:?}: {:?}",
                middle,
                over
            );
        }
    }

    /// Spec 0064: and the glazing stands in the opening rather than on it.
    #[test]
    fn the_glazing_is_in_the_opening() {
        let reaches = reaches();

        for (pane, slot) in panes(reaches).into_iter().zip(slots(reaches)) {
            assert!(
                pane.min.x >= slot.min.x - 1e-3 && pane.max.x <= slot.max.x + 1e-3,
                "a pane at {:?} is not inside its slot at {:?}",
                pane,
                slot
            );
        }
    }

    /// Spec 0064: one piece of the plinth draws its top, and only one.
    ///
    /// **Jake's picture of the ball on its plinth, 2026-11-12.** A patch of
    /// blocky squares on the top of it, which read as a shadow and was two
    /// surfaces fighting for the same pixels: the cap moulding was laid
    /// round the plinth's own box and both topped out at the same height.
    ///
    /// **The engine's own coplanar check cannot answer this one.** It was
    /// asked first, over the whole building the way `behind.rs` says to ask
    /// it, and it passed the broken version: that check throws out a face
    /// buried in another solid, and the die's top is inside the cap it
    /// fights. The rule holds for what you can see past and not for what is
    /// drawn, and both of these are drawn. So this asks the specific thing
    /// that broke instead of a general one.
    #[test]
    fn one_piece_of_the_plinth_draws_its_top() {
        let reaches = reaches();
        let top = plinth(reaches).max.y;
        let drawing: Vec<Aabb> = plinth_pieces(reaches)
            .into_iter()
            .map(|(box_, _)| box_)
            .filter(|box_| (box_.max.y - top).abs() < 1e-4)
            .collect();

        assert_eq!(
            drawing.len(),
            1,
            "{} pieces of the plinth top out at {:.2} and every one of them \
             is drawn, so they fight for the same pixels: {:?}",
            drawing.len(),
            top,
            drawing
        );
    }

    /// Spec 0064: the open side of the flight stops a body.
    ///
    /// **It was a three and a half metre drop with nothing on it.** You
    /// climbed fourteen steps beside a void with no rail, no string and
    /// nothing in the walk to say there was an edge. Walked rather than
    /// measured, because a rail that is tall enough and a rail a body
    /// actually stops against are two different claims and this project has
    /// been caught by the difference before.
    #[test]
    fn you_cannot_walk_off_the_side_of_the_flight() {
        let reaches = reaches();
        let steps = treads(reaches);

        // from the middle of a tread half way up, pushed hard at each side
        // in turn. Both sides, because a flight down the middle of a room is
        // open on both.
        for side in SIDES {
            let open = rake(reaches, side).0.x;

            for n in [3usize, 7, 11] {
                let tread = steps[n];
                let from = vec3(
                    (tread.min.x + tread.max.x) * 0.5,
                    tread.max.y + 0.2,
                    (tread.min.z + tread.max.z) * 0.5,
                );
                let at = walked(from, vec3(open + side * 4.0, from.y, from.z), 4.0);

                assert!(
                    (at.x - from.x).abs() < FLIGHT * 0.5,
                    "pushed at the {} side from tread {} a body ended at x {:.2}, \
                     past the balustrade at {:.2}",
                    if side < 0.0 { "west" } else { "east" },
                    n,
                    at.x,
                    open
                );
            }
        }
    }

    /// Spec 0064: and it costs the flight none of its width.
    ///
    /// `FLIGHT` is the nook's own passage, and this project's rule is 1.05
    /// clear anywhere somebody has to walk. A rail standing on the tread
    /// ends would have taken a hand's breadth off that for nothing: it
    /// stands outside the going instead, so every tread is as wide to walk
    /// as it ever was.
    #[test]
    fn the_balustrade_costs_the_flight_none_of_its_going() {
        let reaches = reaches();

        for post in guard(reaches) {
            for tread in treads(reaches) {
                let over = post.min.x < tread.max.x
                    && post.max.x > tread.min.x
                    && post.min.z < tread.max.z - 1e-4
                    && post.max.z > tread.min.z + 1e-4;

                assert!(
                    !over,
                    "a piece of the balustrade at {:?} stands on the tread at {:?}",
                    post, tread
                );
            }
        }
    }

    /// You can walk its length and all the way round the plinth.
    #[test]
    fn you_can_walk_round_it() {
        let reaches = reaches();
        let room = inside(reaches);
        let floor = well(reaches);
        let middle = middle(reaches);
        // the length of it, from the head of the stair to the far end, down
        // the aisle between the plinth and one row rather than through the
        // plinth, which is what the first go did
        let aisle = middle.x - PLINTH * 0.5 - crate::RADIUS - 0.5;
        let south = walked(
            vec3(aisle, UP + 0.2, floor.min.z - 1.0),
            vec3(aisle, UP, room.min.z),
            12.0,
        );

        assert!(
            south.z < room.min.z + 1.6,
            "walking the length ended at z {:.2} and the end is {:.2}",
            south.z,
            room.min.z
        );
        assert!(
            (south.y - UP).abs() < 0.3,
            "walking the length ended at y {:.2} rather than on the floor",
            south.y
        );

        // and round the pair of them, four corners in turn
        //
        // **Round the pair and not round the plinth alone, since spec 0122
        // stood a second stand 0.30 east of it.** This ran at `middle.x +
        // 1.3`, which is three centimetres off that stand's east face, so
        // the body walking it would have stood inside the thing. What the
        // claim was ever about is getting all the way round the exhibit,
        // and the exhibit is two things now.
        let pair = crate::plasma::solid(reaches)
            .into_iter()
            .fold(plinth(reaches), |all, one| all.union(&one));
        let out = crate::RADIUS + 0.4;
        let ring = [
            vec3(pair.min.x - out, UP + 0.2, pair.min.z - out),
            vec3(pair.max.x + out, UP + 0.2, pair.min.z - out),
            vec3(pair.max.x + out, UP + 0.2, pair.max.z + out),
            vec3(pair.min.x - out, UP + 0.2, pair.max.z + out),
        ];
        let mut at = ring[0];

        for corner in ring.iter().cycle().skip(1).take(4) {
            at = walked(at, *corner, 4.0);

            assert!(
                at.distance(*corner) < 0.8,
                "walking round it stopped {:.2} short of {:?}",
                at.distance(*corner),
                corner
            );
        }
    }

    /// Spec 0122: the stand beside the ball leaves the east lane walkable
    /// and stands close enough to the plinth to read as a pair.
    ///
    /// **Two bounds and not one, because the band between them is the bad
    /// answer.** A body is 0.9 across and wants 1.05 clear, and the room
    /// skill's other half is that 0.6 is a gap you can see through and
    /// cannot get to. The walk here is 5.85 between the colonnades with a
    /// 0.9 plinth in the middle of it, so there is no room to put a second
    /// one far enough away to walk between: it stands near enough to be one
    /// group instead.
    #[test]
    fn the_pedestal_leaves_the_walk_open() {
        let reaches = reaches();
        let die = plinth(reaches);

        for side in 0..crate::plasma::SIDES.len() {
            let out = crate::plasma::SIDES[side];
            let stands = crate::plasma::pedestal(reaches, side);
            let gap = if out > 0.0 {
                stands.min.x - die.max.x
            } else {
                die.min.x - stands.max.x
            };

            assert!(
                gap > 0.0 && gap < 0.6,
                "the two stand {:.2} apart, which is a slot rather than a pair",
                gap
            );

            // the colonnade on that side, which is what the lane past it
            // runs between: the nearest column face lying that way
            let face = if out > 0.0 {
                stands.max.x
            } else {
                stands.min.x
            };
            let lane = frames(reaches)
                .into_iter()
                .map(|(at, size)| ((at.x - out * size.x * 0.5) - face) * out)
                .filter(|gap| *gap > 0.0)
                .fold(f32::MAX, f32::min);

            assert!(
                lane >= crate::back::CLEAR,
                "the lane past it is {:.2} and a body wants {:.2}",
                lane,
                crate::back::CLEAR
            );

            // and it walks, which is the thing a measurement cannot say
            let down = face + out * lane * 0.5;
            let to = vec3(down, UP, stands.max.z + 3.0);
            let at = walked(vec3(down, UP + 0.2, stands.min.z - 3.0), to, 6.0);

            assert!(
                at.distance(to) < 0.8,
                "walking the lane stopped {:.2} short of {:?}",
                at.distance(to),
                to
            );
        }
    }

    /// The plinth has the room's length behind it from either end of the
    /// walk, and stands against neither.
    ///
    /// **Which is the whole of what the spike found.** A sphere shows what is
    /// behind it, so a plinth at an end wall puts the room's length behind
    /// your eye.
    ///
    /// **The bar came down from five metres to four, 2026-11-12, and that is
    /// worth defending.** It was five when the room was a plain box and the
    /// ball could stand in the middle of sixteen metres. The stair runs down
    /// the middle of the room now and takes four and a half of them, so the
    /// ball cannot be in the middle: it stands in the middle of the floor
    /// the stair arrives at, and that floor is eight and a half long. Five
    /// each way is not available at any position, and buying it back would
    /// mean leaving a metre and a half of nook in front of the bottom tread,
    /// which is the fault this move was made to fix.
    ///
    /// **Measured to the room's own ends and not to the well.** The well was
    /// the room's north end once and the floor stopped at it; it is a slot
    /// in the middle now and the walls, the colonnade and the ceiling run
    /// past it, so what is behind the ball from the south is the whole room
    /// and not the floor's edge.
    #[test]
    fn the_sphere_has_length_behind_it_either_way() {
        let reaches = reaches();
        let room = inside(reaches);
        let (ball, _) = ball(reaches);
        let south = ball.z - room.min.z;
        let north = room.max.z - ball.z;

        assert!(
            south.min(north) > 4.0,
            "the shorter way to an end is {:.2} metres",
            south.min(north)
        );
        assert!(
            south > PLINTH && north > PLINTH,
            "the ball stands against an end: {:.2} and {:.2}",
            south,
            north
        );
    }

    /// The frames run the room's length at the corridor's own pitch.
    #[test]
    fn the_room_is_a_colonnade() {
        let reaches = reaches();
        let frames = frames(reaches);
        let room = inside(reaches);

        assert!(
            frames.len() >= 14,
            "{} frames is not a colonnade",
            frames.len()
        );

        // one on each side of every bay, and the bays at the pitch
        let middle = (room.min.x + room.max.x) * 0.5;
        let mut west: Vec<f32> = frames
            .iter()
            .filter(|(at, _)| at.x < middle)
            .map(|(at, _)| at.z)
            .collect();

        west.sort_by(|a, b| a.partial_cmp(b).unwrap());

        assert_eq!(west.len() * 2, frames.len(), "the two sides do not match");

        for pair in west.windows(2) {
            assert!(
                (pair[1] - pair[0] - crate::mirrors::PITCH).abs() < 1e-3,
                "two frames are {:.3} apart and the pitch is {:.3}",
                pair[1] - pair[0],
                crate::mirrors::PITCH
            );
        }
    }

    /// The stair's foot is inside the nook's end wall and its head is clear
    /// of the garden's way.
    ///
    /// **Spec 0037 measured this chain and found 0.40 missing.** It assumed a
    /// flight running north; this one runs across the nook, so nothing of it
    /// is north of the end wall at all.
    #[test]
    fn the_stair_fits_the_wing() {
        let reaches = reaches();
        let wing = the_wing(reaches);
        let treads = treads(reaches);

        for (n, tread) in treads.iter().enumerate() {
            assert!(
                tread.min.x >= wing.min.x && tread.max.x <= wing.max.x,
                "tread {} runs from {:.2} to {:.2} and the wing is {:.2} to {:.2}",
                n,
                tread.min.x,
                tread.max.x,
                wing.min.x,
                wing.max.x
            );
            assert!(
                tread.min.z >= wing.min.z,
                "tread {} reaches z {:.2} and the wing ends at {:.2}",
                n,
                tread.min.z,
                wing.min.z
            );
        }

        let top = treads.last().expect("a flight has treads");

        assert!(
            (top.max.y - UP).abs() < 1e-3,
            "the flight arrives at {:.3} and the floor is at {:.3}",
            top.max.y,
            UP
        );
    }

    /// And you walk in, through the wall, up the stair and out at the top.
    ///
    /// **This is the walk spec 0114 exists for.** You come into the nook at
    /// its south-east corner, walk down the library to the way through its
    /// end wall, and climb straight south. Walked as three legs, because a
    /// body pointed at the stair head from the nook's doorway cuts the
    /// corner into the wall beside the opening.
    #[test]
    fn you_walk_in_and_walk_up() {
        let reaches = reaches();
        let foot = stair_foot(reaches);
        let head = stair_head(reaches);
        let (at, size) = crate::room::nook_floor(reaches);
        // inside the gap in the hall's wall, which is the nook's own south
        // east corner: `room::NOOK_DOOR` is where that gap stops
        let way_in = vec3(
            at.x + size.x * 0.5 - crate::RADIUS - 0.4,
            0.2,
            -reaches + crate::room::NOOK_DOOR - 1.0,
        );

        let lined_up = walked(way_in, vec3(foot.x, 0.0, foot.z + 1.6), 9.0);
        let up = walked(lined_up, vec3(head.x, head.y, head.z), 10.0);

        assert!(
            (lined_up.y).abs() < 0.3,
            "walking in from {:?} ended at y {:.2} rather than on the nook's floor",
            way_in,
            lined_up.y
        );
        assert!(
            (up.y - UP).abs() < 0.3,
            "the climb ended at {:?}, which is {:.2} up rather than {:.2}",
            up,
            up.y,
            UP
        );
    }

    /// And the stair is out of the library, per spec 0114.
    ///
    /// **Six walks in one night failed to place it inside the nook**, and
    /// the reason is arithmetic: a straight flight that lands you facing
    /// the sphere climbs towards it, so its head is on the far side of the
    /// room from the sphere; the sphere stands four metres off an end wall;
    /// and the nook is sixteen long. Those three put the flight in the
    /// middle of the library whichever way it faces.
    ///
    /// So nothing of it is north of the wall the two rooms share. The
    /// bottom tread is on that wall's own line and everything else is south
    /// of it.
    #[test]
    fn the_stair_is_out_of_the_library() {
        let reaches = reaches();
        let shared = inside(reaches).max.z;

        for (n, tread) in treads(reaches).iter().enumerate() {
            assert!(
                tread.max.z <= shared + 1e-3,
                "tread {} reaches z {:.2}, north of the wall at {:.2}",
                n,
                tread.max.z,
                shared
            );
        }

        for post in guard(reaches) {
            assert!(
                post.max.z <= shared + crate::room::THICK,
                "a post reaches z {:.2}, which is in the nook",
                post.max.z
            );
        }
    }

    /// And the floor up here has a rail where it has a hole.
    ///
    /// **The well was unguarded when this room was built**, and nothing
    /// said so: the flight's own balustrade steps down with the flight, so
    /// at the well's far end the only rail was below the floor you were
    /// standing on. Walked across at its middle a body went over the edge
    /// and landed on the treads.
    ///
    /// Three places along it, because the fault was in how far down the
    /// raking rail had got rather than in the rail being absent.
    #[test]
    fn the_well_is_fenced_and_you_can_get_round_it() {
        let reaches = reaches();
        let well = well(reaches);
        let middle = middle(reaches);

        for share in [0.2f32, 0.5, 0.8] {
            let z = well.min.z + (well.max.z - well.min.z) * share;
            let at = walked(
                vec3(well.max.x + 1.2, UP + 0.2, z),
                vec3(well.min.x - 1.2, UP, z),
                6.0,
            );

            assert!(
                (at.y - UP).abs() < 0.3,
                "walking west across the well at z {:.2} ended at y {:.2}, \
                 which is off the floor at {:.2}",
                z,
                at.y,
                UP
            );
        }

        // and the walk this room is for: off the top tread, straight at the
        // sphere, with floor the whole way
        let head = stair_head(reaches);
        let there = walked(
            vec3(head.x, UP + 0.2, head.z - 0.8),
            vec3(middle.x, UP, middle.z),
            10.0,
        );

        assert!(
            (there.y - UP).abs() < 0.3,
            "walking at the sphere ended at y {:.2} rather than on the floor",
            there.y
        );
        assert!(
            glam::vec2(there.x - middle.x, there.z - middle.z).length() < 1.2,
            "it ended {:.2} from the plinth",
            glam::vec2(there.x - middle.x, there.z - middle.z).length()
        );
    }

    /// And no two lamps on this stair are inside one another.
    ///
    /// **Jake, 2026-11-17: the lights have overlaps with each other.** The
    /// stair turned back on itself and went from four newels to eight, and
    /// the rule that lit every one of them put two bowls 0.23 apart with
    /// 0.34 of bowl to fit in the gap.
    ///
    /// Measured against the fitting's own width, so it is the drawing that
    /// is checked and not a number somebody picked: a bowl is `SCONCE_WIDE`
    /// across wherever it is drawn.
    /// Jake, on the sand: *the building from the elysium side is
    /// floating.*
    ///
    /// **Walked round the footprint rather than counted.** The fault was
    /// a missing wall, and a test that counts walls passes with the
    /// wrong three. This walks the line the storey above comes down on
    /// and asks what is under it at every step, which is the question
    /// the picture asked.
    #[test]
    fn the_storey_above_comes_down_on_something_all_the_way_round() {
        let reaches = reaches();
        let foot = over(reaches);
        let flight = treads(reaches)[0];
        let up = room::TALL * 0.5;
        let holds: Vec<Aabb> = wing_walls(reaches)
            .into_iter()
            .chain(borrowed_walls(reaches))
            .collect();
        let (mut stepped, mut open) = (0, 0);
        let mut step = 0.0;

        while step <= 1.0 {
            let along = |a: f32, b: f32| a + (b - a) * step;

            for at in [
                vec3(along(foot.min.x, foot.max.x), up, foot.min.z + 0.15),
                vec3(along(foot.min.x, foot.max.x), up, foot.max.z - 0.15),
                vec3(foot.min.x + 0.15, up, along(foot.min.z, foot.max.z)),
                vec3(foot.max.x - 0.15, up, along(foot.min.z, foot.max.z)),
            ] {
                stepped += 1;

                if holds.iter().any(|one| {
                    at.x >= one.min.x && at.x <= one.max.x && at.z >= one.min.z && at.z <= one.max.z
                }) {
                    continue;
                }

                // the one hole is the way out, which the flight comes
                // down through
                open += 1;
                assert!(
                    at.z > foot.max.z - THICK - 1e-3
                        && at.x > flight.min.x - JAMB * 2.0
                        && at.x < flight.max.x + JAMB * 2.0,
                    "nothing holds the storey above up at {:.2},{:.2}",
                    at.x,
                    at.z
                );
            }

            step += 0.004;
        }

        assert!(stepped > 900, "only {} steps round the foot", stepped);
        assert!(
            open > 20,
            "the way out is {} steps wide, so it is shut",
            open
        );
    }

    /// Jake, on the Elysium shore looking up at the stair: *the rails
    /// here go the wrong way.*
    ///
    /// **Asked of the newels and not of the rake.** The thing that was
    /// wrong was a turn, so a test that rebuilt the turn the way `raked`
    /// builds it would agree with whatever it was told. The posts are
    /// boxes and `Placed::of` carries them without any rotation, so the
    /// line between their two middles is an answer that was arrived at
    /// another way.
    #[test]
    fn a_board_on_the_rake_climbs_the_stair_it_is_on() {
        let reaches = reaches();
        let mut checked = 0;

        for place in [Placed::home(), crate::elysium::placing(reaches)] {
            for side in SIDES {
                let posts = newels(reaches, side);
                let foot = place.of(rake_at(reaches, side, posts[0].center().z));
                let head = place.of(rake_at(reaches, side, posts[1].center().z));
                let climbs = (head - foot).normalize();
                let board = (raked(reaches, side, place).turn * Vec3::Z).normalize();

                checked += 1;
                assert!(
                    board.dot(climbs) > 0.999,
                    "on the {} side of the {} stair a board lies {:?} \
                     where the stair climbs {:?}",
                    side,
                    match place.turned {
                        true => "turned",
                        false => "home",
                    },
                    board,
                    climbs
                );
            }
        }

        assert_eq!(checked, 4, "only {} boards were asked about", checked);
    }

    #[test]
    fn no_two_lamps_on_the_stair_are_in_each_other() {
        let reaches = reaches();
        let bowls = stair_sconces(reaches);

        for (n, at) in bowls.iter().enumerate() {
            for other in bowls.iter().skip(n + 1) {
                assert!(
                    at.distance(*other) >= SCONCE_WIDE,
                    "two bowls stand {:.3} apart at {:?} and {:?}, and a bowl \
                     is {:.2} across",
                    at.distance(*other),
                    at,
                    other,
                    SCONCE_WIDE
                );
            }
        }

        assert!(bowls.len() >= 4, "only {} lamps on the stair", bowls.len());
    }

    /// And the storey under it is open to the nook along its whole width,
    /// per spec 0114.
    ///
    /// **It used to be a 1.2 door beside the stair.** The wall between
    /// the two was cut with a 2.1 way on the flight's line and a door
    /// beside it, because `WAY_WIDE` less `FLIGHT` leaves 0.15 either
    /// side against a body of 0.9 and the room could not otherwise be got
    /// into. Jake, standing in it: removing the entire brownish wall would
    /// feel more spacious. So the wall west of the gallery is gone and the
    /// whole 7 metres is the way in.
    ///
    /// **Swept rather than walked once**, because one x is what a door
    /// is. Everything but the flight's own run has to let a body through,
    /// or this is a wide door with furniture in it.
    #[test]
    fn the_storey_below_is_open_to_the_nook() {
        let reaches = reaches();
        let room = inside(reaches);
        let shared = room.max.z;
        let flight = stair_foot(reaches).x;
        let (west, east) = (room.min.x + 1.0, crate::room::gallery_west() - 0.6);
        let (mut beside_west, mut beside_east) = (0, 0);

        for n in 0..=20 {
            let at = west + (east - west) * n as f32 / 20.0;

            // the flight is not a way past the flight
            if (at - flight).abs() < FLIGHT * 0.5 + crate::RADIUS {
                continue;
            }

            let got = walked(
                vec3(at, 0.2, shared + 1.5),
                vec3(at, 0.0, shared - 3.0),
                8.0,
            );

            assert!(
                got.z < shared - 1.5,
                "walking south at x {:.2} got to z {:.2}, and the wall used \
                 to be at {:.2}",
                at,
                got.z,
                shared
            );
            assert!(
                got.y.abs() < 0.3,
                "at x {:.2} it ended at y {:.2} rather than on the wing's floor",
                at,
                got.y
            );

            match at < flight {
                true => beside_west += 1,
                false => beside_east += 1,
            }
        }

        // both sides of the flight and not just the side the door was on,
        // which is the whole of what changed
        assert!(
            beside_west >= 3 && beside_east >= 1,
            "{} of the sweep got in west of the flight and {} east of it, \
             so this is a door beside the stair again",
            beside_west,
            beside_east
        );

        // **And the east side is the tight one, so it is named.** The
        // flight stands in the middle of the opening and the gallery's
        // west wall is what the room stops at: it was 1.3 off the flight
        // with the gallery 10.4 wide, and 3.8 since that room was
        // narrowed to the hall's own width. The first thing that would
        // stop being wide enough if the gallery grew west again.
        let clear = crate::room::gallery_west() - (flight + FLIGHT * 0.5);

        assert!(
            clear > crate::RADIUS * 2.0,
            "only {:.2} clear between the flight and the gallery's west \
             wall, against a body of {:.2}",
            clear,
            crate::RADIUS * 2.0
        );

        // and the control, which is what says the wall was not simply
        // deleted: east of the gallery's west face it is still there, and
        // the nook does not open into the gallery
        // half way along what is left of that wall, since the gallery's
        // own way in off the aisle is the rest of it
        let at = (crate::room::gallery_west() + crate::room::gallery_way().0) * 0.5;
        let stopped = walked(
            vec3(at, 0.2, shared + 1.5),
            vec3(at, 0.0, shared - 3.0),
            8.0,
        );

        assert!(
            stopped.z > shared,
            "walking at the gallery's north wall from the nook got to z \
             {:.2}, past the wall at {:.2}",
            stopped.z,
            shared
        );
    }

    /// And the room stands over the nook and over nothing else.
    #[test]
    fn the_room_stands_over_the_wing() {
        let reaches = reaches();
        let over = over(reaches);
        let wing = the_wing(reaches);

        assert!(
            over.min.x >= wing.min.x - 1e-3
                && over.max.x <= wing.max.x + 1e-3
                && over.min.z >= wing.min.z - 1e-3
                && over.max.z <= wing.max.z + 1e-3,
            "the room covers {:?} to {:?} and the wing is {:?} to {:?}",
            over.min,
            over.max,
            wing.min,
            wing.max
        );
    }
}
