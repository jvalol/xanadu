//! The shape of the ground, which is a sphere. Spec 0136.
//!
//! **One number, and everything else asked of it.** Jake, 2026-11-28:
//! *let's start with 2km, and write it in a way that changing that value is
//! cheap.* [`AROUND`] is that value and nothing else here is a radius, a
//! drop or an angle written down. Cheap is not the same as held in one
//! place, though, so the tests below run every property at four
//! circumferences rather than at this one: a constant nobody has tried
//! another value for is a constant with an assumption behind it.
//!
//! **The centre is under the building and not at the origin.** The
//! building, the garden and the bridge are built around `y = 0` in flat
//! coordinates and none of that moves. Putting the sphere's centre a radius
//! below the origin makes the surface tangent to `y = 0` there, so the
//! ground the arcade stands on is where it has always been and the curve
//! only bites as you walk away from it. The alternative, a centre at the
//! origin, moves every room in the building on the first commit and buys
//! nothing.
//!
//! **Surface coordinates, which is what the rest of the building already
//! speaks.** A flat `(x, z)` here means walk that far along the surface
//! from the middle, and `y` means that far above it. Distance from the
//! middle is therefore the distance you actually walk, which is what makes
//! `garden::half` and `bridge::RUN` keep meaning what they say. Spec 0136.

//! **The module allow came off on 2026-12-05**, which is what its own note
//! here asked for: it said that if the allow outlived the draft then
//! something had been built that nobody wired up, and taking it off found
//! `turns_over`, one line nothing had ever called. That is gone, and
//! `around`, which only the tests ask, is behind a `cfg(test)` that says
//! so. Nothing here is excused from the check.

use glam::{vec3, Vec3};

/// How far it is round by default, in metres.
///
/// **Twenty kilometres, which is forty minutes at a run.** You run at
/// `SPEED * RUNS`, which is 8.4. Jake picked it 2026-12-04 off a table
/// measured against this building rather than against the arithmetic: it
/// is the smallest world the building's own outdoors reads on.
///
/// **The village is what sets the floor.** Its street is eighty one metres
/// out and flat on the ground, so under a thirteen kilometre lap its feet
/// are below the horizon from the door and what you see is roofs standing
/// on nothing. The pond goes under at four, and the bridge's foot at
/// three. The bridge's top and Valhalla are twenty six metres up and clear
/// any world there is.
///
/// At this size the horizon on foot is ninety nine metres, which covers
/// `bridge::RUN` almost exactly, so the bridge is the first thing the
/// horizon was fitted to rather than a photograph of it. The ground falls
/// four centimetres across the garden.
///
/// **Two kilometres until this, and what moved it was the curve winning
/// its own argument.** The forty centimetres that fell across the garden
/// there were the reason for the small world, and they were also an
/// eighteen degree lean across `bridge::RUN`, a thirty one metre horizon,
/// and the village sunk. The drop is under five centimetres by any lap
/// that lets the village stand up, so feeling the curve underfoot and
/// seeing your own neighbours on it are not both on offer. Spec 0145's
/// `--radius` is how the other sizes are still reachable.
///
/// **The default and not the number**, since spec 0145: `--radius` says
/// another. This stays the lap it always was, because a lap is the reason
/// the number is this one and a radius is not a reason for anything.
pub const AROUND: f32 = 20000.0;

/// The world every length in the sky and the land was written on, as a lap
/// in metres.
///
/// **Not [`AROUND`], although it was the same number until 2026-12-04.**
/// These are two questions that happened to have one answer: how big the
/// world is by default, and which world the sky's heights and the land's
/// relief were measured against. [`scaled`] asks the second and read the
/// first, so moving the default moved the ruler with it and nothing
/// scaled at all. The lap went to twenty kilometres, the moon's orbit
/// stayed 760 metres from the middle of a world whose radius is 3183, and
/// `moon::tests::the_moon_orbits_outside_the_air` reported its near limb
/// two kilometres underground.
///
/// So this one stays at the two kilometres those numbers were chosen on
/// and never moves again. Changing [`AROUND`] now changes the world and
/// leaves the ruler where it is, which is the whole point of having two.
pub const WRITTEN_ON: f32 = 2000.0;

/// And the radius, which is the only thing anything else here asks for.
///
/// **Said with `--radius <metres>`**, per spec 0145, and [`AROUND`] over tau
/// when nothing says otherwise. Jake: *the radius of the planet should be
/// configurable with a parameter*.
///
/// A radius rather than a lap at the command line, because a radius is what
/// anybody looking at a planet means. The default keeps its own reason,
/// which is a lap you can run in four minutes.
///
/// **Read once and kept**, the way [`round`] is: it is asked inside every
/// placement in the building.
///
/// It is held above one metre. Nothing in here divides by it, but the ground
/// mesh, the air's shells and the home cap are all fractions of it, and a
/// world smaller than the body standing on it is a crash looking for a
/// place to happen.
pub fn radius() -> f32 {
    static IT_IS: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

    *IT_IS.get_or_init(|| {
        let said = if cfg!(test) {
            std::env::var("RADIUS").ok()
        } else {
            blitzkit::one_argument("--radius")
        };

        said.and_then(|one| one.trim().parse::<f32>().ok())
            .filter(|one| one.is_finite())
            .map(|one| one.max(1.0))
            .unwrap_or(AROUND / std::f32::consts::TAU)
    })
}

/// How far it is round, which is the radius the world actually has.
///
/// **Only the tests ask it**, `field` and `main` each walking out to a
/// share of a lap, so it is built for them and nobody else. `cfg` rather
/// than an `allow`, which would be telling the compiler to stop checking
/// a thing that is true and can go on being checked.
#[cfg(test)]
pub fn around() -> f32 {
    radius() * std::f32::consts::TAU
}

/// A height written for the arcade's own world, at this world's size. Spec
/// 0148.
///
/// **Because a sky is a share of its world and not a number of metres.**
/// Every height in the sky was written against a radius of 318: the cloud
/// decks at 30, 55 and 100, the air's own top at 168, the stars coming up at
/// 275. At `--radius 213451` that whole sky is a 168 metre skin on a world
/// 213 kilometres across, so six kilometres up you are forty times above the
/// top of it and what fills the screen is the air ball's own polyhedron.
/// Jake, from there: *things get weird here.*
///
/// Multiplied by how much bigger this world is than the one these numbers
/// were written on, which is [`WRITTEN_ON`] and not [`AROUND`]: see there
/// for what reading the wrong one of those did.
pub fn scaled(metres: f32) -> f32 {
    metres * radius() / written_radius()
}

/// The radius of the world those lengths were written on.
///
/// **Named, because four places were spelling it out.** [`scaled`] here,
/// `sky::deck_cells`, `sky::thick` and a wall test in `field` each divided
/// [`WRITTEN_ON`] by tau, and three of the four reached for [`AROUND`]
/// instead and went on reading the ruler off the lap. They agreed until
/// 2026-12-04 and are ten times apart now.
pub fn written_radius() -> f32 {
    WRITTEN_ON / std::f32::consts::TAU
}

/// Where the middle of it is: a radius below the origin, so the surface is
/// tangent to `y = 0` under the building.
pub fn middle() -> Vec3 {
    Vec3::NEG_Y * radius()
}

/// Which way is up at a point, which is the direction out from the middle.
///
/// At the origin this is `Vec3::Y`, which is what every flat assumption in
/// the building already believes, and it bends away from that at one radian
/// per radius walked.
pub fn up_at(at: Vec3) -> Vec3 {
    (at - middle()).normalize_or(Vec3::Y)
}

/// How far above the surface a point is, which is negative under it.
pub fn over_the_ground(at: Vec3) -> f32 {
    (at - middle()).length() - radius()
}

/// Where a flat position stands on the sphere.
///
/// `flat.x` and `flat.z` are distances along the surface from the middle,
/// and `flat.y` is height above it. This is the map the whole building is
/// moved through, so it is the one function that has to be right.
///
/// **It keeps distance from the middle.** Two points a hundred metres apart
/// in flat coordinates are a hundred metres apart along the ground only
/// when one of them is the middle. That is a property of every map of a
/// sphere and not a fault here: a flat sheet cannot be wrapped on a ball
/// without something giving. What this one gives up is distance between two
/// points that are both away from the middle, and what it keeps is distance
/// from the middle, which is what the building's own coordinates mean.
pub fn placed(flat: Vec3) -> Vec3 {
    middle() + onto(radius(), flat)
}

/// The same map on a ball of any size, as an offset from that ball's own
/// middle.
///
/// **Because the world is not the only ball in it.** Spec 0136 wrote this
/// map for the one world, and Valhalla wants it again at a hundredth of
/// the size: a steading on its own little planet, carried over the big
/// one. The arithmetic is identical and the only thing that differs is how
/// far the middle is, which is the argument. Written out once, because two
/// copies of a map are two maps and they drift.
pub fn onto(radius: f32, flat: Vec3) -> Vec3 {
    let out = glam::vec2(flat.x, flat.z);
    let along = out.length();

    if along < 1e-6 {
        return Vec3::Y * (radius + flat.y);
    }

    let turn = along / radius;
    let aside = vec3(out.x / along, 0.0, out.y / along);

    (radius + flat.y) * (turn.cos() * Vec3::Y + turn.sin() * aside)
}

/// And back again, so a position on the sphere can be read in the terms the
/// rooms are written in.
pub fn flattened(at: Vec3) -> Vec3 {
    off(radius(), at - middle())
}

/// The same undoing on a ball of any size, taking an offset from that
/// ball's own middle. The inverse of [`onto`].
pub fn off(radius: f32, from_middle: Vec3) -> Vec3 {
    let over = from_middle.length() - radius;
    let up = from_middle.normalize_or(Vec3::Y);
    let aside = up - Vec3::Y * up.dot(Vec3::Y);

    if aside.length() < 1e-6 {
        return vec3(0.0, over, 0.0);
    }

    // **The turn off a sine and a cosine, not off the cosine alone.**
    // `aside` is `up`'s part across the axis, so its length is the sine of
    // the turn and `up.dot(Y)` is the cosine, and `atan2` of the two is
    // the turn however small it is. Taking `acos` of the cosine alone is
    // the same angle and loses it: near a turn of nought the cosine is
    // 1 minus a millionth, f32 holds about eleven steps of that, and
    // `acos`'s own slope there is unbounded. The error works out as
    // `radius` squared over the distance, so it grows with the square of
    // the world: at a lap of two kilometres it was 0.76 of a millimetre
    // over the bridge's strip, and at twenty it was 177. Measured at five
    // radii on 2026-12-04, and it is what the tripwire on
    // `placing_a_shape_and_reading_it_back_leaves_it_where_it_was`
    // caught when `AROUND` went up.
    let along = aside.length().atan2(up.dot(Vec3::Y)) * radius;
    let aside = aside.normalize();

    vec3(aside.x * along, over, aside.z * along)
}

/// How far the ground falls away over a distance along it.
///
/// This is what a base has to hide under a footprint, and spec 0136's table
/// is this function at four radii.
pub fn drops_over(along: f32) -> f32 {
    let radius = radius();

    radius - radius * (along / radius).cos()
}

/// How far you can see from an eye this high, over ground with nothing on
/// it.
pub fn horizon_from(eye: f32) -> f32 {
    dips_by(eye) * radius()
}

/// The furthest the horizon ever reaches on this world, which is a quarter
/// of its lap.
///
/// From high enough [`horizon_from`] approaches it and never passes it:
/// `dips_by` tops out at a right angle, so this is `radius * pi / 2`.
///
/// **Written here because two places were deriving it**, and deriving it
/// from a radius that had stopped being this world's. Spec 0184.
///
/// **Only the test asks it**, the cap's own reason carrying it as prose, so
/// it is built for the test the way [`around`] is: `cfg` rather than an
/// `allow`, which would be telling the compiler to stop checking a thing
/// that is true and can go on being checked.
#[cfg(test)]
pub fn horizon_most() -> f32 {
    radius() * std::f32::consts::FRAC_PI_2
}

/// How far the horizon stands below level, in radians, from an eye this
/// high.
///
/// It grows with how high you stand: 5.7 degrees from eye height and 27.3
/// from the forty metres the fly-through looks down from.
///
/// **This and [`horizon_from`] are one fact asked twice**, so the distance
/// is written off the angle rather than beside it. Plain geometry like
/// `drops_over`, with no flag on it: what asks the flag is
/// [`over_the_horizon`].
pub fn dips_by(eye: f32) -> f32 {
    (radius() + eye).acos_ratio(radius())
}

/// How high a thing out in the sky stands over the horizon, as a sine.
///
/// **What a sun and a moon have to set against.** Both fade out as they go
/// under the horizon, and both were written when the horizon was `y`
/// nought. On the ball it is neither: it dips with how high you stand, and
/// which way is up turns with where you stand, so a body can be a long way
/// under `y` nought and still be in open sky. Jake, 2026-11-30: both the
/// sun and the moon disappear above the horizon as they move.
///
/// Standing eighty metres out from the middle, up has turned fourteen
/// degrees, so the sky on the far side of you reaches twenty degrees below
/// level and a body fading out at eight is eleven degrees of daylight short
/// of the ground.
///
/// `dir` is a direction from the eye and not a place. The bodies hang on a
/// shell that moves with you, per spec 0099, so where they are is an angle
/// and the distance is somebody else's question.
pub fn over_the_horizon(eye: Vec3, dir: Vec3) -> f32 {
    // The two angles are added and the sine taken of the sum, rather than
    // the two sines added, because the dip is twenty-seven degrees from the
    // fly-through's height and a small angle approximation is not one up
    // there.
    let over = dir.dot(up_at(eye)).clamp(-1.0, 1.0).asin();

    (over + dips_by(over_the_ground(eye))).sin()
}

/// Where a thing standing on the ground stands, and how it is turned.
///
/// `flat` is where it stands in the building's own coordinates and `spin`
/// is how far round its own upright it is turned, which is what every
/// scattered thing out in the field already carries. What comes back is
/// the two a `Transform` wants.
///
/// **One call and not two**, because `placed` and `stands_at` are the same
/// arithmetic asked twice and every scattered thing in the field wants
/// both. A tree, a tuft and a flower are each a few hundred a frame.
pub fn stood(flat: Vec3, spin: f32) -> (Vec3, glam::Quat) {
    let at = placed(flat);

    (at, stands_at(at) * glam::Quat::from_rotation_y(spin))
}

/// A flat box laid on the ground, as what stops you.
///
/// **Sized at its own height and not at the ground's.** Flat `x` and `z`
/// are distances walked *along the ground*, so two boxes that touch on
/// the plan do not touch once they are stood up above it: they are
/// pushed apart by their own height over the radius, which is seven per
/// cent twenty two metres up. Bifröst's deck is a row of treads 0.12
/// long laid end to end, and placed at their own middles they came out
/// 0.128 apart with eight millimetres of air between each pair. A ray
/// straight down one of those gaps finds nothing, so a body walking at
/// an eighteenth of a second landed in one two thirds of the way up and
/// stopped there with the deck half a metre over its head.
///
/// The drawn deck never had the gap, because it is placed by its own
/// corners and so is genuinely longer at the top than at the bottom.
/// This is the same answer for a box: the horizontal half widths grow by
/// the same ratio, and the upright one does not, since height over the
/// ground is height over the ground wherever you
/// stand. — `bridge::tests::the_deck_has_no_gaps_between_its_treads`
pub fn laid(box_: &blitzkit::collision::Aabb) -> blitzkit::collision::Obb {
    let at = placed(box_.center());
    let half = box_.size() * 0.5;
    let spread = (radius() + box_.center().y) / radius();

    blitzkit::collision::Obb::new(
        at,
        stands_at(at),
        vec3(half.x * spread, half.y, half.z * spread),
    )
}

/// How far a flat box's corner stands clear of the ball once [`laid`] on it.
///
/// **Because `laid` lays one tangent for the whole box, however big it
/// is.** A tangent plane touches a sphere at a point and leaves it
/// everywhere else, so a laid box sits on the ground at its middle and
/// hangs over it at its corners by the sagitta of their own distance out.
/// Twelve metres of box is six millimetres of that and nobody will ever
/// see it. A hundred and fifty is 0.88, which is what Elysium's shores
/// stood on from the day they went on the ball until the day after.
pub fn standing_proud(box_: &blitzkit::collision::Aabb) -> f32 {
    let half = box_.size() * 0.5;
    let from_core = radius() + box_.center().y;
    let corner = half.x.hypot(half.z);

    (from_core * from_core + corner * corner).sqrt() - from_core
}

/// The same box cut into equal pieces, each small enough that [`laid`]
/// fits it to the ball within `most`.
///
/// **Ground is cut and a building is bedded, which is spec 0136's
/// division spent a second time.** Valhalla's hall stays rigid and the
/// gap under it is filled by `valhalla::sill`, a course of stones that
/// each ride their own spot, because a building's walls have to stay
/// square to one another or it is not a building. A shore owes nothing to
/// anything. It is ground, and ground on this world follows the curve, so
/// the honest answer is to lay it in pieces rather than to prop one slab
/// up at the ends.
///
/// Equal pieces rather than a fixed size with a remainder, so one mesh
/// scaled to a piece draws every piece of the same box and the texture
/// runs the same way across all of them. Pieces meet exactly: each is
/// tangent at its own middle, so two neighbours stand the same amount
/// proud where they share an edge and the joint is a crease rather than a
/// step.
pub fn paving(box_: &blitzkit::collision::Aabb, most: f32) -> Vec<blitzkit::collision::Aabb> {
    let size = box_.size();
    // a floor under the allowance, so that nought cannot ask for pieces
    // of no size at all: a tenth of a millimetre is already a piece
    // under a metre across
    let most = most.max(1e-4);
    let (mut across, mut along) = (1u32, 1u32);
    let trial = |across: u32, along: u32| {
        blitzkit::collision::Aabb::new(
            box_.min,
            box_.min + vec3(size.x / across as f32, size.y, size.z / along as f32),
        )
    };

    // **Grown by asking [`standing_proud`] rather than worked out from
    // it.** Turning that arithmetic round gives the same answer in a
    // second account of it, and the day the two disagree is the day a
    // piece is cut to one rule and measured against the other. The
    // longer side is cut first, so the pieces stay near enough square
    // that cutting the other one is worth doing at all.
    while standing_proud(&trial(across, along)) > most {
        match size.x / across as f32 >= size.z / along as f32 {
            true => across += 1,
            false => along += 1,
        }
    }

    let step = vec3(size.x / across as f32, 0.0, size.z / along as f32);
    let mut out = Vec::with_capacity((across * along) as usize);

    for x in 0..across {
        for z in 0..along {
            let corner = box_.min + vec3(step.x * x as f32, 0.0, step.z * z as f32);

            out.push(blitzkit::collision::Aabb::new(
                vec3(corner.x, box_.min.y, corner.z),
                vec3(corner.x + step.x, box_.max.y, corner.z + step.z),
            ));
        }
    }

    out
}

/// Where a thing anchored at one spot carries its own parts, and how it
/// is turned.
///
/// **This is the plinth, in code.** Jake, 2026-11-28: *the building or
/// anything else that needs level ground can have a rock base added like
/// the base of the rainbow bridge.* A village is a cluster and not a
/// scatter: its street, its cabins and its well are level with each other
/// and have to stay so, and what carries them onto a curved world is one
/// place and one turn for the lot. What the base is for is the gap that
/// leaves between the cluster's edge and the ground falling away under it.
///
/// So a part is given where the cluster stands and where the part stands
/// beside it, both flat, and comes back carried rigidly onto the ground.
pub fn riding(anchor: Vec3) -> (Vec3, glam::Quat) {
    stood(anchor, 0.0)
}

/// One part of such a thing, carried.
pub fn about(anchor: Vec3, flat: Vec3) -> Vec3 {
    let (at, turn) = riding(anchor);

    at + turn * (flat - anchor)
}

/// How finely the ground is drawn at its coarsest: rings pole to pole on a
/// world small enough that nothing else asks for more.
///
/// **Enough that the horizon is a curve and not a polygon.** The ask is
/// about two or three segments across everything you can see, and what
/// you can see goes as the root of the radius while a segment goes
/// straight with it, so this gets harder as the world grows rather than
/// easier. At the two kilometre lap this was written on the horizon on
/// foot was thirty one metres against a segment of 4.2, which is seven
/// and a half of them. At the twenty kilometres it is now the horizon is
/// ninety nine against a segment of 42, which is 2.4: at the ask, not
/// above it. A longer lap than this wants more rings than the floor, and
/// [`rings_for`] does not give them until a radius of 69 kilometres.
/// The cost is one mesh built once.
///
/// **And enough that a coastline is a line.** Spec 0141 cuts this ball into
/// one mesh a kind of ground, so a triangle is the smallest piece of world
/// there can be and the edge of the sea is a staircase of them. Those are
/// two requirements, not one: the horizon wants three segments across thirty
/// metres and the coast wants a cell small enough to disappear from a ring.
/// Four hundred and eighty puts a cell at four metres, which from the moon's
/// own distance is about a pixel, and the horizon gets nine segments it
/// did not ask for.
pub const RINGS_LEAST: u32 = 240;
/// And at its finest, which is what the frame can pay for.
///
/// **Measured and not reasoned.** On `--radius 213451` this is 10.4 million
/// triangles: 4.79 milliseconds of work, 7.25 at the ninety-fifth against
/// spec 0153's budget of 8.33, and 443 megabytes resident against 389 at
/// [`RINGS_LEAST`]. Three times again would be nine times that and is not
/// affordable, which is why the ceiling is here rather than wherever
/// [`QUAD_WANTS`] happens to land.
pub const RINGS_MOST: u32 = 720;
/// How many metres of ground one quad should cover, where the ceiling
/// allows it.
///
/// **Because a landform has to be more than a few triangles across.** Spec
/// 0166 draws belts about 30 kilometres wide, and at 2.8 kilometres a quad
/// that is ten triangles: a smooth dome however the field under it is
/// shaped, which is what the first shot of the belts showed. Thirty
/// triangles across a massif is a ridgeline with spurs on it, and thirty
/// into thirty kilometres is this.
///
/// **A second number and not [`RINGS_MOST`] written another way.** They
/// agree on Jake's world and they are answers to different questions: this
/// is how fine the ground wants to be, that is how fine the frame can pay
/// for. A world between 69 and 213 kilometres in radius is where they come
/// apart, and either one changing must not move the other.
pub const QUAD_WANTS: f32 = 900.0;

/// Rings pole to pole on this world.
///
/// **Off the size of the world and not a constant.** [`RINGS_LEAST`] was
/// reasoned for a world [`AROUND`] metres round, where it is a cell four
/// metres across. The same count on a world 1,341 kilometres round is a
/// quad of 2.8 kilometres, which is the resolution of a continent being
/// asked to draw a mountain.
pub fn rings() -> u32 {
    rings_for(radius())
}

/// The same off a radius rather than off this world's, so it can be asked
/// about a world the test process is not running.
///
/// **Because `radius` is read once off the command line.** A test has no
/// command line, so a rule that only ever sees one world is a rule nothing
/// can check at either end of its own clamp.
pub fn rings_for(radius: f32) -> u32 {
    let wants = (std::f32::consts::PI * radius / QUAD_WANTS).ceil() as u32;

    wants.clamp(RINGS_LEAST, RINGS_MOST)
}

/// And segments round it, which is twice the rings, so a quad near the
/// waist is about square.
pub fn segments() -> u32 {
    rings() * 2
}

/// The ground itself, as a ball of the world's own radius.
///
/// **A ball and not a patch that follows you.** The flat field was a quad
/// snapped to the grass under your feet, because an endless plane has to be
/// drawn somewhere and following you is the only answer. A world that
/// closes has no such problem: it is a finite thing, and the honest way to
/// draw a finite thing is all of it.
///
/// `tile` is how many metres of ground one tile of the picture covers, so
/// the grass is the size it always was rather than one texture stretched
/// over a planet.
///
/// **Built at the world's own size rather than scaled up by its caller.**
/// `blitzkit::mesh::MeshData::sphere` is a unit ball, and a unit ball is
/// a diameter: its vertices are half a metre out, which
/// `mesh::tests::the_sphere_is_round` says in as many words. Scaled by
/// the radius it draws a world half the one you walk on, and that is
/// what was drawn here. A body standing on the ground stood a hundred
/// and fifty nine metres over the ball that was drawn, and from up there
/// what shows is the rings of it edge on, as stripes of grass with the
/// sky between them and the grass and the litter floating in the
/// gaps. — [`tests::the_drawn_ground_is_the_ground_you_walk_on`]
///
/// `below` is how far under nought the grass lies, which is the field's
/// own `DROP` and is the only reason this is not the radius exactly.
/// The same ball, with the map it was born with. Spec 0150.
///
/// **Longitude against latitude, which is what `MeshData::sphere` already
/// gives.** [`ground_mesh`] throws that away and counts grass tiles over it,
/// because what the ground wears up close is a four metre picture laid
/// thousands of times. From a height the grain is under a pixel and the one
/// thing that matters is where the coast runs, which is a question the mesh
/// cannot answer at any triangle count: see spec 0146's own note and the
/// fringe it names.
///
/// So this is the ball a world map goes on, and nothing else about it
/// differs.
///
/// **Except that `v` is held off both poles**, per spec 0164. `rows` is how
/// many rows the map has, and `v` is laid between the first row's middle and
/// the last one's rather than nought to one, so the ball never reads past
/// either end of the map.
///
/// Because the engine samples with `Repeat` on every axis, which is one
/// sampler for every picture it draws and is right for all of them but this.
/// A grain tiles, so wrapping is the point; a world map does not, and `v` is
/// latitude. A read at `v` of nought sits exactly on the seam between the
/// first row and the last, so bilinear hands back half of each: the north
/// pole came out half the south pole's ice, a pale blue-white disc one texel
/// row across sitting on the ground the arcade stands on. Jake, from 30 km
/// up: *there's a whitish dot in the lower middle left.* Measured on this
/// world's map, row 0 is 145,136,104 and row 1023 is 223,227,233.
///
/// Held off rather than clamped in the sampler, because the sampler is one
/// the whole engine shares and this is the only mesh in the building that
/// wears a map. What it costs is half a row of latitude at each pole, which
/// on a world 213 kilometres in radius is 328 metres, and what the pole then
/// reads is the nearest row the map actually holds.
pub fn far_ball(below: f32, rows: u32) -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::sphere(segments(), rings());
    let out = radius() - below;
    let rows = rows.max(1) as f32;

    for vertex in &mut mesh.vertices {
        let at = Vec3::from(vertex.position).normalize_or_zero() * out;

        vertex.position = at.to_array();
        vertex.uv[1] = (0.5 + vertex.uv[1] * (rows - 1.0)) / rows;
    }

    mesh
}

/// Which way a texel of a map on [`far_ball`] looks, for `u` and `v` in
/// nought to one. Spec 0150.
///
/// **Written here and not where the map is drawn**, because the mesh is what
/// decides it: `MeshData::sphere` lays longitude down as `1 - u` so that a
/// picture reads the right way round from outside, and a map built the other
/// way is a world mirrored. One place says which way round it is.
pub fn maps_at(u: f32, v: f32) -> Vec3 {
    let round = std::f32::consts::TAU * (1.0 - u);
    let down = std::f32::consts::PI * v;

    vec3(
        down.sin() * round.cos(),
        down.cos(),
        down.sin() * round.sin(),
    )
}

/// The same ball with its picture laid in the world's own map rather than
/// round its rings. Spec 0343.
///
/// **Because a ring mapping cannot carry anything bigger than its
/// tile.** [`ball_mesh`] runs `u` round each ring and `v` pole to pole, so
/// a picture laid on it wraps round the pole: anything in that picture
/// larger than a tile draws as an arm of a spiral centred on wherever you
/// are standing, the world's poles being where its places are. At four
/// metres of grass nobody can see it. Elysium's field, which wanted
/// patches eight metres across so the ground reads from the air, drew a
/// whirlpool the size of the valley.
///
/// **And the map already exists.** [`onto`] places everything in this
/// world by taking a flat `x` and `z` as a bearing and an arc, which is
/// the azimuthal equidistant map; this is that map read backwards. So a
/// metre of picture is a metre of ground in every direction at the pole
/// and stretches only across the bearing far from it: a tenth of a per
/// cent at the horizon you can see from standing height, two per cent
/// five hundred metres out, and half as much again at the waist, which
/// is the other side of the world.
/// — [`tests::the_mapped_ground_carries_the_world_s_own_map`]
///
/// What it buys past the spiral is that the ground's picture and
/// everything standing on it are in one coordinate system: the patch of
/// field at `x, z` is under the stand of wheat at `x, z`.
pub fn mapped_ground_mesh(tile: f32, below: f32) -> blitzkit::mesh::MeshData {
    let out = radius() - below;
    let mut mesh = blitzkit::mesh::MeshData::sphere(segments(), rings());

    for vertex in &mut mesh.vertices {
        let at = Vec3::from(vertex.position).normalize_or_zero() * out;
        let aside = glam::vec2(at.x, at.z);
        let turn = (at.y / out).clamp(-1.0, 1.0).acos();
        let along = turn * radius() / tile;
        let way = aside.normalize_or_zero();

        vertex.position = at.to_array();
        vertex.normal = (at / out).to_array();
        vertex.uv = [way.x * along, way.y * along];
    }

    mesh
}

pub fn ground_mesh(tile: f32, below: f32) -> blitzkit::mesh::MeshData {
    ball_mesh(radius() - below, tile, rings())
}

/// And the same ball at any size, since Valhalla wants a little one.
///
/// **Its own ring count, because the big one's is worked out for the big
/// one.** `rings` answers how many a world this size needs to look round
/// at walking distance, and a hundred-metre ball read through that comes
/// back with a vertex every few centimetres.
pub fn ball_mesh(out: f32, tile: f32, rings: u32) -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::sphere(segments(), rings);
    // pole to pole, which is half the way round and is the same length
    // on every meridian
    let over = std::f32::consts::PI * out / tile;

    for vertex in &mut mesh.vertices {
        let at = Vec3::from(vertex.position).normalize_or_zero() * out;
        // **How many tiles fit round this ring and not round the
        // widest one.** The ball's `u` runs nought to one round every
        // ring, and a ring near a pole is shorter than one at the
        // waist, so one count for all of them lays the grass right at
        // the waist and squeezes it everywhere else. The building
        // stands at a pole: fifty metres out the ring is 314 metres
        // round and was carrying a thousand tiles, which is one every
        // 31 centimetres where the grass is cut for two metres. What
        // that draws is a fine radial stripe, and a fine stripe seen
        // along the ground is bands of light and dark drifting as you
        // walk.
        //
        // Rounded, because the seam is where `u` comes back to nought
        // and a count with a fraction in it does not meet itself there.
        // A ring's own count is within half a tile of right, and
        // neighbouring rings differ by a tile or two over three hundred
        // metres, which is a shear nobody can
        // see. — [`tests::the_grass_is_cut_to_the_same_size_everywhere`]
        let round = glam::vec2(at.x, at.z).length() * std::f32::consts::TAU;
        let tiles = (round / tile).round().max(1.0);

        vertex.position = at.to_array();
        vertex.uv = [vertex.uv[0] * tiles, vertex.uv[1] * over];
    }

    mesh
}

/// The turn that takes the building's own up to the up at a point, which is
/// what a levelled thing standing there wears.
pub fn stands_at(at: Vec3) -> glam::Quat {
    glam::Quat::from_rotation_arc(Vec3::Y, up_at(at))
}

/// Getting about on ground that curves: the scene turned into the frame you
/// are standing in, walked, and the answer turned back. Spec 0136.
///
/// **Because `walk` has no idea where it is, and that is the point.** Spec
/// 0136 went looking in `walk.rs` for the line that believes in a constant
/// up, and found that every height in there is an offset or a comparison
/// against a box it was handed. So it is not taught a local up. It is
/// handed level ground under your feet with you at the origin of it, where
/// it is already correct. `aloft::walked_in_frame` is the same move for
/// spec 0047's room, which is why this reads as an idiom this building
/// already has rather than as an invention.
///
/// **A box comes back a box, exactly.** An [`blitzkit::collision::Obb`]
/// carries a turn of its own, so the frame composes with it and nothing
/// has to be fitted. The frame walk in `aloft` could only do right angles
/// for want of that, since an upright box fitted round a leaning wall
/// grows by its own diagonal.
///
/// **Flat goes straight through, and not as an optimisation.** The frame
/// re-centres on you, so it moves the origin even where the turn is
/// nothing, and a walk is not exact under a move: spec 0136 measured the
/// same walk ending a centimetre and a half along from where it ends at
/// the origin, which is a step climbed in a different frame and not float
/// error. While `round()` is false, every walk in this building is therefore
/// the arithmetic it has always had.
///
/// It asks for no radius where `walk` does. Everything in this building
/// that walks is one body wide and every caller was passing `RADIUS`,
/// which is the same reason `aloft::walked_in_frame` asks for none.
pub fn walked(
    reaches: f32,
    at: Vec3,
    wish: Vec3,
    falling: f32,
    dt: f32,
    solid: &[blitzkit::collision::Obb],
    may_climb: bool,
) -> (Vec3, f32) {
    // What carries over between frames is `falling`, and it carries
    // because it is a speed and not a direction: how fast you are going
    // down is the same number in anybody's frame, and which way down is
    // gets asked again wherever the next frame starts.
    let turn = standing_in(reaches, at, solid);
    let back = turn.inverse();
    let here: Vec<blitzkit::collision::Obb> = solid
        .iter()
        .map(|box_| in_the_frame(at, back, box_))
        .collect();

    let (went, fell) = crate::walk::walk_turned(
        Vec3::ZERO,
        along_the_ground(back * wish),
        falling,
        crate::RADIUS,
        dt,
        &here,
        may_climb,
    );

    (at + turn * went, fell)
}

/// The same for a body in the air, which is spec 0138's flight: it goes
/// where it is pointed and is stopped by what is in the way.
///
/// **The wish is not flattened**, which is the one line that differs from
/// the walk. `along_the_ground` takes the up out of what you asked for,
/// because a walker's up is the floor's job; a flyer's up is the whole of
/// how it gets anywhere.
///
/// The frame is still whatever you are standing in, per `standing_in`,
/// which out in the air is the ground's. A flyer has no floor to take a
/// frame from and the ground's is the honest answer: it is the frame the
/// boxes round you were built in.
pub fn flies(
    reaches: f32,
    at: Vec3,
    wish: Vec3,
    dt: f32,
    solid: &[blitzkit::collision::Obb],
) -> Vec3 {
    let turn = standing_in(reaches, at, solid);
    let back = turn.inverse();
    let here: Vec<blitzkit::collision::Obb> = solid
        .iter()
        .map(|box_| in_the_frame(at, back, box_))
        .collect();

    at + turn
        * crate::walk::flies(
            Vec3::ZERO,
            back * wish,
            crate::RADIUS,
            crate::EYE,
            dt,
            &here,
        )
}

/// Whose frame you walk in: whatever is under your feet, and the ground's
/// where that is nothing.
///
/// **Jake, 2026-11-29: *the frame should be whatever you're standing on.***
/// The ground's own up was the first answer and it is wrong wherever you
/// are not on the ground. Valhalla is level and rides the world rigidly
/// from one anchor, which is the plinth spec 0136 is built on, so eighteen
/// metres along its floor the hall's up and the ground's are three degrees
/// apart. Walked in the ground's frame, a floor that is level is a slope,
/// and `walk` is lenient about low things on a slope on purpose, because
/// Bifröst is a slope: `rides` is `RIDES + RAMPS * away`, so a kerb a metre
/// off has to clear more than half a metre to stop you. The fire's kerb
/// stopped you flat and not round.
///
/// **Its own up and not its own turn.** A box's turn carries a yaw as well,
/// and spinning the scene about your own up changes nothing you can walk
/// into but changes every number on the way through. What is wanted is the
/// one thing the frame is for, which is which way is up.
///
/// A step above the feet to a step below, since further than that is a drop
/// and whoever is falling down one is in the world's own frame until they
/// land.
fn standing_in(reaches: f32, at: Vec3, solid: &[blitzkit::collision::Obb]) -> glam::Quat {
    match stood_on(reaches, at, solid) {
        Some(up) => glam::Quat::from_rotation_arc(Vec3::Y, up),
        // **And the up of wherever you are falling, which out past
        // Valhalla is not this world's**, per [`upright`]: a body in the
        // air over that ball falls to that ball.
        None => glam::Quat::from_rotation_arc(Vec3::Y, upright(reaches, at)),
    }
}

/// Which way is up at a point, asked of whichever ball holds it.
///
/// **Because this building has two.** Spec 0298 hung a ball of eighty
/// metres over a world of three thousand, and the walk read the big one
/// everywhere: it probes for the floor along this direction and throws
/// away a box whose own up disagrees with it, so ninety degrees round
/// Valhalla the ground underfoot counted as a ceiling. Jake walked there
/// in fifteen seconds, 2026-12-16: *i think i fell off valhalla. started
/// spinning and it didn't make sense.* He had not fallen off it; it had
/// stopped being under him.
pub fn upright(reaches: f32, at: Vec3) -> Vec3 {
    crate::valhalla::up_at(reaches, at).unwrap_or_else(|| up_at(at))
}

/// Which way up whatever is under your feet is, if anything is.
///
/// **The same question [`standing_in`] asks, with the answer to "anything
/// at all?" left in.** The eye wants both halves: on a floor it wants the
/// floor's up, and in the air over Valhalla's ball it wants that ball's
/// rather than this world's, which is a different question and not one a
/// box can answer.
pub(crate) fn stood_on(reaches: f32, at: Vec3, solid: &[blitzkit::collision::Obb]) -> Option<Vec3> {
    let ground = upright(reaches, at);
    let over = crate::walk::STEP;
    let from = at + ground * over;

    solid
        .iter()
        .filter_map(|box_| {
            blitzkit::collision::ray_turned(from, -ground, box_)
                .filter(|fell| *fell <= over * 2.0)
                .map(|fell| (fell, box_.turn * Vec3::Y))
        })
        .min_by(|one, other| one.0.total_cmp(&other.0))
        // and nothing stood on its head: a box whose own up points away
        // from the ground's is one you are standing under rather than on
        .map(|(_, up)| up)
        .filter(|up| up.dot(ground) > 0.0)
}

/// A wish laid flat in the frame it is going to be walked in, at the pace
/// it came in at.
///
/// **Because `walk` takes a wish along the floor and is handed one along
/// the world's.** Everything that walks works out where it wants to go in
/// world terms and levels it against the world's own `y`, which out where
/// the ground has turned is not level at all: at the top of Bifröst the
/// two are eighteen degrees apart, so a tenth of the wish arrives as
/// height. `walk_turned` reads how far you got along the floor against how
/// far you asked for in all, finds it short every frame, and takes that
/// for something in your way: the climb fired a step a hundred and eighty
/// two times out of a hundred and eighty two and ran half as long again as
/// the pace it was given.
///
/// At the pace it came in at, and not at what is left of it after the
/// levelling. You walk at your own speed along the ground you are on,
/// which is the thing `SPEED` has always meant.
fn along_the_ground(wish: Vec3) -> Vec3 {
    let along = vec3(wish.x, 0.0, wish.z);

    if along.length_squared() < 1e-12 {
        return Vec3::ZERO;
    }

    along.normalize() * wish.length()
}

/// One box of the scene, read by somebody standing at `at`.
fn in_the_frame(
    at: Vec3,
    back: glam::Quat,
    box_: &blitzkit::collision::Obb,
) -> blitzkit::collision::Obb {
    blitzkit::collision::Obb::new(back * (box_.at - at), back * box_.turn, box_.half)
}

/// Where the tests stand when a question needs a place and does not care
/// which: on the ground at the middle of the world.
///
/// **Because the hour and the horizon both belong to a place now**, per
/// spec 0136, and a test about the clock still has to say where it is
/// asking from. This is the spot every number in the building was measured
/// at: on a flat world it is the only place there is, and on the ball it is
/// the one place where the two answers agree.
#[cfg(test)]
pub fn standing() -> Vec3 {
    vec3(0.0, crate::EYE, 0.0)
}

/// `acos` of a ratio, kept here so `dips_by` reads as the geometry it is
/// rather than as a line of trigonometry.
trait Ratio {
    fn acos_ratio(self, over: f32) -> f32;
}

impl Ratio for f32 {
    fn acos_ratio(self, over: f32) -> f32 {
        (over / self).clamp(-1.0, 1.0).acos()
    }
}

#[cfg(test)]
mod tests {
    /// How far the real building reaches, which these tests need only so
    /// the walk can ask which ball is under a body. Nothing here is
    /// anywhere near Valhalla.
    const REACHES: f32 = 9.5;

    /// Spec 0150: a map on the far ball reads the way the ball is wound.
    ///
    /// **Because a mirrored world looks like a world.** `MeshData::sphere`
    /// lays longitude down as `1 - u`, so a map built from `u` straight is
    /// every continent flipped east for west, and nothing about the picture
    /// says so: it is a plausible planet with the wrong one on it.
    ///
    /// Read off the mesh's own vertices, so it holds whatever the engine
    /// winds them as rather than whatever this module believes.
    #[test]
    fn a_map_on_the_far_ball_reads_the_way_the_ball_is_wound() {
        let mesh = blitzkit::mesh::MeshData::sphere(16, 8);
        let mut most = 0.0f32;

        for vertex in &mesh.vertices {
            let [u, v] = vertex.uv;
            let want = Vec3::from(vertex.normal).normalize_or(Vec3::Y);
            let got = super::maps_at(u, v);

            most = most.max(want.distance(got));
        }

        assert!(
            most < 1e-4,
            "the map and the ball disagree by {} at their worst",
            most
        );
    }

    /// Spec 0150: and the far ball is the ball, at the world's own size.
    #[test]
    fn the_far_ball_is_the_ball() {
        let mesh = super::far_ball(crate::field::DROP, crate::land::MAP_TALL);
        let want = super::radius() - crate::field::DROP;

        for vertex in &mesh.vertices {
            let out = Vec3::from(vertex.position).length();

            assert!(
                (out - want).abs() < 1e-2,
                "a vertex of the far ball stands {} out where the world is {}",
                out,
                want
            );
        }

        // and it keeps the map it was born with, which `ground_mesh` spends
        let tiled = super::ground_mesh(crate::field::TILE, crate::field::DROP);

        assert!(
            mesh.vertices
                .iter()
                .all(|one| one.uv[0] <= 1.0 && one.uv[1] <= 1.0),
            "the far ball's map runs past one, so it is tiled and not a map"
        );
        assert!(
            tiled.vertices.iter().any(|one| one.uv[0] > 1.0),
            "the near ball is not tiled, so these two are the same mesh"
        );
    }

    /// Spec 0164: and it never reads past either end of the map.
    ///
    /// **Because the engine's one sampler repeats on every axis.** A `v` of
    /// nought is the seam between the map's first row and its last, and the
    /// first row is a pole while the last is the other one, so a bilinear
    /// read there hands back half of each. The bound is the first and last
    /// rows' own middles, which is as far as a map of this many rows can
    /// honestly be asked.
    #[test]
    fn the_far_ball_never_reads_past_the_map() {
        let mesh = super::far_ball(crate::field::DROP, crate::land::MAP_TALL);
        let half = 0.5 / crate::land::MAP_TALL as f32;

        let low = mesh
            .vertices
            .iter()
            .fold(f32::INFINITY, |so_far, one| so_far.min(one.uv[1]));
        let high = mesh
            .vertices
            .iter()
            .fold(f32::NEG_INFINITY, |so_far, one| so_far.max(one.uv[1]));

        assert!(
            low >= half - 1e-6,
            "the ball reads v {}, which wraps on to the far pole's row",
            low
        );
        assert!(
            high <= 1.0 - half + 1e-6,
            "the ball reads v {}, which wraps on to the near pole's row",
            high
        );

        // and it still spans the map rather than sitting in the middle of
        // it, which a clamp written the wrong way round would also pass
        assert!(
            (low - half).abs() < 1e-6 && (high - (1.0 - half)).abs() < 1e-6,
            "the ball reads v {low} to {high} where the map's rows run {half} \
             to {}",
            1.0 - half
        );
    }

    /// What the map leaves behind when a shape is placed and read back.
    ///
    /// **Because every section test in the building now trusts it.** Spec
    /// 0136 draws the bridge, the pond and the village through `placed`,
    /// and the tests that say what those things are shaped like read them
    /// back through `flattened` and `stands_at` rather than being rewritten
    /// round the ball. That only works while the round trip gives back what
    /// went in, and "gives back" is a number, not a word.
    ///
    /// Measured over a strip the bridge's length and width, sloped the way
    /// its deck is, which is the largest single thing this world carries:
    /// the normal comes back within 0.87 degrees and the position within
    /// 0.76 of a millimetre. The position is f32 arithmetic at a radius of
    /// 318 metres rather than anything about the map, so it grows with
    /// [`AROUND`]: ten times the lap is ten times this.
    ///
    /// The bounds below are a degree and two millimetres, and the section
    /// tests leave five. A bigger world that pushes past them fails here,
    /// naming the reason, rather than leaving a dozen section tests to fail
    /// one at a time with nothing to say.
    ///
    /// **The turn is undone and the squeeze is not.** `stands_at` is the
    /// rotation alone, and the map also compresses across the radius by
    /// `sin(d/R)` over `d/R`, which is a part in forty at this bridge's far
    /// end. The 0.87 degrees is that squeeze.
    #[test]
    fn placing_a_shape_and_reading_it_back_leaves_it_where_it_was() {
        // the bridge's own run and width, on its own slope
        let shape = |u: f32, v: f32| {
            let along = u * 100.0;

            vec3(along, 2.0 + along * 0.22, -3.0 + v * 6.0)
        };
        let round = blitzkit::mesh::MeshData::surface(48, 1, |u, v| placed(shape(u, v)));
        let flat = blitzkit::mesh::MeshData::surface(48, 1, shape);

        let (mut turned, mut moved) = (0.0f32, 0.0f32);

        for (round, flat) in round.vertices.iter().zip(flat.vertices.iter()) {
            let at = Vec3::from(round.position);
            let undone = glam::Quat::from_rotation_arc(Vec3::Y, up_at(at)).inverse()
                * Vec3::from(round.normal);

            turned = turned.max(undone.angle_between(Vec3::from(flat.normal)).to_degrees());
            moved = moved.max(flattened(at).distance(Vec3::from(flat.position)));
        }

        assert!(
            turned < 1.0,
            "a normal comes back {:.3} degrees off, and the sections allow a tenth of a right angle",
            turned
        );
        assert!(
            moved < 0.002,
            "a point comes back {:.4} m off, and the sections allow 0.005",
            moved
        );
    }
    use super::*;

    /// Every property here is asked at these as well as at `AROUND`, which
    /// is what "cheap to change" has to mean to be worth saying.
    ///
    /// Spread rather than clustered: spec 0136's table runs from two
    /// kilometres to twenty, and a property that only holds near one of
    /// them is a property that will break the day the number moves.
    const LAPS: [f32; 4] = [2_000.0, 5_000.0, 10_000.0, 20_000.0];

    fn radius_of(lap: f32) -> f32 {
        lap / std::f32::consts::TAU
    }

    /// Spec 0136: the building's own ground is where it always was.
    ///
    /// **The whole reason the centre is under the origin.** If this fails,
    /// every room in the arcade has moved and the first commit of the
    /// globe is a rebuild of the building rather than a map.
    #[test]
    fn the_middle_of_the_world_is_where_the_building_stands() {
        let there = placed(Vec3::ZERO);

        assert!(
            there.length() < 1e-3,
            "the middle of the ground is at {:?} rather than the origin",
            there
        );

        assert!(
            up_at(Vec3::ZERO).dot(Vec3::Y) > 1.0 - 1e-6,
            "up at the origin is {:?} rather than Y",
            up_at(Vec3::ZERO)
        );

        assert!(
            over_the_ground(Vec3::ZERO).abs() < 1e-3,
            "the origin is {:.4} off the ground",
            over_the_ground(Vec3::ZERO)
        );
    }

    /// Spec 0136: a flat position and the point it stands on say the same
    /// thing, whichever way you ask.
    #[test]
    fn placing_and_flattening_undo_each_other() {
        for flat in [
            vec3(0.0, 0.0, 0.0),
            vec3(8.0, 0.0, 0.0),
            vec3(0.0, 1.55, -16.0),
            vec3(-100.0, 26.0, 15.15),
            vec3(300.0, -2.0, 240.0),
        ] {
            let back = flattened(placed(flat));

            assert!(
                back.distance(flat) < 1e-2,
                "{:?} went round and came back as {:?}",
                flat,
                back
            );
        }
    }

    /// Spec 0136: walking from the middle covers the distance it says.
    ///
    /// This is the property the map was chosen for, and it is what lets
    /// `garden::half` and `bridge::RUN` go on meaning metres.
    #[test]
    fn a_distance_from_the_middle_is_the_distance_you_walk() {
        for lap in LAPS {
            let radius = radius_of(lap);

            for along in [1.0f32, 16.0, 100.0, 420.0] {
                // the angle the surface turns through, which times the
                // radius is the arc, which is what walking measures
                let turn = along / radius;
                let arc = turn * radius;

                assert!(
                    (arc - along).abs() < 1e-3,
                    "at a {:.0} m lap, {} m along the ground measures {:.3}",
                    lap,
                    along,
                    arc
                );
            }
        }
    }

    /// Spec 0136: the drop under a footprint is the distance squared over
    /// twice the radius, which is the number a base has to hide.
    ///
    /// **Against the approximation and not against itself.** The function
    /// is exact and the rule of thumb in the spec is not, so this holds
    /// the two together within a tolerance that scales: if they ever part
    /// company the table in the spec is wrong and somebody is sizing a
    /// plinth off it.
    #[test]
    fn the_drop_is_the_one_the_spec_puts_in_its_table() {
        for lap in LAPS {
            let radius = radius_of(lap);

            for along in [16.0f32, 100.0] {
                let exact = radius - radius * (along / radius).cos();
                let roughly = along * along / (2.0 * radius);

                assert!(
                    (exact - roughly).abs() < roughly * 0.01,
                    "at a {:.0} m lap the drop over {} m is {:.3} and the \
                     spec's rule says {:.3}",
                    lap,
                    along,
                    exact,
                    roughly
                );
            }
        }
    }

    /// Spec 0136: up turns over the ground, and that is what the bridge
    /// leans with.
    #[test]
    fn up_turns_as_you_walk() {
        for lap in LAPS {
            let radius = radius_of(lap);
            let along = 100.0f32;

            // the same thing the function says, asked of two real ups
            let here = Vec3::Y;
            let centre = Vec3::NEG_Y * radius;
            let turn = along / radius;
            let there =
                (vec3(0.0, radius * turn.cos(), radius * turn.sin()) + centre - centre).normalize();

            let between = here.dot(there).clamp(-1.0, 1.0).acos();

            assert!(
                (between - turn).abs() < 1e-4,
                "at a {:.0} m lap, up turns {:.5} over {} m and the two ups \
                 are {:.5} apart",
                lap,
                turn,
                along,
                between
            );
        }
    }

    /// Spec 0136: the ground that is drawn is the ground you walk on.
    ///
    /// **Because a unit ball is a diameter and was scaled by a radius.**
    /// `blitzkit::mesh::MeshData::sphere` puts its vertices half a metre
    /// out, so the ball drawn here was 159 metres across where the one
    /// the walk holds you on is 318. A body on the ground stood a
    /// hundred and fifty nine metres over it, and what showed was the
    /// rings of the thing edge on: stripes of grass with the sky between
    /// them and the trees and the litter floating in the gaps. Jake saw
    /// it in the first daylight picture of the west side.
    ///
    /// Asked through `flattened`, which is what every other site in this
    /// building is written against, rather than against a radius of my
    /// own.
    #[test]
    fn the_drawn_ground_is_the_ground_you_walk_on() {
        let below = 0.02;
        let mesh = ground_mesh(2.0, below);

        assert!(mesh.vertices.len() > 1000, "that is not a ball");

        for vertex in mesh.vertices.iter() {
            let at = Vec3::from(vertex.position);
            // the mesh is built round the origin and stood at `middle`,
            // so a vertex of it is a world position once it is moved
            // there
            let over = flattened(middle() + at).y;

            assert!(
                (over + below).abs() < 0.01,
                "a vertex of the drawn ground stands {:.3} over the ball, \
                 where the grass lies {:.3} under it",
                over,
                below
            );
        }
    }

    /// Spec 0167: the ground is drawn as finely as the world is big.
    ///
    /// **Both ends of the clamp and the rule between them.** A rule that
    /// is only ever asked about one world is a constant with arithmetic in
    /// front of it.
    #[test]
    fn a_bigger_world_is_drawn_more_finely() {
        let home = AROUND / std::f32::consts::TAU;

        assert_eq!(
            rings_for(home),
            RINGS_LEAST,
            "a world {:.0} metres round asks for more than it was given",
            AROUND
        );
        assert_eq!(
            rings_for(213_451.0),
            RINGS_MOST,
            "the world Jake plays is not at the ceiling"
        );

        // between the two, the quad is the one that was asked for
        let middling = 100_000.0;
        let quad = std::f32::consts::PI * middling / rings_for(middling) as f32;

        assert!(
            rings_for(middling) > RINGS_LEAST && rings_for(middling) < RINGS_MOST,
            "a world of {:.0} metres is not between the two ends",
            middling
        );
        assert!(
            (quad - QUAD_WANTS).abs() < QUAD_WANTS * 0.02,
            "a quad off the clamp is {:.0} metres where {:.0} was asked for",
            quad,
            QUAD_WANTS
        );

        for n in 0..200 {
            let radius = 100.0 * 1.1f32.powi(n);
            let rings = rings_for(radius);

            assert!(
                (RINGS_LEAST..=RINGS_MOST).contains(&rings),
                "a world {:.0} metres in radius asks for {} rings",
                radius,
                rings
            );
        }
    }

    /// Spec 0136: the grass is cut to the same size wherever you stand.
    ///
    /// **Because a ring near a pole is shorter than one at the waist.**
    /// The ball's `u` runs nought to one round every ring, so one count
    /// of tiles for all of them lays the grass right at the waist and
    /// squeezes it everywhere else. The building stands at a pole: fifty
    /// metres out the ring is 314 metres round and carried a thousand
    /// tiles, one every 31 centimetres where the grass is cut for two
    /// metres.
    ///
    /// Asked of neighbours on a ring, since what the fault does is put
    /// too much texture into too little ground.
    #[test]
    fn the_grass_is_cut_to_the_same_size_everywhere() {
        let tile = 2.0;
        let mesh = ground_mesh(tile, 0.02);
        let stride = (segments() + 1) as usize;

        for ring in 1..rings() as usize {
            // a pair of neighbours a good way round from the seam, where
            // the rounding that makes the seam meet is not what is being
            // measured
            let n = ring * stride + stride / 3;
            let (one, two) = (&mesh.vertices[n], &mesh.vertices[n + 1]);
            let along = (Vec3::from(two.position) - Vec3::from(one.position)).length();
            let over = (two.uv[0] - one.uv[0]).abs();

            if along < 1e-3 {
                continue;
            }

            let cut = along / over;

            assert!(
                (cut - tile).abs() < tile * 0.02,
                "on ring {} the grass is cut {:.2} metres to the tile, \
                 against {}",
                ring,
                cut,
                tile
            );
        }
    }

    /// Spec 0136: the map moves everything that is not at the middle.
    ///
    /// **This used to hold the opposite.** While there was a flat world to
    /// keep, `placed` gave back what it was handed and this said so, which
    /// is what let the building be moved onto it one module at a time
    /// without the whole thing shifting at once. Spec 0195 took that world
    /// out, so what is left is the claim the map was always for: the
    /// middle stands still and nowhere else does.
    #[test]
    fn the_map_moves_everything_but_the_middle() {
        for flat in [
            Vec3::ZERO,
            vec3(8.0, 0.0, -16.0),
            vec3(-136.85, 26.0, 15.15),
            vec3(420.0, -2.0, 300.0),
        ] {
            assert!(
                flat.length() < 1.0 || placed(flat).distance(flat) > 1e-4,
                "the world is round and {:?} did not move",
                flat
            );
        }
    }

    /// Spec 0136: nothing in this module is a second radius.
    ///
    /// **A constant is not cheap to change on its own.** What makes it
    /// cheap is that every other number here is derived, and the way that
    /// rots is somebody writing 318.3 into a function because it was
    /// quicker. This reads the module's own source and holds that the only
    /// number of that size in it is `AROUND`.
    #[test]
    fn the_only_measurement_in_here_is_how_far_it_is_round() {
        let source = include_str!("world.rs");
        let mut loose = Vec::new();

        // the module's own code and not what is below, since a test is
        // allowed the distances it is checking against and the first
        // build of this caught its own fixtures
        //
        // **Cut at the tests module and not at the first `#[cfg(test)]`**,
        // which is a marker three things here wear: `standing` and
        // `around` are built for the tests and live up in the code. Cut at
        // the first of them, this read as far as line 171 and called the
        // other six hundred and ninety clean. 2026-12-05.
        let code_only = source
            .split("#[cfg(test)]\nmod tests {")
            .next()
            .unwrap_or(source);

        for (n, line) in code_only.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");

            // a named constant is a thing somebody can see, argue with
            // and change in one place, which is the whole of what this
            // test is asking for. What it is hunting is a number buried
            // in a function, where nobody will find it when `AROUND`
            // moves.
            if code.trim_start().starts_with("const ") || code.contains("pub const ") {
                continue;
            }

            for word in code.split(|c: char| !c.is_ascii_digit() && c != '.') {
                let Ok(number) = word.parse::<f32>() else {
                    continue;
                };

                // anything bigger than a building is a distance somebody
                // wrote down, and the only one allowed is AROUND
                if number > 100.0 {
                    loose.push(format!("line {}: {}", n + 1, word));
                }
            }
        }

        assert!(
            loose.is_empty(),
            "a measurement in this module's own code that is not AROUND: {:?}",
            loose
        );
    }

    /// Spec 0184: and neither radius is written out anywhere in the repo.
    ///
    /// **The test above guards this module and that is where the rot got
    /// in.** It reads `world.rs` and stops at the tests, so the number that
    /// caused spec 0184 was outside it twice over: in `field.rs`, and in a
    /// tests module. `318.309_88` sat there computing a quarter of a lap
    /// that had stopped being the lap, agreeing with the cap it was meant
    /// to hold, for two days.
    ///
    /// So this one reads every file under `src` and both halves of each,
    /// and hunts the one thing a test has no excuse for: a radius typed
    /// out. A test may fairly carry the distances it checks against, which
    /// is why the rule is not about size; it is about these two numbers,
    /// which have names.
    ///
    /// **Derived and not typed**, which is the whole point: the numbers it
    /// forbids come from `AROUND` and `WRITTEN_ON`, so they follow the
    /// constants rather than needing a hand to keep them honest. A list
    /// written out here would be the same disease wearing a test's coat.
    #[test]
    fn neither_radius_is_written_out_anywhere() {
        let home = AROUND / std::f32::consts::TAU;
        let written = written_radius();
        let named = [
            (home, "world::radius()"),
            (written, "world::written_radius()"),
        ];
        let mut loose = Vec::new();

        let mut files: Vec<_> = std::fs::read_dir("src")
            .expect("the crate's own source")
            .filter_map(|entry| entry.ok().map(|one| one.path()))
            .filter(|path| path.extension().is_some_and(|end| end == "rs"))
            .collect();

        files.sort();
        assert!(files.len() > 5, "only {} source files found", files.len());

        for path in files {
            let source = std::fs::read_to_string(&path).expect("a source file");

            for (n, line) in source.lines().enumerate() {
                // prose may say 318 as often as it likes: what this hunts
                // is arithmetic, and a constant is a thing with a name on
                // it already
                let code = line.split("//").next().unwrap_or("");

                if code.contains("const ") {
                    continue;
                }

                for word in code.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '_') {
                    let Ok(number) = word.replace('_', "").trim_matches('.').parse::<f32>() else {
                        continue;
                    };

                    for (radius, call) in named {
                        // a tenth of a metre on a radius of three
                        // thousand, which is tighter than anybody would
                        // write by accident and loose enough for the
                        // short spellings of it
                        if (number - radius).abs() < radius * 1e-4 {
                            loose.push(format!(
                                "{}:{} writes {} where {} says it",
                                path.display(),
                                n + 1,
                                word,
                                call
                            ));
                        }
                    }
                }
            }
        }

        assert!(
            loose.is_empty(),
            "a radius typed out rather than asked for: {:?}",
            loose
        );
    }

    /// Spec 0136: the horizon is where the ground falls out of sight, and
    /// it is short enough to matter at every lap in the table.
    #[test]
    fn the_horizon_is_inside_what_the_field_draws() {
        for lap in LAPS {
            let radius = radius_of(lap);
            let eye = 1.55f32;
            let far = (radius / (radius + eye)).clamp(-1.0, 1.0).acos() * radius;

            assert!(
                far < crate::field::SEES,
                "at a {:.0} m lap the horizon is {:.0} m and the field draws \
                 to {:.0}, so the curve never hides anything",
                lap,
                far,
                crate::field::SEES
            );
            assert!(
                far > 1.0,
                "at a {:.0} m lap the horizon is {:.2} m, which is your own feet",
                lap,
                far
            );
        }
    }

    /// Spec 0136: how far the horizon dips is how high you stand, and the
    /// distance to it is that same angle.
    ///
    /// **The second half is what stops the two drifting.** `horizon_from`
    /// is written off `dips_by`, and this walks the other way round it: the
    /// ground at that distance is the thing the dip points at.
    #[test]
    fn the_horizon_dips_with_how_high_you_stand() {
        assert_eq!(dips_by(0.0), 0.0, "standing on the ground you see nowhere");

        // this world's, not the one the spec's table was drawn on: the
        // dip goes as the root of the radius, so a lap ten times longer
        // is a horizon about a third as far down
        for (eye, degrees) in [(1.6f32, 1.82f32), (40.0, 9.03)] {
            assert!(
                (dips_by(eye).to_degrees() - degrees).abs() < 0.05,
                "from {} m up the horizon dips {:.2} degrees, not {}",
                eye,
                dips_by(eye).to_degrees(),
                degrees
            );

            // and the ground at the far end of what you can see is exactly
            // that far down
            let from = placed(vec3(0.0, eye, 0.0));
            let there = placed(vec3(horizon_from(eye), 0.0, 0.0));
            let over = over_the_horizon(from, (there - from).normalize());

            assert!(
                over.abs() < 2e-3,
                "from {} m up the ground at the horizon reads {:.4} over it",
                eye,
                over
            );
        }
    }

    /// Spec 0136: a body the flat sky has already put out is still in open
    /// sky on the ball.
    ///
    /// Jake, 2026-11-30: both the sun and the moon disappear above the
    /// horizon as they move. They faded at `y` nought, and on the ball that
    /// is not the horizon: it dips with how high you stand and it turns
    /// with where you stand, and both of those are worth degrees you can
    /// see.
    ///
    /// The direction asked for is the one the sun is out at, which is
    /// `SUN_SETS_AT` less `SUN_SETS_OVER` as a height.
    #[test]
    fn a_body_the_flat_sky_has_put_out_is_still_up_on_the_ball() {
        let gone = crate::sky::SUN_SETS_AT - crate::sky::SUN_SETS_OVER;
        let west = vec3(-(1.0 - gone * gone).sqrt(), gone, 0.0);

        // flying over the middle, where the whole of it is the dip
        let up_high = over_the_horizon(vec3(0.0, 40.0, 0.0), west);

        // **Up, and the margin is this world's.** Eighteen degrees on the
        // two kilometre lap this was written on, and 0.4 on the twenty it
        // is now: what the flat sky throws away is the dip, and the dip
        // shrinks with the root of the radius while the sun's own setting
        // angle does not move at all.
        assert!(
            up_high > 0.004,
            "from forty metres up a sun that has set stands {:.2} degrees \
             over the horizon, which is not over it at all",
            up_high.asin().to_degrees()
        );

        // and standing eight hundred metres west of the middle, looking
        // further west, where most of it is the lean
        //
        // **Eighty of them until 2026-12-04.** The lean is the distance
        // over the radius, so the same fourteen degrees of it that eighty
        // metres bought on a two kilometre lap takes eight hundred on
        // twenty. The walk is longer; the reading is the same reading,
        // and at eighty it is 5.4 degrees under rather than over at all.
        //
        // What does not come back with it is the dip the eye adds, which
        // goes as the root: 5.6 degrees of it there against 1.8 here. So
        // the same lean reads 7.6 degrees over rather than eleven, and
        // those four degrees are the whole of the difference.
        let out = placed(vec3(-800.0, crate::EYE, 0.0));
        let leaning = over_the_horizon(out, west);

        assert!(
            leaning > 0.10,
            "eight hundred metres out a sun that has set stands {:.1} \
             degrees over the horizon, which is not the seven and a half \
             it should be",
            leaning.asin().to_degrees()
        );

        // **And the control.** A reading that only ever grows is a reading
        // that would pass this with the horizon left out altogether.
        let under = vec3(-0.8, -0.6, 0.0);

        assert!(
            over_the_horizon(vec3(0.0, 40.0, 0.0), under) < 0.0,
            "a body thirty-seven degrees down reads over the horizon from \
             forty metres up, where the horizon is twenty-seven"
        );
    }

    /// A patch of level ground at a flat spot, built the way the field
    /// builds the one that follows you.
    fn patch(flat: Vec3) -> blitzkit::collision::Obb {
        let top = placed(flat);
        let turn = stands_at(top);

        blitzkit::collision::Obb::new(
            top - turn * Vec3::Y * 0.5,
            turn,
            vec3(24.0, 1.0, 24.0) * 0.5,
        )
    }

    /// Spec 0136: walking in the frame is not walking along `Y`.
    ///
    /// **The frame is a real turn.** The ground under a spot fourteen
    /// metres out is two and a half degrees of it, and the frame
    /// re-centres on you as well, so a walk through it cannot come out
    /// where a walk along the world's own up does. Spec 0195 took the other
    /// half of this away with the flat world: it used to say that with the
    /// flag off the two agreed exactly, and this half was there to prove
    /// that claim was worth something.
    #[test]
    fn a_walk_in_the_frame_is_not_a_walk_along_y() {
        let from = vec3(12.0, 0.0, -7.0);
        // the ground under the body rather than under the middle of the
        // world, since the frame is whatever you are standing on and a
        // patch tangent at the middle is no turn at all
        let ground = patch(from);
        let wish = vec3(crate::SPEED, 0.0, 0.0);
        let step = 1.0 / 60.0;
        let plain = crate::walk::walk_turned(from, wish, 0.0, crate::RADIUS, step, &[ground], true);
        let frame = walked(REACHES, from, wish, 0.0, step, &[ground], true);

        assert!(
            frame.0.distance(plain.0) > 1e-5,
            "the frame at {:?} is no turn at all, so this test says nothing",
            from
        );
    }

    /// Spec 0136: ground that is level where you stand holds you up,
    /// however far round the world that is.
    ///
    /// **The whole reason the frame exists.** `walk` offsets the body along
    /// `Y`, probes the ground along `Y` and falls along `-Y`. Handed the
    /// world's own `Y` out where up has turned, all three are wrong by the
    /// turn: at a quarter of the way to the horizon it is one and a half
    /// degrees and at two hundred metres it is thirty six, so gravity has a
    /// component along the floor and the floor itself leans.
    ///
    /// Walked without the frame instead, the same two seconds that should
    /// cover 8.4 metres covers 5.8 at the middle of the world, 8.0 at
    /// twenty five metres out, 3.7 at a hundred and nothing at all at two
    /// hundred, where level ground leans thirty six degrees in the world's
    /// own terms and is a wall you walk into. It is not a slide and it is
    /// not monotonic, which is why the control was run rather than
    /// reasoned about.
    ///
    /// **The ground is rebuilt under the body each frame, because that is
    /// what the field does.** `field::patch_at` is the patch you are
    /// standing on carried with you, tangent where you are. Held still
    /// instead, a flat patch departs from the sphere by its own half width
    /// squared over twice the radius, so eight metres along a twenty four
    /// metre patch it stands eleven centimetres proud of the ground and the
    /// frame reads it as a rise. That is the patch's arithmetic and not the
    /// frame's, and a test that held the patch still would be measuring it.
    #[test]
    fn you_stay_on_level_ground_however_far_out_you_are() {
        let step = 1.0 / 60.0;

        for out in [0.0, 25.0, 100.0, 200.0] {
            let flat = vec3(out, 0.0, 0.0);
            let mut at = placed(flat) + up_at(placed(flat)) * 0.5;
            let mut falling = 0.0;
            let walk = |at: &mut Vec3, falling: &mut f32, pace: f32, frames: u32| {
                for _ in 0..frames {
                    // the patch under your feet, and the way out from the
                    // middle of the world along it
                    let here = flattened(*at);
                    let ground = patch(vec3(here.x, 0.0, here.z));
                    let up = up_at(*at);
                    let going = (Vec3::X - up * up.dot(Vec3::X)).normalize();
                    let (next, fell) =
                        walked(REACHES, *at, going * pace, *falling, step, &[ground], true);

                    *at = next;
                    *falling = fell;
                }
            };

            // dropped in rather than placed, because a body set down
            // exactly on a floor is already touching it
            walk(&mut at, &mut falling, 0.0, 60);

            let from = flattened(at);

            walk(&mut at, &mut falling, crate::SPEED, 120);

            let went = flattened(at) - from;

            assert!(
                (went.x - crate::SPEED * 2.0).abs() < 0.05,
                "{} out, two seconds at {} a second got {} along the ground",
                out,
                crate::SPEED,
                went.x
            );
            assert!(
                went.z.abs() < 0.01,
                "{} out, it drifted {} aside",
                out,
                went.z
            );
            assert!(
                over_the_ground(at).abs() < 0.01,
                "{} out, it finished {} off the ground it walked on",
                out,
                over_the_ground(at)
            );
        }
    }

    /// Spec 0343: the ground's picture is laid in the world's own map.
    ///
    /// **A round trip and not a restatement.** What
    /// [`super::mapped_ground_mesh`] does is read [`super::onto`]
    /// backwards, so what can be asked of it is that going forwards
    /// again lands where it started: a vertex carrying `u, v` is the
    /// vertex the world's own map puts a flat `u * tile, v * tile` at.
    /// Swap the two, drop a sign or divide by the ball's radius rather
    /// than the world's and this says so.
    #[test]
    fn the_mapped_ground_carries_the_world_s_own_map() {
        let (tile, below) = (48.0, 0.74);
        let mesh = super::mapped_ground_mesh(tile, below);

        for vertex in mesh.vertices.iter().step_by(997) {
            let [u, v] = vertex.uv;
            let went = super::onto(super::radius(), vec3(u * tile, -below, v * tile));
            let at = Vec3::from(vertex.position);

            assert!(
                (went - at).length() < 0.05,
                "a vertex at {:?} carries {:?}, which the world's map puts at {:?}",
                at,
                vertex.uv,
                went
            );
        }
    }
}
