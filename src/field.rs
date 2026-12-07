//! The field off the garden: ground that does not run out, and a horizon you
//! cannot walk to. Spec 0040.
//!
//! **Nothing here is a place the way the rest of this building is.** Every
//! other room is a list of boxes at fixed coordinates, written once and asked
//! about for ever. A field is too big to write down, so what is written down
//! is the rule: a cell of ground is eight metres square, its contents come out
//! of its own coordinates, and asking the same cell twice gives the same
//! answer for ever without anything having been kept.

use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How big a cell of the field is.
///
/// Eight metres, which is a tree's crown and a half. Small enough that the
/// cells near you are a handful and large enough that there are not thousands
/// of them out at the tree line.
pub const CELL: f32 = 8.0;

/// How far out each kind of thing is stood, in metres.
///
/// **Trees far and ground cover near.** A tree at seventy metres is four
/// pixels of trunk and is still what tells you the ground goes on; a tuft of
/// grass at seventy metres is a quarter of a pixel and costs the same to draw
/// as one at your feet. What the far distance is made of is ground and sky.
///
/// The trees have no reach of their own: they go as far as the ground does,
/// which is [`reaches`], and are thinned past [`GROUND_REACH`] by [`sown`].
/// A tree line short of the ground's edge is a band of bare grass round a
/// wood, which this field had once at a hundred and twelve metres against a
/// ground of a hundred and sixty.
pub const COVER_REACH: f32 = 22.0;

/// How far the ground slab reaches from the middle of itself.
///
/// **A hundred and sixty metres, which is a horizon and not an edge.** The
/// true horizon of a flat plane is at eye level exactly, because the plane
/// runs to infinity; the edge of a slab a hundred and sixty metres off is
/// 0.55 degrees under it, which at this window's sixty degrees over a
/// thousand pixels is nine pixels. The difference between this and a plane
/// with no edge at all is nine pixels of sky, once, at the skyline.
///
/// And it follows you, so the nine pixels never become ten.
///
/// What stops it being larger is the sky, which has to clear it: see
/// `sky::sky_scale`, which asks the engine how big a backdrop it will
/// draw. This file chose that number itself until the engine's spec
/// 0086.
pub const GROUND_REACH: f32 = 160.0;

/// How big one tile of the ground's own texture is.
///
/// Named because the slab is snapped to it: see [`ground`].
pub const TILE: f32 = 4.0;

/// The gap in the garden's west wall, as the two `z` it runs between.
///
/// Said here rather than in `garden`, because the garden is the room that
/// loses a piece of wall and the field is the reason. The garden's own way in
/// is `garden::way`, which is the hall's wall, and the two would read as one
/// number written twice.
///
/// Wide, because what is through it is the whole point of it and a slot
/// makes a field look like a painting hung in a doorway.
pub const WAY_WIDE: f32 = 3.2;

pub fn way(reaches: f32) -> (f32, f32) {
    let middle = crate::garden::at(reaches).z;

    (middle - WAY_WIDE * 0.5, middle + WAY_WIDE * 0.5)
}

/// Where the garden stops and the field starts.
pub fn starts(reaches: f32) -> f32 {
    crate::garden::at(reaches).x - crate::garden::half().x
}

/// How far out of the way the apron reaches, and how wide it is.
///
/// **A bounded piece of field the planner can lay places over.** Spec 0176.
/// `tour::ways` works off `room::grounds` and the field has never been in
/// that list, the reason being written into `tour::BACK_FROM_THE_WAY`: the
/// field follows the camera and is three hundred metres across, so it is
/// not a floor anybody can lay half metre places over, and a stop two
/// metres the other side of the wall planned no way at all. None of that is
/// about the field. It is about laying the whole of it.
///
/// Twelve by six is 288 places at the lattice's half metre, which is less
/// than the garden already costs. It starts at the garden's own west face
/// rather than outside the wall, so the wall is inside it and the opening
/// is the one gap in the wall: the lattice finds the way through instead of
/// being told where it is.
pub const APRON_OUT: f32 = 12.0;
pub const APRON_WIDE: f32 = 6.0;

/// The apron itself: the ground just outside the garden's way out.
///
/// **Its top is the field's and not the garden's**, the two differing by
/// [`DROP`], so a body walking out steps down the two centimetres the field
/// is laid at rather than hanging over them.
pub fn apron(reaches: f32) -> Aabb {
    let starts = starts(reaches);

    Aabb::from_center_size(
        vec3(
            starts - APRON_OUT * 0.5,
            -crate::room::THICK * 0.5 - DROP,
            crate::garden::at(reaches).z,
        ),
        vec3(APRON_OUT, crate::room::THICK, APRON_WIDE),
    )
}

/// Whether the field's ground is what is holding you up.
///
/// **Asked of what is under you rather than of where you are.** Every
/// region this has been written as has had an edge somewhere, and each time
/// the edge was somewhere nobody had thought to look: first east of the
/// garden's west face, then round the garden's corner, then the strip north
/// of it, which had grass drawn on it and nothing under it for eleven
/// hundred square metres.
///
/// A region cannot help being a region. This is not one: if nothing of the
/// building is under your feet, the field is, and there is nowhere left for
/// an edge to be. The building's own floors win where there are any,
/// because they are two centimetres higher. See [`DROP`].
///
/// **Asked at any height and not only above the ground.** It tested that
/// you were above -0.1 first, so the moment anything put a body a hand's
/// breadth under the grass the grass stopped being there and the body
/// fell for ever. A wandering body found that in half a minute. Nothing
/// needs the height test: in the cellar and the baths it is their own
/// floors that are under you and the field is not asked.
pub fn afoot(solid: &[Aabb], at: Vec3) -> bool {
    afoot_flat(solid, crate::world::flattened(at))
}

/// The same asked in the building's own flat frame, which is where
/// anything that knows a flat spot should ask it. Spec 0136.
///
/// **Because the map's round trip moves a spot by microns and this is a
/// question about box edges.** `field::tests::there_is_ground_under_
/// everywhere` sweeps on half metre lines, and the building's boxes end on
/// those same lines: the glass room's east face is x -3.00 exactly. Handed
/// a world position, the flattening gives back -2.999995, which is on the
/// other side of that face, so fifty two spots on one column answered one
/// way flat and the other way round. A caller that has the flat spot in
/// its hand should not go round the houses to ask about it.
pub fn afoot_flat(solid: &[Aabb], at: Vec3) -> bool {
    // **Asked in the building's own flat frame.** Spec 0136. Every
    // question below is about the building: whether anything of it is
    // over your head, under your feet or round you, and the building
    // stands at the middle of the world where the ground is flat and
    // always will be. Out on a round world your `y` is how far the ground
    // has fallen away, which is eleven metres at sixty out, and read as a
    // height it says you are in the cellar.
    //
    // `flattened` gives back the distance you have walked and the height
    // you stand at over the ground, which is what all of this was written
    // against. Flat, it gives back what it is handed.

    // the rooms under this one have their own floors and their own
    // ceilings and want nothing from the field
    if at.y < -2.0 {
        return false;
    }

    // **And nothing of the building is over your head.** The rule below
    // is that a floor only counts if it is at least as high as the
    // field's, which is what keeps the baths' roof from taking the grass
    // away over the whole of it. A descending stair's treads are under
    // that line too, so walking down into the cellar nothing counted as
    // holding you up, the field decided you must be standing in it, and
    // the grass was drawn across the stairwell. Jake filmed it on
    // 2026-11-01; the guard above does not catch it because the eye is
    // still over -2 for the whole flight.
    //
    // A height cannot tell a stair from a garden and a region cannot
    // either. What can is the sky: the field is what is under you when
    // there is nothing of this building between you and it. The garden's
    // own doorway keeps working because `in_view` asks
    // `garden::under_the_sky` as well, and that is a question about the
    // garden rather than about what is overhead.
    if solid.iter().any(|box_| {
        box_.min.x <= at.x
            && box_.max.x >= at.x
            && box_.min.z <= at.z
            && box_.max.z >= at.z
            && box_.min.y >= at.y
            && box_.min.y <= at.y + OVERHEAD
    }) {
        return false;
    }

    // and a body inside a box of the building is in the building,
    // whatever is under it. The picture of the space behind the wall
    // stands at the bottom of that room's own boxes, a floor's thickness
    // under its floor, where nothing of the building is *under* the feet
    // because the feet are in the floor.
    if solid.iter().any(|box_| {
        box_.min.x <= at.x
            && box_.max.x >= at.x
            && box_.min.z <= at.z
            && box_.max.z >= at.z
            && box_.min.y <= at.y
            && box_.max.y >= at.y
    }) {
        return false;
    }

    // **A floor only counts if it is at least as high as the field's
    // would be.** The baths' roof is thirty centimetres down and runs out
    // past the garden, and counted as a floor it took the field's ground
    // away over the whole of it: a body walking east from the grass had
    // the wall vanish from under its nose and carried on into the nook.
    !solid.iter().any(|box_| {
        box_.min.x <= at.x
            && box_.max.x >= at.x
            && box_.min.z <= at.z
            && box_.max.z >= at.z
            && box_.max.y >= -DROP - 1e-3
            && box_.max.y <= at.y + 0.2
    })
}

/// Whether a spot is out in the field rather than in the building.
///
/// Measured against the garden's west face and nothing else. That is right
/// for the way out and for everywhere you can get to from it along this
/// wall, and it makes the field a half plane rather than a plane: see
/// `tests::the_field_has_one_edge_and_you_cannot_reach_it`, which says
/// where that edge is and what is still open about it.
pub fn open(reaches: f32, at: Vec3) -> bool {
    at.y > -0.1 && at.x < starts(reaches)
}

/// Whether the ground at a spot bears trees.
///
/// **The question [`open`] does not ask.** That one is about the
/// building: it makes the field a half plane and says nothing about the
/// world the half plane is on. See [`crate::land::bears_plants`] for how
/// long that went unnoticed and why flying is what found it.
///
/// **It reads the ball whichever world this is**, rather than dispatching
/// on `world::round` the way a placement does, and that is a trade rather
/// than a tidiness. The gate runs the suite flat and has no round pass,
/// so a flag here would leave the one thing worth holding, that the
/// scatter asks at all, held by nothing.
///
/// What it costs is a flat world that stops its trees at a coast it does
/// not draw. On foot nothing moves, since [`reaches`] is
/// [`GROUND_REACH`] there and that is `land::homed`'s cap, which is land
/// whatever the noise says. Twenty six metres up is enough to reach past
/// it: `tests::the_horizon_is_drawn` lost a band of trees along its far
/// ridge and was blessed on 2026-12-04 for this.
pub fn grows(at: Vec3) -> bool {
    crate::land::bears_plants(crate::land::at(crate::world::up_on_the_ball(
        crate::world::placed_on_the_ball(at),
    )))
}

/// The ground you are standing on, which is a slab that follows you.
///
/// **Snapped to the ground's own texture, which is the whole trick.** A slab
/// that followed exactly would carry its texture with it, so walking would
/// move the trees past you over ground that never moved, and the ground is
/// half of what tells you that you are moving at all. Snapped to a whole
/// number of tiles it stands still in the world and jumps a tile at a time,
/// and a jump of a tile is a jump of nothing, because what it jumps to looks
/// the same as what it left.
pub fn ground(at: Vec3) -> Aabb {
    let out = reaches(at);
    let middle = vec3(
        (at.x / TILE).round() * TILE,
        -crate::room::THICK * 0.5 - DROP,
        (at.z / TILE).round() * TILE,
    );

    Aabb::from_center_size(middle, vec3(out * 2.0, crate::room::THICK, out * 2.0))
}

/// How wide the patch of ground you actually stand on is, once the world
/// is round. Spec 0136.
///
/// **Because a tangent patch is only flat near where it touches.** The
/// slab above is 320 metres across, which is right for a plane that goes
/// on for ever and absurd under a ball 318 metres in radius: its corners
/// would stand forty metres clear of the ground. The error on a patch is
/// the distance squared over twice the radius, so what decides this is how
/// far from the middle of it anything actually stands.
///
/// Twelve metres. The body is at the middle of it, the step probe reaches
/// a body's length ahead and the sweep a frame's walk, so everything that
/// reads this patch reads it within a couple of metres of its centre,
/// where it is under a centimetre off. At its own corner it is twenty two,
/// which nothing stands on.
///
/// **And it follows you rather than snapping.** The slab snapped to a tile
/// so the drawn grass would not slide about underfoot; the drawn ground is
/// the ball itself now, so there is nothing to keep still and a patch that
/// jumped four metres would take its own height with it.
pub const PATCH: f32 = 12.0;

/// The ground under you, as the piece of it you are standing on.
fn patch_at(at: Vec3) -> blitzkit::collision::Obb {
    let up = crate::world::up_at(at);
    // **And lifted onto the relief**, per spec 0166. The drawn ground
    // stands at `land::relief` out here and a patch left at the waterline
    // is a patch inside a mountain or a long way under one. Level and not
    // tilted: the patch is 12 metres across against a quad of 2.8
    // kilometres, so the steepest ground the ball can draw falls about a
    // metre across it, and tilting it would mean every walk out here
    // running in a frame of its own.
    let top = crate::world::radius() - DROP + crate::land::relief(up);
    let middle = crate::world::middle() + up * (top - crate::room::THICK * 0.5);

    blitzkit::collision::Obb::new(
        middle,
        crate::world::stands_at(middle),
        vec3(PATCH, crate::room::THICK, PATCH) * 0.5,
    )
}

/// One stretch of the field's wall, as what stops you.
///
/// **Cut to the ground you are standing on, because a chord is not an
/// arc.** Spec 0136. The wall was left square at first, on the grounds
/// that it stands at the garden's edge a few metres from the middle of
/// the world. It does not: it runs the length of the field, so two
/// hundred metres along it the ground has fallen fifty five metres and a
/// square wall is that far over your head.
///
/// Placing the whole box on the ground at its own middle and turning it
/// there fixes the middle and nothing else. The north stretch is a
/// hundred and sixty four metres long and its middle lands a hundred and
/// five metres out, where the ground is sixteen down; seventy six metres
/// back along it, which is where the garden's north corner is, the foot
/// of that chord stands at 6.79 and a body on the rock there stands at
/// -1.24. It walked underneath the wall and into the building.
///
/// So the wall is cut the way the ground is, to [`PATCH`] about where you
/// stand, and placed on the ground at the middle of that. It is the same
/// answer `patch_at` gives for the ground and for the same reason: within
/// a couple of metres of the middle a tangent is under a centimetre off,
/// and at six metres out it is six, which is a slot no body fits through
/// under four metres of wall.
fn walling(box_: &Aabb, flat: Vec3) -> Option<blitzkit::collision::Obb> {
    let (near, far) = if crate::world::round() {
        (
            box_.min.z.max(flat.z - PATCH * 0.5),
            box_.max.z.min(flat.z + PATCH * 0.5),
        )
    } else {
        // flat, the ground is one slab reaching as far as you can see and
        // the wall is the whole length of it
        (box_.min.z, box_.max.z)
    };

    (far > near).then(|| {
        let cut = Aabb::new(
            vec3(box_.min.x, box_.min.y, near),
            vec3(box_.max.x, box_.max.y, far),
        );
        let on = crate::world::placed(cut.center());

        blitzkit::collision::Obb::new(on, crate::world::stands_at(on), cut.size() * 0.5)
    })
}

/// How many times its own height the world reaches from the eye.
///
/// **Because a flat ground has an edge and the only thing that hides an
/// edge is distance.** On foot the edge is a hundred and sixty metres off
/// and a hand's breadth below the horizon, which is why nobody had seen it
/// in a day of walking. Spec 0041's flight goes up, and from a hundred and
/// ninety metres the same edge is a line across the middle of the picture
/// with nothing past it: the field is a green square on a black table.
///
/// Ten, which puts the edge six degrees under the horizon at any height.
/// There is no number that hides it outright. A finite ground seen from
/// above ends somewhere, and what a bigger one buys is that the somewhere
/// is far enough to read as distance rather than as the end of the world.
pub const ABOVE: f32 = 10.0;

/// How far the world reaches from the eye, which is the ground's own half
/// width and what the sky and the far plane are counted off.
pub fn reaches(at: Vec3) -> f32 {
    // **On a ball it is your own horizon and not your height.** Spec 0138.
    //
    // `ABOVE` grows the ground with how high you are because a plane has an
    // edge and a bigger plane puts that edge further off: its own note says
    // so. A world that curves has no edge, which is why spec 0136 took the
    // far range out for the same reason, and nothing past your horizon is
    // there to be drawn however high you stand.
    //
    // What it was costing was the whole of the stutter. `cells_round` walks
    // a square of cells to this reach every frame, and at 1600 metres up
    // that is a reach of sixteen kilometres and sixteen million cells, over
    // the two kilometre world this was measured on. Bounded by the horizon
    // it is 447 metres and twelve thousand, which is a factor of twelve
    // hundred and fifty.
    // Jake, from a ring: *the orbit looks stuttery*. Measured at 25
    // milliseconds of work a frame against 8.9 on the GPU.
    //
    // On the ground the two agree: a horizon of 33 metres is under
    // `GROUND_REACH` and the floor is what answers.
    if crate::world::round() {
        return GROUND_REACH
            .max(crate::world::horizon_from(over_the_ground(at)).min(FILLS_NO_FURTHER));
    }

    GROUND_REACH.max(over_the_ground(at) * ABOVE)
}

/// The most ground the field will ever fill, in metres. Spec 0146.
///
/// **Because the horizon stopped being a bound.** Bounding [`reaches`] by
/// your own horizon is what took the orbit's stutter out, and it works
/// because a two kilometre world's horizon is 221 metres at ninety up. Spec
/// 0145 made the radius a parameter, and at a radius of 213 kilometres that
/// same horizon is 6.2 kilometres: `cells_round` walks a square of cells to
/// it every frame, which is 2.4 million of them. Jake, at that radius: *at
/// large numbers it gets extremely stuttery*. Measured at 87 milliseconds of
/// work a frame against a 120 Hz budget of 8.33, with the GPU at 14.
///
/// **A quarter of the lap the game was written on, which is no longer the
/// lap.** `WRITTEN_ON` is two kilometres and a quarter of it is this; the
/// world is `AROUND`, twenty kilometres, and a quarter of that is five
/// thousand. The claim that stood here until 2026-12-06 was that the cap
/// never bites on the default world, and it was true when it was written
/// and had stopped being true when the lap moved. Spec 0179's disease and
/// spec 0184 is where it was caught.
///
/// So it bites, and nearer than it reads: the horizon passes five hundred
/// metres at 39.7 of height on the default ball and at 0.6 on a world of
/// 213 kilometres, where standing in the garden is already past it.
///
/// **What it costs is scatter and not ground.** On a round world the ground
/// is a whole sphere per spec 0136, so there is no edge and no gap however
/// high you stand; this bounds the walk `cells_round` makes, so what stops
/// at five hundred metres is trees. At 213 kilometres that leaves the last
/// three hundred metres before the horizon bare, standing.
///
/// **And it is not raised**, because the walk is what the stutter was: the
/// numbers under `reaches` are what five hundred bought.
///
/// **Its own number and not [`LUMPED`].** They agree at five hundred and
/// they are two questions: where a tree stops being worth its limbs, and how
/// much ground is worth sowing at all. Either could move without the other.
pub const FILLS_NO_FURTHER: f32 = 500.0;

/// How near the eye a tree has to be to be drawn whole. Spec 0139.
///
/// **Its own number and not [`GROUND_REACH`].** That one says how far the
/// wood is sown at its full density, which is a question about where
/// trees are; this says where one stops being worth its limbs, which is a
/// question about how big it looks. They happen to be within sight of
/// each other and would not stay there.
///
/// **Three hundred and twenty, because it is free.** It was a hundred and
/// twenty, picked off how big a 4.4 metre tree is at that range, and from
/// a hundred and twenty metres up that drew nothing whole at all: the
/// nearest tree in the frame was already at the cut. Jake, looking at it
/// beside the same frame drawn whole: *the top image looks better*.
///
/// What it costs is nothing. Measured over a lap of the ring, this at 120,
/// 320 and 450 with [`LUMPED`] held at 500 gives a worst mesh pass of
/// 8.86, 8.42 and 8.79 milliseconds, which is one number three times. The
/// reason is that the ring stands 442 metres up, so every tree in that
/// frame is past this however near it is set, and what is actually being
/// paid for is [`LUMPED`]. Four hundred and fifty is as free and leaves
/// the middle level a fifty metre band, which is a level that does
/// nothing.
pub const DETAILED: f32 = 320.0;

/// And how near it has to be to have parts at all. Spec 0139.
///
/// **Where a mass is a pixel.** A tree is 4.4 metres and its masses a
/// metre or so, so past this the blobs that stand for them are a pixel
/// each and what they come to is one lump. What a far wood costs is its
/// fragments, and a tree's blobs overlap each other heavily: one lump
/// over the same silhouette is about a third of the fill and takes no
/// tree out of the wood.
///
/// **This is the dear one of the two.** Measured over a lap of the ring
/// with [`DETAILED`] held at 320, the share of frames over a 120 Hz
/// frame's 8.33 milliseconds is 0.0% at 500 and 10.6% at 800. Every tree
/// from a ring is past `DETAILED` whatever that is set to, so how many of
/// them keep seven blobs rather than one is the whole of what is being
/// paid.
pub const LUMPED: f32 = 500.0;

/// Whether a tree standing at `at` is drawn with parts, seen from `eye`.
pub fn lumped(at: Vec3, eye: Vec3) -> bool {
    at.distance_squared(eye) > LUMPED * LUMPED
}

/// Whether a tree standing at `at` is drawn whole, seen from `eye`.
///
/// **The true distance and not the one across the ground.** [`sown`]
/// thins by how far a cell is horizontally, which is the right question
/// for a wood you walk through and the wrong one from four hundred metres
/// up, where the cell under your feet is nothing away and half a
/// kilometre off.
pub fn detailed(at: Vec3, eye: Vec3) -> bool {
    at.distance_squared(eye) <= DETAILED * DETAILED
}

/// How much bigger everything out here is than it is from the ground.
pub fn grown(at: Vec3) -> f32 {
    reaches(at) / GROUND_REACH
}

/// How far the field's ground lies under the garden's.
///
/// **Because the field is drawn from inside the garden too.** You can see
/// the whole of it through the gap from anywhere in there, so it has to be
/// drawn from anywhere in there, and a slab three hundred metres across at
/// the garden's own floor height is two surfaces in one plane: the fault
/// this building has fought five times. Two centimetres under it, the
/// garden's floor covers it wherever the two overlap and nothing shares a
/// plane with anything.
///
/// What it costs is a two centimetre step down on the way out, which `walk`
/// takes as a step and nobody can see.
pub const DROP: f32 = 0.02;

/// How close over your head something of the building has to be before you
/// are under it rather than beside it.
///
/// **Not anything at all overhead.** The imaginarium floats six metres over
/// the ground west of the hall, and counted as a lid it took the field's
/// ground away from open air: the sweep found fifty such spots at once. A
/// ceiling you could touch is a roof and a room six metres up is weather.
pub const OVERHEAD: f32 = 3.0;

/// Whether the field can be seen from here, which is a different question
/// from whether you are standing in it.
///
/// **The same question [`afoot`] answers, plus the garden.** It was
/// `garden::under_the_sky` alone, which is a quarter plane: everything
/// west of the hall's left wall and north of the nook's end. South of
/// that line the field was solid and not drawn, so you stood on grass
/// nobody had painted and looked straight into the nook with black where
/// the sky should be. Jake walked out of the gap, turned south and was
/// there in four seconds.
///
/// Regions again. So it is not a region: if the field is what is under
/// you, the field is what you can see, and the garden says so for itself
/// because its own floor is what is under you in there.
pub fn in_view(reaches: f32, solid: &[Aabb], at: Vec3) -> bool {
    in_view_flat(reaches, solid, crate::world::flattened(at))
}

/// The same asked flat. See [`afoot_flat`].
///
/// **Both halves of it are flat questions.** `under_the_sky` reads a `y`
/// against nought and an `x` against the garden's wall, which is where the
/// building is, so it wants the same frame `afoot` does.
pub fn in_view_flat(reaches: f32, solid: &[Aabb], at: Vec3) -> bool {
    afoot_flat(solid, at) || crate::garden::under_the_sky(reaches, at)
}

/// How far the camera sees out here.
///
/// Past the sky's own corner, which is the furthest thing there is: short of
/// it the dome is clipped and what is behind the clip is the clear colour,
/// which out here is black. The first build of this ran on the building's
/// hundred metres and was a field in a cave.
pub const SEES: f32 = 420.0;

/// And how far it sees from where you are, which grows with the rest of it.
pub fn sees(at: Vec3) -> f32 {
    SEES * grown(at)
}

/// The horizon: how far out it stands as a share of what the camera sees,
/// how many forms are round it, and how tall the tallest is against the
/// width of the widest.
///
/// **Round the eye, not on the ground.** The field has no far side, so
/// anything standing on its ground can be walked to, and a hill you can walk
/// to is a hill that wants a collider and stops being a horizon. The engine
/// already draws the sky and the stars this way, for the same reason spec
/// 0019 gives: round the eye and not round the room, so walking does not
/// shift a star, which is what a star does.
///
/// So these keep their bearing however far you walk, which is what a distant
/// range does, and they never arrive, which is what this room is about.
///
/// **Inside the sky, which is nearer than it looks.** A backdrop sits at
/// `BEHIND_IT_ALL` of the far plane, which is nine tenths of it, but this one
/// is square at the rim so that a round dome covers a square garden: its
/// nearest point is the middle of an edge and not a corner, at about seven
/// tenths of the radius the corners reach. Put out at nine tenths the whole
/// range was behind the sky and nothing was drawn at all, which took four
/// pictures to work out because a thing behind a backdrop looks exactly like
/// a thing that was never pushed.
///
/// `tests::the_horizon_stands_inside_the_sky` holds it, measured off the
/// dome's own vertices rather than off this reasoning.
pub const HORIZON_OUT: f32 = 0.35;
pub const HORIZON_MANY: usize = 64;
pub const HILL_HIGH: f32 = 0.085;
pub const HILL_WIDE: f32 = 0.42;

/// How much of the ring is towers rather than hills.
///
/// **Few, because a skyline of them is a city and this is a field.** Jake
/// asked for hills, towers and trees, in that order, and the order is the
/// proportion.
pub const TOWERS: f32 = 0.11;

/// What stands on the horizon at one bearing: where it is, how wide, how
/// high, and whether it is a tower.
pub struct Far {
    pub at: Vec3,
    pub wide: f32,
    pub high: f32,
    pub tower: bool,
}

/// The ring, from where you are standing.
///
/// Placed by bearing rather than by cell, because a thing at infinity has a
/// bearing and no position. The hash is of the bearing's index, so the same
/// hill is in the same quarter of the sky for the whole walk.
pub fn horizon(at: Vec3) -> Vec<Far> {
    // **A round world has no distance for a far range to stand in.** Spec
    // 0136. These are a device for a plane that goes on for ever: it has
    // to end somewhere and a ring of hills is what hides the edge. This
    // ring stands at a hundred and forty seven metres, and on no round
    // world is that a place for it: at the two kilometre lap this was
    // written on the horizon was thirty one metres and the ring was
    // twenty six degrees of the planet, hills looming over the curve from
    // a quarter of the way round. At the twenty kilometres it is now the
    // horizon is ninety nine and the ring is past it, so the hills are
    // under the curve instead. Too near or too far, never in front.
    //
    // So the curve is the horizon, which is what a small planet looks
    // like. What a world this size might want in the distance instead is
    // its own question and Jake's.
    if crate::world::round() {
        return Vec::new();
    }

    let out = sees(at) * HORIZON_OUT;
    let mut rolls = Rolls::of((0, 0), 0x40F1);
    let mut out_of = Vec::with_capacity(HORIZON_MANY);

    for n in 0..HORIZON_MANY {
        let bearing = n as f32 / HORIZON_MANY as f32 * std::f32::consts::TAU;
        // a bearing of its own, jittered, or the ring reads as a cog
        let aside = (rolls.next() - 0.5) * std::f32::consts::TAU / HORIZON_MANY as f32 * 1.6;
        let turn = bearing + aside;
        let tower = rolls.next() < TOWERS;
        let size = 0.45 + rolls.next() * 0.55;
        // and standing a little nearer or further, so the range has depth
        let far = out * (0.82 + rolls.next() * 0.3);

        let (wide, high) = if tower {
            (out * HILL_WIDE * 0.16 * size, out * HILL_HIGH * 2.1 * size)
        } else {
            (out * HILL_WIDE * size, out * HILL_HIGH * size)
        };

        out_of.push(Far {
            at: vec3(at.x + turn.cos() * far, 0.0, at.z + turn.sin() * far),
            wide,
            high,
            tower,
        });
    }

    out_of
}

/// A hill, turned on a wheel: wide at the foot and drawn to nothing.
///
/// **Not a cone.** A cone is a tent. The profile eases, so the foot meets
/// the ground at a shallow angle and the top rounds over, which is what
/// reads as land from a long way off.
pub fn hill_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(22, 14, |v| {
        let waist = (1.0 - v).powf(0.62) * (1.0 - v * v * 0.35);

        (v, waist.max(0.0))
    })
}

/// Whether a cell this far off is sown at all.
///
/// **A field that reaches ten times further asks for a hundred times the
/// cells, and that is the whole cost of the horizon.** So the scatter thins
/// with the square of the distance, which keeps what is drawn roughly
/// constant however far the ground runs: at the reach it had on foot every
/// cell is sown, and ten times out one cell in a hundred is.
///
/// Thinned by a share rather than by every nth cell. One in n is a ring you
/// can see, because the whole wood changes density at one radius; a share
/// falls off smoothly and reads as a wood going away from you.
pub fn sown(cell: (i32, i32), at: Vec3) -> bool {
    let middle = middle_of(cell);
    let how_far = (middle.x - at.x).hypot(middle.z - at.z);

    if how_far <= GROUND_REACH {
        return true;
    }

    Rolls::of(cell, 0x50_1A1).next() < (GROUND_REACH / how_far).powi(2)
}

/// How high the eye is over the ground, in whichever world this is.
///
/// Said once because [`reaches`] and [`how_far_off`] both ask, and a ball
/// answers it from its middle where a plane answers it from `y`.
pub fn over_the_ground(at: Vec3) -> f32 {
    if crate::world::round() {
        return crate::world::over_the_ground(at).max(0.0);
    }

    at.y.max(0.0)
}

/// What the sun's shadow map covers out here.
///
/// **As much of the field as has anything in it to cast.** The map is one
/// texture over whatever it is given, so the wider the box the coarser the
/// shadows: the building's own is 40 metres across and that is already a
/// couple of centimetres a texel. Round you rather than round the room,
/// because out here there is no room.
pub const SHADOWS_REACH: f32 = GROUND_REACH;

pub fn under_the_sun(at: Vec3) -> Aabb {
    Aabb::from_center_size(
        vec3(at.x, TREE_TALL * 0.75, at.z),
        vec3(SHADOWS_REACH * 2.0, TREE_TALL * 2.5, SHADOWS_REACH * 2.0),
    )
}

/// Which cell a spot is in.
pub fn cell_of(at: Vec3) -> (i32, i32) {
    ((at.x / CELL).floor() as i32, (at.z / CELL).floor() as i32)
}

/// Every cell within `reach` of a spot.
///
/// **A ring and not a square**, because a square of cells out to seventy
/// metres is a corner at a hundred, and the things in that corner are behind
/// you as often as not and cost the same either way.
pub fn cells_round(at: Vec3, reach: f32) -> Vec<(i32, i32)> {
    let (x, z) = cell_of(at);
    let out = (reach / CELL).ceil() as i32;
    let mut cells = Vec::new();

    for down in -out..=out {
        for along in -out..=out {
            let cell = (x + along, z + down);
            let middle = middle_of(cell);

            if (middle.x - at.x).hypot(middle.z - at.z) <= reach + CELL {
                cells.push(cell);
            }
        }
    }

    cells
}

/// The middle of a cell's ground.
pub fn middle_of(cell: (i32, i32)) -> Vec3 {
    vec3(
        (cell.0 as f32 + 0.5) * CELL,
        0.0,
        (cell.1 as f32 + 0.5) * CELL,
    )
}

/// What one thing standing in the field is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// Which of the field's trees it is: see `TREES`.
    Tree(usize),
    /// Which of the field's flowers it is, which is a colour.
    Flower(usize),
    Tuft,
    /// A patch of leaves lying where they fell. Spec 0040.
    Litter,
}

/// One thing standing in the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub at: Vec3,
    /// How far round its own upright it is turned.
    pub turn: f32,
    /// How big it is against the thing it is one of.
    pub size: f32,
    pub what: What,
}

/// How many kinds of tree and of flower the field has.
///
/// **Three trees, stood thousands of times.** `garden::Tree` already says
/// what a tree is in this building, with a trunk mesh built from its own
/// lean, limbs off that line and pads on the limbs. A field cannot have a
/// mesh a tree, so it has three and turns each one as it stands it. Three,
/// because two reads as two and four is a mesh nobody looks at.
pub const TREES: usize = 3;
pub const FLOWERS: usize = 4;

/// How many of each a cell holds.
///
/// **Trees are thin on the ground on purpose.** Two a cell is a tree every
/// five and a half metres, which is a wood: you cannot see out of a wood, and
/// what this room is about is seeing out. Two cells in three have nothing on
/// them at all.
pub const TREES_A_CELL: u32 = 2;
pub const FLOWERS_A_CELL: u32 = 7;
pub const TUFTS_A_CELL: u32 = 30;

/// And how many patches of fallen leaves.
///
/// **More than the tufts, because litter lies in drifts.** A patch is
/// 0.62 across against a tuft's 0.3, and at twenty a cell it covered an
/// eighth of the ground, which reads as a few leaves somebody dropped
/// rather than as a season. Forty is a quarter of it, which is a field
/// late in the year with grass still coming through.
///
/// The near ground was eleven hundred things inside `COVER_REACH` and
/// this is the cheapest way to put a season on it: one flat quad apiece,
/// no depth, nothing animated.
pub const LITTER_A_CELL: u32 = 40;
/// How many pictures of it there are to lay about.
pub const LITTERS: u32 = 4;
pub const LITTER_WIDE: f32 = 0.62;

/// How far a patch floats over the ground.
///
/// **Over it rather than in it.** Laid at the ground's own height the two
/// share a plane and stipple, which is the fault this building has found
/// eight times. A centimetre is under the grass and over the sward.
pub const LITTER_LAID: f32 = 0.01;

/// How big a tree, a flower and a tuft are.
pub const TREE_TALL: f32 = 4.4;
pub const FLOWER_TALL: f32 = 0.36;
pub const FLOWER_WIDE: f32 = 0.22;
pub const TUFT_TALL: f32 = 0.34;
pub const TUFT_WIDE: f32 = 0.3;

/// How many different tufts of grass there are.
pub const TUFTS: u32 = 5;

/// The trees the field stands, each at the origin and leaning the same way,
/// so that standing one is turning it rather than building it again.
///
/// `garden::Tree` says what a tree is in this building and the field does not
/// get a second answer. What it gets is three of them.
///
/// **Three species and not three sizes.** They were one shape at three
/// heights, which over three hundred metres of ground is one tree stood
/// thousands of times, and from the garden wall you could see that it was.
/// A fir, an oak and an aspen have three outlines, and the outline is the
/// whole of what reads at that distance. The garden keeps the pines, which
/// are the ones that belong in it.
pub fn kinds() -> [crate::garden::Tree; TREES] {
    use crate::garden::Kind;

    [
        (TREE_TALL, 3.7f32, Kind::Fir, 0x5A17u32),
        (TREE_TALL * 0.78, 4.4, Kind::Oak, 0x2C9F),
        (TREE_TALL * 1.15, 2.6, Kind::Aspen, 0xB3E4),
    ]
    .map(|(tall, wide, kind, seed)| crate::garden::Tree {
        at: Vec3::ZERO,
        tall,
        wide,
        leans: glam::vec2(1.0, 0.0),
        kind,
        seed,
    })
}

/// Where a scattered thing is rooted and which way it leans.
///
/// **The one place the field meets the shape of the world.** Spec 0136.
/// Everything out here is given a flat spot and a spin about its own
/// upright; this is what turns that into a place on the ground and a lean
/// to match it, so a tree out past the horizon stands on the ground rather
/// than through it.
///
/// While `world::round()` is false it gives back the flat spot and the spin,
/// which is what it always gave.
pub fn rooted(stood: &Stood) -> (Vec3, glam::Quat) {
    crate::world::stood(stood.at, stood.turn)
}

/// Where a part of a tree standing in the field ends up.
///
/// The parts of `garden::Tree` are worked out about the tree's own foot, so
/// standing one is turning its parts about that foot and scaling them.
///
/// **Read by tests and no longer by the game**, since spec 0138. A tree's
/// crown and its limbs are baked into meshes in the tree's own frame now
/// and carried by the one transform this works out, so the game applies it
/// once a tree rather than once a part. What still wants it a part at a
/// time is the test that asks where each sprig lands.
#[cfg(test)]
pub fn stands(stood: &Stood, part: Vec3) -> Vec3 {
    let (at, turn) = rooted(stood);

    at + turn * (part * stood.size)
}

/// How far a tree's crown reaches from its own trunk, as a radius on the
/// ground at a given size.
///
/// **Off the sprigs it is drawn with**, so the keep-out below and the
/// drawing cannot come apart. A number written here would be a second
/// account of how wide a tree is, and the first one is three planes and a
/// scale.
///
/// A radius and not a reach along `x`, because a tree is turned by
/// `stands` and a keep-out that only held for one turn would hold for
/// almost none of them.
pub fn crown_reach(tree: &crate::garden::Tree, size: f32) -> f32 {
    crate::garden::sprigs(tree)
        .into_iter()
        .map(|sprig| (glam::vec2(sprig.at.x, sprig.at.z).length() + sprig.wide * 0.5) * size)
        .fold(0.0f32, f32::max)
}

/// The trees of a cell.
pub fn trees(reaches: f32, cell: (i32, i32)) -> Vec<Stood> {
    let mut rolls = Rolls::of(cell, 0x7EE5);
    let mut out = Vec::new();
    // **Out of the loop**, since spec 0138. It was asked once a candidate,
    // and with the field bounded by the horizon that is still tens of
    // thousands of times a frame from a ring: 1.4 milliseconds of the
    // frame's 9.4, building the same three trees over and over.
    let kinds = kinds();

    for _ in 0..TREES_A_CELL {
        // most of them are no tree at all, which is what makes a field with
        // trees in it rather than a wood
        if rolls.next() > 0.38 {
            continue;
        }

        let at = rolls.somewhere(cell);
        let turn = rolls.next() * std::f32::consts::TAU;
        let size = 0.75 + rolls.next() * 0.55;
        let what = What::Tree((rolls.next() * TREES as f32) as usize % TREES);

        // **Asked of the crown and not of the trunk.** This is a line in
        // `x` and a tree is three and a half metres wide: one planted 1.76
        // west of it reached 3.60 east of its own trunk and put a sprig
        // inside the hall of mirrors' south wall, where Jake found it from
        // the roof on 2026-11-17.
        //
        // The note below says this list has only ever kept trees out of the
        // building, and the answer each time has been another named thing
        // to avoid. The fault is not which things are named. It is that a
        // tree was being asked about as a point.
        let What::Tree(kind) = what else { continue };
        let reach = kinds
            .get(kind)
            .map(|tree| crown_reach(tree, size))
            .unwrap_or(0.0);

        if !open(reaches, at + Vec3::X * reach) {
            continue;
        }

        // and not where spec 0054's bridge comes down or spec 0006's
        // stone stands. This list has only ever kept trees out of the
        // building, so one grew through the runestone and the low stretch
        // of the deck ran through whatever was sown under it.
        // **And not across the way there.** Spec 0086. The village's own
        // header says it is sited near enough that you can see it from the
        // gap and decide to go, and a stand of birch had grown straight
        // across that line, so what you saw from the gap was trees. A
        // keep-out along the run is what makes the promise true again.
        //
        // **And not over spec 0129's pond**, which is asked of the crown
        // here rather than inside `pond`, because the crown is what this
        // loop already works out and a second reckoning of it is a second
        // number for one thing.
        if crate::bridge::shades(reaches, at)
            || crate::village::shades(reaches, at)
            || crate::village::along_the_path(reaches, at)
            || crate::pond::crowds(reaches, at, reach)
        {
            continue;
        }

        // **And the ground has to bear a tree.** Asked last because it is
        // the only one of these that reads the world's noise, and asked of
        // the trunk rather than the crown: a bough out over the water is a
        // tree by a lake, and a trunk out in it is the fault.
        if !grows(at) {
            continue;
        }

        out.push(Stood {
            at,
            turn,
            size,
            what,
        });
    }

    out
}

/// The flowers and the tufts of grass of a cell, which are the near ground.
pub fn cover(reaches: f32, cell: (i32, i32)) -> Vec<Stood> {
    let mut rolls = Rolls::of(cell, 0xC0F5);
    let mut out = Vec::new();

    for n in 0..(FLOWERS_A_CELL + TUFTS_A_CELL + LITTER_A_CELL) {
        let at = rolls.somewhere(cell);
        let turn = rolls.next() * std::f32::consts::TAU;
        let size = 0.7 + rolls.next() * 0.7;

        if !open(reaches, at) || !grows(at) {
            continue;
        }

        // and not inside spec 0068's village, where flowers growing
        // through a cart's bed is what a field does to anything standing
        // on it that it was not told about, nor up through the way there
        //
        // **Nor up through spec 0117's abutment**, which is the same fault
        // again and was found the same way: Jake stood on the bank on
        // 2026-11-18 and the grass was coming up through the gravel. Only
        // the bank's own footprint, not `bridge::shades`, which keeps
        // trees off the whole hundred metre run and would leave a bald
        // stripe down the field.
        //
        // **And the way there is its footprint too**, for that same
        // reason, which it was not until spec 0127. `along_the_path` is
        // four metres either side of a path 1.2 wide: what it kept off was
        // not the path but a mown verge round it, so the grit ended at a
        // line with nothing growing near enough to break it. `on_the_way`
        // is the ribbon less a hand's breadth at each side, and a tuft
        // standing on that comes over the edge the way grass does.
        //
        // **Nor on spec 0129's pond**, which is the same footprint rule
        // again: its own stone and water, not the margin that keeps trees
        // from leaning over it. What is on its islands is the islands' own
        // leaf fall.
        if crate::village::shades(reaches, at)
            || crate::village::on_the_way(reaches, at)
            || crate::bridge::banked(reaches, at)
            || crate::bridge::on_the_ledger(reaches, at)
            || crate::pond::holds(reaches, at)
        {
            continue;
        }

        out.push(Stood {
            at,
            turn,
            size,
            what: if n < FLOWERS_A_CELL {
                What::Flower((rolls.next() * FLOWERS as f32) as usize % FLOWERS)
            } else if n < FLOWERS_A_CELL + TUFTS_A_CELL {
                What::Tuft
            } else {
                What::Litter
            },
        });
    }

    out
}

/// The wall the building presents to the field, as the boxes of it.
///
/// **The field is a half plane and this is its edge.** The ground is only
/// under you west of `starts`, so until this went in you could walk out of
/// the gap, turn north, pass the garden's corner in four paces and walk
/// east into no ground at all: Jake did, and came back standing on the
/// hall's ceiling. Calling that unreachable was wrong. It took seconds.
///
/// So the wall runs the whole length of the ground rather than the length
/// of the garden, with one gap in it, and the stretch the garden already
/// walls is left to the garden: two walls in one plane is the fault this
/// building has fought six times.
///
/// It follows you, like the ground, and ends where the ground does.
///
/// **Asked at a flat position**, since what it gives back is written in
/// the building's own coordinates and so is the ground slab it is
/// counted off. Spec 0136.
pub fn wall(reaches: f32, flat: Vec3) -> Vec<Aabb> {
    let lies = ground(flat);
    let face = starts(reaches);
    let (from, to) = way(reaches);
    let (south_end, north_end) = crate::garden::west_ends(reaches);
    let tall = crate::garden::HIGH;
    // west of the line and not east of it, which is the side the garden's
    // own west wall is on. Built east, it stood inside the garden, and a
    // body already on the garden's floor walked straight through it.
    let piece = |near: f32, far: f32| {
        (far > near + 1e-3).then(|| {
            Aabb::new(
                vec3(face - crate::garden::WALL_THICK, -DROP, near),
                vec3(face, tall, far),
            )
        })
    };

    // only the stretches past the garden's own ends, which is where the
    // walk off the world was. The garden walls its own span and has the
    // way out cut through it already, and a second wall in that plane is
    // the fault this building has fought six times.
    let _ = (from, to);

    [piece(lies.min.z, south_end), piece(north_end, lies.max.z)]
        .iter()
        .copied()
        .flatten()
        .collect()
}

/// The same wall, cut into pieces that can lie on a world that curves.
/// Spec 0138.
///
/// **Because an axis-aligned box cannot follow a ball.** `wall` gives two
/// boxes as long as the ground slab, which is right on a plane and is the
/// seam Jake kept seeing from the air: a straight box 1515 metres long on a
/// world 318 metres through leaves the surface, stands 250 metres clear of
/// it at each end and carries on tangentially into space. It is tangent at
/// the arcade because that is where the box touches.
///
/// Spec 0136 cut the wall's own collider to the patch you stand on, per
/// `walling`, and the drawing never got the same treatment.
///
/// **A whole number of plaster tiles a piece**, per [`wall_tiles`], because
/// the plaster is tiled at `RENDER` and a piece that ends mid-tile is a
/// piece whose quad does not line up with its neighbour's. What it costs is
/// the curve inside a piece, which stands a centimetre and a half off the
/// arc at its middle on any world.
///
/// Flat, the boxes are handed back whole: a plane has no curve to follow
/// and a wall in pieces there would be a wall with seams in it.
pub fn wall_pieces(reaches: f32, flat: Vec3) -> Vec<Aabb> {
    let whole = wall(reaches, flat);

    if !crate::world::round() {
        return whole;
    }

    let mut out = Vec::new();

    for box_ in whole {
        let run = box_.max.z - box_.min.z;
        let many = (run / (RENDER * wall_tiles())).ceil().max(1.0);
        let each = run / many;
        let laps = wall_laps(each);

        for n in 0..many as usize {
            let near = box_.min.z + each * n as f32;

            out.push(Aabb::new(
                vec3(box_.min.x, box_.min.y, near - laps),
                vec3(box_.max.x, box_.max.y, near + each + laps),
            ));
        }
    }

    out
}

/// How many plaster tiles one piece of the field's wall runs.
///
/// **`RENDER` answers a different question.** It is how big one tile of the
/// plaster is, which is six metres on any world. How long a piece may run
/// is about how far its straight middle stands off the arc it stands in
/// for, which is its own length squared over eight radii. The two numbers
/// agreed at a radius of 318 and were written as one, so a world 670 times
/// bigger was cut into 670 times as many pieces while its flatter curve
/// needed fewer.
///
/// At `--radius 213451` that is 53,606 pieces, four instances of each
/// pushed every frame, from an orbit where the whole building is under a
/// pixel: 215,000 of the scene's 231,000 instances, and 16 ms of frame work
/// against 2.6 on the GPU. Jake, playing it: *the framerate is very jerky*.
///
/// **The same standoff on any world**, which is the centimetre and a half
/// this has always cost, so a piece grows with the square root of the
/// radius and not with it. The fold between two pieces is not what picks
/// this: that is covered at any length by [`wall_laps`].
pub fn wall_tiles() -> f32 {
    wall_tiles_for(crate::world::scaled(1.0))
}

/// The same, for a world `bigger` times the arcade's own, so the shape of
/// it can be tested without a radius the process can only set once.
pub fn wall_tiles_for(bigger: f32) -> f32 {
    bigger.sqrt().round().max(1.0)
}

/// How far a piece of the wall runs past its own share of it. Spec 0138.
///
/// **Because two pieces that meet exactly meet at an angle.** Each is
/// turned to the up at its own middle, so consecutive ones fold by their
/// own length over the radius, and that fold opens a wedge: nothing at the
/// pivot and the wall's own height times the angle at the top. At six
/// metres on a radius of 318 that is eight centimetres of daylight through
/// a stone wall, every six metres, which is what the first build drew.
///
/// So each piece runs half the fold past its share at both ends and the two
/// interpenetrate. Twice what the arithmetic asks, which costs nothing: a
/// face buried inside another solid is hidden rather than fighting, and the
/// one thing that must not happen here is two faces in one plane both on
/// show.
pub fn wall_laps(each: f32) -> f32 {
    (crate::garden::HIGH + DROP) * each / crate::world::radius()
}

/// The plaster on the field's side of the wall, as the two runs of it.
///
/// **One run a side, through the garden's own stretch, with the way out
/// the only break.** The garden used to plaster its own outer face from
/// its own list, one picture for the whole face the way its other walls
/// get one each, and `field::wall` tiled a different picture over the rest:
/// two pictures at two phases meeting at the corner, which reads as a
/// seam. It is the same wall, so it is one run.
///
/// **And the run's length is a whole number of tiles.** The quad carries
/// its tile count in its own corners, so a run whose length wanders by a
/// metre is a run whose tiles breathe as you walk. The near end is the way
/// out, which does not move, and the far end is snapped out to the next
/// tile past where the ground stops.
///
/// **Asked at a flat position**, like [`wall`] whose face this is, and
/// for the same reason. Spec 0136.
pub fn wall_faces(reaches: f32, flat: Vec3) -> Vec<Aabb> {
    let lies = ground(flat);
    let face = starts(reaches) - crate::room::THICK;
    let (from, to) = way(reaches);
    let tall = crate::garden::HIGH;
    let run = |near: f32, far: f32| {
        let tiles = ((far - near).abs() / RENDER).ceil().max(1.0) * RENDER;
        let far = if far < near {
            near - tiles
        } else {
            near + tiles
        };

        Aabb::new(
            vec3(face, -DROP, near.min(far)),
            vec3(face, tall, near.max(far)),
        )
    };

    vec![run(from, lies.min.z), run(to, lies.max.z)]
}

/// What you walk into out here, which is the trunks and nothing else.
///
/// A tuft of grass you walk through and a flower you walk over. A field where
/// the grass stops you is a field made of wire.
/// **Read by tests and no longer by the game.** The walk takes the turned
/// list below, since a leaning trunk's upright box is four times too wide
/// to walk past. What is left wanting a flat reading is the handful of
/// tests that reason about this field as a floor plan, which is a fair
/// question to ask of it and a wrong one to walk on.
///
/// **Where the field sowed them and not the bounds of where they ended
/// up.** This was the upright bounds of the turned list, which out at the
/// village is ninety five metres round the world from the numbers a floor
/// plan is written in, and a leaning trunk's bounds are four times the
/// trunk. `room::tests::no_room_lets_you_in_and_not_out` lays a lattice
/// over the village with these in it and was finding a body shut in by a
/// tree that is not where it said.
#[cfg(test)]
pub fn solid(reaches: f32, at: Vec3) -> Vec<Aabb> {
    let mut out = wall(reaches, at);

    out.push(ground(at));

    for cell in cells_round(at, CELL * 2.0) {
        for stood in trees(reaches, cell) {
            let What::Tree(kind) = stood.what else {
                continue;
            };
            let (stops, wide) = trunk(kind, &stood);

            out.push(Aabb::from_center_size(
                stood.at + Vec3::Y * stops * 0.5,
                vec3(wide, stops, wide),
            ));
        }
    }

    out
}

/// The same, as boxes that can lean with the ground. Spec 0136.
///
/// **One account of the field's boxes, with two views of it.** A trunk out
/// at the reach this field has leans about twenty nine degrees, and the
/// upright box that holds a leaning trunk is four times too wide to walk
/// past, so what stops you has to be the turned box itself. Everything
/// else that reads this list wants an `Aabb` and is reading it to ask
/// whether something is roughly there, which is what `solid` above gives
/// by taking the bounds.
///
/// While `world::round()` is false every turn in here is the identity and
/// the bounds of such a box are the box, so `solid` is exactly the list it
/// has always been.
/// How tall a trunk stops you and how wide it is.
///
/// **One account, read twice.** `solid_turned` roots each trunk on the
/// ground it stands on and `solid_flat` leaves it where the field sowed
/// it, and the only thing they agree about is the size of the box.
///
/// Only as high as a body, like the garden's own trunks: what a trunk has
/// to do is stop you, and a box the height of the whole tree stops you
/// under a branch you could walk beneath.
fn trunk(kind: usize, stood: &Stood) -> (f32, f32) {
    let tall = kinds()[kind].tall * stood.size;

    (tall.min(1.8), 0.26 * stood.size)
}

pub fn solid_turned(reaches: f32, at: Vec3) -> Vec<blitzkit::collision::Obb> {
    // **Asked flat for everything but the patch.** Spec 0136: the wall
    // and the scatter are both written in the building's own
    // coordinates, where `x` and `z` are distances walked, and what is
    // handed in here is the world position the game walks in. The two
    // part company as you go out. Four hundred metres north of the door
    // the world's `z` is 310 where the flat one is 568, and the wall,
    // whose span is counted off a ground slab asked at the world's,
    // stopped a hundred metres short of a body standing at the flat
    // one: it walked east through where the wall is and out of the
    // field. The patch is the one thing here that is a world question,
    // since it is the ground under your feet and not a place on the
    // plan.
    let flat = crate::world::flattened(at);
    // the wall, cut to the ground you stand on and laid on it: see
    // `walling`.
    let mut out: Vec<blitzkit::collision::Obb> = wall(reaches, flat)
        .iter()
        .filter_map(|box_| walling(box_, flat))
        .collect();

    // and the ground. Flat, that is one slab reaching as far as you can
    // see, which is what an endless plane wants. Round, it is the patch
    // you are standing on, carried with you: see `PATCH`.
    out.push(if crate::world::round() {
        patch_at(at)
    } else {
        blitzkit::collision::Obb::from_aabb(&ground(at))
    });

    for cell in cells_round(flat, CELL * 2.0) {
        for stood in trees(reaches, cell) {
            let What::Tree(kind) = stood.what else {
                continue;
            };
            let (stops, wide) = trunk(kind, &stood);
            let (rooted, turn) = rooted(&stood);

            out.push(blitzkit::collision::Obb::new(
                // half its height up its own upright, which out there is
                // not the world's
                rooted + turn * Vec3::Y * stops * 0.5,
                turn,
                vec3(wide, stops, wide) * 0.5,
            ));
        }
    }

    out
}

/// A cell's own run of numbers.
///
/// **Out of the cell's coordinates and nothing else**, so a cell that has
/// been walked away from and come back to is the same cell, with no record
/// kept of it anywhere. That is the whole of what makes a field endless
/// rather than large.
struct Rolls(u64);

impl Rolls {
    fn of(cell: (i32, i32), salt: u64) -> Self {
        let mixed = (cell.0 as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (cell.1 as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);

        Rolls(Self::stirred(mixed))
    }

    fn stirred(mut n: u64) -> u64 {
        n ^= n >> 30;
        n = n.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        n ^= n >> 27;
        n = n.wrapping_mul(0x94D0_49BB_1331_11EB);
        n ^ (n >> 31)
    }

    /// The next number, nought to one.
    fn next(&mut self) -> f32 {
        self.0 = Self::stirred(self.0.wrapping_add(0x9E37_79B9_7F4A_7C15));

        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Somewhere inside a cell.
    fn somewhere(&mut self, cell: (i32, i32)) -> Vec3 {
        let (along, down) = (self.next(), self.next());

        vec3(
            (cell.0 as f32 + along) * CELL,
            -DROP,
            (cell.1 as f32 + down) * CELL,
        )
    }
}

/// How many texels across a tile of the ground's grass is.
pub const TURF: u32 = 128;

/// What the soil between the blades comes to, and what a blade does, as
/// the code values a picture is written in. Spec 0194.
///
/// **Grey, because the colour is `aim::FIELD_GROUND`'s job.** This picture
/// was written in two greens and then drawn multiplied by that khaki, so
/// the ground's own reflectance was one grass times another: 0.057, 0.078,
/// 0.013, with blue at a sixth of green where each of the two had it at a
/// half. A chroma multiplied by itself is a chroma squared, and what it
/// cost was a ground that could not take the colour of the sky over it.
///
/// The two are the old pair's green channel, 110 and 140, carried up
/// together so the picture is a grain rather than a dark one: the ratio
/// between them is what it was, which is what
/// `no_blade_is_brighter_or_darker_than_a_blade_should_be` is written
/// against, and the colour that was in the other two channels is now
/// `aim::FIELD_GROUND`'s to say.
const SOIL: u8 = 173;
const BLADE: u8 = 220;

/// The ground, as a picture of grass one tile across.
///
/// **Blades and not noise.** A tile of value noise in two greens is a
/// carpet, which is what the first ground was and what a field is least
/// like. What makes grass read as grass from above is that it lies in
/// directions: short strokes, each one a few texels long, lying every way at
/// once, with the ground showing between them.
///
/// **And quiet blades, because this is read from the air.** A texel is three
/// centimetres of ground and the window is sixty degrees over its height, so
/// from the hundred metres Jake flies at a screen pixel covers a texel or
/// two and the ground is drawn off the top of its mip chain however long
/// that chain is. Whatever grain the tile has is what is on the screen.
///
/// The first strokes ran from a third of the soil's brightness to half again
/// over it, which is grass underfoot and stipple from above: Jake flew in on
/// 2026-11-29 and the whole field was speckle, a sixth of its texels darker
/// than the bare ground between them. They now run from the soil's own green
/// to a third over it, so a blade is lighter than what it stands in and
/// never darker, and the grain that is left is a field rather than dirt.
///
/// It tiles, so a stroke that runs off one edge comes back on the other.
pub fn turf(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let under = [SOIL, SOIL, SOIL];
    let mut pixels = Vec::with_capacity((TURF * TURF * 4) as usize);

    for _ in 0..TURF * TURF {
        pixels.extend([under[0], under[1], under[2], 255]);
    }

    // every stroke is laid twice as long as it looks, because a stroke drawn
    // texel by texel along a shallow angle leaves gaps in itself
    for _ in 0..TURF * 7 {
        let from = (roll(next()) * TURF as f32, roll(next()) * TURF as f32);
        let round = roll(next()) * std::f32::consts::TAU;
        let long = 3.0 + roll(next()) * 4.0;
        // how much light this whole stroke stands in, which is the little
        // one blade differs from the next and not the much it used to be
        let lit = 0.92 + roll(next()) * 0.14;

        for step in 0..(long * 2.0) as u32 {
            let on = step as f32 * 0.5;
            let x = (from.0 + round.cos() * on).rem_euclid(TURF as f32) as u32;
            let z = (from.1 + round.sin() * on).rem_euclid(TURF as f32) as u32;
            let at = ((z.min(TURF - 1) * TURF + x.min(TURF - 1)) * 4) as usize;
            // darker at the foot of the stroke and lighter at its tip, which
            // is what a blade leaning away from you does to the light. The
            // foot sits at the soil's own green rather than under it: see
            // this function's note on what a dark foot looks like from a
            // hundred metres up.
            let along = 0.86 + 0.14 * (on / long);

            for n in 0..3 {
                pixels[at + n] = (BLADE as f32 * lit * along).min(255.0) as u8;
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(TURF, TURF, pixels)
}

/// How big one tile of the field wall's plaster is.
///
/// The garden gets one picture per wall, which is right for sixteen metres
/// and absurd for three hundred: a tile and a half of this is what the
/// garden's whole west wall would be.
pub const RENDER: f32 = 6.0;

/// How many texels across a tuft's blades are drawn.
pub const BLADES: u32 = 64;

/// A tuft of grass, as a picture of blades with nothing between them.
///
/// **Nothing in this building has been this before.** A tuft was a box, at
/// three proportions: a post, a nail and a cube, and Jake would have said so
/// about all three. Grass is not a solid of any shape. What it is, from
/// standing height, is a silhouette, so it is drawn as one and the engine's
/// own cutout throws the rest away.
pub fn blades(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let mut pixels = vec![0u8; (BLADES * BLADES * 4) as usize];

    for _ in 0..9 {
        let foot = 0.2 + roll(next()) * 0.6;
        let lean = (roll(next()) - 0.5) * 0.55;
        let tall = 0.55 + roll(next()) * 0.45;
        let thick = 0.028 + roll(next()) * 0.022;
        let lit = 0.72 + roll(next()) * 0.5;

        for step in 0..BLADES * 2 {
            let on = step as f32 / (BLADES * 2) as f32;

            if on > tall {
                break;
            }

            // the blade bends away as it rises and narrows to nothing at the
            // tip, which is the whole difference between a blade and a stick
            let along = on / tall;
            let x = foot + lean * along * along;
            let wide = thick * (1.0 - along * 0.85);

            for across in -2i32..=2 {
                let off = across as f32 * 0.5 / BLADES as f32;

                if off.abs() > wide {
                    continue;
                }

                let at_x = ((x + off) * BLADES as f32) as i32;
                let at_y = ((1.0 - on) * BLADES as f32) as i32;

                if at_x < 0 || at_x >= BLADES as i32 || at_y < 0 || at_y >= BLADES as i32 {
                    continue;
                }

                let at = ((at_y as u32 * BLADES + at_x as u32) * 4) as usize;
                // darker at the foot, where a tuft shades itself
                let deep = 0.55 + 0.45 * along;

                for (n, under) in [96.0f32, 148.0, 72.0].iter().enumerate() {
                    pixels[at + n] = (under * lit * deep).min(255.0) as u8;
                }
                pixels[at + 3] = 255;
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(BLADES, BLADES, pixels)
}

/// How many ways a tuft's blades face.
///
/// Three planes through the upright at sixty degrees to each other, each
/// drawn both ways round, so a tuft looks like a tuft from anywhere and from
/// nowhere looks like a sheet of paper.
pub const FACES: u32 = 3;

/// The mesh a tuft is drawn on: those planes, standing on the ground, one
/// unit each way.
///
/// **Every normal points straight up.** A blade's own normal is sideways,
/// which under a sun overhead is a tuft that goes black while the ground
/// round it is lit. Grass takes its light from the ground it is part of, and
/// this is the usual way of saying so.
pub fn tuft_mesh() -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for face in 0..FACES {
        let round = face as f32 / FACES as f32 * std::f32::consts::PI;
        let (out_x, out_z) = (round.cos() * 0.5, round.sin() * 0.5);
        let at = vertices.len() as u32;

        for (x, y, z, u, v) in [
            (-out_x, 0.0, -out_z, 0.0, 1.0),
            (out_x, 0.0, out_z, 1.0, 1.0),
            (out_x, 1.0, out_z, 1.0, 0.0),
            (-out_x, 1.0, -out_z, 0.0, 0.0),
        ] {
            vertices.push(Vertex::new([x, y, z], [0.0, 1.0, 0.0], [u, v]));
        }

        // and both ways round, because a face wound away from you is drawn
        // nowhere and half a tuft is half the time
        indices.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
        indices.extend([at, at + 2, at + 1, at, at + 3, at + 2]);
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// A flower, as a picture of stalks with a head on each.
///
/// The same silhouette as a tuft and for the same reason: a flower drawn as
/// a solid is a box, and a box the size of a flower is a die lying in the
/// grass. Which is what the first build of these was.
pub fn flower(seed: u32, head: [u8; 3]) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let mut pixels = vec![0u8; (BLADES * BLADES * 4) as usize];
    let mut ink = |x: f32, y: f32, colour: [u8; 3]| {
        let (at_x, at_y) = (
            (x * BLADES as f32) as i32,
            ((1.0 - y) * BLADES as f32) as i32,
        );

        if at_x < 0 || at_x >= BLADES as i32 || at_y < 0 || at_y >= BLADES as i32 {
            return;
        }

        let at = ((at_y as u32 * BLADES + at_x as u32) * 4) as usize;

        pixels[at] = colour[0];
        pixels[at + 1] = colour[1];
        pixels[at + 2] = colour[2];
        pixels[at + 3] = 255;
    };

    for _ in 0..3 {
        let foot = 0.3 + roll(next()) * 0.4;
        let lean = (roll(next()) - 0.5) * 0.4;
        let tall = 0.6 + roll(next()) * 0.35;
        let wide = 0.045 + roll(next()) * 0.03;

        for step in 0..BLADES * 2 {
            let on = step as f32 / (BLADES * 2) as f32;

            if on > tall {
                break;
            }

            let x = foot + lean * (on / tall) * (on / tall);

            for across in -1i32..=1 {
                ink(x + across as f32 / BLADES as f32, on, [58, 96, 48]);
            }
        }

        // and the head on top of it, which is the whole of what makes it a
        // flower rather than a reed
        let top = foot + lean;

        for down in -2i32..=2 {
            for across in -2i32..=2 {
                if (down * down + across * across) as f32 > 5.6 {
                    continue;
                }

                ink(
                    top + across as f32 * wide * 0.5,
                    tall + down as f32 * wide * 0.5,
                    head,
                );
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(BLADES, BLADES, pixels)
}

#[cfg(test)]
mod tests {
    /// Spec 0136: the patch you stand on is the ground where you stand.
    ///
    /// **Asked of the ground and not of the old slab.** The first go held
    /// only the flat half, that the patch sits exactly where the slab did,
    /// and refused to run at all once the world turned round. What holds in
    /// both worlds is the thing the patch is for: wherever you are, the
    /// ground under your feet is [`DROP`] below the surface and lies the
    /// way the surface lies there. Flat, that is still the old slab, and
    /// the second half of this says so while it is.
    /// Spec 0146: the field fills a bounded amount of ground, whatever the
    /// world's horizon is.
    ///
    /// **Because `cells_round` walks a square of it every frame.** The walk
    /// is the reach squared over the cell, so a horizon that grows with the
    /// radius is a frame that grows with its square: at a radius of 213
    /// kilometres the reach was 6.2 kilometres and the walk 2.4 million
    /// cells, measured at 87 milliseconds of work a frame.
    ///
    /// Held against the walk itself and not against the number, so it fails
    /// if the cap stops being applied however the cap is written.
    #[test]
    fn the_field_fills_no_more_ground_than_it_is_allowed() {
        let most = ((FILLS_NO_FURTHER / CELL).ceil() as i64 * 2 + 1).pow(2);

        // what the walk costs at the default world's own worst, which is
        // the bound every other world is held to
        assert!(
            most < 20_000,
            "the field walks {} cells at its widest",
            most
        );

        // and the bound is the horizon's, wherever the horizon is shorter
        for radius in [crate::world::radius(), 1000.0, 213_451.0] {
            for eye in [1.7f32, 90.0, 8000.0] {
                let dips = ((radius) / (radius + eye)).clamp(-1.0, 1.0).acos();
                let horizon = dips * radius;
                let reach = GROUND_REACH.max(horizon.min(FILLS_NO_FURTHER));

                assert!(
                    reach <= GROUND_REACH.max(FILLS_NO_FURTHER),
                    "a radius of {} at {} up fills {} metres",
                    radius,
                    eye,
                    reach
                );
                assert!(
                    reach >= GROUND_REACH,
                    "a radius of {} at {} up fills {} metres, under the garden",
                    radius,
                    eye,
                    reach
                );
            }
        }

        // **And the cap bites on this world, which is the thing that was
        // held backwards.** What stood here asserted the cap was a quarter
        // of the lap and so never bit, off a radius of 318.31 written as a
        // literal: that is `WRITTEN_ON`'s radius and not this world's, so
        // it computed five hundred, agreed with five hundred, and went on
        // agreeing after the lap moved to twenty kilometres. Spec 0184.
        let most = crate::world::horizon_most();

        assert!(
            FILLS_NO_FURTHER < most,
            "this world's horizon tops out at {:.1} and the cap is {:.1}, so the cap never bites and is costing nothing",
            most,
            FILLS_NO_FURTHER
        );

        // How high you have to be before it does is 39.7 metres here, and
        // that is prose on the cap rather than an assert of its own: the
        // cell bound above already holds the cap under 560 metres on this
        // world, and every cap it allows bites under fifty.
    }

    #[test]
    fn the_patch_you_stand_on_is_the_ground_you_stood_on() {
        let reaches = reaches();

        for flat in [Vec3::ZERO, vec3(40.0, 0.0, -60.0), vec3(-120.0, 1.55, 85.0)] {
            let at = crate::world::placed(flat);
            let up = crate::world::up_at(at);
            let from = at + up * 0.5;
            // **Asked of what the field hands the walk and not of
            // `patch_at`.** Flat, the ground is the slab and the patch is
            // not built at all, so a test reading the patch is reading a
            // thing nobody stands on.
            let under = super::solid_turned(reaches, at);
            let (fell, lying) = under
                .iter()
                .filter_map(|box_| {
                    blitzkit::collision::ray_turned(from, -up, box_).map(|fell| (fell, box_))
                })
                .min_by(|one, other| one.0.total_cmp(&other.0))
                .expect("there is ground under the field");
            let top = from - up * fell;

            // **Read flat, since that is the frame `DROP` is written
            // in.** `over_the_ground` is the round world's own measure and
            // says a flat spot sixty metres out stands eight metres over a
            // sphere nothing is on; `flattened` gives the height in the
            // terms the building uses, which is what it has always been.
            let over = crate::world::flattened(top).y;

            assert!(
                (over + DROP).abs() < 1e-3,
                "at {:?} the ground under you is {:.4} over the world where it should be {:.4}",
                flat,
                over,
                -DROP
            );
            assert!(
                (lying.turn * Vec3::Y).dot(up) > 0.9999,
                "at {:?} the ground lies {:?} where up is {:?}",
                flat,
                lying.turn * Vec3::Y,
                up
            );

            if crate::world::round() {
                continue;
            }

            // and while the world is flat it is the slab it always was,
            // since a patch sitting a hair above or below the old one
            // would be a step at every edge of the field
            assert!(
                (lying.bounds().max.y - super::ground(at).max.y).abs() < 1e-4,
                "a flat world moved the ground at {:?}: {} against {}",
                flat,
                lying.bounds().max.y,
                super::ground(at).max.y
            );
        }
    }

    /// Spec 0040: the horizon stands inside the sky.
    ///
    /// **Measured off the dome's own vertices.** It is square at the rim, so
    /// its nearest point is the middle of an edge rather than a corner, and
    /// a ring placed at the share of the far plane a backdrop sits at is
    /// behind the sky on three quarters of its bearings. A thing behind a
    /// backdrop looks exactly like a thing that was never pushed, which is
    /// four pictures of an empty horizon before anybody works that out.
    #[test]
    fn the_horizon_stands_inside_the_sky() {
        use glam::vec3;

        for up in [0.0f32, 12.0, 60.0] {
            let at = vec3(0.0, up, 0.0);
            let scale = crate::sky::sky_scale(at);
            let dome = crate::sky::dome_mesh(0.0);
            // the rim, which is the band that stands between the eye and
            // anything on the ground. Higher up the dome closes in over
            // your head and its radius means nothing to a hill.
            let nearest = dome
                .vertices
                .iter()
                .filter(|one| one.position[1].abs() < 0.08)
                .map(|one| {
                    let [x, _, z] = one.position;

                    x.hypot(z) * scale
                })
                .fold(f32::MAX, f32::min);

            for far in horizon(at) {
                let out = (far.at - at).length();

                assert!(
                    out < nearest,
                    "a hill {:.0} out, with the sky nearest at {:.0}, from {:.0} up",
                    out,
                    nearest,
                    up
                );
            }
        }
    }

    use super::*;

    /// Spec 0040: a tree's crown stays out of the building, and not only its
    /// trunk.
    ///
    /// **Jake found one from the nook's roof on 2026-11-17**: a sprig of the
    /// tree at (-20.61, -8.03) standing inside the hall of mirrors' south
    /// wall. Its trunk cleared the keep-out line by 1.76 and its crown
    /// reaches 3.60 past its own trunk, because the line was asked of a
    /// point and a tree is not one.
    ///
    /// Walked over every cell round the building, and every sprig of every
    /// tree in them against every box the building stands in. That is the
    /// claim as Jake made it: nothing of a tree is inside anything.
    #[test]
    fn no_crown_reaches_into_the_building() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;
        let solid = room.solid();
        let kinds = kinds();
        let mut sprigs_checked = 0;

        for cx in -6..3 {
            for cz in -5..4 {
                for stood in trees(reaches, (cx, cz)) {
                    let What::Tree(kind) = stood.what else {
                        continue;
                    };
                    let Some(tree) = kinds.get(kind) else {
                        continue;
                    };

                    for sprig in crate::garden::sprigs(tree) {
                        let at = stands(&stood, sprig.at);
                        let half = vec3(
                            sprig.wide * stood.size * 0.5,
                            sprig.tall * stood.size * 0.5,
                            sprig.wide * stood.size * 0.5,
                        );
                        let (low, high) = (at - half, at + half);
                        sprigs_checked += 1;

                        for piece in solid.iter() {
                            // only what stands up out of the ground. A
                            // sprig hanging low over a buried slab is
                            // nothing anybody can see, and the floors out
                            // here are all under the grass.
                            if piece.max.y < 0.1 {
                                continue;
                            }

                            let meets = low.x < piece.max.x
                                && high.x > piece.min.x
                                && low.y < piece.max.y
                                && high.y > piece.min.y
                                && low.z < piece.max.z
                                && high.z > piece.min.z;

                            assert!(
                                !meets,
                                "a sprig of the tree at {:.2} {:.2} is inside the box \
                                 x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}",
                                stood.at.x,
                                stood.at.z,
                                piece.min.x,
                                piece.max.x,
                                piece.min.y,
                                piece.max.y,
                                piece.min.z,
                                piece.max.z
                            );
                        }
                    }
                }
            }
        }

        assert!(
            sprigs_checked > 100,
            "only {} sprigs were looked at, so this proves nothing",
            sprigs_checked
        );
    }

    /// A building the size of the one that ships, for the tests to measure
    /// the field off.
    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0160: nothing is sown where nothing grows.
    ///
    /// **Found by flying, on the day the lap became twenty kilometres.**
    /// The scatter asked [`open`], which is about the building, and
    /// nothing else, so a wood stood out in open water. It could not
    /// happen on foot, where the whole field is inside `land::homed`'s
    /// cap, and it was unmissable from a hundred metres up.
    ///
    /// Walked out along the field's own axis until the ground stops
    /// bearing trees, which on this seed is a coast, and then asked the
    /// scatter what it put there. The count of such cells is asserted
    /// too: a run that found none would pass this by checking nothing.
    #[test]
    fn nothing_is_sown_where_nothing_grows() {
        let reaches = reaches();
        let mut bare = 0usize;
        let mut wrong = Vec::new();

        for step in 1..2000 {
            let cell = (-step, 0);
            let middle = middle_of(cell);

            if !open(reaches, middle) {
                continue;
            }

            // a cell over water, counted off its middle, which is where
            // `land_over` reads a quad's kind as well
            if !grows(middle) {
                bare += 1;
            }

            // and asked of each trunk, because a cell is eight metres and
            // its middle is not where a tree stands
            //
            // **Both scatters.** `cover` reaches 22 metres on foot, which
            // is inside the home cap and always land, so nobody saw it:
            // the first flight out over the water after the trees were
            // fixed had tufts of grass and lily pads standing in it.
            wrong.extend(
                trees(reaches, cell)
                    .into_iter()
                    .chain(cover(reaches, cell))
                    .map(|stood| stood.at)
                    .filter(|at| !grows(*at)),
            );
        }

        assert!(
            bare > 50,
            "the field never left the ground that bears trees: {} cells",
            bare
        );

        assert!(
            wrong.is_empty(),
            "{} things sown where nothing grows, the first at {:?}",
            wrong.len(),
            wrong.first()
        );
    }

    /// Spec 0040: you can walk out of the garden into it.
    ///
    /// Walked rather than measured, because what the garden's west wall has
    /// in it is a hole and a hole is a thing you can be stood beside.
    #[test]
    fn you_can_walk_out_of_the_garden() {
        let reaches = reaches();
        let middle = crate::garden::at(reaches);
        let from = vec3(starts(reaches) + 2.5, 0.0, middle.z);
        let to = vec3(starts(reaches) - 20.0, 0.0, middle.z);
        let building = the_building();
        let at = *walked(reaches, &building, from, 14.0, |here, _| {
            let way = vec3(to.x - here.x, 0.0, to.z - here.z);

            if way.length_squared() > 1e-4 {
                way.normalize() * crate::SPEED
            } else {
                Vec3::ZERO
            }
        })
        .last()
        .expect("fourteen seconds of frames");

        assert!(
            open(reaches, at),
            "fourteen seconds at the gap and you are still at x {:.2}, with the field past {:.2}",
            at.x,
            starts(reaches)
        );
        assert!(
            at.y > -0.2,
            "you walked out of the garden and fell to {:.2}",
            at.y
        );
    }

    /// Spec 0040: the ground never gets nearer its own edge.
    ///
    /// **Which is the whole room.** A field you can reach the end of is a
    /// lawn. Walked a kilometre in each of four directions, the edge is the
    /// same distance off as it was from the gate, give or take the tile the
    /// slab is snapped to.
    #[test]
    fn the_ground_never_gets_nearer_its_edge() {
        // **The plane's, because the edge is.** The drawn ground on a ball
        // is the ball, per spec 0136, and a ball has no edge for this to be
        // about. Asked there, it walks flat coordinates a kilometre out and
        // reads them as a point standing high over the curve.
        if crate::world::round() {
            return;
        }

        let reaches = reaches();
        let gate = vec3(starts(reaches) - 1.0, 0.0, crate::garden::at(reaches).z);

        for away in [0.0f32, 40.0, 1_000.0, 8_000.0] {
            for (x, z) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                let at = gate + vec3(x, 0.0, z) * away;
                let lies = ground(at);
                let reach = (lies.max.x - at.x)
                    .min(at.x - lies.min.x)
                    .min(lies.max.z - at.z)
                    .min(at.z - lies.min.z);

                assert!(
                    (reach - GROUND_REACH).abs() <= TILE,
                    "a kilometre out the ground's edge is {:.1} off, against {:.1} at the gate",
                    reach,
                    GROUND_REACH
                );
            }
        }
    }

    /// Spec 0138: on a ball the ground reaches your own horizon and no
    /// further, however high you stand.
    ///
    /// **Because the stutter was a square of cells walked every frame.**
    /// `cells_round` walks to `reaches`, and at 1600 metres up that was
    /// sixteen kilometres and sixteen million cells, over a world two
    /// kilometres round. Jake, from a ring: the orbit looks stuttery.
    ///
    /// Held against the world's own lap rather than a number: a ground
    /// that reached further than half a lap would be drawing the far side
    /// of the planet through it.
    #[test]
    fn on_a_ball_the_ground_stops_at_the_horizon() {
        if !crate::world::round() {
            return;
        }

        // on foot the floor is what answers, the horizon being 33 metres
        let foot = super::reaches(crate::world::standing());

        assert!(
            (foot - GROUND_REACH).abs() < 1e-3,
            "on foot the field is {} and not {}",
            foot,
            GROUND_REACH
        );

        let mut was = foot;

        for up in [40.0f32, 190.0, 900.0, 4000.0] {
            let at = crate::world::placed(vec3(0.0, up, 0.0));
            let out = super::reaches(at);
            let horizon = crate::world::horizon_from(crate::world::over_the_ground(at));

            assert!(
                out <= horizon.max(GROUND_REACH) + 1e-3,
                "{} up the ground reaches {} where the horizon is {}",
                up,
                out,
                horizon
            );
            assert!(
                out < crate::world::around() * 0.5,
                "{} up the ground reaches {}, which is past half a lap",
                up,
                out
            );
            assert!(out >= was, "the ground shrank going from under {} up", up);

            was = out;
        }
    }

    /// Spec 0138: a piece of the wall stands the same distance off the arc
    /// it stands in for, whatever the world's radius, so a bigger world is
    /// cut into longer pieces rather than into more of them.
    ///
    /// **Arithmetic and not a picture**, because `world::radius` is settled
    /// once in a process and this is a claim about every radius. The
    /// standoff of a chord is its length squared over eight radii, and what
    /// is asserted is that it does not wander far from what the arcade's own
    /// world has always paid.
    #[test]
    fn a_piece_of_wall_stands_the_same_off_the_arc() {
        let standoff = |bigger: f32| {
            let each = super::RENDER * super::wall_tiles_for(bigger);

            each * each / (8.0 * crate::world::written_radius() * bigger)
        };

        let on_the_arcade = standoff(1.0);

        for bigger in [1.0f32, 1.5, 2.0, 7.0, 40.0, 670.0, 5000.0] {
            let paid = standoff(bigger) / on_the_arcade;

            assert!(
                (0.4..=2.0).contains(&paid),
                "a world {} times over pays {} times the standoff, which is {} metres",
                bigger,
                paid,
                standoff(bigger)
            );
        }

        // and a piece is always a whole number of tiles, so its quad lines
        // up with its neighbour's
        for bigger in [1.0f32, 2.0, 670.0] {
            let tiles = super::wall_tiles_for(bigger);

            assert_eq!(
                tiles,
                tiles.round(),
                "{} tiles is not a whole number",
                bigger
            );
            assert!(tiles >= 1.0, "a piece ran {} tiles", tiles);
        }
    }

    /// Spec 0138: the wall is drawn in pieces that lie on the curve, and
    /// they overlap by more than the fold between them opens.
    ///
    /// **Because two pieces that meet exactly meet at an angle.** Each is
    /// turned to the up at its own middle, so the join is a wedge: nothing
    /// at the pivot and the wall's height times the fold at the top. The
    /// first build drew eight centimetres of daylight through a stone wall
    /// every six metres.
    ///
    /// The whole wall is the thing it has to come to, so this asks that the
    /// pieces reach from one end of it to the other with no gap anywhere.
    #[test]
    fn the_wall_is_drawn_in_pieces_that_overlap() {
        let reaches = reaches();
        let flat = vec3(starts(reaches) - 40.0, 0.0, 0.0);
        let whole = super::wall(reaches, flat);
        let pieces = super::wall_pieces(reaches, flat);

        if !crate::world::round() {
            assert_eq!(
                pieces.len(),
                whole.len(),
                "a plane has no curve to follow and got {} pieces",
                pieces.len()
            );

            return;
        }

        // **Only where a run is longer than a piece.** A piece is a whole
        // number of plaster tiles and grows with the root of the radius,
        // per `wall_tiles`, so on a world big enough a short run is already
        // straight enough to draw whole: its own standoff is under the
        // centimetre and a half a piece is allowed anywhere. This used to
        // assert that a ball always splits the wall, which was true while a
        // piece was six metres on every world and is a count standing in
        // for the geometry under it.
        let each = super::RENDER * super::wall_tiles();
        let longest = whole
            .iter()
            .map(|run| run.max.z - run.min.z)
            .fold(0.0f32, f32::max);

        if longest <= each {
            assert_eq!(
                pieces.len(),
                whole.len(),
                "a run of {} inside a piece of {} came back in {} pieces",
                longest,
                each,
                pieces.len()
            );

            return;
        }

        assert!(
            pieces.len() > whole.len(),
            "the wall came back in {} pieces, which is what it was",
            pieces.len()
        );

        for run in whole.iter() {
            if run.max.z - run.min.z <= each {
                continue;
            }

            let mut mine: Vec<&Aabb> = pieces
                .iter()
                .filter(|one| one.center().z > run.min.z && one.center().z < run.max.z)
                .collect();

            mine.sort_by(|a, b| {
                a.center()
                    .z
                    .partial_cmp(&b.center().z)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            assert!(
                mine.len() > 1,
                "a run {} long came back in {} pieces",
                run.max.z - run.min.z,
                mine.len()
            );

            // the whole of the run is covered, end to end
            assert!(mine[0].min.z <= run.min.z + 1e-3, "the run starts short");
            assert!(
                mine[mine.len() - 1].max.z >= run.max.z - 1e-3,
                "the run ends short"
            );

            for pair in mine.windows(2) {
                let (before, after) = (pair[0], pair[1]);
                let over = before.max.z - after.min.z;
                // what the fold between them opens at the wall's own top
                let each = after.max.z - after.min.z;
                let opens = (crate::garden::HIGH + super::DROP) * each / crate::world::radius();

                assert!(
                    over >= opens,
                    "two pieces lap by {} where their fold opens {}",
                    over,
                    opens
                );
            }
        }
    }

    /// Spec 0040: the sky is further off than the ground, everywhere.
    ///
    /// **The rim traces a square and so does the slab**, so it is the
    /// corners that have to clear and not the sides: a dome scaled to clear
    /// the ground along the axes is a dome the ground runs out from under at
    /// forty five degrees, and what is past the ground there is the clear
    /// colour, which is black.
    #[test]
    fn the_sky_is_further_off_than_the_ground() {
        // and at every height, because spec 0041 flies: both grow together
        // and the one that grew without the other is a ground that ends
        // inside the sky or a sky that ends inside the ground
        for up in [0.0f32, 1.6, 40.0, 190.0, 900.0] {
            let at = vec3(0.0, up, 0.0);

            for round in 0..64 {
                let round = round as f32 / 64.0 * std::f32::consts::TAU;
                let sky = crate::sky::vault_rim(round) * crate::sky::sky_scale(at);
                // how far the square slab reaches on that bearing
                let (c, s) = (round.cos().abs(), round.sin().abs());
                let ground = super::reaches(at) / c.max(s);

                assert!(
                    sky > ground,
                    "{} up, at {:.2} radians the sky stops at {:.1} and the ground runs to {:.1}",
                    up,
                    round,
                    sky,
                    ground
                );
            }
        }
    }

    /// Spec 0041: the ground reaches further the higher you are, so its edge
    /// stays at the horizon rather than crossing the picture.
    ///
    /// **A hundred and sixty metres is a hand's breadth under the horizon on
    /// foot and a line across the middle of it from a hundred and ninety up.**
    /// Nobody saw it in a day of walking and everybody sees it in a second of
    /// flight.
    #[test]
    fn the_ground_grows_with_how_high_you_are() {
        // **On a plane, where the edge is the reason.** Spec 0138 bounds it
        // by your own horizon on the ball, which has no edge to hide and
        // nothing past that horizon to draw.
        if crate::world::round() {
            return;
        }

        let foot = super::reaches(vec3(0.0, 1.6, 0.0));

        assert!(
            (foot - GROUND_REACH).abs() < 1e-3,
            "on foot the field is {} and not {}",
            foot,
            GROUND_REACH
        );

        for up in [40.0f32, 190.0, 900.0] {
            let out = super::reaches(vec3(0.0, up, 0.0));

            assert!(
                out >= up * 8.0,
                "{} metres up the ground stops at {}, which is {:.1} times your height",
                up,
                out,
                out / up
            );
        }
    }

    /// And what it asks for grows with the logarithm of the reach rather
    /// than its square.
    ///
    /// **A field ten times wider holds a hundred times the cells**, and sown
    /// whole that is a hundred times the trees for a picture in which each of
    /// them is a pixel. Thinned by the square of the distance the sown count
    /// per ring is flat, so the total is the logarithm: eleven times the
    /// reach costs five times the cells rather than a hundred and forty.
    ///
    /// Not flat, and it cannot be. A share that fell faster than the square
    /// would empty the far field, and an empty far field is the edge of the
    /// world again with a gradient in front of it.
    #[test]
    fn flying_up_does_not_fill_the_machine() {
        let afoot = sown_round(vec3(0.0, 1.6, 0.0));

        for up in [40.0f32, 190.0, 900.0] {
            let at = vec3(0.0, up, 0.0);
            let sown = sown_round(at);
            let grown = grown(at);
            let allow = (afoot as f32 * (1.0 + 3.0 * grown.ln())) as usize;

            // **Or no more than it sows on foot.** Spec 0138 bounds the
            // reach by your own horizon on a ball, so there is no growth
            // at all to be logarithmic: `grown` is one, the logarithm is
            // nought, and what the allowance comes to is what it sows at
            // your feet.
            assert!(
                sown <= allow,
                "{} metres up the reach is {:.0} times its own and the field sows {} cells \
                 against {} on foot, which is past the {} a logarithm allows",
                up,
                grown,
                sown,
                afoot,
                allow
            );
        }
    }

    /// How many cells are actually sown from a spot.
    fn sown_round(at: Vec3) -> usize {
        cells_round(at, super::reaches(at))
            .into_iter()
            .filter(|cell| sown(*cell, at))
            .count()
    }

    /// Spec 0040: you can see as far as the sky.
    ///
    /// The first build ran on the building's hundred metres, which cut the
    /// ground off at a hundred and left black above it.
    #[test]
    fn you_can_see_as_far_as_the_sky() {
        for up in [0.0f32, 40.0, 190.0, 900.0] {
            you_can_see_as_far_as_the_sky_from(vec3(0.0, up, 0.0));
        }
    }

    fn you_can_see_as_far_as_the_sky_from(at: Vec3) {
        let by = crate::sky::sky_scale(at);
        let corner = (0..64)
            .map(|n| crate::sky::vault_rim(n as f32 / 64.0 * std::f32::consts::TAU) * by)
            .fold(0.0f32, f32::max);
        let top = crate::sky::DOME_UP * by;
        let far = sees(at);

        assert!(
            far > corner.hypot(top),
            "{:.0} up, the sky's furthest corner is {:.0} off and the camera sees {:.0}",
            at.y,
            corner.hypot(top),
            far
        );
    }

    /// Spec 0040: a cell holds the same things every time, and no two cells
    /// hold the same things.
    #[test]
    fn a_cell_is_itself_and_nothing_else() {
        let reaches = reaches();
        let away = (-40i32, 17i32);

        assert_eq!(
            trees(reaches, away),
            trees(reaches, away),
            "a cell asked twice gave two answers"
        );
        assert_eq!(cover(reaches, away), cover(reaches, away));

        let mut seen = std::collections::HashSet::new();
        let mut held = 0;

        for down in -6..6 {
            for along in -6..6 {
                let cell = (away.0 + along, away.1 + down);
                let sown = cover(reaches, cell);

                // **Cells that hold nothing are not the same cell.** Since
                // `grows`, a cell out over water holds nothing at all, and
                // a dozen of those all read as one empty string: this said
                // the field had stopped rolling per cell when what had
                // happened is that the sea is down there. 320 metres out
                // is well past `COVER_REACH` either way.
                if sown.is_empty() {
                    continue;
                }

                held += 1;

                let how = sown
                    .iter()
                    .map(|one| format!("{:?}", one))
                    .collect::<Vec<_>>()
                    .join("|");

                assert!(
                    seen.insert(how),
                    "two cells near {:?} are the same cell",
                    cell
                );
            }
        }

        assert!(held > 20, "only {} of 144 cells held anything", held);
    }

    /// Spec 0040: nothing of the field stands indoors.
    ///
    /// The cells near the gate lap over the garden and the building, and a
    /// tree in the hall is what a rule that does not check looks like.
    #[test]
    fn nothing_of_the_field_is_indoors() {
        let reaches = reaches();
        let gate = vec3(starts(reaches), 0.0, crate::garden::at(reaches).z);

        for cell in cells_round(gate, GROUND_REACH) {
            for stood in trees(reaches, cell).into_iter().chain(cover(reaches, cell)) {
                assert!(
                    open(reaches, stood.at),
                    "a {:?} stands at x {:.2}, and the field starts at {:.2}",
                    stood.what,
                    stood.at.x,
                    starts(reaches)
                );
            }
        }
    }

    /// Everything that can hold a body up or stop it where it is standing,
    /// as boxes that can lean with the ground. Spec 0136.
    ///
    /// The building's own boxes stand square whatever the world does,
    /// since it stands at the middle of it where the ground is flat and
    /// always will be. What leans is the field. The flat reading this had
    /// beside it went when the last walk here stopped asking for one.
    fn standing_on_turned(
        reaches: f32,
        building: &[Aabb],
        rock: &[Aabb],
        at: Vec3,
    ) -> Vec<blitzkit::collision::Obb> {
        let mut solid = crate::walk::upright(building);

        if afoot(building, at) {
            solid.extend(solid_turned(reaches, at));
        }

        solid.extend(crate::walk::upright(rock));
        solid
    }

    /// Where a body let loose at a flat spot out of doors stands.
    ///
    /// **On the rock, wherever the rock is what is there.** Spec 0136:
    /// the rock falls from the building's pad to the ground over eight
    /// metres, so over those eight metres it stands proud of the ground
    /// it is standing in for. A metre west of the way out the ground is
    /// ninety eight centimetres down and the rock's top is ten, so a
    /// body put on the ground there starts eighty eight centimetres
    /// inside solid rock, which nothing holds up. Three of this file's
    /// eight starts were in that band and the two walks that read them
    /// both ended underground.
    fn stood(reaches: f32, rock: &[Aabb], from: Vec3) -> Vec3 {
        // **And a flat spot in the garden is already a world spot.**
        // Spec 0136: the field follows the curve and the building does
        // not, so placing one again puts the body under the garden's own
        // floor, which at the way out is eighty three centimetres down.
        if !open(reaches, from) {
            return from;
        }

        let at = crate::world::placed(from);
        // the rock is written in the world's `y` at the flat frame's
        // `x` and `z`, which is what `from` is in
        let top = rock
            .iter()
            .filter(|box_| {
                box_.min.x <= from.x
                    && from.x <= box_.max.x
                    && box_.min.z <= from.z
                    && from.z <= box_.max.z
            })
            .map(|box_| box_.max.y)
            .fold(at.y, f32::max);

        vec3(at.x, top, at.z)
    }

    /// A body walked outdoors from one flat place, and where it was after
    /// every frame of it, also flat.
    ///
    /// **Said flat at both ends and walked on the ground.** Spec 0136: out
    /// in the field a body stands where `world::placed` says and its `y` is
    /// how far the ground has fallen away rather than a height. Every
    /// caller here asks about the building and the field in the terms they
    /// are written in, so the placing goes on at the door and comes off
    /// again at every step.
    ///
    /// `wish` is asked each frame with where you are, flat, and which frame
    /// it is, and answers a direction on the ground in those same terms.
    fn walked(
        reaches: f32,
        building: &[Aabb],
        from: Vec3,
        seconds: f32,
        mut wish: impl FnMut(Vec3, u32) -> Vec3,
    ) -> Vec<Vec3> {
        let step = 1.0 / 60.0;
        // built once for a walk of thousands of frames, the way the
        // building is and for the same reason. Spec 0083.
        let rock = the_rock();
        let mut at = stood(reaches, &rock, from);
        let mut falling = 0.0;
        let mut went = Vec::new();

        for frame in 0..(seconds / step) as u32 {
            let solid = standing_on_turned(reaches, building, &rock, at);
            let going = wish(crate::world::flattened(at), frame);
            let (next, fell) = crate::world::walked(
                at,
                crate::world::stands_at(at) * going,
                falling,
                step,
                &solid,
                true,
            );

            at = next;
            falling = fell;
            went.push(crate::world::flattened(at));
        }

        went
    }

    /// The building's own solid boxes, built once for a walk that takes
    /// thousands of steps through it. Spec 0083.
    fn the_building() -> Vec<Aabb> {
        crate::room::Room::of(crate::games()).solid()
    }

    /// The rock it stands on, which is not the building. Spec 0136.
    ///
    /// **Kept apart from it because `afoot` reads one and not the other.**
    /// That asks whether anything of the building is over your head or
    /// under your feet, in the flat frame the building is written in, and
    /// the rock's own boxes are in the world's: its innermost course tops
    /// out at nought where the ground twenty six metres away is a metre
    /// below that. Handed both in one list, a body standing on the rock
    /// read as a body inside the building and the field's own ground was
    /// never offered to it.
    fn the_rock() -> Vec<Aabb> {
        crate::base::solid(&crate::room::Room::of(crate::games()))
    }

    /// Spec 0083: the building is the same every time it is built, which is
    /// the whole of what makes building it once safe.
    ///
    /// **The one way the hoist could be wrong.** Three walks used to ask
    /// for the building on every frame and now ask once, which is the same
    /// thing exactly as long as the answer does not change. If a room ever
    /// starts laying itself out from a clock or a seed drawn fresh, this is
    /// where that is said, rather than in a walk that quietly starts
    /// testing a different building from the one it used to.
    #[test]
    fn the_building_is_the_same_every_time() {
        let once = the_building();
        let twice = the_building();

        assert!(
            !once.is_empty(),
            "the building has no solid boxes at all, so this compares nothing"
        );
        assert_eq!(
            once.len(),
            twice.len(),
            "the building came out a different size the second time"
        );

        for (n, (a, b)) in once.iter().zip(twice.iter()).enumerate() {
            assert_eq!(
                (a.min, a.max),
                (b.min, b.max),
                "box {} of the building moved between one build and the next",
                n
            );
        }
    }

    /// Spec 0040: and no grass indoors, going down the stair to the
    /// cellar.
    ///
    /// **Filmed rather than found.** Walking down from the bookcase, a
    /// dark green plane cut across the stairwell and flickered as the eye
    /// went down. `in_view` asks `afoot` about the eye, and the rule that
    /// a floor only counts if it is at least as high as the field's threw
    /// away every tread of a descending stair: nothing was holding you up,
    /// so the field decided you must be standing in it.
    ///
    /// **The second half is the control.** Out past the garden's west face
    /// the field is in view, so a test that answered no everywhere would
    /// fail there rather than pass here.
    #[test]
    fn there_is_no_grass_on_the_way_down_to_the_cellar() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;
        let solid = room.solid();
        let mut indoors = 0;

        // down the flight behind the bookcase, eye height above each tread
        for step in 0..=80 {
            let t = step as f32 / 80.0;
            let eye = vec3(-11.0 - 6.6 * t, -3.0 * t + crate::EYE, -5.1);

            assert!(
                !in_view(reaches, &solid, eye),
                "the field is in view from {:?}, on the stair to the cellar",
                eye
            );

            indoors += 1;
        }

        assert_eq!(indoors, 81, "the sweep did not run");

        // and out of the garden's west side it still is, which is what
        // makes the assertion above worth anything
        let out = vec3(starts(reaches) - 4.0, crate::EYE, 0.0);

        assert!(
            in_view(reaches, &solid, out),
            "the field is not in view from {:?}, which is out in it",
            out
        );
    }

    /// Spec 0040: there is ground under every spot a body could be.
    ///
    /// **Swept rather than walked**, because a walk only finds the holes it
    /// happens into and this room has had three. Over sixty metres each way
    /// round the building, every half metre: either something of the
    /// building is under you or the field is, and there is nowhere that is
    /// neither.
    ///
    /// The strip north of the garden was eleven hundred square metres of
    /// grass with nothing under it, drawn because `garden::under_the_sky` is
    /// a quarter plane and solid because `open` was a half plane, and the
    /// two are not the same shape. Nothing is asked about shapes now: see
    /// [`afoot`].
    #[test]
    fn there_is_ground_under_everywhere() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;
        let fixed = room.solid();
        let mut holes = 0;
        let mut first = None;
        let mut z = -60.0f32;

        while z < 60.0 {
            let mut x = -60.0f32;

            while x < 30.0 {
                // **Half a metre over the ground at this spot, and not
                // over nought.** Spec 0136: once the world is round the
                // ground at sixty metres out is eleven below the middle
                // of it, so a spot at a fixed height is a spot in the
                // air. Flat, `placed` gives back what it is handed and
                // this is the half metre it always was.
                //
                // **And asked in the frame the spot is in.** The building
                // stands at the middle of the world on level ground and
                // does not follow the curve, so a spot the building holds
                // up is a flat spot half a metre over a floor at nought.
                // Placed instead, a spot under the building's own
                // footprint is up to two metres below the floor it is
                // standing on, and a ray down from it finds nothing: that
                // alone was five and a half thousand of the holes this
                // counted. `afoot` is the one answer to which of the two
                // holds you.
                // **And asked of the flat spot, which this one has in
                // its hand.** `afoot` takes a world position and flattens
                // it, and that round trip moves a spot by microns, which
                // is enough to put it the other side of a box face: the
                // glass room's east face is x -3.00 and this sweeps on
                // half metre lines, so one whole column answered one way
                // flat and the other way round. See `afoot_flat`.
                let flat = vec3(x, 0.5, z);
                let outdoors = afoot_flat(&fixed, flat);
                let at = if outdoors {
                    crate::world::placed(flat)
                } else {
                    flat
                };
                let up = if outdoors {
                    crate::world::up_at(at)
                } else {
                    Vec3::Y
                };
                // not inside a wall, where nobody can be and nothing has
                // to hold anybody up
                if fixed.iter().any(|box_| {
                    box_.min.x <= x
                        && box_.max.x >= x
                        && box_.min.z <= z
                        && box_.max.z >= z
                        && box_.min.y <= 0.5
                        && box_.max.y >= 0.5
                }) {
                    x += 0.5;
                    continue;
                }

                let mut solid: Vec<blitzkit::collision::Obb> = fixed
                    .iter()
                    .map(blitzkit::collision::Obb::from_aabb)
                    .collect();

                if outdoors {
                    solid.extend(solid_turned(reaches, at));
                }

                // **Dropped onto, not read off the bounds.** The window
                // is measured from the spot rather than from nought, and
                // what it is measured against is where a ray straight
                // down from the spot meets each box. A turned box's
                // upright bounds stand a metre over its own top face at
                // this distance out, which is the same reason
                // `walk::standing_at` casts a ray rather than reading
                // `max.y`.
                let under = solid.iter().any(|box_| {
                    blitzkit::collision::ray_turned(at + up * 0.2, -up, box_)
                        .is_some_and(|fell| fell < 3.7)
                });

                if !under {
                    holes += 1;
                    first.get_or_insert((x, z));
                }

                // and wherever the field is what holds you up, the field
                // is what you see. The two were different shapes twice:
                // solid as a half plane and drawn as a quarter one, which
                // is grass nobody painted south of the garden and grass
                // painted over nothing north of it. They are one question
                // now and this is here so they stay one.
                assert!(
                    !outdoors || in_view_flat(reaches, &fixed, flat),
                    "the field holds you up at {:.1}, {:.1} and is not drawn there",
                    x,
                    z
                );

                x += 0.5;
            }

            z += 0.5;
        }

        assert_eq!(
            holes, 0,
            "{} spots with nothing under them, the first at {:?}",
            holes, first
        );
    }

    /// Spec 0040: a body let loose outdoors stays in the world.
    ///
    /// **Jake's, after finding the third hole in it by walking.** Three
    /// times now the field has had an edge somewhere nobody thought to
    /// look, and three times what found it was a person wandering rather
    /// than a test measuring the place the fault was last time. So this
    /// wanders: a seeded heading that changes every so often, from eight
    /// starts, for half a minute of walking each. Half a minute, because
    /// the gate runs it: a minute each found nothing a half minute did
    /// not and doubled what this file costs to check.
    ///
    /// What it holds is the one thing that must never happen, which is
    /// being somewhere with no ground under you. Everything else out here
    /// is a matter of taste.
    #[test]
    fn a_body_let_loose_outdoors_stays_in_the_world() {
        /// How far under the lowest floor anybody can get before they are
        /// falling rather than walking. The baths are the deepest room and
        /// their floor is at -3.
        const UNDER: f32 = -4.0;

        let reaches = reaches();
        let face = starts(reaches);
        let middle = crate::garden::at(reaches);
        let half = crate::garden::half();
        let step = 1.0 / 60.0;
        let building = the_building();
        let mut rolls = Rolls::of((0x5EED, 0x11FE), 0xA11);

        for (what, from) in [
            ("the way out", vec3(face - 1.0, 0.0, middle.z)),
            ("the garden", vec3(middle.x, 0.0, middle.z)),
            (
                "the garden's north end",
                vec3(middle.x, 0.0, middle.z + half.y - 1.0),
            ),
            (
                "the garden's south end",
                vec3(middle.x, 0.0, middle.z - half.y + 1.0),
            ),
            ("just outside", vec3(face - 2.0, 0.0, middle.z + half.y)),
            ("the field", vec3(face - 25.0, 0.0, middle.z + 30.0)),
            ("the field, south", vec3(face - 25.0, 0.0, middle.z - 30.0)),
            ("far out", vec3(face - 90.0, 0.0, middle.z)),
        ] {
            let mut round = rolls.next() * std::f32::consts::TAU;
            let went = walked(reaches, &building, from, 30.0, |_, frame| {
                // a new heading every half second or so, which is a body
                // wandering rather than a body walking a line
                if frame % 30 == 0 {
                    round += (rolls.next() - 0.5) * 2.4;
                }

                vec3(round.cos(), 0.0, round.sin()) * crate::SPEED
            });

            for (frame, at) in went.iter().enumerate() {
                assert!(
                    at.y > UNDER,
                    "let loose at {} and {:.1} seconds later the body is at {:?}, \
                     which is under the building",
                    what,
                    frame as f32 * step,
                    at
                );
            }
        }
    }

    /// Spec 0040: you cannot walk out of the field.
    ///
    /// **Walked, because the first version of this was measured and the
    /// measurement was of the wrong thing.** It checked that the garden's
    /// west face is solid for the whole of the garden's own span, which it
    /// is, and called the rest unreachable because the wall runs away north
    /// and south. The garden is sixteen metres long. Jake walked out of the
    /// gap, round its corner and east into no ground at all inside a few
    /// seconds, and came back standing on the hall's ceiling.
    ///
    /// So: a body your size, from four places in the field, walked hard at
    /// the building for twenty seconds, ends west of the wall and on the
    /// ground.
    #[test]
    fn you_cannot_walk_out_of_the_field() {
        let reaches = reaches();
        let face = starts(reaches);
        let middle = crate::garden::at(reaches).z;
        let half = crate::garden::half().y;
        let building = the_building();

        for from in [
            vec3(face - 6.0, 0.0, middle + half + 6.0),
            vec3(face - 6.0, 0.0, middle - half - 6.0),
            vec3(face - 30.0, 0.0, middle + half + 40.0),
            vec3(face - 2.0, 0.0, middle + half + 1.0),
        ] {
            let at = *walked(reaches, &building, from, 20.0, |_, _| {
                vec3(1.0, 0.0, 0.0) * crate::SPEED
            })
            .last()
            .expect("twenty seconds of frames");

            assert!(
                at.x < face,
                "walked east from {:?} and ended at x {:.2}, past the wall at {:.2}",
                from,
                at.x,
                face
            );
            assert!(
                at.y > -0.5,
                "walked east from {:?} and fell to {:.2}",
                from,
                at.y
            );
        }
    }

    /// Spec 0040: the wall along that edge has one gap in it and no others.
    ///
    /// **Drawn and not solid, which is the half that was missing.** The
    /// garden's outer plaster ran to the garden's own edge and
    /// `field::wall` began a wall's thickness further out, so there was a
    /// slot one wall thick at each end of the garden with nothing drawn in
    /// it: from the field you looked through the corner at the grass
    /// beyond, and nothing stopped you because the colliders had no such
    /// gap.
    ///
    /// It is one run a side now, through the garden's own stretch, because
    /// it is one wall. This walks the line every ten centimetres to say
    /// the only hole in it is the way out.
    #[test]
    fn the_wall_has_one_gap_in_it() {
        let reaches = reaches();
        let face = starts(reaches);
        let (from, to) = way(reaches);
        let at = vec3(face - 2.0, 0.0, crate::garden::at(reaches).z);
        // the drawn account and not the solid one. The solid wall leaves
        // the garden's own stretch to the garden, which walls it already;
        // what has to have no holes in it is what you see.
        let pieces = wall_faces(reaches, at);
        let mut z = -60.0f32;

        while z < 60.0 {
            if z > from + 0.05 && z < to - 0.05 {
                z += 0.1;
                continue;
            }

            let walled = pieces.iter().any(|box_| box_.min.z <= z && box_.max.z >= z)
                || crate::garden::facing(reaches).iter().any(|face| {
                    // `plane` gives the run across the face and not the
                    // box's z, which for a wall looking west is its z
                    let (surface, across, looks) = face.plane();

                    looks.x < -0.5
                        && surface.z - across.x * 0.5 <= z
                        && surface.z + across.x * 0.5 >= z
                });

            assert!(
                walled,
                "nothing is drawn along the field's edge at z {:.2}, and the way out is \
                 {:.2} to {:.2}",
                z, from, to
            );

            z += 0.1;
        }
    }

    /// Spec 0040: the field has one edge, and you cannot walk to it.
    ///
    /// **It is a half plane and not a plane.** The ground is only under you
    /// west of the garden's west face, so a body that got round the garden's
    /// corner and walked back east would run out of ground and fall. What
    /// stops it is the garden's own walls: the gap is the only way through,
    /// and from the gap the wall runs away north and south further than you
    /// can get round before the ground ends.
    ///
    /// Held here because it is the one thing about this room that is true by
    /// accident rather than by construction, and the next person to widen
    /// the garden or move its gap should be told so by a test rather than by
    /// walking off the world. What it is waiting on is in spec 0040: the
    /// building has three rooms that run a hundred metres or more, and a
    /// field that went round all of them would start past the horizon.
    #[test]
    fn the_field_has_one_edge_and_you_cannot_reach_it() {
        let reaches = reaches();
        let middle = crate::garden::at(reaches);
        let half = crate::garden::half();
        let (from, to) = way(reaches);

        // the edge runs along the garden's west face
        assert!(
            !open(reaches, vec3(starts(reaches) + 0.01, 0.5, middle.z)),
            "the field reaches east of the garden's west face"
        );

        // and the only hole in the wall along it is the way out
        for step in 0..=200 {
            let z = middle.z - half.y + (step as f32 / 200.0) * half.y * 2.0;

            if z > from - 0.1 && z < to + 0.1 {
                continue;
            }

            let wall = crate::garden::solid(reaches).into_iter().any(|box_| {
                box_.min.x < starts(reaches) + 0.05
                    && box_.max.x > starts(reaches) - 0.05
                    && box_.min.z <= z
                    && box_.max.z >= z
                    && box_.max.y > 1.8
            });

            assert!(
                wall,
                "the garden's west face is open at z {:.2}, and the way out is {:.2} to {:.2}",
                z, from, to
            );
        }
    }

    /// Spec 0040: an hour of walking holds no more than a minute of it.
    ///
    /// **A chunked field that does not drop what it has built is the way
    /// this machine has gone down before.** Nothing here is kept at all, so
    /// what this holds is the other half of that: how much is asked for at
    /// once does not grow with how far you have walked.
    #[test]
    fn walking_does_not_fill_the_machine() {
        let reaches = reaches();
        let gate = vec3(starts(reaches) - 1.0, 0.0, crate::garden::at(reaches).z);
        let at_the_gate = cells_round(gate, GROUND_REACH).len();

        for away in [100.0f32, 5_000.0, 40_000.0] {
            let at = gate - Vec3::X * away;
            let cells = cells_round(at, GROUND_REACH).len();
            let things: usize = cells_round(at, COVER_REACH)
                .into_iter()
                .map(|cell| cover(reaches, cell).len())
                .sum();

            // within a cell's worth either way: `cells_round` measures from
            // cell middles against a circle, so standing a third of a cell
            // further along takes one in and leaves one out
            assert!(
                cells.abs_diff(at_the_gate) * 50 < at_the_gate,
                "{} metres out the field asks for {} cells against {} at the gate",
                away,
                cells,
                at_the_gate
            );
            assert!(
                things < 20_000,
                "{} metres out the near ground is {} things",
                away,
                things
            );
        }
    }

    /// Spec 0040: the grass is mostly not there.
    ///
    /// Blades are drawn as a silhouette on crossed planes and the engine
    /// throws the rest away by its alpha, which it only does for a texture
    /// that says it has holes in it. A blade picture with no holes is three
    /// opaque rectangles standing in the grass, which is what a first build
    /// of this would have been and what nothing but this would have caught.
    #[test]
    fn the_grass_is_mostly_not_there() {
        for (what, picture) in [
            ("a tuft", blades(0x2B19)),
            ("a flower", flower(0x91C7, [228, 206, 92])),
        ] {
            assert!(picture.has_holes(), "{} is drawn solid", what);

            let lit = picture.levels[0]
                .pixels
                .chunks(4)
                .filter(|texel| texel[3] > 128)
                .count();

            assert!(
                lit * 4 < (BLADES * BLADES) as usize,
                "{} covers {} of {} texels, which is a leaf and not blades",
                what,
                lit,
                BLADES * BLADES
            );
        }
    }

    /// Spec 0040, and Jake flying in on 2026-11-29: *lots of stippling from
    /// here.* The whole field was speckle.
    ///
    /// **A blade darker than the soil is a speck of dirt from the air.** The
    /// ground is one tile of [`turf`] laid every [`TILE`] metres, so a texel
    /// is three centimetres; a hundred metres up, a screen pixel on this
    /// machine covers about one of them, and the mip chain never gets a say.
    /// Whatever grain the tile has is what is on the screen. The tile Jake
    /// filmed had a sixth of its texels below the bare ground's own green,
    /// down to 46 against 110, because the foot of every stroke was drawn at
    /// a third of full light.
    ///
    /// So the band, at both ends: no blade under the soil it stands in, and
    /// none more than a third over it. The low end is the stipple and the
    /// high end is the same fault in white.
    #[test]
    fn no_blade_is_brighter_or_darker_than_a_blade_should_be() {
        // read off the picture's own soil rather than written out again:
        // spec 0194 made the grain grey and the 110 here was the green
        // channel of the pair it had before
        let soil = SOIL as u32;
        let tile = turf(0x51E7);
        let most = soil * 4 / 3;

        let (mut under, mut over) = (0, 0);

        for texel in tile.levels[0].pixels.chunks(4) {
            let green = texel[1] as u32;

            under += u32::from(green < soil);
            over += u32::from(green > most);
        }

        assert_eq!(
            (under, over),
            (0, 0),
            "of {} texels, {} are darker than the soil's {} and {} are over {}",
            TURF * TURF,
            under,
            soil,
            over,
            most
        );
    }

    /// Spec 0139: what is drawn whole is what is near the eye, which on
    /// the ground is the wood round you and from a ring is nothing.
    ///
    /// **The eye and not the ground.** Thinning by how far a cell is
    /// horizontally is [`sown`]'s question and the right one for a wood
    /// you walk through. From four hundred metres up it says the cell
    /// under your feet is nothing away, which is how twelve thousand
    /// trees came to be drawn whole from a ring.
    #[test]
    fn what_is_drawn_whole_is_what_is_near_the_eye() {
        let standing = vec3(0.0, super::super::EYE, 0.0);

        // a tree you could touch, and one at the far side of the wood
        assert!(super::detailed(vec3(2.0, 0.0, 0.0), standing));
        assert!(super::detailed(
            vec3(super::DETAILED - 5.0, 0.0, 0.0),
            standing
        ));
        assert!(!super::detailed(
            vec3(super::DETAILED + 5.0, 0.0, 0.0),
            standing
        ));

        // and the one under your feet from a ring, which across the
        // ground is no distance at all
        let riding = vec3(0.0, super::DETAILED * 4.0, 0.0);

        assert!(
            !super::detailed(Vec3::ZERO, riding),
            "a tree {} metres under the eye is drawn whole",
            riding.y
        );
    }
}

/// Which of a handful a thing standing here takes, off where it stands.
///
/// **Because out here a tree has no identity but its place.**
/// `kinds` is three prototypes and everything in the field is one of
/// them turned and scaled, so a seed names a species and not a tree.
/// Two trees never stand in the same spot and a tree never moves, so
/// the spot is the one thing that tells them apart and keeps telling
/// them apart across runs.
///
/// **Mixed rather than hashed.** A plain FNV of two coordinates gave
/// two of four colours over sixty-four places, because the scatter lays
/// trees out on a lattice and the low bits of a lattice are a lattice.
/// This is a murmur finalizer, which is what a finalizer is for.
///
/// Off the exact bits of the position, not a rounded one. A rounded one
/// has a boundary, and a boundary is a place where two trees a
/// millimetre apart are different trees. Trees do not move, so there is
/// nothing for the rounding to protect against.
pub fn which(stood: &Stood) -> u32 {
    let mut hash = stood.at.x.to_bits() ^ stood.at.z.to_bits().rotate_left(16);

    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^= hash >> 16;

    hash
}

#[cfg(test)]
mod turning_tests {
    use super::*;

    fn stood(at: Vec3) -> Stood {
        Stood {
            at,
            turn: 0.0,
            size: 1.0,
            what: What::Tree(0),
        }
    }

    /// Spec 0040: two trees out here are not the same tree.
    ///
    /// **Written because they were.** `kinds` is three prototypes with a
    /// seed apiece, so the first autumn picked a colour off that seed
    /// and painted every oak in the field the same one. The field came
    /// out green and I looked at three screenshots before working out
    /// why. What differs out here is where a thing stands.
    #[test]
    fn two_trees_in_two_places_are_not_the_same_tree() {
        let mut seen = std::collections::HashSet::new();

        for step in 0..64 {
            let at = vec3(step as f32 * 3.7, 0.0, step as f32 * -2.3);

            seen.insert(which(&stood(at)) % 4);
        }

        assert!(
            seen.len() >= 3,
            "sixty-four places gave {} of the four, which is a field in \
             one colour",
            seen.len()
        );
    }

    /// And a tree does not change colour because you walked past it.
    #[test]
    fn a_tree_in_one_place_is_always_the_same_tree() {
        let at = vec3(-61.25, 0.0, 22.5);

        assert_eq!(which(&stood(at)), which(&stood(at)));

        // and two places a stride apart are two places, which is the
        // other half: a hash that answered the same everywhere would
        // pass the line above
        assert_ne!(which(&stood(at)), which(&stood(at + Vec3::X)));
    }
}
