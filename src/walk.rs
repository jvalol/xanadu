//! Getting about on foot: along the floor, up a step, and down under gravity.
//! Spec 0007.
//!
//! The arcade had none of this. You were a sphere pushed horizontally against
//! boxes that run from the floor to the ceiling, on a plane at y nought, and
//! your height never changed because nothing in the building was ever at a
//! different height. A stair is the first thing that is.
//!
//! Nothing here draws or reads a key, so all of it is checked without a window.

use blitzkit::collision::{move_and_slide_turned, Aabb, Obb, Sphere};
use glam::{vec3, Vec3, Vec3Swizzles};

/// How fast you gather speed falling, and the fastest you fall.
///
/// Not the solver's 9.81. The arcade is not pretending to be the world and a
/// real g over the height of one room is a drop you cannot see the start of.
/// This is enough to put you back on the floor at once and slow enough that
/// walking off the top step reads as walking down rather than as dropping.
pub const FALL: f32 = 22.0;
pub const FASTEST: f32 = 9.0;

/// How hard a jump pushes off, in the same units as [`FASTEST`] and against
/// the same [`FALL`]. Spec 0203.
///
/// **Measured off the one jump that has to work**, which is out of the pool.
/// Spec 0201 made that basin two metres deep and `spa::afloat` floats you
/// with your eyes over the water, so your feet in the water are 1.52 under
/// the deck, and [`STEP`] takes the last 0.42 of that. Seven gives a rise of
/// 1.11, which clears it with a hand's breadth to spare and nothing like
/// enough to reach anything a room keeps out of reach.
///
/// It is a tall jump by the world's standards and an ordinary one by this
/// kind of game's: the number works out within a centimetre of the jump
/// every first-person game of the nineties had, which is not a coincidence
/// so much as the same problem being solved against the same obstacle.
pub const JUMP: f32 = 7.0;

/// How high a thing you walk over rather than into.
///
/// The whole of why this file exists. `move_and_slide` turns the part of a
/// movement that is into a surface into movement along it, and the engine does
/// that correctly: walked at a step it reports the top edge rather than the
/// face, with a normal that leans up. But at a walking pace the part that is
/// available to be turned is tiny. You cover 0.07 of ground in a frame, and
/// 0.07 pushed against a rounded edge comes out as hundredths of a unit of
/// height. Measured over three seconds walking straight at a step, with gravity
/// off so nothing could undo it:
///
/// ```text
/// riser   reached
/// 0.10     0.00
/// 0.20     0.00
/// 0.30     0.01
/// 0.45     0.00
/// ```
///
/// It does not climb. It grinds. So a step is climbed by being stepped over:
/// the move is tried again from this much higher up and then let back down,
/// which is what every character controller does and what this one never had.
pub const STEP: f32 = 0.42;

/// How much of the movement you have to lose before it is worth trying again
/// from higher up.
///
/// Almost none of it, which is not where this started. The guess was that
/// losing most of your speed is what a step feels like and losing a little is
/// what sliding along a wall feels like, so the threshold was 0.7.
///
/// A shallow step is the case that breaks it. The engine reports a step's top
/// edge with a normal that leans more upright the lower the step is, and the
/// more upright that normal, the more of your speed the slide hands back. At a
/// riser of 0.05 it hands back enough to look unobstructed, so nothing was
/// tried, and the hair of height the slide did win was taken off again by the
/// same frame's gravity. The one riser too small to be in the way was the one
/// you could not get over.
///
/// So anything at all in the way is worth a look, and what decides it is
/// [`over_a_step`], which takes the climb only if it actually got you further
/// along the floor and found something to stand on. That is a real test. A
/// number for how blocked is blocked enough is a guess.
pub const BLOCKED: f32 = 0.995;

/// How high a rise is still the ground under you rather than something
/// in your way.
///
/// **Because a sphere cannot get near a lip, and a ramp is all lips.**
/// Everything above is about a step: you are stopped by a riser, lifted
/// over it, and carried forward far enough to be standing on the tread,
/// which is a reach of most of a radius. On a stair that happens once a
/// tread and nobody can see it. Bifröst is a slope, so its treads are
/// 0.12 long and every single frame was a step: every frame took the
/// reach as well as its own movement, and the climb ran at roughly twice
/// the pace it was given. Worse, the overrun was per frame rather than
/// per second, so the bridge was quicker the better the screen. Measured
/// from the foot to the top, against a run of 23.5 a second:
///
/// ```text
/// frames   metres a second
///   60          39.9
///   90          43.2
///  120          47.3
///  144          50.9
/// ```
///
/// So a shallow rise is taken out of the way instead. A box whose top is
/// no more than this above your feet cannot stop you, and [`standing_at`]
/// may lift you onto one, which between them turn a fine staircase back
/// into the slope it is drawn as. Nothing is lost: a rise this small was
/// already climbable, since `STEP` is four times it. What changes is that
/// it is walked rather than stepped.
///
/// A doorstep, near enough. It is only the floor of the allowance: what
/// counts as ground further off is [`rides`], which reads the same
/// gradient `RAMPS` does, since this is the same question those two ask.
pub const RIDES: f32 = 0.1;

/// How high the ground may stand over your feet, this far away, and
/// still be ground.
///
/// **A height on its own cannot tell a ramp from a step.** Walking up
/// Bifröst at a run, the deck a sphere's reach in front of your feet is
/// a fifth of a metre above them and the deck at the far end of the
/// frame's movement is another fifth: four tenths in all, which is a
/// step, and no fixed ceiling admits that without admitting the stair
/// out of the cellar too. What tells them apart is gradient, which is
/// what `RAMPS` already is. A step is 0.42 over a tread of 0.3 and this
/// refuses it at any distance; the bridge is 0.475 to one and this takes
/// it the whole way.
pub fn rides(away: f32) -> f32 {
    RIDES + RAMPS * away.max(0.0)
}

/// How fast you may gain height, in units a second.
///
/// A step is climbed whole and in one frame, which is right: half way up a
/// riser is nowhere. What was wrong is that nothing paced them. At four units a
/// second a tread is crossed in a fifteenth of a second and the riser over it
/// went by in the same frame, so the stair out of the cellar was climbed at
/// better than three units a second upwards and a flight went past in under a
/// second.
///
/// So the climb is rationed rather than slowed. A step costs its own height out
/// of a budget that fills at this rate, and until the budget covers the next
/// riser the body simply walks into it. The stair paces you, and it paces you
/// by the one thing a stair actually is, which is height.
///
/// Tuned by watching it rather than by arithmetic. A fifth of the walking
/// speed is the ratio a person climbs at, and in here it came out at five and a
/// half seconds for the flight out of the cellar, which Jake called too slow in
/// the same breath as the first number was too fast. This is two and a third
/// seconds for the same flight.
pub const CLIMBS: f32 = 2.4;

/// How steep a surface may be before going up it counts as climbing.
///
/// **Because a ramp is not a stair and `CLIMBS` cannot tell them
/// apart.** The budget above is the right idea for a flight of steps
/// and the wrong one for a slope. Bifröst rises twenty six metres, so
/// at 2.4 a second the climb was floored at eleven seconds however
/// fast you were moving, and the pacing arrived as a stop at every
/// riser: Jake, twice, that the walk up it is slow and jittery. Making
/// the treads finer made it worse, because it bought eight hundred
/// stops where there had been a hundred and sixty seven.
///
/// What actually tells the two apart is not the height of a riser but
/// whether any ground was covered while gaining it. A stair is height
/// with no progress; a ramp is height in proportion to progress. So a
/// frame is charged only for what it gained beyond this ratio of what
/// it travelled, and the bridge, whose steepest pitch is 0.475, costs
/// nothing at all.
pub const RAMPS: f32 = 0.6;

/// What a frame's movement costs the climb budget: the height it
/// gained less the part of that a slope would account for.
pub fn climbed(rose: f32, along: f32) -> f32 {
    (rose - along * RAMPS).max(0.0)
}

/// A world of square boxes, read as boxes that happen not to be turned.
///
/// **The seam, and it is meant to be seen.** Spec 0136 wants a building
/// standing on curved ground, where a levelled structure is a turned box.
/// Everything below this line now works in those terms; everything above it
/// in the building still names its rooms with `Aabb`, because moving that
/// reaches every room and is a change of its own.
///
/// So this is where the one becomes the other, named once rather than
/// written at five call sites, and the day a room hands over a turned box
/// it stops being called for that room rather than being edited.
pub fn upright(solid: &[Aabb]) -> Vec<Obb> {
    solid.iter().map(Obb::from_aabb).collect()
}

/// The boxes that can stop you, which is not all of them: one whose top is
/// no higher than [`RIDES`] over your feet is ground to walk on.
fn in_the_way(at: Vec3, solid: &[Obb]) -> Vec<Obb> {
    solid
        .iter()
        .copied()
        .filter(|box_| {
            // **Asked of the upright bounds and not of the box.** This is
            // a filter: what it decides is whether a box is worth
            // sweeping, and a turned box's bounds are a little larger than
            // the box, so it keeps a few that the sweep then finds are not
            // in the way. The other way round would be a body walking
            // through a wall. Engine spec 0035.
            let held = box_.bounds();
            let near = glam::vec2(
                at.x.clamp(held.min.x, held.max.x) - at.x,
                at.z.clamp(held.min.z, held.max.z) - at.z,
            );

            held.max.y > at.y + rides(near.length())
        })
        .collect()
}

/// Where a sphere of this radius sits when its feet are at `at`.
fn body(at: Vec3, radius: f32) -> Sphere {
    Sphere::new(at + Vec3::Y * radius, radius)
}

/// Moves one frame through the air: wherever you are pointed, stopped by
/// whatever is in the way, and nothing else. Spec 0138.
///
/// **The walk with the three things taken out that make it a walk**, which
/// is how spec 0041 already describes flight: gravity, the floor and the
/// step. What it keeps is the one thing flight had thrown away with them,
/// which is that a wall is a wall. Jake: *fly should respect things like
/// the ground or objects, but still able to go up and around in space*.
///
/// **Its own filter and not `in_the_way`.** That one keeps a box only if
/// its top stands over your feet, which is the right question for a walker
/// and the wrong one for a body coming down on something: the floor you are
/// about to land on tops out just below your feet, so it would be dropped
/// and you would sink through it. This keeps whatever the body can reach
/// this frame, in any direction, which is the question flight asks.
///
/// **Two spheres and not one, since spec 0266.** Jake, 2026-12-11, with a
/// picture of the baths' ceiling from underneath it and the garden showing
/// through: *i can still see through the ceiling from the pool hottub and
/// spa room.* His readout says the rest: a body stopped at -4.50 under a
/// ceiling at -3.60, which is the collision sphere's top exactly, and an
/// eye at -2.95, which is 0.65 m the other side of the slab. The flight
/// was stopping and the camera was not in the body it stopped.
///
/// A sphere of `radius` reaches `2 * radius` off the floor and the eye
/// sits at `eye`, which is 1.55 against 0.90. What wants colliding is a
/// capsule from the feet to the eye, and `move_and_slide_turned` slides a
/// sphere, so this slides two of them, one at each end, and keeps the
/// shorter move. Straight up into a ceiling the head stops first, which is
/// the fault; straight down onto a floor the feet do, which is why the
/// foot sphere cannot simply be moved up to the eye.
pub fn flies(at: Vec3, wish: Vec3, radius: f32, eye: f32, dt: f32, solid: &[Obb]) -> Vec3 {
    if wish.length_squared() <= 1e-6 {
        return at;
    }

    let middle = at + Vec3::Y * radius;
    let reach = radius + (eye - radius).max(0.0) + wish.length() * dt;
    let near: Vec<Obb> = solid
        .iter()
        .copied()
        .filter(|box_| {
            let held = box_.bounds();

            (held.min.x - reach..=held.max.x + reach).contains(&middle.x)
                && (held.min.y - reach..=held.max.y + reach).contains(&middle.y)
                && (held.min.z - reach..=held.max.z + reach).contains(&middle.z)
        })
        .collect();

    // the feet, and the eye, each slid on its own and read back as where
    // the body would be
    let under = move_and_slide_turned(body(at, radius), wish, dt, &near) - Vec3::Y * radius;
    let over = move_and_slide_turned(Sphere::new(at + Vec3::Y * eye, radius), wish, dt, &near)
        - Vec3::Y * eye;

    match (under - at).length_squared() <= (over - at).length_squared() {
        true => under,
        false => over,
    }
}

/// Moves one frame: along the floor, over anything no taller than a step, and
/// down under gravity. Gives back where you are and how fast you are falling.
///
/// The three are in that order for a reason. Stepping up before falling means a
/// stair climbed on the way up is a stair walked down on the way back, by the
/// same code and with nothing that knows which way you are going.
pub fn walk(
    at: Vec3,
    wish: Vec3,
    falling: f32,
    radius: f32,
    dt: f32,
    solid: &[Aabb],
    may_climb: bool,
) -> (Vec3, f32) {
    walk_turned(at, wish, falling, radius, dt, &upright(solid), may_climb)
}

/// The same against boxes that can be turned, which is what a building
/// standing on curved ground is made of. Spec 0136.
///
/// **Its own name rather than a parameter on the one above**, which is the
/// shape the engine's `move_and_slide_turned` already takes next door and
/// for the same reason: every room in this building names its boxes square
/// today, and twenty call sites should not have to say so.
///
/// The square face costs one map over a list the caller has just built
/// fresh anyway. The day a room hands over a turned box it calls this
/// instead, and the map goes with it.
#[allow(clippy::too_many_arguments)]
pub fn walk_turned(
    at: Vec3,
    wish: Vec3,
    falling: f32,
    radius: f32,
    dt: f32,
    solid: &[Obb],
    may_climb: bool,
) -> (Vec3, f32) {
    let mut at = at;
    let mut climbed = false;

    if wish.length_squared() > 1e-6 {
        // and only against what can actually stop you, per `RIDES`
        let walls = in_the_way(at, solid);
        let flat = move_and_slide_turned(body(at, radius), wish, dt, &walls) - Vec3::Y * radius;
        let got = (flat.xz() - at.xz()).length();
        let wanted = wish.length() * dt;

        at = if got < wanted * BLOCKED && may_climb {
            over_a_step(at, flat, wish, radius, dt, solid)
        } else {
            flat
        };
        climbed = at.y > flat.y + 1e-4;
    }

    // Stuck to the ground on the way down, if you were on it to start with.
    //
    // The other half of the step, and it was missing. Walking down a stair you
    // leave each tread at the top and fall to the next, and falling starts at
    // nothing: a riser of a quarter takes nine frames to fall and a tread of
    // 0.3 takes four to cross. So you never land on the next tread, you sail
    // out over the whole flight and come down somewhere near the bottom of it.
    // Which is what running off a staircase really does, and is not what
    // walking down one should feel like.
    //
    // Only a step's worth, and only if there is something there. Further than
    // that is a drop and a drop is meant to be fallen.
    //
    // Not on a frame you have just stepped up on, which undid every step up a
    // stair: you climb onto the next tread before you are over it, so what is
    // under your feet is still the tread you left, and this put you straight
    // back on it. One of the two always wins and it has to be the step.
    if falling == 0.0 && !climbed {
        // and up onto a rise as well as down off one, by as much as the
        // ground you asked to cover says a slope would have risen:
        // walking a ramp is being set down a little higher than you set
        // off.
        //
        // **What you asked for and not what you got.** Read off the
        // distance actually covered, a body that is blocked covers
        // nothing, so the allowance falls to a doorstep and the ramp over
        // its head is out of reach: at an eighteenth of a second, which is
        // a metre and a quarter a frame at the bridge's carried pace, a
        // body that ended half a metre under Bifröst's deck stayed there
        // for the rest of the run, blocked at eight millimetres a frame
        // with the deck 0.49 over it and `over_a_step` refusing anything
        // past `STEP`. Spec 0136, and Jake's call: use what you asked for.
        //
        // What it costs is that being stopped no longer shortens the
        // reach, so a blocked body is set down on a rise it would have
        // walked onto had it got there. That is the same rise either way;
        // what changes is only whether arriving is required first.
        let asked = wish.length() * dt;

        if let Some(ground) = standing_at(at, at.y - STEP, at.y + rides(asked), solid) {
            // **And never down past a riser you are standing against.**
            // Spec 0307. A rise between what this can lift you onto and
            // what stops you dead is a hole: the rock's courses rise 0.14
            // where `rides` at a walk reaches 0.13, so the tread ahead was
            // seven millimetres over this window's top, the search went on
            // down and found the world's own ground four tenths below, and
            // the body was set there, inside the rock. It then walked on
            // the spot for ever, because every frame did it again.
            //
            // A sphere is what hid it. The riser was in the way and the
            // body was not stopped by it: a sphere meeting a 0.14 lip
            // rolls up the edge and covers 0.0498 of the 0.05 it asked
            // for, against a `BLOCKED` of 0.995, so `over_a_step` never
            // ran and the step that would have carried it up was never
            // asked for.
            //
            // So when there is a top overhead within a step, this leaves
            // the height alone. One frame later the body is further into
            // the riser, is properly stopped by it, and climbs it the way
            // anything else is climbed.
            let riser =
                ground < at.y && standing_at(at, at.y + rides(asked), at.y + STEP, solid).is_some();

            if !riser {
                at.y = ground;
            }
        }
    }

    // and down. Carried as a speed rather than a distance so a drop builds up,
    // and reset the moment the ground stops you, or stepping off a kerb would
    // have you still falling at the bottom of the stair.
    let falling = (falling + FALL * dt).min(FASTEST);
    let under = move_and_slide_turned(body(at, radius), Vec3::NEG_Y * falling, dt, solid)
        - Vec3::Y * radius;
    // **Both ends of it**, since `falling` runs negative on the way up and
    // the reading has to turn round with it. Written only as "did you get
    // as far down as you asked", a jump reported itself landed on its own
    // first frame, because rising is further up than standing still is:
    // space pressed and the floor stayed under your feet.
    let asked_to = at.y - falling * dt * 0.5;
    let landed = if falling < 0.0 {
        // your head, and the rest of the rise is gravity's
        under.y < asked_to
    } else {
        under.y >= asked_to
    };

    (under, if landed { 0.0 } else { falling })
}

/// Out of anything you are standing inside, sideways.
///
/// Everything else in this file is about you moving and the room holding still,
/// which is what `move_and_slide` is for and was the whole of getting about
/// until something in the building moved. A bookcase on a hinge sweeps the
/// floor in front of it, and the floor in front of it is where you stand to
/// pull the book: it swung through the viewer, which from the inside is the
/// shelves passing through your eye.
///
/// Sideways only. Being pushed out of a thing is one problem and being lifted
/// onto it is another, and a door that put you on top of itself would be worse
/// than one that went through you.
pub fn shoved(at: Vec3, radius: f32, leaves: &[(Vec3, glam::Quat, Vec3)]) -> Vec3 {
    let mut at = at;

    // twice over, because being pushed out of one leaf can put you into the
    // other, and the two of them meet at the opening
    for _ in 0..2 {
        for (middle_of, turn, half) in leaves {
            let middle = at + Vec3::Y * radius;
            if (middle.y - middle_of.y).abs() > half.y + radius {
                continue;
            }

            // into the leaf's own frame, where it is square again. The box it
            // fills on the room's axes is no use for this: at forty five
            // degrees that box is half as big again as the shelf is, so which
            // way is out of it is not which way is out of the shelf, and a
            // closing leaf shoved you along itself and then swept through you.
            let local = turn.inverse() * (middle - *middle_of);
            let near = vec3(
                local.x.clamp(-half.x, half.x),
                0.0,
                local.z.clamp(-half.z, half.z),
            );
            let away = vec3(local.x - near.x, 0.0, local.z - near.z);
            let gap = away.length();

            if gap > 1e-6 {
                if gap < radius {
                    at += *turn * (away / gap * (radius - gap + 1e-3));
                }
                continue;
            }

            // dead inside it, where there is no direction out: the nearest face
            // of the shelf, which is its front or its back and not its end
            let sides = [
                (half.x - local.x.abs(), Vec3::X * local.x.signum()),
                (half.z - local.z.abs(), Vec3::Z * local.z.signum()),
            ];
            let out = sides
                .iter()
                .copied()
                .min_by(|one, other| one.0.total_cmp(&other.0));

            if let Some((deep, way)) = out {
                at += *turn * (way * (deep + radius + 1e-3));
            }
        }
    }

    at
}

/// The highest thing you could stand on at this spot, between two heights.
///
/// A ray straight down, and the only part of getting about that is not about
/// how wide you are. Which is the whole lesson of this file. The body has a
/// width because the eye sits in it and a camera with its near plane at a tenth
/// cannot be let up against a wall, and because every gap in this building was
/// measured for somebody 0.9 across. None of that has anything to say about
/// what is under your feet.
///
/// Asked with the body instead, every answer came back wrong in a different
/// way. A sphere leaving a tread hangs on its lip and a sphere on a lip cannot
/// go down. A sphere walked at a step rides its edge and creeps up a wall of
/// any height, given frames. And a sphere raised by one riser meets the next
/// riser but one, so a tread had to be deeper than the body was wide: 0.7, for
/// a stair that would look right at 0.3.
fn standing_at(at: Vec3, from: f32, to: f32, solid: &[Obb]) -> Option<f32> {
    // **Dropped onto rather than read off.** On a square box the top under
    // you is `max.y` and the footprint test is four comparisons. On a
    // turned one the world vertical meets the top face somewhere the turn
    // decides, so this falls a ray from the highest height worth standing
    // at and takes what it lands on. Engine spec 0035's `ray_turned`.
    //
    // **Each ray starts over its own box and not at `to`.** A ray that
    // begins inside a box answers no distance at all, which is the honest
    // answer to how far to the surface and the wrong one here: started at
    // `to`, every box whose top stands above the range read as ground at
    // exactly `to` and the filter below let it through. Five rooms' walk
    // tests said so at once, which is the shape of a fault that is one
    // line and everywhere.
    //
    // **And asked of the top face itself rather than of a ray.** A ray
    // takes the first surface it meets, and a turned box stands a little
    // inside its own upright bounds, so a ray dropped a hair outside the
    // near face comes down that face and meets it partway: at Bifröst's
    // landing the parapet leans two thirds of a degree, the step probe
    // landed a millimetre off it, and the ray entered at 0.354, which is
    // inside a step where the parapet's real top at 0.603 is not. The body
    // climbed it and walked off the far side.
    //
    // So this crosses the upright line through the spot with the plane the
    // top face lies in, and keeps the answer only where that crossing is
    // on the face. A face seen edge-on has no answer and is not a floor.
    solid
        .iter()
        .filter_map(|box_| {
            let up = box_.turn * Vec3::Y;

            if up.y.abs() < 1e-4 {
                return None;
            }

            let face = box_.at + up * box_.half.y;
            let top = face.y - (vec3(at.x, face.y, at.z) - face).dot(up) / up.y;
            let own = box_.turn.inverse() * (vec3(at.x, top, at.z) - box_.at);

            (own.x.abs() <= box_.half.x + 1e-4 && own.z.abs() <= box_.half.z + 1e-4).then_some(top)
        })
        .filter(|top| *top > from && *top <= to)
        .fold(None, |best: Option<f32>, top| {
            Some(best.map_or(top, |best| best.max(top)))
        })
}

/// Up onto whatever is in front of you, if it is no more than a step up and you
/// can get along once you are on it.
///
/// What is in front of you is asked a body's length ahead, because that is how
/// far your weight has to travel to be over it, and asked straight down,
/// because what is there is a question about the floor and not about you.
fn over_a_step(at: Vec3, flat: Vec3, wish: Vec3, radius: f32, dt: f32, solid: &[Obb]) -> Vec3 {
    // the way you were stopped, which is not the way you were going. Walk at a
    // step on the diagonal and `move_and_slide` takes you along it: what is
    // left is the part it refused, and that part points straight at whatever
    // stopped you. Probing along the way you were going instead puts the probe
    // off to one side by however much of the movement was sideways, and the
    // pool found that: stopped 0.38 from a tread, probing 0.36, and told there
    // was no step there.
    let refused = (at + wish * dt) - flat;
    let way = vec3(refused.x, 0.0, refused.z);
    let way = if way.length_squared() > 1e-8 {
        way.normalize()
    } else {
        wish.normalize_or_zero()
    };

    // and more than one reach, lowest first. A sphere stopped by a riser rests
    // on its top edge rather than its face, so its feet stop short by
    // sqrt(2rh - h²), which at a full step is a whole radius and at a shallow
    // one is much less. One reach either lands in front of the tread or sails
    // over it onto the next one up, which is a step and a half and not a step.
    // and more than one reach, nearest and lowest first. A sphere stopped by a
    // riser rests on its top edge rather than its face, so its feet stop short
    // by sqrt(2rh - h²), which at a full step is a whole radius and at a
    // shallow one is much less. One reach either lands in front of the tread or
    // sails over it onto the next one up, which is a step and a half.
    // **A step is measured from what you are standing on.** The lift
    // below sets you down a finger's width over the step rather than
    // flush on it, so a body part way up a stair is carrying that
    // clearance with it, and read off its own feet the next riser is
    // that much shorter than it is. Climbing Bifröst the clearance is
    // there every frame: the kerb stands 0.52 over the deck against a
    // step of 0.42, and 0.08 of float was most of what is between them.
    let feet = standing_at(at, at.y - STEP, at.y + 1e-3, solid).unwrap_or(at.y);
    let found = [0.7f32, 1.0, 1.4]
        .iter()
        .filter_map(|reach| {
            let probe = flat + way * (radius * reach);

            standing_at(probe, at.y + 1e-3, feet + STEP, solid).map(|top| (top, *reach, probe))
        })
        .min_by(|one, other| one.0.total_cmp(&other.0).then(one.1.total_cmp(&other.1)));
    let Some((top, _, probe)) = found else {
        return flat;
    };

    // and there has to be room to stand there, which is not the same question.
    // A step you can put a foot on with a wall just above it is a wall.
    let raised = move_and_slide_turned(body(at, radius), Vec3::Y * (top - at.y), 1.0, solid)
        - Vec3::Y * radius;
    if raised.y < top - 1e-3 {
        return flat;
    }

    // onto the step and not merely level with it.
    //
    // Lifted where it stood, the body is at the new height and still hanging
    // over the drop, because what stopped it was the step's own edge: it cannot
    // get closer by walking. The next frame finds nothing under it at that
    // height, puts it back down on what it climbed off, and the whole thing
    // repeats for ever. Out of the pool that was the fault exactly.
    //
    // A finger's width of clearance over the tread as well. Resting flush on a
    // surface counts as touching it, and the sweep below then refuses the
    // sideways movement and judges the step to have gained nothing.
    // carried there rather than put there. Placing the body at the probe point
    // walks it through whatever is between, and down the cellar stair it put it
    // outside the world: it fell to minus twenty eight and kept going.
    let up = vec3(at.x, top + 0.08, at.z);
    let lifted = move_and_slide_turned(
        body(up, radius),
        vec3(probe.x - at.x, 0.0, probe.z - at.z),
        1.0,
        solid,
    ) - Vec3::Y * radius;

    // and that is the whole of the step. It used to walk again from there,
    // a second `wish * dt` on top of the carry, which is the fault spec 0054
    // recorded and could not catch: a step is being put on top of the thing
    // in your way, not a free frame's walking for having been stopped.
    //
    // On a stair it hardly shows, because the step fires once per tread and
    // the carry is most of the tread anyway. Against Bifrost's kerb it fired
    // every frame: the probe reads the deck through the verge and calls it a
    // step, the carry is refused by the kerb and gains nothing, and the
    // second walk was pure speed. Peak along the deck went 45.3 a second
    // against 23.5 going straight.
    if (lifted.xz() - at.xz()).length() <= (flat.xz() - at.xz()).length() {
        return flat;
    }

    lifted
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    const RADIUS: f32 = crate::RADIUS;
    const SPEED: f32 = 4.2;
    const DT: f32 = 1.0 / 60.0;

    /// A floor with its top at nought, and one step of `riser` from x two on.
    fn a_step(riser: f32) -> Vec<Aabb> {
        vec![
            Aabb::from_center_size(vec3(0.0, -1.0, 0.0), vec3(40.0, 2.0, 40.0)),
            Aabb::from_center_size(
                vec3(8.0, riser * 0.5 - 1.0, 0.0),
                vec3(12.0, 2.0 + riser, 40.0),
            ),
        ]
    }

    /// Walks at +x for a while and says where it ends up.
    fn walked(solid: &[Aabb], from: Vec3, seconds: f32) -> Vec3 {
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / DT) as usize {
            let (next, fell) = walk(at, Vec3::X * SPEED, falling, RADIUS, DT, solid, true);
            at = next;
            falling = fell;
        }

        at
    }

    /// Spec 0136: nothing in here knows where it is.
    ///
    /// **Why a curved world wants this said out loud.** A sphere cannot be
    /// walked with one up, so the plan is to walk in a frame that follows
    /// you: the ground under your feet is level, the frame is re-centred on
    /// you, and what this file is handed is the scene expressed in it. That
    /// only works if the answer depends on where things are relative to
    /// you and never on where they are relative to the origin.
    ///
    /// It already does. Every height in here is an offset or a comparison
    /// against a box it was given, and every x and z is a difference or a
    /// clamp. This holds that, so the next hand to edit the file cannot
    /// quietly take it away by reaching for an absolute.
    ///
    /// **Not to the last bit, and the reason is not precision.** The same
    /// walk with the scene moved ends up to a centimetre and a half along
    /// from where it ends here. That is not float error growing with
    /// distance: at a ten metre shift it is 0.0158 and at a thousand it is
    /// 0.0146. It is a threshold. A step is climbed whole in one frame, per
    /// `STEP` and `BLOCKED` above, so a hair of difference moves which
    /// frame that happens on and the body is a fraction of one frame's
    /// walk ahead or behind for the rest of the flight.
    ///
    /// So what is held is a flat bound rather than an exact answer: under
    /// one frame's walk at any offset, which is what catches an absolute
    /// creeping in, since that would grow with the shift instead.
    ///
    /// **Translation and not rotation.** Turning the scene is the other
    /// half and cannot be tested here: rotating an `Aabb` gives a box that
    /// is no longer axis aligned, and this file takes `Aabb`s. That is the
    /// static world's type, which spec 0136 names as the change that has to
    /// come first.
    #[test]
    fn walking_does_not_depend_on_where_the_scene_stands() {
        let riser = 0.3;
        let here = a_step(riser);
        let from = vec3(-6.0, 0.0, 0.0);
        let went = walked(&here, from, 3.0);
        let a_frame = SPEED * DT;

        for shift in [
            vec3(10.0, 0.0, 0.0),
            vec3(100.0, 0.0, 0.0),
            vec3(1000.0, 0.0, 0.0),
            vec3(0.0, 500.0, 0.0),
            vec3(-317.0, -42.0, 918.0),
        ] {
            let there: Vec<Aabb> = here
                .iter()
                .map(|box_| Aabb::new(box_.min + shift, box_.max + shift))
                .collect();

            let also = walked(&there, from + shift, 3.0) - shift;

            assert!(
                (also.y - went.y).abs() < 1e-4,
                "the same walk ends {:.4} up here and {:.4} up with the scene \
                 moved by {:?}, so a height in here is an absolute",
                went.y,
                also.y,
                shift
            );
            assert!(
                also.distance(went) < a_frame,
                "the same walk ends at {:?} here and {:?} with the scene moved \
                 by {:?}, which is {:.4} apart against one frame's walk of \
                 {:.4}",
                went,
                also,
                shift,
                also.distance(went),
                a_frame
            );
        }
    }

    /// Spec 0007: a stair is climbed at a stair's pace.
    ///
    /// The fault this is here for, stated as what it looked like rather than as
    /// the number that fixes it. A step is climbed whole and in one frame,
    /// which is right, and nothing paced them: a tread is crossed in a
    /// fifteenth of a second at walking speed and the riser over it went by in
    /// the same frame, so the flight out of the cellar was climbed at better
    /// than three units a second upwards and went past in under a second.
    ///
    /// Walked up the building's own stair and not a flight built here. A flight
    /// built for a test is a flight whose shape is the thing under test, and
    /// the first one written for this let the body through its own top riser.
    ///
    /// Walked with the ration the game keeps, because the rationing is the
    /// point: climbing with `may_climb` always true is what was wrong.
    #[test]
    fn a_stair_is_climbed_at_a_stairs_pace() {
        let room = crate::room::Room::of(
            (0..12)
                .map(|n| {
                    crate::cabinet::Cabinet::found(
                        &format!("game{}", n),
                        std::path::Path::new("/nowhere"),
                    )
                })
                .collect(),
        );
        let solid = room.solid();
        let (foot, _) = crate::cellar::floor(room.reaches);
        // at the bottom of the flight, facing up it
        let (mut at, mut falling, mut owed) = (
            vec3(
                crate::cellar::stair_foot() - 1.2,
                -crate::cellar::DOWN,
                foot.z,
            ),
            0.0f32,
            0.0f32,
        );
        let began = at.y;
        let mut took = 0.0f32;

        for _ in 0..(40.0 / DT) as usize {
            let (next, fell) = walk(
                at,
                Vec3::X * SPEED,
                falling,
                RADIUS,
                DT,
                &solid,
                owed <= 0.0,
            );
            owed = (owed - CLIMBS * DT).max(0.0) + (next.y - at.y).max(0.0);
            at = next;
            falling = fell;
            took += DT;

            if at.y > -0.2 {
                break;
            }
        }

        let up = at.y - began;
        assert!(
            up > crate::cellar::DOWN - 0.3,
            "it got up {:.2} of {:.2}",
            up,
            crate::cellar::DOWN
        );

        let rate = up / took;
        assert!(
            rate < CLIMBS * 1.35,
            "it climbed {:.2} a second and the ration is {:.2}",
            rate,
            CLIMBS
        );
        assert!(
            rate > CLIMBS * 0.4,
            "it climbed {:.2} a second, which is standing still",
            rate
        );
        assert!(
            took > 1.4,
            "a flight of {:.1} went by in {:.2} seconds",
            crate::cellar::DOWN,
            took
        );
    }

    /// Climbing with no ration left is simply walking into the riser.
    ///
    /// Which is what paces the stair. Were the body let past some other way,
    /// the ration would slow the ascent and the walk would run ahead of it.
    #[test]
    fn with_no_ration_a_riser_is_a_wall() {
        let solid = a_step(0.25);
        let (mut at, mut falling) = (Vec3::ZERO, 0.0);

        for _ in 0..(3.0 / DT) as usize {
            let (next, fell) = walk(at, Vec3::X * SPEED, falling, RADIUS, DT, &solid, false);
            at = next;
            falling = fell;
        }

        assert!(at.y < 0.05, "it got up a riser with no ration: {:?}", at);
        assert!(at.x < 2.0, "it walked through the riser to {:.2}", at.x);
    }

    /// Spec 0007: a step of the stair's own riser is something you walk up.
    #[test]
    fn it_climbs_a_step() {
        for riser in [0.05f32, 0.1, 0.2, 0.3, 0.4] {
            let at = walked(&a_step(riser), Vec3::ZERO, 3.0);

            assert!(
                (at.y - riser).abs() < 0.02,
                "a riser of {} left you at {}",
                riser,
                at.y
            );
            assert!(at.x > 4.0, "you climbed it and stopped: x {}", at.x);
        }
    }

    /// Spec 0007: and one taller than a step is a wall.
    ///
    /// Otherwise the pass that gets you up a stair gets you on top of
    /// everything else in the building.
    #[test]
    fn it_does_not_climb_a_wall() {
        for riser in [STEP + 0.1, 1.0, 2.0] {
            let at = walked(&a_step(riser), Vec3::ZERO, 3.0);

            assert!(at.y < 0.05, "you got up a {} wall, to {}", riser, at.y);
            assert!(at.x < 2.0, "you walked through it to {}", at.x);
        }
    }

    /// Spec 0007: you come to rest on the floor rather than sinking or hovering.
    #[test]
    fn it_puts_you_on_the_floor() {
        let floor = vec![Aabb::from_center_size(
            vec3(0.0, -1.0, 0.0),
            vec3(40.0, 2.0, 40.0),
        )];

        // dropped from a height
        let mut at = vec3(0.0, 3.0, 0.0);
        let mut falling = 0.0;
        for _ in 0..240 {
            let (next, fell) = walk(at, Vec3::ZERO, falling, RADIUS, DT, &floor, true);
            at = next;
            falling = fell;
        }

        assert!(at.y.abs() < 1e-3, "you came to rest at {}", at.y);
        assert_eq!(falling, 0.0, "you are still falling at {}", falling);
    }

    /// Spec 0007: walking off the top of a step puts you at the bottom of it.
    #[test]
    fn it_walks_you_back_down() {
        let riser = 0.3;
        let solid = a_step(riser);

        // start up on the step and walk back the way you came
        let mut at = vec3(6.0, riser, 0.0);
        let mut falling = 0.0;
        for _ in 0..180 {
            let (next, fell) = walk(at, Vec3::NEG_X * SPEED, falling, RADIUS, DT, &solid, true);
            at = next;
            falling = fell;
        }

        assert!(at.x < 1.0, "you did not get off the step: x {}", at.x);
        assert!(at.y.abs() < 1e-3, "you came off it at {}", at.y);
    }

    /// Spec 0007: and a wall still stops you, which is what the room is built of.
    #[test]
    fn a_wall_is_still_a_wall() {
        let solid = vec![
            Aabb::from_center_size(vec3(0.0, -1.0, 0.0), vec3(40.0, 2.0, 40.0)),
            Aabb::from_center_size(vec3(4.0, 1.5, 0.0), vec3(0.4, 3.0, 40.0)),
        ];
        let at = walked(&solid, Vec3::ZERO, 3.0);

        assert!(
            at.x < 3.8 - RADIUS + 0.05,
            "you walked into the wall: {}",
            at.x
        );
        assert!(at.y.abs() < 1e-3, "you climbed the wall to {}", at.y);
    }

    /// Spec 0136: the side of a leaning box is not something to stand on.
    ///
    /// **Because a levelled thing on curved ground leans.** The landing's
    /// parapet is two thirds of a degree off the frame of whoever is
    /// standing in front of it, which is enough that a box stands a
    /// little inside its own upright bounds. A ray dropped at a spot a
    /// millimetre outside its near face comes down that face and meets it
    /// partway, and read as ground that is a step up the middle of a
    /// wall: at Bifröst it was 0.354 up a parapet 0.603 tall, which is
    /// inside a step where the real top is not. The body climbed it and
    /// walked off the far side.
    #[test]
    fn a_leaning_wall_is_not_a_floor() {
        let lean = glam::Quat::from_rotation_z(0.65f32.to_radians());
        let half = vec3(0.17, 0.31, 1.75);
        let wall = Obb::new(vec3(0.0, half.y, 0.0), lean, half);
        let top = wall.bounds().max.y;
        let mut most = 0.0f32;

        // every spot across the wall and a hand's breadth either side of
        // it, which is where the probe lands when you walk into one
        for step in 0..=200 {
            let x = -0.3 + step as f32 * 0.003;
            let Some(stood) = standing_at(vec3(x, 0.0, 0.0), 0.0, 1.0, &[wall]) else {
                continue;
            };

            assert!(
                stood > top - 0.02,
                "at {:.3} across it, the wall gives {:.3} to stand on and its own top is {:.3}",
                x,
                stood,
                top
            );

            most = most.max(stood);
        }

        assert!(
            most > top - 0.02,
            "nothing stood on the wall at all, so this says nothing"
        );
    }
    /// Spec 0138: flight is stopped by what it meets, and still goes
    /// wherever it is pointed.
    ///
    /// **Both halves, because either alone is wrong.** Jake: fly should
    /// respect things like the ground or objects, but still able to go up
    /// and around in space. Flight went through everything; a flight that
    /// is merely stopped by the floor is a walk.
    #[test]
    fn a_flight_is_stopped_by_what_it_meets() {
        let radius = 0.3;
        let dt = 1.0 / 60.0;
        // the game's own eye, so these fly the body the game flies
        const EYE_FOR_TESTS: f32 = crate::EYE;
        // a wall across the way, standing on the floor
        let wall = upright(&[Aabb::new(vec3(2.0, 0.0, -10.0), vec3(2.5, 6.0, 10.0))]);
        let mut at = vec3(0.0, 1.0, 0.0);

        for _ in 0..240 {
            at = flies(at, Vec3::X * 8.0, radius, EYE_FOR_TESTS, dt, &wall);
        }

        assert!(
            at.x < 2.0,
            "four seconds of flying at a wall ends up {} through it",
            at.x
        );

        // and nothing in the way is nothing in the way
        let mut clear = vec3(0.0, 1.0, 0.0);

        for _ in 0..240 {
            clear = flies(clear, Vec3::X * 8.0, radius, EYE_FOR_TESTS, dt, &[]);
        }

        assert!(
            clear.x > 30.0,
            "four seconds of flying through open air covered {}",
            clear.x
        );

        // and it goes up, which is the half a walk cannot do
        let mut up = vec3(0.0, 1.0, 0.0);

        for _ in 0..240 {
            up = flies(up, Vec3::Y * 8.0, radius, EYE_FOR_TESTS, dt, &wall);
        }

        assert!(
            up.y > 30.0,
            "four seconds of flying straight up rose {}",
            up.y - 1.0
        );

        // and over the wall rather than into it, which is the two together
        let mut over = vec3(0.0, 8.0, 0.0);

        for _ in 0..240 {
            over = flies(over, Vec3::X * 8.0, radius, EYE_FOR_TESTS, dt, &wall);
        }

        assert!(
            over.x > 30.0,
            "four seconds of flying over a six metre wall at eight up got {}",
            over.x
        );
    }
}
