//! A table for chess and the two chairs at it, in the wing's ground
//! storey. Spec 0356.
//!
//! **Off the study, which is where Jake put it.** The nook is the one
//! room in this building that is not trying to sell you a game, and the
//! wing's ground floor is open to it the whole 7.5 metres between them,
//! so this is the study's own room carried on rather than a new door in
//! a wall. Spec 0114 left the floor empty and said so in Jake's own
//! words: *room for more building space on the ground floor.*
//!
//! **The study's wood and nothing new.** `aim::BOOKCASE` is what the
//! shelves twelve metres north of here are made of, and a chess table in
//! its own colour would be a chess table standing in the study rather
//! than the study's chess table.
//!
//! **The board is sunk into the top and not laid on it.** Two exposed
//! faces in one plane fight, and this building has found that seven
//! times; a board lying on a table is the cheapest way there is to get
//! one more. Fourteen millimetres of it are inside the top, six are
//! proud, and the face that would have argued is buried.

use blitzkit::collision::Aabb;
use glam::{vec2, vec3, vec4, Quat, Vec2, Vec3, Vec4};

/// How high the table's top stands, and how thick it is.
pub const UP: f32 = 0.74;
pub const TOP_THICK: f32 = 0.055;

/// How big the top is, square.
///
/// **Square because the game is**, and because two chairs at a round
/// table have no sides to be on.
pub const TOP: f32 = 0.88;

/// The playing surface, and how it sits in the top.
pub const BOARD: f32 = 0.56;
pub const BOARD_THICK: f32 = 0.02;
pub const BOARD_PROUD: f32 = 0.006;

/// The pedestal: how fat its waist is at the widest, and the cross foot
/// it stands on.
///
/// **A pedestal and not four legs.** Four legs put a leg where each of
/// two people wants a knee, which is why every chess table ever made in
/// a house has one post in the middle of it.
pub const COLUMN: f32 = 0.19;
pub const FOOT_LONG: f32 = 0.72;
pub const FOOT_WIDE: f32 = 0.11;
pub const FOOT_UP: f32 = 0.09;

/// The chairs: the seat's height and size, the back's height, and how
/// thick the parts of one are.
pub const SEAT_UP: f32 = 0.46;
pub const SEAT: f32 = 0.44;
pub const SEAT_THICK: f32 = 0.055;
pub const BACK_UP: f32 = 0.95;
pub const STILE: f32 = 0.055;
pub const RAIL_UP: f32 = 0.095;

/// How far a chair's middle sits from the board's.
///
/// **Pushed in, because nobody is sitting in them.** A chair standing a
/// metre back from a table is a chair somebody has left; these two are
/// at the board waiting for the people, which is what the room is for.
pub const DRAWN_UP: f32 = 0.63;

/// What a piece of this furniture is, which is how it is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Of {
    /// Sawn and figured, like every other piece of furniture here.
    Wood,
    /// The playing surface, which carries the chequer.
    Board,
    /// Off the wheel: the pedestal and the chairs' front legs.
    Turned,
    /// One arm of the cross foot, which is swept rather than sawn.
    Foot,
    /// The fireplace's own stone: the jambs, the breast and the hearth.
    Stone,
    /// The back of the firebox, which is the one dark thing in the room.
    Soot,
}

/// One part of it: a box, and what it is made of.
///
/// **`Part` and not `Part`**, which it was until the set needed the
/// word. A piece is a chess piece now, and `room::PART_REACH` is
/// already the building's name for a thing near enough to point at,
/// so the room's carpentry takes that one.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub at: Vec3,
    pub size: Vec3,
    pub of: Of,
}

fn part(at: Vec3, size: Vec3, of: Of) -> Part {
    Part { at, size, of }
}

/// How deep the room is, off the wing's south wall.
///
/// **Six and a half, which is the short way round this.** The wing's
/// floor is 9.4 by 16 and the stair takes the north four of it; a chess
/// table in the middle of what is left is a table in a hall. What makes
/// a room here is a wall across it, and where that wall goes is the only
/// real choice: near enough that the room is a room, far enough that two
/// people at a board are not in a cupboard.
pub const DEEP: f32 = 6.5;

/// The way in: how wide the opening in that wall is and how high.
///
/// **Wide, and with a head on it.** A door would want opening and would
/// shut a room nobody is keeping anything in; an opening the whole
/// height is not a way in, it is where the wall stopped.
pub const WAY: f32 = 2.6;
pub const HEAD: f32 = 2.35;

/// The beams across the ceiling: how many, how deep they hang and how
/// wide they are.
///
/// **Because the ceiling over this is the wing's own floor slab**, which
/// is a flat grey lid, and the skill this building is furnished by names
/// a ceiling that is not grey as one of the four things a room needs.
pub const BEAMS: usize = 5;
pub const BEAM_DOWN: f32 = 0.22;
pub const BEAM_WIDE: f32 = 0.17;

/// How far past the furniture the rug reaches, and how thick it is.
///
/// **A rug the size of the room is a floor.** The nook learned that one
/// and this is the same mistake waiting: what a rug is for is saying
/// which part of the floor the table owns.
pub const RUG_OUT: f32 = 0.95;
pub const RUG_THICK: f32 = 0.012;

/// How high the shade over the board hangs.
///
/// **Low, which is the whole picture.** A lamp at ceiling height lights
/// a room; a lamp at head height over a board lights the board and
/// leaves the room to the sconces, and that is what a chess table under
/// a lamp looks like.
pub const HUNG: f32 = 2.02;

/// The room: what you are inside when you are in it.
pub fn room(reaches: f32) -> Aabb {
    let wing = crate::glass::inside(reaches);

    Aabb::new(
        vec3(wing.min.x, 0.0, wing.min.z),
        vec3(wing.max.x, crate::room::TALL, wing.min.z + DEEP),
    )
}

/// The wall that makes it one: a cheek each side of the way in, and the
/// head over it.
///
/// **Tied into the side walls and not butted against them.** Each cheek
/// starts at the outside of the wall it meets, so the two are one solid
/// and there is no seam at the corner for a face to show through.
pub fn partition(reaches: f32) -> Vec<Aabb> {
    let room = room(reaches);
    let thick = crate::room::THICK;
    let (near, far) = (room.max.z, room.max.z + thick);
    let middle = (room.min.x + room.max.x) * 0.5;
    let (west, east) = (middle - WAY * 0.5, middle + WAY * 0.5);

    vec![
        Aabb::new(
            vec3(room.min.x - thick, 0.0, near),
            vec3(west, crate::room::TALL, far),
        ),
        Aabb::new(
            vec3(east, 0.0, near),
            vec3(room.max.x + thick, crate::room::TALL, far),
        ),
        Aabb::new(vec3(west, HEAD, near), vec3(east, crate::room::TALL, far)),
    ]
}

/// Every wall of it that gets the study's panelling, as the drawing
/// reads them: the face, which way is into the room, whether the run is
/// along `z`, and the two ends of it.
///
/// **Four walls and the way in makes it five runs.** The partition is
/// panelled either side of the opening and not across it.
pub fn walls(reaches: f32) -> Vec<(f32, f32, bool, f32, f32)> {
    let room = room(reaches);
    let middle = (room.min.x + room.max.x) * 0.5;

    vec![
        (room.min.x, 1.0, true, room.min.z, room.max.z),
        (room.max.x, -1.0, true, room.min.z, room.max.z),
        (room.min.z, 1.0, false, room.min.x, room.max.x),
        (room.max.z, -1.0, false, room.min.x, middle - WAY * 0.5),
        (room.max.z, -1.0, false, middle + WAY * 0.5, room.max.x),
    ]
}

/// A floor slab with this room cut off it.
///
/// **So the arcade's ceiling stops at this room's wall.** Spec 0358:
/// the wing's slab is one of the building's floors, and the grid, the
/// tiles and the lit panels of spec 0012 are hung under every one of
/// them. Over a panelled room with a fire in it that is an office
/// ceiling in a parlour, and it was also what lit the room.
///
/// Only the lattice asks this. Everything else about the wing's floor
/// is the wing's floor.
pub fn clear_of(reaches: f32, slab: Aabb) -> Aabb {
    let room = room(reaches);
    let over = slab.min.x < room.max.x
        && slab.max.x > room.min.x
        && slab.min.z < room.max.z
        && slab.max.z > room.max.z;

    match over {
        true => Aabb::new(
            vec3(slab.min.x, slab.min.y, room.max.z + crate::room::THICK),
            slab.max,
        ),
        false => slab,
    }
}

/// What lights it: the six sconces and the lamp over the board.
///
/// **Derived from the fittings**, so there is no lamp in here that is
/// not in something you can see and no fitting that is dark. The fire
/// is not in this list because it wanders, and a wandering lamp needs
/// the clock.
pub fn lamps(reaches: f32) -> Vec<(Vec3, f32, f32)> {
    use crate::study::{SCONCE_LIT, SCONCE_RANGE};

    sconces(reaches)
        .into_iter()
        .map(|(at, _)| (at, SCONCE_LIT, SCONCE_RANGE))
        .chain(std::iter::once(board_lamp(reaches)))
        .collect()
}

/// The one over the board, on its own, because it is the one lamp in
/// this building that throws a shadow. Spec 0364.
///
/// **Named here so there is one of it.** It is in `lamps` like the
/// rest, since what lights the room is a question with one answer,
/// and the drawing picks it back out of that list by asking here
/// rather than by knowing where it hangs.
pub fn board_lamp(reaches: f32) -> (Vec3, f32, f32) {
    use crate::study::{pendant_lamp, PENDANT_LIT, PENDANT_RANGE};

    let board = at(reaches);

    (
        pendant_lamp(vec3(board.x, HUNG, board.z)),
        PENDANT_LIT,
        PENDANT_RANGE,
    )
}

/// Whether a point is in this room, asked of the two lists that light
/// the wing: its ceiling pendants and its lattice.
///
/// **Because a room with a fire and a lamp over the board does not
/// want two of the wing's ceiling pendants in it as well.** Spec 0358.
/// `room::pendant_shades` is read by the drawing and by the lighting
/// both, so one filter answers both.
pub fn holds(reaches: f32, at: Vec3) -> bool {
    let room = room(reaches);

    at.x >= room.min.x && at.x <= room.max.x && at.z >= room.min.z && at.z <= room.max.z
}

/// The beams across its ceiling, hung under the slab.
pub fn beams(reaches: f32) -> Vec<Aabb> {
    let room = room(reaches);
    let step = (room.max.z - room.min.z) / (BEAMS + 1) as f32;

    (1..=BEAMS)
        .map(|n| {
            let at = room.min.z + step * n as f32;

            Aabb::new(
                vec3(room.min.x, room.max.y - BEAM_DOWN, at - BEAM_WIDE * 0.5),
                vec3(room.max.x, room.max.y, at + BEAM_WIDE * 0.5),
            )
        })
        .collect()
}

/// The rug the table stands on.
pub fn rug(reaches: f32) -> Aabb {
    let at = at(reaches);
    let out = vec3(TOP * 0.5 + RUG_OUT, 0.0, DRAWN_UP + SEAT * 0.5 + RUG_OUT);

    // **Over the boards and not in them.** The wing's floor is drawn two
    // millimetres up off its own slab, so a rug laid at nought is a rug
    // under the floor and a rug laid at two is the floor's own plane.
    Aabb::new(
        vec3(at.x - out.x, 0.006, at.z - out.z),
        vec3(at.x + out.x, 0.006 + RUG_THICK, at.z + out.z),
    )
}

/// Where the sconces go: a point on the wall and which way it faces.
pub fn sconces(reaches: f32) -> Vec<(Vec3, f32)> {
    let room = room(reaches);
    let mut out = Vec::new();

    for (face, side) in [(room.min.x, 1.0f32), (room.max.x, -1.0)] {
        for along in crate::study::sconces(room.min.z, room.max.z) {
            out.push((vec3(face, crate::study::SCONCE_UP, along), side));
        }
    }

    out
}

/// Where the board stands, which is the middle of the room.
pub fn at(reaches: f32) -> Vec3 {
    let room = room(reaches);

    vec3(
        (room.min.x + room.max.x) * 0.5,
        0.0,
        (room.min.z + room.max.z) * 0.5,
    )
}

/// The table: the top, the board in it, the pedestal and the cross foot.
pub fn table(reaches: f32) -> Vec<Part> {
    let at = at(reaches);
    let under = UP - TOP_THICK;

    vec![
        part(
            vec3(at.x, UP - TOP_THICK * 0.5, at.z),
            vec3(TOP, TOP_THICK, TOP),
            Of::Wood,
        ),
        part(
            vec3(at.x, UP + BOARD_PROUD - BOARD_THICK * 0.5, at.z),
            vec3(BOARD, BOARD_THICK, BOARD),
            Of::Board,
        ),
        part(
            vec3(at.x, (FOOT_UP + under) * 0.5, at.z),
            vec3(COLUMN, under - FOOT_UP, COLUMN),
            Of::Turned,
        ),
        // **The cross foot is two boxes to walk into and four arms to
        // look at.** What stops a shin is a pair of slabs and what is
        // drawn is `foot_arm`, four times round: a collider shaped
        // like the thing it stands for would be four swept solids
        // where two boxes do, and the toe a body can walk its foot
        // over is not worth the arithmetic.
        part(
            vec3(at.x, FOOT_UP * 0.5, at.z),
            vec3(FOOT_LONG, FOOT_UP, FOOT_WIDE),
            Of::Foot,
        ),
        part(
            vec3(at.x, FOOT_UP * 0.5, at.z),
            vec3(FOOT_WIDE, FOOT_UP, FOOT_LONG),
            Of::Foot,
        ),
    ]
}

/// One chair, by the middle of its seat and which way its back is.
///
/// **One account of what a chair is**, since spec 0358 wanted two more
/// of them at the fire and a second copy would have been a second
/// chair.
pub fn chair(at: Vec3, back: f32) -> Vec<Part> {
    let behind = at.z + back * (SEAT * 0.5 - STILE * 0.5);
    let front = at.z - back * (SEAT * 0.5 - STILE * 0.5);
    let seat = SEAT_UP - SEAT_THICK;
    let mut out = vec![part(
        vec3(at.x, SEAT_UP - SEAT_THICK * 0.5, at.z),
        vec3(SEAT, SEAT_THICK, SEAT),
        Of::Wood,
    )];

    for across in [-1.0f32, 1.0] {
        let x = at.x + across * (SEAT * 0.5 - STILE * 0.5);

        // the front legs are turned and the back two are the stiles of
        // the back, carried down to the floor in one piece, which is how
        // a chair is made and what keeps the back on
        out.push(part(
            vec3(x, seat * 0.5, front),
            vec3(STILE, seat, STILE),
            Of::Turned,
        ));
        out.push(part(
            vec3(x, BACK_UP * 0.5, behind),
            vec3(STILE, BACK_UP, STILE),
            Of::Wood,
        ));
    }

    // the top rail, and the one across the small of the back
    for up in [BACK_UP - RAIL_UP * 0.5, SEAT_UP + RAIL_UP * 1.4] {
        out.push(part(
            vec3(at.x, up, behind),
            vec3(SEAT - STILE, RAIL_UP, STILE * 0.6),
            Of::Wood,
        ));
    }

    out
}

/// The two chairs at the board, one each side of it and facing it.
pub fn chairs(reaches: f32) -> Vec<Part> {
    let at = at(reaches);

    [-1.0f32, 1.0]
        .iter()
        .copied()
        .flat_map(|side| chair(vec3(at.x, 0.0, at.z + side * DRAWN_UP), side))
        .collect()
}

/// The fireplace on the west wall: how wide the breast is, how far it
/// stands out of the wall, and the opening in it.
///
/// **On a side wall and not the far one.** The way in is in the middle
/// of the north wall and the table is in the middle of the room, so a
/// fire on the far wall is a fire you look at over a chess board. Off
/// to one side the room has two places in it instead of one, which is
/// what nine metres by six and a half is for.
pub const BREAST_WIDE: f32 = 1.94;
pub const BREAST_OUT: f32 = 0.56;
pub const OPENING: f32 = 1.06;
pub const OPENING_UP: f32 = 0.94;
pub const FIREBOX_IN: f32 = 0.10;

/// What is burning in it: how wide the bed of it is, in metres, and how
/// much heat it gives, in kilowatts.
///
/// **Two numbers, and the engine works out the rest.** Spec 0166 takes
/// a fire's width and its power and gets its height off Heskestad, how
/// often it puffs off Cetegen and Ahmed, how hot it is at a height off
/// McCaffrey and what colour that is off Planck. Twenty eight
/// centimetres at twenty kilowatts is a hearth fire of three or four
/// logs: it stands half a metre, which is well under the head of this
/// opening, and the box it is marched in is 0.54 across, which is well
/// inside the jambs.
pub const BURNS_WIDE: f32 = 0.28;
pub const KILOWATTS: f32 = 20.0;

/// How sooty it is: how much of its own light a metre of it takes out
/// again. Wood is a dirty fire, which is why you can see the near side
/// of one.
pub const SOOT: f32 = 0.55;

/// The mantel: how high it sits, how thick it is, how far it stands
/// proud of the breast and how far it oversails at the ends.
///
/// **A shelf that oversails.** One box flush with what it sits on is a
/// two by four, which is the fault spec 0007's pool table was built
/// with; the shadow line under an overhang is most of what says a thing
/// was made rather than extruded.
pub const MANTEL_UP: f32 = 1.16;
pub const MANTEL_THICK: f32 = 0.09;
pub const MANTEL_OUT: f32 = 0.14;
pub const MANTEL_OVER: f32 = 0.11;

/// The hearth slab on the floor in front of it, and how thick a log is.
pub const HEARTH_OUT: f32 = 0.52;
pub const HEARTH_THICK: f32 = 0.05;
pub const LOG_THICK: f32 = 0.13;

/// How far out from the hearth the two chairs at the fire sit, and how
/// far apart.
pub const FIRESIDE_OUT: f32 = 0.30;
pub const FIRESIDE_APART: f32 = 0.19;

/// Where the middle of the fire is.
pub fn fireside(reaches: f32) -> Vec3 {
    let room = room(reaches);

    vec3(room.min.x, 0.0, (room.min.z + room.max.z) * 0.5)
}

/// The fireplace: two jambs, the breast over the opening, the mantel on
/// the front of it, the firebox behind and the fire in it.
pub fn fire(reaches: f32) -> Vec<Part> {
    let at = fireside(reaches);
    let tall = crate::room::TALL;
    let jamb = (BREAST_WIDE - OPENING) * 0.5;
    let out = at.x + BREAST_OUT * 0.5;

    let mut pieces = vec![
        // the breast over the opening, up to the ceiling
        part(
            vec3(out, (OPENING_UP + tall) * 0.5, at.z),
            vec3(BREAST_OUT, tall - OPENING_UP, BREAST_WIDE),
            Of::Stone,
        ),
        // the back of the firebox
        part(
            vec3(at.x + FIREBOX_IN * 0.5, OPENING_UP * 0.5, at.z),
            vec3(FIREBOX_IN, OPENING_UP, OPENING),
            Of::Soot,
        ),
        // the mantel, proud of the breast and over it at both ends
        part(
            vec3(
                at.x + (BREAST_OUT + MANTEL_OUT) * 0.5,
                MANTEL_UP + MANTEL_THICK * 0.5,
                at.z,
            ),
            vec3(
                BREAST_OUT + MANTEL_OUT,
                MANTEL_THICK,
                BREAST_WIDE + MANTEL_OVER * 2.0,
            ),
            Of::Wood,
        ),
        // the slab on the floor, which runs out past the breast
        part(
            vec3(
                at.x + (BREAST_OUT + HEARTH_OUT) * 0.5,
                HEARTH_THICK * 0.5,
                at.z,
            ),
            vec3(BREAST_OUT + HEARTH_OUT, HEARTH_THICK, BREAST_WIDE),
            Of::Stone,
        ),
    ];

    // the two jambs either side of the opening
    for side in [-1.0f32, 1.0] {
        pieces.push(part(
            vec3(out, OPENING_UP * 0.5, at.z + side * (OPENING + jamb) * 0.5),
            vec3(BREAST_OUT, OPENING_UP, jamb),
            Of::Stone,
        ));
    }

    pieces
}

/// The logs in the firebox: where the middle of each one is and how
/// long it is. Two down and one over them, which is a fire laid.
///
/// **Lying across the opening**, so what you see is their ends and the
/// flames between them rather than three cylinders pointing at you.
pub fn logs(reaches: f32) -> Vec<(Vec3, f32)> {
    let at = fireside(reaches);
    let into = at.x + FIREBOX_IN + (BREAST_OUT - FIREBOX_IN) * 0.5;
    let low = HEARTH_THICK + LOG_THICK * 0.5;

    vec![
        (vec3(into, low, at.z - LOG_THICK * 0.7), OPENING * 0.68),
        (vec3(into, low, at.z + LOG_THICK * 0.7), OPENING * 0.74),
        (vec3(into, low + LOG_THICK * 0.82, at.z), OPENING * 0.6),
    ]
}

/// Where the fire burns: the middle of the firebox, on top of the logs.
///
/// **On the logs and not on the slab**, because what is alight is the
/// wood: a fire whose base is under its own fuel has its root hidden
/// and its flames coming out of the floor beside the logs.
pub fn burns(reaches: f32) -> Vec3 {
    let at = fireside(reaches);

    vec3(
        at.x + FIREBOX_IN + (BREAST_OUT - FIREBOX_IN) * 0.5,
        HEARTH_THICK + LOG_THICK * 1.3,
        at.z,
    )
}

/// The two chairs at the fire, facing each other across it.
///
/// **Across it and not at it.** A chair turned to the fire would want
/// turning, and everything in this room is square to the building; two
/// either side of a hearth is what a fire with two chairs at it looks
/// like anyway.
pub fn fireside_chairs(reaches: f32) -> Vec<Part> {
    let at = fireside(reaches);
    let out = at.x + BREAST_OUT + HEARTH_OUT * 0.5 + SEAT * 0.5 + FIRESIDE_OUT;

    [-1.0f32, 1.0]
        .iter()
        .copied()
        .flat_map(|side| {
            let along = at.z + side * (OPENING * 0.5 + SEAT * 0.5 + FIRESIDE_APART);

            chair(vec3(out, 0.0, along), side)
        })
        .collect()
}

/// Everything of it you walk into.
///
/// **The whole of each piece and not a box round the group.** A table
/// you cannot get your feet under is a table you stand a foot away from,
/// and the chairs are what you would be stopped by anyway.
pub fn solid(reaches: f32) -> Vec<Aabb> {
    table(reaches)
        .into_iter()
        .chain(chairs(reaches))
        .chain(fire(reaches))
        .chain(fireside_chairs(reaches))
        .filter(|one| one.of != Of::Board)
        .map(|one| Aabb::from_center_size(one.at, one.size))
        .chain(partition(reaches))
        .collect()
}

/// The cross foot, swept rather than sawn.
///
/// **Two boxes was what spec 0356 shipped and said so**: *the cross
/// foot is a plain cross, two boxes, unshaped, where the rest of the
/// table is turned.* It reads as what it is, a pedestal standing on a
/// plank, with the one unworked thing in the room directly under the
/// one most worked.
///
/// Four arms sweeping out of the post and down to the floor. Each is
/// its own surface: a section that is full at the post and narrows
/// and lowers all the way out, coming to nothing at the toe, so the
/// foot meets the boards rather than stopping above them. The sole is
/// flat along its whole length, the way the body's own foot is.
///
/// One arm drawn four times, because four arms of one cross are one
/// shape turned.
fn foot_arm_at(v: f32) -> (f32, f32) {
    const SWEEP: [(f32, f32, f32); 7] = [
        (0.000, 0.115, 0.0900),
        (0.250, 0.105, 0.0880),
        (0.550, 0.082, 0.0720),
        (0.800, 0.062, 0.0500),
        (0.930, 0.055, 0.0380),
        (0.975, 0.048, 0.0300),
        (1.000, 0.000, 0.0000),
    ];

    let mut wide = SWEEP[SWEEP.len() - 1].1;
    let mut tall = SWEEP[SWEEP.len() - 1].2;

    for pair in SWEEP.windows(2) {
        let (from, was_wide, was_tall) = pair[0];
        let (to, is_wide, is_tall) = pair[1];

        if v <= to {
            let how_far = ((v - from) / (to - from).max(1e-6)).clamp(0.0, 1.0);

            wide = was_wide + (is_wide - was_wide) * how_far;
            tall = was_tall + (is_tall - was_tall) * how_far;
            break;
        }
    }

    (wide, tall)
}

/// How square the arm's section is: a sole with a rounded top, not an
/// egg.
pub const FOOT_SQUARE: f32 = 3.4;

/// One point of an arm's surface. It runs out along `+z` from the
/// post, and its sole is at nought.
pub fn foot_arm(u: f32, v: f32) -> Vec3 {
    let (wide, tall) = foot_arm_at(v);
    let round = u * std::f32::consts::TAU;
    let how = FOOT_SQUARE.max(2.0);
    let (across, through) = (
        round.cos().abs().powf(2.0 / how) * round.cos().signum(),
        round.sin().abs().powf(2.0 / how) * round.sin().signum(),
    );

    vec3(
        across * wide * 0.5,
        tall * (1.0 + through) * 0.5,
        v * FOOT_LONG * 0.5,
    )
}

/// How many sides the turned work has.
///
/// Sixteen. The pedestal is nineteen centimetres across and stands in a
/// room you walk round, so eight shows its flats; the people are turned
/// at [`people::SIDES`](crate::people::SIDES) and nothing here is closer
/// to the eye than they are.
pub const SIDES: u32 = 16;

/// The baluster both the pedestal and the chairs' front legs are turned
/// to, as a waist in fractions of the piece's full width.
///
/// **One profile and not two.** A chair leg and a table's post are the
/// same shape at two sizes in any house where one hand made both, and
/// the alternative here is a second lathe profile that nobody can tell
/// from this one at the distance either is seen from.
pub fn turning(v: f32) -> (f32, f32) {
    let belly = (((v - 0.28) / 0.34).clamp(-1.0, 1.0) * std::f32::consts::FRAC_PI_2).cos();
    let collar = match v < 0.05 || v > 0.93 {
        true => 0.25,
        false => 0.0,
    };

    (v, (0.42 + belly * 0.52 + collar).min(1.0))
}

/// The pieces.
///
/// **A set and not a board with nothing on it.** Spec 0356 shipped the
/// furniture and said so: *no game. The board has no pieces on it.* Jake,
/// then: *the game itself we can get to later.* This is the pieces, which
/// is the half of "later" that is a thing to look at rather than a
/// thing to play.
///
/// How big: a square is 0.07, which is a tournament board's, and a set
/// is cut to its board. The king stands at 1.4 squares and the pawn at
/// 0.7, which is the proportion every Staunton set has had since 1849.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

/// How wide one square is.
pub const SQUARE: f32 = BOARD / SQUARES as f32;

/// Where the middle of a square is, by file from white's left and rank
/// from white's own back one, standing on the board's face.
///
/// **One account of where a square is.** The chequer picture and the
/// pieces are two readings of one eight by eight grid, and two readings
/// drift: this is what both go through, and
/// `sight::the_pieces_stand_on_the_squares_the_picture_draws` is what
/// holds them together. That name was cited here from spec 0356 and
/// the test under it did not exist until spec 0362, which is how the
/// board came to be the mirror image of a chess board with the gate
/// green: `check-specs` reads the specs and not the doc comments.
///
/// **The a file runs the other way from the rank.** White stands at
/// the board's least z and looks up it, so white's left hand points at
/// the greater x and the a file is there; the file counts down in x
/// as it counts up in letters. It ran the other way until Jake looked
/// at the table and the panel together: *the positions on the 3d
/// table and the 2d one are mirrored.* A diagram draws the a file on
/// the left because that is where it is, and the table was the one
/// in the wrong.
pub fn square(reaches: f32, file: u32, rank: u32) -> Vec3 {
    let at = at(reaches);
    let corner = BOARD * 0.5 - SQUARE * 0.5;

    vec3(
        at.x + corner - file as f32 * SQUARE,
        UP + BOARD_PROUD,
        at.z - corner + rank as f32 * SQUARE,
    )
}

/// Which square a place on the board is, which is `square` read
/// backwards.
///
/// **Written here beside it and not worked out where it is wanted.**
/// Three tests recovered a square from a piece's position by dividing
/// through from the board's least corner, which is the inverse of
/// the file running up in x, and the day the file ran the other way
/// they all read every piece mirrored. Two of them went on passing.
#[cfg(test)]
pub fn square_of(reaches: f32, spot: Vec3) -> (u32, u32) {
    let at = at(reaches);
    let least = (at.x - BOARD * 0.5, at.z - BOARD * 0.5);

    (
        (SQUARES as f32 - (spot.x - least.0) / SQUARE)
            .floor()
            .max(0.0) as u32,
        ((spot.z - least.1) / SQUARE).floor().max(0.0) as u32,
    )
}

/// A file's letter, for saying which square went wrong.
#[cfg(test)]
pub fn wrote_file(file: u32) -> char {
    (b'a' + file.min(SQUARES - 1) as u8) as char
}

/// Which block of the chequer picture a square is drawn by, counted
/// in blocks from the picture's own origin.
///
/// **Measured rather than reasoned out.** A cube's picture runs
/// nought to one on every face and nothing in the code says which
/// way round that is on the top one, so the two corner blocks were
/// painted red and green and the table was looked at: block (0, 0)
/// sits at the board's least x and least z. Least z is white's back
/// rank, so the row is the rank; least x is now the h file, so the
/// column counts back from it.
pub fn texel_of(file: u32, rank: u32) -> (u32, u32) {
    (SQUARES - 1 - file, rank)
}

/// Whether a square is one of the pale ones.
///
/// Read off the same rule the picture is drawn by, rather than said
/// twice: `chequer` paints by this and nothing else.
///
/// **Odd and not even, which puts a1 dark and h1 pale.** White on the
/// right, as every board is made and every diagram is printed. It was
/// even, so a1 came out pale and the whole chequer was the negative
/// of a chess board; and because the queen is found by reading this
/// at her own two files, she stood on e1 with her king on d1, which
/// is the one mistake in a set-up that anybody who plays sees from
/// the door.
pub fn square_is_pale(file: u32, rank: u32) -> bool {
    !(file + rank).is_multiple_of(2)
}

/// Which of the two middle files the queen stands on, read off the
/// chequer: she is on her own colour, which means the pale one of the
/// two at the first rank.
///
/// **Read and not written down**, because the chequer is the one
/// account of which squares are pale and a second account of it is
/// the fault this building keeps finding. Change the picture and the
/// set follows it.
fn queens_file() -> u32 {
    match square_is_pale(3, 0) {
        true => 3,
        false => 4,
    }
}

/// The back rank, with the queen at three and the king at four, which
/// is the order on a board whose a file is the queen's side.
const BACK: [Piece; 8] = [
    Piece::Rook,
    Piece::Knight,
    Piece::Bishop,
    Piece::Queen,
    Piece::King,
    Piece::Bishop,
    Piece::Knight,
    Piece::Rook,
];

/// One piece in the opening position, by the square it starts on.
///
/// **The set-up without the table in it**, so `board::Board::start`
/// can read the same account the room lays out rather than writing a
/// second one. Which of the two middle files is the queen's is
/// decided by the chequer here, and a board that worked it out again
/// would be a second account of the squares' own colours.
#[derive(Clone, Copy, Debug)]
pub struct Opens {
    pub piece: Piece,
    pub white: bool,
    pub file: u8,
    pub rank: u8,
}

/// Every piece on the board, set up for a game nobody has started.
///
/// **The opening position and not a game half played.** The two chairs
/// are drawn up at the board rather than pushed back, per spec 0356,
/// because they are waiting for the people: a board set for a game
/// that has not begun is the same sentence, and a board in the middle
/// of one says the people have gone.
pub fn opening() -> Vec<Opens> {
    let mut all = Vec::with_capacity(32);

    for (white, back, pawns) in [(true, 0u8, 1u8), (false, 7, 6)] {
        for file in 0..SQUARES {
            // **Both colours read the rank the same way**, which is
            // what puts the two queens on one file facing each other
            // and the two kings on the next.
            //
            // Which of the middle two files is hers is the board's to
            // say and not the set's, so it is read off the chequer by
            // `queens_file` rather than written down here. Put her on
            // the other and she is on the king's square and the king
            // on hers, which is the one mistake in a set-up that
            // everybody who plays sees at once.
            let whose = match file {
                3 | 4 => match file == queens_file() {
                    true => 3,
                    false => 4,
                },
                _ => file,
            } as usize;

            all.push(Opens {
                piece: BACK[whose],
                white,
                file: file as u8,
                rank: back,
            });
            all.push(Opens {
                piece: Piece::Pawn,
                white,
                file: file as u8,
                rank: pawns,
            });
        }
    }

    all
}

/// One piece, where it stands and which way it is turned.
///
/// **Only the tests build these now**, since spec 0360: what stands
/// on the table is whatever the game has, and the room reads that.
/// What is left here is the opening position laid out in world
/// coordinates, which is how `the_pieces_stand_on_their_own_squares`
/// and `the_queens_stand_on_their_own_colour` read a square back off
/// a piece and so check `square` against the set rather than against
/// itself.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct Stands {
    pub piece: Piece,
    pub white: bool,
    pub at: Vec3,
}

/// The opening position as it stands on the table.
#[cfg(test)]
pub fn pieces(reaches: f32) -> Vec<Stands> {
    opening()
        .into_iter()
        .map(|one| Stands {
            piece: one.piece,
            white: one.white,
            at: square(reaches, one.file as u32, one.rank as u32),
        })
        .collect()
}

/// Which way a piece of one colour is turned, so that a knight looks at
/// the other side.
pub fn facing(white: bool) -> f32 {
    match white {
        true => 0.0,
        false => std::f32::consts::PI,
    }
}

/// Read a chess piece's profile off a table of `(how far up, how wide)`,
/// both in metres, with `v` running evenly across the rows.
///
/// **Evenly across the rows and not by height**, which is what
/// `people::through` does and is wrong here: two rows at one height
/// are a flat face, and a rook's top, a base's underside and the
/// hollow in a castle are all that. Read by height the second of the
/// pair is unreachable.
fn shaped(table: &[(f32, f32)], v: f32) -> (f32, f32) {
    let last = table.len() - 1;
    let at = (v.clamp(0.0, 1.0) * last as f32).min(last as f32 - 1e-6);
    let n = at.floor() as usize;
    let how_far = at - n as f32;
    let (from_up, from_wide) = table[n];
    let (to_up, to_wide) = table[n + 1];

    (
        from_up + (to_up - from_up) * how_far,
        from_wide + (to_wide - from_wide) * how_far,
    )
}

/// A pawn: a ball on a collar on a stem.
pub fn pawn_profile(v: f32) -> (f32, f32) {
    shaped(
        &[
            (0.0000, 0.0000),
            (0.0000, 0.0260),
            (0.0050, 0.0260),
            (0.0085, 0.0205),
            (0.0115, 0.0180),
            (0.0230, 0.0130),
            (0.0265, 0.0190),
            (0.0290, 0.0175),
            (0.0320, 0.0200),
            (0.0375, 0.0205),
            (0.0440, 0.0130),
            (0.0480, 0.0000),
        ],
        v,
    )
}

/// A rook: a straight shaft and a castle top with the middle sunk out
/// of it.
pub fn rook_profile(v: f32) -> (f32, f32) {
    shaped(
        &[
            (0.0000, 0.0000),
            (0.0000, 0.0300),
            (0.0060, 0.0300),
            (0.0100, 0.0235),
            (0.0135, 0.0215),
            (0.0370, 0.0205),
            (0.0395, 0.0265),
            (0.0430, 0.0275),
            (0.0505, 0.0275),
            (0.0505, 0.0135),
            (0.0462, 0.0128),
            (0.0462, 0.0000),
        ],
        v,
    )
}

/// A bishop: a tall mitre coming to a point, with a collar under it.
pub fn bishop_profile(v: f32) -> (f32, f32) {
    shaped(
        &[
            (0.0000, 0.0000),
            (0.0000, 0.0290),
            (0.0055, 0.0290),
            (0.0095, 0.0225),
            (0.0130, 0.0195),
            (0.0290, 0.0135),
            (0.0330, 0.0215),
            (0.0365, 0.0190),
            (0.0420, 0.0225),
            (0.0500, 0.0205),
            (0.0580, 0.0140),
            (0.0618, 0.0085),
            (0.0632, 0.0108),
            (0.0662, 0.0085),
            (0.0690, 0.0000),
        ],
        v,
    )
}

/// The slit across a bishop's mitre. Spec 0372.
///
/// **A dent and not a cut**, which is this building's answer to
/// every hole it has wanted: a merlon stands on the rim rather than
/// being taken out of it, and a slit is the same shape the other way
/// about. There is nothing here that subtracts one solid from
/// another, and adding a saw would be a week's work for one piece.
///
/// **So the lathe's radius is pulled in along a line.** A plane
/// tilted across the mitre meets the turned surface in a curve, and
/// the dent is deepest on that curve and gone a kerf's width either
/// side of it, which is the mark a saw leaves. It is cut off before
/// it comes round the front, so it is a bite out of one side rather
/// than a groove all the way round, and at the piece's widest it is
/// still half its depth, which is what puts the nick in the outline
/// that says bishop at a glance.
///
/// **It faces the player it belongs to.** Everything else on this
/// board faces the opponent, the knight included, because that is
/// how a set is laid out. A slit nobody can see is a slit nobody
/// asked for, and from a chair you see the near rank's backs.
pub const SLIT_AT: f32 = 0.0505;

/// How far the cut rises for each millimetre it travels toward the
/// slit's own side.
pub const SLIT_RISE: f32 = 0.45;

/// How wide the saw's mark is, measured up the piece.
pub const SLIT_WIDE: f32 = 0.0050;

/// How far in it bites at its deepest.
pub const SLIT_DEEP: f32 = 0.0030;

/// Where round the piece the mark has died out, as a distance in
/// front of the axis. Past this there is no dent at all.
pub const SLIT_ENDS: f32 = 0.0030;

/// How many sides the bishop is turned to, which is more than the
/// rest of the set because the slit has to be several steps across
/// and a mitre of sixteen would show it as one flat.
pub const BISHOP_SIDES: u32 = 48;

/// How many steps up the bishop, which is more than the rest for the
/// same reason: the mark is five millimetres of the piece's height.
pub const BISHOP_STEPS: u32 = 80;

/// One point of a bishop's surface, the slit included.
pub fn bishop_point(u: f32, v: f32) -> Vec3 {
    let (up, wide) = bishop_profile(v);
    let round = -u * std::f32::consts::TAU;
    let along = round.sin() * wide * 0.5;

    // how far this point sits from the cut, measured up the piece,
    // and how much of the mark is left this far round
    let gap = (up - (SLIT_AT - along * SLIT_RISE)).abs();
    // **Smoothed across, not a V.** A sharp apex lands between two
    // samples at one angle and on one at the next, which draws the
    // cut ragged. The building's own smoothstep flattens its floor,
    // which is a kerf's shape anyway.
    let edge = (1.0 - gap / (SLIT_WIDE * 0.5)).clamp(0.0, 1.0);
    let across = edge * edge * (3.0 - 2.0 * edge);
    let reach = ((SLIT_ENDS - along) / (SLIT_ENDS * 2.0)).clamp(0.0, 1.0);
    let out = wide * 0.5 - SLIT_DEEP * across * reach;

    vec3(round.cos() * out, up, round.sin() * out)
}

/// A bishop, turned and then marked.
pub fn bishop_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(BISHOP_SIDES, BISHOP_STEPS, bishop_point);

    mesh.compute_normals();

    mesh
}

/// A queen: a long stem, a collar flaring off it with the coronet
/// standing on it, and a finial above.
///
/// **The collar is a straight wall and not a shoulder.** Spec 0367.
/// A tooth on a sloped shoulder is a tooth standing on nothing you
/// can see, which is how the first coronet read; seven and a half
/// millimetres of upright under them is what makes them one thing.
pub fn queen_profile(v: f32) -> (f32, f32) {
    shaped(
        &[
            (0.0000, 0.0000),
            (0.0000, 0.0330),
            (0.0065, 0.0330),
            (0.0110, 0.0260),
            (0.0150, 0.0225),
            (0.0400, 0.0145),
            (0.0450, 0.0230),
            (0.0490, 0.0205),
            (0.0580, 0.0330),
            (0.0655, 0.0330),
            (0.0655, 0.0250),
            (0.0630, 0.0245),
            (0.0690, 0.0190),
            (0.0760, 0.0175),
            (0.0820, 0.0105),
            (0.0850, 0.0000),
        ],
        v,
    )
}

/// A king: the queen's turning, taller, under a crown and a cross.
///
/// The cross is [`CROSS_LONG`] and is not on this profile, because a
/// cross is the one thing on a chess piece that no wheel makes.
pub fn king_profile(v: f32) -> (f32, f32) {
    shaped(
        &[
            (0.0000, 0.0000),
            (0.0000, 0.0350),
            (0.0070, 0.0350),
            (0.0115, 0.0275),
            (0.0160, 0.0240),
            (0.0460, 0.0150),
            (0.0515, 0.0245),
            (0.0555, 0.0220),
            (0.0680, 0.0330),
            (0.0720, 0.0310),
            (0.0720, 0.0235),
            (0.0775, 0.0200),
            (0.0830, 0.0160),
            (0.0860, 0.0000),
        ],
        v,
    )
}

/// One row of a swept section, read between the rows either side of
/// it: how far up, how far forward of the piece's own square, how
/// wide across and how long fore and aft.
///
/// The knight's three parts are all built this way, so the reading is
/// written once. Spec 0370.
fn swept(rows: &[(f32, f32, f32, f32)], v: f32) -> (f32, f32, f32, f32) {
    let last = rows.len() - 1;
    let at = (v.clamp(0.0, 1.0) * last as f32).min(last as f32 - 1e-6);
    let n = at.floor() as usize;
    let how_far = at - n as f32;
    let (a, b) = (rows[n], rows[n + 1]);
    let tween = |from: f32, to: f32| from + (to - from) * how_far;

    (
        tween(a.0, b.0),
        tween(a.1, b.1),
        tween(a.2, b.2),
        tween(a.3, b.3),
    )
}

/// One point of a swept section's surface. Ahead is `+z`, which a
/// white piece is turned by nought and a black one by half a turn.
///
/// A quarter of the way round is the section's hindmost point and
/// three quarters its foremost, which is what [`silhouette`] reads
/// the knight's outline off rather than reading the tables again.
fn swept_point(rows: &[(f32, f32, f32, f32)], u: f32, v: f32) -> Vec3 {
    let (up, fore, wide, long) = swept(rows, v);
    let round = -u * std::f32::consts::TAU;

    vec3(
        round.cos() * wide * 0.5,
        up,
        fore + round.sin() * long * 0.5,
    )
}

/// A knight, which is the one piece no wheel makes.
///
/// **A swept section and not a lathe.** Every other piece here is a
/// solid of revolution and a knight is a horse's head: a lathe knight
/// is a pawn in a hat, which is the one thing a chess set cannot have.
/// The section is still a ring, but its middle walks forward as it
/// rises, which from above is what a neck running into a head is.
///
/// Horizontal slices, so the neck must lean rather than lie down: a
/// section through anything near level comes out as a smear. At this
/// size the neck is about sixty degrees and that is well inside it.
///
/// **Three sweeps and not one, since spec 0370.** A ring at a height
/// is one closed curve, so while the muzzle was the top of this
/// spine the jaw and the chest were the same tube and the wedge
/// between them was solid: the throat ran as a ramp from the chest
/// to the nose, which is what left a thumb with a nose on it. Air
/// under a chin is two rings at one height and no one sweep has
/// that. So this is the neck and the skull, [`MUZZLE`] is its own
/// sweep off the front of the skull, and the mane is a third
/// following the back of the neck. All three are rings at a height
/// in the piece's own frame, so [`knight_mesh`] is one mesh and the
/// room draws it as it draws the other five.
///
/// **The body stops short of the nose on purpose.** Its front edge
/// runs from ten and a half millimetres at the chest to not quite
/// sixteen at the brow, where it used to swell to thirty-two. The
/// reach is the muzzle's now, and the difference is the slot.
///
/// How tall it stands is the last row of its own spine and is not
/// written a second time here, which is what two lists of one thing
/// would be.
const SPINE: [(f32, f32, f32, f32); 16] = [
    (0.0000, 0.0000, 0.0000, 0.0000),
    (0.0000, 0.0000, 0.0300, 0.0300),
    (0.0055, 0.0000, 0.0300, 0.0300),
    (0.0090, 0.0000, 0.0245, 0.0250),
    (0.0130, -0.0015, 0.0215, 0.0240),
    (0.0195, -0.0020, 0.0195, 0.0250),
    (0.0265, -0.0020, 0.0190, 0.0250),
    (0.0325, -0.0025, 0.0185, 0.0235),
    (0.0375, -0.0030, 0.0185, 0.0210),
    (0.0420, -0.0020, 0.0172, 0.0196),
    (0.0465, -0.0015, 0.0162, 0.0186),
    (0.0505, -0.0022, 0.0150, 0.0176),
    (0.0535, -0.0040, 0.0135, 0.0160),
    (0.0560, -0.0062, 0.0120, 0.0130),
    (0.0580, -0.0080, 0.0080, 0.0085),
    (0.0595, -0.0090, 0.0000, 0.0000),
];

/// The muzzle, in the same four columns, running from inside the
/// skull down and forward to the nose. Spec 0370.
///
/// **Both ends close, and the far one is buried.** A sweep whose
/// last ring has any size at all leaves a hole you can see in
/// through, which is why the spine above starts and ends at nought
/// too. The top row here is a point half a millimetre forward and
/// forty-nine up, inside the skull, so nothing needs a cap and no
/// seam shows.
///
/// **It leaves the head as the whole front of it and not as a
/// spout.** The first cut of this was a tube fourteen millimetres
/// long rooted at the brow, and it read as a fin stuck on the side
/// of the head: a muzzle that reaches further forward than the head
/// has to overhang something, and what makes that read is the jaw
/// running on from the cheek rather than a lip jutting over a
/// hollow. So the first ring out is twenty-one and a half long,
/// which is the head's own section, and it narrows as it goes.
///
/// **The nose reaches no further than it did.** Thirty-one and a
/// half millimetres, against thirty-one and eight before. A
/// piece stands in the middle of a square seventy across, so nothing
/// may reach thirty-five from its middle, and a knight already spent
/// most of that. What this spec adds is the air behind the nose.
const MUZZLE: [(f32, f32, f32, f32); 14] = [
    (0.0558, -0.0045, 0.0000, 0.0000),
    (0.0545, -0.0030, 0.0048, 0.0050),
    (0.0530, -0.0012, 0.0072, 0.0082),
    (0.0515, 0.0006, 0.0086, 0.0108),
    (0.0500, 0.0023, 0.0096, 0.0126),
    (0.0485, 0.0041, 0.0100, 0.0140),
    (0.0470, 0.0058, 0.0102, 0.0148),
    (0.0440, 0.0094, 0.0102, 0.0152),
    (0.0400, 0.0140, 0.0100, 0.0152),
    (0.0360, 0.0183, 0.0096, 0.0148),
    (0.0330, 0.0212, 0.0090, 0.0138),
    (0.0310, 0.0214, 0.0080, 0.0110),
    (0.0290, 0.0216, 0.0056, 0.0062),
    (0.0283, 0.0216, 0.0000, 0.0000),
];

/// Where up the neck the mane starts and stops, as the body's own
/// `v`, and how far into the neck the crest is set.
///
/// **Read at the body's `v` rather than at a height.** The crest
/// follows the back of the neck, so its spine is the neck's own back
/// edge and a change to the neck moves the mane with it. The
/// alternative is a second table of where the back of the neck is,
/// which is the two lists that drift.
///
/// **Buried, and never flush.** Two faces in one plane that are both
/// on show speckle as you move, and this building has found that
/// seven times. Two millimetres of the crest are inside the neck.
/// How many sides the knight's neck and muzzle are drawn with.
///
/// **Three times the rest of the set, since spec 0374.** Sixteen is
/// plenty for a lathe, where every facet is the same facet. A
/// muzzle is a stack of ellipses running down and forward, and its
/// nose bridge is the front corner of each of them: at sixteen
/// sides that corner is two and a half millimetres across and the
/// bridge draws as a blade with a highlight down it. The bishop's
/// mitre went to forty-eight for the same reason in spec 0372.
pub const KNIGHT_SIDES: u32 = 48;

pub const MANE_FOOT: f32 = 0.33;
pub const MANE_POLL: f32 = 0.80;
pub const MANE_BURY: f32 = 0.0020;

/// The crest's locks: how wide it is and how deep front to back, at
/// ten steps from the withers to the poll.
///
/// **Stepped, or it is a sausage.** A crest of one thickness running
/// up a neck is a tube laid on it. The depth rises and falls four
/// times, so what stands proud is four locks with notches between
/// them, which is how a mane is carved at any size.
///
/// The ends are nought deep, so each closes to a point two
/// millimetres inside the neck.
const LOCKS: [(f32, f32); 10] = [
    (0.0000, 0.0000),
    (0.0055, 0.0055),
    (0.0060, 0.0070),
    (0.0060, 0.0042),
    (0.0062, 0.0072),
    (0.0062, 0.0044),
    (0.0060, 0.0070),
    (0.0058, 0.0042),
    (0.0055, 0.0064),
    (0.0000, 0.0000),
];

/// The knight's neck and skull at a step up its spine.
fn knight_at(v: f32) -> (f32, f32, f32, f32) {
    swept(&SPINE, v)
}

/// One point of the knight's neck and skull.
pub fn knight_point(u: f32, v: f32) -> Vec3 {
    swept_point(&SPINE, u, v)
}

/// How flat the top of the muzzle is: one is the ellipse the rest
/// of the piece is drawn with, and lower is squarer. Spec 0375.
pub const NOSE_FLAT: f32 = 0.62;

/// One point of the knight's muzzle.
///
/// **The nose bridge is a face and not an arc.** Jake, looking at
/// a black knight head on: *the muzzle looks like it doesn't have
/// a top.* From the front the muzzle's outline is inside the
/// skull's, so the only thing that can say it is there is how the
/// light sits on it, and an elliptical section hands the light one
/// smooth gradient from the brow to the chin. A horse's nasal bone
/// is flat and its cheeks fall away either side of it.
///
/// So the half of the ring that faces the nose is squared off:
/// raising the sine to a power under one pushes it out towards one
/// over most of the turn, which is a flat chord across the front
/// with a roll at each end of it. The half that goes into the head
/// keeps the arc, since a jaw is round and nothing can see it
/// anyway.
pub fn knight_muzzle(u: f32, v: f32) -> Vec3 {
    let (up, fore, wide, long) = swept(&MUZZLE, v);
    let round = -u * std::f32::consts::TAU;
    let along = round.sin();
    let flattened = match along > 0.0 {
        true => along.powf(NOSE_FLAT),
        false => along,
    };

    vec3(round.cos() * wide * 0.5, up, fore + flattened * long * 0.5)
}

/// One point of the knight's mane, which is a crest on the back of
/// the neck rather than a sweep of its own.
///
/// The section is `wide` across and `thick` front to back, and it is
/// placed so that its front edge sits [`MANE_BURY`] inside the
/// neck's back. So what stands proud is `thick - MANE_BURY`, and a
/// lock of nought thickness is a point inside the neck.
pub fn knight_mane(u: f32, v: f32) -> Vec3 {
    let along = MANE_FOOT + (MANE_POLL - MANE_FOOT) * v.clamp(0.0, 1.0);
    let (up, fore, _, long) = knight_at(along);
    let (wide, thick) = shaped(&LOCKS, v);
    let back = fore - long * 0.5 + MANE_BURY;
    let round = -u * std::f32::consts::TAU;

    vec3(
        round.cos() * wide * 0.5,
        up,
        back - thick * 0.5 + round.sin() * thick * 0.5,
    )
}

/// The knight, as the one mesh the room draws. Spec 0370.
///
/// **One mesh and not three.** The parts are all in the piece's own
/// frame, so joining them here costs the draw site nothing and keeps
/// the knight one entry in the room's array of six. `compute_normals`
/// averages by vertex rather than by position, so the three keep
/// their own normals where they meet and the muzzle reads as leaving
/// the skull rather than growing out of it.
pub fn knight_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(KNIGHT_SIDES, 30, knight_point);

    mesh.extend(&blitzkit::mesh::MeshData::surface(
        KNIGHT_SIDES,
        30,
        knight_muzzle,
    ));
    mesh.extend(&blitzkit::mesh::MeshData::surface(SIDES, 18, knight_mane));

    for hand in [1.0f32, -1.0] {
        mesh.extend(&blitzkit::mesh::MeshData::surface(SIDES, 12, |u, v| {
            knight_ear(hand, u, v)
        }));
    }

    mesh.compute_normals();

    mesh
}

/// The cross on top of the king: how long its arms are, how thick, and
/// where it sits.
/// The rook's battlement, and the queen's coronet. Spec 0365.
///
/// **The two things besides the cross that no wheel makes.** A
/// lathe turns a shape round its axis, so everything it makes is
/// the same all the way round, and the three parts of a chess set
/// that are not are the king's cross, the notches in a rook and the
/// points of a queen's crown. Without them the rook is a cylinder
/// with a hollow in it and the queen is a ball on a stem, which is
/// what they were.
///
/// **They stand on the rim rather than being cut out of it**, which
/// is the same shape the other way about and is the one this engine
/// can draw: there is no subtracting a box from a mesh here. So the
/// lathe's rim is the floor of the battlement and these are what
/// sits on it. `tests::the_battlement_keeps_inside_the_rim` holds
/// the two together, since the rim is a number in a profile and
/// this is a number beside it.
///
/// **Proud on both faces and never flush.** A merlon is a
/// millimetre wider than the wall it stands on, both inside and
/// out, because two faces in one plane that are both on show
/// speckle as you move, and this building has done that seven
/// times. Buried or proud, never level.
///
/// **How far round is a radius and the profile gives a diameter.**
/// `cellar::turned` halves the second column of a profile table, so
/// a rook whose rim reads 0.0275 is thirteen and a half millimetres
/// from its axis. These were read off that table and used as they
/// stood, which stood six blocks in a ring fifty-three millimetres
/// across round a rim twenty-seven millimetres across: a flower
/// hanging off the piece rather than a battlement on it. Jake, of
/// the queen's, which had it worse: *they should at least be
/// connected.* The test below compared the corner against the same
/// doubled rim and so agreed with the fault.
pub const MERLONS: usize = 6;
pub const MERLON_FROM: f32 = 0.0505;
pub const MERLON_AT: f32 = 0.0103;
pub const MERLON_UP: f32 = 0.0075;
pub const MERLON_WIDE: f32 = 0.0055;
pub const MERLON_DEEP: f32 = 0.0057;

/// How high a drawing reaches. Spec 0366.
///
/// **Not its quads added up**, which was the same number while
/// every quad was one band of a silhouette and they stacked with
/// no overlap. Spec 0365 put the battlement, the coronet and the
/// ears in as quads of their own on top of the bands, so adding
/// the heights counts the top of a piece twice over and the
/// queen's five points ten times. The panel stood its drawings on
/// that sum and hers fell off the bottom of her square.
///
/// Here rather than in the panel because the panel is not the
/// only thing that wants it.
pub fn glyph_tall(drawn: &[(f32, f32, f32, f32)]) -> f32 {
    drawn
        .iter()
        .map(|(up, tall, _, _)| up + tall * 0.5)
        .fold(0.0f32, f32::max)
}

/// A knight's ears. Spec 0366, and swept rather than boxed since
/// spec 0371.
///
/// **What made it a thumb.** Its section is an ellipse swept up the
/// spine, so the shape can have a muzzle and a jaw, since those are
/// a long section at a height, and cannot have an ear, since an ear
/// is two of something at one height. Jake, looking at the set: *the
/// knight just looks like a thumb.* Two boxes on the poll was the
/// same answer as the king's cross, and it worked at the distance
/// the room is seen from.
///
/// **Then they were two boxes.** Jake, a day later: *the ears do
/// read as rectangle slabs.* They do, because that is what they
/// were. An ear is the one thing on this piece that is a spike:
/// widest a third of the way up and a point at the top, which no
/// cube is at any size.
///
/// **Rings that stay level, and a centre that walks.** The boxes
/// leaned and splayed by two rotations, and a turned ring is no
/// longer level once you turn it, which puts a ring's own top and
/// bottom at different heights and leaves [`silhouette`] reading a
/// height that is not the height. So the lean and the splay are
/// slopes here rather than angles: the ring stays in its plane and
/// its middle walks back and out as it rises. Every part of this
/// knight is now read exactly where it is drawn.
pub const EARS_AT: f32 = 0.0062;
pub const EARS_FROM: f32 = 0.0530;
pub const EARS_BACK: f32 = -0.0030;

/// How far back and out the ear walks for each millimetre it rises,
/// which is what the two rotations were.
pub const EAR_LEAN: f32 = 0.325;
pub const EAR_SPLAY: f32 = 0.249;

/// How long fore and aft an ear's section is, against how wide. An
/// ear is flatter than it is broad, and the way round matters: a
/// horse's ear is a cup facing forward.
pub const EAR_DEEP_OF_WIDE: f32 = 0.84;

/// How wide the ear is at each step up its own height.
const EAR: [(f32, f32); 7] = [
    (0.0000, 0.0000),
    (0.0014, 0.0056),
    (0.0036, 0.0060),
    (0.0064, 0.0050),
    (0.0092, 0.0034),
    (0.0114, 0.0017),
    (0.0125, 0.0000),
];

/// One point of an ear's surface, `hand` being `1.0` for the one on
/// the piece's right and `-1.0` for the other.
///
/// **A rotation and not a mirror**, so both ears wind the same way
/// and neither is drawn inside out. The two differ by the sign of
/// the splay and of where they sit, which are a slope and an offset.
///
/// Its foot is a point inside the crest, so no end wants a cap.
pub fn knight_ear(hand: f32, u: f32, v: f32) -> Vec3 {
    let (up, wide) = shaped(&EAR, v);
    let round = -u * std::f32::consts::TAU;

    vec3(
        (EARS_AT + up * EAR_SPLAY) * hand + round.cos() * wide * 0.5,
        EARS_FROM + up,
        EARS_BACK - up * EAR_LEAN + round.sin() * wide * EAR_DEEP_OF_WIDE * 0.5,
    )
}

/// More of them and narrower, which is the difference between a
/// castle and a crown. Spec 0365.
///
/// **Six teeth on a collar, and not eight pips over a shoulder.**
/// Spec 0367. They stood at twice their radius, so the ring was
/// sixty millimetres across on a queen thirty-three millimetres
/// wide and nothing joined them; and five millimetres of tooth with
/// twenty-one of air between is a pip either way. The profile now
/// carries a straight collar for them to grow out of, which is the
/// one part of a crown a wheel can make, and each tooth is nearly
/// twice the width of the gap beside it.
pub const POINTS: usize = 6;
pub const POINT_FROM: f32 = 0.0655;
pub const POINT_AT: f32 = 0.0130;
pub const POINT_UP: f32 = 0.0085;
pub const POINT_WIDE: f32 = 0.0105;
pub const POINT_DEEP: f32 = 0.0040;

/// Where each of them stands: the middle of the block, how far
/// round the piece it is turned, and how big it is. Spec 0365.
///
/// **One account of it, read by the room and by the diagram.** The
/// wing draws these as boxes and `glyph` has to widen the right
/// bars of the flat drawing by the same amount, which is the same
/// fact asked twice. Anything else is the two lists that drift.
pub fn crown(piece: Piece) -> Vec<(Vec3, Quat, Vec3)> {
    // **And no longer the knight's ears.** They were two boxes here
    // until spec 0371 made them swept and put them in the knight's
    // own mesh, which is where everything a box cannot be belongs.
    let (count, from, at, up, wide, deep) = match piece {
        Piece::Rook => (
            MERLONS,
            MERLON_FROM,
            MERLON_AT,
            MERLON_UP,
            MERLON_WIDE,
            MERLON_DEEP,
        ),
        Piece::Queen => (
            POINTS, POINT_FROM, POINT_AT, POINT_UP, POINT_WIDE, POINT_DEEP,
        ),
        _ => return Vec::new(),
    };

    (0..count)
        .map(|n| {
            let turn = n as f32 / count as f32 * std::f32::consts::TAU;

            (
                vec3(turn.sin() * at, from + up * 0.5, turn.cos() * at),
                Quat::from_rotation_y(turn),
                vec3(wide, up, deep),
            )
        })
        .collect()
}

/// What a flat drawing shows of them: a quad each, in the same
/// (up, tall, across, wide) that [`glyph`] returns. Spec 0365.
///
/// **The gaps are the whole point.** A silhouette is a stack of
/// bars, so widening the top bar by the width of a battlement
/// draws a goblet, which is what the first cut of this did. A rook
/// in a diagram is a wall with slots in it and has been for two
/// hundred years, so each block the side of the piece shows gets
/// its own quad.
///
/// **Three and five, and not the room's six of each.** The room
/// draws the real ring; this draws the convention, which is what a
/// printed diagram has shown at every size for two hundred years.
/// It was also what read at thirty points, and spec 0368 took the
/// panel to forty-one, so the resolution half of the argument has
/// gone and the convention half has not. The heights and the width
/// are the room's own numbers, so a block that moves there moves
/// here.
pub fn crown_glyph(piece: Piece) -> Vec<(f32, f32, f32, f32)> {
    // **And nothing of the knight.** Its ears were two quads here,
    // standing in for two boxes, until spec 0371 swept them: they
    // are part of its mesh now, so `silhouette` reads them where it
    // reads its muzzle and its mane and this has nothing to add.

    // **The king's cross, drawn fatter than it is.** Spec 0367. It
    // was folded into the bands of the silhouette, which is honest
    // and illegible: four millimetres of upright is one pixel at
    // thirty across, so the king's top read as a taper with a nick
    // in it and Jake could not tell him from the bishop. Here it is
    // two quads with air either side of the upright, at the
    // drawing's proportions rather than the room's, the same licence
    // the three merlons and five points below already take.
    //
    // **The upright is drawn a quarter taller than it is, and the
    // arms sit at a third of it.** Spec 0368. What says cross rather
    // than cap is the pale pip standing over the bar, and that pip
    // is what [`DIAGRAM_LINE`] used to eat whole. Lowering the arms
    // alone cannot buy it: the bar is already a millimetre off the
    // shoulder the cross grows out of, and the two merge into a flat
    // cap before the pip is worth anything. So the upright grows
    // instead, which the king has the room for: he reaches 0.100 of
    // [`TALLEST`]'s 0.105 and this takes him to 0.104.
    if piece == Piece::King {
        let thick = CROSS_THICK * 1.8;
        let up = CROSS_UP * 1.25;

        return vec![
            (CROSS_FROM + up * 0.5, up, 0.0, thick),
            (CROSS_FROM + up * 0.30, thick, 0.0, CROSS_LONG * 3.0),
        ];
    }

    let (from_up, up, half, blocks, gap, point) = match piece {
        Piece::Rook => (
            MERLON_FROM,
            MERLON_UP,
            MERLON_AT + MERLON_DEEP * 0.5,
            3,
            0.5,
            false,
        ),
        Piece::Queen => (
            POINT_FROM,
            POINT_UP,
            POINT_AT + POINT_DEEP * 0.5,
            5,
            1.0,
            true,
        ),
        _ => return Vec::new(),
    };

    // the blocks fill the width with a gap between each pair, so
    // the ends land on the edges
    let wide = half * 2.0 / (blocks as f32 + (blocks - 1) as f32 * gap);
    let step = wide * (1.0 + gap);

    (0..blocks)
        .flat_map(|n| {
            let across = -half + n as f32 * step + wide * 0.5;

            // **The queen's taper, in two steps.** A quad cannot
            // come to a point, so a point is a block with a
            // narrower block on it, which at thirty pixels is the
            // difference between a crown and a second rook: they
            // were the same drawing until this went in.
            match point {
                true => vec![
                    (from_up + up * 0.25, up * 0.5, across, wide),
                    (from_up + up * 0.75, up * 0.5, across, wide * 0.5),
                ],
                false => vec![(from_up + up * 0.5, up, across, wide)],
            }
        })
        .collect()
}

pub const CROSS_LONG: f32 = 0.0130;
pub const CROSS_UP: f32 = 0.0155;
pub const CROSS_THICK: f32 = 0.0040;
pub const CROSS_FROM: f32 = 0.0845;

/// How tall each piece stands, the king's cross counted.
///
/// Only the tests ask for it, as with `people::ARM_REACH`: nothing
/// drawn needs to know how tall a piece is, since each mesh carries
/// its own height, and a `pub fn` nobody calls is dead code the gate
/// will not have.
///
/// **The highest the profile reaches and not where it ends.** A
/// rook's turning comes back down into the hollow in its top, so the
/// last row of that table is seven millimetres under the crown.
#[cfg(test)]
pub fn tall(piece: Piece) -> f32 {
    let highest = |profile: fn(f32) -> (f32, f32)| {
        (0..=200)
            .map(|n| profile(n as f32 / 200.0).0)
            .fold(0.0f32, f32::max)
    };

    match piece {
        Piece::Pawn => highest(pawn_profile),
        Piece::Rook => highest(rook_profile),
        // **Its ear and not its crest, since spec 0371.** The ears
        // were boxes and `glyph_tall` below took them in; now they
        // are swept into the mesh, so the highest of the knight's
        // four parts is this one's own last row.
        Piece::Knight => knight_at(1.0).0.max(knight_ear(1.0, 0.0, 1.0).y),
        Piece::Bishop => highest(bishop_profile),
        Piece::Queen => highest(queen_profile),
        Piece::King => CROSS_FROM + CROSS_UP,
    }
    .max(glyph_tall(&crown_glyph(piece)))
}

/// The pieces's two woods.
///
/// **Not the board's two.** Boxwood and walnut are what the squares
/// are and a set out of the same shop is the same two woods, which is
/// a set you cannot read: a walnut piece on a walnut square is one
/// shape. These stand off the squares in both directions, pale over
/// pale and the dark nearer ebony than walnut, which is what every
/// real set does and for this reason.
pub const PIECE_PALE: Vec4 = vec4(0.84, 0.76, 0.58, 1.0);
pub const PIECE_DARK: Vec4 = vec4(0.130, 0.095, 0.072, 1.0);

/// Whether you are standing in this room, which is `holds` plus the
/// storey. Spec 0364.
///
/// **`holds` is a plan and not a volume**, which is right for the
/// job it was written for in spec 0358: it filters the wing's
/// ceiling pendants, and those are all on one storey, so height
/// never came into it. Asked instead whether an eye is in this
/// room it answers yes to every eye above it as well, and the
/// glass room's own camera stands at 3.5 directly over the chess
/// table. That turned the board's lamp into a caster one storey up
/// and pushed one of the gallery's out of the engine's cap of two,
/// which `the_glass_room_is_drawn` caught with a quarter of its
/// pixels moved: the ceiling, the columns and three plinths all
/// lit by a different lamp.
pub fn standing_in(reaches: f32, at: Vec3) -> bool {
    holds(reaches, at) && at.y < crate::room::TALL
}

/// What the shade over the board gives off. Spec 0364.
///
/// **The study's own warmth, biased hard enough to survive the
/// clamp.** `aim::fitting` multiplies a lamp's colour by about a
/// third again, so `study::SCONCE_COLOUR` at (1.0, 0.82, 0.56) comes
/// out (1.34, 1.10, 0.75) and the first two channels clip: the shade
/// over the board rendered as a flat white hexagon, the brightest
/// thing in a room whose other light is a fire. The garden's lantern
/// already solved this and says so in its own comment, that the
/// warmth has to survive the clamp rather than be put in before it.
///
/// So the blue is cut rather than the red raised. The light it
/// throws is `study::SCONCE_COLOUR` still and is not touched here:
/// this is the shade you look at, not the lamp inside it.
pub const SHADE: Vec3 = vec3(1.0, 0.60, 0.26);

/// The wax on them. Spec 0364.
///
/// **Because a turned thing with no highlight is a turned thing you
/// cannot see is turned.** The pieces went in on `push_plain`, which
/// is `NO_SHINE`, so every one of them was pure diffuse: the beads,
/// the collars and the swell of a bishop all shaded as one smooth
/// fall of light and the set read as chalk. A lathe's whole point is
/// that the highlight runs round the curve, and a rounded thing is
/// the one shape where losing the specular loses the form.
///
/// Broader than `aim::MATTE`, since shininess is a power and a
/// smaller number is a wider highlight: wax on close-grained wood
/// gives a soft sheen a couple of centimetres across and not a
/// pinpoint, which `aim::DULL` at 900 would be.
pub const WAX: f32 = 40.0;

/// The chequer, as a picture: eight by eight, and nothing else.
///
/// **No border in it.** The board is sunk into a top that is half a
/// metre wider than it, so the frame round the squares is the table.
pub const SQUARES: u32 = 8;
/// Sixty-four and not thirty-two, which is what it was while every
/// square was one flat colour. Spec 0364: a square is a piece of
/// veneer with grain in it now, and grain at thirty-two texels to a
/// square is four lines and a stripe.
pub const SQUARE_PX: u32 = 64;

/// Boxwood and walnut, which is what a board is made of when the table
/// under it is the study's own wood.
const PALE: [u8; 3] = [199, 179, 133];
const DARK: [u8; 3] = [72, 44, 30];

pub fn chequer() -> blitzkit::texture::TextureData {
    let wide = SQUARES * SQUARE_PX;
    let mut pixels = vec![0u8; (wide * wide * 4) as usize];
    let mut rng = 0x5EED_0C45u32;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // **Painted square by square and not texel by texel**, so the
    // parity is asked of `square_is_pale` once for each square of the
    // board rather than worked out again in picture coordinates. The
    // two said the same thing by arithmetic that happened to agree,
    // which is how the picture came out the negative of a board and
    // nothing noticed.
    for rank in 0..SQUARES {
        for file in 0..SQUARES {
            let (column, row) = texel_of(file, rank);
            let shade = match square_is_pale(file, rank) {
                true => PALE,
                false => DARK,
            };

            // **A square is its own piece of veneer.** Spec 0364.
            // One tone for the whole of it, decided before any texel
            // is laid, which is `carpet::boards`' rule and is the
            // difference between a board made of wood and a board
            // the colour of wood. Narrow on the dark squares, since
            // the same swing on walnut reads as dirt.
            let swing = match square_is_pale(file, rank) {
                true => 13,
                false => 7,
            };
            let tone = (next() % swing) as i32 - swing as i32 / 2;
            // and the grain, which runs down the board the way a
            // board is cut rather than turning at every square: one
            // offset per column, held the whole way down, so it
            // comes out as lines and not as noise.
            //
            // **Smoothed over three columns**, because a fresh
            // number per column is a texel-wide stripe and reads as
            // corduroy rather than as wood. Averaging three gives
            // bands a few texels across, which is what grain is.
            let rough: Vec<i32> = (0..SQUARE_PX + 2)
                .map(|_| (next() % 9) as i32 - 4)
                .collect();
            let lines: Vec<i32> = (0..SQUARE_PX as usize)
                .map(|n| (rough[n] + rough[n + 1] + rough[n + 2]) / 3)
                .collect();

            for y in row * SQUARE_PX..(row + 1) * SQUARE_PX {
                for x in column * SQUARE_PX..(column + 1) * SQUARE_PX {
                    let at = ((y * wide + x) * 4) as usize;
                    let grain = lines[(x - column * SQUARE_PX) as usize];
                    let of = |n: usize| (shade[n] as i32 + tone + grain).clamp(0, 255) as u8;

                    pixels[at..at + 4].copy_from_slice(&[of(0), of(1), of(2), 255]);
                }
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, wide, pixels)
}

#[cfg(test)]
mod tests {

    /// Spec 0366: a drawing is as high as the piece it draws.
    ///
    /// **The bug was a sum**, and the control is that same sum:
    /// for anything with a battlement, a coronet or an ear the
    /// quads added up come to more than the piece is high, which
    /// is what dropped the queen off the bottom of her square.
    #[test]
    fn a_drawing_is_as_high_as_its_piece() {
        for piece in [
            Piece::Pawn,
            Piece::Rook,
            Piece::Knight,
            Piece::Bishop,
            Piece::Queen,
            Piece::King,
        ] {
            let high = drawn_tall(piece, BARS);

            assert!(
                (high - tall(piece)).abs() < 1e-4,
                "{:?} is {:.4} high and its drawing reaches {:.4}",
                piece,
                tall(piece),
                high
            );
        }

        // **The control: the turning alone is short.** For three of
        // them the silhouette stops below the top of the piece, so
        // a drawing stood on its last rung sits in the wrong place.
        // This is the same fault spec 0366 found as a sum and 0368
        // would have found again as a strip.
        //
        // **The queen is not one of them, since 0367.** Her coronet
        // stands on a collar partway up her and her finial is above
        // it, so her teeth no longer reach past her own turning. She
        // was in this list and it failed here, which is the control
        // doing its job on the list rather than on the code.
        //
        // **Nor the knight, since 0371.** Its ears were the two
        // blocks that reached past its silhouette and they are
        // swept into the mesh now, so the silhouette is the whole
        // of it and there is nothing left over to find.
        for piece in [Piece::Rook, Piece::King] {
            let turning = silhouette_tall(&silhouette(piece, BARS));

            assert!(
                turning < drawn_tall(piece, BARS) - 1e-4,
                "{:?}: the turning reaches {:.4} and the whole piece {:.4}, \
                 so reading the silhouette alone was not wrong and this \
                 proves nothing",
                piece,
                turning,
                drawn_tall(piece, BARS)
            );
        }
    }

    /// Spec 0365: a merlon sits on the rim rather than past it.
    ///
    /// **Corners and not faces**, which is the whole of the fault
    /// this holds. A box across a circle is a chord, so its
    /// corners reach further from the axis than its middle, and
    /// placing the face level with the rim put a ring of points
    /// round the rook that read as a flower. The check is the
    /// corner.
    ///
    /// And not flush either: a face in the same plane as the one
    /// behind it speckles as you walk, which this building has
    /// done seven times.
    #[test]
    fn the_battlement_keeps_inside_the_rim() {
        for (piece, profile) in [
            (Piece::Rook, rook_profile as fn(f32) -> (f32, f32)),
            (Piece::Queen, queen_profile as fn(f32) -> (f32, f32)),
        ] {
            let (from_up, _, half) = match piece {
                Piece::Rook => (MERLON_FROM, MERLON_UP, MERLON_WIDE * 0.5),
                _ => (POINT_FROM, POINT_UP, POINT_WIDE * 0.5),
            };
            let (at, deep) = match piece {
                Piece::Rook => (MERLON_AT, MERLON_DEEP),
                _ => (POINT_AT, POINT_DEEP),
            };

            // what the turning is at the height the block stands on
            let mut rim = 0.0f32;

            for n in 0..=4000 {
                let (up, wide) = profile(n as f32 / 4000.0);

                if (up - from_up).abs() < 5e-4 {
                    rim = rim.max(wide);
                }
            }

            assert!(rim > 0.0, "{:?} has no turning at {}", piece, from_up);

            let corner = (half * half + (at + deep * 0.5).powi(2)).sqrt();

            // **The profile's second number is a diameter**, since
            // `cellar::turned` halves it, so the rim is half of it.
            let rim = rim * 0.5;

            assert!(
                corner < rim,
                "{:?}: a block's corner reaches {:.4} and the rim is {:.4}, so \
                 the ring of them is a flower",
                piece,
                corner,
                rim
            );
            assert!(
                rim - corner > 1e-4,
                "{:?}: a block's corner is flush with the rim at {:.4}, which \
                 speckles",
                piece,
                corner
            );
        }
    }

    /// Spec 0365: the flat drawing shows the gaps, not a wide bar.
    ///
    /// **Air between the blocks is what makes it a rook.** The
    /// first cut widened the top band of the silhouette by the
    /// battlement's width, which draws a goblet. This holds that
    /// the top of the drawing is several quads with space between
    /// them, and that the queen's are not the rook's, and that the
    /// king's cross is a cross.
    #[test]
    fn a_crowned_piece_is_drawn_with_gaps_in_its_top() {
        let rook = crown_glyph(Piece::Rook);
        let queen = crown_glyph(Piece::Queen);

        assert_eq!(rook.len(), 3, "a rook wants three merlons drawn");
        assert_eq!(queen.len(), 10, "a queen wants five points, in two steps");
        assert!(
            crown_glyph(Piece::Knight).is_empty(),
            "a knight's ears are swept into its own mesh since spec 0371, so \
             nothing here stands in for them"
        );
        assert_eq!(
            crown_glyph(Piece::King).len(),
            2,
            "a king wants an upright and a pair of arms"
        );

        // the gap between the first two merlons is real air
        let (_, _, one, wide_one) = rook[0];
        let (_, _, two, _) = rook[1];

        assert!(
            two - one > wide_one,
            "the merlons touch: {:.4} apart and {:.4} wide",
            two - one,
            wide_one
        );

        // and the two pieces are not the same drawing
        assert_ne!(
            rook.len(),
            queen.len(),
            "the queen and the rook are drawn alike"
        );

        for piece in [Piece::Pawn, Piece::Bishop] {
            assert!(
                crown_glyph(piece).is_empty(),
                "{:?} has no battlement, no coronet and no ears",
                piece
            );
        }

        // **The king's upright stands clear on both sides.** Spec
        // 0367. The arms are the wide quad and the upright the
        // narrow one, and the whole point of drawing them rather
        // than folding them into the silhouette is that the air
        // either side of the upright is what reads as a cross. A
        // cross whose upright is as wide as its arms is a post.
        let king = crown_glyph(Piece::King);
        let (_, _, _, upright) = king[0];
        let (_, _, _, arms) = king[1];

        assert!(
            arms > upright * 1.5,
            "the king's arms are {:.4} and his upright {:.4}, which draws a \
             post rather than a cross",
            arms,
            upright
        );

        // **The knight's ear is behind the middle of the piece.**
        // It is the one of these that is not a ring round an axis
        // and the one piece drawn from the side, so what holds it
        // is where it sits rather than how many there are: an ear
        // that came out level with the muzzle would be a horn.
        for (_, _, along, _) in crown_glyph(Piece::Knight) {
            assert!(
                along < 0.0,
                "the knight's ear is at {:.4}, which is forward of its own neck",
                along
            );
        }
    }

    /// Spec 0368: the pale pip over the king's arms survives the
    /// line drawn round him.
    ///
    /// **Which is the whole of whether he is a cross or a cap**, and
    /// the thing that was false for three rounds without anything
    /// saying so. The line round a piece used to be `across * 0.055`,
    /// a twentieth of a square at every size, so the panel could not
    /// be made sharper by growing it: the clear above the arms grew
    /// at exactly the rate the line that filled it did. Jake asked
    /// why not, and the answer was that nothing made the line a
    /// proportion in the first place.
    ///
    /// So this asks in points, at the panel the room actually draws,
    /// and it is the one test here that would fail against the old
    /// rule. It is also why the arms sit at 0.36 of the upright
    /// Spec 0376: the board in the corner hangs under the writing and
    /// not through it.
    ///
    /// **Jake:** *the hud interferes though with the miniboard, can't
    /// really read either there.* Two things over one patch of screen
    /// and neither legible. Walked over plates from one line to a tall
    /// card, and then over a window too short for both, where the board
    /// goes to the floor rather than off the bottom.
    #[test]
    fn the_board_in_the_corner_hangs_under_the_writing() {
        let window = (1600.0, 1200.0);

        for under in [0.0f32, 60.0, 200.0, 470.0, 620.0] {
            let (middle, size) = panel(window, under);
            let top = middle.y - size.y * 0.5;

            assert!(
                top >= under,
                "a plate down to {} leaves the board's top at {}",
                under,
                top
            );
            assert!(
                middle.y + size.y * 0.5 <= window.1,
                "a plate down to {} puts the board off the bottom",
                under
            );
        }

        // and the control: a window with no room for both puts it on
        // the floor rather than past it
        let short = (1600.0, 500.0);
        let (middle, size) = panel(short, 400.0);

        assert!(
            middle.y + size.y * 0.5 <= short.1,
            "a short window puts the board off the bottom"
        );
    }

    /// rather than 0.42: the margin at 0.42 was under a point, which
    /// is a test on its own boundary.
    #[test]
    fn the_king_keeps_a_pip_over_his_arms() {
        let across = panel_square((1200.0, 948.0), 0.0, 4, 0).1.x;
        let how_big = glyph_scale(across);

        let king = crown_glyph(Piece::King);
        let (upright_up, upright_tall, _, _) = king[0];
        let (arms_up, arms_tall, _, _) = king[1];

        let pip = (upright_up + upright_tall * 0.5 - (arms_up + arms_tall * 0.5)) * how_big;

        assert!(
            pip > DIAGRAM_LINE * 2.0,
            "the pip over the king's arms is {:.2} points and the line round \
             him is {:.2}, so the line eats it",
            pip,
            DIAGRAM_LINE
        );

        // **And the control: the rule this replaced.** A twentieth
        // of a square was 2.85 points against a pip of 2.6, so the
        // old line swallowed the pip whole however big the panel
        // was made.
        assert!(
            pip < across * 0.055 * 2.0,
            "a line of a twentieth of a square would have left the pip \
             standing, so this proves nothing"
        );
    }
    use super::*;
    use blitzkit::renderer::flame::tall_of;

    const REACHES: f32 = 9.5;

    /// How much room a body wants to get past a thing.
    ///
    /// A body is 0.9 across, and the skill this building is furnished by
    /// says anywhere somebody has to stand or pass wants about 1.05
    /// clear.
    const PASSES: f32 = 1.05;

    /// How high a thing has to start to be over a body rather than in
    /// its way. The wing's upper storey is a floor at 3.2 and the stair
    /// climbs to it, so most of what is near here is over your head.
    const OVERHEAD: f32 = 1.9;

    fn whole(pieces: Vec<Part>) -> Aabb {
        pieces
            .into_iter()
            .map(|one| Aabb::from_center_size(one.at, one.size))
            .reduce(|a, b| Aabb::new(a.min.min(b.min), a.max.max(b.max)))
            .expect("nothing is here")
    }

    /// Spec 0356: the board is let into the top and does not lie on it.
    ///
    /// **Two exposed faces in one plane fight**, and this building has
    /// found that seven times. A board laid on a table is the eighth: its
    /// underside and the top's face are the same plane over the whole of
    /// the board, and the speckle moves as you walk round it.
    #[test]
    fn the_board_is_sunk_into_the_top() {
        let pieces = table(REACHES);
        let top = Aabb::from_center_size(pieces[0].at, pieces[0].size);
        let board = Aabb::from_center_size(pieces[1].at, pieces[1].size);

        assert_eq!(pieces[1].of, Of::Board, "the second piece is the board");

        assert!(
            board.min.y < top.max.y - 1e-3,
            "the board's underside is at {:.3} and the top's face is at \
             {:.3}, so the two are one plane",
            board.min.y,
            top.max.y
        );

        assert!(
            board.max.y > top.max.y + 1e-3,
            "the board is at {:.3} and the top's face is at {:.3}, so \
             there is nothing to see of it",
            board.max.y,
            top.max.y
        );

        assert!(
            board.min.x > top.min.x && board.max.x < top.max.x,
            "the board runs {:.2} to {:.2} and the top {:.2} to {:.2}, so \
             it is not framed by the wood it is let into",
            board.min.x,
            board.max.x,
            top.min.x,
            top.max.x
        );
    }

    /// Spec 0356: thirty-two pieces, each standing on its own square.
    #[test]
    fn the_pieces_stand_on_their_own_squares() {
        let all = pieces(REACHES);
        let face = UP + BOARD_PROUD;

        assert_eq!(all.len(), 32, "a set is thirty-two pieces");
        assert_eq!(
            all.iter().filter(|one| one.white).count(),
            16,
            "half of them are white"
        );

        let mut taken: Vec<(u32, u32)> = Vec::new();

        for one in &all {
            assert!(
                (one.at.y - face).abs() < 1e-5,
                "a piece stands at {:.4} and the board's face is {:.4}",
                one.at.y,
                face
            );

            // which square it is on, read back off where it is
            let at = at(REACHES);
            let file = ((one.at.x - (at.x - BOARD * 0.5)) / SQUARE).floor();
            let rank = ((one.at.z - (at.z - BOARD * 0.5)) / SQUARE).floor();

            assert!(
                (0.0..SQUARES as f32).contains(&file) && (0.0..SQUARES as f32).contains(&rank),
                "a piece stands off the board at file {} rank {}",
                file,
                rank
            );

            let square = (file as u32, rank as u32);

            assert!(
                !taken.contains(&square),
                "two pieces stand on file {} rank {}",
                square.0,
                square.1
            );
            taken.push(square);
        }

        // and only on the two ranks each side
        for (_, rank) in &taken {
            assert!(
                *rank < 2 || *rank > 5,
                "a piece stands on rank {}, which nobody has moved to",
                rank
            );
        }
    }

    /// Spec 0356: the queen stands on her own colour.
    ///
    /// **Which is what decides which way the files run.** The set does
    /// not get to say where the a file is; the chequer does. Read the
    /// back rank the other way round and the queen is on the king's
    /// square, which is the one mistake in a set-up that everybody
    /// who plays sees at once.
    #[test]
    fn the_queens_stand_on_their_own_colour() {
        let whose = |one: &Stands| square_of(REACHES, one.at);
        let all = pieces(REACHES);
        let one_of = |piece: Piece, white: bool| {
            all.iter()
                .find(|one| one.piece == piece && one.white == white)
                .map(whose)
                .expect("the set has both of these")
        };

        let (white_queen, black_queen) = (one_of(Piece::Queen, true), one_of(Piece::Queen, false));
        let (white_king, black_king) = (one_of(Piece::King, true), one_of(Piece::King, false));

        assert!(
            square_is_pale(white_queen.0, white_queen.1),
            "the white queen stands on file {} rank {}, which is dark",
            white_queen.0,
            white_queen.1
        );
        assert!(
            !square_is_pale(black_queen.0, black_queen.1),
            "the black queen stands on file {} rank {}, which is pale",
            black_queen.0,
            black_queen.1
        );
        assert_eq!(
            white_queen.0, black_queen.0,
            "the two queens are on files {} and {} and should face each other",
            white_queen.0, black_queen.0
        );
        assert_eq!(
            white_king.0, black_king.0,
            "and so should the two kings, on {} and {}",
            white_king.0, black_king.0
        );
        assert!(
            white_king.0.abs_diff(white_queen.0) == 1,
            "the king stands on file {} and the queen on {}",
            white_king.0,
            white_queen.0
        );
    }

    /// Spec 0356: six shapes, in the proportion a set is cut to, and
    /// none of them over its own square.
    #[test]
    fn a_set_is_six_shapes_cut_to_its_board() {
        let order = [
            Piece::Pawn,
            Piece::Rook,
            Piece::Knight,
            Piece::Bishop,
            Piece::Queen,
            Piece::King,
        ];

        for pair in order.windows(2) {
            assert!(
                tall(pair[1]) > tall(pair[0]) + 0.003,
                "a {:?} stands {:.4} and a {:?} {:.4}, which is the same piece twice",
                pair[0],
                tall(pair[0]),
                pair[1],
                tall(pair[1])
            );
        }

        assert!(
            tall(Piece::King) > SQUARE * 1.3,
            "a king {:.4} tall on a square of {:.3} is a draughtsman",
            tall(Piece::King),
            SQUARE
        );
        assert!(
            tall(Piece::Pawn) < SQUARE * 0.8,
            "a pawn {:.4} tall on a square of {:.3} is a bishop",
            tall(Piece::Pawn),
            SQUARE
        );

        // and nothing hangs over the square it stands on
        let half = SQUARE * 0.5;
        let widest = |profile: fn(f32) -> (f32, f32)| {
            (0..=200)
                .map(|n| profile(n as f32 / 200.0).1)
                .fold(0.0f32, f32::max)
        };

        for (what, wide) in [
            ("a pawn", widest(pawn_profile)),
            ("a rook", widest(rook_profile)),
            ("a bishop", widest(bishop_profile)),
            ("a queen", widest(queen_profile)),
            ("a king", widest(king_profile)),
        ] {
            assert!(
                wide * 0.5 < half,
                "{} is {:.4} across on a square of {:.3}",
                what,
                wide,
                SQUARE
            );
        }

        // the knight's nose reaches further than its base does, and
        // since spec 0370 the nose is not even part of the same
        // sweep: a muzzle or a mane that hangs over the square would
        // have gone unread had this kept asking the body alone
        let ear = |u, v| knight_ear(1.0, u, v);
        let knight: [&dyn Fn(f32, f32) -> Vec3; 4] =
            [&knight_point, &knight_muzzle, &knight_mane, &ear];

        for part in knight {
            for n in 0..=200 {
                let at = part(0.25, n as f32 / 200.0);
                let behind = part(0.75, n as f32 / 200.0);

                for reach in [at.z.abs(), behind.z.abs(), at.x.abs()] {
                    assert!(
                        reach < half,
                        "a knight reaches {:.4} on a square of {:.3}",
                        reach,
                        SQUARE
                    );
                }
            }
        }
    }

    /// Spec 0356: and the knight is not a lathe.
    ///
    /// **A lathe knight is a pawn in a hat.** Five of the six come off
    /// the wheel and the sixth cannot: a horse's head is longer than
    /// it is wide and its middle is not over its own foot.
    ///
    /// **Read at a height across the whole piece, since spec 0370.**
    /// This asked the body's own table, which held while the muzzle
    /// was the top of it. It is not any more: a neck on its own is
    /// nearly round and so is a muzzle on its own, and what no wheel
    /// makes is the two of them at one height with the nose out in
    /// front of the throat.
    #[test]
    fn a_knight_is_not_a_lathe() {
        const STEPS: usize = 400;

        // the height of the muzzle's middle, where the neck, the
        // muzzle and the mane are all on show
        let at = 0.0345;
        let window = 0.0012;
        let (mut across, mut hind, mut fore) = (0.0f32, f32::INFINITY, f32::NEG_INFINITY);

        let ear = |u, v| knight_ear(1.0, u, v);
        let knight: [&dyn Fn(f32, f32) -> Vec3; 4] =
            [&knight_point, &knight_muzzle, &knight_mane, &ear];

        for part in knight {
            for n in 0..=STEPS {
                let v = n as f32 / STEPS as f32;
                let side = part(0.0, v);

                if (side.y - at).abs() > window {
                    continue;
                }

                across = across.max(side.x * 2.0);
                hind = hind.min(part(0.25, v).z);
                fore = fore.max(part(0.75, v).z);
            }
        }

        assert!(
            fore - hind > across * 1.8,
            "at {:.4} up the knight is {:.4} across and {:.4} fore and aft, \
             which is round",
            at,
            across,
            fore - hind
        );
        assert!(
            (fore + hind) * 0.5 > 0.004,
            "its middle at {:.4} up sits {:.4} forward of its own axis, so it \
             stands over its own foot like a turning",
            at,
            (fore + hind) * 0.5
        );
        assert!(
            knight_point(0.0, 1.0).z < fore - 0.020,
            "the crown is at {:.4} against a nose at {:.4}, so nothing is \
             pulled back behind the face",
            knight_point(0.0, 1.0).z,
            fore
        );
    }

    /// Spec 0370: and it has a throat.
    ///
    /// **What made it a thumb.** One sweep is one ring at a height,
    /// so while the muzzle was the top of the spine the jaw and the
    /// chest were the same tube and the wedge between them was
    /// solid. Two rings at one height is the whole of the change.
    #[test]
    fn the_knight_has_air_under_its_chin() {
        const STEPS: usize = 400;

        let edge = |part: fn(f32, f32) -> Vec3, at: f32| {
            let (mut hind, mut fore) = (f32::INFINITY, f32::NEG_INFINITY);

            for n in 0..=STEPS {
                let v = n as f32 / STEPS as f32;
                let (back, front) = (part(0.25, v), part(0.75, v));

                if (front.y - at).abs() <= 0.0008 {
                    hind = hind.min(back.z);
                    fore = fore.max(front.z);
                }
            }

            (hind, fore)
        };

        let mut widest = 0.0f32;

        for n in 0..=40 {
            let at = 0.030 + (0.042 - 0.030) * n as f32 / 40.0;
            let (_, neck) = edge(knight_point, at);
            let (jaw, _) = edge(knight_muzzle, at);

            if neck.is_finite() && jaw.is_finite() {
                widest = widest.max(jaw - neck);
            }
        }

        assert!(
            widest > 0.006,
            "the widest air between the front of the neck and the back of the \
             muzzle is {:.4}, so the throat is a ramp",
            widest
        );

        // **The control: the muzzle has to be out on its own.** Were
        // it still the top of the body's spine there would be
        // nothing for the slot to be between, and the reach above
        // would be the body's own front edge measured against
        // itself.
        let furthest = |part: fn(f32, f32) -> Vec3| {
            (0..=STEPS)
                .map(|n| part(0.75, n as f32 / STEPS as f32).z)
                .fold(f32::NEG_INFINITY, f32::max)
        };

        assert!(
            furthest(knight_muzzle) > furthest(knight_point) + 0.010,
            "the body reaches {:.4} and the muzzle {:.4}, so the muzzle is \
             part of the same tube and there is nothing to be under",
            furthest(knight_point),
            furthest(knight_muzzle)
        );
    }

    /// Spec 0370: the mane stands off the neck and is let into it.
    ///
    /// **Buried, never flush.** Two faces in one plane that are both
    /// on show speckle as you move, and this building has found that
    /// seven times. So the crest's front edge is inside the neck and
    /// its back edge is outside it.
    ///
    /// **Between the ends and not at them.** Each end closes to a
    /// point inside the neck, so there the crest stands proud of
    /// nothing: that is what makes it end rather than stop. The
    /// first cut of this asked every step and failed half a
    /// millimetre out at the withers.
    #[test]
    fn the_mane_is_proud_of_the_neck_and_buried_in_it() {
        for n in 3..=18 {
            let v = n as f32 / 20.0;
            let (up, fore, _, long) = knight_at(MANE_FOOT + (MANE_POLL - MANE_FOOT) * v);
            let back = fore - long * 0.5;
            let (hind, front) = (knight_mane(0.25, v).z, knight_mane(0.75, v).z);

            assert!(
                hind < back - 0.001,
                "at {:.4} up the mane reaches {:.4} and the neck's back is \
                 {:.4}, so the crest is sunk inside the neck",
                up,
                hind,
                back
            );
            assert!(
                front > back + 1e-5,
                "at {:.4} up the mane's front edge is {:.4} and the neck's \
                 back is {:.4}, so the two are flush and will speckle",
                up,
                front,
                back
            );
        }
    }

    /// Spec 0374: a muzzle grows out of the face.
    ///
    /// **Jake, leaning in on a knight from across the board:** *the
    /// muzzle look like a baby carrot and needs work.* Two things
    /// made it one. It was as wide as the skull, so where it came
    /// out the two surfaces grazed each other and left a seam down
    /// the whole side rather than a snout; and it started proud of
    /// the brow, so the crease ran from the top of the head. Narrow
    /// and begun inside, it emerges the way the ears do.
    #[test]
    fn a_muzzle_grows_out_of_the_face() {
        for n in 1..=200 {
            let v = n as f32 / 200.0;
            let (up, _, wide, _) = swept(&MUZZLE, v);

            if wide <= 0.0 {
                continue;
            }

            // the head at that height, read off the body's own table
            let mut skull = 0.0f32;

            for m in 0..=2000 {
                let (at, _, across, _) = knight_at(m as f32 / 2000.0);

                if (at - up).abs() < 0.0002 {
                    skull = skull.max(across);
                }
            }

            assert!(
                skull - wide > 0.0025,
                "at {:.4} up the muzzle is {:.4} across in a head {:.4} \
                 across, so it comes out along the sides rather than out \
                 of the face",
                up,
                wide,
                skull
            );
        }
    }

    /// Spec 0374: and it starts inside the head.
    ///
    /// **The crease is where two surfaces cross**, so where it
    /// starts is where the muzzle first reaches past the skull. Begun
    /// proud of the brow it runs the length of the head and the
    /// snout reads as a thing stuck on.
    #[test]
    fn a_muzzle_starts_behind_the_brow() {
        let (up, fore, _, long) = MUZZLE[1];
        let mut skull = f32::MIN;

        for m in 0..=2000 {
            let (at, ahead, _, deep) = knight_at(m as f32 / 2000.0);

            if (at - up).abs() < 0.0002 {
                skull = skull.max(ahead + deep * 0.5);
            }
        }

        assert!(
            fore + long * 0.5 < skull,
            "the muzzle's first ring reaches {:.4} where the head reaches \
             {:.4}, so the crease starts at the brow",
            fore + long * 0.5,
            skull
        );
    }

    /// Spec 0373: at nought the lean is where you already were.
    ///
    /// **To the bit, which is the whole design.** This lives inside
    /// `looking_from` and `facing` rather than behind a branch at
    /// each of their thirty-odd callers, so every frame in the
    /// building runs through it. A lean that was nearly nothing at
    /// nought would be a building that swam.
    #[test]
    fn leaning_in_at_nought_is_where_you_stood() {
        let middle = studying_at(1.0, Vec2::ZERO);

        for n in 0..24 {
            let turn = n as f32 / 24.0 * std::f32::consts::TAU;
            let eye = middle + vec3(turn.cos() * 0.7, 0.8, turn.sin() * 0.7);
            let facing = vec3(turn.sin(), -0.4, turn.cos()).normalize();

            assert_eq!(
                studied(middle, eye, facing, STUDY_NEAR, 0.0),
                (eye, facing),
                "the lean moved an eye that had not asked"
            );
        }
    }

    /// Spec 0373: and all the way in it is an orbit of the board.
    ///
    /// **Including from under it.** The mouse can point anywhere,
    /// and an orbit read straight from a look that goes upward puts
    /// the eye inside the table, where there is nothing to see and
    /// no way out but the wheel.
    #[test]
    fn leaning_all_the_way_in_is_an_orbit_above_the_table() {
        let middle = studying_at(1.0, Vec2::ZERO);
        let eye = middle + vec3(0.0, 0.8, -0.6);

        for n in 0..32 {
            let turn = n as f32 / 32.0 * std::f32::consts::TAU;
            // every pitch, the ones that look up included
            let facing = vec3(turn.cos() * 0.6, turn.sin(), -0.8).normalize();
            let (from, look) = studied(middle, eye, facing, STUDY_NEAR, 1.0);

            assert!(
                from.y >= UP + STUDY_FLOOR - 1e-6,
                "the lean put the eye {:.4} up, which is inside the table",
                from.y
            );
            assert!(
                look.dot((middle - from).normalize()) > 0.9999,
                "the lean looks {:.4} off the board",
                look.dot((middle - from).normalize())
            );
            assert!(
                from.distance(middle) <= STUDY_NEAR + 1e-6,
                "the lean stopped {:.4} out, further than it is meant to go",
                from.distance(middle)
            );
        }
    }

    /// Spec 0372: the mitre is cut across.
    ///
    /// **A quarter of the way round is the slit's own side**, which
    /// is the one facing the player the piece belongs to.
    #[test]
    fn a_bishop_is_cut_across_its_mitre() {
        let (mut deepest, mut at) = (0.0f32, 0.0f32);

        for n in 0..=2000 {
            let v = n as f32 / 2000.0;
            let (up, wide) = bishop_profile(v);
            let dent = wide * 0.5 + bishop_point(0.25, v).z;

            if dent > deepest {
                deepest = dent;
                at = up;
            }
        }

        assert!(
            deepest > 0.0025,
            "the mitre is cut {:.4} deep, which is a shadow and not a slit",
            deepest
        );
        assert!(
            (0.0450..0.0600).contains(&at),
            "the cut is deepest {:.4} up, which is not across the mitre",
            at
        );
    }

    /// Spec 0372: and it does not come round the front.
    ///
    /// **Because a saw enters from one side.** A plane through a
    /// turned piece meets it in a curve that goes all the way round,
    /// which would be a collar rather than a slit.
    #[test]
    fn the_cut_does_not_come_round_the_front() {
        for n in 0..=2000 {
            let v = n as f32 / 2000.0;
            let (_, wide) = bishop_profile(v);
            let front = bishop_point(0.75, v).z;

            assert!(
                (front - wide * 0.5).abs() < 1e-6,
                "the bishop's front is pulled in {:.5} at {:.4} up, so the \
                 cut has come round the piece",
                wide * 0.5 - front,
                bishop_profile(v).0
            );
        }
    }

    /// Spec 0372: and it nicks the outline.
    ///
    /// **Which is what says bishop at a glance.** A groove on a face
    /// you are not looking at is a shadow; the mark the eye reads is
    /// the one that breaks the shape's edge, so the cut is still
    /// half its depth where the piece is widest.
    #[test]
    fn the_cut_shows_in_the_bishops_outline() {
        let mut most = 0.0f32;

        for n in 0..=2000 {
            let v = n as f32 / 2000.0;
            let (_, wide) = bishop_profile(v);

            most = most.max(wide * 0.5 - bishop_point(0.0, v).x);
        }

        assert!(
            most > 0.0010,
            "the cut is {:.4} deep where the piece is widest, so it leaves \
             no nick in the outline",
            most
        );
    }

    /// Spec 0372: and it bites rather than severing.
    ///
    /// **There is no subtracting here**, so nothing stops the dent
    /// being deeper than the radius and turning the surface inside
    /// out. This reads the mesh's own steps.
    #[test]
    fn the_cut_never_eats_through_the_mitre() {
        for m in 0..BISHOP_SIDES {
            for n in 0..=BISHOP_STEPS {
                let (u, v) = (
                    m as f32 / BISHOP_SIDES as f32,
                    n as f32 / BISHOP_STEPS as f32,
                );
                let point = bishop_point(u, v);
                let out = point.x.hypot(point.z);
                let (up, wide) = bishop_profile(v);
                let dent = wide * 0.5 - out;

                assert!(
                    dent < 1e-6 || out > dent,
                    "the cut takes {:.4} off a radius of {:.4} at {:.4} up, \
                     so it is through the mitre rather than into it",
                    dent,
                    wide * 0.5,
                    up
                );
            }
        }
    }

    /// Spec 0371: an ear is a spike.
    ///
    /// **Jake, of the two boxes 0366 put there:** *the ears do read
    /// as rectangle slabs.* A box is the same width all the way up
    /// and an ear is not: it is widest low down and a point at the
    /// top, which is the whole of what tells the two apart at any
    /// size.
    #[test]
    fn an_ear_is_a_spike_and_not_a_slab() {
        // a quarter of the way round is one side of the section and
        // three quarters the other, so this is its width
        let across = |v: f32| knight_ear(1.0, 0.0, v).x - knight_ear(1.0, 0.5, v).x;
        let (mut where_widest, mut widest) = (0.0f32, 0.0f32);

        for n in 0..=40 {
            let v = n as f32 / 40.0;

            if across(v) > widest {
                where_widest = v;
                widest = across(v);
            }
        }

        assert!(
            where_widest < 0.4,
            "an ear is widest {:.2} of the way up, so it is a wedge standing \
             on its narrow end",
            where_widest
        );
        assert!(
            across(0.85) < widest / 3.0,
            "an ear is {:.4} across near its top against {:.4} at its widest, \
             so it is a slab",
            across(0.85),
            widest
        );
        assert!(
            across(1.0) < 1e-5,
            "an ear ends {:.4} across rather than at a point, so its top is \
             a hole you can see in through",
            across(1.0)
        );
    }

    /// Spec 0371: and it grows out of the crest.
    ///
    /// **Its foot is a point inside the head.** A sweep whose first
    /// ring has any size at all leaves a hole, and one that starts
    /// outside the piece is an ear standing beside the head rather
    /// than on it.
    #[test]
    fn an_ear_grows_out_of_the_crest() {
        for hand in [1.0f32, -1.0] {
            let foot = knight_ear(hand, 0.0, 0.0);

            assert!(
                (foot - knight_ear(hand, 0.5, 0.0)).length() < 1e-5,
                "an ear's foot is a ring rather than a point, so there is a \
                 hole where it meets the head"
            );

            let mut inside = false;

            for n in 0..=800 {
                let (up, fore, wide, long) = knight_at(n as f32 / 800.0);

                inside = inside
                    || ((up - foot.y).abs() < 0.0004
                        && foot.x.abs() < wide * 0.5
                        && (foot.z - fore).abs() < long * 0.5);
            }

            assert!(
                inside,
                "an ear's foot at {:.4} {:.4} {:.4} is outside the crest",
                foot.x, foot.y, foot.z
            );
        }
    }

    /// Spec 0370: and it is locks rather than one ridge.
    #[test]
    fn the_mane_is_locks_and_not_a_sausage() {
        // read at the locks' own steps, so the turns are the table's
        // and not a sampling artefact of a number near flat
        let proud: Vec<f32> = (0..LOCKS.len())
            .map(|n| {
                let v = n as f32 / (LOCKS.len() - 1) as f32;
                let (_, fore, _, long) = knight_at(MANE_FOOT + (MANE_POLL - MANE_FOOT) * v);

                (fore - long * 0.5) - knight_mane(0.25, v).z
            })
            .collect();
        let turns = proud
            .windows(3)
            .filter(|three| (three[1] - three[0]).signum() != (three[2] - three[1]).signum())
            .count();

        assert!(
            turns >= 5,
            "how far the mane stands proud turns {} times over {} steps, so \
             it is one ridge laid on the neck",
            turns,
            proud.len()
        );
    }

    /// Spec 0356: and you can get round all four sides of it.
    ///
    /// **Against the wing's own walls and its stair**, which are what is
    /// near. The floor here is 9.4 by 11.8 and the furniture is under two
    /// metres across, so this has margin to spare today; what it holds is
    /// the next thing that goes in the room.
    #[test]
    fn you_can_walk_round_the_table() {
        let group = whole(table(REACHES).into_iter().chain(chairs(REACHES)).collect());

        for near in crate::glass::solid(REACHES)
            .into_iter()
            .chain(crate::glass::tread_boards(REACHES))
        {
            // the floor slab is under all of it and is what it stands
            // on, and the wing's upper storey is over your head
            if near.max.y <= 0.01 || near.min.y >= OVERHEAD {
                continue;
            }

            let apart = (group.min.x - near.max.x)
                .max(near.min.x - group.max.x)
                .max(group.min.z - near.max.z)
                .max(near.min.z - group.max.z);

            assert!(
                apart >= PASSES,
                "something of the wing stands {:.2} from the chess table, \
                 which is under the {:.2} a body needs: it runs x {:.2} to \
                 {:.2} and z {:.2} to {:.2}",
                apart,
                PASSES,
                near.min.x,
                near.max.x,
                near.min.z,
                near.max.z
            );
        }
    }

    /// Spec 0357: the rug lies on the floor and is not in its plane.
    ///
    /// **The wing's boards are drawn two millimetres up off their own
    /// slab**, which is itself two coplanar faces avoided. A rug laid at
    /// nought is under the floor and a rug laid at two is the floor's
    /// own plane, and the second one is a sheet of speckle the size of
    /// the room.
    #[test]
    fn the_rug_lies_on_the_boards() {
        let laid = rug(REACHES);

        assert!(
            laid.min.y > 0.002 + 1e-4,
            "the rug's underside is at {:.4} and the boards are drawn at \
             0.0020",
            laid.min.y
        );

        let group = whole(table(REACHES).into_iter().chain(chairs(REACHES)).collect());

        assert!(
            laid.min.x < group.min.x
                && laid.max.x > group.max.x
                && laid.min.z < group.min.z
                && laid.max.z > group.max.z,
            "the rug runs x {:.2} to {:.2} and z {:.2} to {:.2}, and the \
             furniture stands off it",
            laid.min.x,
            laid.max.x,
            laid.min.z,
            laid.max.z
        );

        let room = room(REACHES);

        assert!(
            laid.min.x > room.min.x && laid.max.x < room.max.x,
            "the rug reaches the walls, which makes it a floor"
        );
    }

    /// Spec 0357: you can walk into the room, and the way in has a head
    /// you can walk under.
    #[test]
    fn the_way_in_is_a_way_in() {
        let room = room(REACHES);
        let middle = (room.min.x + room.max.x) * 0.5;
        let cheeks: Vec<_> = partition(REACHES)
            .into_iter()
            .filter(|piece| piece.min.y <= 0.0)
            .collect();

        assert_eq!(cheeks.len(), 2, "a cheek each side of the opening");

        for cheek in &cheeks {
            assert!(
                cheek.min.x <= room.min.x - 1e-3 || cheek.max.x >= room.max.x - 1e-3,
                "a cheek runs {:.2} to {:.2} and the room {:.2} to {:.2}, \
                 so it is butted against the side wall rather than tied \
                 into it",
                cheek.min.x,
                cheek.max.x,
                room.min.x,
                room.max.x
            );
        }

        let clear = cheeks[1].min.x - cheeks[0].max.x;

        assert!(
            clear >= PASSES,
            "the way in is {:.2} across, under the {:.2} a body needs",
            clear,
            PASSES
        );

        assert!(
            (cheeks[0].max.x + cheeks[1].min.x) * 0.5 - middle < 1e-3,
            "the way in is not on the room's own line"
        );

        let head = partition(REACHES)
            .into_iter()
            .find(|piece| piece.min.y > 0.0)
            .expect("nothing over the opening");

        assert!(
            head.min.y > 1.9,
            "the head of the way in is at {:.2}, which a body walks into",
            head.min.y
        );
    }

    /// Spec 0357: nothing of the room stands in the stair.
    #[test]
    fn the_room_is_clear_of_the_way_up() {
        let flight = crate::glass::tread_boards(REACHES);
        let south = flight
            .iter()
            .map(|tread| tread.min.z)
            .fold(f32::MAX, f32::min);

        for piece in partition(REACHES) {
            assert!(
                piece.max.z <= south,
                "the wall reaches {:.2} and the stair comes down to {:.2}",
                piece.max.z,
                south
            );
        }
    }

    /// Spec 0356: the two chairs are at the board, square to it and
    /// facing each other.
    #[test]
    fn the_two_chairs_are_at_the_board() {
        let at = at(REACHES);
        let seats: Vec<_> = chairs(REACHES)
            .into_iter()
            .filter(|one| one.of == Of::Wood && (one.size.x - SEAT).abs() < 1e-3)
            .map(|one| one.at)
            .collect();

        assert_eq!(seats.len(), 2, "a chair each side and no more");

        for seat in &seats {
            assert!(
                (seat.x - at.x).abs() < 1e-3,
                "a chair sits {:.2} off the board's own line",
                seat.x - at.x
            );
        }

        assert!(
            (seats[0].z - at.z + seats[1].z - at.z).abs() < 1e-3,
            "the chairs are at {:.2} and {:.2} about a board at {:.2}, so \
             one is drawn up and the other is not",
            seats[0].z,
            seats[1].z,
            at.z
        );
    }

    /// Spec 0358: the fire burns inside the firebox.
    ///
    /// Every log, and the foot of the flames over them, is behind the
    /// face of the breast, inside the opening's width and under the
    /// opening's head. A fire sticking out of a fireplace is a bonfire
    /// on a hearth rug.
    #[test]
    fn the_fire_is_in_the_firebox() {
        let at = fireside(REACHES);
        let face = at.x + BREAST_OUT;
        let burns = burns(REACHES);

        for (log, long) in logs(REACHES) {
            assert!(
                log.x + LOG_THICK * 0.5 <= face,
                "a log reaches {:.2} out and the breast's face is at {:.2}",
                log.x + LOG_THICK * 0.5,
                face
            );
            assert!(
                long <= OPENING,
                "a log is {:.2} long and the opening is {:.2}",
                long,
                OPENING
            );
            assert!(
                log.y + LOG_THICK * 0.5 <= OPENING_UP,
                "a log tops out at {:.2} and the opening's head is at {OPENING_UP:.2}",
                log.y + LOG_THICK * 0.5
            );
        }

        assert!(
            burns.x > at.x + FIREBOX_IN && burns.x < face,
            "the fire burns at {:.2}, and the firebox is {:.2} to {face:.2}",
            burns.x,
            at.x + FIREBOX_IN
        );
    }

    /// Spec 0359: the firebox holds the box the fire is marched in.
    ///
    /// **Asked of the engine rather than written down here.** The box
    /// a fire is drawn in comes out of how wide it burns and how much
    /// heat it gives, by blitzkit spec 0166, so a fireplace too
    /// shallow for its own fire is a thing only the engine can say.
    /// The first build of this one was 0.26 m front to back and the
    /// fire stood out past the jambs.
    #[test]
    fn the_firebox_holds_the_fire_that_is_marched_in_it() {
        let marched = blitzkit::renderer::flame::box_of(BURNS_WIDE, 0.0, KILOWATTS);
        let burns = burns(REACHES);
        let at = fireside(REACHES);
        let face = at.x + BREAST_OUT;

        assert!(
            burns.x - marched.x >= at.x,
            "the fire is marched back to {:.2} and the firebox's back is at {:.2}",
            burns.x - marched.x,
            at.x
        );
        assert!(
            burns.x + marched.x <= face + 0.02,
            "the fire is marched out to {:.2} and the breast's face is at {:.2}",
            burns.x + marched.x,
            face
        );
        assert!(
            marched.z * 2.0 <= OPENING,
            "the fire is marched in a box {:.2} across and the opening is {:.2}",
            marched.z * 2.0,
            OPENING
        );
        assert!(
            burns.y + marched.y * 2.0 <= OPENING_UP,
            "the fire is marched up to {:.2} and the opening's head is at {:.2}",
            burns.y + marched.y * 2.0,
            OPENING_UP
        );
        assert!(
            marched.y * 2.0 >= tall_of(BURNS_WIDE, 0.0, KILOWATTS),
            "the box is {:.2} tall and the flame in it stands {:.2}",
            marched.y * 2.0,
            tall_of(BURNS_WIDE, 0.0, KILOWATTS)
        );
    }

    /// Spec 0358: you can sit at the fire and get past the chairs.
    ///
    /// The two of them face each other across the hearth, so what has
    /// to be clear is the gap between them and the way along the wall
    /// past the whole fireplace.
    #[test]
    fn you_can_sit_at_the_fire() {
        let at = fireside(REACHES);
        let chairs = fireside_chairs(REACHES);
        let (near, far) = (
            whole(
                chairs
                    .iter()
                    .copied()
                    .filter(|one| one.at.z < at.z)
                    .collect(),
            ),
            whole(
                chairs
                    .iter()
                    .copied()
                    .filter(|one| one.at.z > at.z)
                    .collect(),
            ),
        );

        assert!(
            far.min.z - near.max.z >= PASSES,
            "the two fireside chairs leave {:.2} between them",
            far.min.z - near.max.z
        );

        let out = whole(fire(REACHES)).max.x.max(near.max.x).max(far.max.x);

        assert!(
            out - at.x <= room(REACHES).size().x * 0.5 - PASSES,
            "the fire and its chairs take {:.2} of the room's {:.2}",
            out - at.x,
            room(REACHES).size().x
        );
    }

    /// Spec 0358: the chess room has a ceiling of its own.
    ///
    /// **Nothing of the arcade's grid is over it**, which is what
    /// `clear_of` and the filter in `room::pendant_shades` are for: a
    /// grid of lit panels over a panelled room with a fire in it is an
    /// office ceiling in a parlour, and it was also what lit the room.
    #[test]
    fn the_arcade_s_ceiling_stops_at_this_room() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;
        let (bars, tiles, panels) = room.lattice();

        for (at, _) in bars.iter().chain(tiles.iter()).chain(panels.iter()) {
            assert!(
                !holds(reaches, *at),
                "a piece of the arcade's ceiling is at {} and this room holds it",
                at
            );
        }

        for shade in crate::room::pendant_shades(reaches) {
            assert!(
                !holds(reaches, shade),
                "one of the wing's ceiling pendants hangs at {}, in this room",
                shade
            );
        }
    }

    /// Spec 0358: every lamp in here is in a fitting.
    ///
    /// The fault the baths made: the lamps ran along the ceiling and
    /// the sconces stood on a wall, so the ceiling glowed at nothing
    /// and every sconce was dark. Each of this room's lamps sits in
    /// something you can see.
    #[test]
    fn every_lamp_in_here_is_in_a_fitting() {
        let board = at(REACHES);
        let fittings: Vec<Vec3> = sconces(REACHES)
            .into_iter()
            .map(|(at, _)| at)
            .chain(std::iter::once(vec3(board.x, HUNG, board.z)))
            .collect();

        for (lamp, _, _) in lamps(REACHES) {
            let nearest = fittings
                .iter()
                .map(|at| at.distance(lamp))
                .fold(f32::INFINITY, f32::min);

            assert!(
                nearest <= crate::study::PENDANT_DROP,
                "a lamp at {} is {:.2} from the nearest fitting",
                lamp,
                nearest
            );
        }

        assert!(
            !lamps(REACHES).is_empty(),
            "the room has no lamps of its own and the wing's were taken off it"
        );
    }
}

/// How far from the eye a square can be and still be yours to point
/// at. Spec 0360.
///
/// **Longer than `room::PART_REACH`, because a board is leant over.**
/// That one is a metre, which is right for a thing on a bench you
/// stand in front of. Here you stand at the table's edge and the far
/// rank is a metre and a quarter from your eye on the diagonal, so a
/// metre leaves the two ranks you are playing against out of reach
/// and a king that cannot be taken.
pub const REACH: f32 = 1.6;

/// How far a lifted piece rises off its square.
///
/// **It hangs rather than riding your sight**, per spec 0360: a piece
/// carried on the crosshair is a piece between you and the board.
pub const LIFT: f32 = 0.045;

/// The tallest a piece stands, which is what the panel scales every
/// glyph by so a king is a king's height beside a pawn.
///
/// A hundred and five: the king stands a hundred over the cross, and
/// a little over that so nothing is flush with the edge of a square.
pub const TALLEST: f32 = 0.105;

/// How tall the box you point a piece out by is. Spec 0360.
///
/// **Not [`TALLEST`], though it was for an hour.** The two look like
/// one number and are two questions. What the panel wants is how
/// tall the tallest piece is; what this wants is how much of a piece you
/// have to be looking at to have named it, and those stop agreeing
/// the moment either moves. Raising the glyph scale to take in the
/// king's cross raised these with it, and the taller boxes on the
/// near rank started swallowing the rank behind them: the sight on
/// white's king's pawn came back as his king.
///
/// One for all six rather than each piece's own, because a box cut to
/// a pawn lets a ray in over its head on the way to a square that is
/// behind it, and a square behind a piece is not the square you are
/// pointing at from across a table.
pub const SIGHT_TALL: f32 = 0.075;

/// The mark on a square a lifted piece may go to: how far across, and
/// how far over the board it floats.
pub const MARK_ACROSS: f32 = SQUARE * 0.34;
pub const MARK_RING: f32 = SQUARE * 0.92;
pub const MARK_THICK: f32 = SQUARE * 0.10;
pub const MARK_UP: f32 = 0.0035;

/// Which square the sight is on, as file and rank, if it is on one.
///
/// **One ray and one answer**, per spec 0360. A piece stands on a
/// square, so pointing at the piece is pointing at the square, which is
/// Leaning in over the set. Spec 0373.
///
/// **The one thing a chair cannot give you.** Jake, with the board
/// and the panel in one frame: *there should be some way to get 3d
/// view in all its glory, zoom in and rotate while keeping the
/// overlay.* A piece is three centimetres and a seat is half a
/// metre away, so the set that six specs went into is a thumbnail
/// from the only place you are allowed to stand.
///
/// **No mode and no new key.** The wheel is the gesture, and it is
/// the one gesture the building had not spent. Scrolling in slides
/// the eye off your own head and onto an orbit about the board, and
/// scrolling back out puts it where it was: at nought this returns
/// what it was given, so there is nothing to enter and nothing to
/// leave. Walking lets go of it, because a hand on W means you are
/// done looking.
///
/// **Both halves move together.** The eye travels to the orbit and
/// the look turns onto the middle over the same number, so a view
/// part way in is a view and not a lurch. By the end the mouse is
/// turning you round the board rather than turning your head, which
/// is the rotate half of what he asked for, and the panel stays up
/// because the sight is still on the board, which is the overlay
/// half.
pub const STUDY_NEAR: f32 = 0.19;

/// How far over the board's face the orbit looks, so the view
/// centres on the pieces rather than on the wood.
pub const STUDY_OVER: f32 = 0.030;

/// How far above the table the eye may not sink below, since an
/// orbit taken from under the board is an orbit inside it.
pub const STUDY_FLOOR: f32 = 0.020;

/// How near and how far the orbit may be taken, and what one
/// pixel of wheel travel is worth. Spec 0375.
///
/// **The wheel is the zoom and nothing else now.** It was the way
/// in and the way out as well, which is spec 0373's whole design,
/// and Jake found the conflation the moment he had the other two
/// axes: *there should be full rotational and positional control
/// of the board when i take control of it. That means an extra
/// degree of freedom somehow because i still need to be able to
/// reengage the room.* The key is that degree of freedom and the
/// wheel is free to do one thing.
///
/// Nearest is a hand's width off the board, which fills the view
/// with four squares. Furthest is a little past where you stood,
/// so scrolling out is never a way of getting stuck far away.
pub const STUDY_NEAREST: f32 = 0.085;
pub const STUDY_FURTHEST: f32 = 0.520;
pub const STUDY_ZOOMS: f32 = 0.0016;

/// How far from the board the body may be and still be studying it.
///
/// **And not what says the room's keys are worth listing.** Spec 0376
/// tried that, on the grounds that a row hung on the sight flickers.
/// Jake, looking at the card from a step back: *here i'm not yet engaging
/// the board. the 2d board isn't showing so the text to interact with it
/// shouldn't either.* The panel is the visible cause, so a card that
/// comes and goes with it is a card agreeing with the screen rather than
/// one flickering at nothing. `Arcade::playing_the_board` is the account
/// both read.
pub const STUDY_LETS_GO: f32 = 2.0;

/// How far off the board's own middle the view may be slid, which is
/// a little inside the board's half width so the thing you slid to
/// is still on the board.
pub const STUDY_PANS: f32 = 0.22;

/// How fast it slides, in metres a second, walking and running. A
/// square is seventy millimetres, so walking crosses two a second.
pub const STUDY_PANS_AT: f32 = 0.150;
pub const STUDY_PANS_FAST: f32 = 0.450;

/// A slide, held to what the board can carry.
///
/// **Squared off rather than a radius**, because a board is.
pub fn study_panned(pan: Vec2) -> Vec2 {
    pan.clamp(Vec2::splat(-STUDY_PANS), Vec2::splat(STUDY_PANS))
}

/// What the orbit is about: a point over the board's face, the
/// middle of it until the slide moves it.
pub fn studying_at(reaches: f32, pan: Vec2) -> Vec3 {
    let middle = at(reaches);
    let pan = study_panned(pan);

    vec3(middle.x + pan.x, UP + STUDY_OVER, middle.z + pan.y)
}

/// Where the eye is and what it looks along, `how_far` of the way in
/// from standing to leaning over the set.
///
/// At nought this is the eye and the facing it was given, to the
/// bit, which is what lets the whole thing be one number with no
/// state behind it.
pub fn studied(middle: Vec3, eye: Vec3, facing: Vec3, near: f32, how_far: f32) -> (Vec3, Vec3) {
    let part = how_far.clamp(0.0, 1.0);

    // **Handed straight back at nought**, since a lerp of nought
    // still renormalises and comes back a bit or two off. This is
    // read every frame from inside `looking_from`, so a view at rest
    // has to be the view it was given and not a rounding of it.
    if part <= 0.0 {
        return (eye, facing);
    }

    let mut from = eye.lerp(
        middle - facing * near.clamp(STUDY_NEAREST, STUDY_FURTHEST),
        part,
    );

    // **Above the table whatever the mouse says.** Looking up from
    // the orbit puts the eye below the board, and the view from in
    // there is the inside of the table with no way out but the
    // wheel. Held up, the same look is a grazing one across the set.
    from.y = from.y.max(UP + STUDY_FLOOR);

    let onto = (middle - from).normalize_or_zero();

    (from, facing.lerp(onto, part).normalize_or_zero())
}

/// what makes taking a piece the same gesture as moving to an empty
/// one. `standing` says which squares have a piece on them: those get a
/// box the height of the tallest piece and the rest get the board's own
/// face, so a king's crown answers with the king's square rather than
/// with the square two ranks behind it that the face alone would
/// give.
pub fn square_i_see(
    reaches: f32,
    from: Vec3,
    way: Vec3,
    standing: impl Fn(u8, u8) -> bool,
) -> Option<(u8, u8)> {
    let top = UP + BOARD_PROUD;
    let mut nearest: Option<(f32, (u8, u8))> = None;

    for rank in 0..SQUARES as u8 {
        for file in 0..SQUARES as u8 {
            let middle = square(reaches, file as u32, rank as u32);
            let tall = match standing(file, rank) {
                true => SIGHT_TALL,
                false => MARK_UP * 2.0,
            };
            let box_ = Aabb::from_center_size(
                vec3(middle.x, top + tall * 0.5, middle.z),
                vec3(SQUARE, tall, SQUARE),
            );

            if let Some(far) = crate::room::slab(from, way, &box_) {
                if far <= REACH && nearest.is_none_or(|(near, _)| far < near) {
                    nearest = Some((far, (file, rank)));
                }
            }
        }
    }

    nearest.map(|(_, square)| square)
}

/// The colour of a mark on a square a lifted piece may go to.
///
/// **Past one, so it reads on both colours of square.** A mark that
/// takes the room's light is a mark that disappears on the dark
/// squares, which are the ones half the moves go to.
pub const MARK: Vec4 = vec4(1.30, 1.05, 0.42, 1.0);

/// How many pieces off the board stand in one row beside it, and how far
/// apart they are.
const OFF_ROW: usize = 8;
const OFF_APART: f32 = 0.062;
const OFF_BACK: f32 = 0.325;
const OFF_ROWS_APART: f32 = 0.068;

/// Where the nth piece a side has taken stands.
///
/// **On the table beside the board, on the taker's own side**, which
/// is where they go on a real one and which says the score without
/// anything being written down. Two rows of eight in the margin the
/// board leaves, since sixteen in one row is wider than the table.
pub fn taken_at(reaches: f32, took_white: bool, nth: usize) -> Vec3 {
    let at = at(reaches);
    let side = match took_white {
        true => -1.0,
        false => 1.0,
    };
    let row = nth / OFF_ROW;
    let along = nth % OFF_ROW;
    let from = -(OFF_ROW as f32 - 1.0) * 0.5 * OFF_APART;

    vec3(
        at.x + (from + along as f32 * OFF_APART) * side,
        UP,
        at.z + side * (OFF_BACK + row as f32 * OFF_ROWS_APART),
    )
}

#[cfg(test)]
mod sight {
    use super::*;

    const REACHES: f32 = 9.5;

    /// Spec 0360: the sight answers with the square a piece stands on
    /// rather than with the square behind it.
    ///
    /// **Which is the whole reason the boxes are there.** A ray cast
    /// at the board's own face goes through a king and lands two
    /// ranks further up, so a set with no boxes over the pieces lets you
    /// point at a king and take hold of the empty square behind it.
    /// The control is the same look with nothing standing anywhere,
    /// which does land on that further square.
    #[test]
    fn the_sight_reads_a_piece_as_its_own_square() {
        let board = at(REACHES);
        // an eye at white's edge, looking down the board at the far
        // king, the way you stand to play
        let eye = vec3(board.x, UP + 0.65, board.z - 0.62);
        let king = (4u8, 7u8);
        let target = square(REACHES, king.0 as u32, king.1 as u32) + Vec3::Y * SIGHT_TALL * 0.6;
        let way = (target - eye).normalize();

        assert_eq!(
            square_i_see(REACHES, eye, way, |file, rank| (file, rank) == king),
            Some(king),
            "the sight went through the king"
        );

        // the control: with nothing standing there the same look
        // lands on the board's own face, further off
        let bare = square_i_see(REACHES, eye, way, |_, _| false);

        assert!(
            bare != Some(king),
            "with the board bare the same ray still answered {:?}, so the boxes over the pieces are doing nothing",
            bare
        );

        // and a look at an empty square near you finds that square
        let near = (3u8, 1u8);
        let at_it = square(REACHES, near.0 as u32, near.1 as u32);
        let down = (at_it - eye).normalize();

        assert_eq!(
            square_i_see(REACHES, eye, down, |_, _| false),
            Some(near),
            "an empty square under the sight was not found"
        );

        // and a look away from the table finds nothing at all
        assert_eq!(
            square_i_see(REACHES, eye, -Vec3::Z, |_, _| true),
            None,
            "the board answered to a look away from it"
        );
    }

    /// Spec 0362: the pieces stand on the squares the picture draws.
    ///
    /// **The test the doc comment on `square` has cited since spec
    /// 0356 and nobody had written.** `check-specs` reads the specs
    /// and not the doc comments, so a cited test that does not exist
    /// goes on being cited; this is what let the picture be the
    /// negative of a board for a week with the gate green.
    ///
    /// It reads the picture where the square actually is, in the
    /// world, rather than through `texel_of`, so a flip in one of
    /// them and not the other is a failure and not a pair of
    /// agreeing mistakes.
    #[test]
    fn the_pieces_stand_on_the_squares_the_picture_draws() {
        let picture = chequer();
        let picture = &picture.levels[0].pixels;
        let wide = SQUARES * SQUARE_PX;
        let middle = at(REACHES);
        let least = (middle.x - BOARD * 0.5, middle.z - BOARD * 0.5);
        // a1 dark and h1 pale, which is how a board is made
        assert!(!square_is_pale(0, 0), "a1 is pale, so white is on the left");
        assert!(square_is_pale(7, 0), "h1 is dark, so white is on the left");

        for rank in 0..SQUARES {
            for file in 0..SQUARES {
                let spot = square(REACHES, file, rank);
                // where the picture's own origin is was measured by
                // painting two blocks of it and looking at the table
                let column = ((spot.x - least.0) / BOARD * SQUARES as f32).floor() as u32;
                let row = ((spot.z - least.1) / BOARD * SQUARES as f32).floor() as u32;

                assert!(
                    column < SQUARES && row < SQUARES,
                    "{}{} is off the picture at block {column} {row}",
                    wrote_file(file),
                    rank + 1
                );

                let at = (((row * SQUARE_PX + SQUARE_PX / 2) * wide
                    + column * SQUARE_PX
                    + SQUARE_PX / 2)
                    * 4) as usize;
                let painted = [picture[at], picture[at + 1], picture[at + 2]];
                let pale = square_is_pale(file, rank);
                let (wanted, other) = match pale {
                    true => (PALE, DARK),
                    false => (DARK, PALE),
                };
                // **Nearer of the two and not equal to one**, since
                // spec 0364 gave every square its own tone and a
                // grain on top of it. What is being held is which
                // of the two woods a square is cut from, and that
                // survives any amount of grain: the two are a
                // hundred and twenty apart in every channel and the
                // grain moves a texel by at most a dozen.
                let off = |shade: [u8; 3]| -> i32 {
                    (0..3)
                        .map(|n| (painted[n] as i32 - shade[n] as i32).abs())
                        .sum()
                };

                assert!(
                    off(wanted) < off(other),
                    "{}{} should be {} and the picture draws it {}",
                    wrote_file(file),
                    rank + 1,
                    match pale {
                        true => "pale",
                        false => "dark",
                    },
                    match pale {
                        true => "dark",
                        false => "pale",
                    }
                );
            }
        }
    }

    /// Spec 0362: the queen stands on d1 and her king on e1.
    ///
    /// **Which is the thing anybody who plays sees from the door**,
    /// and is why it is worth a test of its own rather than being
    /// left to the colours above. She is found by reading the
    /// chequer at her own two files, so the board coming out the
    /// negative of a board swapped her with her king and every other
    /// test went on passing.
    #[test]
    fn the_queen_is_on_her_own_file() {
        let back: Vec<(u8, Piece)> = opening()
            .iter()
            .filter(|one| one.white && one.rank == 0)
            .map(|one| (one.file, one.piece))
            .collect();

        for (file, piece) in [(3u8, Piece::Queen), (4, Piece::King)] {
            assert!(
                back.contains(&(file, piece)),
                "white's {:?} is not on {}1, and the rank is {:?}",
                piece,
                wrote_file(file as u32),
                back
            );
        }

        // and she is on her own colour, which is the reason it is
        // that file and not the other
        assert!(
            square_is_pale(3, 0),
            "d1 is dark, so the white queen is off her colour"
        );
    }

    /// Spec 0361: every piece on the panel is its own shape.
    ///
    /// **Which is the whole of whether the panel can be read.** Six
    /// blobs of different heights is a board you cannot play from,
    /// and the glyphs come off the lathe's own tables, so what this
    /// guards is that those tables differ in outline and not only
    /// in height.
    ///
    /// Its control is the last part: the knight's widest bar is off
    /// the middle, which no piece that came off a wheel can manage,
    /// and is how you know that one is drawn from the side rather
    /// than turned like the rest.
    #[test]
    fn every_piece_has_an_outline_of_its_own() {
        let all = [
            Piece::Pawn,
            Piece::Rook,
            Piece::Knight,
            Piece::Bishop,
            Piece::Queen,
            Piece::King,
        ];
        let widths = |piece: Piece| -> Vec<i32> {
            silhouette(piece, BARS)
                .iter()
                .map(|(_, from, to)| ((to - from) / TALLEST * 400.0) as i32)
                .collect()
        };

        for piece in all {
            let rungs = silhouette(piece, BARS);

            assert!(
                rungs.len() > BARS / 2,
                "a {:?} is {} rungs of {}, so most of it is missing",
                piece,
                rungs.len(),
                BARS + 1
            );
        }

        for (n, piece) in all.iter().enumerate() {
            for other in all.iter().skip(n + 1) {
                assert!(
                    widths(*piece) != widths(*other),
                    "a {:?} and a {:?} are drawn the same shape",
                    piece,
                    other
                );
            }
        }

        // a king stands over a pawn on the panel as it does on the
        // table, which is what a drawing in metres is for: the
        // rungs are a piece's own height cut into bands, so counting
        // them says nothing and measuring the top one says it all
        assert!(
            drawn_tall(Piece::King, BARS) > drawn_tall(Piece::Pawn, BARS) * 1.5,
            "a king stands {:.3} and a pawn {:.3}",
            drawn_tall(Piece::King, BARS),
            drawn_tall(Piece::Pawn, BARS)
        );
        assert!(
            drawn_tall(Piece::King, BARS) <= TALLEST + 1e-4,
            "a king is {:.3} and the panel scales every piece by {TALLEST:.3}",
            drawn_tall(Piece::King, BARS)
        );

        // and the knight is the one drawn from the side
        let off_middle = |piece: Piece| {
            silhouette(piece, BARS)
                .iter()
                .map(|(_, from, to)| ((from + to) * 0.5).abs())
                .fold(0.0f32, f32::max)
        };

        assert!(
            off_middle(Piece::Knight) > 0.002,
            "the knight's drawing is centred, so it is not its side view"
        );

        // **Even about the middle, the crown included.** A turned
        // piece is the same on both sides, which is one line for
        // the silhouette and a real claim for what stands on it: a
        // rook's three merlons and a queen's five points are even
        // as a set while no one of them sits on the axis. Spec
        // 0365 is where that distinction came from.
        let even = |piece: Piece| {
            let rungs = silhouette(piece, BARS)
                .iter()
                .all(|(_, from, to)| (from + to).abs() < 1e-5);
            let blocks = crown_glyph(piece);
            let paired = blocks.iter().all(|(up, tall, along, wide)| {
                blocks
                    .iter()
                    .any(|(other_up, other_tall, other, other_wide)| {
                        (up - other_up).abs() < 1e-5
                            && (tall - other_tall).abs() < 1e-5
                            && (wide - other_wide).abs() < 1e-5
                            && (along + other).abs() < 1e-5
                    })
            });

            rungs && paired
        };

        for piece in [
            Piece::Pawn,
            Piece::Rook,
            Piece::Bishop,
            Piece::Queen,
            Piece::King,
        ] {
            assert!(
                even(piece),
                "a {:?} came off a wheel and its drawing is not even about the middle",
                piece
            );
        }

        // the control, so this is not a test that passes on
        // anything: the knight is not even about the middle
        assert!(
            !even(Piece::Knight),
            "the knight's drawing is even about the middle, so this proves nothing"
        );
    }

    /// Spec 0370: the drawn knight is the whole knight.
    ///
    /// **One account read by the room and by the panel.** The knight
    /// became three sweeps and the panel read one of them, which
    /// would have drawn a horse with no nose and no crest and said
    /// nothing. `silhouette` asks the same functions the mesh is
    /// built from, and this is what holds it there.
    ///
    /// Rung by rung against the body at that same height, so the
    /// base, which is thirty millimetres across and reaches further
    /// back than any crest, cannot stand in for the mane.
    #[test]
    fn the_drawn_knight_carries_its_muzzle_and_its_mane() {
        const STEPS: usize = 480;

        // the body alone at a height, which is all the panel read
        // before spec 0370
        let body = |at: f32| {
            let (mut hind, mut fore) = (f32::INFINITY, f32::NEG_INFINITY);

            for n in 0..=STEPS {
                let v = n as f32 / STEPS as f32;
                let (back, front) = (knight_point(0.25, v), knight_point(0.75, v));

                if (front.y - at).abs() <= 0.0008 {
                    hind = hind.min(back.z);
                    fore = fore.max(front.z);
                }
            }

            (hind, fore)
        };

        let (mut nose, mut crest) = (false, false);

        for (up, from, to) in silhouette(Piece::Knight, BARS) {
            let (hind, fore) = body(up);

            if !hind.is_finite() {
                continue;
            }

            nose = nose || to > fore + 0.010;
            crest = crest || from < hind - 0.003;
        }

        assert!(
            nose,
            "no rung is drawn further forward than the neck reaches, so the \
             muzzle is not in the drawing"
        );
        assert!(
            crest,
            "no rung is drawn further back than the neck reaches, so the mane \
             is not in the drawing"
        );
    }
}

/// How big the board in the corner is, how far in it sits, and how
/// wide its border is, all in points. Spec 0361.
///
/// **On the left and vertically middling.** The minimap owns the
/// bottom right, the frame-cost readout the bottom left and the help
/// plate the top, and the table itself fills the middle of the frame
/// when you are standing at it. The one side left is the one this
/// takes.
///
/// **Four hundred and twenty rather than three hundred and four.**
/// Spec 0368. Jake, of the drawn king: *certainly we can make the 2d
/// board higher resolution.* At 304 a square was 37 points and a
/// piece 30, which is a sixth of what the same piece gets on the
/// table, and the king's cross was four points of it. Nothing about
/// the panel's size was ever measured: 304 was the first number that
/// fitted beside the minimap. This is as wide as it goes without
/// reaching the middle of the frame, where the table is.
pub const PANEL: f32 = 420.0;
pub const PANEL_IN: f32 = 26.0;
pub const PANEL_EDGE: f32 = 3.0;

/// How finely a profile is read into bars for the panel. Spec 0361.
///
/// **The panel's own resolution**, and the number that decides
/// whether a bigger panel is a sharper drawing or the same drawing
/// with fatter bands. A piece is drawn eight tenths of a square
/// high, so at [`PANEL`] this is a band of about seven tenths of a
/// point, which is under one pixel of an ordinary monitor and under
/// two of a retina one.
///
/// Here rather than at the one place that draws, because the tests
/// that ask what the panel draws were each carrying their own copy
/// of it. Three lists of one number.
pub const BARS: usize = 48;

/// How many points one metre of a piece is, on a panel whose
/// squares are `across`. Spec 0368.
///
/// **Eight tenths of a square**, so the tallest piece stands with a
/// tenth of air over his head and a tenth under his foot, and every
/// other piece is shorter than him by as much as he is on the table.
///
/// Here rather than where it is drawn, because the test that asks
/// whether the king's cross survives the line round it has to ask
/// in points, and a second copy of this is a second opinion about
/// how big a drawn piece is.
pub fn glyph_scale(across: f32) -> f32 {
    across * 0.80 / TALLEST
}

/// How wide the line round a drawn piece is, in points. Spec 0368.
///
/// **A line and not a share of a square**, which is the whole of
/// why the panel did not get sharper as it grew. This was
/// `across * 0.055`, so at any size the outline was a twentieth of
/// a square: the king's cross is four points of a thirty-point
/// piece and his outline was two of them, which fills the notch
/// that makes a cross a cross before anybody can see it. Growing
/// the panel grew both and changed nothing, which is what was said
/// here and was wrong.
///
/// What the line is for is standing a near-black piece off a dark
/// square, and that is a job for a line you can see rather than for
/// a proportion. One and a quarter points is two and a half pixels
/// of Jake's screen.
pub const DIAGRAM_LINE: f32 = 1.25;

/// Where the panel sits: its middle and its size, in pixels, from the
/// window's top left with y running down.
pub fn panel(window: (f32, f32), under: f32) -> (Vec2, Vec2) {
    // **Under the corner's plate, and not through it.** Spec 0376. The
    // board sat halfway down the window, which cleared the one line of
    // help it was written beside; a card of eight rows reaches further
    // down than that and Jake read neither: *the hud interferes though
    // with the miniboard, can't really read either there.* The plate's
    // own bottom is handed in rather than guessed at a height, because
    // what is on it changes with the room and with the writing's size.
    //
    // Clamped at the bottom so a window too short for both puts the
    // board on the floor of it rather than off the screen.
    let half = PANEL * 0.5;
    let lowest = (window.1 - half - PANEL_IN).max(half + PANEL_IN);

    (
        vec2(
            PANEL_IN + half,
            (window.1 * 0.5).max(under + PANEL_IN + half).min(lowest),
        ),
        Vec2::splat(PANEL),
    )
}

/// Where a square sits on the panel: its middle and its size.
///
/// **White at the bottom**, which is the way a board is drawn and
/// the way you are standing at this one.
pub fn panel_square(window: (f32, f32), under: f32, file: u8, rank: u8) -> (Vec2, Vec2) {
    let (middle, size) = panel(window, under);
    let inside = size.x - PANEL_EDGE * 2.0;
    let across = inside / SQUARES as f32;
    let corner = middle - Vec2::splat(inside * 0.5);

    (
        corner
            + vec2(
                (file as f32 + 0.5) * across,
                (SQUARES as f32 - 1.0 - rank as f32 + 0.5) * across,
            ),
        Vec2::splat(across),
    )
}

/// One of the board's two shades as a colour rather than as pixels.
///
/// **Read off the same two bytes the chequer is made of**, through
/// the transfer the texture is uploaded with, so the board in the
/// corner is the board on the table and not a second opinion about
/// what colour it is.
fn shade(of: [u8; 3]) -> Vec4 {
    let straighten = |byte: u8| {
        let part = byte as f32 / 255.0;

        match part <= 0.04045 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        }
    };

    vec4(straighten(of[0]), straighten(of[1]), straighten(of[2]), 1.0)
}

pub fn square_shade(file: u8, rank: u8) -> Vec4 {
    match square_is_pale(file as u32, rank as u32) {
        true => shade(PALE),
        false => shade(DARK),
    }
}

/// What the pieces are drawn in on the panel, and the line round them.
///
/// **Near white and near black, not the woods they are turned from.**
/// A walnut piece on a walnut square is one shape, which is the reason
/// the set's two colours stand off the board's two; on a flat panel
/// with no light on it the same argument bites harder, and every
/// book of diagrams ever printed answers it the same way.
pub const DIAGRAM_PALE: Vec4 = vec4(0.94, 0.92, 0.86, 1.0);
pub const DIAGRAM_DARK: Vec4 = vec4(0.045, 0.035, 0.030, 1.0);

/// The mark on the panel for a square a lifted piece may go to, the
/// square it came off, and the square the arrows are on.
pub const PANEL_MARK: Vec4 = vec4(0.95, 0.78, 0.22, 0.85);
pub const PANEL_HELD: Vec4 = vec4(0.95, 0.78, 0.22, 0.45);
pub const PANEL_CURSOR: Vec4 = vec4(1.00, 0.98, 0.90, 1.0);

/// A piece's outline, as rungs up it. Spec 0361, rebuilt by 0369.
///
/// **The piece's own profile and not a letter or a picture of one.**
/// The six shapes are already written down as the tables the lathe
/// reads, and a turned piece's silhouette is that table mirrored; the
/// knight's is its swept section seen from the side, which is the
/// view a book of diagrams draws it in anyway. So the glyph on the
/// panel is the piece on the table, by construction, and nothing has
/// to be kept in step with anything.
///
/// **Rungs rather than bars.** This returned a stack of rectangles
/// until spec 0368, one a band, each as wide as the widest the
/// profile got inside that band. A stack of rectangles is a
/// staircase whatever its height: at 28 bands a bishop had 28 steps
/// and at 480 he would have 480. Jake: *retro blocky is cool but I
/// think this is a case for far higher detail.* Spec 0369. Engine spec 0167 put
/// a four-cornered shape in the 2D half, so the band between two
/// rungs is a trapezoid and the sloping sides are the shape.
///
/// Each rung is `(how far up it is, where the piece's left edge is,
/// where its right edge is)`, in metres, from the piece's own foot,
/// and there are `bands + 1` of them evenly spaced from the foot to
/// the top of the turning.
///
/// **The span is read over a window round the rung and not at it.**
/// A profile is read evenly along its rows rather than evenly up its
/// height, so no sample lands on a given height and two rows at one
/// height are a flat face: a rook's hollow top and a base's
/// underside are both that. The window is one band wide, which is
/// the same robustness the bins had, and a flat face comes out as
/// two rungs a band apart with very different spans, which draws as
/// a step because it is one.
pub fn silhouette(piece: Piece, bands: usize) -> Vec<(f32, f32, f32)> {
    const SAMPLES: usize = 480;

    // **The knight is read off its surface and not off its tables.**
    // Spec 0370 made it three sweeps, and a part the room draws and
    // the panel does not is the two lists that drift. A quarter of
    // the way round a section is its hindmost point and three
    // quarters its foremost, so this asks the same functions the
    // mesh is built from.
    let span = |point: &dyn Fn(f32, f32) -> Vec3, v: f32| -> (f32, f32, f32) {
        let (hind, fore) = (point(0.25, v), point(0.75, v));

        (fore.y, hind.z, fore.z)
    };

    let read: Vec<(f32, f32, f32)> = match piece {
        // the one piece with a front, drawn from the side, and the
        // one made of more than one sweep
        Piece::Knight => (0..=SAMPLES)
            .flat_map(|n| {
                let v = n as f32 / SAMPLES as f32;

                [
                    span(&knight_point, v),
                    span(&knight_muzzle, v),
                    span(&knight_mane, v),
                    span(&|u, v| knight_ear(1.0, u, v), v),
                ]
            })
            .collect(),
        turned => (0..=SAMPLES)
            .map(|n| {
                let v = n as f32 / SAMPLES as f32;
                let (up, wide) = match turned {
                    Piece::Pawn => pawn_profile(v),
                    Piece::Rook => rook_profile(v),
                    Piece::Bishop => bishop_profile(v),
                    Piece::Queen => queen_profile(v),
                    _ => king_profile(v),
                };

                (up, -wide * 0.5, wide * 0.5)
            })
            .collect(),
    };
    let turned = read.iter().map(|(up, _, _)| *up).fold(0.0f32, f32::max);
    let band = turned / bands as f32;
    let mut out = Vec::with_capacity(bands + 1);

    for rung in 0..=bands {
        let at = rung as f32 * band;
        let (mut least, mut most) = (f32::INFINITY, f32::NEG_INFINITY);

        for (up, from, to) in &read {
            if (up - at).abs() <= band * 0.5 + 1e-6 {
                least = least.min(*from);
                most = most.max(*to);
            }
        }

        if most > least {
            out.push((at, least, most));
        }
    }

    out
}

/// How high the turned part of a drawing reaches, which is its last
/// rung.
pub fn silhouette_tall(drawn: &[(f32, f32, f32)]) -> f32 {
    drawn.iter().map(|(up, _, _)| *up).fold(0.0f32, f32::max)
}

/// How high the whole drawing reaches: the turning and whatever
/// stands on it.
///
/// **One answer and not two.** The panel stands a piece in its
/// square by this, and the crown quads reach past the turning for
/// three of the six, so a reader of either half alone gets the
/// wrong foot. Spec 0366 is what that looks like: the queen fell off
/// the bottom of her square.
pub fn drawn_tall(piece: Piece, bands: usize) -> f32 {
    silhouette_tall(&silhouette(piece, bands)).max(glyph_tall(&crown_glyph(piece)))
}
