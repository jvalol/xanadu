//! The chapel: the one building out here that is not a house and not a
//! working building. Spec 0285.
//!
//! It stands back off the north side at the east end, which is the end you
//! come into the village by, so it is passed on the way in and is in view
//! down the street's whole length without closing the end you arrive at.
//! Standing a little apart from the fronts is also what a chapel does.
//!
//! One volume open to its own roof, like the barn, and limewashed like a
//! house. That pair is why [`village::Kind`] exists: `render.is_none()`
//! answered both questions at once for exactly as long as the barn was the
//! only building out here that was not a house.

use crate::village::{self, place, Built, Hole, Opening};
use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How far east of the village's middle it stands, and how far back off
/// the line the fronts keep.
pub const ALONG: f32 = 19.5;
pub const SET_BACK: f32 = 3.5;

/// Its walls, and how high they and its ridge stand.
///
/// **Steep, which is the whole silhouette.** The fronts on the street run
/// three and four storeys to their eaves under a shallower pitch; this one
/// is low to its eaves and goes up at fifty-five degrees, so from the
/// street it is a different shape rather than a smaller house.
pub const WIDE: f32 = 7.0;
pub const LONG: f32 = 12.6;
pub const EAVES: f32 = 5.0;
pub const RIDGE: f32 = 10.0;

/// Which of spec 0123's renders it wears.
///
/// The palest but one, and not the palest, which the cabin it stands
/// behind already has.
pub const RENDER: usize = 1;

/// The one out of [`village::built`], or `None` from anywhere that has no
/// village in it.
pub fn built(reaches: f32) -> Option<Built> {
    village::built(reaches)
        .into_iter()
        .find(|one| one.kind == village::Kind::Chapel)
}

/// The room, as the depth from the altar wall to the door wall and the
/// width across it.
///
/// `village::place` runs `deep` out from the wall opposite the door, which
/// in here is the altar's, so nought is the altar end and the far end is
/// the way out.
pub fn room(one: &Built) -> (f32, f32) {
    let inside = one.inside();

    (inside.size().z, inside.size().x)
}

/// How wide the aisle down the middle is, where the chancel's step
/// stands, and how far it is raised.
pub const AISLE: f32 = 1.4;
pub const CHANCEL: f32 = 2.5;
pub const STEP_UP: f32 = 0.2;

/// The step the chancel stands on, across the whole room.
pub fn step(one: &Built) -> Aabb {
    let (_, wide) = room(one);
    let low = one.inside().min.y;

    place(one, (0.0, CHANCEL), (0.0, wide), (low, low + STEP_UP))
}

/// How big the altar is and how high it stands off the step.
pub const ALTAR: Vec3 = vec3(1.7, 0.95, 0.82);

/// The altar, its cloth, and the cross standing on it.
///
/// The cloth is a box a little bigger than the table it is on, dropped a
/// hand down its sides: a slab the same size as the top is a lid, and two
/// faces in one plane fight.
pub fn altar(one: &Built) -> (Vec<Aabb>, Vec<Aabb>, Vec<Aabb>) {
    let (_, wide) = room(one);
    let low = one.inside().min.y + STEP_UP;
    let middle = wide * 0.5;
    let deep = 0.75;
    let on =
        |d: (f32, f32), a: (f32, f32), up: (f32, f32)| place(one, d, a, (low + up.0, low + up.1));
    let table = vec![on(
        (deep, deep + ALTAR.z),
        (middle - ALTAR.x * 0.5, middle + ALTAR.x * 0.5),
        (0.0, ALTAR.y),
    )];
    let cloth = vec![on(
        (deep - 0.05, deep + ALTAR.z + 0.05),
        (middle - ALTAR.x * 0.5 - 0.05, middle + ALTAR.x * 0.5 + 0.05),
        (ALTAR.y - 0.26, ALTAR.y + 0.03),
    )];
    let stand = ALTAR.y + 0.03;
    let cross = vec![
        on(
            (deep + ALTAR.z * 0.5 - 0.035, deep + ALTAR.z * 0.5 + 0.035),
            (middle - 0.035, middle + 0.035),
            (stand, stand + 0.72),
        ),
        on(
            (deep + ALTAR.z * 0.5 - 0.03, deep + ALTAR.z * 0.5 + 0.03),
            (middle - 0.22, middle + 0.22),
            (stand + 0.46, stand + 0.53),
        ),
    ];

    (table, cloth, cross)
}

/// Where the two candles on the altar burn, which is the light at that end.
pub fn altar_flames(one: &Built) -> Vec<Vec3> {
    let (_, wide) = room(one);
    let low = one.inside().min.y + STEP_UP;
    let deep = 0.75 + ALTAR.z * 0.5;

    [-1.0f32, 1.0]
        .iter()
        .map(|side| {
            place(
                one,
                (deep, deep),
                (wide * 0.5 + side * 0.62, wide * 0.5 + side * 0.62),
                (low + ALTAR.y + 0.52, low + ALTAR.y + 0.52),
            )
            .min
        })
        .collect()
}

/// Their sticks, which are what the flames stand on.
pub fn candlesticks(one: &Built) -> Vec<(Vec3, f32)> {
    altar_flames(one)
        .into_iter()
        .map(|flame| (flame, 0.46))
        .collect()
}

/// How deep a pew is, how far apart they stand, and how high the seat and
/// the back are off the floor.
pub const PEW_DEEP: f32 = 0.46;
pub const PEW_PITCH: f32 = 0.9;
pub const PEW_SEAT: f32 = 0.45;
pub const PEW_BACK: f32 = 0.96;

/// What makes a pew a frame and not a slab.
///
/// **They read as a wall of brown.** Seven rows of solid back panel, each
/// one closing the row behind it, and down the nave it is one surface the
/// colour of a plank. What a bench actually is, is boards with air between
/// them: a slot at the small of the back where the seat stands clear, one
/// board above it, and a top rail with daylight under it. The rail
/// oversails a little at each face so the light catches its edge.
/// What a pew end is shaped out of.
///
/// **It was one plank, floor to top, square the whole way.** A pew end is
/// not that shape: it is full depth where the seat lands on it and the
/// depth of the back above that, and the piece between the two is the
/// curve you actually recognise it by. A foot under it and a capping on
/// its head keep the plank off the floor and off the air at each end.
///
/// **Four steps over sixteen centimetres was a staircase.** The front
/// edge has thirty-two centimetres to travel, so over that little height
/// each step jumped eight centimetres sideways for four up, and what the
/// eye got was a flight of stairs with a seat on it. Eight steps over
/// thirty is about forty-five degrees, which is the angle the sweep
/// actually wants, and they are small enough to read as one curve.
pub const END_THICK: f32 = 0.06;
pub const END_PROUD: f32 = 0.015;
pub const END_FOOT: f32 = 0.09;
pub const END_HEAD: f32 = 0.18;
pub const END_CAP: f32 = 0.03;
pub const END_SHOULDER: f32 = 0.30;
pub const END_STEPS: usize = 8;

pub const PEW_SLOT: f32 = 0.07;
pub const PEW_BOARD: f32 = 0.16;
pub const PEW_RAIL: f32 = 0.11;

/// How many rows there are, and where the first one stands.
///
/// **A metre and a half of cross aisle in front of the chancel, and it was
/// one.** A body stepping off the chancel beside the altar has to cross to
/// the aisle, and with a metre it came off the step straight into the
/// corner of the front pew and stuck there: the wish pushes it into the
/// box and the box pushes it back out along the diagonal, so it stands and
/// shuffles. Found by walking it, not by measuring it.
///
/// Two metres now, because the rail and its kneeler take the first three
/// quarters of that run and what is left still has to be a cross aisle a
/// body can pass along. It leaves a clear metre and a third. The rows
/// still fit: the hindmost ends a metre short of the door wall, which is
/// the standing room inside the door.
pub const PEWS: usize = 7;
pub const PEWS_FROM: f32 = CHANCEL + 2.1;

/// Where the one aisle runs, which is the pews' lane and the rail's gate.
pub fn aisle(one: &Built) -> (f32, f32) {
    let (_, wide) = room(one);

    (wide * 0.5 - AISLE * 0.5, wide * 0.5 + AISLE * 0.5)
}

/// The pews, two blocks of them with the aisle between.
pub fn pews(one: &Built) -> Vec<Aabb> {
    let (_, wide) = room(one);
    let low = one.inside().min.y;
    let aisle = aisle(one);
    // **To the walls.** They stopped 0.45 short of each, which is a gap
    // you can see down and not walk down, and the skill this room was
    // furnished by names that as its own fault. A small chapel has one
    // aisle and its pews run out to the wall.
    let ends = (0.06, wide - 0.06);
    let mut out = Vec::new();

    for row in 0..PEWS {
        let from = PEWS_FROM + row as f32 * PEW_PITCH;

        for block in [(ends.0, aisle.0), (aisle.1, ends.1)] {
            let on = |d: (f32, f32), a: (f32, f32), up: (f32, f32)| {
                place(one, d, a, (low + up.0, low + up.1))
            };

            // the seat, forward of the back to leave the slot
            out.push(on(
                (from + PEW_SLOT, from + PEW_DEEP),
                block,
                (PEW_SEAT - 0.06, PEW_SEAT),
            ));

            // the back: a board and a rail with daylight between them
            out.push(on(
                (from, from + 0.06),
                block,
                (PEW_SEAT + PEW_SLOT, PEW_SEAT + PEW_SLOT + PEW_BOARD),
            ));
            out.push(on(
                (from - 0.015, from + 0.075),
                block,
                (PEW_BACK - PEW_RAIL, PEW_BACK),
            ));

            let back = from - 0.02;
            let front = from + PEW_DEEP + 0.02;
            let shoulder = PEW_SEAT + PEW_SLOT;

            // where the shoulder's nth step stands, and how far forward of
            // the back it reaches. The front edge leaves the body slowly
            // and arrives at the standard slowly, so the sweep is tangent
            // to the upright at both ends and the eye reads one curve
            // rather than a ramp between two posts.
            let step = |n: usize| shoulder + END_SHOULDER * n as f32 / END_STEPS as f32;
            let cut = |n: usize| {
                let t = n as f32 / END_STEPS as f32;

                back + END_HEAD + (front - back - END_HEAD) * (1.0 - t * t * (3.0 - 2.0 * t))
            };

            for end in [block.0, block.1] {
                let side = if end == block.0 { 1.0 } else { -1.0 };
                let plank = (end, end + side * END_THICK);
                let proud = (end - side * END_PROUD, end + side * (END_THICK + END_PROUD));
                let head = (back, back + END_HEAD);

                // a foot, so the plank does not meet the floor on its edge
                out.push(on((back, front), proud, (0.0, END_FOOT)));

                // the body, square and full depth to just over the seat
                out.push(on((back, front), plank, (END_FOOT, shoulder)));

                // the shoulder, easing it in to the depth of the back
                for n in 0..END_STEPS {
                    out.push(on((back, cut(n + 1)), plank, (step(n), step(n + 1))));
                }

                // the standard above that, and a capping on its head
                out.push(on(head, plank, (step(END_STEPS), PEW_BACK - END_CAP)));
                out.push(on(
                    (head.0 - END_PROUD, head.1 + END_PROUD),
                    proud,
                    (PEW_BACK - END_CAP, PEW_BACK),
                ));
            }
        }
    }

    out
}

/// The altar rail: where it stands, how high it is, and what it is made of.
///
/// **A metre and a half of bare floor is not a space, it is a gap.** The
/// run between the front pew and the chancel step had nothing in it and
/// read as something missing rather than as room to stand. What belongs
/// there is the rail: it is the thing that divides the chancel from the
/// nave, it is what the step is a step up from, and it is somewhere to
/// kneel, so the floor in front of it has a reason to be empty.
///
/// **A third of a metre off the step, and not against it.** A body is
/// nine tenths of a metre across, so wherever the rail stands there is a
/// strip in front of it where a body laps it and cannot turn. Against the
/// step that strip is the whole first half-metre of the chancel: a body
/// standing anywhere near the edge is already wedged on the rail, and
/// walking the chancel's edge toward the gate it sticks. Out by a third
/// the strip is the last ten centimetres before the edge, which is a lip
/// nobody walks along anyway.
///
/// So the third of a metre behind it is a lip and not a walkway, and the
/// gate is the way through.
///
/// **The chancel had to grow for it.** It was two metres deep with an
/// altar eight tenths of that standing most of a metre back, which left
/// seven tenths between the altar's cloth and where the rail now is: a
/// body is nine tenths across, so coming through the gate you were in a
/// slot you could not walk out of sideways. Half a metre more chancel,
/// and six tenths more building so the back pew still has its standing
/// room inside the door, gives one metre twenty three in front of the
/// altar. The walk goes through the gate, turns along the rail and comes
/// up beside the altar, which is the way anybody playing takes.
///
/// The balusters are turned on `glass::baluster_mesh`, which the bridge's
/// balustrade already stands on: a vase over a foot, a long stem and a
/// collar under the rail is the same shape at either size, and a second
/// profile saying the same thing is a second thing to keep in step.
pub const RAIL_AT: f32 = CHANCEL + 0.35;
pub const RAIL_HIGH: f32 = 0.86;
pub const RAIL_DEEP: f32 = 0.11;
pub const RAIL_THICK: f32 = 0.07;
pub const RAIL_POST: f32 = 0.12;
pub const KNEELER_OUT: f32 = 0.3;
pub const KNEELER_UP: f32 = 0.17;
pub const KNEELER_BOARD: f32 = 0.05;
pub const KNEELER_PAD: f32 = 0.07;
pub const KNEELER_LIP: f32 = 0.03;
pub const BRACKET: f32 = 0.06;
pub const BRACKET_PITCH: f32 = 1.1;
pub const BALUSTER: f32 = 0.075;
pub const BALUSTER_PITCH: f32 = 0.2;

/// The gate in the rail: how thick a leaf is, how wide its stiles are,
/// how deep its top and bottom rails are, and how high the bottom one
/// sits off the floor.
///
/// **It stands open into the nave, which is the one way round that
/// fits.** Closed is not an option: the gate is the only way through the
/// rail and the aisle is the way to the altar. Folded flat along the rail
/// is where an open gate really sits, but then the rail is in front of it
/// from every seat in the house and you cannot see it at all, which is
/// the fault being fixed. Swung into the chancel it fits nowhere: a leaf
/// is seven tenths of a metre, the altar's cloth is one metre twenty
/// three off the rail, and a body is nine tenths across, so the two
/// leaves and the altar leave no stretch of chancel wide enough to turn
/// in. `the_chapel_is_walked_from_its_door_to_the_altar` said so, which
/// is what it is for.
///
/// Into the nave there is the whole aisle. The leaves take four and a
/// half centimetres off each side of a gap of one metre forty, over a
/// stretch of seven tenths, and the pews are another metre and a half
/// back.
///
/// A leaf is half the opening and is not written down as a number: a gate
/// fills its own opening, so it is measured off [`aisle`].
pub const GATE_THICK: f32 = 0.045;
pub const GATE_STILE: f32 = 0.055;
pub const GATE_RAIL: f32 = 0.07;
pub const GATE_LOW: f32 = 0.07;

/// The rail's joinery and its balusters, with the gate at the aisle.
pub fn rail(one: &Built) -> (Vec<Aabb>, Vec<Aabb>) {
    let (_, wide) = room(one);
    let low = one.inside().min.y;
    let gate = aisle(one);
    // its own margin, and not the pews': the rail dies into the wall
    // because a way round it is a way round the rail
    let ends = (0.0, wide);
    let on =
        |d: (f32, f32), a: (f32, f32), up: (f32, f32)| place(one, d, a, (low + up.0, low + up.1));
    let across = (RAIL_AT, RAIL_AT + RAIL_DEEP);
    let mid = RAIL_AT + RAIL_DEEP * 0.5;
    let mut joinery = Vec::new();
    let mut balusters = Vec::new();

    for run in [(ends.0, gate.0), (gate.1, ends.1)] {
        let gated = if run.0 == ends.0 { run.1 } else { run.0 };
        let side = if run.0 == ends.0 { -1.0 } else { 1.0 };

        // the top rail, and a post standing at the gate
        joinery.push(on(across, run, (RAIL_HIGH - RAIL_THICK, RAIL_HIGH)));
        joinery.push(on(
            (RAIL_AT - 0.01, RAIL_AT + RAIL_DEEP + 0.01),
            (gated, gated + side * RAIL_POST),
            (0.0, RAIL_HIGH + 0.04),
        ));

        let span = (run.1 - run.0 - RAIL_POST).max(0.0);
        let count = (span / BALUSTER_PITCH).floor().max(1.0);
        let step = span / count;
        let first = if side < 0.0 { run.0 } else { run.0 + RAIL_POST };

        for n in 0..count as usize {
            let at = first + (n as f32 + 0.5) * step;

            balusters.push(on(
                (mid - BALUSTER * 0.5, mid + BALUSTER * 0.5),
                (at - BALUSTER * 0.5, at + BALUSTER * 0.5),
                (0.0, RAIL_HIGH - RAIL_THICK),
            ));
        }
    }

    // the two leaves, each swung off its own post out into the aisle.
    // The hinge stile buries its last centimetre in the rail, which is
    // where a hinge stile sits.
    let half = (gate.1 - gate.0) * 0.5;
    let back = RAIL_AT + RAIL_DEEP;
    let hinged = (back - 0.01, back + GATE_STILE);
    let latched = (back + half - GATE_STILE, back + half);
    let between = (hinged.1, latched.0);

    for thick in [(gate.0, gate.0 + GATE_THICK), (gate.1 - GATE_THICK, gate.1)] {
        for stile in [hinged, latched] {
            joinery.push(on(stile, thick, (GATE_LOW, RAIL_HIGH)));
        }

        joinery.push(on(between, thick, (RAIL_HIGH - GATE_RAIL, RAIL_HIGH)));
        joinery.push(on(between, thick, (GATE_LOW, GATE_LOW + GATE_RAIL)));

        let span = between.1 - between.0;
        let count = (span / BALUSTER_PITCH).round().max(1.0);
        let middle = (thick.0 + thick.1) * 0.5;

        for n in 0..count as usize {
            let at = between.0 + (n as f32 + 0.5) * span / count;

            balusters.push(on(
                (at - GATE_THICK * 0.5, at + GATE_THICK * 0.5),
                (middle - GATE_THICK * 0.5, middle + GATE_THICK * 0.5),
                (GATE_LOW + GATE_RAIL, RAIL_HIGH - GATE_RAIL),
            ));
        }
    }

    (joinery, balusters)
}

/// The kneeler along the nave side of the rail: its frame, and its pads.
///
/// **It was a board floating nine centimetres off the floor.** Nothing
/// held it up and nothing was on it, which from a seat away is a plank
/// someone left leaning. A kneeler is a pad on a board on brackets, and
/// all three have to be there: the brackets because a thing with no legs
/// reads as a mistake, and the pad because the one place in this room a
/// knee goes is the one place that should not be sawn oak.
///
/// The pad is set in from the board at every edge, so the board shows as
/// a lip all round it rather than the two ending flush, which is the
/// difference between upholstery and a second plank.
pub fn kneeler(one: &Built) -> (Vec<Aabb>, Vec<Aabb>) {
    let (_, wide) = room(one);
    let low = one.inside().min.y;
    let gate = aisle(one);
    let on =
        |d: (f32, f32), a: (f32, f32), up: (f32, f32)| place(one, d, a, (low + up.0, low + up.1));
    let near = RAIL_AT + RAIL_DEEP;
    let far = near + KNEELER_OUT;
    let mut frame = Vec::new();
    let mut pads = Vec::new();

    for run in [(0.0, gate.0), (gate.1, wide)] {
        // the board
        frame.push(on(
            (near, far),
            run,
            (KNEELER_UP - KNEELER_BOARD, KNEELER_UP),
        ));

        // the brackets under it, one at each end and the rest spaced out
        let span = run.1 - run.0 - BRACKET;
        let count = (span / BRACKET_PITCH).ceil().max(1.0);

        for n in 0..=count as usize {
            let at = run.0 + BRACKET * 0.5 + span * n as f32 / count;

            frame.push(on(
                (near + 0.03, far - 0.03),
                (at - BRACKET * 0.5, at + BRACKET * 0.5),
                (0.0, KNEELER_UP - KNEELER_BOARD),
            ));
        }

        // the pad, set in so the board is a lip all round it
        pads.push(on(
            (near + KNEELER_LIP, far - KNEELER_LIP),
            (run.0 + KNEELER_LIP, run.1 - KNEELER_LIP),
            (KNEELER_UP, KNEELER_UP + KNEELER_PAD),
        ));
    }

    (frame, pads)
}

/// How wide a lancet is, where its sill sits and where its head stops.
///
/// **Narrower than a body and sill above a stride.** Every window in this
/// village is held to both by `village::tests::nobody_walks_out_through_a_window`
/// and a lancet is the one shape in here that could fail either.
pub const LANCET_WIDE: f32 = 0.7;
pub const LANCET_SILL: f32 = 1.3;
pub const LANCET_HEAD: f32 = 3.4;

/// How many down each side wall, and the first and last of them.
pub const LANCETS: usize = 4;

/// Its openings: the door in the street gable, four lancets down each side
/// wall, one over the door and one over the altar.
///
/// `None` for everything that is not the chapel, so [`village::openings`]
/// can ask any building. A chapel takes none of the village's own windows:
/// square panes in bays with shutters on them are what says house, and
/// they are what the whole building is trying not to be.
pub fn openings(one: &Built) -> Option<Vec<Opening>> {
    if one.kind != village::Kind::Chapel {
        return None;
    }

    let front = village::looks(one.faces);
    let (deep, wide) = room(one);
    let low = one.inside().min.y;
    let mut out = vec![Opening {
        kind: Hole::Door,
        looks: front,
        middle: village::doorway(one),
        wide: village::DOORWAY_WIDE,
        low: one.at.y,
        high: one.at.y + village::DOOR_HIGH,
    }];
    // **The middle, at the middle's own height.** Written as a `place`
    // whose `up` ran from the sill's height down to the floor it came out
    // at the floor, `Aabb` sorting the pair and `min` taking the lower, so
    // every lancet in the building reported its middle on the ground. The
    // cut is driven by `low` and `high`, so the holes themselves were
    // right and what was wrong was anything that reads `middle`. That is
    // `village::tests::nobody_walks_out_through_a_window`, which found it
    // by walking a body at the window over the door and out of the door
    // underneath it.
    let middle_at = |deep: f32, along: f32, up: f32| {
        let flat = place(one, (deep, deep), (along, along), (low, low)).min;

        vec3(flat.x, low + up, flat.z)
    };
    let lancet = |looks: Vec3, middle: Vec3, wide: f32, sill: f32, head: f32| Opening {
        kind: Hole::Lancet,
        looks,
        middle,
        wide,
        low: low + sill,
        high: low + head,
    };

    // down the two side walls, spread over the nave and clear of the
    // chancel, so the altar end is lit from behind the altar and not
    // across it
    for side in [-1.0f32, 1.0] {
        let along = if side > 0.0 { wide } else { 0.0 };

        for n in 0..LANCETS {
            let at = CHANCEL + 0.9 + (n as f32 + 0.5) * ((deep - CHANCEL - 2.2) / LANCETS as f32);
            let middle = middle_at(at, along, (LANCET_SILL + LANCET_HEAD) * 0.5);

            out.push(lancet(
                Vec3::X * side,
                middle,
                LANCET_WIDE,
                LANCET_SILL,
                LANCET_HEAD,
            ));
        }
    }

    // the one over the altar, which is the window a chapel is built round,
    // and the one over the door
    out.push(lancet(
        -front,
        middle_at(0.0, wide * 0.5, (2.1 + 4.2) * 0.5),
        1.0,
        2.1,
        4.2,
    ));
    out.push(lancet(
        front,
        middle_at(deep, wide * 0.5, (2.7 + 4.0) * 0.5),
        0.8,
        2.7,
        4.0,
    ));

    Some(out)
}

/// How far a lancet's dressed stone stands out past the hole each side,
/// and how far the whole piece runs through the wall.
pub const REVEAL: f32 = 0.14;
pub const THROUGH: f32 = village::WALL + 0.04;

/// Its lancets as dressed stone and glass.
///
/// **A frame and not a panel.** The first cut drew the surround as one box
/// the size of the opening and the reveal round it, which is a slab over
/// the hole: from inside every lancet in the building was a white rectangle
/// on the wall, and the light coming through it was coming through
/// nothing. A surround is two jambs, a head and a sill, and the hole is the
/// gap they leave.
///
/// The stone runs right through the wall and stands a little proud both
/// sides, which is one set of boxes doing the job inside and out.
pub fn glazing(one: &Built) -> Vec<(Aabb, Looks)> {
    let mut out = Vec::new();

    for hole in openings(one).into_iter().flatten() {
        if hole.kind != Hole::Lancet {
            continue;
        }

        let across = if hole.looks.x.abs() > 0.5 {
            Vec3::Z
        } else {
            Vec3::X
        };
        let deep = hole.looks.abs();
        let high = hole.high - hole.low;
        let at = vec3(hole.middle.x, (hole.low + hole.high) * 0.5, hole.middle.z);
        // the hole's middle sits on the wall's inner face, so the stone is
        // pushed out half its own run to straddle the wall
        let piece = |off: Vec3, wide: f32, tall: f32| {
            Aabb::from_center_size(
                at + off + hole.looks * (THROUGH * 0.5 - 0.02),
                across * wide + Vec3::Y * tall + deep * THROUGH,
            )
        };
        let half = hole.wide * 0.5;

        for side in [-1.0f32, 1.0] {
            out.push((
                piece(
                    across * side * (half + REVEAL * 0.5),
                    REVEAL,
                    high + REVEAL * 2.0,
                ),
                Looks::Stone,
            ));
        }

        out.push((
            piece(Vec3::Y * (high * 0.5 + REVEAL * 0.5), hole.wide, REVEAL),
            Looks::Stone,
        ));
        // the sill, wider than the rest of it and standing further out, so
        // the rain runs off it rather than down the wall
        out.push((
            Aabb::from_center_size(
                at - Vec3::Y * (high * 0.5 + 0.05) + hole.looks * (THROUGH * 0.5 + 0.03),
                across * (hole.wide + REVEAL * 3.0) + Vec3::Y * 0.1 + deep * (THROUGH + 0.1),
            ),
            Looks::Stone,
        ));
        // and the glass, set back in the reveal the way a thick wall holds
        // it, rather than flush with either face
        out.push((
            Aabb::from_center_size(
                at + hole.looks * (village::WALL * 0.62),
                across * hole.wide + Vec3::Y * high + deep * 0.04,
            ),
            Looks::Glass,
        ));
    }

    out
}

/// What a piece of the glazing is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Looks {
    Stone,
    Glass,
}

/// How wide the bellcote is, how high its posts stand, and how big the
/// bell in it is.
pub const BELLCOTE: f32 = 1.15;
pub const BELL_UP: f32 = 1.5;

/// The bellcote on the street gable's apex: two posts, a head over them, a
/// little roof on that, and the bell hung between.
///
/// It is the one thing on this building that says what it is from the far
/// end of the street, where a steep roof is only a steep roof.
pub fn bellcote(one: &Built) -> (Vec<Aabb>, Vec<Aabb>) {
    let apex = vec3(
        one.at.x,
        one.at.y + one.ridge,
        one.at.z + one.long * 0.5 - village::GABLE_DEEP * 0.5,
    );
    let deep = 0.3;
    let box_ = |x: (f32, f32), y: (f32, f32), thick: f32| {
        Aabb::new(
            vec3(apex.x + x.0, apex.y + y.0, apex.z - thick),
            vec3(apex.x + x.1, apex.y + y.1, apex.z + thick),
        )
    };
    let half = BELLCOTE * 0.5;
    let timber = vec![
        // a sill across the apex for the posts to stand on
        box_((-half - 0.12, half + 0.12), (-0.1, 0.06), deep),
        box_((-half, -half + 0.16), (0.06, BELL_UP), deep * 0.8),
        box_((half - 0.16, half), (0.06, BELL_UP), deep * 0.8),
        box_(
            (-half - 0.1, half + 0.1),
            (BELL_UP, BELL_UP + 0.14),
            deep * 0.9,
        ),
        // and a little gabled cap, which is two boxes rather than a pitch
        box_(
            (-half + 0.06, half - 0.06),
            (BELL_UP + 0.14, BELL_UP + 0.34),
            deep * 0.75,
        ),
        box_(
            (-half + 0.22, half - 0.22),
            (BELL_UP + 0.34, BELL_UP + 0.48),
            deep * 0.55,
        ),
    ];
    let iron = vec![
        // the headstock the bell swings on
        box_(
            (-half + 0.1, half - 0.1),
            (BELL_UP - 0.16, BELL_UP - 0.1),
            0.05,
        ),
        box_((-0.2, 0.2), (BELL_UP - 0.62, BELL_UP - 0.16), 0.2),
    ];

    (timber, iron)
}

/// How many tie beams cross the nave, and how big one is.
pub const TIES: usize = 4;
pub const TIE: f32 = 0.19;

/// The roof's timbers, seen from inside.
///
/// **The chapel is the one building in here with no ceiling drawn.** It
/// keeps the slab as a collider and loses the lid, so what you look up at
/// is the roof's own underside, which is the whole reason the pitch is
/// fifty-five degrees. A bare pair of planes meeting at a line is not a
/// roof, though: these are what say there is a frame holding it up.
pub fn trusses(one: &Built) -> Vec<Aabb> {
    let (deep, wide) = room(one);
    let walls = one.walls();
    let eaves = one.at.y + one.eaves;
    let mut out = Vec::new();

    for n in 0..TIES {
        let at = (n as f32 + 0.5) * (deep / TIES as f32);
        let tie = place(
            one,
            (at - TIE * 0.5, at + TIE * 0.5),
            (-village::WALL, wide + village::WALL),
            (eaves - TIE, eaves),
        );

        out.push(tie);
    }

    // and the ridge piece the two pitches meet on
    out.push(Aabb::new(
        vec3(
            one.at.x - TIE * 0.5,
            one.at.y + one.ridge - TIE * 1.6,
            walls.min.z,
        ),
        vec3(
            one.at.x + TIE * 0.5,
            one.at.y + one.ridge - TIE * 0.2,
            walls.max.z,
        ),
    ));

    out
}

/// Where the lamp in here hangs.
///
/// **Over the nave and not over the middle of the room.** The middle of
/// the room is the chancel step's business; what wants light is the length
/// you walk and sit in.
pub fn lamp(one: &Built) -> Vec3 {
    let (deep, wide) = room(one);
    let low = one.inside().min.y;

    place(
        one,
        (
            CHANCEL + (deep - CHANCEL) * 0.45,
            CHANCEL + (deep - CHANCEL) * 0.45,
        ),
        (wide * 0.5, wide * 0.5),
        (low + 3.1, low + 3.1),
    )
    .min
}

/// Its fitting, which is the barn's lantern hung off the ridge.
pub fn lantern(one: &Built) -> (Aabb, Vec<Aabb>) {
    crate::barn::lantern_at(lamp(one), one.at.y + one.eaves - 0.3)
}

/// What stops you in here.
pub fn solid(one: &Built) -> Vec<Aabb> {
    let (table, _, _) = altar(one);
    let (joinery, balusters) = rail(one);
    let (frame, pads) = kneeler(one);
    let mut out = pews(one);

    out.extend(joinery);
    out.extend(balusters);
    out.extend(frame);
    out.extend(pads);
    out.push(step(one));
    out.extend(table);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    const REACHES: f32 = 9.0;

    /// A body your size driven from `from` toward `to` for eight seconds,
    /// with the chapel's own colliders and the shell it stands in.
    fn walked(one: &Built, from: Vec3, by: &[Vec3]) -> Vec3 {
        let mut solid: Vec<Aabb> = village::shell(one)
            .into_iter()
            .map(|(_, box_)| box_)
            .collect();

        solid.extend(super::solid(one));

        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        // **By waypoints and not at the target.** Steered straight at a
        // door eight metres off, a body leaving the chancel at the side
        // meets the end of the front pew almost square on and shuffles
        // there: the wish presses it into the box and the box presses it
        // back out along the corner's diagonal. Given the mouth of the
        // aisle to make for first it walks round in one go, which is what
        // anybody playing does and what `cabin::tests` already learnt
        // against the table in spec 0282.
        for leg in by {
            for _ in 0..(4.0 / step) as u32 {
                let way = vec3(leg.x - at.x, 0.0, leg.z - at.z);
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
        }

        at
    }

    /// A point on the chapel's floor, in the room's own frame.
    fn on(one: &Built, deep: f32, along: f32) -> Vec3 {
        let low = one.inside().min.y + crate::RADIUS + 0.02;

        place(one, (deep, deep), (along, along), (low, low)).min
    }

    /// The way from inside the door to the side of the altar.
    ///
    /// Up the aisle, through the gate, along in front of the rail and up
    /// beside the altar. Written once because the two walks below are the
    /// same way taken in opposite directions, and because it is the way
    /// anybody playing takes: a body on the chancel between the altar's
    /// cloth and the rail has a hand's breadth either side, so it turns
    /// where there is room to turn and not at the corner of the altar.
    fn the_way(one: &Built) -> Vec<Vec3> {
        let (deep, wide) = room(one);
        let middle = wide * 0.5;
        let beside = middle - 1.8;
        let through = CHANCEL - 0.25;

        vec![
            on(one, deep - 0.8, middle),
            on(one, CHANCEL + 0.6, middle),
            on(one, through, middle),
            on(one, through, beside),
            on(one, 1.0, beside),
        ]
    }

    /// Spec 0285: the aisle is walked from the door to the altar rail.
    ///
    /// Eight rows of pews either side of it and a step across the end are
    /// placed by arithmetic, and nothing in that arithmetic says a body
    /// fits between them or gets up the step.
    #[test]
    fn the_chapel_is_walked_from_its_door_to_the_altar() {
        let one = built(REACHES).unwrap();
        // up to the chancel and round to the side of the altar, which is
        // the one place in here a body has to climb a step to get to
        let way = the_way(&one);
        let (from, rest) = way.split_first().unwrap();
        let to = *rest.last().unwrap();
        let ended = walked(&one, *from, rest);
        let off = ended - to;

        assert!(
            vec3(off.x, 0.0, off.z).length() < 0.45,
            "walking the chapel's aisle from {:?} to {:?} ended at {:?}",
            from,
            to,
            ended
        );
    }

    /// Spec 0285: and a body gets back out again.
    ///
    /// The step is the thing that could hold one in: `walk::over_a_step`
    /// climbs up it and what it does coming down is a different question.
    #[test]
    fn the_chapel_is_walked_back_out_of() {
        let one = built(REACHES).unwrap();
        let mut way = the_way(&one);
        way.reverse();
        let (from, rest) = way.split_first().unwrap();
        let to = *rest.last().unwrap();
        let ended = walked(&one, *from, rest);
        let off = ended - to;

        assert!(
            vec3(off.x, 0.0, off.z).length() < 0.45,
            "walking out of the chapel from {:?} to {:?} ended at {:?}",
            from,
            to,
            ended
        );
    }

    /// Spec 0285: nothing in here stands in the doorway.
    ///
    /// The same fault the cabins had in spec 0280: furniture laid out from
    /// the far wall meets the door at the other end and nobody notices
    /// until they try to come in.
    #[test]
    fn nothing_in_the_chapel_stands_inside_its_door() {
        let one = built(REACHES).unwrap();
        let (deep, wide) = room(&one);
        let stand = Aabb::from_center_size(
            on(&one, deep - crate::RADIUS - 0.1, wide * 0.5),
            vec3(
                village::DOORWAY_WIDE,
                crate::RADIUS * 2.0,
                village::DOORWAY_WIDE,
            ),
        );

        for box_ in super::solid(&one) {
            assert!(
                !box_.intersects(&stand),
                "something at {:?} stands in the chapel's doorway",
                box_.center()
            );
        }
    }

    /// Spec 0285: the tie beams are over a standing head.
    ///
    /// They are the one thing in the building drawn at the eaves and the
    /// eaves are low, this being a chapel that gets its height from its
    /// pitch rather than from its walls.
    #[test]
    fn the_chapel_has_headroom() {
        let one = built(REACHES).unwrap();
        let inside = one.inside();
        let head = Aabb::new(
            vec3(inside.min.x, inside.min.y + 0.05, inside.min.z),
            vec3(
                inside.max.x,
                inside.min.y + STEP_UP + crate::RADIUS * 2.0 + crate::walk::RIDES,
                inside.max.z,
            ),
        );

        for beam in trusses(&one) {
            assert!(
                !beam.intersects(&head),
                "a roof timber at {:?} is in the head of anybody standing in \
                 the chapel, whose floor is at {}",
                beam.center(),
                inside.min.y
            );
        }
    }

    /// Spec 0285: no lancet is a way out of the building.
    ///
    /// **Arithmetic and not a walk.** `village::tests::nobody_walks_out_through_a_window`
    /// drops a body in the middle of the room and drives it at each hole,
    /// and in here the pews stand between the middle of the nave and both
    /// side walls, so it never reaches one and would pass whatever the
    /// lancets were. A lancet is the tallest opening in the village by a
    /// long way and the only one that was ever close to being a door.
    ///
    /// **Narrow or high, and not both**, which is the reading that test
    /// already took: nothing under a body's width lets one by whatever its
    /// sill, and nothing over a stride up can be stepped onto however wide
    /// it is. The window over the altar is a metre across and held by its
    /// sill alone.
    #[test]
    fn no_lancet_is_a_way_out_of_the_chapel() {
        let one = built(REACHES).unwrap();
        let low = one.inside().min.y;

        for hole in openings(&one).unwrap() {
            if hole.kind != Hole::Lancet {
                continue;
            }

            assert!(
                hole.wide < crate::RADIUS * 2.0 || hole.low > low + crate::walk::STEP,
                "the lancet at {:?} is {} wide against a body of {} and its \
                 sill is {} up against a stride of {}",
                hole.middle,
                hole.wide,
                crate::RADIUS * 2.0,
                hole.low - low,
                crate::walk::STEP
            );
        }
    }

    /// Spec 0285: the lancets are glazed and not panelled over.
    ///
    /// The first cut drew each surround as one box the size of the opening,
    /// which is a slab over the hole. Every piece of stone in a surround
    /// has to leave the hole itself clear, and the only thing in it is the
    /// glass.
    #[test]
    fn a_lancet_is_a_hole_and_not_a_panel() {
        let one = built(REACHES).unwrap();
        let holes: Vec<_> = openings(&one)
            .unwrap()
            .into_iter()
            .filter(|hole| hole.kind == Hole::Lancet)
            .collect();

        assert!(holes.len() >= 10, "{} lancets is not a chapel", holes.len());

        for hole in holes {
            let across = if hole.looks.x.abs() > 0.5 {
                Vec3::Z
            } else {
                Vec3::X
            };
            // the middle of the opening, pulled a little in from each edge
            let clear = Aabb::from_center_size(
                vec3(hole.middle.x, (hole.low + hole.high) * 0.5, hole.middle.z)
                    + hole.looks * (village::WALL * 0.25),
                across * (hole.wide - 0.08)
                    + Vec3::Y * (hole.high - hole.low - 0.08)
                    + hole.looks.abs() * 0.04,
            );

            for (box_, what) in glazing(&one) {
                if what == Looks::Glass {
                    continue;
                }

                assert!(
                    !box_.intersects(&clear),
                    "stone at {:?} stands across the lancet at {:?}",
                    box_.center(),
                    hole.middle
                );
            }
        }
    }

    /// Spec 0285: a pew's back is boards and not a panel.
    ///
    /// Seven rows of solid panel close each other off down the nave and
    /// read as one wall the colour of a plank, which is what the first
    /// build drew. Sample a row across at the board's own height and at
    /// the gap above it: the gap has to be open where the board is shut,
    /// and the only things standing in it are the two ends.
    #[test]
    fn a_pew_back_is_boards_and_not_a_panel() {
        let one = built(REACHES).unwrap();
        let (_, wide) = room(&one);
        let low = one.inside().min.y;
        let boxes = pews(&one);
        let deep = PEWS_FROM + 0.03;
        let steps = 120;

        let shut_at = |up: f32| {
            (0..=steps)
                .filter(|n| {
                    let along = wide * *n as f32 / steps as f32;
                    let at = place(&one, (deep, deep), (along, along), (low + up, low + up)).min;

                    boxes.iter().any(|b| b.contains_point(at))
                })
                .count()
        };

        let board = shut_at(PEW_SEAT + PEW_SLOT + PEW_BOARD * 0.5);
        let open = PEW_BACK - PEW_RAIL - (PEW_SEAT + PEW_SLOT + PEW_BOARD);
        let gap = shut_at(PEW_SEAT + PEW_SLOT + PEW_BOARD + open * 0.5);

        assert!(
            board * 2 > steps,
            "the board in a pew's back shuts {} of {} across the row, so \
             this is measuring the wrong height",
            board,
            steps
        );
        assert!(
            gap * 4 < board,
            "the gap above the board shuts {} of {} across the row against \
             the board's {}, which is not daylight",
            gap,
            steps,
            board
        );
    }

    /// Spec 0285: a pew end is shaped and not a plank.
    ///
    /// It was one board, square from the floor to the top, which is a
    /// shape no bench has ever been. Sample down the end's own line at
    /// the knee and again above the shoulder: the first has to be the
    /// full depth of the pew and the second the depth of the back.
    #[test]
    fn a_pew_end_is_shaped_and_not_a_plank() {
        let one = built(REACHES).unwrap();
        let (_, wide) = room(&one);
        let low = one.inside().min.y;
        let boxes = pews(&one);
        let along = wide * 0.5 - AISLE * 0.5 - END_THICK * 0.5;
        let steps = 100;
        let span = PEW_DEEP + 0.1;

        let shut_at = |up: f32| {
            (0..=steps)
                .filter(|n| {
                    let deep = PEWS_FROM - 0.05 + span * *n as f32 / steps as f32;
                    let at = place(&one, (deep, deep), (along, along), (low + up, low + up)).min;

                    boxes.iter().any(|b| b.contains_point(at))
                })
                .count()
        };

        let knee = shut_at(END_FOOT + 0.1);
        let head = shut_at(PEW_SEAT + PEW_SLOT + END_SHOULDER + 0.02);

        assert!(
            knee * 3 > steps * 2,
            "the end shuts {} of {} down the pew at the knee, so this is \
             measuring the wrong line",
            knee,
            steps
        );
        assert!(
            head * 2 < knee,
            "above the shoulder the end still shuts {} of {} against the \
             knee's {}, so it is the same plank the whole way up",
            head,
            steps,
            knee
        );
    }

    /// Spec 0285: the rail is crossed at the gate and nowhere else.
    ///
    /// A rail with a way round it is a rail nobody has to use, and the
    /// gate is the only thing that makes the aisle the way to the altar.
    /// The two walks above prove the gate is open; this one drives a body
    /// at the rail off the aisle and wants it stopped.
    #[test]
    fn the_rail_is_crossed_only_at_the_gate() {
        let one = built(REACHES).unwrap();
        let (_, wide) = room(&one);

        for along in [0.7, 1.7, wide - 1.7, wide - 0.7] {
            let from = on(&one, RAIL_AT + 1.1, along);
            let to = on(&one, 0.6, along);
            let into = (on(&one, 1.0, along) - on(&one, 0.0, along)).normalize_or_zero();
            let ended = walked(&one, from, &[to]);
            let past = (ended - on(&one, RAIL_AT, along)).dot(into);

            assert!(
                past > 0.0,
                "a body walked at the rail {} along the room ended {} past \
                 its line, at {:?}",
                along,
                -past,
                ended
            );
        }
    }

    /// Spec 0285: the kneeler stands on something.
    ///
    /// It was a board floating nine centimetres off the floor with
    /// nothing holding it up, which from a seat away is a plank somebody
    /// left leaning. Every pad wants brackets under it that reach the
    /// floor, and more than one, since a thing on one leg is a lectern.
    #[test]
    fn the_kneeler_is_held_up() {
        let one = built(REACHES).unwrap();
        let low = one.inside().min.y;
        let (frame, pads) = kneeler(&one);

        for pad in pads {
            let under = frame
                .iter()
                .filter(|b| {
                    b.min.y < low + 0.02
                        && b.max.x > pad.min.x
                        && b.min.x < pad.max.x
                        && b.max.z > pad.min.z
                        && b.min.z < pad.max.z
                })
                .count();

            assert!(
                under > 1,
                "the kneeler pad at {:?} has {} brackets under it reaching \
                 the floor, so it is standing on air",
                pad.center(),
                under
            );
        }
    }
}
