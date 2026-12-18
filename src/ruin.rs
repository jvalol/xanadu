//! The ruined hall on the terrace. Spec 0303.
//!
//! **Because the steps wanted a reason.** The rock's north skirt is a
//! flight of ten shallow courses climbing out of the meadow onto a floor
//! sixty metres long with nothing on it. Jake, flying over it on
//! 2026-12-18: *there should be some reason for these steps, maybe some
//! kind of ancient ruins or a castle could fit.* A stair that goes up to
//! a lawn is a stair nobody built.
//!
//! So the terrace is the floor of something, and what is left of the
//! something is here: four walls with most of their height gone, the
//! stumps of the posts that carried the roof, and the stone that came
//! off the walls lying where it fell.
//!
//! **A hall and not a keep.** This world has Bifröst at one end and
//! Valhalla at the other, and a crenellated tower belongs to a different
//! story. A long hall with a door in its gable end is the building this
//! building is already a descendant of, which is why what is left of it
//! stands in the yard behind the garden rather than out in the field:
//! the garden's north wall is its neighbour, not its ruin.
//!
//! **In the yard it is given rather than at coordinates of its own.**
//! Everything here is read off the walls that are already round that
//! floor: the garden's north face, the far room's west wall, the field's
//! own line and the pad's north rim. A hall written in numbers would
//! stand still while the terrace under it moved.

use blitzkit::collision::Aabb;
use blitzkit::mesh::MeshData;
use glam::{vec3, Vec3};

/// How thick the walls are.
///
/// **Thicker than the building's own**, which is `room::THICK` at 0.55.
/// A wall whose top is open to the weather is read by its top, and a
/// thin one reads as a screen stood on edge. Eight tenths is two blocks
/// and a joint.
pub const WALL: f32 = COURSE * 2.0;

/// How many metres of wall one tile of [`crate::carpet::stonework`]
/// covers.
///
/// **Six courses to the tile**, which is what that texture draws, so a
/// course is 1.9 / 6 and a block in it is about half a metre by a
/// third. That is a stone two people lift, which is the size the rest of
/// this building's masonry is drawn at.
pub const TILE: f32 = 1.9;

/// How far the hall stands clear of the yard's own walls, so there is a
/// way round the outside of it.
///
/// **Two and a half, which is two bodies and a gap.** A body is 0.9
/// across and the skill's figure for anywhere somebody has to pass is
/// 1.05 clear. Round the back of a ruin is not a corridor, so it gets
/// more than the least.
pub const ROUND: f32 = 2.5;

/// How far short of the pad's north rim the hall stops.
///
/// **Twelve, so the stair arrives somewhere.** You come up the rock's
/// courses onto open floor and the ruin stands in front of you. Landing
/// against its gable would make the stair a service entrance.
pub const SHORT: f32 = 12.0;

/// How far north of the garden's wall the hall's own south wall stands.
pub const BEHIND_THE_GARDEN: f32 = 11.0;

/// How wide the way in is.
///
/// **One tile of the wall's own picture**, which is six courses and
/// 1.9. A doorway is as wide as the body going through it, which is
/// 0.9, and this building's own doors are 0.95: twice that, because
/// the leaf is long gone and what is left is the hole it hung in.
///
/// It is in courses like everything else in plan here, and in an even
/// number of them, so that centred in its gable both jambs stand on a
/// course line rather than halfway through a block.
pub const DOORWAY: f32 = TILE;

/// The course the wall is laid in, which is the picture's own: six to
/// `TILE`, as `carpet::stonework` lays them.
///
/// **A loose stone lying on its side is one course tall**, which is
/// 0.317, and that is under `walk::STEP`'s 0.42, so every stone on this
/// floor is one you walk over rather than one that stops you. A ruin
/// you have to pick your way through on a route the planner lays is a
/// ruin that makes the place worse.
///
/// **Every loose stone is sized off this.** Jake, of the first build:
/// *the blocks don't seem planned, so while most are normal sized some
/// are really thin.* They were rolled between a low and a high number
/// on each of three axes, which gives slabs, planks and dice, and a
/// wall does not fall into dice. A block that came off this wall is one
/// course high, a whole number of courses long, and either the wall's
/// full thickness or split down the bed.
pub const COURSE: f32 = TILE / 6.0;

/// How long a fallen block is, in courses, and how deep, as a share of
/// the wall's thickness. Three lengths and two depths, which is what a
/// course of ashlar has in it.
const LONGS: [f32; 3] = [3.0, 2.0, 1.0];
const DEEPS: [f32; 2] = [1.0, 0.5];

/// How far a corner is pulled in when a stone is weathered, as a share
/// of the stone's own size, and how big a chip off one is.
///
/// **Jake: *there isn't any crumbling, blocks like this aged by
/// centuries get weathered and fall apart a bit.*** A box has eight
/// right angles and a stone that has lain out in this weather since the
/// roof went has none, so every corner of every loose stone is pulled
/// in by its own amount and no two faces of it are parallel. A share of
/// the stone and not a length, so a chip the size of a fist is chipped
/// like one rather than rounded away to nothing.
const CHIPPED: f32 = 0.42;
const CHIP: f32 = 0.30;
/// How many chips lie along a metre of standing wall.
const CHIPS_A_METRE: f32 = 0.55;
/// How many are offered to each stone of a crest, and how often one
/// of them is there: a wall head with rubble on every block of it is
/// a gravel path laid along the top.
const CHIPS_ON_A_CREST: usize = 3;
const SHEDS: f32 = 0.45;
const CHIPS_EACH: usize = 7;

/// What each kind of loose stone weathers by, since one seed for all
/// of them would chip every stone in a heap the same way.
const CREST_SEED: u32 = 0x1F35_A7C1;
const FELL_SEED: u32 = 0x77B1_0E25;
const CHIP_SEED: u32 = 0x4D9C_3B07;

/// How long a bay is.
///
/// **Two tiles of the wall's own picture**, which is twelve courses
/// and 3.8. A bay is the span a pair of posts carries, so it is the
/// one length in this building that is neither a stone nor a
/// clearance, and taking it off the masonry's own module is what keeps
/// the posts standing on course lines.
pub const BAY: f32 = TILE * 2.0;

/// How far in from the inner face of a side wall the posts stand.
///
/// **Eight courses, which leaves seven clear.** The post is two
/// courses thick, so an aisle set out at eight has 2.22 between the
/// wall and the post, against the 1.05 the skill asks for anywhere
/// somebody has to pass. That puts the nave at fourteen courses, 4.43,
/// which is wider than either aisle: a nave narrower than its aisles
/// is a corridor with a corridor each side of it.
pub const AISLE: f32 = COURSE * 8.0;

/// The yard the hall stands in: the piece of the terrace that spec 0302
/// filled, bounded by what was already round it.
pub fn yard(room: &crate::room::Room) -> Aabb {
    let reaches = room.reaches;
    let floor = crate::base::top(reaches);

    Aabb::new(
        vec3(
            crate::field::starts(reaches),
            floor,
            crate::garden::ground(reaches).max.z,
        ),
        vec3(
            crate::behind::floor(reaches).min.x,
            floor,
            crate::base::around(room).max.z,
        ),
    )
}

/// The hall's own outline, which is the yard less the way round it,
/// cut back to the courses that fit.
///
/// **Whole blocks both ways.** Jake, of the first build: *there are
/// still irregular shapes that make it seem like nobody measured them
/// or the layout plan when it was built.* The insets round this hall
/// are round numbers of metres because every one of them is a
/// clearance, and a clearance is a distance a body needs rather than a
/// length a mason lays. Taken straight they left the hall 11.15 by
/// 37.15, which is 35.2 courses by 117.3, so no wall of it was a whole
/// number of blocks long and nothing standing on one could be set out
/// from a corner.
///
/// So the clearances stay what they are, a least and not a figure, and
/// the outline is the courses that fit inside them. What will not make
/// a whole block goes where it is wanted anyway: half to each side of
/// the way round, and all of the north end's to the floor the stair
/// arrives on.
pub fn walls(room: &crate::room::Room) -> Aabb {
    let yard = yard(room);
    let (west, east) = (yard.min.x + ROUND, yard.max.x - ROUND);
    let south = yard.min.z + BEHIND_THE_GARDEN;
    let north = yard.max.z - SHORT;
    let (wide, long) = (in_courses(east - west), in_courses(north - south));
    let spare = (east - west - wide) * 0.5;

    Aabb::new(
        vec3(west + spare, yard.min.y, south),
        vec3(west + spare + wide, yard.min.y, south + long),
    )
}

/// A span cut down to the courses that fit in it, with an even number
/// of them between the two wall faces.
///
/// **Even, so the hall has a middle.** The posts stand either side of
/// the centre line rather than on it and the door is centred in its
/// gable, so an odd count puts both of them on the half course, which
/// is a block sawn down its length to make the setting-out come out.
fn in_courses(span: f32) -> f32 {
    let inside = ((span - WALL * 2.0) / COURSE).floor() as i32;

    (inside - inside.rem_euclid(2)) as f32 * COURSE + WALL * 2.0
}

/// A distance along a wall, taken to the nearest course line.
///
/// **The shares in [`left_of`] say the shape and the courses say the
/// stone.** A stretch 0.22 of the wall long ends partway through a
/// block, and then the crest laid along its top starts partway through
/// one as well, which is the fault read from the outside as nobody
/// having measured anything.
fn on_a_course(along: f32) -> f32 {
    (along / COURSE).round() * COURSE
}

/// What is left standing of each wall, as the stretches it is left in.
///
/// **A share of the wall's own length and not a measurement.** Where a
/// wall has fallen is not a fact about this building, it is a shape: a
/// long stretch down to the footing, a stretch that still stands, a gap
/// where it went altogether. Written as shares, the same ruin is the
/// same ruin at any size the yard turns out to be.
///
/// The one exception is the doorway, which is a hole a body goes
/// through. See [`DOORWAY`].
fn left_of(side: Vec3) -> &'static [(f32, f32, f32)] {
    match (side.x > 0.5, side.x < -0.5, side.z > 0.5) {
        // the west wall, which took the weather and is the lowest
        (false, true, _) => &[
            (0.00, 0.22, 2.4),
            (0.22, 0.33, 0.0),
            (0.33, 0.63, 1.5),
            (0.63, 1.00, 0.55),
        ],
        // the east wall, which still carries most of its height
        (true, false, _) => &[
            (0.00, 0.16, 0.55),
            (0.16, 0.50, 2.4),
            (0.50, 0.62, 1.1),
            (0.62, 1.00, 1.9),
        ],
        // the north gable, with the piece of its peak that is still up
        (_, _, true) => &[(0.00, 0.40, 1.2), (0.40, 0.66, 4.4), (0.66, 1.00, 0.8)],
        // and the south gable, which is the one with the door in it
        _ => &[(0.00, 1.00, 2.0)],
    }
}

/// Each stretch of wall that is still standing: the box it fills, and
/// which way its outer face looks.
pub fn runs(room: &crate::room::Room) -> Vec<(Aabb, Vec3)> {
    let walls = walls(room);
    let floor = walls.min.y;
    let mut out = Vec::new();

    for side in [Vec3::NEG_X, Vec3::X, Vec3::NEG_Z, Vec3::Z] {
        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (walls.min.x, walls.max.x)
        } else {
            (walls.min.z, walls.max.z)
        };

        for (start, end, high) in left_of(side).iter().copied() {
            if high <= 0.0 {
                continue;
            }

            // **On a course line.** `left_of` gives a shape in metres,
            // which is the right way to say how much of a wall is
            // left, and a wall is built in courses: left unsnapped,
            // every top in this ruin stopped halfway up a block, which
            // is Jake's *irregular shapes that make it seem like
            // nobody measured them*.
            let high = (high / COURSE).round() * COURSE;

            let (low, far) = (
                from + on_a_course((to - from) * start),
                from + on_a_course((to - from) * end),
            );

            for (low, far) in cut_for_the_door(side, low, far, walls) {
                let near = if along_x {
                    vec3(low, floor, in_from(side, walls))
                } else {
                    vec3(in_from(side, walls), floor, low)
                };
                let away = if along_x {
                    vec3(far, floor + high, out_from(side, walls))
                } else {
                    vec3(out_from(side, walls), floor + high, far)
                };

                out.push((Aabb::new(near.min(away), near.max(away)), side));
            }
        }
    }

    out
}

/// The inner face of a side, and the outer one.
fn in_from(side: Vec3, walls: Aabb) -> f32 {
    match (side.x > 0.5, side.x < -0.5, side.z > 0.5) {
        (true, _, _) => walls.max.x - WALL,
        (_, true, _) => walls.min.x + WALL,
        (_, _, true) => walls.max.z - WALL,
        _ => walls.min.z + WALL,
    }
}

fn out_from(side: Vec3, walls: Aabb) -> f32 {
    match (side.x > 0.5, side.x < -0.5, side.z > 0.5) {
        (true, _, _) => walls.max.x,
        (_, true, _) => walls.min.x,
        (_, _, true) => walls.max.z,
        _ => walls.min.z,
    }
}

/// A stretch of the south gable with the doorway taken out of it.
///
/// **Only that one wall**, because only that one has a door. The gaps in
/// the others are weather and are in [`left_of`] with the rest of their
/// shape.
fn cut_for_the_door(side: Vec3, from: f32, to: f32, walls: Aabb) -> Vec<(f32, f32)> {
    if side.z > -0.5 {
        return vec![(from, to)];
    }

    let middle = (walls.min.x + walls.max.x) * 0.5;
    let (west, east) = (middle - DOORWAY * 0.5, middle + DOORWAY * 0.5);

    vec![(from, west.min(to)), (east.max(from), to)]
        .into_iter()
        .filter(|(from, to)| to - from > 1e-3)
        .collect()
}

/// The stumps of the posts that carried the roof.
///
/// **Two rows, because one row is a fence.** A hall this wide is two
/// aisles and a nave, and what says so once the roof is off is where the
/// posts stood. Cut off at the height the rot stopped at, which is about
/// a knee.
///
/// **On the bays, and not at shares of the hall.** They stood at 0.18,
/// 0.38, 0.58 and 0.78 of its length, which is how you space four
/// things in a row and not how a hall is set out: a post carries the
/// end of a bay, so the spacing is [`BAY`] and the count is however
/// many bays the hall turns out to be long. Laid out from the centre
/// line at half a bay, so the row is symmetric about the middle of the
/// hall and every span between two of them is one bay.
///
/// The end bay is the long one. A post wants [`AISLE`]'s 1.05 of
/// clearance from the gable as much as from the side wall, so the row
/// stops while there is room for that rather than carrying on to a
/// stump standing against the end wall.
pub fn posts(room: &crate::room::Room) -> Vec<Aabb> {
    let walls = walls(room);
    let floor = walls.min.y;
    let middle = (walls.min.z + walls.max.z) * 0.5;
    let room_for_one = (walls.max.z - walls.min.z) * 0.5 - WALL - AISLE;
    let mut out = Vec::new();

    for side in [walls.min.x + WALL + AISLE, walls.max.x - WALL - AISLE] {
        let mut step = BAY * 0.5;

        while step <= room_for_one {
            for along in [middle - step, middle + step] {
                let at = vec3(side, floor, along);

                out.push(Aabb::new(
                    at - vec3(POST * 0.5, 0.0, POST * 0.5),
                    at + vec3(POST * 0.5, POST_UP, POST * 0.5),
                ));
            }

            step += BAY;
        }
    }

    out
}

/// How thick a post is and how much of it is left.
pub const POST: f32 = COURSE * 2.0;
pub const POST_UP: f32 = COURSE * 3.0;

/// The stone that came off the walls, lying where it fell: the block and
/// the angle it lies at.
///
/// **Off the walls it fell from**, so a wall that is still standing has
/// little under it and a wall that has gone has a heap. Each stretch
/// that is missing its height drops what it lost, which is the one
/// account of where this stone comes from.
pub fn fallen(room: &crate::room::Room) -> Vec<(Aabb, f32)> {
    let walls = walls(room);
    let floor = walls.min.y;
    let mut out = Vec::new();
    // what is already standing there: the walls, the posts, the crest,
    // and then every block as it lands
    let mut taken: Vec<Aabb> = runs(room)
        .into_iter()
        .map(|(box_, _)| box_)
        .chain(posts(room))
        .chain(crest(room))
        .collect();
    let mut roll = 0x9E37_79B9u32;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };

    for side in [Vec3::NEG_X, Vec3::X, Vec3::NEG_Z, Vec3::Z] {
        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (walls.min.x, walls.max.x)
        } else {
            (walls.min.z, walls.max.z)
        };

        for (start, end, high) in left_of(side).iter().copied() {
            // what this stretch lost, as the stone it is missing
            let lost = (STOOD - high).max(0.0) * (end - start) * (to - from);
            let many = (lost / STONE_EACH).round() as usize;

            for _ in 0..many.min(MOST_OF_IT) {
                for _ in 0..TRIES {
                    if throw(
                        &mut next, side, along_x, from, to, start, end, floor, walls, &mut taken,
                        &mut out,
                    ) {
                        break;
                    }
                }
            }
        }
    }

    out
}

/// How many places a block is offered before it is left out.
///
/// **Left out and not forced in.** A heap that is one block short is a
/// heap; a block put down where there is no room is the fault above.
const TRIES: usize = 12;

/// One block, thrown. True if it found somewhere to lie.
#[allow(clippy::too_many_arguments)]
fn throw(
    next: &mut impl FnMut() -> f32,
    side: Vec3,
    along_x: bool,
    from: f32,
    to: f32,
    start: f32,
    end: f32,
    floor: f32,
    walls: Aabb,
    taken: &mut Vec<Aabb>,
    out: &mut Vec<(Aabb, f32)>,
) -> bool {
    let along = from + (to - from) * (start + (end - start) * next());
    let long = COURSE * LONGS[(next() * LONGS.len() as f32) as usize % LONGS.len()];
    let broad = WALL * DEEPS[(next() * DEEPS.len() as f32) as usize % DEEPS.len()];
    // **Both ways off the wall, and further in than out.**
    // A wall drops its stone on each side, and on this one
    // the room is not the same on each: the way round the
    // outside is `ROUND` wide and the floor inside is nine
    // metres. A scatter written one width and thrown both
    // ways puts stone through the yard's own walls, which
    // is how the first build of this failed its own test.
    let (face, out_of) = if next() > 0.45 {
        (in_from(side, walls), -(0.3 + next() * SPILLS_IN))
    } else {
        (out_from(side, walls), WALL + next() * SPILLS_OUT)
    };
    let at = if along_x {
        vec3(along, floor, face + side.z * out_of)
    } else {
        vec3(face + side.x * out_of, floor, along)
    };
    let half = if along_x {
        vec3(long * 0.5, COURSE * 0.5, broad * 0.5)
    } else {
        vec3(broad * 0.5, COURSE * 0.5, long * 0.5)
    };

    let stone = Aabb::new(
        at - vec3(half.x, 0.0, half.z),
        at + vec3(half.x, COURSE, half.z),
    );
    let room_it_takes = swept(&stone);

    if !room_for(&room_it_takes, taken) {
        return false;
    }

    taken.push(room_it_takes);
    out.push((stone, (next() - 0.5) * 2.0 * LIES));

    true
}

/// How tall the hall stood before any of it came down, which is what the
/// stone on the ground is measured against.
const STOOD: f32 = COURSE * 11.0;

/// How many square metres of wall one block on the ground stands for.
const STONE_EACH: f32 = 3.0;

/// The most stone any one stretch drops, so a wall that has gone
/// altogether leaves a heap rather than a pavement.
const MOST_OF_IT: usize = 9;

/// How far from the foot of a wall its stone spills, outside and in.
///
/// **The outside one is what `ROUND` leaves.** A block is at most 1.4
/// long, so a centre 1.6 out from the outer face puts its far corner
/// 2.3 from the wall and the yard's own wall is 2.5 away. Inside there
/// is nine metres of floor and the only thing to keep off is the posts.
const SPILLS_OUT: f32 = 0.8;
const SPILLS_IN: f32 = 2.2;

/// How far round a fallen block may lie.
const LIES: f32 = std::f32::consts::FRAC_PI_2;

/// The loose blocks along the top of each stretch, which are what says
/// this wall is not finished but unfinished-by-weather.
///
/// **Because a flat crest is a wall and not a ruin.** The first build
/// drew each stretch as a box, and a box's top is a straight line a
/// hundred blocks long: what stood in the yard was a breeze block wall
/// at four heights. Nothing else about it had to change. A course of
/// loose stones along the top, a quarter of them missing and none of
/// them the same height, is the whole of the difference.
/// How much of a hair a stone is shrunk by before it is asked whether
/// it is inside something, so that resting on a wall is resting.
const HAIR: f32 = 0.004;

/// The room a loose block takes once it is turned, which is more than
/// its own box: spun about its middle, a block `long` by `broad`
/// sweeps a square of their sum. Asked of the box it is drawn in, two
/// blocks whose boxes merely touch still go through each other.
fn swept(box_: &Aabb) -> Aabb {
    let middle = (box_.min + box_.max) * 0.5;
    let half = (box_.max - box_.min) * 0.5;
    let wide = half.x + half.z;

    Aabb::new(
        vec3(middle.x - wide, box_.min.y, middle.z - wide),
        vec3(middle.x + wide, box_.max.y, middle.z + wide),
    )
}

/// Is there room for this piece, given what is down already?
///
/// **Jake, off a clip of the hall: *the blocks in the ruins seem to
/// overlap each other towards the end.*** Every piece here was placed
/// by a roll and nothing asked what was already there, so stone fell
/// through the wall it came off, two crests met at a corner and stood
/// in each other, and a heap was one block in three.
pub fn room_for(box_: &Aabb, taken: &[Aabb]) -> bool {
    let hair = vec3(HAIR, HAIR, HAIR);
    let shrunk = Aabb::new(box_.min + hair, box_.max - hair);

    !taken.iter().any(|one| one.intersects(&shrunk))
}

pub fn crest(room: &crate::room::Room) -> Vec<Aabb> {
    let mut out = Vec::new();
    let mut roll = 0x2545_F491u32;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };

    // the walls themselves first, since at a corner two runs stand in
    // the same stone and the shorter one's crest is inside the taller
    // one's wall
    let mut taken: Vec<Aabb> = runs(room).into_iter().map(|(box_, _)| box_).collect();

    for (run, side) in runs(room) {
        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (run.min.x, run.max.x)
        } else {
            (run.min.z, run.max.z)
        };
        let mut at = from;

        while at < to {
            let long = COURSE * LONGS[(next() * LONGS.len() as f32) as usize % LONGS.len()];

            // **The end of a run is a gap and not a short stone.** A
            // course is laid in whole blocks, so what will not fit is
            // the stone that is no longer there.
            if at + long > to {
                break;
            }

            // a quarter of them gone, which is what the gaps in a crest
            // are: the stone that rolled off rather than a stone laid
            // short
            if next() > GONE {
                let high = COURSE;
                let (near, far) = if along_x {
                    (
                        vec3(at, run.max.y, run.min.z),
                        vec3(at + long, run.max.y + high, run.max.z),
                    )
                } else {
                    (
                        vec3(run.min.x, run.max.y, at),
                        vec3(run.max.x, run.max.y + high, at + long),
                    )
                };

                let stone = Aabb::new(near, far);

                if room_for(&stone, &taken) {
                    taken.push(stone);
                    out.push(stone);
                }
            }

            at += long;
        }
    }

    out
}

/// How many of them are gone, as the roll that keeps one.
const GONE: f32 = 0.26;

/// The moss along the foot of what is left standing, inside and out.
///
/// **The garden's moss, not a second one.** `garden::moss` is the same
/// question asked of a plastered wall in a walled garden: how far up a
/// wall the damp comes and how far out over the ground it creeps. Those
/// are facts about moss rather than about that garden, so this reads
/// `MOSS_UP`, `MOSS_OUT` and the rest from there and draws the same
/// cut-out picture. What is its own here is where the walls are.
///
/// Jake asked for this in the same breath as the ground on 2026-12-18:
/// *grass, moss, vines on the walls, whatever would be accurate for the
/// setting.* Spec 0302 did the grass and named these as left.
pub fn moss(room: &crate::room::Room) -> Vec<(Vec3, glam::Vec2, glam::Quat)> {
    let floor = walls(room).min.y;
    let mut out = Vec::new();

    for (run, side) in runs(room) {
        let along_x = side.z.abs() > 0.5;
        let run_long = if along_x {
            run.max.x - run.min.x
        } else {
            run.max.z - run.min.z
        };
        let middle = run.center();

        for looks in [side, -side] {
            let face = if along_x {
                if looks.z > 0.0 {
                    run.max.z
                } else {
                    run.min.z
                }
            } else if looks.x > 0.0 {
                run.max.x
            } else {
                run.min.x
            };
            let on = |out_by: f32, up: f32| {
                if along_x {
                    vec3(middle.x, up, face + looks.z * out_by)
                } else {
                    vec3(face + looks.x * out_by, up, middle.z)
                }
            };

            // up the wall
            out.push((
                on(
                    crate::garden::MOSS_PROUD,
                    floor + crate::garden::MOSS_UP * 0.5,
                ),
                glam::vec2(run_long, crate::garden::MOSS_UP),
                crate::garden::moss_on(looks),
            ));

            // and out over the floor, thickest where the two meet
            out.push((
                on(
                    crate::garden::MOSS_OUT * 0.5,
                    floor + crate::garden::MOSS_LAID,
                ),
                glam::vec2(run_long, crate::garden::MOSS_OUT),
                glam::Quat::from_rotation_y(looks.x.atan2(looks.z)),
            ));
        }
    }

    out
}

/// How tall a stretch has to be before anything climbs it.
///
/// **Because a fall of leaves needs a wall to hang on.** Under about
/// this the stretch is a footing with a crest on it, and what grows on
/// a footing is the moss already at its foot.
pub const VINE_WANTS: f32 = 1.6;

/// How far a runner reaches at most, how much of a wall's length one
/// fall of them covers, how often a face that could carry one does,
/// and how many runners come over together.
///
/// **Narrower and thicker.** Jake, off a screenshot on 2026-12-18:
/// *vines or ivy could be more impressive.* Eight runners spread over
/// 3.4 metres stand 0.43 apart and a leaf is 0.125 across, so no leaf
/// could reach its neighbour and what hung on the wall was eight
/// separate strings of them with bare stone between. Ivy is read by
/// the mat, and a mat is leaves touching.
///
/// Fourteen over 2.3 is 0.16 apart, which is a leaf's own width: they
/// close up sideways, and the patch is a column of green rather than a
/// veil drawn across the whole face. The same argument as the crest's,
/// that what says a wall has stood a long time is one part of it gone
/// over and the stone beside it bare, now says the patch should be
/// smaller as well as thicker.
pub const VINE_DOWN: f32 = 3.0;
pub const VINE_ALONG: f32 = 2.3;
pub const VINE_HANGS: f32 = 0.55;
pub const VINE_RUNNERS: usize = 14;
pub const VINE_SEED: u32 = 0x5A17_3E09;
pub const MOSS_SEED: u32 = 0x2C0F_8811;

/// A piece of stem: its middle, how it is turned, and how long and
/// thick it is.
pub type Stem = (Vec3, glam::Quat, Vec3);

/// A leaf: where it sits, how it is turned, how far across it is, and
/// what it is wearing.
pub type Leaf = (Vec3, glam::Quat, f32, glam::Vec4);

/// How long a piece of stem is, how thick, how far off the wall it
/// runs, and how much its lean changes from one piece to the next.
const STEM_STEP: f32 = 0.26;
const STEM_THICK: f32 = 0.016;
const STEM_OUT: f32 = 0.028;
const STEM_WANDERS: f32 = 0.22;

/// How many leaves are on a piece of stem, how far across one is, how
/// long against how wide, how far out from the stem it sits, how far
/// off the wall, the roll over which it is one of the turned ones, and
/// what each is scaled by at this range.
///
/// **Four to a piece and further off the stem.** Three on a piece
/// 0.26 long left a leaf every 0.09 against a leaf 0.125 across, all
/// of them sitting within 0.06 of the stem's own line, so the stem ran
/// down the middle of them as a bare stick. A creeper does not show
/// its stem; what you see is the leaves and the stem is under them.
const LEAVES_ON_A_PIECE: usize = 4;
const LEAF_WIDE: f32 = 0.125;
pub const LEAF_LONG: f32 = 1.3;
const LEAF_ASIDE: f32 = 0.085;
const LEAF_PROUD: f32 = 0.014;
const LEAF_DEEP: f32 = 0.055;
const LEAF_TURNS: f32 = 0.95;
const CLOSE_UP: f32 = 0.21;
const IN_SHADE: f32 = 0.58;
pub const LEAF_TEXELS: u32 = 128;

/// The creeper on the stretches tall enough to carry it: a stem in
/// pieces and a leaf at a time, both of them things in the world.
///
/// **Geometry and not a picture.** The first build was a cut-out hung
/// on the wall like the moss, and Jake, standing against it: *the vines
/// need improving, they look cheap.* A picture of leaves is flat from
/// every angle, lit as one flat surface, and its leaves are all the
/// same leaf because they are literally the same pixels; up close that
/// is a sticker. A leaf that is a quad of its own has a size, an angle
/// and a colour of its own, stands off the stone far enough to cast
/// into its neighbours, and takes the light by how it is turned, which
/// is the whole of what the eye reads as foliage.
///
/// **A patch and not a coat.** Every face green is a hedge with a door
/// in it; what says a wall has been standing a long time is one side of
/// it gone over and the stone beside it bare. So a face takes a fall on
/// a roll, and the fall is `VINE_ALONG` across at most however long the
/// wall is.
pub fn climbed(room: &crate::room::Room) -> (Vec<Stem>, Vec<Leaf>) {
    let floor = walls(room).min.y;
    let mut roll = VINE_SEED;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut stems = Vec::new();
    let mut leaves = Vec::new();

    for (run, side) in runs(room) {
        let high = run.max.y - floor;

        if high < VINE_WANTS {
            continue;
        }

        let along_x = side.z.abs() > 0.5;
        let along = if along_x { Vec3::X } else { Vec3::Z };
        let (from, to) = if along_x {
            (run.min.x, run.max.x)
        } else {
            (run.min.z, run.max.z)
        };
        let long = VINE_ALONG.min(to - from);

        for looks in [side, -side] {
            if next() > VINE_HANGS {
                continue;
            }

            let at = from + (to - from - long) * next();
            let face = if along_x {
                if looks.z > 0.0 {
                    run.max.z
                } else {
                    run.min.z
                }
            } else if looks.x > 0.0 {
                run.max.x
            } else {
                run.min.x
            };
            // a point on this face, given how far along it, how high,
            // and how far out of the stone
            let on = |a: f32, up: f32, out: f32| {
                if along_x {
                    vec3(a, up, face + looks.z * out)
                } else {
                    vec3(face + looks.x * out, up, a)
                }
            };

            for _ in 0..VINE_RUNNERS {
                let mut a = at + long * next();
                let mut up = run.max.y - next() * 0.12;
                let mut lean = (next() - 0.5) * 0.5;
                let reaches = VINE_DOWN.min(high - crate::garden::MOSS_UP) * (0.4 + next() * 0.6);
                let mut gone = 0.0;

                while gone < reaches {
                    let step = STEM_STEP * (0.75 + next() * 0.5);
                    let edge = STEM_THICK + LEAF_ASIDE;

                    // **And it turns back at the end of its own
                    // wall.** A runner that wanders far enough is off
                    // the stretch it is on and hanging in the gap
                    // beside it, which is a plant growing on air.
                    if a + lean * step < from + edge || a + lean * step > to - edge {
                        lean = -lean;
                    }

                    // **It stops above the moss.** What is at the foot
                    // of these walls is the moss's, and a runner that
                    // goes on down leaves ivy growing out of it.
                    if up - step < floor + crate::garden::MOSS_UP {
                        break;
                    }
                    let head = on(a, up, STEM_OUT);
                    let tail = on(
                        (a + lean * step).clamp(from + edge, to - edge),
                        up - step,
                        STEM_OUT,
                    );
                    let way = tail - head;
                    let long_way = way.length();

                    stems.push((
                        (head + tail) * 0.5,
                        glam::Quat::from_rotation_arc(Vec3::Y, way / long_way),
                        vec3(STEM_THICK, long_way, STEM_THICK),
                    ));

                    for k in 0..LEAVES_ON_A_PIECE {
                        let t = (k as f32 + next()) / LEAVES_ON_A_PIECE as f32;
                        let out = LEAF_PROUD + next() * LEAF_DEEP;
                        let aside = (next() - 0.5) * 2.0 * LEAF_ASIDE;
                        let seat = head + way * t + along * aside + looks * out;
                        // smaller toward the tip, which is this year's
                        let wide = LEAF_WIDE
                            * (0.7 + next() * 0.6)
                            * (1.0 - (gone / reaches.max(0.01)) * 0.3);
                        // out of the wall and tilted, which is what
                        // gives one leaf a different light from the
                        // next
                        let faces = (looks
                            + along * (next() - 0.5) * 1.1
                            + Vec3::Y * ((next() - 0.5) * 0.9 - 0.2))
                            .normalize();
                        // and rolled about that so the tip hangs,
                        // mostly: a leaf is held by its stalk and the
                        // rest of it is weight
                        let arc = glam::Quat::from_rotation_arc(Vec3::Y, faces);
                        let now = arc * Vec3::Z;
                        let down =
                            (Vec3::NEG_Y - faces * Vec3::NEG_Y.dot(faces)).normalize_or_zero();
                        let roll =
                            now.cross(down).dot(faces).atan2(now.dot(down)) + (next() - 0.5) * 1.2;

                        leaves.push((
                            seat,
                            glam::Quat::from_axis_angle(faces, roll) * arc,
                            wide,
                            wearing(next(), next()),
                        ));
                    }

                    a = (a + lean * step).clamp(from + edge, to - edge);
                    up -= step;
                    gone += step;
                    lean += (next() - 0.5) * STEM_WANDERS;
                }
            }
        }
    }

    (stems, leaves)
}

/// What one leaf is wearing.
///
/// **The field's own crowns and not a green written here.** Every tree
/// round this ruin is painted out of `aim::LEAF_CROWN`, and a creeper
/// with a green of its own is the one plant in the frame that is in a
/// different season from the rest.
///
/// **Three of its greens and not all five.** That list is for a crown,
/// which is a mass of leaves read at fifty metres, so two of its
/// entries are the near-yellow of a whole tree catching the sun. One
/// leaf of that colour at arm's length is a leaf that has turned, and
/// a wall of them is a wall in autumn.
///
/// **And every one of them scaled.** The list is written for a crown
/// with the sky behind it, the greens bright and the turned ones past
/// one on the red channel, and the first build took them as they are:
/// mint green leaves with glowing orange among them at a metre and a
/// half, which is a plastic plant. A leaf on the shaded side of a wall
/// is darker than the same leaf at the top of a tree, so the greens go
/// at `IN_SHADE` and the turned ones at `CLOSE_UP`, which is a fifth.
/// A fifth and not a half because those two entries are 2.80 and 2.60
/// on the red channel: anything over about a quarter leaves the red
/// at or past one, which the frame cannot hold and which comes out as
/// a traffic light hanging on a wall rather than as a leaf going over.
/// What is wanted is the bronze an old leaf goes, and that is a dark
/// colour.
fn wearing(kind: f32, shade: f32) -> glam::Vec4 {
    const GREENS: [usize; 3] = [0, 2, 4];
    const TURNED: [usize; 2] = [6, 7];

    let shades = crate::garden::SHADES;
    let which = ((shade * shades as f32) as usize).min(shades - 1);

    let (worn, by) = if kind > LEAF_TURNS {
        (
            crate::aim::LEAF_CROWN[TURNED[(kind * 97.0) as usize % TURNED.len()]][which],
            CLOSE_UP,
        )
    } else {
        (
            crate::aim::LEAF_CROWN[GREENS[(kind * 61.0) as usize % GREENS.len()]][which],
            IN_SHADE,
        )
    };

    glam::vec4(worn.x * by, worn.y * by, worn.z * by, 1.0)
}

/// One leaf, as a picture with the shape cut out of it.
///
/// **Grey and not green**, since every leaf wears a colour of its own
/// from the list above. What the picture carries is the shape, the
/// veins and the way a leaf is darker at its rim.
///
/// **A heart and not a circle.** The first build drew each leaf as an
/// ellipse, which at arm's length is a row of green buttons on a
/// string. The one thing that says ivy before anything else does is the
/// outline: two lobes at the stalk and a point at the tip.
pub fn leaf(wide: u32) -> blitzkit::texture::TextureData {
    let mut pixels = Vec::with_capacity((wide * wide * 4) as usize);

    for j in 0..wide {
        // the stalk end is the top of the picture, since a leaf is
        // drawn with its length down the quad and the quad is turned so
        // its length hangs
        let y = 1.0 - (j as f32 + 0.5) / wide as f32 * 2.0;

        for i in 0..wide {
            let x = (i as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
            let (hx, hy) = (x * 1.26, y * 1.12 + 0.13);
            let in_it = (hx * hx + hy * hy - 1.0).powi(3) - hx * hx * hy * hy * hy;

            if in_it > 0.0 {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            // the veins, which run from the stalk to the tip and the
            // lobes, and the rim, which is darker on every leaf there
            // has ever been
            let stalk = glam::vec2(x, y - 0.80);
            let turn = stalk.x.atan2(-stalk.y);
            let near = VEINS
                .iter()
                .fold(9.0f32, |least, way| least.min((turn - way).abs()));
            let on_a_vein = near * stalk.length() < 0.055 && stalk.length() < 1.5;
            let inside = ((-in_it) / 0.30).min(1.0).sqrt();
            let value = 0.62 + inside * 0.30 + if on_a_vein { 0.10 } else { 0.0 };
            let lit = (value * 255.0).min(255.0) as u8;

            pixels.extend_from_slice(&[lit, lit, lit, 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, wide, pixels)
}

/// Which ways the veins leave the stalk, in radians off straight down.
const VEINS: [f32; 5] = [-1.15, -0.58, 0.0, 0.58, 1.15];

/// What you cannot walk through.
pub fn solid(room: &crate::room::Room) -> Vec<Aabb> {
    runs(room)
        .into_iter()
        .map(|(box_, _)| box_)
        .chain(posts(room))
        .chain(crest(room))
        .chain(fallen(room).into_iter().map(|(box_, _)| box_))
        .collect()
}

/// The whole of it as one mesh, laid in the world's own metres.
pub fn mesh(room: &crate::room::Room) -> MeshData {
    let mut out = MeshData::default();

    for (box_, _) in runs(room) {
        boxed(&mut out, box_, 0.0);
    }

    // the loose stone is weathered and the standing wall is not: a
    // wall carries `carpet::stonework`, which has its own joints and
    // wear in it, and a face of it is one flat surface a body walks
    // past. A stone on the ground is looked at from a metre.
    for (n, stone) in crest(room).into_iter().enumerate() {
        chipped(&mut out, stone, 0.0, CREST_SEED ^ n as u32);
    }

    for post in posts(room) {
        boxed(&mut out, post, 0.0);
    }

    for (n, (box_, turn)) in fallen(room).into_iter().enumerate() {
        chipped(&mut out, box_, turn, FELL_SEED ^ n as u32);
    }

    for (n, (box_, turn)) in chips(room).into_iter().enumerate() {
        chipped(&mut out, box_, turn, CHIP_SEED ^ n as u32);
    }

    out
}

/// One box, as six faces with the stone laid on them at its own size.
///
/// **Not a scaled cube.** A cube's texture runs nought to one on every
/// face however big the face is, so a twelve metre wall drawn from one
/// would carry six courses of masonry stretched the length of it. This
/// building has made that mistake in four rooms. Every face here counts
/// its own tiles.
/// A stone that has stood out in the weather: the same six faces, but
/// every corner pulled in by its own amount, so no two of them are
/// parallel and the light catches each face differently.
///
/// **Jake: *there isn't any crumbling, blocks like this aged by
/// centuries get weathered and fall apart a bit.*** A box is eight
/// right angles, which is what a stone looks like the day it is cut.
///
/// The pull is a share of the stone's own size rather than a length, so
/// a chip the size of a fist is chipped like one instead of being
/// rounded away altogether, and the normals are worked out from the
/// corners as they end up rather than from the face the stone would
/// have had.
fn chipped(out: &mut MeshData, box_: Aabb, turn: f32, seed: u32) {
    let middle = box_.center();
    let half = box_.size() * 0.5;
    let spin = glam::Quat::from_rotation_y(turn);
    let mut roll = seed | 1;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut pulled = [[0.0f32; 3]; 8];

    for corner in pulled.iter_mut() {
        for axis in corner.iter_mut() {
            // **Squared, so most corners are barely touched and one
            // or two are knocked right off.** An even roll takes the
            // same bite out of all eight, which reads as a stone that
            // was carved that way rather than one that has lost
            // pieces.
            let roll = next();

            *axis = roll * roll * CHIPPED;
        }
    }

    let at = |sign: Vec3| {
        let n = (sign.x > 0.0) as usize
            | ((sign.y > 0.0) as usize) << 1
            | ((sign.z > 0.0) as usize) << 2;
        let pull = pulled[n];

        middle
            + spin
                * vec3(
                    sign.x * half.x * (1.0 - pull[0]),
                    sign.y * half.y * (1.0 - pull[1]),
                    sign.z * half.z * (1.0 - pull[2]),
                )
    };

    for (way, up) in [
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::NEG_Y, Vec3::Z),
    ] {
        let across = up.cross(way);
        let wide = (half * across.abs()).length();
        let high = (half * up.abs()).length();
        let corners: Vec<Vec3> = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(x, y)| at(way + across * *x + up * *y))
            .collect();
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize_or_zero()
            .to_array();
        let first = out.vertices.len() as u32;

        for (n, (x, y)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .enumerate()
        {
            out.vertices.push(blitzkit::mesh::Vertex::new(
                corners[n].to_array(),
                normal,
                [(x + 1.0) * wide / TILE, (y + 1.0) * high / TILE],
            ));
        }

        out.indices
            .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }
}

/// The chips off the loose stone: what fell apart where it landed.
///
/// **Round the stone it came off and not scattered over the yard.** A
/// chip is a piece of the block beside it, so it lies against it; a
/// scatter of gravel over the whole floor is a gravel floor.
pub fn chips(room: &crate::room::Room) -> Vec<(Aabb, f32)> {
    let mut out = Vec::new();
    let mut roll = 0xB5C0_1A3Du32;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };
    let chip = |out: &mut Vec<(Aabb, f32)>, at: Vec3, wide: f32, next: &mut dyn FnMut() -> f32| {
        out.push((
            Aabb::new(
                at - vec3(wide * 0.5, 0.0, wide * 0.5),
                at + vec3(wide * 0.5, wide * (0.4 + next() * 0.7), wide * 0.5),
            ),
            (next() - 0.5) * 2.0 * LIES,
        ));
    };

    for (stone, _) in fallen(room) {
        // the heap is on one side of the block rather than round it,
        // since what knocked the corner off threw it one way
        let heaped = next() * std::f32::consts::TAU;
        let out_by = stone.size().x.max(stone.size().z) * 0.5;

        for n in 0..CHIPS_EACH {
            let wide = COURSE * CHIP * (0.4 + next() * 0.9);
            let way = heaped + (next() - 0.5) * 1.5;
            // **And some of them on the block itself.** A chip off the
            // course above lands on the course below as often as it
            // lands on the floor, and a stone with rubble sitting on
            // it is the thing that says the wall came apart rather
            // than being taken down.
            let on_it = n % 3 == 0;
            let gone = if on_it {
                next() * out_by * 0.7
            } else {
                out_by + wide + next() * COURSE * 1.6
            };
            let at = vec3(
                stone.center().x + way.cos() * gone,
                if on_it { stone.max.y } else { stone.min.y },
                stone.center().z + way.sin() * gone,
            );

            chip(&mut out, at, wide, &mut next);
        }
    }

    // **And on the head of the wall itself.** Jake asked for them on
    // the lower blocks as well as on the ground, and that is where
    // they would be: a course coming apart drops its pieces onto the
    // course under it before anything reaches the floor.
    for stone in crest(room) {
        for _ in 0..CHIPS_ON_A_CREST {
            if next() > SHEDS {
                continue;
            }

            let wide = COURSE * CHIP * (0.4 + next() * 0.8);
            let half = stone.size() * 0.5 - vec3(wide, 0.0, wide);
            let at = vec3(
                stone.center().x + (next() - 0.5) * 2.0 * half.x.max(0.0),
                stone.max.y,
                stone.center().z + (next() - 0.5) * 2.0 * half.z.max(0.0),
            );

            chip(&mut out, at, wide, &mut next);
        }
    }

    // and the line of them along the foot of what is still standing,
    // which is the wall shedding where it stands
    for (run, side) in runs(room) {
        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (run.min.x, run.max.x)
        } else {
            (run.min.z, run.max.z)
        };
        let many = ((to - from) * CHIPS_A_METRE).round() as usize;

        for _ in 0..many {
            let along = from + (to - from) * next();
            let wide = COURSE * CHIP * (0.4 + next() * 0.9);
            let looks = if next() > 0.5 { side } else { -side };
            let face = if along_x {
                if looks.z > 0.0 {
                    run.max.z
                } else {
                    run.min.z
                }
            } else if looks.x > 0.0 {
                run.max.x
            } else {
                run.min.x
            };
            let out_by = wide * 0.6 + next() * COURSE;
            let at = if along_x {
                vec3(along, run.min.y, face + looks.z * out_by)
            } else {
                vec3(face + looks.x * out_by, run.min.y, along)
            };

            chip(&mut out, at, wide, &mut next);
        }
    }

    out
}

fn boxed(out: &mut MeshData, box_: Aabb, turn: f32) {
    let middle = box_.center();
    let half = box_.size() * 0.5;
    let spin = glam::Quat::from_rotation_y(turn);

    for (way, up) in [
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::NEG_Y, Vec3::Z),
    ] {
        let across = up.cross(way);
        let deep = (half * way.abs()).length();
        let wide = (half * across.abs()).length();
        let high = (half * up.abs()).length();
        let face = middle + spin * (way * deep);
        let (u, v) = (spin * across, spin * up);
        let normal = (spin * way).to_array();
        let first = out.vertices.len() as u32;

        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            out.vertices.push(blitzkit::mesh::Vertex::new(
                (face + u * (wide * x) + v * (high * y)).to_array(),
                normal,
                [(x + 1.0) * wide / TILE, (y + 1.0) * high / TILE],
            ));
        }

        out.indices
            .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn building() -> crate::room::Room {
        crate::room::Room::of(crate::games())
    }

    /// **All of it is on the terrace.** The yard is read off four things
    /// that can each move, and a hall that ends up over the rim stands
    /// on air.
    #[test]
    fn nothing_of_it_hangs_off_the_floor() {
        let room = building();
        let floor = crate::base::top(room.reaches);
        let mut laid = Vec::new();

        for piece in crate::base::shelf(&room) {
            laid.push(piece);
        }

        let standing = runs(&room);

        for box_ in solid(&room) {
            // **On the floor or on something that is**, which is the
            // whole of what keeps a stone off the air. The crest sits
            // on the wall it came off, and everything else is on the
            // terrace.
            let held = (box_.min.y - floor).abs() < 1e-3
                || standing.iter().any(|(run, _)| {
                    (box_.min.y - run.max.y).abs() < 1e-3
                        && run.min.x <= box_.center().x
                        && run.max.x >= box_.center().x
                        && run.min.z <= box_.center().z
                        && run.max.z >= box_.center().z
                });

            assert!(
                held,
                "a piece of the ruin starts at {:.2} with nothing under \
                 it, and the floor is {:.2}",
                box_.min.y, floor
            );

            let on = laid.iter().any(|piece| {
                piece.min.x <= box_.min.x + 1e-3
                    && piece.max.x >= box_.max.x - 1e-3
                    && piece.min.z <= box_.min.z + 1e-3
                    && piece.max.z >= box_.max.z - 1e-3
            });

            assert!(
                on,
                "a piece of the ruin at x {:.1}..{:.1} z {:.1}..{:.1} is \
                 over no floor the rock lays",
                box_.min.x, box_.max.x, box_.min.z, box_.max.z
            );
        }
    }

    /// **And none of it is in the building.** The yard's own walls are
    /// the garden's and the far room's, and a ruin growing into either
    /// of them is two surfaces in one plane at best.
    #[test]
    fn it_keeps_off_the_building() {
        let room = building();

        for box_ in solid(&room) {
            for one in room.solid() {
                assert!(
                    !box_.intersects(&one),
                    "the ruin at x {:.1}..{:.1} z {:.1}..{:.1} runs into \
                     the building at x {:.1}..{:.1} z {:.1}..{:.1}",
                    box_.min.x,
                    box_.max.x,
                    box_.min.z,
                    box_.max.z,
                    one.min.x,
                    one.max.x,
                    one.min.z,
                    one.max.z
                );
            }
        }
    }

    /// **You can get inside it.** A ruin with four walls and no way in
    /// is a shed. The door is in the south gable and the west wall has a
    /// stretch that has gone altogether, and both are checked here
    /// because one way in is a way in until somebody closes it.
    #[test]
    fn there_are_two_ways_into_it() {
        let room = building();
        let walls = walls(&room);
        let floor = walls.min.y;
        let middle = vec3(
            (walls.min.x + walls.max.x) * 0.5,
            floor,
            (walls.min.z + walls.max.z) * 0.5,
        );
        let solid = solid(&room);
        let clear = |at: Vec3| {
            !solid.iter().any(|box_| {
                box_.min.x <= at.x && box_.max.x >= at.x && box_.min.z <= at.z && box_.max.z >= at.z
            })
        };
        let door = vec3(middle.x, floor, walls.min.z + WALL * 0.5);

        assert!(
            clear(door),
            "the doorway at {:.1} {:.1} is walled up",
            door.x,
            door.z
        );

        let gap = left_of(Vec3::NEG_X)
            .iter()
            .find(|(_, _, high)| *high <= 0.0)
            .map(|(start, end, _)| walls.min.z + (walls.max.z - walls.min.z) * (start + end) * 0.5)
            .expect("the west wall has no gap in it");

        assert!(
            clear(vec3(walls.min.x + WALL * 0.5, floor, gap)),
            "the gap in the west wall at {:.1} is not a gap",
            gap
        );
    }

    /// **Nothing green hangs in the air.** Both of these are quads
    /// placed off the walls, and a quad placed off a wall that is not
    /// there is a sheet of moss standing in a doorway.
    #[test]
    fn what_grows_on_it_grows_on_stone() {
        let room = building();
        let standing = runs(&room);
        let floor = walls(&room).min.y;
        let on_a_wall = |at: Vec3, reach: f32| {
            standing.iter().any(|(run, _)| {
                at.x >= run.min.x - reach
                    && at.x <= run.max.x + reach
                    && at.z >= run.min.z - reach
                    && at.z <= run.max.z + reach
                    && at.y <= run.max.y + 1e-3
            })
        };

        // **Its height and not its second side.** Half of these lie
        // flat on the floor, where a quad's second measure is how far
        // out from the wall it reaches rather than how far up, which is
        // why what is asked of them is where they sit.
        for (at, _, _) in moss(&room) {
            assert!(
                on_a_wall(at, crate::garden::MOSS_OUT),
                "moss at {:.1} {:.1} {:.1} is on nothing",
                at.x,
                at.y,
                at.z
            );
            assert!(
                at.y >= floor - 1e-3 && at.y <= floor + crate::garden::MOSS_UP,
                "moss at {:.1} {:.1} sits at {:.2}, and the floor is \
                 {:.2}",
                at.x,
                at.z,
                at.y,
                floor
            );
        }

        let (stems, leaves) = climbed(&room);

        for (at, _, _) in stems {
            assert!(
                on_a_wall(at, STEM_OUT * 2.0),
                "a stem at {:.1} {:.1} {:.1} runs down nothing",
                at.x,
                at.y,
                at.z
            );
        }

        for (at, _, wide, _) in leaves {
            assert!(
                on_a_wall(at, STEM_OUT + LEAF_PROUD + LEAF_DEEP + LEAF_ASIDE + wide),
                "a leaf at {:.1} {:.1} {:.1} hangs off nothing",
                at.x,
                at.y,
                at.z
            );
            assert!(
                at.y >= floor + crate::garden::MOSS_UP * 0.5,
                "a leaf is at {:.2}, which is down in the moss at {:.2}",
                at.y,
                floor + crate::garden::MOSS_UP
            );
        }
    }

    /// **Every stone came off this wall.** Jake: *the blocks don't
    /// seem planned, so while most are normal sized some are really
    /// thin.* A size rolled on each of three axes gives slabs and
    /// dice; a wall falls into the courses it was laid in.
    ///
    /// The chips are not asked, being what fell off a block rather
    /// than a block.
    #[test]
    fn every_stone_came_off_this_wall() {
        let room = building();
        let loose: Vec<Aabb> = crest(&room)
            .into_iter()
            .chain(fallen(&room).into_iter().map(|(box_, _)| box_))
            .collect();
        // a whole number of courses, or the wall's thickness, which is
        // what a stone laid through the wall is as wide as
        let courses = |v: f32| {
            v >= COURSE * 0.99 && (v / COURSE).fract().min(1.0 - (v / COURSE).fract()) < 1e-2
        };
        let thick = |v: f32| (v - WALL).abs() < 1e-3 || (v - WALL * 0.5).abs() < 1e-3;

        assert!(!loose.is_empty(), "there is no loose stone at all");

        for stone in loose {
            let size = stone.size();

            assert!(
                (size.y - COURSE).abs() < 1e-3,
                "a stone at {:.1} {:.1} stands {:.2} and a course is \
                 {:.2}",
                stone.min.x,
                stone.min.z,
                size.y,
                COURSE
            );
            assert!(
                (courses(size.x) && (courses(size.z) || thick(size.z)))
                    || (courses(size.z) && (courses(size.x) || thick(size.x))),
                "a stone at {:.1} {:.1} is {:.2} by {:.2} in plan, and \
                 a course is {:.2} in a wall {:.2} thick",
                stone.min.x,
                stone.min.z,
                size.x,
                size.z,
                COURSE,
                WALL
            );
        }
    }

    /// **Nothing of it is inside anything else.** Jake, off a clip:
    /// *the blocks in the ruins seem to overlap each other towards the
    /// end.* Every stone was placed by a roll with nothing asked about
    /// what was already there.
    ///
    /// Asked of the loose stone only. Two walls do stand in each other
    /// at a corner, which is what a corner is, and the faces that meet
    /// there are inside the stone and not on show.
    #[test]
    fn no_stone_of_it_stands_in_another() {
        let room = building();
        let walls: Vec<Aabb> = runs(&room)
            .into_iter()
            .map(|(box_, _)| box_)
            .chain(posts(&room))
            .collect();
        let loose: Vec<Aabb> = crest(&room)
            .into_iter()
            .chain(fallen(&room).into_iter().map(|(box_, _)| swept(&box_)))
            .collect();

        for (n, one) in loose.iter().enumerate() {
            for wall in &walls {
                assert!(
                    room_for(one, std::slice::from_ref(wall)),
                    "a loose stone at {:.1} {:.1} {:.1} is in a wall \
                     that runs x {:.1}..{:.1} z {:.1}..{:.1}",
                    one.min.x,
                    one.min.y,
                    one.min.z,
                    wall.min.x,
                    wall.max.x,
                    wall.min.z,
                    wall.max.z
                );
            }

            assert!(
                room_for(one, &loose[n + 1..]),
                "two loose stones stand in each other at {:.1} {:.1} \
                 {:.1}",
                one.min.x,
                one.min.y,
                one.min.z
            );
        }
    }

    /// **Some of it and not all of it.** A fall on every face is a
    /// hedge with a door in it, and none at all is a wall nobody has
    /// walked past in a thousand years either.
    ///
    /// Counted by the faces that carry a leaf rather than by the
    /// leaves, since one runner more on a wall that is already green
    /// says nothing about how much of the ruin is.
    #[test]
    fn the_creeper_is_a_patch_and_not_a_coat() {
        let room = building();
        let (_, leaves) = climbed(&room);
        let floor = walls(&room).min.y;
        let could = runs(&room)
            .into_iter()
            .filter(|(run, _)| run.max.y - floor >= VINE_WANTS)
            .count()
            * 2;
        let faces = runs(&room)
            .into_iter()
            .filter(|(run, _)| {
                leaves.iter().any(|(at, _, _, _)| {
                    at.x >= run.min.x - 1.0
                        && at.x <= run.max.x + 1.0
                        && at.z >= run.min.z - 1.0
                        && at.z <= run.max.z + 1.0
                })
            })
            .count();

        assert!(
            faces > 0 && faces < could,
            "{} of the {} faces tall enough to be climbed are, and a \
             patch is neither none of them nor all",
            faces,
            could
        );
    }

    /// **The stone on the ground is stone off the walls.** Written the
    /// other way round, as a scatter, it is confetti: the heap ends up
    /// where nothing fell and the wall that lost twelve courses has a
    /// clean foot.
    #[test]
    fn the_wall_that_lost_the_most_dropped_the_most() {
        let room = building();
        let walls = walls(&room);
        let long = walls.max.z - walls.min.z;
        let stone = fallen(&room);
        let over = |start: f32, end: f32| {
            let (from, to) = (walls.min.z + long * start, walls.min.z + long * end);

            stone
                .iter()
                .filter(|(box_, _)| {
                    box_.center().x < (walls.min.x + walls.max.x) * 0.5
                        && box_.center().z >= from
                        && box_.center().z <= to
                })
                .count() as f32
                / (to - from)
        };
        let [gone, standing] = [(0.22f32, 0.33f32), (0.00, 0.22)].map(|(start, end)| {
            let _ = left_of(Vec3::NEG_X);

            over(start, end)
        });

        assert!(
            gone > standing * 1.5,
            "the west wall's gap dropped {:.2} blocks a metre and the \
             stretch still standing beside it dropped {:.2}",
            gone,
            standing
        );
    }

    /// **Every face of it in plan stands on a course line.** Jake, of
    /// the build before this one: *there are still irregular shapes
    /// that make it seem like nobody measured them or the layout plan
    /// when it was built.* The stones themselves were already sized in
    /// courses by then; what was not was the hall they are laid in,
    /// whose outline came straight off clearances in round metres. A
    /// wall 35.2 courses long cannot be built out of whole blocks, and
    /// everything set out from its corners inherits the remainder.
    ///
    /// So this asks the question of the plan rather than of the stone:
    /// measured from the hall's south-west corner, no face of a wall,
    /// a post or a stone on a wall head falls between two courses.
    #[test]
    fn it_is_set_out_in_courses() {
        let room = building();
        let walls = walls(&room);
        let mut pieces: Vec<(&str, Aabb)> = Vec::new();

        for (run, _) in runs(&room) {
            pieces.push(("a wall", run));
        }

        for post in posts(&room) {
            pieces.push(("a post", post));
        }

        for stone in crest(&room) {
            pieces.push(("a stone on a wall head", stone));
        }

        for (what, box_) in pieces {
            for (way, at) in [
                ("west", box_.min.x - walls.min.x),
                ("east", box_.max.x - walls.min.x),
                ("south", box_.min.z - walls.min.z),
                ("north", box_.max.z - walls.min.z),
            ] {
                let courses = at / COURSE;
                let off = (courses - courses.round()).abs() * COURSE;

                assert!(
                    off < 1e-3,
                    "the {} face of {} stands {:.4} off the course line, \
                     which is {:.2} of a block, and it is {:.3} courses \
                     from the corner",
                    way,
                    what,
                    off,
                    off / COURSE,
                    courses
                );
            }
        }
    }

    /// **Each row of posts is a row of bays.** They used to stand at
    /// 0.18, 0.38, 0.58 and 0.78 of the hall's length, which spaces
    /// four things evenly and says nothing about the building: the
    /// gaps were 0.2 of whatever the hall turned out to be, so the
    /// roof they carried had no bay in it and the end bays were half
    /// the size of the middle ones.
    ///
    /// Now the gap is [`BAY`] and the count is what fits, so this asks
    /// for exactly that, and for the row to be centred: a hall read
    /// from one gable and from the other is the same hall.
    #[test]
    fn the_posts_stand_on_the_bays() {
        let room = building();
        let walls = walls(&room);
        let middle = (walls.min.z + walls.max.z) * 0.5;

        for side in [walls.min.x + WALL + AISLE, walls.max.x - WALL - AISLE] {
            let mut row: Vec<f32> = posts(&room)
                .into_iter()
                .filter(|post| (post.center().x - side).abs() < 1e-3)
                .map(|post| post.center().z)
                .collect();

            row.sort_by(|a, b| a.partial_cmp(b).unwrap());

            assert!(
                row.len() >= 4,
                "a hall {:.1} long has {} posts down one side of it",
                walls.max.z - walls.min.z,
                row.len()
            );

            for pair in row.windows(2) {
                assert!(
                    (pair[1] - pair[0] - BAY).abs() < 1e-3,
                    "two posts in a row stand {:.3} apart and a bay is {:.3}",
                    pair[1] - pair[0],
                    BAY
                );
            }

            let ends = (row[0] + row[row.len() - 1]) * 0.5;

            assert!(
                (ends - middle).abs() < 1e-3,
                "a row of posts is centred on {:.3} and the hall on {:.3}",
                ends,
                middle
            );
        }
    }
}
