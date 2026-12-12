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
//! of it, a dresser against one end and a settle against the other.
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

/// The settle against the other: how deep, how high at the back, how long.
pub const SETTLE: Vec3 = vec3(0.5, 1.1, 1.5);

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
    let (deep, long) = room(one);
    let bench = deep * 0.55 - BENCH_OUT - BENCH_WIDE * 0.5;
    let at = (HEARTH_DEEP + bench) * 0.5;

    place(
        one,
        (at, at),
        (long * 0.5, long * 0.5),
        (one.inside().min.y, one.inside().min.y),
    )
    .min
}

/// Where one of the fire's flames stands, given how far across the middle
/// it is and how high it has reached this instant.
///
/// The three flames themselves come from [`crate::cellar::flames`], which
/// is the hall's fire as well as this one.
pub fn flame_at(one: &Built, across: f32, high: f32) -> Vec3 {
    let low = one.inside().min.y;
    let middle = room(one).1 * 0.5 + across;

    place(
        one,
        (0.33, 0.33),
        (middle, middle),
        (low + 0.1 + high * 0.5, low + 0.1 + high * 0.5),
    )
    .min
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

/// The dresser against one end wall: a case with three shelves showing.
pub fn dresser(one: &Built) -> Vec<(Aabb, Hewn)> {
    let (deep, _) = room(one);
    let low = one.inside().min.y;
    let from = deep * 0.22;
    let mut out = vec![(
        place(
            one,
            (from, from + DRESSER.z),
            (0.0, DRESSER.x),
            (low, low + DRESSER.y),
        ),
        Hewn::Wood,
    )];

    for shelf in 1..4 {
        let up = low + 0.55 + shelf as f32 * 0.42;

        out.push((
            place(
                one,
                (from + 0.05, from + DRESSER.z - 0.05),
                (DRESSER.x, DRESSER.x + 0.06),
                (up, up + 0.04),
            ),
            Hewn::Dark,
        ));
    }

    out
}

/// The settle against the other: a seat, a back and two ends.
pub fn settle(one: &Built) -> Vec<Aabb> {
    let (deep, long) = room(one);
    let low = one.inside().min.y;
    let from = deep * 0.26;
    let (near, far) = (long - SETTLE.x, long);
    let mut out = vec![
        place(
            one,
            (from, from + SETTLE.z),
            (near, far),
            (low + BENCH_UP - 0.06, low + BENCH_UP),
        ),
        place(
            one,
            (from, from + SETTLE.z),
            (far - 0.08, far),
            (low, low + SETTLE.y),
        ),
    ];

    for end in [from, from + SETTLE.z - 0.07] {
        out.push(place(
            one,
            (end, end + 0.07),
            (near, far),
            (low, low + BENCH_UP),
        ));
    }

    out
}

/// How high the skirting round the room stands, and how far it comes out
/// from the wall.
pub const SKIRTING_UP: f32 = 0.16;
pub const SKIRTING_OUT: f32 = 0.035;

/// The skirting: four strips round the foot of the walls, with the two
/// along the room's length run full and the two across fitted between
/// them, the way the walls themselves are.
///
/// **A wall with nothing on it is one slab.** These rooms are between five
/// and eight metres of flat render, and at this size the only thing that
/// says where the floor stops is a change of colour.
pub fn skirting(one: &Built) -> Vec<Aabb> {
    let (deep, long) = room(one);
    let low = one.inside().min.y;
    let up = (low, low + SKIRTING_UP);
    let o = SKIRTING_OUT;

    vec![
        place(one, (0.0, o), (0.0, long), up),
        place(one, (deep - o, deep), (0.0, long), up),
        place(one, (o, deep - o), (0.0, o), up),
        place(one, (o, deep - o), (long - o, long), up),
    ]
}

/// What a piece of the room is made of, so the drawing does not have to
/// guess from its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hewn {
    Stone,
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
    out.extend(settle(one));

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

#[cfg(test)]
mod tests {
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
            let got = walked(&solid, inside, hearth);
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

    #[test]
    fn every_cabins_lamp_is_in_the_room_you_can_stand_in() {
        for one in built(1.0) {
            let lamp = village::lamp_in(&one);
            let inside = one.inside();

            assert!(
                inside.contains_point(lamp),
                "the cabin at {:?} hangs its lamp at {:?}, and the one room \
                 of it you can be in runs {:?} to {:?}",
                one.at,
                lamp,
                inside.min,
                inside.max,
            );
        }
    }
}
