//! What is inside the village's barn. Spec 0278.
//!
//! The barn is the one building of the seven with no storey over its ground
//! floor, so it is the one room in the village open to its own eaves: five
//! and a half metres of air over fourteen of floor. Spec 0277 gave it
//! walls, a floor and a door, and left it empty.
//!
//! # The barn's own frame
//!
//! Everything in here is placed in three numbers: `deep`, out from the wall
//! the door is not in; `along`, from one end of that wall; and the height.
//! [`place`] turns those into a box in the village's own coordinates.
//!
//! **A frame and not an axis.** The barn faces along x and the six cabins
//! face along z, and the barn has been turned before. Written against x and
//! z directly, every number in this file would be wrong the day somebody
//! moves it, and wrong quietly: a loft an axis out is a loft hanging in the
//! middle of the room.

use crate::village::{self, door_along, place, room, Built};
use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How deep the hayloft reaches in from the far end.
pub const LOFT_DEEP: f32 = 4.6;

/// How high its floor is: a storey, as everywhere else in the village, so
/// the barn and the cabins read at the same scale.
pub const LOFT_UP: f32 = village::STOREY;

/// How thick its boards are.
pub const BOARD: f32 = 0.18;

/// A post, a partition and a ladder's stile are all this across.
pub const STICK: f32 = 0.12;

/// How high a stall's partition stands, and how far it reaches out.
pub const STALL_UP: f32 = 1.35;

/// How far a stall reaches out from the wall it backs onto.
pub const STALL_DEEP: f32 = 3.4;

/// About how wide one stall is, before they are fitted to the run left over.
pub const STALL_WIDE: f32 = 2.9;

/// A bale of hay, which is the one thing in here there are a lot of.
pub const BALE: Vec3 = vec3(0.95, 0.55, 0.62);

/// The barn, if the village has one.
///
/// It is the building with no render, per [`Built::open_to_the_roof`], and
/// that is the test rather than its size or where it falls in the list.
pub fn built(reaches: f32) -> Option<Built> {
    village::built(reaches)
        .into_iter()
        .find(|one| one.open_to_the_roof())
}

/// Which end of the room the loft stands over, as the two numbers along the
/// wall that it spans.
///
/// The end further from the door, so walking in you see the length of the
/// barn and the loft at the end of it, rather than the underside of its
/// boards a stride inside the doorway.
pub fn loft_end(one: &Built) -> (f32, f32) {
    let (_, long) = room(one);

    if door_along(one) > long * 0.5 {
        (0.0, LOFT_DEEP)
    } else {
        (long - LOFT_DEEP, long)
    }
}

/// The hayloft's floor.
pub fn loft(one: &Built) -> Aabb {
    let (deep, _) = room(one);
    let low = one.inside().min.y;

    place(
        one,
        (0.0, deep),
        loft_end(one),
        (low + LOFT_UP - BOARD, low + LOFT_UP),
    )
}

/// The two posts under its open edge.
pub fn posts(one: &Built) -> Vec<Aabb> {
    let (deep, _) = room(one);
    let end = loft_end(one);
    let edge = if end.0 > 0.0 { end.0 } else { end.1 };
    let low = one.inside().min.y;
    let at = if end.0 > 0.0 {
        edge + STICK
    } else {
        edge - STICK
    };

    (1..=2)
        .map(|n| {
            let out = deep * n as f32 / 3.0;

            place(
                one,
                (out - STICK, out + STICK),
                (at - STICK, at + STICK),
                (low, low + LOFT_UP - BOARD),
            )
        })
        .collect()
}

/// Where the stalls run along the back wall: the stretch the loft leaves.
pub fn stall_run(one: &Built) -> (f32, f32) {
    let (_, long) = room(one);
    let end = loft_end(one);

    if end.0 > 0.0 {
        (0.5, end.0 - 0.45)
    } else {
        (end.1 + 0.45, long - 0.5)
    }
}

/// The partitions between the stalls.
pub fn stalls(one: &Built) -> Vec<Aabb> {
    let run = stall_run(one);
    let low = one.inside().min.y;
    let how_many = (((run.1 - run.0) / STALL_WIDE).round() as usize).max(1);
    let step = (run.1 - run.0) / how_many as f32;

    (0..=how_many)
        .map(|n| {
            let at = run.0 + n as f32 * step;

            place(
                one,
                (0.0, STALL_DEEP),
                (at - STICK * 0.5, at + STICK * 0.5),
                (low, low + STALL_UP),
            )
        })
        .collect()
}

/// The feed trough behind them, against the wall itself.
pub fn manger(one: &Built) -> Aabb {
    let run = stall_run(one);
    let low = one.inside().min.y;

    place(one, (0.0, 0.7), run, (low + 0.62, low + 1.02))
}

/// The tie beams across the barn, over everything else in it.
///
/// Drawn to the walls rather than to the room, so each one goes into the
/// wall at both ends instead of stopping a finger short of it.
pub fn beams(one: &Built) -> Vec<Aabb> {
    let (deep, long) = room(one);
    let inside = one.inside();
    // **And clear of the loft, since spec 0283.** At 0.62 of the barn's
    // height their undersides are half a metre over the loft's boards,
    // which was a bar across the room at shin height and one you walked
    // straight through, the beams being no part of `solid`. That was right
    // while the loft was out of reach. Raised together rather than the one
    // that crosses it, because three beams in a row and a fourth out of
    // line is a mistake and not a roof.
    let clears = loft(one).max.y + crate::RADIUS * 2.0 + crate::walk::RIDES + 0.11;
    let high = (inside.min.y + (inside.max.y - inside.min.y) * 0.62).max(clears);
    let how_many = (long / 3.2).round().max(2.0) as usize;
    let step = long / how_many as f32;

    (1..how_many)
        .map(|n| {
            let at = n as f32 * step;

            place(
                one,
                (-village::WALL, deep + village::WALL),
                (at - 0.11, at + 0.11),
                (high - 0.11, high + 0.11),
            )
        })
        .collect()
}

/// The bales: a stack on the floor under the loft, and two on its edge,
/// which is what says the loft is a hayloft and not a shelf.
pub fn bales(one: &Built) -> Vec<Aabb> {
    let (deep, _) = room(one);
    let end = loft_end(one);
    let middle = (end.0 + end.1) * 0.5;
    let low = one.inside().min.y;
    let mut out = Vec::new();

    for row in 0..3 {
        for up in 0..2 {
            let at = middle + (row as f32 - 1.0) * (BALE.x + 0.14);
            let from = deep * 0.68 + up as f32 * 0.1;

            out.push(place(
                one,
                (from, from + BALE.z),
                (at - BALE.x * 0.5, at + BALE.x * 0.5),
                (low + up as f32 * BALE.y, low + (up + 1) as f32 * BALE.y),
            ));
        }
    }

    for n in 0..2 {
        let at = middle + (n as f32 - 0.5) * (BALE.x + 0.24);
        let from = deep * 0.5;

        out.push(place(
            one,
            (from, from + BALE.z),
            (at - BALE.x * 0.5, at + BALE.x * 0.5),
            (low + LOFT_UP, low + LOFT_UP + BALE.y),
        ));
    }

    out
}

/// How far out from the back wall the ladder stands.
pub const LADDER_DEEP: f32 = 0.85;

/// Where the ladder stands and which way you face to go up it: how far out
/// from the back wall, how far along, and which way along the loft is.
///
/// **One answer and not two.** The ladder is drawn from these and climbed
/// from these, and a ladder you can see in one place and climb in another
/// is worse than one you cannot climb at all.
fn ladder_at(one: &Built) -> (f32, f32, f32) {
    let (deep, _) = room(one);
    let end = loft_end(one);

    if end.0 > 0.0 {
        (deep - LADDER_DEEP, end.0 - 0.16, 1.0)
    } else {
        (deep - LADDER_DEEP, end.1 + 0.16, -1.0)
    }
}

/// The ladder to the loft: two stiles and the rungs between them.
pub fn ladder(one: &Built) -> Vec<Aabb> {
    let low = one.inside().min.y;
    let (out, at, _) = ladder_at(one);
    let mut pieces = Vec::new();

    for n in 0..2 {
        let stile = out + (n as f32 - 0.5) * 0.5;

        pieces.push(place(
            one,
            (stile - STICK * 0.5, stile + STICK * 0.5),
            (at - 0.05, at + 0.05),
            (low, low + LOFT_UP),
        ));
    }

    let rungs = (LOFT_UP / 0.32) as usize;

    for n in 1..rungs {
        let up = low + n as f32 * 0.32;

        pieces.push(place(
            one,
            (out - 0.25, out + 0.25),
            (at - 0.035, at + 0.035),
            (up - 0.035, up + 0.035),
        ));
    }

    pieces
}

/// The space you have hold of the ladder in, and the way you lean to go up.
///
/// **A ladder is not a stair and the step cannot climb one.**
/// `walk::over_a_step` probes ahead, lifts you to what it finds and then
/// carries you onto it. A rung is the right height over the one below, so
/// the probe finds it, but there is nothing to be carried onto: the next
/// rung is straight up and the carry walks you into the ladder, gains
/// nothing, and is refused. That is the whole of why the loft has been out
/// of reach since the barn was furnished.
///
/// So the ladder is its own verb. Inside this box, what you ask for along
/// `faces` is height instead of ground.
///
/// It runs a finger's width past the loft's boards, so that stepping off
/// the top the walk finds them under you rather than air, and it reaches
/// across the loft's lip, because at the head of a ladder your feet are at
/// the loft's level and your body is still a radius out from its edge.
pub fn ladder_hold(one: &Built) -> Hold {
    let low = one.inside().min.y;
    let (out, at, toward) = ladder_at(one);
    let flat = |l: f32| place(one, (out, out), (l, l), (low, low)).min;
    let faces = (flat(at + toward) - flat(at)).normalize_or_zero();
    let (behind, beyond) = (0.6, 0.75);
    let reach = place(
        one,
        (out - 0.55, out + 0.55),
        (at - toward * behind, at + toward * beyond),
        (low, low + LOFT_UP + crate::walk::RIDES),
    );

    Hold {
        faces,
        // the middle of the reach is this far past the ladder, the reach
        // being longer on the loft's side than on yours
        plane: (beyond - behind) * 0.5,
        boards: loft(one).max.y - reach.center().y,
        reach,
    }
}

/// Where you have hold of the barn's ladder, and what the two sides of it
/// are, since they are not the same thing.
pub struct Hold {
    /// The space it is climbed in.
    pub reach: Aabb,
    /// The way you lean to go up.
    pub faces: Vec3,
    /// The ladder's own plane, as a distance along `faces` from the middle
    /// of `reach`. Past it is the loft's side.
    pub plane: f32,
    /// The loft's boards, as a height from the middle of `reach`.
    pub boards: f32,
}

/// Where the barrels stand: inside the door and to one side of it, so they
/// are the first thing you see and not the first thing you walk into.
pub fn barrels(one: &Built) -> Vec<Vec3> {
    let (deep, long) = room(one);
    let door = door_along(one);
    let aside = if door > long * 0.5 { -1.0 } else { 1.0 };
    let low = one.inside().min.y;

    (0..2)
        .map(|n| {
            let at = door + aside * (2.1 + n as f32 * 1.05);
            let out = deep - 1.1 - (n % 2) as f32 * 0.95;
            let box_ = place(one, (out, out + 0.01), (at, at + 0.01), (low, low + 0.01));

            box_.min
        })
        .collect()
}

/// The lantern that hangs over the floor, and the rod it hangs on.
///
/// **A fitting round the light that is already there.** `village::lamps`
/// puts one in every building at 0.45 of its eaves, and in the barn that
/// was a bright patch on a far wall with nothing making it. The lantern is
/// built round that point rather than beside it, so there is no second
/// account of where the barn's light is.
pub fn lantern(one: &Built) -> (Aabb, Vec<Aabb>) {
    let beam = beams(one)
        .into_iter()
        .map(|b| b.center().y)
        .fold(f32::MAX, f32::min);

    lantern_at(village::lamp_in(one, 0), beam)
}

/// Where the loft's own lamp hangs.
///
/// **Because the loft is somewhere you go now.** The barn's lantern hangs
/// at 0.45 of its eaves, which is 2.7, and the loft's boards are at 2.95:
/// the one lamp in the building was under the floor of the room spec 0283
/// made reachable, so the first thing the ladder got you to was a black
/// box. Climbed and photographed, 2026-12-12.
pub fn loft_lamp(one: &Built) -> Vec3 {
    let floor = loft(one);

    vec3(
        floor.center().x,
        floor.max.y + (one.at.y + one.eaves - floor.max.y) * 0.55,
        floor.center().z,
    )
}

/// The loft's lantern, hung from the eaves rather than from a beam,
/// because every beam in this barn is under the loft.
pub fn loft_lantern(one: &Built) -> (Aabb, Vec<Aabb>) {
    lantern_at(loft_lamp(one), one.at.y + one.eaves)
}

/// A lantern: a lit body, and the iron that makes it one.
fn lantern_at(at: Vec3, hangs_from: f32) -> (Aabb, Vec<Aabb>) {
    let body = Aabb::from_center_size(at, vec3(0.26, 0.38, 0.26));
    let beam = hangs_from;
    let wide = body.size().x + 0.1;
    let mut iron = vec![
        // the rod it hangs on
        Aabb::from_center_size(
            vec3(at.x, (body.max.y + beam) * 0.5, at.z),
            vec3(0.05, beam - body.max.y, 0.05),
        ),
        // a cap over it, which is what throws the light down
        Aabb::from_center_size(vec3(at.x, body.max.y + 0.035, at.z), vec3(wide, 0.07, wide)),
        // and a tray under it
        Aabb::from_center_size(vec3(at.x, body.min.y - 0.03, at.z), vec3(wide, 0.06, wide)),
    ];

    // four corner stiles, which are what make it a lantern rather than a
    // lit block with a lid on
    for across in [-1.0f32, 1.0] {
        for along in [-1.0f32, 1.0] {
            iron.push(Aabb::from_center_size(
                vec3(
                    at.x + across * body.size().x * 0.5,
                    at.y,
                    at.z + along * body.size().z * 0.5,
                ),
                vec3(0.04, body.size().y, 0.04),
            ));
        }
    }

    (body, iron)
}

/// What stops you in here.
///
/// The beams are not in it. They are over your head wherever you can
/// stand, which `tests::the_loft_has_headroom` holds for the loft and
/// three metres of air holds for the floor, and a box nobody can reach
/// only costs the walk the time to miss it.
pub fn solid(one: &Built) -> Vec<Aabb> {
    let mut out = vec![loft(one), manger(one)];

    out.extend(posts(one));
    out.extend(stalls(one));
    // **The ones on the loft's edge too, since spec 0283.** They were kept
    // out while the loft was out of reach, on the same argument as the
    // beams: a box nobody can get to only costs the walk the time to miss
    // it. There is a ladder up there now, and a bale you walk through is a
    // bale that is not there.
    out.extend(bales(one));
    out.extend(ladder(one));

    // **`cellar::BARREL` and not a second number.** A cask in a barn and a
    // cask in a cellar are the same object, and two of them written down
    // separately come apart the first time one is changed.
    for at in barrels(one) {
        let size = crate::cellar::BARREL;

        out.push(Aabb::from_center_size(at + Vec3::Y * size.y * 0.5, size));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0283: the ladder is a way up and not a picture of one.
    ///
    /// The loft has been drawn, floored, stacked with bales and out of
    /// reach since the barn was furnished in spec 0278.
    ///
    /// This drives the game's own loop and not `walk`: the ladder is
    /// handled before the walk and instead of it, so a test that called
    /// `walk` would be testing the thing that cannot do this.
    #[test]
    fn the_ladder_is_climbed_to_the_loft() {
        let reaches = 9.0;
        let one = built(reaches).unwrap();
        let faces = ladder_hold(&one).faces;
        let (out, along, toward) = ladder_at(&one);
        let low = one.inside().min.y;
        let (origin, turn) = crate::world::riding(village::at(reaches));
        let flat_of = |world: Vec3| village::at(reaches) + turn.inverse() * (world - origin);
        let solid = village::solid_turned(reaches);
        let step = 1.0 / 60.0;

        // against the ladder, on the floor, facing the loft
        let hold = (along - toward * 0.5, along - toward * 0.5);
        let mut at = village::carries(reaches, place(&one, (out, out), hold, (low, low)).min);
        let wish = turn * faces * crate::SPEED;
        let mut falling = 0.0;

        for _ in 0..(6.0 / step) as u32 {
            if let Some(next) = village::on_a_ladder(reaches, at, wish, step) {
                at = next;
                falling = 0.0;
            } else {
                let (next, fell) = crate::world::walked(at, wish, falling, step, &solid, true);

                at = next;
                falling = fell;
            }
        }

        let ended = flat_of(at);
        let floor = loft(&one);

        assert!(
            ended.y > low + LOFT_UP - 0.15,
            "climbing the barn's ladder ended at {:?}, and the loft's boards are at {}",
            ended,
            low + LOFT_UP
        );
        assert!(
            ended.x > floor.min.x
                && ended.x < floor.max.x
                && ended.z > floor.min.z
                && ended.z < floor.max.z,
            "climbing the barn's ladder ended at {:?}, which is at the loft's \
             height but not over its boards, {:?} to {:?}",
            ended,
            floor.min,
            floor.max
        );
    }

    /// Spec 0283: you can stand up on the loft.
    ///
    /// The tie beams sat at 0.62 of the barn's height, which put their
    /// undersides half a metre over the loft's boards. From up there that
    /// is a bar across the room at shin height, and one you walk straight
    /// through, since the beams are no part of `solid`. Both were right
    /// while the loft was out of reach.
    ///
    /// Only what is clear of the boards. The bales stand on them, and a
    /// thing on the floor is not the ceiling being low.
    #[test]
    fn the_loft_has_headroom() {
        let one = built(9.0).unwrap();
        let floor = loft(&one);
        let head = Aabb::new(
            vec3(floor.min.x, floor.max.y + 0.05, floor.min.z),
            vec3(floor.max.x, floor.max.y + crate::RADIUS * 2.0, floor.max.z),
        );
        let beams = beams(&one).into_iter().map(|b| ("a beam", b));
        let posts = posts(&one).into_iter().map(|b| ("a post", b));
        let shell = village::shell(&one)
            .into_iter()
            .map(|(_, b)| ("the shell", b));

        for (what, box_) in beams.chain(posts).chain(shell) {
            assert!(
                !box_.intersects(&head) || box_.min.y <= floor.max.y + 0.05,
                "{} at {:?} is in the head of anybody standing on the barn's loft",
                what,
                box_.center()
            );
        }
    }

    /// Spec 0283: the back of the ladder is the loft and not the ladder.
    ///
    /// The reach runs over the loft's lip, because the last of a climb is
    /// a carry across it. Below the boards that same ground is the loft's
    /// own floor with the barn under it, and read as ladder a body
    /// standing behind the ladder and asked to go forward rose into the
    /// underside of the boards. Jake, from a clip: *trying the ladder from
    /// the other side is a jerky experience*.
    #[test]
    fn nothing_climbs_the_back_of_the_ladder() {
        let reaches = 9.0;
        let one = built(reaches).unwrap();
        let faces = ladder_hold(&one).faces;
        let (out, along, toward) = ladder_at(&one);
        let low = one.inside().min.y;
        let (origin, turn) = crate::world::riding(village::at(reaches));
        let flat_of = |world: Vec3| village::at(reaches) + turn.inverse() * (world - origin);
        let floor = loft(&one);

        // behind it, under the loft, walking further under the loft
        let behind = (along + toward * 0.5, along + toward * 0.5);
        let from = village::carries(reaches, place(&one, (out, out), behind, (low, low)).min);
        let ended = flat_of(drove(reaches, from, turn * faces * crate::SPEED, 3.0));

        assert!(
            ended.y < low + 0.2,
            "walking under the barn's loft behind its ladder ended at {:?}, \
             which is off the floor",
            ended
        );

        // and off the loft's edge backwards, which must not go through it
        let lip = (along + toward * 0.5, along + toward * 0.5);
        let from = village::carries(
            reaches,
            place(&one, (out, out), lip, (floor.max.y, floor.max.y)).min,
        );
        let ended = flat_of(drove(reaches, from, turn * faces * crate::SPEED, 3.0));

        assert!(
            ended.y > floor.max.y - 0.2,
            "walking across the barn's loft from the head of its ladder ended \
             at {:?}, and its boards are at {}",
            ended,
            floor.max.y
        );
    }

    /// Drive the game's own loop, which is the ladder and then the walk.
    fn drove(reaches: f32, from: Vec3, wish: Vec3, seconds: f32) -> Vec3 {
        let solid = village::solid_turned(reaches);
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            if let Some(next) = village::on_a_ladder(reaches, at, wish, step) {
                at = next;
                falling = 0.0;
            } else {
                let (next, fell) = crate::world::walked(at, wish, falling, step, &solid, true);

                at = next;
                falling = fell;
            }
        }

        at
    }

    /// Nothing of the barn stands in the head of the ladder.
    ///
    /// `village::on_a_ladder` carries you off the top rather than walking
    /// you off it, because at a ladder's head your feet are at the loft's
    /// level and your body is still a radius out from its edge. A carry
    /// goes through whatever is in the way, so this says there is nothing.
    ///
    /// Over the boards and not from them: the loft's own floor is what you
    /// are being carried onto, and a box that touches it counts as meeting
    /// it.
    #[test]
    fn the_head_of_the_ladder_is_clear() {
        let reaches = 9.0;
        let one = built(reaches).unwrap();
        let hold = ladder_hold(&one).reach;
        let low = one.inside().min.y;
        let head = Aabb::new(
            vec3(hold.min.x, low + LOFT_UP + 0.01, hold.min.z),
            vec3(hold.max.x, low + LOFT_UP + crate::RADIUS * 2.0, hold.max.z),
        );

        for box_ in solid(&one) {
            assert!(
                !box_.intersects(&head),
                "the barn has something at {:?} in the head of its ladder",
                box_.center()
            );
        }
    }

    /// Drive a body of the game's own size from one place to another, the
    /// way `spa::tests::walked` does, and say where it ended up.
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

    /// Spec 0278: the barn is one room you get about in, and the loft is
    /// over your head rather than in your way.
    ///
    /// The walk is the test and not the measurements, per the arcade's own
    /// rule: the pool's steps had four legal rises and were one solid block.
    #[test]
    fn the_barn_is_crossed_from_the_door_to_under_the_loft() {
        let reaches = 9.0;
        let solid = crate::village::solid_flat(reaches);
        let one = built(reaches).expect("the village has a barn");
        let (deep, _) = room(&one);
        let low = one.inside().min.y;
        let end = loft_end(&one);
        let under = place(
            &one,
            (deep * 0.3, deep * 0.3),
            ((end.0 + end.1) * 0.5, (end.0 + end.1) * 0.5),
            (low, low),
        )
        .min;
        let door = crate::village::doorway(&one);
        let looks = crate::village::looks(one.faces);
        let step = vec3(door.x, low + 0.5, door.z);
        let got = walked(
            &solid,
            walked(&solid, step + looks * 1.2, step - looks * 1.5),
            under,
        );

        assert!(
            got.distance(under + Vec3::Y * (got.y - under.y)) < 1.0,
            "walking from the barn's door to under its loft ended at {:?}, wanting {:?}",
            got,
            under
        );
        assert!(
            got.y < low + LOFT_UP,
            "the walk ended on top of the loft at {:?}, so the loft is not over your head",
            got
        );
    }

    /// Spec 0278: a stall has a partition you cannot walk through.
    #[test]
    fn a_stall_keeps_what_is_in_the_next_one() {
        let reaches = 9.0;
        let solid = crate::village::solid_flat(reaches);
        let one = built(reaches).expect("the village has a barn");
        let low = one.inside().min.y;
        let run = stall_run(&one);
        let how_many = (((run.1 - run.0) / STALL_WIDE).round() as usize).max(1);
        let step = (run.1 - run.0) / how_many as f32;
        let middle = |n: usize| {
            place(
                &one,
                (STALL_DEEP * 0.4, STALL_DEEP * 0.4),
                (
                    run.0 + (n as f32 + 0.5) * step,
                    run.0 + (n as f32 + 0.5) * step,
                ),
                (low, low),
            )
            .min
        };

        assert!(how_many >= 2, "the barn has {} stall, not stalls", how_many);

        let got = walked(&solid, middle(0) + Vec3::Y * 0.5, middle(1));
        let crossed = place(
            &one,
            (0.0, STALL_DEEP),
            (run.0 + step - 0.2, run.0 + step + 0.2),
            (low, low + STALL_UP),
        );

        assert!(
            !crossed.contains_point(got) && got.distance(middle(1)) > 0.6,
            "a body walked out of one stall and into the next, ending at {:?}",
            got
        );
    }
}
