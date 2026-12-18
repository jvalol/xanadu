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
pub const WALL: f32 = 0.8;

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
/// **Its own number and not a share of the wall.** A doorway is as wide
/// as the body going through it, which is 0.9, and this building's own
/// doors are 0.95. Half as much again, because the leaf is long gone and
/// what is left is the hole it hung in.
pub const DOORWAY: f32 = 1.5;

/// How tall a loose block is, lying on its side.
///
/// **Under `walk::STEP`**, which is 0.42, so every stone on this floor
/// is one you walk over rather than one that stops you. A ruin you have
/// to pick your way through on a route the planner lays is a ruin that
/// makes the place worse.
pub const BLOCK: f32 = 0.38;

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

/// The hall's own outline, which is the yard less the way round it.
pub fn walls(room: &crate::room::Room) -> Aabb {
    let yard = yard(room);

    Aabb::new(
        vec3(
            yard.min.x + ROUND,
            yard.min.y,
            yard.min.z + BEHIND_THE_GARDEN,
        ),
        vec3(yard.max.x - ROUND, yard.min.y, yard.max.z - SHORT),
    )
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

            let (low, far) = (from + (to - from) * start, from + (to - from) * end);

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
pub fn posts(room: &crate::room::Room) -> Vec<Aabb> {
    let walls = walls(room);
    let floor = walls.min.y;
    let wide = walls.max.x - walls.min.x;
    let long = walls.max.z - walls.min.z;
    let mut out = Vec::new();

    for side in [0.26f32, 0.74] {
        for along in [0.18f32, 0.38, 0.58, 0.78] {
            let at = vec3(walls.min.x + wide * side, floor, walls.min.z + long * along);

            out.push(Aabb::new(
                at - vec3(POST * 0.5, 0.0, POST * 0.5),
                at + vec3(POST * 0.5, POST_UP, POST * 0.5),
            ));
        }
    }

    out
}

/// How thick a post is and how much of it is left.
pub const POST: f32 = 0.58;
pub const POST_UP: f32 = 0.95;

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
                let along = from + (to - from) * (start + (end - start) * next());
                let (long, broad) = (0.7 + next() * 0.7, 0.4 + next() * 0.3);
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
                    vec3(long * 0.5, BLOCK * 0.5, broad * 0.5)
                } else {
                    vec3(broad * 0.5, BLOCK * 0.5, long * 0.5)
                };

                out.push((
                    Aabb::new(
                        at - vec3(half.x, 0.0, half.z),
                        at + vec3(half.x, BLOCK, half.z),
                    ),
                    (next() - 0.5) * 2.0 * LIES,
                ));
            }
        }
    }

    out
}

/// How tall the hall stood before any of it came down, which is what the
/// stone on the ground is measured against.
const STOOD: f32 = 3.6;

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
pub fn crest(room: &crate::room::Room) -> Vec<Aabb> {
    let mut out = Vec::new();
    let mut roll = 0x2545_F491u32;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };

    for (run, side) in runs(room) {
        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (run.min.x, run.max.x)
        } else {
            (run.min.z, run.max.z)
        };
        let mut at = from;

        while at < to {
            let long = (LOOSE + next() * LOOSE).min(to - at);

            // a quarter of them gone, which is what the gaps in a crest
            // are: the stone that rolled off rather than a stone laid
            // short
            if next() > GONE && long > LOOSE * 0.5 {
                let high = CREST * (0.45 + next() * 0.55);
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

                out.push(Aabb::new(near, far));
            }

            at += long;
        }
    }

    out
}

/// How long a loose stone on a crest is, and how tall the tallest of
/// them stands over the wall it sits on.
const LOOSE: f32 = 0.55;
const CREST: f32 = 0.42;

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
                crate::room::laid_on(looks),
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
/// **Because a curtain of leaves needs a wall to hang on.** Under about
/// this the stretch is a footing with a crest on it, and what grows on
/// a footing is the moss already at its foot.
pub const VINE_WANTS: f32 = 1.6;

/// How far a curtain of creeper hangs, how much of a wall's length one
/// covers at most, how far it stands off the stone, and how fine its
/// picture is.
pub const VINE_DOWN: f32 = 2.1;
pub const VINE_ALONG: f32 = 3.4;
pub const VINE_PROUD: f32 = 0.012;
pub const VINE_PER_UNIT: f32 = 140.0;
pub const VINE_SEED: u32 = 0x5A17_3E09;
pub const MOSS_SEED: u32 = 0x2C0F_8811;

/// The creeper hanging off the stretches tall enough to carry it.
///
/// **A patch and not a coat.** Every face green is a hedge with a door
/// in it; what says a wall has been standing a long time is one side of
/// it gone over and the stone beside it bare. So a stretch takes a
/// curtain on a roll, and the curtain is `VINE_ALONG` at most however
/// long the wall is.
///
/// Hung from the crest down, because that is where it came over from.
pub fn vines(room: &crate::room::Room) -> Vec<(Vec3, glam::Vec2, glam::Quat)> {
    let floor = walls(room).min.y;
    let mut out = Vec::new();
    let mut roll = VINE_SEED;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;

        (roll >> 8) as f32 / (1u32 << 24) as f32
    };

    for (run, side) in runs(room) {
        let high = run.max.y - floor;

        if high < VINE_WANTS {
            continue;
        }

        let along_x = side.z.abs() > 0.5;
        let (from, to) = if along_x {
            (run.min.x, run.max.x)
        } else {
            (run.min.z, run.max.z)
        };
        let long = VINE_ALONG.min(to - from);
        let down = VINE_DOWN.min(high - crate::garden::MOSS_UP);

        for looks in [side, -side] {
            if next() > HANGS {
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
            let middle = if along_x {
                vec3(
                    at + long * 0.5,
                    run.max.y - down * 0.5,
                    face + looks.z * VINE_PROUD,
                )
            } else {
                vec3(
                    face + looks.x * VINE_PROUD,
                    run.max.y - down * 0.5,
                    at + long * 0.5,
                )
            };

            out.push((middle, glam::vec2(long, down), crate::room::laid_on(looks)));
        }
    }

    out
}

/// How often a face that could carry a curtain does.
const HANGS: f32 = 0.55;

/// Creeper, as a picture of runners hanging from its top edge.
///
/// **Leaves and not a stalk.** The first build widened the strand as it
/// went instead of drawing leaves on it, which over a wall is a row of
/// fat green caterpillars: what tells you a thing is a climber is the
/// leaves standing off the stem in two ranks, and the stone showing
/// between them.
///
/// **Worked in metres and not in the picture's own units.** A curtain
/// is wider than it is tall, so a leaf drawn round in `u` and `v` comes
/// out an oval lying on its side, and worse, a different oval on every
/// curtain that is cut from this picture at a different size.
pub fn creeper(seed: u32, size: glam::Vec2) -> blitzkit::texture::TextureData {
    let across = ((size.x * VINE_PER_UNIT).round() as u32).clamp(8, 2048);
    let up = ((size.y * VINE_PER_UNIT).round() as u32).clamp(8, 1024);
    let hash = move |x: i32, y: i32| {
        let mut n =
            (x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0xC2B2_AE35) ^ seed;
        n ^= n >> 13;
        n = n.wrapping_mul(0x27D4_EB2D);
        n ^= n >> 16;

        (n >> 8) as f32 / ((1u32 << 24) as f32)
    };
    // where each runner came over the top, how far down it got, which
    // way it leans on the way, and where its leaves fall along it
    let runners: Vec<(f32, f32, f32, f32)> = (0..RUNNERS)
        .map(|n| {
            (
                hash(n as i32, 1) * size.x,
                (0.3 + hash(n as i32, 2) * 0.7) * size.y,
                (hash(n as i32, 3) - 0.5) * LEANS,
                hash(n as i32, 4),
            )
        })
        .collect();
    let mut pixels = Vec::with_capacity((across * up * 4) as usize);

    for j in 0..up {
        let down = (1.0 - j as f32 / (up - 1).max(1) as f32) * size.y;

        for i in 0..across {
            let along = i as f32 / (across - 1).max(1) as f32 * size.x;
            let mut stem = 0.0f32;
            let mut leaf = 0.0f32;
            let mut which = 0.0f32;

            for (at, reaches, leans, offset) in runners.iter().copied() {
                if down > reaches {
                    continue;
                }

                let line = at + leans * (down / size.y).powf(1.5) * size.y;

                if (along - line).abs() < STEM {
                    stem = 1.0;
                }

                // the nearest leaf on this runner, and which side of
                // the stem it stands out on
                let step = (down / LEAF_STEP + offset).round();
                let node = (step - offset) * LEAF_STEP;

                if node > reaches {
                    continue;
                }

                let side = if (step as i32) % 2 == 0 { 1.0 } else { -1.0 };
                let middle = line + side * LEAF_OUT;
                let round =
                    ((along - middle) / LEAF_WIDE).powi(2) + ((down - node) / LEAF_TALL).powi(2);

                if round < 1.0 && leaf < 1.0 - round {
                    leaf = 1.0 - round;
                    which = hash((node * 31.0) as i32, (at * 17.0) as i32);
                }
            }

            if stem < 0.5 && leaf < 0.08 {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            if leaf < 0.08 {
                // the stem itself, which is wood
                pixels.extend_from_slice(&[58, 54, 38, 255]);
                continue;
            }

            // **A few of them turning**, because the field round this
            // ruin is in leaf fall and a climber that is still summer
            // green in an autumn meadow is a plastic one.
            let turning = (which > 0.82) as u32 as f32;
            let lit = 0.55 + leaf.sqrt() * 0.45;

            pixels.extend_from_slice(&[
                (lit * (46.0 + turning * 120.0)) as u8,
                (lit * (104.0 - turning * 28.0)) as u8,
                (lit * (38.0 - turning * 14.0)) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(across, up, pixels)
}

/// How many runners are in one picture, how far a runner leans over its
/// own length, how thick its stem is, how big a leaf is, how far out
/// from the stem one stands and how far apart they fall. In metres, bar
/// the lean, which is a share.
const RUNNERS: usize = 14;
const LEANS: f32 = 0.30;
const STEM: f32 = 0.012;
const LEAF_WIDE: f32 = 0.075;
const LEAF_TALL: f32 = 0.055;
const LEAF_OUT: f32 = 0.055;
const LEAF_STEP: f32 = 0.155;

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

    for stone in crest(room) {
        boxed(&mut out, stone, 0.0);
    }

    for post in posts(room) {
        boxed(&mut out, post, 0.0);
    }

    for (box_, turn) in fallen(room) {
        boxed(&mut out, box_, turn);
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

        for (at, size, _) in vines(&room) {
            assert!(
                on_a_wall(at, VINE_PROUD * 2.0),
                "a curtain at {:.1} {:.1} {:.1} hangs off nothing",
                at.x,
                at.y,
                at.z
            );
            assert!(
                at.y - size.y * 0.5 >= floor + crate::garden::MOSS_UP - 1e-3,
                "a curtain hangs to {:.2}, which is into the moss at {:.2}",
                at.y - size.y * 0.5,
                floor + crate::garden::MOSS_UP
            );
        }
    }

    /// **Some of it and not all of it.** A curtain on every face is a
    /// hedge with a door in it, and none at all is a wall nobody has
    /// walked past in a thousand years either.
    #[test]
    fn the_creeper_is_a_patch_and_not_a_coat() {
        let room = building();
        let hung = vines(&room);
        let faces = runs(&room)
            .into_iter()
            .filter(|(run, _)| run.max.y - walls(&room).min.y >= VINE_WANTS)
            .count()
            * 2;

        assert!(
            !hung.is_empty() && hung.len() < faces,
            "{} of the {} faces tall enough to be climbed have a curtain \
             on them",
            hung.len(),
            faces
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
}
