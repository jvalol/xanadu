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
    // **Under the eaves, where a tie beam goes.** They were at 0.62 of the
    // barn's height, which put their undersides half a metre over the
    // loft's boards: a bar across the room at shin height, and one you
    // walked straight through, the beams being no part of `solid`. That
    // was right while the loft was out of reach, and spec 0283 raised them
    // just enough to stand under. Spec 0284 wants room up there to hang a
    // lantern and to put a hay door and its hoist in the wall, and a tie
    // beam a hand under the wall plate is where one belongs anyway.
    //
    // Raised together rather than the one that crosses the loft, because
    // three beams in a row and a fourth out of line is a mistake and not a
    // roof.
    //
    // **Three requirements and the highest wins**, each saying its own
    // number, because they are three questions that happen to have close
    // answers: where a tie beam goes, what a body standing on the loft
    // needs, and what the hoist needs. The hoist's and the body's came out
    // 0.01 and 0.03 apart from the eaves' at one point, which is exactly
    // when two of them written as one start to drift.
    let stands = loft(one).max.y + crate::RADIUS * 2.0 + crate::walk::RIDES + 0.11;
    let hoists = hoist(one)
        .0
        .iter()
        .map(|b| b.max.y + 0.11)
        .fold(f32::MIN, f32::max);
    let high = (inside.max.y - 0.45).max(stands).max(hoists);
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

    // **At the loft's open edge, and not in the middle of it.** They sat
    // at half the barn's depth, which is where spec 0284 put the hay door,
    // and in the lane anybody crossing the loft walks down. The edge is
    // where they say what they are for: seen from the barn's floor, over
    // the lip.
    let (_, lip) = loft_wall(one);
    let into = inward(one);
    let edge = (loft_end(one).1 - loft_end(one).0) - BALE.z;

    for n in 0..2 {
        let from = hay_door_deep(one) + 1.6 + n as f32 * (BALE.x + 0.16);

        out.push(on_the_loft(
            one,
            (from, from + BALE.x),
            (lip + into * edge, lip + into * (edge + BALE.z)),
            (0.0, BALE.y),
        ));
    }

    out
}

/// The loft's own frame: `deep` and `along` as [`village::place`] reads
/// them, and `up` from the boards rather than from the barn's floor.
///
/// Everything up here is placed against the boards, so the boards are the
/// datum. Written off the barn's own floor each item carries `LOFT_UP` and
/// the boards' thickness with it, and the day either moves the loft's
/// furniture stays where it was.
fn on_the_loft(one: &Built, deep: (f32, f32), along: (f32, f32), up: (f32, f32)) -> Aabb {
    let boards = loft(one).max.y;

    place(one, deep, along, (boards + up.0, boards + up.1))
}

/// How wide and how high the hay door is.
pub const HAY_DOOR_WIDE: f32 = 1.8;
pub const HAY_DOOR_HIGH: f32 = 1.9;

/// Where the hay door is, along the wall the loft backs on to.
///
/// The middle of it, which is the middle of the loft: a hay door is what a
/// loft is for, and the hay goes up through it and is forked either way.
pub fn hay_door_deep(one: &Built) -> f32 {
    room(one).0 * 0.5
}

/// Which way the wall the loft backs on to faces, and how far along the
/// loft's `along` runs from it.
///
/// Read off [`village::place`] rather than written down, since `place` is
/// the one thing in here that knows which world axis a room's `along` is.
fn loft_wall(one: &Built) -> (Vec3, f32) {
    let foot = |l: f32| place(one, (0.0, 0.0), (l, l), (0.0, 0.0)).min;
    let along = (foot(1.0) - foot(0.0)).normalize_or_zero();
    let end = loft_end(one);

    if end.0 > 0.0 {
        (along, end.1)
    } else {
        (-along, end.0)
    }
}

/// The hay door: the hole in the wall the loft backs on to, which is how
/// the hay gets up here and the only daylight the loft has.
///
/// `None` for everything that is not the barn, so [`village::openings`]
/// can ask every building without knowing which is which.
pub fn hay_door(one: &Built) -> Option<village::Opening> {
    // the barn is the one building with no storey over it and the one with
    // a loft, which is the same fact
    if !one.open_to_the_roof() {
        return None;
    }

    let (looks, at) = loft_wall(one);
    let deep = hay_door_deep(one);
    let boards = loft(one).max.y;
    // on the wall's outer face, the way `village::doorway` puts the door's
    let middle = place(one, (deep, deep), (at, at), (boards, boards)).min + looks * village::WALL;

    Some(village::Opening {
        kind: village::Hole::Door,
        looks,
        middle,
        wide: HAY_DOOR_WIDE,
        // **Off the boards and not off the barn's floor.** It is a door you
        // walk out of, so its foot is the floor you walk on, and up here
        // that is the loft.
        low: boards,
        high: boards + HAY_DOOR_HIGH,
    })
}

/// Which way is into the loft from the wall it backs on to, as a sign on
/// its `along`.
fn inward(one: &Built) -> f32 {
    if loft_wall(one).1 > 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Its two leaves, swung in and standing against the loft's own floor, and
/// the iron they hang on.
///
/// Open, because a shut hay door is a dark loft and a wall with a seam in
/// it. Swung in rather than out: out they would hang over the yard off
/// nothing, and the hoist beam is in the way of them.
pub fn hay_leaves(one: &Built) -> (Vec<Aabb>, Vec<Aabb>) {
    let deep = hay_door_deep(one);
    let (_, at) = loft_wall(one);
    let swing = inward(one);
    let leaf = HAY_DOOR_WIDE * 0.5;
    let mut wood = Vec::new();
    let mut iron = Vec::new();

    for side in [-1.0f32, 1.0] {
        let hinge = deep + side * leaf;
        let face = hinge - side * 0.03;

        wood.push(on_the_loft(
            one,
            (face - 0.03, face + 0.03),
            (at, at + swing * leaf),
            (0.0, HAY_DOOR_HIGH),
        ));

        for up in [0.25f32, HAY_DOOR_HIGH - 0.25] {
            iron.push(on_the_loft(
                one,
                (hinge - 0.07, hinge + 0.07),
                (at, at + swing * 0.22),
                (up - 0.035, up + 0.035),
            ));
        }
    }

    (wood, iron)
}

/// The hoist: the beam the hay comes up on, and the hook on the end of it.
///
/// It goes through the wall over the door and out into the air, which is
/// what a hoist beam does and is the only part of any of this you can see
/// from the street.
pub fn hoist(one: &Built) -> (Vec<Aabb>, Vec<Aabb>) {
    let deep = hay_door_deep(one);
    let (_, at) = loft_wall(one);
    let into = inward(one);
    let up = HAY_DOOR_HIGH + 0.17;
    let out = at - into * 1.3;
    let timber = vec![on_the_loft(
        one,
        (deep - 0.11, deep + 0.11),
        // **Through the wall and barely past it.** A hoist beam is part of
        // the gable's frame, not of the room, and both the other lengths
        // tried read as something else from inside: at a metre and a half
        // its end hung in the air over the lane with a dark wedge under it,
        // like a chute, and run the length of the loft it became a girder
        // across the room a hand under the ceiling. What you want from in
        // here is the end of it over the door.
        (out, at + into * 0.3),
        (up - 0.11, up + 0.11),
    )];
    let eye = at - into * 1.05;
    let iron = vec![
        // the eye under the beam's end
        on_the_loft(
            one,
            (deep - 0.035, deep + 0.035),
            (eye - 0.035, eye + 0.035),
            (up - 0.34, up - 0.11),
        ),
        // and the hook on it
        on_the_loft(
            one,
            (deep - 0.025, deep + 0.025),
            (eye - 0.12, eye + 0.025),
            (up - 0.4, up - 0.34),
        ),
        on_the_loft(
            one,
            (deep - 0.025, deep + 0.025),
            (eye - 0.12, eye - 0.07),
            (up - 0.4, up - 0.24),
        ),
    ];

    (timber, iron)
}

/// A heap of loose hay.
///
/// **A coarse wheel was not enough, and the reason written here before was
/// wrong.** It said an angular silhouette is most of what says loose, so
/// eleven facets round and five up would do it. They did not: `turned`
/// finishes with `compute_normals`, which averages a face's normal into
/// every corner it touches, and averaged across a closed wheel that is a
/// smooth dome however few facets it has. Jake asked what the round things
/// were supposed to be.
///
/// Two things fix it. Every facet gets one normal of its own, which is why
/// this builds its vertices rather than calling `turned`: four corners a
/// face, no sharing, so each face catches the light on its own and the
/// shape reads as a crumple. And the waist wanders with the angle as well
/// as the height, because a surface of revolution is a dome no matter how
/// it is lit; it only ever wanders inward, so the heap stays inside the
/// box it is given and the loft's arithmetic does not move.
/// How fat a heap of hay is at a given angle and height, as a fraction of
/// the box it fills.
///
/// The waist wanders with the angle as well as the height, and only ever
/// inward, so the heap stays inside its box. Sharp narrow valleys rather
/// than gentle waves, because what the silhouette wants is notches
/// between clumps and not a wobble.
///
/// Named here because the stalks have to find the skin to stand out of
/// it, and a stalk rooted by a second guess at where the skin is stands
/// in the air beside the heap.
pub const HAY_ROUND: usize = 34;
pub const HAY_UP: usize = 16;

/// How wide a heap is taken to be when the straw on it is sized.
///
/// The mesh is a unit thing scaled to each heap's own box, so a length
/// measured on it is a share and not a distance. The heaps run from a
/// metre and a third to a bit over two, and one number for all of them
/// puts the stems within a third of life size on the widest and on the
/// narrowest, which is closer than anyone can tell with no two of them in
/// the same glance.
pub const HAY_ACROSS: f32 = 1.9;

pub fn hay_waist(round: f32, v: f32) -> f32 {
    let notch = |x: f32| (0.5 + 0.5 * x.sin()).powf(0.4);
    let wander = 1.0
        - 0.3 * notch(round * 3.0 + v * 2.2)
        - 0.18 * notch(round * 7.0 - v * 5.0)
        - 0.08 * notch(round * 13.0 + v * 9.0);

    (1.0 - v.powi(4)).powf(0.42) * wander
}

/// How far from the axis the heap's *drawn* skin stands, which is not
/// where `hay_waist` says it is.
///
/// The mesh is `HAY_ROUND` flat facets round, and a chord cuts inside the
/// curve it was sampled from, deepest where the curve bulges between two
/// samples. The stalks are a hair's thickness and a hand's length, so the
/// difference is most of what shows of one: rooted against the curve they
/// hang in the air beside the heap, and rooted far enough inside the
/// curve to be safe they never come out.
pub fn hay_skin(round: f32, v: f32) -> f32 {
    let step = std::f32::consts::TAU / HAY_ROUND as f32;
    let n = (round / step).floor();
    let at = |k: f32| {
        let angle = k * step;

        glam::vec2(angle.cos(), angle.sin()) * hay_waist(angle, v) * 0.5
    };
    let (near, far) = (at(n), at(n + 1.0));
    let along = far - near;
    let u = glam::vec2(round.cos(), round.sin());
    let cross = |a: glam::Vec2, b: glam::Vec2| a.x * b.y - a.y * b.x;
    let under = cross(u, along);

    if under.abs() < 1e-6 {
        hay_waist(round, v) * 0.5
    } else {
        (cross(near, far) / under).abs()
    }
}

pub fn hay_mesh() -> blitzkit::mesh::MeshData {
    let point = |u: f32, v: f32| {
        let round = -u * std::f32::consts::TAU;
        let waist = hay_waist(round, v);

        vec3(
            round.cos() * waist * 0.5,
            v - 0.5,
            round.sin() * waist * 0.5,
        )
    };
    let at = |i: usize, j: usize| point(i as f32 / HAY_ROUND as f32, j as f32 / HAY_UP as f32);
    // **How far the straw has actually travelled, and not how far round
    // the parameter has.** The waist wanders in sharp valleys, so a step
    // of the same angle covers two or three times the distance on one
    // side of a heap as on another; laid out by angle the picture is
    // squeezed where the surface folds and stretched where it does not,
    // and the first build came back in pale rectangles the size of a
    // facet, the sampler reading a picture with no detail left in it
    // wherever the texels ran together. Measured along the surface the
    // stems come out the same size everywhere, which is also most of what
    // makes them stems.
    let run_up = |from: usize, step: &dyn Fn(usize) -> glam::Vec3| {
        (0..=from)
            .scan(0.0, |run, n| {
                let was = *run;

                if n < from {
                    *run += step(n).length();
                }

                Some(was)
            })
            .collect::<Vec<f32>>()
    };
    // **A share of the ring it is on, carried on the widest ring's own
    // length.** Two distortions live here and only one of them can be
    // taken out. Within a ring the waist's valleys make a step of the
    // same angle cover two or three times the distance on one side as on
    // another, and laid out by angle the stems came out long and thin
    // where the surface folds in and short and fat where it stands out.
    // Between rings the heap narrows toward its crown, which no flat
    // picture laid on a dome gets away from: laid out by angle that one
    // showed as the stems all pointing at the top, a thatched cone rather
    // than a heap. It is a globe's problem and this takes the globe's
    // answer, which is to let the stems crowd at the pole.
    let round_at: Vec<Vec<f32>> = (0..=HAY_UP)
        .map(|j| run_up(HAY_ROUND, &|i| at(i + 1, j) - at(i, j)))
        .collect();
    let widest = round_at
        .iter()
        .map(|ring| ring[HAY_ROUND])
        .fold(0.0f32, f32::max);
    let round_at: Vec<Vec<f32>> = round_at
        .iter()
        .map(|ring| {
            let round = ring[HAY_ROUND].max(1e-6);

            ring.iter().map(|at| at / round * widest).collect()
        })
        .collect();
    let up_at: Vec<Vec<f32>> = (0..=HAY_ROUND)
        .map(|i| run_up(HAY_UP, &|j| at(i, j + 1) - at(i, j)))
        .collect();
    // **One normal a corner, averaged off the faces round it, and not one
    // a facet.** Flat facets were right from spec 0284 until the straw
    // went on in 0287: a heap with nothing on it reads as a smooth dome
    // however many facets it has, so each one had to catch the light on
    // its own to be seen at all. Now the stems do that, and what the
    // facets add on top is a shading step at every edge, which is the
    // polygonal look Jake named. The silhouette stays angular, as a
    // heap's is.
    let face = |i: usize, j: usize| {
        let (a, b, c) = (at(i, j), at(i + 1, j), at(i, j + 1));

        ((b - a).cross(c - a)).normalize_or_zero()
    };
    let corner = |i: usize, j: usize| {
        let round = |i: usize| (i + HAY_ROUND) % HAY_ROUND;
        let mut sum = glam::Vec3::ZERO;

        for (di, dj) in [(0isize, 0isize), (-1, 0), (0, -1), (-1, -1)] {
            let j = j as isize + dj;

            if j < 0 || j >= HAY_UP as isize {
                continue;
            }

            sum += face(
                round((i as isize + di + HAY_ROUND as isize) as usize),
                j as usize,
            );
        }

        sum.normalize_or_zero()
    };
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for i in 0..HAY_ROUND {
        for j in 0..HAY_UP {
            let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let base = vertices.len() as u32;

            let skin = |i: usize, j: usize| {
                [
                    round_at[j][i] * HAY_ACROSS / crate::carpet::STRAW_METRES,
                    up_at[i][j] * HAY_ACROSS / crate::carpet::STRAW_METRES,
                ]
            };

            for ((at, uv), normal) in corners
                .iter()
                .copied()
                .zip([
                    skin(i, j),
                    skin(i + 1, j),
                    skin(i + 1, j + 1),
                    skin(i, j + 1),
                ])
                .zip([
                    corner(i, j),
                    corner(i + 1, j),
                    corner(i + 1, j + 1),
                    corner(i, j + 1),
                ])
            {
                vertices.push(blitzkit::mesh::Vertex::new(
                    at.to_array(),
                    normal.to_array(),
                    uv,
                ));
            }

            // the same winding `MeshData::surface` takes, u into v
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// Where the hay lies: heaped against the wall the loft backs on to, in a
/// drift of mounds rather than one.
///
/// **A drift and not a heap.** One dome the length of the wall is a hill
/// and reads as landscape; five that overlap read as something forked off
/// a cart by hand, which is what it is.
///
/// The lane down the middle of the loft is left clear, and so is the stand
/// in front of the hay door: everything here keeps to the first two metres
/// of the wall, and the ladder's end of the loft is bare, because that is
/// where you arrive.
pub fn hay(one: &Built) -> Vec<(Aabb, f32)> {
    let into = inward(one);
    let (_, at) = loft_wall(one);
    let door = hay_door_deep(one);

    // and each turned a different way about its own axis, so the facets of
    // one do not line up with its neighbour's: five copies of one wheel at
    // one angle is a row of the same thing
    [
        (0.3, 2.5, 0.1, 2.3, 0.94, 0.0),
        (1.85, 3.8, 0.1, 1.8, 0.74, 0.9),
        (3.2, 4.6, 0.15, 1.35, 0.55, 1.7),
        (door + 1.1, door + 3.25, 0.1, 2.3, 0.86, 0.4),
        (door + 2.6, door + 4.05, 0.15, 1.6, 0.62, 2.3),
    ]
    .iter()
    .map(|(from, to, near, far, up, spin)| {
        (
            on_the_loft(
                one,
                (*from, *to),
                (at + into * near, at + into * far),
                (0.0, *up),
            ),
            *spin,
        )
    })
    .collect()
}

/// How many stray stalks stand out of a heap, how long they are and how
/// fine.
///
/// **A faceted lump the colour of straw is a boulder the colour of
/// straw.** Shading and silhouette got the heaps as far as loose stuff,
/// and what they could not say is which loose stuff. Hay is the material
/// that will not lie down: the thing you recognise across a barn is the
/// few stems standing out of the pile, which no amount of work on the
/// pile itself will give you.
///
/// **A dozen long ones are quills.** The first pass put fourteen a heap
/// at a hand and a half long, and what came back was a hedgehog: you can
/// count them, which means they are objects and not texture. Loose hay is
/// a great many short wisps, so there are nearly fifty a heap now at half
/// the length and two thirds the thickness.
///
/// They root against `hay_skin` and not `hay_waist`, which is the whole
/// reason that function exists: at this length the difference between the
/// curve and the chord drawn from it is most of what shows of a stalk.
pub const STALKS: usize = 64;
pub const STALK_LONG: f32 = 0.21;
pub const STALK_FINE: f32 = 0.0032;

/// Each stray stalk's middle, and the whole vector from its root to its tip.
pub fn stalks(one: &Built) -> Vec<(Vec3, Vec3)> {
    // the same handful of numbers every run, and no two alike within a
    // heap or between one heap and the next
    let scatter = |n: usize| ((n as f32 * 12.9898).sin() * 43758.545).fract().abs();
    let mut out = Vec::new();

    for (which, (heap, spin)) in hay(one).into_iter().enumerate() {
        let turn = glam::Quat::from_rotation_y(spin);
        let size = heap.size();
        let middle = heap.center();

        for n in 0..STALKS {
            let seed = which * STALKS + n;
            let round = scatter(seed) * std::f32::consts::TAU;
            // up the shoulder and the crown, where a stalk on a real heap
            // stands out; down at the foot it would be in the boards
            let v = 0.22 + scatter(seed + 101) * 0.76;
            let skin = hay_skin(round, v) * 0.92;
            let foot = vec3(round.cos() * skin, v - 0.5, round.sin() * skin);
            // out and up, leaning further over the higher it is rooted
            let lean = 0.4 + scatter(seed + 211) * 1.5;
            let away = vec3(round.cos() * lean, 1.0, round.sin() * lean);
            let root = middle + turn * (foot * size);
            let along = (turn * (away * size)).normalize_or_zero()
                * (STALK_LONG * (0.55 + scatter(seed + 307) * 0.9));

            out.push((root + along * 0.5, along));
        }
    }

    out
}

/// What stops you in the hay.
///
/// **Two thirds of what is drawn.** A dome boxed to its own footprint is a
/// wall of air a hand's breadth out from where the hay looks solid, and
/// walking into one is how you find out. Inside this you are in the hay
/// and stopped by it; outside it you are wading in, which is what loose
/// hay does.
pub fn hay_solid(one: &Built) -> Vec<Aabb> {
    hay(one)
        .into_iter()
        .map(|(heap, _)| Aabb::from_center_size(heap.center(), heap.size() * vec3(0.66, 1.0, 0.66)))
        .collect()
}

/// The pitchfork, stood in the hay by the door with its handle up.
///
/// The handle is a turn and not a box, per `cellar::peg_mesh`, and the
/// tines are boxes because at eight millimetres across nothing else shows.
pub fn pitchfork(one: &Built) -> (Aabb, Vec<Aabb>) {
    let into = inward(one);
    let (_, at) = loft_wall(one);
    let deep = hay_door_deep(one) + 1.95;
    let along = at + into * 1.15;
    let handle = on_the_loft(
        one,
        (deep - 0.028, deep + 0.028),
        (along - 0.028, along + 0.028),
        (0.55, 2.05),
    );
    let tines = (0..3)
        .map(|n| {
            let off = (n as f32 - 1.0) * 0.11;

            on_the_loft(
                one,
                (deep + off - 0.012, deep + off + 0.012),
                (along - 0.012, along + 0.012),
                (0.2, 0.62),
            )
        })
        .collect();

    (handle, tines)
}

/// The twine round a bale, which is what makes it a bale and not a crate.
pub fn twine(bale: &Aabb) -> Vec<Aabb> {
    let size = bale.size();
    // round the short way, which is the way a baler ties them
    let (across, along) = if size.x > size.z {
        (size.x, 2)
    } else {
        (size.z, 0)
    };

    (0..2)
        .map(|n| {
            let off = (n as f32 - 0.5) * across * 0.46;
            let mut min = bale.min - Vec3::splat(0.006);
            let mut max = bale.max + Vec3::splat(0.006);

            if along == 2 {
                min.x = bale.center().x + off - 0.022;
                max.x = bale.center().x + off + 0.022;
            } else {
                min.z = bale.center().z + off - 0.022;
                max.z = bale.center().z + off + 0.022;
            }

            Aabb::new(min, max)
        })
        .collect()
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
    let (_, at) = loft_wall(one);
    let into = inward(one);
    // **Over the lane and not over the middle.** The middle of the loft is
    // where spec 0284 put the hay door, and a lantern hung there stands in
    // the doorway: from the lane it is a white slab in the one view the
    // loft has out. Two questions with answers that happened to agree, so
    // each says its own now. This one is the walk's: where somebody
    // crossing the loft wants light.
    let over = on_the_loft(
        one,
        (hay_door_deep(one) + 2.6, hay_door_deep(one) + 2.6),
        (at + into * 3.0, at + into * 3.0),
        (0.0, 0.0),
    );

    // high enough to walk under and to see the loft past, which the beams
    // being up under the eaves now allows: at 1.35 it hung at face height
    // and was a white slab across the view from the head of the ladder
    vec3(over.min.x, floor.max.y + 1.7, over.min.z)
}

/// The loft's lantern, hung from the beam over the lane.
///
/// It hung off the eaves while every beam in this barn was under the loft.
/// They are tie beams under the wall plate now and one of them crosses the
/// loft, which is what a lantern in a barn hangs from.
pub fn loft_lantern(one: &Built) -> (Aabb, Vec<Aabb>) {
    let at = loft_lamp(one);
    let beam = beams(one)
        .into_iter()
        .map(|b| b.min.y)
        .fold(one.at.y + one.eaves, f32::min);

    lantern_at(at, beam)
}

/// A lantern: a lit body, and the iron that makes it one.
pub fn lantern_at(at: Vec3, hangs_from: f32) -> (Aabb, Vec<Aabb>) {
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
    out.extend(hay_solid(one));
    out.extend(hay_leaves(one).0);
    out.push(pitchfork(one).0);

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
                let (next, fell) =
                    crate::world::walked(reaches, at, wish, falling, step, &solid, true);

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

    /// Spec 0284: the loft is crossed from the ladder to the hay door.
    ///
    /// The lane down the middle is the whole layout: the hay is heaped
    /// against one wall, the bales are at the open edge, and what is left
    /// is the way through. Nothing in the arithmetic of placing them says
    /// a body fits down it, which is what this walks.
    #[test]
    fn the_loft_is_walked_from_the_ladder_to_the_hay_door() {
        let one = built(9.0).unwrap();
        let (_, wall) = loft_wall(&one);
        let into = inward(&one);
        let on = |deep: f32, along: f32| {
            on_the_loft(
                &one,
                (deep, deep),
                (wall + into * along, wall + into * along),
                (crate::RADIUS + 0.02, crate::RADIUS + 0.02),
            )
            .min
        };
        // off the head of the ladder, and in the open doorway
        let from = on(room(&one).0 - 1.2, 3.5);
        let to = on(hay_door_deep(&one), 0.6);
        let ended = walked(&solid(&one), from, to);

        // flat, since both ends are given a body's radius off the boards and
        // the walk puts its feet down on them
        let off = ended - to;

        assert!(
            vec3(off.x, 0.0, off.z).length() < 0.4,
            "crossing the barn's loft from the ladder at {:?} to the hay door \
             at {:?} ended at {:?}",
            from,
            to,
            ended
        );
        assert!(
            ended.y > loft(&one).max.y - 0.05,
            "crossing the barn's loft ended at {:?}, which is below its boards \
             at {}",
            ended,
            loft(&one).max.y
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
                let (next, fell) =
                    crate::world::walked(reaches, at, wish, falling, step, &solid, true);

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

    /// Spec 0287: the straw advances with the hay and not with the angle.
    ///
    /// **The waist wanders in sharp valleys**, so a step of the same angle
    /// covers two or three times the distance on one side of a heap as on
    /// another. Laid out by angle the stems come out long and thin where
    /// the surface folds in and short and fat where it stands out, which
    /// is a stretched picture and not straw.
    ///
    /// Round a ring and not up a column: how fast the heap narrows toward
    /// its crown is a globe's problem, and crowding at the pole is the
    /// answer a globe takes.
    #[test]
    fn the_straw_advances_with_the_hay_and_not_with_the_angle() {
        let mesh = hay_mesh();
        // the four corners a facet was pushed as, in the order hay_mesh
        // pushes them: (i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)
        let at = |n: usize| Vec3::from(mesh.vertices[n].position);
        let u = |n: usize| mesh.vertices[n].uv[0];
        let mut worst = 0.0f32;

        for j in 0..HAY_UP {
            let steps: Vec<f32> = (0..HAY_ROUND)
                .filter_map(|i| {
                    let base = (i * HAY_UP + j) * 4;
                    let hay = (at(base + 1) - at(base)).length();
                    let skin = (u(base + 1) - u(base)).abs();

                    (hay > 1e-6).then(|| skin / hay)
                })
                .collect();
            let thickest = steps.iter().copied().fold(0.0f32, f32::max);
            let thinnest = steps.iter().copied().fold(f32::MAX, f32::min);

            assert!(!steps.is_empty(), "ring {} of the hay has no facets", j);

            worst = worst.max(thickest / thinnest);
        }

        assert!(
            worst < 1.02,
            "round one ring of a heap the straw runs {} times as fast in \
             one place as in another, so it is laid out by angle",
            worst
        );
    }

    /// Spec 0284: a heap of hay is not turned on a wheel.
    ///
    /// A surface of revolution is a dome whatever it is shaded like, so
    /// the waist has to wander with the angle and not only with the
    /// height. Measure the heap's radius all the way round at one height:
    /// on a wheel every reading is the same.
    #[test]
    fn a_hay_heap_is_not_turned_on_a_wheel() {
        let mesh = hay_mesh();
        // the row with the most corners in it, so this does not name a
        // height and go looking for corners that moved
        let mut rows: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();

        for corner in &mesh.vertices {
            rows.entry((corner.position[1] * 1000.0).round() as i32)
                .or_default()
                .push((corner.position[0].powi(2) + corner.position[2].powi(2)).sqrt());
        }

        let round = rows.into_values().max_by_key(Vec::len).unwrap_or_default();
        let widest = round.iter().copied().fold(f32::MIN, f32::max);
        let narrowest = round.iter().copied().fold(f32::MAX, f32::min);

        assert!(
            round.len() > 20,
            "only {} corners of the hay stand at the height this measures",
            round.len()
        );
        assert!(
            widest - narrowest > widest * 0.2,
            "round one heap the waist runs {} to {}, which is a wheel",
            narrowest,
            widest
        );
    }

    /// Spec 0284: every stray stalk has a foot in the heap and a tip out
    /// of it.
    ///
    /// A stalk rooted outside the skin stands in the air beside the hay,
    /// and one rooted too deep is stubble: both were drawn before this
    /// was written. `stalks` makes them heap by heap, so they come back
    /// in blocks of `STALKS` lining up with `hay`.
    ///
    /// The tip only has to break the skin and not clear it by much. A
    /// wisp is a wisp whatever it is standing in, so how far out of the
    /// skin it reaches as a share of that skin says more about the heap's
    /// size than about the stalk: on the widest heap a hand of stalk is a
    /// twentieth of the radius. What this holds is that it comes out at
    /// all, which is what the two faults it was written for broke.
    #[test]
    fn every_stray_stalk_is_rooted_in_the_hay_and_stands_out_of_it() {
        let one = built(9.0).unwrap();
        let heaps = hay(&one);
        let made = stalks(&one);

        assert_eq!(
            made.len(),
            heaps.len() * STALKS,
            "a heap is short of stalks"
        );

        for ((heap, spin), block) in heaps.iter().zip(made.chunks(STALKS)) {
            let size = heap.size();
            let turn = glam::Quat::from_rotation_y(*spin);
            // how far out of the heap's skin a point stands, as a share of
            // the skin: under one is inside it, over one is clear of it
            let out_by = |at: Vec3| {
                let local = (turn.inverse() * (at - heap.center())) / size;
                let v = local.y + 0.5;

                if v >= 1.0 {
                    return f32::MAX;
                }

                let round = local.z.atan2(local.x);
                let skin = hay_skin(round, v.max(0.0));

                (local.x * local.x + local.z * local.z).sqrt() / skin
            };

            for (at, along) in block.iter().copied() {
                let root = out_by(at - along * 0.5);
                let tip = out_by(at + along * 0.5);

                assert!(
                    root < 0.95,
                    "a stalk is rooted {} of the way out of its heap's skin, \
                     which is not in the hay",
                    root
                );
                assert!(
                    tip > 1.02,
                    "a stalk's tip reaches {} of the way out of its heap's \
                     skin, so it is buried",
                    tip
                );
            }
        }
    }
}
