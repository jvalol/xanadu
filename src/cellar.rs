//! The stair behind the bookcase, and the room at the bottom of it. Spec 0007.
//!
//! Behind the nook's back wall rather than down through its floor. A secret
//! stair is a hole in a wall, not a hole in a carpet, and it costs less: the
//! nook's floor is one quad and a quad has no hole in it, so a stairwell inside
//! the room would have meant laying the boards in pieces round an opening.
//! Beyond the wall there is nothing to cut.
//!
//! Nothing here draws or reads a key, so where every tread sits and whether you
//! can get down them is arithmetic, checked without a window.

use crate::room::{self, CABINET, NOOK_DEEP, THICK, WALL};
use blitzkit::collision::Aabb;
use glam::{vec2, vec3, Vec2, Vec3};

/// How far down the cellar is from the nook.
pub const DOWN: f32 = 3.0;

/// The stair: how many treads, how tall each is, and how deep.
///
/// The riser is well inside what [`crate::walk::STEP`] can get you up, because
/// a stair you can only just climb is a stair you catch your feet on. Twelve of
/// them at a quarter each is the whole drop.
///
/// The tread is 0.3, which is what a stair looks like, and for a while it could
/// not be. It had to be 0.7, deeper than the body is from its middle to its
/// toe, because the step up was asked as a question about the body: raise a
/// sphere 0.9 across by one riser and it meets the next riser but one, with
/// nowhere to put its weight down. A stair you could walk down and not back up.
///
/// What is in front of your foot is a question about the floor. Asked straight
/// down instead of by moving a body at it, the tread goes back to being a
/// number about stairs.
pub const STEPS: usize = 12;
pub const RISER: f32 = DOWN / STEPS as f32;
pub const TREAD: f32 = 0.3;

/// How many bookcases the door is, and so how wide and how tall the opening is.
///
/// Two. One was 1.1, and you are 0.9 across: a tenth of a unit of daylight
/// either side, held for the nine units it takes to get down. Walked exactly
/// down the middle it fits, which is what the test did and why the test was
/// worth nothing. Nobody walks exactly down the middle of anything.
///
/// Two leaves rather than one wide one, each hinged at its own outer end, so
/// what comes out into the nook when it opens is a case on either side of the
/// opening rather than 2.2 of shelving across the floor.
pub const CASES: usize = 2;
pub const WIDE: f32 = crate::study::CASE.x * CASES as f32;
pub const HIGH: f32 = crate::study::CASE.z;

/// How much room there is over your head on the way down.
///
/// You are 1.55 at the eye, so this is comfortably over it, and the soffit goes
/// down with the stair rather than sitting flat: a flat ceiling at the cellar's
/// own height is a lid across the top of the flight.
pub const HEADROOM: f32 = 2.1;

/// The top of the stair head: where the shaft's sides stop and the lid over
/// the whole of it sits.
///
/// **The stair runs outside the building**, behind the bookcase and under the
/// lawn, and before 2026-12-17 it was open to the sky: the soffit was a slab a
/// third of a unit thick following the flight down, with nothing over it, so
/// its back came out of the grass as a timber ramp rising two and a half
/// metres to the wall. Jake walked up it from the field: *this ramp goes
/// nowhere i can see and the bookcase is accessible through it.* Filling what
/// is over the soffit makes the stair head solid, and this is the one height
/// the fill and the sides both stop at, because the lid is what closes the
/// shaft.
pub fn capped() -> f32 {
    HEADROOM + THICK
}

/// How wide the passage behind it is.
///
/// Wider than you by half again. A corridor with a hand's breadth either side
/// is a corridor you scrape along, and this one is the length of a staircase.
pub const PASSAGE: f32 = 1.8;

/// How far the shaft reaches past the back wall, which is the run of the stair
/// and a landing at each end of it.
pub const LANDING: f32 = 1.0;
pub const SHAFT: f32 = LANDING * 2.0 + STEPS as f32 * TREAD;

/// The cellar itself: how far it reaches past the foot of the stair, how wide,
/// and how high its ceiling is.
///
/// Lower than the nook's 3.2. A cellar with the headroom of a hall is a
/// basement, and the difference between the two is entirely the ceiling.
pub const DEEP: f32 = 10.0;
pub const SPAN: f32 = 9.0;
pub const TALL: f32 = 2.7;

/// The first of the bookcases along the back wall that swing. [`CASES`] of them
/// from here.
///
/// Not the middle. A door in the middle of a wall is a door, and the one thing
/// a secret door must not be is the obvious candidate.
pub const CASE: usize = 2;

/// A wine rack: how wide, how tall, how deep, and how many bottles across and
/// up it holds.
pub const RACK: Vec3 = glam::vec3(0.34, 1.75, 1.5);
pub const BOTTLES: (usize, usize) = (7, 8);
pub const BOTTLE: f32 = 0.085;
pub const BOTTLE_LONG: f32 = 0.3;

/// A barrel: how fat, how tall, and how much it bulges at the waist.
pub const BARREL: Vec3 = glam::vec3(0.95, 1.36, 0.95);
pub const BULGE: f32 = 0.16;

/// How far off a wall a rack or a barrel stands.
pub const AGAINST: f32 = 0.08;

/// The one book that is not a book: which leaf it stands in, which shelf, and
/// which along that shelf.
///
/// The copy said one of them is not a book and the room let you pull any of
/// them: clicking anywhere on either case worked, which makes the sentence a
/// lie and the door a pair of very large buttons. A handle you can find by
/// waving at a wall is not a handle.
///
/// Low enough to reach for and not the end of the row. Four hundred books and
/// one of them opens the wall, and nothing marks it, which is the whole idea.
pub const BOOK_SHELF: usize = 2;
pub const BOOK: usize = 6;

/// Whether a bookcase is one of the leaves.
pub fn swings(n: usize) -> bool {
    (CASE..CASE + CASES).contains(&n)
}

/// The face of the nook's back wall, which is where the opening is.
pub fn back() -> f32 {
    -(WALL + CABINET.x) - NOOK_DEEP + THICK * 0.5
}

/// The foot of the stair, which is where the cellar's floor starts and the one
/// number everything down there is measured from.
///
/// Written out nine times before this existed, and about to be written out a
/// tenth by the room behind it. Nine copies of one number is nine chances for
/// eight of them to be right.
pub fn stair_foot() -> f32 {
    back() - LANDING - STEPS as f32 * TREAD
}

/// Where the opening is along the wall, taken from the bookcase that swings.
pub fn opening(reaches: f32) -> f32 {
    let cases = room::bookcases(-reaches);
    let span: Vec<f32> = (CASE..CASE + CASES)
        .filter_map(|n| cases.get(n).map(|shelved| shelved.at.z))
        .collect();

    if span.is_empty() {
        return -reaches + 1.0;
    }

    span.iter().sum::<f32>() / span.len() as f32
}

/// What stands in the cellar, which is the reason there is one.
///
/// poolhall is a game and there is something to win, so by the hall's own rule
/// it belongs in a cabinet out there. A cabinet with pool on the screen is the
/// wrong object: pool is a table, and the thing you want is to walk up to the
/// table. cascada showed the shape of it. A bench that opens a window is a toy
/// too big for a bench, and a table that opens a window is a game too big for a
/// cabinet.
pub const POOLHALL: &str = "poolhall";

/// How big it is, and how far off the floor the slate sits.
///
/// Nine foot by four and a half, which is what a full size table is, at the
/// scale the rest of this building is built to.
pub const TABLE: Vec3 = glam::vec3(2.7, 0.78, 1.35);

/// The lamp over the table: how high it hangs over the cloth, and what it
/// throws.
///
/// A table has a light over it, and a cellar lit by nothing was a room of flat
/// grey surfaces with no shape to any of them. One fitting answers both: the
/// thing a pool room is lit by is the thing hanging over the table.
pub const LAMP_UP: f32 = 0.95;
pub const SHADE: Vec3 = glam::vec3(0.5, 0.1, 0.3);
pub const LAMP_LIT: f32 = 0.8;
pub const LAMP_RANGE: f32 = 6.0;
pub const LAMP_COLOUR: Vec3 = glam::vec3(1.0, 0.93, 0.78);

/// Where it stands: the middle of the cellar floor, turned so you come down the
/// stair at its end rather than its side.
pub fn table(reaches: f32) -> crate::room::Benched {
    let foot = stair_foot();

    crate::room::Benched {
        name: POOLHALL,
        at: vec3(foot - DEEP * 0.5, -DOWN, opening(reaches)),
        size: vec3(TABLE.z, TABLE.y, TABLE.x),
        // you come down the stair facing the room, so the side you work it from
        // is the side the stair is
        worked_from: Vec3::X,
    }
}

/// The table's rails and the pockets between them. Spec 0007.
///
/// It had four rails running the whole way round and nothing else, which is a
/// bench with a green top. What makes a pool table read as one is that the
/// rails are broken: six segments with a mouth at every break, four at the
/// corners and one halfway down each long side.
pub const RAIL: f32 = 0.115;
pub const RAIL_UP: f32 = 0.085;
pub const CUSHION: f32 = 0.042;
pub const POCKET: f32 = 0.085;

/// The rail's profile: the cap board over it, how far that oversails, and the
/// bead under it.
///
/// One box is a two by four, which is what Jake called this. A rail reads as
/// carved because of the lines down it: a cap that oversails throws a shadow,
/// and a bead under that throws another. Three boards and the same timber, and
/// it stops looking sawn.
pub const CAP: f32 = 0.024;
pub const CAP_OUT: f32 = 0.016;
pub const BEAD: f32 = 0.014;

/// The sights along the rails, which is the one marking every pool table in the
/// world carries and the quickest thing that says what this table is.
pub const SIGHT: f32 = 0.019;

/// The net under each pocket: how far it hangs.
///
/// Pockets drawn as discs read as something lying on the cloth however dark
/// they are, because nothing about a disc says there is anywhere to go. A bag
/// hanging under the mouth is what says a ball sinks.
pub const BAG: f32 = 0.2;

/// How far short of a pocket a cushion stops, past the mouth itself.
///
/// The jaws. Without them the rails meet the mouth square on and a ball has to
/// find a hole the width of itself in a flat wall; with them the opening is
/// funnelled, which is what every pocket on every table looks like.
pub const JAW: f32 = 0.05;

/// The playing surface, inside the rails.
pub fn baize(table: &crate::room::Benched) -> glam::Vec2 {
    glam::vec2(table.size.x - RAIL * 2.0, table.size.z - RAIL * 2.0)
}

/// Where the six pockets are, as points on the cloth: four corners and one
/// halfway down each long side.
pub fn pockets(table: &crate::room::Benched) -> Vec<Vec3> {
    let play = baize(table);
    let top = table.at + Vec3::Y * table.size.y;
    let mut out = Vec::new();

    // out in the gap between the rail ends rather than on the cloth's own edge.
    // On the edge the mouth is half under the cushion and half on the baize,
    // which is a hole in the wrong place.
    let out_by = RAIL * 0.45;

    for across in [-1.0f32, 1.0] {
        for along in [-1.0f32, 0.0, 1.0] {
            out.push(
                top + vec3(
                    across * (play.x * 0.5 + out_by),
                    0.0,
                    along * (play.y * 0.5 + out_by),
                ),
            );
        }
    }

    out
}

/// Where the sights go: three down each half of a long rail and three across
/// each short one, on the cap, which is where every table carries them.
pub fn sights(table: &crate::room::Benched) -> Vec<Vec3> {
    let play = baize(table);
    let top = table.at + Vec3::Y * (table.size.y + RAIL_UP + CAP * 0.5);
    let mut out = Vec::new();

    for across in [-1.0f32, 1.0] {
        for n in 1..=3 {
            let along = n as f32 / 4.0;

            for half in [-1.0f32, 1.0] {
                out.push(
                    top + vec3(
                        across * (play.x * 0.5 + RAIL * 0.5),
                        0.0,
                        half * along * play.y * 0.5,
                    ),
                );
            }
        }
    }
    for along in [-1.0f32, 1.0] {
        for half in [-1.0f32, 1.0] {
            out.push(
                top + vec3(
                    half * play.x * 0.25,
                    0.0,
                    along * (play.y * 0.5 + RAIL * 0.5),
                ),
            );
        }
    }

    out
}

/// A pocket's net: a bag, full at its mouth, drawn in as it goes down and
/// rounded shut at the bottom.
pub fn bag_mesh() -> blitzkit::mesh::MeshData {
    turned(20, 14, |v| {
        let waist = (1.0 - v * 0.5) * (1.0 - v.powi(6));

        (-v, waist)
    })
}

/// The six rails: a middle, a size, and which way the cushion on it faces.
pub fn rails(table: &crate::room::Benched) -> Vec<(Vec3, Vec3, Vec3)> {
    let play = baize(table);
    let top = table.at + Vec3::Y * table.size.y;
    let stop = POCKET + JAW;
    let mut out = Vec::new();

    // the two ends, each running between its corner pockets
    for along in [-1.0f32, 1.0] {
        out.push((
            top + vec3(0.0, RAIL_UP * 0.5, along * (play.y * 0.5 + RAIL * 0.5)),
            vec3((play.x - stop * 2.0).max(RAIL), RAIL_UP, RAIL),
            Vec3::Z * -along,
        ));
    }

    // and the four sides, each between a corner pocket and the middle one
    for across in [-1.0f32, 1.0] {
        for half in [-1.0f32, 1.0] {
            let from = stop;
            let to = (play.y * 0.5 - stop).max(stop + RAIL);

            out.push((
                top + vec3(
                    across * (play.x * 0.5 + RAIL * 0.5),
                    RAIL_UP * 0.5,
                    half * (from + to) * 0.5,
                ),
                vec3(RAIL, RAIL_UP, to - from),
                Vec3::X * -across,
            ));
        }
    }

    out
}

/// A barrel, as a surface turned about its own axis.
///
/// The engine will build a surface from a function of two numbers, so a barrel
/// is the one it is: round the way round, and fatter at the waist than at the
/// ends. Stacked out of boxes it would be a bin.
pub fn barrel_mesh() -> blitzkit::mesh::MeshData {
    turned(
        STAVES,
        20,
        lidded(|t| {
            let along = t - 0.5;
            // the belly, with a short straight run at each end where the chime
            // is. A cask that curves all the way to its rim is one drawn by
            // somebody who has only read about them.
            let straight = 0.06;
            let waist = if t < straight || t > 1.0 - straight {
                1.0 - BULGE
            } else {
                1.0 - BULGE * (along * 2.0) * (along * 2.0)
            };

            (along, waist)
        }),
    )
}

/// A flame: fat at the bottom, pinched in, and drawn to a point.
///
/// Its own shape because a box is not one. A fire made of slabs is a pile of
/// hot bricks, and the one thing everybody knows the look of without being
/// told is a flame.
pub fn flame_mesh() -> blitzkit::mesh::MeshData {
    turned(10, 12, |v| {
        let up = v;
        // fat at the base, drawn in at the waist, and tapering off the top
        let fat = (1.0 - up).powf(0.55) * (1.0 - 0.45 * (up * 2.6).sin().abs() * up);

        (up - 0.5, fat.max(0.0))
    })
}

/// A plain closed cylinder: a barrel's lid, a clock's dial, a candle, a coal.
///
/// Six steps along it and not one. [`lidded`] spends the first and last tenth
/// of the run closing the ends, so at one step the only two samples it ever
/// takes are both on a lid, both at no radius at all, and the whole mesh is two
/// points. It drew nothing, and everything made of it drew nothing: the dial
/// off the front of the clock, the candles under their own flames, and the bed
/// of coals under the fire.
pub fn peg_mesh() -> blitzkit::mesh::MeshData {
    turned(STAVES, 6, lidded(|t| (t - 0.5, 1.0)))
}

/// A cylinder with flat ends and no taper: a rope, a sheave, a winch drum.
///
/// [`peg_mesh`] will not do for anything long. It is [`lidded`] over six
/// steps, and six steps put no ring at the tenth where the lid ends, so the
/// first ring past the cap is an eighth of the way along and the whole of
/// that eighth is cone. On a candle that is a chamfer nobody sees. On the
/// crane's fall, three and a half metres of it, it is thirty centimetres of
/// spike at each end, which is what Jake saw on 2027-01-01: *the rope ends
/// in pointy needle like shapes.*
///
/// Three steps, with the rings falling exactly where the shape changes: a
/// disc, the side, a disc. The profile is written to be right at any `v`
/// rather than at the four it is asked for, since the one thing that can go
/// wrong here is a step count and a lid that disagree.
pub fn cord_mesh() -> blitzkit::mesh::MeshData {
    const END: f32 = 1.0 / 3.0;

    turned(STAVES, 3, |v| {
        if v < END {
            (-0.5, v / END)
        } else if v > 1.0 - END {
            (0.5, (1.0 - v) / END)
        } else {
            ((v - END) / END - 0.5, 1.0)
        }
    })
}

/// A profile with a lid on each end of it.
///
/// A turn with no lids is a tube, and a tube is only ever half there: the near
/// side draws, the far side is wound away from you and culled, so what you see
/// is a shell whose open edge swings round to follow you as you walk past. From
/// straight on it passes for a barrel, which is why it took walking past one.
///
/// The first and last tenth of the run go flat across each end, from the axis
/// out to wherever the side starts, so the thing is closed.
pub fn lidded(side: impl Fn(f32) -> (f32, f32)) -> impl Fn(f32) -> (f32, f32) {
    const LID: f32 = 0.1;

    move |v| {
        if v < LID {
            let (along, waist) = side(0.0);

            (along, v / LID * waist)
        } else if v > 1.0 - LID {
            let (along, waist) = side(1.0);

            (along, (1.0 - v) / LID * waist)
        } else {
            side((v - LID) / (1.0 - LID * 2.0))
        }
    }
}

/// A bottle's end, which is a short closed cylinder seen down its own axis.
pub fn bottle_mesh() -> blitzkit::mesh::MeshData {
    turned(
        14,
        22,
        lidded(|t| {
            let waist = if t < SHOULDER {
                1.0
            } else if t < SHOULDER + SLOPE {
                // the shoulder, which eases in rather than steps
                let eased = (t - SHOULDER) / SLOPE;

                1.0 - eased * eased * (1.0 - NECK)
            } else if t > 1.0 - LIP {
                NECK * 1.22
            } else {
                NECK
            };

            (t - 0.5, waist)
        }),
    )
}

/// Which glass a given bottle is, out of the few a cellar holds.
///
/// Seeded off where it stands, so a rack is mixed and stays mixed: a shelf
/// restocked every frame is a shelf that boils, which the nook's books already
/// taught this building once.
///
/// Every step of the mixing wraps. Two of them did not, and a multiply that
/// overflows is a panic in a debug build and silence in a release one: the
/// second bottle on any shelf took the whole cellar down, and nothing caught it
/// because nothing asked this function for a second bottle.
pub fn glass(rack: usize, row: usize, n: usize) -> usize {
    let mut roll = (rack as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add((row as u32).wrapping_mul(40_503))
        .wrapping_add((n as u32).wrapping_mul(2_246_822_519))
        | 1;
    roll ^= roll << 13;
    roll ^= roll >> 17;
    roll ^= roll << 5;

    roll as usize
}

/// How much of a bottle's length is cork, at the neck end.
pub const CORK: f32 = 0.055;

/// What a bottle is shaped like: where the shoulder starts, how long it takes
/// to come in, how thin the neck is, and how much of the end is the lip.
pub const SHOULDER: f32 = 0.52;
pub const SLOPE: f32 = 0.16;
pub const NECK: f32 = 0.3;
pub const LIP: f32 = 0.05;

/// How many staves round a barrel, which is how round everything turned down
/// here is.
pub const STAVES: u32 = 32;

/// A surface of revolution, skinned so that both its winding and its normals
/// face out of it.
///
/// Which way round you take the angle decides the winding, and the normals the
/// surface works out for itself are the cross of its two tangents, which that
/// same choice also decides. They are not the same thing and they went wrong
/// one at a time. Taken the obvious way round the faces draw and the normals
/// point into the barrel, so it lights as a pale lump. Taken the other way the
/// normals come out right and every triangle is wound away from you, so the
/// whole thing is culled and a barrel is a stray green fleck where one hoop
/// face survived.
///
/// So: the way round that winds them towards you, and the normals worked out
/// from that winding afterwards rather than from the parameters.
pub fn turned(
    round_steps: u32,
    steps: u32,
    profile: impl Fn(f32) -> (f32, f32),
) -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(round_steps, steps, |u, v| {
        let round = -u * std::f32::consts::TAU;
        let (along, waist) = profile(v);

        vec3(round.cos() * waist * 0.5, along, round.sin() * waist * 0.5)
    });
    mesh.compute_normals();

    mesh
}

/// How fat a barrel is at a given height, as a fraction of its widest.
pub fn waist_at(up: f32) -> f32 {
    let along = (up - 0.5) * 2.0;

    1.0 - BULGE * along * along
}

/// A hoop: the same turn with no bulge in it, which is a plain band.
///
/// Its own mesh rather than a cube. A cube round a round barrel meets it at the
/// middle of each face and sticks out at all four corners, so what you see is
/// not a hoop, it is a square collar, and two of them turn a barrel into a box.
/// That is what the barrels down here looked like, and the barrel underneath
/// was right the whole time.
pub fn hoop_mesh() -> blitzkit::mesh::MeshData {
    turned(STAVES, 1, |v| (v - 0.5, 1.0))
}

/// Where the hoops sit up a barrel, and how proud of it they stand.
pub const HOOPS: [f32; 4] = [0.1, 0.33, 0.67, 0.9];
pub const HOOP_OUT: f32 = 1.04;

/// The lid sunk inside the rim at each end, and how far down it sits.
pub const LID: f32 = 0.9;
pub const LID_DOWN: f32 = 0.035;
pub const HOOP_THICK: f32 = 0.05;

/// The inner face of one of the cellar's long walls.
///
/// **Named here because three things want it**: the racks stand against it,
/// the lamps hang on it, and spec 0115's plan is cut into it. The span is
/// measured wall middle to wall middle, so the face is half a wall in from
/// that, and every place that worked it out for itself was another account
/// of one wall.
pub fn long_wall(reaches: f32, side: f32) -> f32 {
    opening(reaches) + side * (SPAN * 0.5 - THICK * 0.5)
}

/// Where the wine racks stand: along both long walls, facing in.
///
/// Not along the end the stair comes through, which is where you arrive and
/// where you want to be able to see the room.
pub fn racks(reaches: f32) -> Vec<(Vec3, f32)> {
    let foot = stair_foot();
    let middle = foot - DEEP * 0.5;
    let run = SPAN - 1.6;
    let fits = (run / (RACK.z + 0.25)) as usize;
    let along = fits as f32 * (RACK.z + 0.25) - 0.25;
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        for n in 0..fits {
            // skipping the stretch the table stands against, so the racks are a
            // wall of bottles and not a shelf behind a pool cue
            let at = middle + (n as f32 + 0.5) * (RACK.z + 0.25) - along * 0.5;
            if (at - middle).abs() < TABLE.x * 0.5 + 0.9 {
                continue;
            }

            out.push((
                vec3(
                    at,
                    -DOWN,
                    long_wall(reaches, side) - side * (AGAINST + RACK.x * 0.5),
                ),
                side,
            ));
        }
    }

    out
}

/// Where the barrels stand: in the far corners, on end, in twos and threes.
///
/// On end rather than on their sides. A barrel on its side wants a cradle and a
/// cradle is three more boxes nobody will look at; a barrel on its end is what
/// a cellar with no room left looks like anyway.
pub fn barrels(reaches: f32) -> Vec<Vec3> {
    let foot = stair_foot();
    let far = foot - DEEP + THICK * 0.5 + AGAINST + BARREL.x * 0.5;
    let along = opening(reaches);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        for n in 0..3 {
            out.push(vec3(
                far + (n % 2) as f32 * BARREL.x * 0.82,
                -DOWN,
                along + side * (SPAN * 0.5 - 0.9 - n as f32 * BARREL.z * 0.92),
            ));
        }
    }

    out
}

/// The fireplace in the far wall: how wide the opening is, how high, how deep
/// it is cut in, and how far the surround stands past it.
/// What is burning on the hearth: how wide the bed of it is, in
/// metres, and how much heat it gives, in kilowatts. Spec 0166 in the
/// engine works out the rest of it.
///
/// Half a metre at a hundred and twenty kilowatts, which is a fire of
/// split logs in a hearth this size: it stands three quarters of a
/// metre, which is well under the head of the surround, and it puffs
/// twice a second.
pub const BURNS_WIDE: f32 = 0.5;
pub const KILOWATTS: f32 = 120.0;
pub const SOOT: f32 = 0.5;

pub const FIRE_WIDE: f32 = 1.5;
pub const FIRE_HIGH: f32 = 1.15;
pub const FIRE_DEEP: f32 = 0.55;
pub const FIRE_ROUND: f32 = 0.28;
pub const MANTEL: f32 = 0.16;

/// The top of the mantel, which is what anything standing on it stands on.
///
/// Worked out here rather than in the drawing, so the shelf and the things on
/// it cannot disagree about where it is. Two lists of where a surface is has
/// already hung a sconce in a doorway and put a grey patch over four hundred
/// books in this building.
pub fn mantel_top(reaches: f32) -> Vec3 {
    let at = hearth(reaches);

    vec3(
        at.x + (THICK + MANTEL) * 0.5,
        at.y + FIRE_HIGH + FIRE_ROUND + MANTEL * 0.6,
        at.z,
    )
}

/// A candlestick: a foot, a stem with a knop in it, and a cup at the top.
pub fn candlestick_mesh() -> blitzkit::mesh::MeshData {
    turned(
        14,
        26,
        lidded(|t| {
            let waist = if t < 0.06 {
                1.0
            } else if t < 0.1 {
                0.9 - (t - 0.06) / 0.04 * 0.6
            } else if t < 0.46 {
                0.3
            } else if t < 0.56 {
                // the knop, which is the swelling halfway up a stem and the one
                // thing that says turned rather than cut
                0.3 + ((t - 0.46) / 0.1 * std::f32::consts::PI).sin() * 0.26
            } else if t < 0.88 {
                0.28
            } else {
                0.3 + (t - 0.88) / 0.12 * 0.5
            };

            (t - 0.5, waist)
        }),
    )
}

/// A decanter: a broad body, a shoulder, a narrow neck and a flared lip.
pub fn decanter_mesh() -> blitzkit::mesh::MeshData {
    turned(
        16,
        24,
        lidded(|t| {
            let waist = if t < 0.42 {
                (0.55 + t * 1.1).min(1.0)
            } else if t < 0.62 {
                let eased = (t - 0.42) / 0.2;

                1.0 - eased * eased * 0.72
            } else if t < 0.9 {
                0.28
            } else {
                0.28 + (t - 0.9) / 0.1 * 0.22
            };

            (t - 0.5, waist)
        }),
    )
}

/// A glass: a foot, a stem and a bowl.
pub fn glass_mesh() -> blitzkit::mesh::MeshData {
    turned(
        12,
        20,
        lidded(|t| {
            let waist = if t < 0.07 {
                1.0
            } else if t < 0.12 {
                0.95 - (t - 0.07) / 0.05 * 0.78
            } else if t < 0.42 {
                0.17
            } else {
                0.17 + ((t - 0.42) / 0.58).powf(0.6) * 0.78
            };

            (t - 0.5, waist)
        }),
    )
}

/// How big the things on the mantel are, and where along it they stand.
pub const CANDLESTICK: Vec3 = glam::vec3(0.12, 0.34, 0.12);
/// The candle in it, and the flame on that.
///
/// Short and fat enough to see. A taper the width of a pencil is a line a few
/// pixels wide at the far side of a room, so the flame looked like it was
/// floating a hand's width over an empty stick.
pub const CANDLE: f32 = 0.15;
pub const CANDLE_FAT: f32 = 0.052;
pub const CANDLE_FLAME: f32 = 0.075;
/// The clock's body: the box the dial is set into, and nothing else.
///
/// **Wider than it was**, because the case gained a column either side of
/// the dial and a dial that fills the front leaves nowhere for them. The
/// body alone is not the clock any more: everything under and over it is
/// [`clock_case`].
pub const CLOCK: Vec3 = glam::vec3(0.13, 0.28, 0.33);

/// The dial on the front of it: how much of the case it takes, how proud it
/// stands, and how thick the bezel round it is.
///
/// Big. A clock reads as a clock because of the dial and nothing else, and a
/// small pale disc on a brown box reads as a brown box.
pub const DIAL: f32 = 0.78;
pub const DIAL_OUT: f32 = 0.012;
pub const BEZEL: f32 = 1.16;

/// The case round the body: a bun foot, a plinth, mouldings over and under,
/// a cornice and a caddy, each as its own height.
///
/// **A moulding is a step, and three steps are a moulding.** Nothing here is
/// carved: each of these is a box a little wider or narrower than the one it
/// sits on, and what reads as ornament is the shadow line where one meets
/// the next. Jake, of the first one, which was a box with a flat slab on
/// top: the wood frame of it could be more decorated and ornate.
pub const CLOCK_FOOT: f32 = 0.020;
pub const CLOCK_FOOT_WIDE: f32 = 0.032;
pub const CLOCK_PLINTH: f32 = 0.030;
pub const CLOCK_MOULD: f32 = 0.010;
pub const CLOCK_CORNICE: f32 = 0.022;
pub const CLOCK_CADDY: f32 = 0.026;

/// How far a moulding stands proud of the body, and how far a foot is set in
/// from the plinth's corner.
pub const CLOCK_STEP: f32 = 0.016;
pub const CLOCK_FOOT_IN: f32 = 0.020;

/// The columns either side of the dial, and the finial over the lot.
pub const CLOCK_PILLAR: f32 = 0.026;
pub const CLOCK_PILLAR_IN: f32 = 0.018;
pub const CLOCK_FINIAL: f32 = 0.058;
pub const CLOCK_FINIAL_WIDE: f32 = 0.038;

/// How thick a hand is cut on this dial.
///
/// **Its own number and not the back room's.** `clock::HAND_THICK` is 14
/// millimetres on a ring 1.84 across; the same hand on a dial a fifth that
/// size would be a plank.
pub const CLOCK_HAND_THICK: f32 = 0.004;

/// The case, from the shelf up, each piece as a middle and a size measured
/// from the point the clock stands on.
///
/// **One stack, built by adding heights**, rather than seven boxes each
/// placed at its own number. A moulding written as its own offset is the
/// fault this building keeps making: move the plinth and the body stays
/// where it was, with a shadow line through the middle of nothing.
pub fn clock_case() -> Vec<(Vec3, Vec3)> {
    let body = CLOCK;
    let out = |step: f32| vec3(body.x + step * 2.0, 0.0, body.z + step * 2.0);
    let stack: [(f32, f32); 6] = [
        // the plinth, and the moulding that takes it in to the body
        (CLOCK_PLINTH, CLOCK_STEP),
        (CLOCK_MOULD, CLOCK_STEP * 0.5),
        (body.y, 0.0),
        // and out again over it, to the cornice and the caddy on top
        (CLOCK_MOULD, CLOCK_STEP * 0.5),
        (CLOCK_CORNICE, CLOCK_STEP),
        (CLOCK_CADDY, -CLOCK_STEP * 2.0),
    ];

    let mut up = CLOCK_FOOT;
    let mut out_of_it = Vec::new();

    for (tall, step) in stack {
        let size = out(step);

        out_of_it.push((vec3(0.0, up + tall * 0.5, 0.0), vec3(size.x, tall, size.z)));
        up += tall;
    }

    out_of_it
}

/// Where the middle of the dial is, from the point the clock stands on.
///
/// **Read by the dial, the bezel, the marks, the hands and the columns**,
/// which is five places that were four numbers before any of this moved.
pub fn clock_dial_at() -> Vec3 {
    let (at, _) = clock_case()[2];

    at
}

/// The four feet, as their middles.
pub fn clock_feet() -> Vec<Vec3> {
    let (_, plinth) = clock_case()[0];
    let half = vec3(plinth.x, 0.0, plinth.z) * 0.5 - Vec3::splat(CLOCK_FOOT_IN);

    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .iter()
        .map(|(x, z)| vec3(half.x * x, CLOCK_FOOT * 0.5, half.z * z))
        .collect()
}

/// The two columns flanking the dial, as their middles, with how tall each
/// one is.
///
/// **Against the face and not in front of it**, so most of each column is
/// inside the body and what shows is the round half of it. Two boxes in one
/// plane fight; a round thing half buried in a flat one does not.
pub fn clock_pillars() -> Vec<(Vec3, f32)> {
    let body = clock_case()[2];
    let (at, size) = body;
    let out = size.x * 0.5;
    let aside = size.z * 0.5 - CLOCK_PILLAR_IN;

    [-1.0f32, 1.0]
        .iter()
        .map(|side| (vec3(out, at.y, aside * side), size.y))
        .collect()
}

/// Where the finial stands: on the caddy, on the middle.
pub fn clock_finial_at() -> Vec3 {
    let (at, size) = clock_case()[5];

    vec3(0.0, at.y + size.y * 0.5, 0.0)
}

/// The three hands, sized for a dial this big.
///
/// **The same `Hand` the clock in the back room is built from**, per spec
/// 0130, so there is one account in this building of what a hand is and how
/// fast its arbor turns. What differs is the reach, and the one thing that
/// matters: this one does not beat.
///
/// **A seconds hand that creeps is a quartz clock's**, which spec 0130 says
/// while refusing one, and is right about the clock it is written on: that
/// one hangs on a pendulum through a thirty tooth escape wheel and
/// physically cannot sweep. This one has no train in sight at all, so
/// nothing is contradicted by a hand that moves the way Jake asked for.
pub fn clock_hands() -> Vec<crate::clock::Hand> {
    use crate::clock::{Hand, HOUR_HAND, MINUTE_HAND, SECOND_HAND};

    vec![
        Hand {
            turns: HOUR_HAND,
            at: glam::Vec2::ZERO,
            long: 0.52,
            cut: 1.4,
            beats: false,
        },
        Hand {
            turns: MINUTE_HAND,
            at: glam::Vec2::ZERO,
            long: 0.78,
            cut: 1.0,
            beats: false,
        },
        Hand {
            turns: SECOND_HAND,
            at: glam::Vec2::ZERO,
            long: 0.86,
            cut: 0.5,
            beats: false,
        },
    ]
}

/// Where a thing at `turn` sits on the mantel clock's dial, as an offset from
/// the middle of it.
///
/// **Both halves of the sign, because either one alone reads as an error.**
/// `clock::along` gives a direction across the dial and up it, and across
/// here runs to the room's plus z, which is the reader's left: the dial faces
/// plus x, so a reader has forward minus x and up plus y, and forward crossed
/// with up is minus z. `clock::turned` counts the other way round, being
/// negative as the hour grows. The two cancel, and a hand at three o'clock
/// lands on minus z, which is the reader's right, which is where three
/// o'clock is.
///
/// Written here rather than in the drawing because the hands and the quarter
/// marks both want it, and because a face laid out the wrong way round is a
/// clock running backwards: the same fault, in the same week, as a map
/// mirrored about the way you were looking.
pub fn clock_on_the_dial(turn: f32, reach: f32) -> Vec3 {
    let way = crate::clock::along(turn);

    vec3(0.0, way.y * reach, way.x * reach)
}

/// A bun foot: a squat turned ball, flat where it meets the plinth and flat
/// where it meets the shelf.
pub fn bun_mesh() -> blitzkit::mesh::MeshData {
    turned(
        12,
        10,
        lidded(|t| {
            let round = (t * std::f32::consts::PI).sin();

            (t - 0.5, 0.45 + round * 0.55)
        }),
    )
}

/// A finial: a foot, an urn and a point, which is the shape on the top of
/// every bracket clock ever made.
pub fn finial_mesh() -> blitzkit::mesh::MeshData {
    turned(
        12,
        20,
        lidded(|t| {
            let waist = if t < 0.12 {
                0.9
            } else if t < 0.22 {
                0.9 - (t - 0.12) / 0.1 * 0.45
            } else if t < 0.62 {
                let round = ((t - 0.22) / 0.4 * std::f32::consts::PI).sin();

                0.45 + round * 0.55
            } else {
                (1.0 - (t - 0.62) / 0.38).powf(0.7) * 0.4
            };

            (t - 0.5, waist)
        }),
    )
}
pub const DECANTER: Vec3 = glam::vec3(0.17, 0.27, 0.17);
pub const GLASS: Vec3 = glam::vec3(0.09, 0.14, 0.09);

/// What the fire throws: its colour, how bright, and how far.
///
/// The main light in the room now, with the table's lamp over the cloth and the
/// red ones low on the walls behind it. A cellar lit by a fire is the warmest
/// room in the building, which is the whole of what this one is for.
pub const FIRE_LIT: f32 = 1.5;
pub const FIRE_RANGE: f32 = 9.0;
pub const FIRE_COLOUR: Vec3 = glam::vec3(1.0, 0.56, 0.24);

/// How much a fire wanders, and how fast.
///
/// Two rates that do not divide into each other, so it never repeats on any
/// beat you could tap along to. One sine is a pulse and a pulse is a warning
/// light.
pub const FLICKER: f32 = 0.17;
pub fn flicker(since: f32) -> f32 {
    let wander = (since * 11.3).sin() * 0.62 + (since * 4.7).sin() * 0.38;

    1.0 - FLICKER + FLICKER * wander
}

/// Where the fire is: the middle of the far wall, at the floor.
/// The surround standing out of the wall: two jambs, a lintel, and the mantel
/// over the lot, each as a middle and a size.
///
/// Named here rather than written out where it is drawn, because it is both
/// drawn and walked into, and those are the two lists this building keeps
/// letting drift.
pub fn surround(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let at = hearth(reaches);
    let out = crate::room::THICK;
    let (wide, high, round) = (FIRE_WIDE, FIRE_HIGH, FIRE_ROUND);

    vec![
        (
            vec3(
                at.x + out * 0.5,
                at.y + high * 0.5,
                at.z - (wide + round) * 0.5,
            ),
            vec3(out, high + round, round),
        ),
        (
            vec3(
                at.x + out * 0.5,
                at.y + high * 0.5,
                at.z + (wide + round) * 0.5,
            ),
            vec3(out, high + round, round),
        ),
        (
            vec3(at.x + out * 0.5, at.y + high + round * 0.5, at.z),
            vec3(out, round, wide + round * 2.0),
        ),
        (
            mantel_top(reaches) - Vec3::Y * MANTEL * 0.3,
            vec3(out + MANTEL, MANTEL * 0.6, wide + round * 3.0),
        ),
    ]
}

/// The fireplace as the one box you walk into.
///
/// It had no collider at all and the wall behind it was doing the work, which
/// very nearly held: a body walked at the fire stopped at x -22.949 and the
/// stone reaches out to -22.940. Nine millimetres. The camera's near plane is
/// a hundred, so standing at the fire put the near plane nine centimetres
/// inside the mantel and you saw through it into the dark.
///
/// One box and not four, because the gaps between a jamb, a lintel and a
/// mantel are the inside of a fireplace.
pub fn fireplace(reaches: f32) -> Aabb {
    let at = hearth(reaches);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));

    for (middle, size) in surround(reaches) {
        lo = lo.min(middle - size * 0.5);
        hi = hi.max(middle + size * 0.5);
    }

    Aabb::new(vec3(lo.x, at.y, lo.z), hi)
}

pub fn hearth(reaches: f32) -> Vec3 {
    let foot = stair_foot();

    vec3(foot - DEEP + THICK * 0.5, -DOWN, opening(reaches))
}

/// The panelling: how wide a board is, the gap between two, and how high the
/// dado and its rail sit.
///
/// Boards rather than a picture of boards. A wall is one box, and a cube's
/// corners run nought to one however big it is, so a timber texture on one
/// would be a single plank the size of the wall.
pub const BOARD: f32 = 0.42;
pub const BOARD_GAP: f32 = 0.02;
pub const BOARD_OUT: f32 = 0.05;

/// Floor to ceiling, not to a dado rail.
///
/// Panelling that stops at waist height and leaves plain wall above it is what
/// a dining room has. A room panelled the whole way is a room somebody spent
/// money on, and that is the point of this one.
pub const SKIRTING: f32 = 0.2;
pub const CORNICE: f32 = 0.18;

/// The stile either side of each panel and the rail above and below it, which
/// is what turns a flat board into a raised panel.
pub const STILE: f32 = 0.075;
pub const PANEL_IN: f32 = 0.022;

/// Where the panelling goes: each wall as its face, which way it stands out,
/// and where it starts and ends along itself.
pub fn panelled(reaches: f32) -> Vec<(f32, f32, f32, f32, bool, f32)> {
    let foot = stair_foot();
    let along = opening(reaches);
    let (near, far) = (
        along - SPAN * 0.5 + THICK * 0.5,
        along + SPAN * 0.5 - THICK * 0.5,
    );

    // and the near end in two pieces either side of the way in, which was
    // missing: the wall you face coming down the stair, and so the one wall of
    // the room anybody arriving actually looks at.
    let gap = PASSAGE * 0.5 + THICK;

    vec![
        // the two long walls, which run along z
        (
            near,
            1.0,
            foot - DEEP + THICK * 0.5,
            foot - THICK * 0.5,
            false,
            0.0,
        ),
        // the +z wall in three runs round the way through to the spa, for the
        // same reason the far wall is in three round the fireplace: panelling
        // over an opening is boards with a room behind them.
        (
            far,
            -1.0,
            foot - DEEP + THICK * 0.5,
            crate::spa::doorway(reaches).x - crate::spa::DOOR * 0.5,
            false,
            0.0,
        ),
        (
            far,
            -1.0,
            crate::spa::doorway(reaches).x + crate::spa::DOOR * 0.5,
            foot - THICK * 0.5,
            false,
            0.0,
        ),
        (
            far,
            -1.0,
            crate::spa::doorway(reaches).x - crate::spa::DOOR * 0.5,
            crate::spa::doorway(reaches).x + crate::spa::DOOR * 0.5,
            false,
            crate::spa::LINTEL,
        ),
        // the far end round the fireplace. In one piece the panelling ran
        // behind the fire, so through the opening you saw mahogany boards with
        // flames in front of them. In two pieces it left the chimney breast
        // bare, which is worse: the wall over a fireplace is the one piece of
        // wall in a room that everybody looks at.
        //
        // So: either side of the hearth the whole way up, and over it from the
        // mantel to the ceiling.
        (
            foot - DEEP + THICK * 0.5,
            1.0,
            near,
            along - FIRE_WIDE * 0.5 - FIRE_ROUND,
            true,
            0.0,
        ),
        (
            foot - DEEP + THICK * 0.5,
            1.0,
            along + FIRE_WIDE * 0.5 + FIRE_ROUND,
            far,
            true,
            0.0,
        ),
        (
            foot - DEEP + THICK * 0.5,
            1.0,
            along - FIRE_WIDE * 0.5 - FIRE_ROUND,
            along + FIRE_WIDE * 0.5 + FIRE_ROUND,
            true,
            FIRE_HIGH + FIRE_ROUND + MANTEL,
        ),
        // and the near one, round the stair
        (foot - THICK * 0.5, -1.0, near, along - gap, true, 0.0),
        (foot - THICK * 0.5, -1.0, along + gap, far, true, 0.0),
    ]
}

/// The floor of the room, as the middle and size of a quad lying on it.
///
/// Its own quad rather than the top of the stone box it sits on, because a
/// cube's corners run nought to one however big it is, so boards laid on one
/// are a single plank ten units long. A quad can be given a tile count.
pub const PLANK: f32 = 1.6;
pub fn floor(reaches: f32) -> (Vec3, Vec3) {
    let foot = stair_foot();

    (
        vec3(foot - DEEP * 0.5, -DOWN, opening(reaches)),
        vec3(DEEP - THICK, 0.0, SPAN - THICK),
    )
}

/// The ceiling: how big a coffer is meant to be, how wide the beams between
/// them are, how far they hang below, and the moulding round each panel.
///
/// Coffered, because a flat ceiling is the one surface in a room nobody spent
/// anything on and this room is meant to read as one somebody did. A grid of
/// beams with a sunk panel in every square is what the ceiling of a library
/// looks like and has looked like for four hundred years.
pub const COFFER: f32 = 2.1;
pub const BEAM: f32 = 0.2;
pub const BEAM_DOWN: f32 = 0.17;
pub const MOULD: f32 = 0.055;
pub const SUNK: f32 = 0.05;
pub const BOSS: f32 = 0.11;

/// A thing on the ceiling: where it is and how big.
pub type Timber = (Vec3, Vec3);

/// The beams across the ceiling, as a middle and a size each, and the coffers
/// between them.
pub fn ceiling(reaches: f32) -> (Vec<Timber>, Vec<Timber>) {
    let foot = stair_foot();
    let middle = vec3(foot - DEEP * 0.5, -DOWN + TALL, opening(reaches));
    let (deep, span) = (DEEP - THICK, SPAN - THICK);
    let (across, along) = (
        (deep / COFFER).round().max(1.0),
        (span / COFFER).round().max(1.0),
    );
    let (step_x, step_z) = (deep / across, span / along);
    let up = middle.y - BEAM_DOWN * 0.5;

    let mut beams = Vec::new();
    // the beams one way, then the other, so the grid is a grid and not a set of
    // stripes
    for n in 0..=(across as usize) {
        beams.push((
            vec3(middle.x - deep * 0.5 + n as f32 * step_x, up, middle.z),
            vec3(BEAM, BEAM_DOWN, span),
        ));
    }
    for n in 0..=(along as usize) {
        beams.push((
            vec3(middle.x, up, middle.z - span * 0.5 + n as f32 * step_z),
            vec3(deep, BEAM_DOWN, BEAM),
        ));
    }

    let mut coffers = Vec::new();
    for row in 0..(across as usize) {
        for col in 0..(along as usize) {
            coffers.push((
                vec3(
                    middle.x - deep * 0.5 + (row as f32 + 0.5) * step_x,
                    middle.y,
                    middle.z - span * 0.5 + (col as f32 + 0.5) * step_z,
                ),
                vec3(step_x - BEAM, 0.0, step_z - BEAM),
            ));
        }
    }

    (beams, coffers)
}

/// How wide a board of the stairwell's panelling is, and how long.
///
/// The shaft is boarded and not papered with one enormous board. A cube's
/// texture runs nought to one on every face however big the face is, so the
/// grain that is right on a stair tread came out on this wall as one
/// cathedral-figure arch four metres across, in blocks you could count: a
/// hundred and twenty-eight pixels of picture over four and a third metres of
/// wall.
pub const PANEL_WIDE: f32 = 0.26;
pub const PANEL_LONG: f32 = 2.2;

/// How far the boarding stands off the wall behind it.
///
/// Off it rather than in it. Laid in the same plane as the face it covers, two
/// exposed surfaces share a plane and fight, which is the fault this building
/// has now hit seven times.
pub const PANEL_PROUD: f32 = 0.012;

/// The faces of the stairwell worth boarding: the middle of each, how big it
/// is, and which way along z it looks.
///
/// Both z faces of each wall of the shaft, because which of the two you can see
/// depends on which side of it you are, and a face inside the other wall is
/// hidden rather than fighting.
pub fn shaft_faces(reaches: f32) -> Vec<(Vec3, Vec2, f32)> {
    built(reaches)
        .into_iter()
        .filter(|(_, made)| *made == Made::Shaft)
        .flat_map(|(box_, _)| {
            let size = box_.max - box_.min;
            let middle = (box_.min + box_.max) * 0.5;

            [-1.0f32, 1.0].iter().copied().map(move |looks| {
                (
                    vec3(
                        middle.x,
                        middle.y,
                        if looks > 0.0 { box_.max.z } else { box_.min.z } + looks * PANEL_PROUD,
                    ),
                    vec2(size.x, size.y),
                    looks,
                )
            })
        })
        .collect()
}

/// The raked ceiling over the flight, as a middle, a size and a turn about z.
///
/// One slab following the slope rather than the dozen steps the collision is
/// built of.
pub fn soffit(reaches: f32) -> (Vec3, Vec3, f32) {
    let face = back();
    let along = opening(reaches);
    let top = vec3(face - LANDING, HEADROOM, along);
    let foot = vec3(
        face - LANDING - STEPS as f32 * TREAD,
        HEADROOM - DOWN,
        along,
    );
    let run = foot - top;

    (
        (top + foot) * 0.5 + Vec3::Y * THICK * 0.5,
        vec3(run.length(), THICK, PASSAGE + THICK * 2.0),
        run.y.atan2(run.x),
    )
}

/// Where the rug lies: in front of the fire, which is where a rug goes.
pub fn rug(reaches: f32) -> (Vec3, Vec3) {
    let at = hearth(reaches);
    let long = 3.4;

    (
        vec3(at.x + 0.6 + long * 0.5, -DOWN, at.z),
        vec3(long, 0.0, 2.3),
    )
}

/// Where the cellar's own lamps hang, which are not the table's.
///
/// Low on the walls and few. A cellar lit like a hall is a basement with the
/// lights on; what makes a room downstairs worth sitting in is one bright thing
/// to stand round and everything else going dark at the edges.
pub fn lamps(reaches: f32) -> Vec<Vec3> {
    let foot = stair_foot();
    let along = opening(reaches);

    vec![
        vec3(
            foot - DEEP * 0.25,
            -DOWN + GLOW_UP,
            along - SPAN * 0.5 + THICK,
        ),
        vec3(
            foot - DEEP * 0.25,
            -DOWN + GLOW_UP,
            along + SPAN * 0.5 - THICK,
        ),
        vec3(
            foot - DEEP * 0.75,
            -DOWN + GLOW_UP,
            along - SPAN * 0.5 + THICK,
        ),
        vec3(
            foot - DEEP * 0.75,
            -DOWN + GLOW_UP,
            along + SPAN * 0.5 - THICK,
        ),
        vec3(foot - DEEP + THICK, -DOWN + GLOW_UP, along),
    ]
}

/// What those lamps are: how high, how far they reach, and their colour.
///
/// Red, and faint. Not a red room: the table's own lamp is warm and white and
/// is what you see by, and these are what the walls and the bottles are. A
/// cellar lit red throughout is a darkroom.
pub const GLOW_UP: f32 = 1.7;
pub const GLOW_LIT: f32 = 0.42;
pub const GLOW_RANGE: f32 = 5.5;
pub const GLOW: Vec3 = glam::vec3(1.0, 0.33, 0.26);

/// Every box the stair and the cellar are made of.
///
/// The shaft runs out in -x from the opening, so the stair goes away from the
/// nook rather than along it. Each tread is a slab reaching down to the cellar
/// floor rather than a step of its own thickness, because what is under a stair
/// is not anything anybody sees and a solid run is one box fewer to fall
/// between.
/// What a box down here is made of, which is the only reason the stair and the
/// cellar are told apart at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Made {
    Tread,
    Stone,
    /// The ceiling over the stair, which is built one box per tread so that it
    /// steps down with it, and must not be drawn that way: the ceiling of a
    /// staircase that is itself a staircase is the thing you look at instead of
    /// the stair.
    Soffit,
    /// The sides of the shaft, panelled like the room they lead to rather than
    /// left as the bare stone they started as.
    Shaft,
}

/// Every box the way down is built of, and what each one is.
///
/// The shell: the stair, the shaft and the room. Not the furniture, which has
/// its own shapes and is drawn as those. Taken off `solid` it drew the racks
/// and the barrels as the stone cubes that stop you walking into them, each one
/// standing exactly where the thing itself stands and completely hiding it. The
/// barrels were in there the whole time, inside a box.
pub fn built(reaches: f32) -> Vec<(Aabb, Made)> {
    shell(reaches)
        .into_iter()
        .enumerate()
        .map(|(n, box_)| {
            // the order `shell` builds them in: a tread each, then a soffit
            // over each, then the landing's soffit, the landing, the cellar's
            // floor, the shaft's two sides, and the room
            let made = if n < STEPS {
                Made::Tread
            } else if n <= STEPS * 2 {
                Made::Soffit
            } else if n == STEPS * 2 + 1 {
                Made::Tread
            } else if n == STEPS * 2 + 3 || n == STEPS * 2 + 4 {
                Made::Shaft
            } else {
                Made::Stone
            };

            (box_, made)
        })
        .collect()
}

pub fn solid(reaches: f32) -> Vec<Aabb> {
    let mut out = shell(reaches);

    // the fireplace, which the wall behind it was all but doing for
    out.push(fireplace(reaches));

    // the racks and the barrels, which are things you walk into rather than
    // through. A cellar you can stand inside the furniture of is a cellar with
    // pictures of furniture in it.
    for (at, _) in racks(reaches) {
        out.push(Aabb::from_center_size(
            at + Vec3::Y * RACK.y * 0.5,
            vec3(RACK.z, RACK.y, RACK.x),
        ));
    }
    for at in barrels(reaches) {
        out.push(Aabb::from_center_size(
            at + Vec3::Y * BARREL.y * 0.5,
            BARREL,
        ));
    }

    out
}

/// What the way down puts between the sight and whatever is past it.
///
/// **The whole shell, and the stair head is why.** `Room::opaque` held the
/// building's own walls, and the shaft out under the lawn is not one of them:
/// measured 2026-12-17, seventy-six standing places in the field behind the
/// building could point straight through four metres of masonry at the book
/// that opens the cellar and pull it. Jake found the near half of that from
/// on top of the stair head: *the bookcase is accessible through it.*
///
/// **The shaft, and not the cellar's own walls.** Those have the way through
/// to the baths cut in them, and a door set in a wall is at the wall's own
/// distance: handed the whole shell, the sight lost the baths' door from
/// inside the cellar, which `tests::the_sight_finds_what_each_work_in_the_clip_works`
/// caught. What is wanted here is the masonry between the field and the
/// book, which is the stair head and the two sides under it.
pub fn stops_the_sight(reaches: f32) -> Vec<Aabb> {
    let mut out = sides(reaches);

    out.extend(head(reaches));
    out
}

/// The slab the cellar's floor actually is, which `room::Room::grounds`
/// gathers with every other room's.
///
/// **Not `floor` above.** That one is the clear floor of the room, inset by
/// the wall thickness and flat, which is what you place things on. This is
/// the box the walk meets, wall footings and all. The two differ by half a
/// wall on every side, and a rule about where one room's ground stops wants
/// the second: asked with the first it reported a hole along the whole of the
/// baths' wall that is not there.
pub fn ground(reaches: f32) -> Aabb {
    let foot = stair_foot();

    Aabb::from_center_size(
        vec3(foot - DEEP * 0.5, -DOWN - THICK * 0.5, opening(reaches)),
        vec3(DEEP, THICK, SPAN),
    )
}

/// The shell: the stair, the shaft and the room, and nothing standing in them.
fn shell(reaches: f32) -> Vec<Aabb> {
    let along = opening(reaches);
    let face = back();
    let mut out = Vec::new();

    // the treads, going down and out. Each is a slab from its own top all the
    // way to under the cellar floor, which is one box fewer to fall between
    // and is anyway what the underside of a stair looks like.
    let under = -DOWN - THICK;
    for n in 0..STEPS {
        let top = -(n as f32 + 1.0) * RISER;
        let from = face - LANDING - n as f32 * TREAD;

        out.push(Aabb::from_center_size(
            vec3(from - TREAD * 0.5, (top + under) * 0.5, along),
            vec3(TREAD, top - under, PASSAGE),
        ));
    }

    // a soffit over the stair, following it down. Flat at the cellar's own
    // ceiling it was a lid across the top of the flight: the stair starts at
    // nought and that ceiling is at -0.5, so the way down was sealed half a
    // unit below the landing. A stairwell's ceiling goes down with its stair.
    for n in 0..STEPS {
        let top = -(n as f32) * RISER + HEADROOM;
        let from = face - LANDING - n as f32 * TREAD;

        out.push(Aabb::from_center_size(
            vec3(from - TREAD * 0.5, top + THICK * 0.5, along),
            vec3(TREAD, THICK, PASSAGE + THICK * 2.0),
        ));
    }
    // the landing's own soffit stops at the far side of the back wall rather
    // than the near one. `back` is the wall's inner face, which is where the
    // nook is, so a box starting there reaches a third of a unit into the wall
    // and fights the lintel over the opening for the same pixels: a grey
    // rectangle with stippled edges, hanging over the books.
    out.push(Aabb::from_center_size(
        vec3(
            face - THICK - (LANDING - THICK) * 0.5,
            HEADROOM + THICK * 0.5,
            along,
        ),
        vec3(LANDING - THICK, THICK, PASSAGE + THICK * 2.0),
    ));

    // the landing at the top, level with the nook's own floor
    out.push(Aabb::from_center_size(
        vec3(face - LANDING * 0.5, -THICK * 0.5, along),
        vec3(LANDING, THICK, PASSAGE),
    ));

    // the cellar's floor
    let foot = stair_foot();
    out.push(ground(reaches));

    // the shaft's two sides, so a stair with no bannister is still a stair you
    // cannot walk off sideways
    // from the far side of the back wall, like the soffit, and no higher than
    // the soffit either. They reached the wall's near face and a unit and a
    // half above the nook's floor, which puts them inside the wall and inside
    // the room over it.
    out.extend(sides(reaches));

    // and the cellar's own walls, up to its own low ceiling
    let middle = -DOWN + TALL * 0.5;
    for (at, size) in [
        // the far end
        (vec3(foot - DEEP, middle, along), vec3(THICK, TALL, SPAN)),
        // and the near one in two pieces, because the stair comes through it.
        // In one piece it was a wall across the foot of the flight: you could
        // walk the whole way down and not get in.
        (
            vec3(foot, middle, along - (SPAN + PASSAGE) * 0.25),
            vec3(THICK, TALL, (SPAN - PASSAGE) * 0.5),
        ),
        (
            vec3(foot, middle, along + (SPAN + PASSAGE) * 0.25),
            vec3(THICK, TALL, (SPAN - PASSAGE) * 0.5),
        ),
        // the two long sides
        (
            vec3(foot - DEEP * 0.5, middle, along - SPAN * 0.5),
            vec3(DEEP, TALL, THICK),
        ),
        // the +z side in three pieces round the way through to the spa, per
        // spec 0008. The far wall would be the obvious place for another room
        // and it is the fireplace: a door through a chimney breast is a door
        // into a fire.
        (
            vec3(
                (foot - DEEP + (crate::spa::doorway(reaches).x - crate::spa::DOOR * 0.5)) * 0.5,
                middle,
                along + SPAN * 0.5,
            ),
            vec3(
                (crate::spa::doorway(reaches).x - crate::spa::DOOR * 0.5) - (foot - DEEP),
                TALL,
                THICK,
            ),
        ),
        (
            vec3(
                ((crate::spa::doorway(reaches).x + crate::spa::DOOR * 0.5) + foot) * 0.5,
                middle,
                along + SPAN * 0.5,
            ),
            vec3(
                foot - (crate::spa::doorway(reaches).x + crate::spa::DOOR * 0.5),
                TALL,
                THICK,
            ),
        ),
        (
            vec3(
                crate::spa::doorway(reaches).x,
                -DOWN + crate::spa::LINTEL + (TALL - crate::spa::LINTEL) * 0.5,
                along + SPAN * 0.5,
            ),
            vec3(crate::spa::DOOR, TALL - crate::spa::LINTEL, THICK),
        ),
        // and a lid on it
        (
            vec3(foot - DEEP * 0.5, -DOWN + TALL, along),
            vec3(DEEP, THICK, SPAN),
        ),
    ] {
        out.push(Aabb::from_center_size(at, size));
    }

    out.extend(head(reaches));
    out
}

/// The stair head: the mass between the rake and the lid.
///
/// **What makes the part of the way down that stands out in the lawn a solid
/// thing rather than a ramp.** See `capped`. One box a step, sitting on the
/// rake, because the rake is a slope and a flat-bottomed block over it would
/// hang down into the landing at the top of the flight.
///
/// Between the shaft's sides rather than over them, so what shows outdoors
/// is the sides' own faces and this one's flat top, and nothing of it shares
/// a plane with anything already on show.
pub fn head(reaches: f32) -> Vec<Aabb> {
    let along = opening(reaches);
    let face = back();

    (0..STEPS)
        .map(|n| {
            let on = -(n as f32) * RISER + HEADROOM;
            let from = face - LANDING - n as f32 * TREAD;

            Aabb::from_center_size(
                vec3(from - TREAD * 0.5, (on + capped()) * 0.5, along),
                vec3(TREAD, capped() - on, PASSAGE),
            )
        })
        .collect()
}

/// The shaft's two sides, so a stair with no bannister is still a stair you
/// cannot walk off sideways.
pub fn sides(reaches: f32) -> Vec<Aabb> {
    let along = opening(reaches);
    let face = back();
    let shaft = SHAFT - LANDING - THICK;
    let up = capped();

    [-1.0f32, 1.0]
        .iter()
        .copied()
        .map(|side| {
            Aabb::from_center_size(
                vec3(
                    face - THICK - shaft * 0.5,
                    (up - DOWN) * 0.5,
                    along + side * (PASSAGE + THICK) * 0.5,
                ),
                vec3(shaft, up + DOWN, THICK),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A room of this building, for the two tests below that want one.
    fn room() -> crate::room::Room {
        crate::room::Room::of(
            (0..12)
                .map(|n| {
                    crate::cabinet::Cabinet::found(
                        &format!("game{}", n),
                        std::path::Path::new("/nowhere"),
                    )
                })
                .collect::<Vec<_>>(),
        )
    }

    /// A body of your size walked from one point towards another.
    fn walked(solid: &[Aabb], from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let step = 1.0 / 60.0;
        let (mut at, mut falling, mut owed) = (from, 0.0f32, 0.0f32);

        for _ in 0..(seconds / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = match way.length_squared() > 1e-4 {
                true => way.normalize() * crate::SPEED,
                false => Vec3::ZERO,
            };
            let (next, fell) =
                crate::walk::walk(at, wish, falling, crate::RADIUS, step, solid, owed <= 0.0);

            owed = (owed - crate::walk::CLIMBS * step).max(0.0) + (next.y - at.y).max(0.0);
            at = next;
            falling = fell;
        }

        at
    }

    /// Spec 0007: the stair head is a wall from the lawn, not a ramp up it.
    ///
    /// **The flight runs outside the building.** It leaves the nook behind
    /// the bookcase, goes down under the lawn, and what was over it was a
    /// rake a third of a unit thick with the sky on top: from the field its
    /// back came out of the grass and climbed two and a half metres to the
    /// wall in steps of a quarter, which is four tenths under `walk::STEP`.
    /// Jake walked up it and asked what it was for. Filled to `capped` it is
    /// a stair head, which is what a cellar stair outside a building has.
    ///
    /// Walked at rather than measured, because what was wrong with it was
    /// that you could walk up it.
    #[test]
    fn the_stair_head_is_a_wall_from_the_lawn() {
        let one = room();
        let along = opening(one.reaches);
        let ground = -DOWN + TALL;
        let got = walked(
            &one.solid(),
            vec3(stair_foot() - 2.0, ground, along),
            vec3(back(), ground, along),
            6.0,
        );

        assert!(
            got.y < ground + crate::walk::STEP,
            "six seconds at the stair head puts you {:.2} up it",
            got.y - ground
        );
        // and stopped at its face rather than inside it
        assert!(
            got.x < stair_foot() + TREAD,
            "it walked to {:.2}, and the head starts at {:.2}",
            got.x,
            stair_foot()
        );
    }

    /// Spec 0007: the lawn cannot point at the book that opens the cellar.
    ///
    /// **The sight is stopped by walls and the shaft is not one.** Measured
    /// before this: seventy-six standing places in the field behind the
    /// building could aim through the stair head at the one book and pull
    /// it. Jake found it from on top of the head, which is the easiest half
    /// of it to meet. `stops_the_sight` is the fix and this is what says so.
    ///
    /// The shaft's own footprint is left out of the sweep, because a body
    /// in there is a body on the stair, and from the stair the case at the
    /// top of the flight is exactly what you are meant to be able to point
    /// at.
    #[test]
    fn nothing_in_the_lawn_can_point_at_the_book() {
        let one = room();
        let book = one.handle().expect("a book that is a handle");
        let along = opening(one.reaches);
        let aside = PASSAGE * 0.5 + THICK + crate::RADIUS;
        let mut seen = Vec::new();
        let mut x = stair_foot() - 5.0;

        while x < back() {
            let mut z = along - 4.0;

            while z < along + 4.0 {
                let outdoors = x < stair_foot() - crate::RADIUS || (z - along).abs() > aside;
                let from = vec3(x, -DOWN + TALL + crate::EYE, z);

                if outdoors
                    && one.looking_at(from, book.center() - from) == Some(crate::room::Seen::Case)
                {
                    seen.push((x, z));
                }

                z += 0.5;
            }

            x += 0.5;
        }

        assert!(
            seen.is_empty(),
            "{} places in the lawn can pull the book, the first at {:?}",
            seen.len(),
            seen.first()
        );
    }

    /// Spec 0007: you stop far enough from the fire to see it.
    ///
    /// The wall behind the fireplace was all that stopped you, and it very
    /// nearly worked: a body walked at the fire came to rest nine
    /// millimetres from the stone. The camera's near plane is a hundred, so
    /// the near plane sat nine centimetres inside the mantel and you looked
    /// straight through it.
    ///
    /// Asked of the eye and not of the body. The body is a sphere at your
    /// feet and it never reaches the mantel's height at all, so a test on
    /// the body passes with no collider there, which is what the first one
    /// written for this did.
    #[test]
    fn you_stop_far_enough_from_the_fire_to_see_it() {
        let room = crate::room::Room::of(
            (0..12)
                .map(|n| {
                    crate::cabinet::Cabinet::found(
                        &format!("game{}", n),
                        std::path::Path::new("/nowhere"),
                    )
                })
                .collect::<Vec<_>>(),
        );
        let solid = room.solid();
        let fire = hearth(room.reaches);
        let step = 1.0 / 60.0;
        let (mut at, mut falling) = (vec3(fire.x + 3.0, fire.y + 0.2, fire.z), 0.0);

        for _ in 0..300 {
            let way = vec3(fire.x - at.x, 0.0, fire.z - at.z);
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

        // the near plane, which the engine leaves at a tenth of a metre
        const NEAR: f32 = 0.1;
        let eye = at + Vec3::Y * crate::EYE;

        for (middle, size) in surround(room.reaches) {
            let past = ((eye - middle).abs() - size * 0.5).max(Vec3::ZERO);

            assert!(
                past.length() > NEAR,
                "a body walked at the fire leaves its eye {:.3} from a piece \
                 of the surround at {:?}, and the near plane is {NEAR}",
                past.length(),
                middle
            );
        }
    }

    /// Spec 0007: every bottle a cellar holds can be asked which glass it is.
    ///
    /// The one test this function wanted. It mixes with a wrapping multiply and
    /// two steps of it were not wrapping, so the second bottle on a shelf
    /// panicked in debug and quietly gave a different cellar in release. No
    /// test asked for a second bottle, so the gate stayed green and the room
    /// died on sight.
    #[test]
    fn every_bottle_on_every_shelf_has_a_glass() {
        let (rows, along) = BOTTLES;

        for rack in 0..racks(8.3).len() {
            for row in 0..rows {
                for n in 0..along {
                    let _ = glass(rack, row, n);
                }
            }
        }

        // and at the sizes the drawing asks for, which are not the loop's
        for n in 0..along {
            let _ = glass(n * 31, n, n * 7);
        }

        assert_ne!(
            glass(0, 0, 0),
            glass(0, 0, 1),
            "two bottles side by side are the same glass"
        );
    }

    /// Spec 0007: the table has six pockets, at the corners and halfway down
    /// each long side.
    #[test]
    fn the_table_has_six_pockets() {
        let table = table(8.3);
        let found = pockets(&table);
        let play = baize(&table);
        let top = table.at.y + table.size.y;

        assert_eq!(found.len(), 6, "a pool table has six pockets");
        for at in &found {
            assert!(
                (at.y - top).abs() < 1e-5,
                "a pocket at {} off the bed",
                at.y
            );
            // on the cushion line rather than out in the cloth: every one of
            // them is at the cloth's edge across the table, and at its end or
            // its middle along it
            let across = (at.x - table.at.x).abs();
            let along = (at.z - table.at.z).abs();

            // in the gap between the rail ends: past the cloth's edge, and
            // not past the outside of the rail
            assert!(
                across > play.x * 0.5 && across < play.x * 0.5 + RAIL,
                "a pocket {} across a cloth {} wide with rails {} deep",
                across,
                play.x,
                RAIL
            );
            assert!(
                along < RAIL || (along > play.y * 0.5 && along < play.y * 0.5 + RAIL),
                "a pocket {} along a cloth {} long",
                along,
                play.y
            );
        }

        // four of them are corners and two are on the long sides
        let middles = found
            .iter()
            .filter(|at| (at.z - table.at.z).abs() < 1e-5)
            .count();
        assert_eq!(middles, 2, "the side pockets are not halfway down");
    }

    /// Spec 0007: and six rails, with a mouth between every pair of them.
    ///
    /// Four rails running the whole way round is a bench with a green top. The
    /// breaks are the whole point: a cushion has to stop short of a pocket or
    /// the mouth is a hole in a flat wall.
    #[test]
    fn the_rails_stop_short_of_every_pocket() {
        let table = table(8.3);
        let rails = rails(&table);

        assert_eq!(rails.len(), 6, "six rails and six breaks");

        for at in pockets(&table) {
            for (middle, size, _) in &rails {
                let half = *size * 0.5;
                let into = vec3(
                    (half.x - (at.x - middle.x).abs()).max(0.0),
                    0.0,
                    (half.z - (at.z - middle.z).abs()).max(0.0),
                );

                // a rail may reach the mouth but never cover it
                assert!(
                    into.x < POCKET || into.z < POCKET,
                    "a rail at {:?} covers the pocket at {:?}",
                    middle,
                    at
                );
            }
        }
    }

    /// Spec 0007: every cushion faces in across the cloth.
    ///
    /// The old rails were placed from the wrong axis's half width and stood out
    /// in the room with the cloth lying under them. Which way a cushion looks
    /// is the thing that cannot be eyeballed from above.
    #[test]
    fn every_cushion_faces_the_cloth() {
        let table = table(8.3);
        let middle = table.at + Vec3::Y * table.size.y;

        for (at, _, facing) in rails(&table) {
            let inward = (middle - vec3(at.x, middle.y, at.z)).normalize_or_zero();

            assert!(
                facing.dot(inward) > 0.5,
                "a cushion at {:?} faces {:?} and the cloth is {:?}",
                at,
                facing,
                inward
            );
        }
    }

    use crate::walk::walk;
    use glam::Vec3;

    /// Spec 0007: everything turned down here has a surface on it.
    ///
    /// A profile with lids spends the ends of its run closing them, so a mesh
    /// given too few steps samples nothing but lids and comes out as a handful
    /// of points with no skin between. That is not a thin shape or a wrong
    /// shape, it is nothing at all, and it is invisible in the one way that
    /// matters: the thing simply is not there and the room looks like somebody
    /// forgot to add it.
    /// Spec 0422: the cord is a cylinder, and a cylinder has no spike on it.
    ///
    /// The fault this is here for is quiet on everything else turned in the
    /// building. [`peg_mesh`]'s cap is a cone over an eighth of its length,
    /// and an eighth of a candle is two millimetres. An eighth of the
    /// crane's fall is thirty centimetres, and Jake saw it from under the
    /// jib: *the rope ends in pointy needle like shapes.*
    ///
    /// So the test is on the shape and not on the picture, and it is on the
    /// one thing that tells the two apart. Asking that every vertex be on a
    /// cap or at the full width passes on the peg as well: its cone is the
    /// face between the cap and the first full ring, and neither end of
    /// that face is part way out. What the cone costs is length, so the
    /// test is that the cord has only two heights in it. Everything it is
    /// made of stands at one end or the other, and the side between them
    /// is straight by having nowhere else to be.
    #[test]
    fn the_cord_is_straight_from_end_to_end() {
        let mesh = cord_mesh();

        for one in &mesh.vertices {
            let along = one.position[1];

            assert!(
                (along.abs() - 0.5).abs() < 1e-3,
                "the cord has a ring {:.3} along, and a cylinder has rings \
                 at its two ends and nowhere else",
                along
            );
        }
    }

    #[test]
    fn everything_turned_has_a_surface() {
        for (what, mesh) in [
            ("barrel", barrel_mesh()),
            ("hoop", hoop_mesh()),
            ("peg", peg_mesh()),
            ("cord", cord_mesh()),
            ("bottle", bottle_mesh()),
            ("candlestick", candlestick_mesh()),
            ("decanter", decanter_mesh()),
            ("glass", glass_mesh()),
            ("flame", flame_mesh()),
        ] {
            let widest = mesh
                .vertices
                .iter()
                .map(|v| vec3(v.position[0], 0.0, v.position[2]).length())
                .fold(0.0f32, f32::max);
            let tall = mesh.bounds().size().y;

            assert!(
                mesh.triangle_count() > 16,
                "the {} is {} triangles",
                what,
                mesh.triangle_count()
            );
            assert!(widest > 0.1, "the {} is {} across", what, widest);
            assert!(tall > 0.5, "the {} is {} tall", what, tall);
        }
    }

    /// Spec 0007: a barrel is skinned the right way out.
    ///
    /// The normal is the cross of the surface's two tangents, so which way
    /// round you go decides which side of the skin is the outside. The obvious
    /// way round points it into the barrel: every face is wound away from you,
    /// the near half is culled, and what is left is the inside of the far wall,
    /// which draws as a pale lump with corners on it.
    #[test]
    fn a_barrel_is_skinned_outwards() {
        let mesh = barrel_mesh();

        // the winding, which is the half this test did not ask about and the
        // half that was wrong. A stored normal pointing out and a triangle
        // wound inwards are both possible at once, and a triangle wound away
        // from you is culled and drawn nowhere.
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let corner = |n: usize| Vec3::from(mesh.vertices[triangle[n] as usize].position);
            let (a, b, c) = (corner(0), corner(1), corner(2));
            let wound = (b - a).cross(c - b);
            let middle = (a + b + c) / 3.0;
            // out from the middle of the barrel rather than out from its axis,
            // because it has lids on it now and the way out of a lid is up
            let out = middle;

            if wound.length() < 1e-9 || out.length() < 1e-4 {
                continue;
            }

            assert!(
                wound.normalize().dot(out.normalize()) > 0.0,
                "a triangle at {:?} is wound {:?}, which is inwards",
                middle,
                wound.normalize()
            );
        }

        // and the normals, which have to agree with it
        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.position);
            let normal = Vec3::from(vertex.normal);

            if at.length() < 1e-3 || normal.length() < 1e-3 {
                continue;
            }

            assert!(
                normal.normalize().dot(at.normalize()) > -0.01,
                "a face at {:?} looks {:?}, which is inwards",
                at,
                normal
            );
        }

        // and it is closed, so there is no side of it that is not there
        let top = mesh
            .vertices
            .iter()
            .filter(|v| v.position[1] > 0.49)
            .count();
        let bottom = mesh
            .vertices
            .iter()
            .filter(|v| v.position[1] < -0.49)
            .count();

        assert!(
            top > 2 && bottom > 2,
            "a barrel with {}/{} ends",
            top,
            bottom
        );

        // and it is fatter at the waist than at its ends, which is the whole
        // difference between a barrel and a drum
        let fattest = mesh
            .vertices
            .iter()
            .map(|v| vec3(v.position[0], 0.0, v.position[2]).length())
            .fold(0.0f32, f32::max);
        let ends = mesh
            .vertices
            .iter()
            .filter(|v| v.position[1].abs() > 0.49)
            .map(|v| vec3(v.position[0], 0.0, v.position[2]).length())
            .fold(0.0f32, f32::max);

        assert!(
            fattest > ends * 1.1,
            "the waist is {} and the ends are {}",
            fattest,
            ends
        );
    }

    /// Spec 0007: the stair is one you can walk, which is a thing about the
    /// riser and not about the drawing.
    #[test]
    fn a_tread_is_lower_than_a_step() {
        let (riser, step) = (RISER, crate::walk::STEP);
        assert!(
            riser < step * 0.75,
            "a riser of {} against a step of {} is a stair you catch your feet on",
            riser,
            step
        );
        assert!((STEPS as f32 * RISER - DOWN).abs() < 1e-5);
    }

    /// Spec 0007: and the run fits in the shaft that holds it.
    #[test]
    fn the_stair_fits_the_shaft() {
        let run = STEPS as f32 * TREAD;

        assert!(run + LANDING * 2.0 <= SHAFT + 1e-5, "the run is {}", run);
    }

    /// Spec 0007: you can walk down it, and back up.
    ///
    /// Walked rather than reasoned about, by the same code that moves you in
    /// the room. A stair is the one thing in this building where what the
    /// arithmetic says and what happens when somebody walks at it have ever
    /// come apart.
    #[test]
    fn you_can_walk_down_it_and_back_up() {
        let reaches = 9.4;
        let solid = solid(reaches);
        let along = opening(reaches);
        let radius = crate::RADIUS;
        let speed = 4.2;
        let dt = 1.0 / 60.0;

        // from the landing, walking out away from the nook
        let mut at = vec3(back() - 0.5, 0.0, along);
        let mut falling = 0.0;
        for _ in 0..300 {
            let (next, fell) = walk(at, Vec3::NEG_X * speed, falling, radius, dt, &solid, true);
            at = next;
            falling = fell;
        }

        assert!(
            (at.y + DOWN).abs() < 0.05,
            "you got to {} and the cellar floor is at {}",
            at.y,
            -DOWN
        );

        // and back up the way you came, as far as the landing. Only as far: past
        // it is the nook, and the nook's floor is the room's business and not
        // in this test's geometry, so walking on walks off the end of the world.
        let mut back_up = false;
        for _ in 0..360 {
            let (next, fell) = walk(at, Vec3::X * speed, falling, radius, dt, &solid, true);
            at = next;
            falling = fell;

            if at.y.abs() < 0.01 {
                back_up = true;
                break;
            }
        }

        assert!(back_up, "you got as far back up as {}", at.y);
    }

    /// Spec 0007: the clock's case is one stack, every piece resting on the
    /// one under it.
    ///
    /// **Which is the whole reason it is built by adding heights.** A
    /// moulding written as its own offset is two accounts of where the body
    /// is, and this building has hung a sconce in a doorway and put a grey
    /// patch over four hundred books that way. A gap here is a shadow line
    /// through the middle of nothing.
    #[test]
    fn the_clock_case_is_one_stack_with_nothing_floating() {
        let case = clock_case();
        let mut top = CLOCK_FOOT;

        assert_eq!(case.len(), 6, "the case is {} pieces", case.len());

        for (n, (at, size)) in case.iter().enumerate() {
            let bottom = at.y - size.y * 0.5;

            assert!(
                (bottom - top).abs() < 1e-6,
                "piece {} starts at {:.4} and the one under it ends at {:.4}",
                n,
                bottom,
                top
            );
            assert!(size.y > 0.0, "piece {} has no height", n);

            top = at.y + size.y * 0.5;
        }
    }

    /// Spec 0007: every foot is under the plinth and inside its footprint.
    #[test]
    fn every_foot_stands_under_the_plinth() {
        let (plinth_at, plinth) = clock_case()[0];
        let bottom = plinth_at.y - plinth.y * 0.5;
        let feet = clock_feet();

        assert_eq!(feet.len(), 4);

        for foot in feet {
            assert!(
                (foot.y + CLOCK_FOOT * 0.5 - bottom).abs() < 1e-6,
                "a foot tops out at {:.4} and the plinth starts at {:.4}",
                foot.y + CLOCK_FOOT * 0.5,
                bottom
            );
            assert!(
                foot.y - CLOCK_FOOT * 0.5 > -1e-6,
                "a foot reaches {:.4} below the shelf",
                foot.y - CLOCK_FOOT * 0.5
            );

            for (along, half) in [(foot.x, plinth.x * 0.5), (foot.z, plinth.z * 0.5)] {
                assert!(
                    along.abs() + CLOCK_FOOT_WIDE * 0.5 <= half + 1e-6,
                    "a foot runs {:.4} out of a plinth half {:.4} across",
                    along.abs() + CLOCK_FOOT_WIDE * 0.5,
                    half
                );
            }
        }
    }

    /// Spec 0007: the columns stand either side of the dial and touch
    /// neither it nor the edge of the body.
    ///
    /// **The one measurement in the case that can quietly go wrong.** The
    /// dial is a share of the body's height and the columns are set in from
    /// its width, so the two are sized off different numbers and a wider
    /// dial walks into them without anything else changing.
    #[test]
    fn the_columns_stand_clear_of_the_dial() {
        let (_, body) = clock_case()[2];
        let bezel = body.y * DIAL * BEZEL * 0.5;
        let pillars = clock_pillars();

        assert_eq!(pillars.len(), 2);

        for (at, tall) in pillars {
            let inner = at.z.abs() - CLOCK_PILLAR * 0.5;
            let outer = at.z.abs() + CLOCK_PILLAR * 0.5;

            assert!(
                inner > bezel,
                "a column reaches in to {:.4} and the bezel reaches out to {:.4}",
                inner,
                bezel
            );
            assert!(
                outer < body.z * 0.5,
                "a column reaches out to {:.4} and the body stops at {:.4}",
                outer,
                body.z * 0.5
            );
            assert!(
                (tall - body.y).abs() < 1e-6,
                "a column is {:.4} tall against a body of {:.4}",
                tall,
                body.y
            );
        }
    }

    /// Spec 0007: the dial is set into the body and does not run into the
    /// mouldings over or under it.
    #[test]
    fn the_dial_fits_the_body_it_is_set_into() {
        let (at, body) = clock_case()[2];
        let bezel = body.y * DIAL * BEZEL * 0.5;
        let middle = clock_dial_at();

        assert!(
            (middle - at).length() < 1e-6,
            "the dial is at {:?} and the body is at {:?}",
            middle,
            at
        );
        assert!(
            bezel < body.y * 0.5,
            "the dial reaches {:.4} and the body is half {:.4} tall",
            bezel,
            body.y * 0.5
        );
    }

    /// Spec 0130: this one sweeps where the clock in the back room steps.
    ///
    /// **Both halves, because either alone passes on the wrong clock.** The
    /// hands are the back room's own `Hand`, so the thing that makes this
    /// one different is `beats`, and `when` is what reads it.
    #[test]
    fn the_mantel_clock_sweeps_where_the_back_room_steps() {
        let hours = 10.0 + 10.0 / 60.0 + 17.4 / 3600.0;

        assert!(
            clock_hands().iter().all(|hand| !hand.beats),
            "a hand on the mantel clock beats"
        );

        for hand in clock_hands() {
            let at = crate::clock::when(hand.beats, hours);

            assert!(
                (at - hours).abs() < 1e-9,
                "a hand reads {:.6} where the time is {:.6}",
                at,
                hours
            );
        }

        assert!(
            crate::clock::hands().iter().any(|hand| hand.beats),
            "nothing in the back room beats any more, so this says nothing"
        );
    }

    /// Spec 0007: a hand points where the hour says, read as a person
    /// standing in front of the clock would read it.
    ///
    /// **The reader's right is worked out and not asserted.** The dial faces
    /// the room's plus x, so a reader has forward minus x and up plus y, and
    /// their right hand is the cross of those two. Writing minus z in here
    /// instead would be this test agreeing with the drawing about a
    /// convention they had both got backwards.
    #[test]
    fn a_hand_points_where_the_hour_says() {
        let right = Vec3::NEG_X.cross(Vec3::Y);
        let up = Vec3::Y;

        for (hours, want, which) in [
            (0.0, up, "midnight"),
            (3.0, right, "three"),
            (6.0, -up, "six"),
            (9.0, -right, "nine"),
        ] {
            let turn = crate::clock::turned(crate::clock::HOUR_HAND, hours);
            let at = clock_on_the_dial(turn, 1.0);

            assert!(
                at.distance(want) < 1e-5,
                "the hour hand at {} points {:?} and should point {:?}",
                which,
                at,
                want
            );
        }

        // and the minute hand, which is the same answer twelve times faster
        let quarter = crate::clock::turned(crate::clock::MINUTE_HAND, 15.0 / 60.0);

        assert!(
            clock_on_the_dial(quarter, 1.0).distance(right) < 1e-5,
            "the minute hand at a quarter past points {:?}",
            clock_on_the_dial(quarter, 1.0)
        );
    }
}
