//! What is inside the village's six cabins. Spec 0280.
//!
//! A cabin's ground floor is the one storey of it you can be in, 2.6 metres
//! clear under the ceiling and between five and eight metres each way. What
//! is over that ceiling is still the filled block it has always been.
//!
//! Everything here is placed with [`village::place`], in the same frame the
//! barn uses: how far out from the wall opposite the door, how far along
//! it, and how high. The six face two ways and the barn faces a third, and
//! a number written against x or z would be wrong for some of them.
//!
//! # One room six times
//!
//! The six get the same room, fitted to their own walls: a hearth in the
//! middle of the wall opposite the door, a table and two benches in front
//! of it, a dresser against one end and the stair against the other.
//!
//! **No bed and no stair.** A bed belongs in the storeys over this one,
//! which is what they are for, and a stair to a floor that is a filled
//! block is a stair into a wall. Both wait on the upper storeys being
//! rooms, which is its own piece of work.

use crate::village::{self, place, room, Built};
use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How wide the chimney breast is, and how far it stands out from its wall.
pub const HEARTH_WIDE: f32 = 1.6;
pub const HEARTH_DEEP: f32 = 0.62;

/// How wide a jamb either side of the fire's opening is, which is what the
/// breast stands on.
pub const JAMB: f32 = 0.34;

/// How high the opening is, and how high the mantel over it sits.
pub const OPENING_HIGH: f32 = 1.1;
pub const MANTEL_UP: f32 = 1.22;

/// A table: how high its top is, how thick, how long and how deep.
pub const TABLE_UP: f32 = 0.76;
pub const TABLE_TOP: f32 = 0.07;
pub const TABLE_LONG: f32 = 1.6;
pub const TABLE_DEEP: f32 = 0.82;

/// A bench: how high the seat is, how wide, and how far from the table's
/// middle it stands.
pub const BENCH_UP: f32 = 0.45;
pub const BENCH_WIDE: f32 = 0.3;
pub const BENCH_OUT: f32 = 0.62;

/// A leg, square, on everything in here that has legs.
pub const LEG: f32 = 0.08;

/// The dresser against one end wall: how deep, how long, how high.
pub const DRESSER: Vec3 = vec3(0.55, 1.95, 1.6);

/// What a dresser is made of, above the overall box.
///
/// **It was one slab with three ledges stuck on its front.** From a pace
/// away that is a wardrobe somebody has shelved, and a dresser is not one
/// thing: it is a cupboard with a rack standing on it, and the join
/// between the two is most of what you recognise.
///
/// So the base is full depth and the rack is less than half of it, with a
/// counter between them that oversails on three sides. The counter is the
/// line the eye reads, and it only exists because the two halves are
/// different depths.
///
/// The plinth is set back under the base and the cornice oversails over
/// the rack, for the same reason at either end: a case that meets the
/// floor and the ceiling flush is a box, and both of those are the
/// cheapest way to say it is not.
pub const DRESSER_COUNTER: f32 = 0.86;
pub const DRESSER_RACK: f32 = 0.26;
pub const DRESSER_BOARD: f32 = 0.03;
pub const DRESSER_PLINTH: f32 = 0.09;
pub const DRESSER_SET_BACK: f32 = 0.05;
pub const DRESSER_OVERSAIL: f32 = 0.035;
pub const DRESSER_PROUD: f32 = 0.014;

/// The six cabins, which are the buildings that are not the barn.
pub fn built(reaches: f32) -> Vec<Built> {
    village::built(reaches)
        .into_iter()
        .filter(|one| !one.open_to_the_roof())
        .collect()
}

/// How wide this cabin's hearth is, which is [`HEARTH_WIDE`] unless the
/// room is too short to carry it.
pub fn hearth_wide(one: &Built) -> f32 {
    HEARTH_WIDE.min(room(one).1 * 0.3)
}

/// The chimney breast: two jambs with the fire's opening between them, the
/// breast over it, and the mantel on the front.
pub fn hearth(one: &Built) -> Vec<(Aabb, Hewn)> {
    let (_, long) = room(one);
    let low = one.inside().min.y;
    let top = one.inside().max.y;
    let wide = hearth_wide(one);
    let middle = long * 0.5;
    let (from, to) = (middle - wide * 0.5, middle + wide * 0.5);
    let head = low + OPENING_HIGH;
    let mut out = vec![
        // the back of the firebox, which is the one dark thing in the room
        (
            place(one, (0.0, 0.14), (from + JAMB, to - JAMB), (low, head)),
            Hewn::Soot,
        ),
        // the breast over the opening, up to the ceiling
        (
            place(one, (0.0, HEARTH_DEEP), (from, to), (head, top)),
            Hewn::Stone,
        ),
        // the mantel on the front of it
        (
            place(
                one,
                (0.0, HEARTH_DEEP + 0.09),
                (from - 0.09, to + 0.09),
                (low + MANTEL_UP, low + MANTEL_UP + 0.14),
            ),
            Hewn::Wood,
        ),
    ];

    for jamb in [(from, from + JAMB), (to - JAMB, to)] {
        out.push((
            place(one, (0.0, HEARTH_DEEP), jamb, (low, head)),
            Hewn::Stone,
        ));
    }

    out
}

/// Where the fire burns, which is where this cabin's lamp hangs its light.
pub fn fire(one: &Built) -> Vec3 {
    place(
        one,
        // **In front of the breast and not inside it.** A light behind the
        // breast's own front face leaves that face unlit, and the breast
        // is the largest thing in the room: at the back of the firebox it
        // came out a slab of black with a fire in a hole in it. This is
        // half a metre out, where the firelight is rather than where it
        // is made, and the fire you can see is what it reads as.
        (HEARTH_DEEP + 0.45, HEARTH_DEEP + 0.45),
        (room(one).1 * 0.5, room(one).1 * 0.5),
        (one.inside().min.y + 0.3, one.inside().min.y + 0.3),
    )
    .min
}

/// Where you stand to be at the fire: the middle of the floor between the
/// hearth's front and the bench on that side of the table.
///
/// **Its own number, though [`fire`] is nearly the same one.** The light
/// is half a metre out from the breast because that is where a breast's
/// own front face stops being lit, and the hearthside is in the middle of
/// a walkway because that is where a body fits. The two happen to be a
/// hand apart in a room this size and would come apart the moment either
/// reason changed, so each says its own.
/// Nothing draws this: it is where a body stands, and what wants to
/// know that is a test that walks in.
#[cfg(test)]
pub fn hearthside(one: &Built) -> Vec3 {
    let at = hearthside_deep(one);
    let (_, long) = room(one);

    place(
        one,
        (at, at),
        (long * 0.5, long * 0.5),
        (one.inside().min.y, one.inside().min.y),
    )
    .min
}

/// How far out from the hearth's own wall that is.
#[cfg(test)]
pub fn hearthside_deep(one: &Built) -> f32 {
    let (deep, _) = room(one);
    let bench = deep * 0.55 - BENCH_OUT - BENCH_WIDE * 0.5;

    (HEARTH_DEEP + bench) * 0.5
}

/// The bed of coals the fire stands on.
pub fn coals(one: &Built) -> Aabb {
    let (_, long) = room(one);
    let low = one.inside().min.y;
    let middle = long * 0.5;
    let wide = hearth_wide(one) - JAMB * 2.0;
    place(
        one,
        (0.16, 0.16 + 0.38),
        (middle - wide * 0.42, middle + wide * 0.42),
        (low, low + 0.11),
    )
}

/// What burns on the coals: how much heat it gives, in kilowatts, and
/// how much of its own light a metre of it takes back.
///
/// **Forty, because the opening is 1.1 high.** The engine marches a
/// fire in a box a third again as tall as the flame, by blitzkit spec
/// 0166, and the flame's height comes out of the heat: forty kilowatts
/// on this bed stands 0.64 and is marched to 0.97, which is under the
/// head of the opening with something to spare. It is also about what
/// a cottage hearth gives.
pub const KILOWATTS: f32 = 40.0;
pub const SOOT: f32 = 0.55;

/// Where that fire stands: the middle of the coals, on top of them.
pub fn burns(one: &Built) -> Vec3 {
    let coals = coals(one);

    Vec3::new(coals.center().x, coals.max.y, coals.center().z)
}

/// And how wide the burning part of it is, which is across the bed
/// rather than along it: a fire on a long bed of coals is as wide as
/// the bed is deep.
pub fn burns_wide(one: &Built) -> f32 {
    let coals = coals(one).size();

    coals.x.min(coals.z)
}

/// The table, as its top and four legs.
pub fn table(one: &Built) -> Vec<Aabb> {
    let (deep, long) = room(one);
    let low = one.inside().min.y;
    let (at, along) = (deep * 0.55, long * 0.5);
    let mut out = vec![place(
        one,
        (at - TABLE_DEEP * 0.5, at + TABLE_DEEP * 0.5),
        (along - TABLE_LONG * 0.5, along + TABLE_LONG * 0.5),
        (low + TABLE_UP - TABLE_TOP, low + TABLE_UP),
    )];

    for across in [-1.0f32, 1.0] {
        for down in [-1.0f32, 1.0] {
            let d = at + across * (TABLE_DEEP * 0.5 - LEG);
            let l = along + down * (TABLE_LONG * 0.5 - LEG);

            out.push(place(
                one,
                (d - LEG * 0.5, d + LEG * 0.5),
                (l - LEG * 0.5, l + LEG * 0.5),
                (low, low + TABLE_UP - TABLE_TOP),
            ));
        }
    }

    out
}

/// The two benches either side of it, each a seat on two trestles.
pub fn benches(one: &Built) -> Vec<Aabb> {
    let (deep, long) = room(one);
    let low = one.inside().min.y;
    let (at, along) = (deep * 0.55, long * 0.5);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        let d = at + side * BENCH_OUT;

        out.push(place(
            one,
            (d - BENCH_WIDE * 0.5, d + BENCH_WIDE * 0.5),
            (along - TABLE_LONG * 0.5, along + TABLE_LONG * 0.5),
            (low + BENCH_UP - 0.05, low + BENCH_UP),
        ));

        for down in [-1.0f32, 1.0] {
            let l = along + down * (TABLE_LONG * 0.5 - 0.16);

            out.push(place(
                one,
                (d - BENCH_WIDE * 0.4, d + BENCH_WIDE * 0.4),
                (l - 0.05, l + 0.05),
                (low, low + BENCH_UP - 0.05),
            ));
        }
    }

    out
}

/// Where along its wall the dresser stands: the middle of the widest
/// stretch of that wall with nothing cut out of it.
///
/// **It was two tenths and a bit of the room's length**, and at that it
/// stood across a window in five of the six cabins. The rack is only a
/// quarter of a metre deep, so a sill and a head three centimetres proud
/// of the wall come out through the back of it and lie across the
/// shelves: two pale bars with daylight between them, inside the
/// dresser.
///
/// The openings are already written down. Asking them where the wall is
/// blank is one line more than guessing and it cannot drift.
///
/// `place` is its own oracle here. Which world axis the `deep` of a room
/// runs along, and which way round it runs, is four cases in `place` and
/// a fifth copy of them is a fifth thing to keep in step: measuring two
/// points through `place` itself gives the axis whatever it did.
pub fn dresser_at(one: &Built) -> f32 {
    let (deep, _) = room(one);
    let at = |d: f32, a: f32| place(one, (d, d), (a, a), (0.0, 0.0)).center();
    let zero = at(0.0, 0.0);
    let out = at(1.0, 0.0) - zero;
    let side = (at(0.0, 1.0) - zero).normalize_or_zero();
    let mut cut: Vec<(f32, f32)> = village::openings(one)
        .into_iter()
        .filter(|hole| hole.looks.dot(side) > 0.5)
        .map(|hole| {
            let along = (hole.middle - zero).dot(out);

            (along - hole.wide * 0.5, along + hole.wide * 0.5)
        })
        .collect();

    cut.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut best = (0.0f32, 0.0f32);
    let mut from = 0.0f32;

    for (low, high) in cut.into_iter().chain([(deep, deep)]) {
        if low - from > best.1 - best.0 {
            best = (from, low);
        }

        from = from.max(high);
    }

    // middled in that stretch, and inside the room whatever it found
    ((best.0 + best.1 - DRESSER.z) * 0.5).clamp(0.0, deep - DRESSER.z)
}

/// The dresser against one end wall: a cupboard with a rack on it.
///
/// It runs out from the hearth wall, so its length is the `deep` of
/// [`village::place`] and its depth is the `along`. Getting those two the
/// wrong way round stands the whole thing out of the hearth wall at right
/// angles to where it belongs, which is what the first draft of this did.
pub fn dresser(one: &Built) -> Vec<(Aabb, Hewn)> {
    let (_, long) = room(one);
    let low = one.inside().min.y;
    let from = dresser_at(one);
    let run = (from, from + DRESSER.z);
    let front = long - DRESSER.x;
    let on =
        |d: (f32, f32), a: (f32, f32), up: (f32, f32)| place(one, d, a, (low + up.0, low + up.1));
    let set = (run.0 + DRESSER_SET_BACK, run.1 - DRESSER_SET_BACK);
    let sail = (run.0 - DRESSER_OVERSAIL, run.1 + DRESSER_OVERSAIL);
    let top = DRESSER_COUNTER + DRESSER_BOARD;
    let head = DRESSER.y - DRESSER_BOARD * 2.0;
    let rack = (long - DRESSER_RACK, long - DRESSER_BOARD);
    let mut out = vec![
        // the plinth, set back under the base
        (
            on(set, (front + DRESSER_SET_BACK, long), (0.0, DRESSER_PLINTH)),
            Hewn::Dark,
        ),
        // the base
        (
            on(run, (front, long), (DRESSER_PLINTH, DRESSER_COUNTER)),
            Hewn::Wood,
        ),
        // the counter, which oversails the base at its front and both ends
        (
            on(
                sail,
                (front - DRESSER_OVERSAIL, long),
                (DRESSER_COUNTER, top),
            ),
            Hewn::Dark,
        ),
        // the rack's back
        (
            on(run, (long - DRESSER_BOARD, long), (top, head)),
            Hewn::Dark,
        ),
        // and the cornice over the lot
        (
            on(
                sail,
                (long - DRESSER_RACK - DRESSER_OVERSAIL, long),
                (head, DRESSER.y),
            ),
            Hewn::Dark,
        ),
    ];

    for side in [
        (run.0, run.0 + DRESSER_BOARD),
        (run.1 - DRESSER_BOARD, run.1),
    ] {
        out.push((on(side, rack, (top, head)), Hewn::Wood));
    }

    // two shelves in the rack, which with the counter under them and the
    // cornice over makes three bays
    for shelf in 1..3 {
        let up = top + (head - top) * shelf as f32 / 3.0;

        out.push((on(set, rack, (up, up + DRESSER_BOARD)), Hewn::Wood));
    }

    // **Drawers over doors, standing proud of the base.** A base with a
    // flat front is the slab this was before, at half the height.
    let face = (front - DRESSER_PROUD, front);
    let leaf = (run.1 - run.0) * 0.5;

    for n in 0..2 {
        let at = run.0 + n as f32 * leaf;
        let panel = (at + 0.04, at + leaf - 0.04);

        out.push((
            on(
                panel,
                face,
                (DRESSER_COUNTER - 0.21, DRESSER_COUNTER - 0.04),
            ),
            Hewn::Dark,
        ));
        out.push((
            on(panel, face, (DRESSER_PLINTH + 0.05, DRESSER_COUNTER - 0.27)),
            Hewn::Dark,
        ));
    }

    out
}

/// How wide a plate is, how deep its face dishes and how thick it is as
/// shares of that, how far it leans back in the rack, and how far apart
/// they stand.
pub const PLATE: f32 = 0.26;
pub const PLATE_DISH: f32 = 0.055;
pub const PLATE_THICK: f32 = 0.04;
pub const PLATE_LEAN: f32 = 0.3;
pub const PLATE_PITCH: f32 = 0.12;

/// How much of a shelf's run the plates stand along.
///
/// **Not the whole of it.** Filled end to end, three shelves of a plate
/// lapping a plate is a canteen's crockery store rather than what one
/// household eats off, and the rack stops reading as furniture. A gap at
/// each end is the difference.
pub const PLATE_RUN: f32 = 0.72;

/// How far a plate is allowed off the one beside it, as a share of the
/// thing being wobbled.
///
/// One number for all four, since what is wanted is "a little" and four
/// knobs for that is three more opinions than anybody holds. The lean and
/// the pitch take a multiple of it because a twentieth of a 17 degree lean
/// is invisible where a twentieth of a plate's width is not.
pub const PLATE_WOBBLE: f32 = 0.05;

/// One plate, a metre across and lying face up, turned on the wheel.
///
/// **Closed, and not a disc.** `spa::dish_mesh` is one flat surface, which
/// is right for a basin looked down into and wrong for a plate standing on
/// edge: wound one way it is invisible from the room, wound the other it
/// is invisible from the wall, and a rack is a thing you walk past.
pub fn plate_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(20, 24, |v| {
        // out across the face, up the rim, and back across the back
        let (out, up) = if v < 0.45 {
            let r = v / 0.45;

            (r, PLATE_DISH * r * r)
        } else if v < 0.55 {
            (1.0, PLATE_DISH + PLATE_THICK * (v - 0.45) / 0.1)
        } else {
            let r = 1.0 - (v - 0.55) / 0.45;

            (r, PLATE_DISH * r * r + PLATE_THICK)
        };

        (up, out)
    })
}

/// The plates standing on edge in the dresser's rack: where each one is,
/// which way its face looks, and how wide it is.
///
/// **A rack with nothing in it is a rack.** The dresser was built as a
/// cupboard with a rack on it and the rack stood empty, which reads as a
/// shelf unit rather than as the thing a dresser is for.
///
/// **Leaning back and overlapping, which is how they are stacked.** Stood
/// upright they fall over, and stood a plate's width apart they are
/// ornaments on a shelf. At a pitch under half their width each one laps
/// the one behind, which is the line of rims that says plate rack from
/// across a room.
pub fn plates(one: &Built) -> Vec<(Vec3, glam::Quat, f32)> {
    let (_, long) = room(one);
    let low = one.inside().min.y;
    let from = dresser_at(one);
    let run = (from + DRESSER_BOARD, from + DRESSER.z - DRESSER_BOARD);
    let top = DRESSER_COUNTER + DRESSER_BOARD;
    let head = DRESSER.y - DRESSER_BOARD * 2.0;
    let at = |d: f32, a: f32, up: f32| place(one, (d, d), (a, a), (low + up, low + up)).center();
    let zero = at(0.0, 0.0, 0.0);
    let into = (at(0.0, 1.0, 0.0) - zero).normalize_or_zero();
    let span = (run.1 - run.0) * PLATE_RUN;
    let count = (span / PLATE_PITCH).floor().max(1.0);
    let mut out = Vec::new();

    for bay in 0..3 {
        let shelf = match bay {
            0 => top,
            n => top + (head - top) * n as f32 / 3.0 + DRESSER_BOARD,
        };

        for n in 0..count as usize {
            // **Every plate its own, because a row of one plate is a
            // pattern.** Jake, 2026-12-13, with the first build on screen:
            // *overlapping concentric circles feel to a human as
            // algorithmic.* He is right and it is not the overlap, which is
            // how plates are stacked. It is that the overlap was the same
            // crescent at the same pitch all the way along, so what the eye
            // reads is one shape repeated rather than a stack of plates.
            let seed = bay as f32 * 7.3 + n as f32 * 2.9 + one.at.x * 0.31 + one.at.z * 0.17;
            let wobble = |k: f32| (seed * k).sin();
            let across = PLATE * (1.0 + PLATE_WOBBLE * wobble(1.7));
            let lean = PLATE_LEAN * (1.0 + PLATE_WOBBLE * 4.0 * wobble(3.1));
            // **Lifted by the thickness as well as the radius.** A disc put
            // half its width over the shelf has its rim on the shelf and
            // its back corner three millimetres through it, because it
            // leans.
            let up = shelf + across * (0.5 * lean.cos() + PLATE_THICK * lean.sin());
            // out from the back board far enough that a leaning plate
            // clears it
            let back = long - DRESSER_BOARD - across * (0.5 * lean.sin() + PLATE_THICK);
            let along = (run.0 + run.1) * 0.5 - (count - 1.0) * PLATE_PITCH * 0.5
                + n as f32 * PLATE_PITCH
                + PLATE_PITCH * PLATE_WOBBLE * 5.0 * wobble(0.9);
            let face = (-into * lean.cos() + Vec3::Y * lean.sin()).normalize_or_zero();
            // and a degree or two off square, which is the one that stops
            // the rims lining up into a single curve
            let turn = glam::Quat::from_axis_angle(Vec3::Y, PLATE_WOBBLE * wobble(5.3))
                * glam::Quat::from_rotation_arc(Vec3::Y, face);

            out.push((at(along, back, up), turn, across));
        }
    }

    out
}

/// What a piece of the room is made of, so the drawing does not have to
/// guess from its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hewn {
    Stone,
    /// A sheet and a bolster, which are the one pale thing upstairs.
    Linen,
    /// The back of the firebox, which is the one dark thing in here.
    Soot,
    Wood,
    /// Wood a shade down: a shelf's edge, a board.
    Dark,
}

/// What stops you in a cabin.
pub fn solid(one: &Built) -> Vec<Aabb> {
    let mut out: Vec<Aabb> = hearth(one).into_iter().map(|(box_, _)| box_).collect();

    out.extend(table(one));
    out.extend(benches(one));
    out.extend(dresser(one).into_iter().map(|(box_, _)| box_));

    out
}

/// Which way somebody walking in at the door is looking, for a test that
/// wants to cross the room.
/// Nothing draws this either, for the same reason.
#[cfg(test)]
pub fn in_at_the_door(one: &Built) -> (Vec3, Vec3) {
    let (deep, _) = room(one);
    let low = one.inside().min.y;
    let along = village::door_along(one);

    (
        place(one, (deep, deep), (along, along), (low, low)).min,
        village::looks(one.faces),
    )
}

/// A bed: how wide, how high the frame stands and how long.
pub const BED: Vec3 = vec3(1.15, 0.46, 2.0);

/// The chest at its foot.
pub const CHEST: Vec3 = vec3(0.56, 0.5, 1.0);

/// How high the candle on the chest burns, which is where an upstairs room
/// keeps its light.
pub const CANDLE_UP: f32 = 0.26;

/// The bed in an upstairs room, as its frame, its mattress and the chest
/// at its foot.
///
/// It stands against the wall the hearth's chimney is in, because that is
/// the one warm wall in the house, and in the middle of that wall, because
/// the flights turn and turn about: a room with a flight at one end has
/// the hole the flight below came up through at the other, and only the
/// middle is clear on every floor.
pub fn bed(one: &Built, floor: usize) -> Vec<(Aabb, Hewn)> {
    let (_, long) = room(one);
    let low = one.inside_at(floor).min.y;
    let (from, to) = (long * 0.5 - BED.x * 0.5, long * 0.5 + BED.x * 0.5);

    vec![
        (
            place(one, (0.1, 0.1 + BED.z), (from, to), (low, low + BED.y)),
            Hewn::Dark,
        ),
        (
            place(
                one,
                (0.14, 0.14 + BED.z - 0.08),
                (from + 0.05, to - 0.05),
                (low + BED.y, low + BED.y + 0.17),
            ),
            Hewn::Linen,
        ),
        // the bolster at the head, which is the end against the chimney
        (
            place(
                one,
                (0.14, 0.52),
                (from + 0.05, to - 0.05),
                (low + BED.y + 0.17, low + BED.y + 0.33),
            ),
            Hewn::Linen,
        ),
        (chest(one, floor), Hewn::Wood),
    ]
}

/// The chest at the bed's foot, which is also what the candle stands on.
pub fn chest(one: &Built, floor: usize) -> Aabb {
    let (_, long) = room(one);
    let low = one.inside_at(floor).min.y;
    let middle = long * 0.5;

    place(
        one,
        (0.1 + BED.z + 0.12, 0.1 + BED.z + 0.12 + CHEST.x),
        (middle - CHEST.z * 0.5, middle + CHEST.z * 0.5),
        (low, low + CHEST.y),
    )
}

/// Where the candle on that chest burns, which is an upstairs room's lamp.
///
/// **In the room and in a fitting**, the way the ground floor's is in its
/// fire. A light with nothing making it is a bright patch on a wall.
pub fn candle(one: &Built, floor: usize) -> Vec3 {
    let chest = chest(one, floor);

    vec3(chest.center().x, chest.max.y + CANDLE_UP, chest.center().z)
}

/// The candlestick under it: a foot, a stem and the candle itself.
pub fn candlestick(one: &Built, floor: usize) -> (Vec<Aabb>, Aabb) {
    let at = candle(one, floor);
    let chest = chest(one, floor);
    let foot = Aabb::from_center_size(
        vec3(at.x, chest.max.y + 0.015, at.z),
        vec3(0.12, 0.03, 0.12),
    );
    let stem = Aabb::from_center_size(
        vec3(at.x, chest.max.y + 0.06, at.z),
        vec3(0.035, 0.09, 0.035),
    );

    (
        vec![foot, stem],
        Aabb::from_center_size(vec3(at.x, at.y - 0.06, at.z), vec3(0.05, 0.2, 0.05)),
    )
}

/// What stops you in an upstairs room.
pub fn solid_at(one: &Built, floor: usize) -> Vec<Aabb> {
    let mut out = if floor == 0 {
        solid(one)
    } else {
        bed(one, floor).into_iter().map(|(box_, _)| box_).collect()
    };

    out.extend(stair(one, floor));

    out
}

/// How many rises a flight has, of which the last is the floor above.
///
/// Eleven treads and a twelfth rise onto the boards. **The last tread is
/// not at the floor's height**, because two walking surfaces at one height
/// meeting edge to edge is a face at the walking surface, which stops a
/// body dead and which `walk` reports as nothing at all.
pub const RISES: usize = 12;

/// How far back each tread steps, and how wide the flight is.
///
/// **The cellar's tread and not a steeper one.** At 0.22 no body ever got
/// off the bottom step: `walk` climbs by probing a radius and a bit ahead
/// and then carrying the body there, and on a going shorter than that the
/// carry lands inside the next riser and is refused, so the step gains
/// nothing and the flight reads as a wall. `cellar::TREAD` is 0.3, which
/// is the going the stair out of the nook has been climbed on since it was
/// built.
pub const GOING: f32 = crate::cellar::TREAD;
pub const FLIGHT_WIDE: f32 = 0.95;

/// Which end wall a floor's flight runs against.
///
/// **Turn and turn about, and not the same corner all the way up.** A
/// flight is a solid wedge and the one above it stands on the floor it
/// arrives at, so stacked in one corner the upper flight's underside is a
/// ceiling over the lower flight's top treads: a body climbing out of the
/// ground floor stopped six treads up with its head against the second
/// flight and walked at it for the rest of the run.
pub fn flight_along(one: &Built, floor: usize) -> (f32, f32) {
    let (_, long) = room(one);

    if floor.is_multiple_of(2) {
        (0.0, FLIGHT_WIDE)
    } else {
        (long - FLIGHT_WIDE, long)
    }
}

/// How far the flight's foot stands off the wall the door is in.
///
/// **Room to stand in front of the bottom step.** At 0.45 there was none:
/// the flight is a solid wedge, so it is only approached from its foot,
/// and a body put down in that gap was inside the first tread and did not
/// move again in eight seconds of walking.
pub const FLIGHT_OFF: f32 = 1.1;

/// How high one rise is.
pub fn rise(one: &Built) -> f32 {
    one.ceiling() / RISES as f32
}

/// The flight rising out of one floor, as its nine treads.
///
/// It runs against the end wall furthest from the door, back towards the
/// hearth's own wall.
///
/// **Not the near end.** The door stands at 0.78 of its wall, so a flight
/// against that end is a flight you walk into coming in: the body entering
/// the smallest cabin landed with its shoulder on the fifth tread.
pub fn stair(one: &Built, floor: usize) -> Vec<Aabb> {
    if floor + 1 >= one.rooms() {
        return Vec::new();
    }

    let (deep, _) = room(one);
    let low = one.inside_at(floor).min.y;
    let foot = deep - FLIGHT_OFF;
    let along = flight_along(one, floor);

    // **Its own going and not back to the foot.** Boxed from each tread
    // to the flight's foot, every tread stands over the ones below it, so
    // the only surface on the whole flight is the top one and a body at
    // the bottom is walking at a wall eleven treads high. `cellar::steps`
    // has boxed a step as a step since it was written.
    (0..RISES - 1)
        .map(|tread| {
            let at = foot - (tread as f32 + 1.0) * GOING;

            place(
                one,
                (at, at + GOING),
                along,
                (
                    low - crate::village::WALL,
                    low + (tread as f32 + 1.0) * rise(one),
                ),
            )
        })
        .collect()
}

/// How far back from the flight's foot the hole in the boards begins.
///
/// **Its own number and not the flight's.** It is the first tread whose
/// top is within a body's height of the boards overhead, which is where a
/// climb would otherwise put a head through them; the flight's own numbers
/// come from what can be climbed. The two happen to be measured along the
/// same run, and written once above both every change to either would move
/// the other, which is how the imaginarium's way up went wrong three times
/// in a day.
pub fn well_clears(one: &Built) -> f32 {
    let under = one.ceiling() - crate::village::WALL;
    let tall = crate::RADIUS * 2.0;
    // the last tread a body can stand on with the boards clear overhead
    let stands = ((under - tall) / rise(one)).floor();

    // **Two treads before that, and a radius before those.** The climb
    // lifts the body a whole rise and a finger's width *where it stands*
    // and only then carries it forward, so the boards have to be open over
    // the tread it is leaving and not merely over the one it is going to.
    // And what is lifted is a sphere, which reaches a radius back down the
    // flight. Cut at the tread itself the body stopped six treads up with
    // the lift refused and walked at the boards for the rest of the run.
    ((stands - 2.0).max(0.0) * GOING - crate::RADIUS).max(0.0)
}

/// The hole one slab needs for the flight coming up through it, if a
/// flight comes up there.
///
/// `slab` counts the boundaries, so slab 1 is between the ground floor and
/// the one over it and is the hole the ground floor's flight rises into.
pub fn stairwell(one: &Built, slab: usize) -> Option<Aabb> {
    if one.open_to_the_roof() || slab == 0 || slab >= one.rooms() {
        return None;
    }

    let (deep, _) = room(one);
    let foot = deep - FLIGHT_OFF;
    let head = foot - (RISES - 1) as f32 * GOING;
    let low = one.inside_at(slab - 1).min.y;

    let (from, to) = flight_along(one, slab - 1);
    // a little wider than the flight on the room's side, because what
    // comes up is a sphere and its shoulder is outside the string
    let (from, to) = if from <= 0.01 {
        (from, to + crate::RADIUS * 0.5)
    } else {
        (from - crate::RADIUS * 0.5, to)
    };

    Some(place(
        one,
        (head, foot - well_clears(one)),
        (from, to),
        (low, low + one.ceiling() * 2.0),
    ))
}

#[cfg(test)]
mod tests {

    /// Spec 0280: no plate stands through the dresser it is in.
    ///
    /// **The box round a leaning disc, and not a sphere round it.** A
    /// sphere of the plate's own width dips under the shelf it rests on
    /// whatever the arithmetic does, so it can only be tested with a
    /// slack big enough to hide the fault. The disc's own bounds are two
    /// lines and are exact at the shelf.
    ///
    /// Controlled by taking the lean's share of the thickness back out of
    /// the lift, which puts every plate three millimetres into its shelf.
    #[test]
    fn no_plate_stands_through_the_dresser() {
        use super::*;

        for one in village::built(9.0) {
            if one.kind != village::Kind::Cabin {
                continue;
            }

            let boxes: Vec<Aabb> = dresser(&one).into_iter().map(|(box_, _)| box_).collect();

            for (at, turn, across) in plates(&one) {
                let looks = turn * Vec3::Y;
                let half = across * 0.5;
                let thick = across * PLATE_THICK;
                let reach = |n: f32| half * (1.0 - n * n).max(0.0).sqrt() + thick * n.abs();
                // and a hair off it, because a plate resting on a shelf
                // touches it exactly and `intersects` counts that
                let plate = Aabb::from_center_size(
                    at,
                    vec3(reach(looks.x), reach(looks.y), reach(looks.z)) * 2.0 - Vec3::splat(2e-3),
                );

                for box_ in boxes.iter() {
                    assert!(
                        !plate.intersects(box_),
                        "a plate at {:?} stands through the dresser's {:?} .. {:?}",
                        at,
                        box_.min,
                        box_.max
                    );
                }
            }
        }
    }
    /// The dresser's rack is a quarter of a metre deep and a window's
    /// sill and head stand three centimetres proud of the wall, so a
    /// dresser across a window has the window coming out through its
    /// shelves. Controlled by putting it back at the fixed two tenths and
    /// a bit it stood at, which fails in five of the six cabins.
    #[test]
    fn no_dresser_stands_across_a_window() {
        use super::*;

        for one in built(9.0) {
            let at = dresser_at(&one);
            let run = (at, at + DRESSER.z);
            let place = |d: f32, a: f32| super::place(&one, (d, d), (a, a), (0.0, 0.0)).center();
            let zero = place(0.0, 0.0);
            let out = place(1.0, 0.0) - zero;
            let side = (place(0.0, 1.0) - zero).normalize_or_zero();

            for hole in village::openings(&one) {
                if hole.looks.dot(side) <= 0.5 {
                    continue;
                }

                let along = (hole.middle - zero).dot(out);
                let cut = (along - hole.wide * 0.5, along + hole.wide * 0.5);

                assert!(
                    cut.1 <= run.0 || cut.0 >= run.1,
                    "a dresser at {:.2}..{:.2} stands across a {:?} at {:.2}..{:.2}",
                    run.0,
                    run.1,
                    hole.kind,
                    cut.0,
                    cut.1
                );
            }
        }
    }

    use super::*;

    /// Walk a body of the game's own size from `from` towards `to` and say
    /// where it ends up, the way the baths' tests do.
    fn walked(solid: &[Aabb], from: Vec3, to: Vec3) -> Vec3 {
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(8.0 / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * crate::SPEED
            } else {
                Vec3::ZERO
            };
            let (next, fell) =
                crate::walk::walk(at, wish, falling, crate::RADIUS, step, solid, true);

            at = next;
            falling = fell;
        }

        at
    }

    /// Where a body arrives when it has climbed one flight: on the boards
    /// a little past the flight's head, which is the first floor you can
    /// stand on up there.
    fn off_the_stair(one: &Built, floor: usize) -> Vec3 {
        let (deep, _) = room(one);
        let head = deep - FLIGHT_OFF - (RISES - 1) as f32 * GOING;
        let at = head - 0.7;
        let (from, to) = flight_along(one, floor);

        place(
            one,
            (at, at),
            ((from + to) * 0.5, (from + to) * 0.5),
            (
                one.inside_at(floor + 1).min.y,
                one.inside_at(floor + 1).min.y,
            ),
        )
        .min
    }

    #[test]
    fn every_cabin_is_climbed_to_its_top_floor() {
        let solid = village::solid_flat(1.0);

        for one in built(1.0) {
            let (step, looks) = in_at_the_door(&one);
            let mut at = walked(&solid, step + looks * 1.2, step - looks * 1.6);

            for floor in 0..one.rooms() - 1 {
                // the foot of the flight first, then its head: sent
                // straight at the head from across the room a body walks
                // into the end wall and slides
                let (deep, _) = room(&one);
                let (from, to) = flight_along(&one, floor);
                let foot = place(
                    &one,
                    (deep - FLIGHT_OFF + 0.55, deep - FLIGHT_OFF + 0.55),
                    ((from + to) * 0.5, (from + to) * 0.5),
                    (one.inside_at(floor).min.y, one.inside_at(floor).min.y),
                )
                .min;

                at = walked(&solid, at, foot);
                at = walked(&solid, at, off_the_stair(&one, floor));

                let want = one.inside_at(floor + 1).min.y;

                assert!(
                    (at.y - want).abs() < 0.35,
                    "climbing out of floor {} of the cabin at {:?} ended at \
                     {:?}, and that floor's boards are at {:.2}",
                    floor,
                    one.at,
                    at,
                    want,
                );
            }
        }
    }

    #[test]
    fn every_cabin_is_walked_from_its_door_to_the_fire() {
        let solid = village::solid_flat(1.0);

        for one in built(1.0) {
            let (step, looks) = in_at_the_door(&one);
            let hearth = hearthside(&one);
            // through the opening first, then turn for the fire: a body
            // started in the doorway and sent diagonally slides along the
            // front wall and stops in the corner, which says nothing about
            // the room
            let inside = walked(&solid, step + looks * 1.2, step - looks * 1.6);
            // across the room by the door's own wall and only then
            // forward: sent at the hearth on the diagonal a body clips the
            // table's corner and stops there, which says nothing about
            // whether the fire can be got to
            // round the table and not through it. The table stands between
            // the door and the fire, so a body sent straight at the hearth
            // walks into it and stops, which says nothing about whether
            // the fire can be got to: this goes up the aisle between the
            // table and the flight, then across to the fire.
            let (deep, long) = room(&one);
            let aisle = (FLIGHT_WIDE + long * 0.5 - TABLE_LONG * 0.5) * 0.5;
            let by = |d: f32| place(&one, (d, d), (aisle, aisle), (inside.y, inside.y)).min;
            let mut got = walked(&solid, inside, by(deep - 1.3));

            got = walked(&solid, got, by(hearthside_deep(&one)));
            got = walked(&solid, got, hearth);
            let off = ((got - hearth) * vec3(1.0, 0.0, 1.0)).length();

            assert!(
                off < 1.0,
                "walking in at the door of the cabin at {:?} and crossing to its \
                 fire ended at {:?}, which is {:.2} from the {:?} it was sent to",
                one.at,
                got,
                off,
                hearth,
            );
        }
    }

    /// **In the room's own frame and not on the doorway's point.** Written
    /// as a box round [`village::doorway`] it passed with the fix taken
    /// out, because that point is on the wall's outer face: the box had no
    /// thickness and stood a wall away from anything that could be in the
    /// way. This one is the opening and the step inside it.
    #[test]
    fn nothing_in_a_cabin_stands_inside_its_door() {
        for one in built(1.0) {
            let (deep, _) = room(&one);
            let low = one.inside().min.y;
            let along = village::door_along(&one);
            let aside = village::DOORWAY_WIDE * 0.5;
            let step = place(
                &one,
                (deep - 0.9, deep),
                (along - aside, along + aside),
                (low, low + village::DOOR_HIGH),
            );

            for box_ in solid(&one) {
                assert!(
                    !box_.intersects(&step),
                    "the cabin at {:?} has something at {:?} standing in the \
                     way of its own door",
                    one.at,
                    box_.center(),
                );
            }
        }
    }

    /// **Nothing stands on the hole, and nothing stands on the landing.**
    /// A bed laid over the well is a lid on the way up, and one laid at
    /// the flight's head is a wall a step off the top tread.
    #[test]
    fn nothing_upstairs_stands_in_the_way_up() {
        for one in built(1.0) {
            for slab in 1..one.rooms() {
                let Some(well) = stairwell(&one, slab) else {
                    continue;
                };
                let room = one.inside_at(slab);
                let over = Aabb::new(
                    vec3(well.min.x, room.min.y, well.min.z),
                    vec3(well.max.x, room.max.y, well.max.z),
                );

                for box_ in solid_at(&one, slab) {
                    // the flight out of this room is allowed to stand in
                    // its own footprint, which is at the other end
                    assert!(
                        !box_.intersects(&over) || stair(&one, slab).contains(&box_),
                        "floor {} of the cabin at {:?} has something at {:?} \
                         standing over the way up",
                        slab,
                        one.at,
                        box_.center(),
                    );
                }
            }
        }
    }

    /// Spec 0359: every cabin's hearth holds the fire that is marched
    /// in it.
    ///
    /// **Asked of the engine rather than written down here.** The box a
    /// fire is drawn in comes out of how wide it burns and how much
    /// heat it gives, by blitzkit spec 0166, so whether a hearth is
    /// deep enough for its own fire is a thing only the engine can say.
    /// The cabins are not all the same size, since a short room gets a
    /// narrower hearth, so this asks it of each of them.
    #[test]
    fn every_hearth_holds_the_fire_that_is_marched_in_it() {
        for one in built(9.0) {
            let marched = blitzkit::renderer::flame::box_of(burns_wide(&one), 0.0, KILOWATTS);
            let at = burns(&one);
            let low = one.inside().min.y;
            let long = room(&one).1 * 0.5;
            let wide = hearth_wide(&one);
            // the hole the fire burns in: between the jambs, back to
            // the soot, and up to the head of the opening
            let firebox = place(
                &one,
                (0.0, HEARTH_DEEP),
                (long - wide * 0.5 + JAMB, long + wide * 0.5 - JAMB),
                (low, low + OPENING_HIGH),
            );
            let box_ = Aabb::new(
                at - vec3(marched.x, 0.0, marched.z),
                at + vec3(marched.x, marched.y * 2.0, marched.z),
            );

            assert!(
                firebox.contains_point(box_.min) && firebox.contains_point(box_.max),
                "the cabin at {:?} marches its fire in {:?} to {:?}, \
                 and its firebox runs {:?} to {:?}",
                one.at,
                box_.min,
                box_.max,
                firebox.min,
                firebox.max
            );
        }
    }

    #[test]
    fn every_room_keeps_its_lamp_inside_itself() {
        for one in built(1.0) {
            for floor in 0..one.rooms() {
                let lamp = village::lamp_in(&one, floor);
                let inside = one.inside_at(floor);

                assert!(
                    inside.contains_point(lamp),
                    "floor {} of the cabin at {:?} hangs its lamp at {:?}, \
                     and that room runs {:?} to {:?}",
                    floor,
                    one.at,
                    lamp,
                    inside.min,
                    inside.max,
                );
            }
        }
    }
}
