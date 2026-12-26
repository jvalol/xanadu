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
use glam::{vec3, Vec3};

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
    /// The fireplace's own stone: the jambs, the breast and the hearth.
    Stone,
    /// The back of the firebox, which is the one dark thing in the room.
    Soot,
}

/// One piece of it.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub at: Vec3,
    pub size: Vec3,
    pub of: Of,
}

fn piece(at: Vec3, size: Vec3, of: Of) -> Piece {
    Piece { at, size, of }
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
    use crate::study::{pendant_lamp, PENDANT_LIT, PENDANT_RANGE, SCONCE_LIT, SCONCE_RANGE};

    let board = at(reaches);

    sconces(reaches)
        .into_iter()
        .map(|(at, _)| (at, SCONCE_LIT, SCONCE_RANGE))
        .chain(std::iter::once((
            pendant_lamp(vec3(board.x, HUNG, board.z)),
            PENDANT_LIT,
            PENDANT_RANGE,
        )))
        .collect()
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
pub fn table(reaches: f32) -> Vec<Piece> {
    let at = at(reaches);
    let under = UP - TOP_THICK;

    vec![
        piece(
            vec3(at.x, UP - TOP_THICK * 0.5, at.z),
            vec3(TOP, TOP_THICK, TOP),
            Of::Wood,
        ),
        piece(
            vec3(at.x, UP + BOARD_PROUD - BOARD_THICK * 0.5, at.z),
            vec3(BOARD, BOARD_THICK, BOARD),
            Of::Board,
        ),
        piece(
            vec3(at.x, (FOOT_UP + under) * 0.5, at.z),
            vec3(COLUMN, under - FOOT_UP, COLUMN),
            Of::Turned,
        ),
        piece(
            vec3(at.x, FOOT_UP * 0.5, at.z),
            vec3(FOOT_LONG, FOOT_UP, FOOT_WIDE),
            Of::Wood,
        ),
        piece(
            vec3(at.x, FOOT_UP * 0.5, at.z),
            vec3(FOOT_WIDE, FOOT_UP, FOOT_LONG),
            Of::Wood,
        ),
    ]
}

/// One chair, by the middle of its seat and which way its back is.
///
/// **One account of what a chair is**, since spec 0358 wanted two more
/// of them at the fire and a second copy would have been a second
/// chair.
pub fn chair(at: Vec3, back: f32) -> Vec<Piece> {
    let behind = at.z + back * (SEAT * 0.5 - STILE * 0.5);
    let front = at.z - back * (SEAT * 0.5 - STILE * 0.5);
    let seat = SEAT_UP - SEAT_THICK;
    let mut out = vec![piece(
        vec3(at.x, SEAT_UP - SEAT_THICK * 0.5, at.z),
        vec3(SEAT, SEAT_THICK, SEAT),
        Of::Wood,
    )];

    for across in [-1.0f32, 1.0] {
        let x = at.x + across * (SEAT * 0.5 - STILE * 0.5);

        // the front legs are turned and the back two are the stiles of
        // the back, carried down to the floor in one piece, which is how
        // a chair is made and what keeps the back on
        out.push(piece(
            vec3(x, seat * 0.5, front),
            vec3(STILE, seat, STILE),
            Of::Turned,
        ));
        out.push(piece(
            vec3(x, BACK_UP * 0.5, behind),
            vec3(STILE, BACK_UP, STILE),
            Of::Wood,
        ));
    }

    // the top rail, and the one across the small of the back
    for up in [BACK_UP - RAIL_UP * 0.5, SEAT_UP + RAIL_UP * 1.4] {
        out.push(piece(
            vec3(at.x, up, behind),
            vec3(SEAT - STILE, RAIL_UP, STILE * 0.6),
            Of::Wood,
        ));
    }

    out
}

/// The two chairs at the board, one each side of it and facing it.
pub fn chairs(reaches: f32) -> Vec<Piece> {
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
pub fn fire(reaches: f32) -> Vec<Piece> {
    let at = fireside(reaches);
    let tall = crate::room::TALL;
    let jamb = (BREAST_WIDE - OPENING) * 0.5;
    let out = at.x + BREAST_OUT * 0.5;

    let mut pieces = vec![
        // the breast over the opening, up to the ceiling
        piece(
            vec3(out, (OPENING_UP + tall) * 0.5, at.z),
            vec3(BREAST_OUT, tall - OPENING_UP, BREAST_WIDE),
            Of::Stone,
        ),
        // the back of the firebox
        piece(
            vec3(at.x + FIREBOX_IN * 0.5, OPENING_UP * 0.5, at.z),
            vec3(FIREBOX_IN, OPENING_UP, OPENING),
            Of::Soot,
        ),
        // the mantel, proud of the breast and over it at both ends
        piece(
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
        piece(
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
        pieces.push(piece(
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
pub fn fireside_chairs(reaches: f32) -> Vec<Piece> {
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

/// The chequer, as a picture: eight by eight, and nothing else.
///
/// **No border in it.** The board is sunk into a top that is half a
/// metre wider than it, so the frame round the squares is the table.
pub const SQUARES: u32 = 8;
pub const SQUARE_PX: u32 = 32;

/// Boxwood and walnut, which is what a board is made of when the table
/// under it is the study's own wood.
const PALE: [u8; 3] = [199, 179, 133];
const DARK: [u8; 3] = [72, 44, 30];

pub fn chequer() -> blitzkit::texture::TextureData {
    let wide = SQUARES * SQUARE_PX;
    let mut pixels = Vec::with_capacity((wide * wide * 4) as usize);

    for y in 0..wide {
        for x in 0..wide {
            let dark = ((x / SQUARE_PX) + (y / SQUARE_PX)) % 2 == 1;
            let shade = match dark {
                true => DARK,
                false => PALE,
            };

            pixels.extend_from_slice(&[shade[0], shade[1], shade[2], 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, wide, pixels)
}

#[cfg(test)]
mod tests {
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

    fn whole(pieces: Vec<Piece>) -> Aabb {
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
