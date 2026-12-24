//! The second paradise, through the glass. Spec 0133.
//!
//! **Somewhere else, and reached by walking.** Valhalla is the precedent: a
//! whole place built elsewhere in the world and arrived at on foot. The
//! glass room stands over the nook and its stair comes down into the nook,
//! so one piece of world cannot give that stair two bottoms. What is here is
//! a second copy of that room, on its own layer, whose stair goes down to a
//! shore instead.
//!
//! **On its own layer so that nothing of one place is in frame with the
//! other.** It was six hundred metres south for that, and spec 0134 made it
//! a fourth coordinate instead: the two stand on the same three and are
//! nowhere near each other all the same. Not for the sky's sake either:
//! `Scene::backdrop` hangs the sky off the eye rather than standing it in
//! the world, so this place's own daylight is a colour drawn while you are
//! here. What the separation is for is that nothing of the building is on
//! this horizon and nothing of this is on the building's, which is the
//! whole of what spec 0055 made one sky to protect.

use blitzkit::collision::Aabb;
use glam::{vec2, vec3, Vec2, Vec3};

/// How wide the water is, and how deep you stand in it.
///
/// **Thirty-five, which is twenty seconds.** `SPEED` is 4.2 and
/// `spa::WADE` is 0.42 of it, so wading is 1.76 a second. Twice the hall's
/// 19 and a third of the bridge's 100: long enough to be a passage, short
/// enough that the walk back is not a toll, and you walk back every time you
/// leave. Spec 0133.
pub const ACROSS: f32 = 35.0;

/// How far the water and the ground run either side of the way over, so
/// that it reads as a crossing rather than a corridor.
pub const BROAD: f32 = 150.0;

/// How far under the shore the water's bed lies, and how far under its own
/// surface.
///
/// **Shin deep.** `spa::wading` asks only that your feet are under the
/// surface, so any depth wades. This one is shallow because a garden you can
/// see the whole way is the point, and water you would have to swim is water
/// you look at instead of cross.
pub const DEEP: f32 = 0.34;

/// How far the shore runs from the stair's foot to the water's edge, and the
/// same on the far side before the garden starts.
pub const SHORE: f32 = 6.0;

/// Where the middle of the whole place is: the water's middle, on the line
/// you walk in on.
pub fn at(reaches: f32) -> Vec3 {
    let foot = placing(reaches).of(crate::glass::stair_foot(reaches));

    // out from the stair's foot by the near shore and half the water, which
    // is what puts `shores`' near edge under that foot. It was a constant
    // six hundred metres south; a layer has no south, so this is where the
    // stair the turn leaves you at comes down.
    vec3(foot.x, 0.0, foot.z - SHORE - ACROSS * 0.5)
}

/// How far under the walking plane the sand lies.
///
/// Said once because the ball of sand and the patch that holds you up are
/// two accounts of one surface, and a ball drawn a hair under the box you
/// stand on is a floor you can see through.
pub const SAND_DOWN: f32 = DEEP + 0.4;

/// The most any piece of this place's ground may stand clear of the ball
/// it is laid on.
///
/// **Five centimetres, which is about the fault and not about the
/// world.** `world::paving` works the piece size out from this and the
/// radius, so the day the world changes size the shores are still cut to
/// something you cannot see. The number it replaced was 0.88 of a metre:
/// the near shore is 150 across and was laid as one box, tangent at its
/// middle and hanging that far over the sand at each end, and the far one
/// is 150 by 75 and hung by 1.10.
///
/// What that looked like is a beach tilting out of the ground. The sand
/// stands 0.74 proud of the ball here on purpose, per [`SAND_DOWN`], and
/// a step of a constant 0.74 reads as a raised beach; one that runs from
/// 0.74 at the middle to 1.63 at the corners reads as a card standing on
/// a sphere. Jake: *we do tricks but we don't take cheap fixes.* Bedding
/// the slab halves that number and leaves the shape, so the slab is cut
/// instead.
pub const SEAM_MOST: f32 = 0.05;

/// The piece of ground you are standing on, as what holds you up.
///
/// **A patch and not a slab, since the ground became the ball.** It was
/// three hundred metres across and followed the eye, which was right under
/// a plane and absurd under a ball 3183 metres in radius: its corners
/// stood seven metres clear of the sand that is actually drawn, so you
/// walked out over the water on nothing. `field::patch_at` is the same
/// answer for the same reason and this is its shape, at this place's own
/// depth and without the relief, the sand here being a plain ball.
///
/// [`crate::field::PATCH`] for how big, because twelve metres is a number
/// about a body and a step probe rather than about which world you are in,
/// and two of it would drift.
pub fn patch(at_: Vec3) -> blitzkit::collision::Obb {
    let up = crate::world::up_at(at_);
    let top = crate::world::radius() - SAND_DOWN;
    let middle = crate::world::middle() + up * (top - crate::room::THICK * 0.5);

    blitzkit::collision::Obb::new(
        middle,
        crate::world::stands_at(middle),
        vec3(crate::field::PATCH, crate::room::THICK, crate::field::PATCH) * 0.5,
    )
}

/// A flat box drawn where it lies on the ball.
///
/// **Off [`crate::world::laid`], which is the same box as what stops you
/// there.** Spec 0136's rule is that everything outdoors leans with the
/// ground under it, and this place was drawn square on a plan while the
/// world round it curved. Deriving the drawn transform from the collider
/// rather than writing the arithmetic twice is the only way the two stay
/// the same box: they are one question and the day they are two, the
/// shore you see and the shore you stand on come apart.
pub fn lying_at(piece: &Aabb) -> blitzkit::mesh::Transform {
    let stood = crate::world::laid(piece);

    blitzkit::mesh::Transform::at(stood.at)
        .with_rotation(stood.turn)
        .with_scale(stood.half * 2.0)
}

/// The near shore, where the stair comes down, and the far one the garden
/// stands on. Each as its own slab.
pub fn shores(reaches: f32) -> (Aabb, Aabb) {
    let middle = at(reaches);
    let half = BROAD * 0.5;
    let edge = ACROSS * 0.5;

    // **The near one is the far side of the water, in z.** The room is
    // turned end for end, per `glass::Placed`, which puts its stairwell at
    // the low-z end of it whatever you spin it about; you come down that
    // stair walking the way you already faced, which is -z. So the shore
    // you land on is beyond the water in +z and the garden is short of it,
    // and the whole place reads in the direction you are already going.
    (
        Aabb::new(
            vec3(middle.x - half, -DEEP, middle.z + edge),
            vec3(middle.x + half, 0.0, middle.z + edge + SHORE),
        ),
        Aabb::new(
            vec3(middle.x - half, -DEEP, middle.z - edge - half),
            vec3(middle.x + half, 0.0, middle.z - edge),
        ),
    )
}

/// The same two shores, each cut into pieces that lie on the ball.
///
/// **One account of the cut, because the shore you see and the shore you
/// stand on are one question.** That is [`lying_at`]'s whole reason and
/// it survives being cut only if the pieces are cut once: [`lying`] reads
/// this for what stops you and [`draw`] reads it for what is drawn, so a
/// change to how finely the sand is laid cannot move one without the
/// other.
/// Any piece of this place's ground, cut to the curve.
///
/// **So that [`SEAM_MOST`] is named once.** Five places ask for this cut:
/// the two shores, the bed, the wet strips and the colonnade's steps. A
/// call that passed its own allowance would be a sixth account of how
/// finely this place's sand is laid, and the day they disagree one of
/// them is a shore drawn in six pieces and stopped in one.
pub fn cut(piece: &Aabb) -> Vec<Aabb> {
    crate::world::paving(piece, SEAM_MOST)
}

pub fn paved_shores(reaches: f32) -> [Vec<Aabb>; 2] {
    let (near, far) = shores(reaches);

    [cut(&near), cut(&far)]
}

/// The stones lying in the bed: how far apart the lattice they are
/// placed on is, how many of its cells hold one, and how far out they
/// are drawn at all.
///
/// **Forty metres, because past that there is nothing to see them
/// through.** A surface you look along gives back the sky rather than
/// what is under it, per engine spec 0159, so a stone at the far end of
/// the crossing is under a mirror. Drawn there it would be a hundred
/// instances a frame nobody can see.
pub const STONES_APART: f32 = 2.2;
pub const STONES_IN: f32 = 0.55;
pub const STONES_REACH: f32 = 40.0;
pub const STONE_LEAST: f32 = 0.12;
pub const STONE_MOST: f32 = 0.46;

/// What is lying in the bed near enough to be worth drawing: where each
/// stone is, how big, which way round, and which of the three cuts it
/// is.
///
/// **A lattice round the eye and not a list**, which is [`groves`]'s
/// argument: the crossing is 150 metres by 35 and a list long enough to
/// cover it is a list mostly out of sight. The cell decides the stone,
/// so walking back and forth finds the same stones where they were.
pub fn stones(reaches: f32, eye: Vec3) -> Vec<(Vec3, Vec3, f32, usize)> {
    let bed = bed(reaches);
    let steps = (STONES_REACH / STONES_APART).ceil() as i32;
    let from = (
        (eye.x / STONES_APART).round() as i32,
        (eye.z / STONES_APART).round() as i32,
    );
    let mut out = Vec::new();

    for down in -steps..=steps {
        for along in -steps..=steps {
            let cell = (from.0 + along, from.1 + down);
            let mut rolls = crate::field::Rolls::of(cell, 0x51D3_C40B);

            if rolls.next() > STONES_IN {
                continue;
            }

            let at = vec3(
                (cell.0 as f32 + (rolls.next() - 0.5) * 0.9) * STONES_APART,
                bed.max.y,
                (cell.1 as f32 + (rolls.next() - 0.5) * 0.9) * STONES_APART,
            );

            // in the water and near enough to be looked through
            if at.x < bed.min.x
                || at.x > bed.max.x
                || at.z < bed.min.z
                || at.z > bed.max.z
                || (at.x - eye.x).hypot(at.z - eye.z) > STONES_REACH
            {
                continue;
            }

            // **Flatter than they are wide**, which is what a stone the
            // water has been over for a while is. A boulder's own
            // proportions put a third of a metre of rock in a third of a
            // metre of water and the crossing came out cobbled.
            let wide = STONE_LEAST + rolls.next() * (STONE_MOST - STONE_LEAST);
            let size = vec3(
                wide,
                wide * (0.34 + rolls.next() * 0.22),
                wide * (0.75 + rolls.next() * 0.45),
            );

            out.push((
                at,
                size,
                rolls.next() * std::f32::consts::TAU,
                (rolls.next() * 3.0) as usize % 3,
            ));
        }
    }

    out
}

/// The bed under the water, which is what holds you up while you wade.
pub fn bed(reaches: f32) -> Aabb {
    let middle = at(reaches);
    let half = BROAD * 0.5;
    let edge = ACROSS * 0.5;

    Aabb::new(
        vec3(middle.x - half, -DEEP - 0.4, middle.z - edge),
        vec3(middle.x + half, -DEEP, middle.z + edge),
    )
}

/// The water's own surface: where it is and how big, as a middle and a size
/// across.
pub fn water(reaches: f32) -> (Vec3, Vec2) {
    let middle = at(reaches);

    (vec3(middle.x, 0.0, middle.z), vec2(BROAD, ACROSS))
}

/// Whether your feet are in it, which is what slows you to a wade.
///
/// **The baths' own question, asked of this water.** `spa::wading` reads the
/// pool's own middle and size; this reads these. One account of what wading
/// is and two places that are waded.
pub fn wading(reaches: f32, at_: Vec3) -> bool {
    let (middle, size) = water(reaches);

    (at_.x - middle.x).abs() <= size.x * 0.5
        && (at_.z - middle.z).abs() <= size.y * 0.5
        && at_.y < middle.y - 0.05
}

/// Everything solid here: the two shores, the bed between them, and the
/// copy of the glass room standing over the near one.
///
/// **The room's own boxes, moved.** Every one of them is `glass::solid`'s,
/// offset by [`room_off`], so the two rooms cannot come apart: a tread added
/// to that stair is a tread on this one. A second account of a room that is
/// meant to be the same room is the fault this building has written down
/// under a dozen names.
/// The copy of the glass room, as what stops you.
///
/// **Its own list because a building is not a thing lying on the ground.**
/// Spec 0136's rule, which the field states: the building stands on the
/// tangent patch under it so its boxes are upright and always will be,
/// and everything outdoors leans with the ground. [`stops`] is where that
/// division is spent; this is the square half of it.
///
/// **The room's own boxes, moved.** Every one of them is `glass::solid`'s,
/// put through [`placing`], so the two rooms cannot come apart: a tread
/// added to that stair is a tread on this one.
pub fn room(reaches: f32) -> Vec<Aabb> {
    let place = placing(reaches);
    let mut out: Vec<Aabb> = crate::glass::solid(reaches)
        .into_iter()
        .map(|box_| place.box_of(box_))
        .collect();

    // **And the lid over it, per spec 0265.** Jake, 2026-12-11, on a clip:
    // *in fly mode i can go through ceilings which should be impenetrable
    // except in god mode.* `glass::solid` is the walls, and the lid is its
    // own function because the arcade's side collides it through
    // `room::lids` and this side never asked for it: flown straight up
    // from the middle of this room, a body rose 168 metres and left the
    // building, where the same flight on the arcade's layer rises 1.9 and
    // stops.
    out.push(place.box_of(crate::glass::lid(reaches)));

    // and the walls this wing has no neighbours to borrow, which are
    // drawn here and so stand here: what you see and what stops you come
    // off one list or they come apart
    out.extend(
        crate::glass::borrowed_walls(reaches)
            .into_iter()
            .map(|box_| place.box_of(box_)),
    );

    out
}

/// What actually stops you out here, which is [`solid`] stood on the ball.
///
/// **Because this place is on the ball now and its boxes are not.** Spec
/// 0195 made the world round and the field went with it; this place stayed
/// a flat plan drawn in the same coordinates, and its ground was a slab
/// three hundred metres across that followed you. From four hundred metres
/// up that slab is a rectangle with a ring of hills round it: Jake,
/// 2026-12-22, *what is this ring of solid grey and brown rectangle.*
///
/// Two kinds, per spec 0136. What lies on the ground leans with it, which
/// is `world::laid`, and that is the shores, the bed, the house and the
/// colonnade. The room is a building and stays square, for the reason the
/// arcade's own does. The ground under your feet is [`patch`], which is
/// the twelve metres of it you are actually standing on.
pub fn stops(reaches: f32, at_: Vec3) -> Vec<blitzkit::collision::Obb> {
    let mut out: Vec<blitzkit::collision::Obb> =
        lying(reaches).iter().map(crate::world::laid).collect();

    out.push(patch(at_));
    out.extend(crate::walk::upright(&room(reaches)));

    out
}

pub fn lying(reaches: f32) -> Vec<Aabb> {
    // the sand in pieces, per [`paved_shores`]: one box 150 metres across
    // is tangent at its middle and stands 0.88 clear of the ball at its
    // ends, which is a beach tilting out of the ground
    let [near, far] = paved_shores(reaches);
    let mut out = near;

    out.extend(far);
    out.extend(cut(&bed(reaches)));

    // and spec 0334's house, which is the only thing out here you can
    // walk into rather than past, with its porch
    out.extend(walls(reaches));
    out.extend(porch_blocks(reaches));
    out.extend(porch_posts(reaches).iter().map(|foot| {
        Aabb::from_center_size(
            *foot + Vec3::Y * (PORCH_TALL * 0.5),
            vec3(PORCH_POST, PORCH_TALL, PORCH_POST),
        )
    }));

    // **And the colonnade, which you could walk through.** It was drawn and
    // not stood: fifteen columns you passed straight into, which is the one
    // fault that cannot be argued as a first build. The steps are here too,
    // because a platform you do not step up onto is a painting of one.
    //
    // The architrave is five metres up with nothing here that climbs, so it
    // is in this list for the same reason the walls are: what you see and
    // what stops you come off one list or they come apart.
    // **And the steps, cut the same way.** They are 69 metres long and
    // stood 0.199 clear of the ball at their ends, which is the first
    // step's rise running from 0.26 at the middle of the colonnade to
    // 0.46 at each end of it, past `walk::STEP`. The cut falls along the
    // run and not across it, the depth being inside one piece's reach
    // already, so each piece carries all three steps at full depth and
    // the nosings stay continuous: neighbours are tangent at their own
    // middles and so meet at the same height where they share an edge.
    out.extend(stylobate(reaches).iter().flat_map(cut));
    out.extend(architraves(reaches));

    let wide = COLUMN_WIDE + BASE_OUT * 2.0;

    for (n, (stood, upright)) in columns(reaches).into_iter().enumerate() {
        out.push(Aabb::from_center_size(
            stood + Vec3::Y * BASE_TALL * 0.5,
            vec3(wide, BASE_TALL, wide),
        ));

        match upright {
            true => out.push(Aabb::from_center_size(
                stood + Vec3::Y * (COLUMN_TALL * 0.5 + BASE_TALL * 0.5),
                vec3(COLUMN_WIDE, COLUMN_TALL - BASE_TALL, COLUMN_WIDE),
            )),
            false => out.extend(drums(stood, n)),
        }
    }

    out
}

/// Where you stand when you come through the glass, which is the copy of
/// spec 0064's room this place keeps.
///
/// **The same room, offset.** Every number in it is `glass`'s own, moved by
/// the distance between the two places, so a change to that room is a change
/// to this one and there is no second account of it to drift.
pub fn placing(reaches: f32) -> crate::glass::Placed {
    let room = crate::glass::inside(reaches);
    let middle = room.center();

    // **Half a turn about the room's own middle, and no distance at all.**
    // It carried a shift of 580 metres, which is what put this place six
    // hundred metres south of the building; on its own layer, per spec
    // 0134, it stands exactly where spec 0064's room stands. Twice the axis
    // rather than a distance, per `glass::Placed`, so `of` is a reflection
    // and its own inverse.
    //
    // The turn is still here and still earns its place: it is what puts the
    // copy's stairwell at the end you are already looking at, so nothing
    // rotates when you come through.
    crate::glass::Placed {
        turned: true,
        shift: vec3(middle.x * 2.0, 0.0, middle.z * 2.0),
    }
}

/// How near the sphere's middle you have to be for it to be the thing you
/// are at, and how far off your line it may be and still be what you are
/// looking into.
///
/// **A pace and a half, because the plinth decides it.** You are held 0.90
/// out from the axis, so anything tighter can never be reached and anything
/// much looser would catch you crossing the room.
pub const AT_IT: f32 = 1.35;

/// Which way the glass takes you from here, if you are at a sphere at all.
///
/// `Some((off, middle))` is the move that puts you in the other room and
/// the middle of the sphere you are looking into: the building's sphere
/// hands you [`room_off`] and this one hands you its negative, so the door
/// works both ways and neither end needs to know which it is. `None` is
/// everywhere else in both buildings.
///
/// The middle comes back with it because the caller has to ask whether you
/// are getting any closer to that glass, and working out which of the two
/// you matched a second time is two accounts of one answer.
///
/// **The sphere of the room you are standing in, and not both of them.**
/// This read both, on the reasoning that your own position says which room
/// you are in and a flag would be a second account of it. The position does
/// not say: the two spheres stand 4.2 apart inside one room, so you can walk
/// from either to the other without the room changing under you, and the
/// layer is the only thing that knows which is yours.
///
/// It cost a loop nobody could get out of. `placing` is a reflection, so
/// crossing leaves you the same distance from the far room's sphere that you
/// had to the near one, facing the one you came from with nothing in
/// between. Walking on means walking at it. Twenty seconds of holding
/// forward crossed thirteen times, between z -16.301 and -12.885, and the
/// stairwell at the end of that room is on the far side of a sphere that is
/// not yours.
///
/// Jake, off his own run: after landing in elysium and starting down the
/// stairs im transported back through the ball again.
///
/// It closes a second hole of the same shape. Only your own layer's sphere
/// is drawn, so the other was a crossing you could walk into at a piece of
/// empty air.
///
/// **Looking into it, and not merely near it.** The ray has to pass through
/// the glass, which is what makes it the thing you are doing rather than the
/// thing you walked past. Spec 0133.
pub fn through(
    reaches: f32,
    layer: crate::layers::Layer,
    from: Vec3,
    facing: Vec3,
) -> Option<Vec3> {
    let (here, radius) = crate::glass::ball(reaches);

    // spec 0064's exhibit is the arcade's, and `placing` says where the copy
    // of it stands. Asked of the layer rather than listed here, so a third
    // world would be a line in `layers` and not a second list.
    let middle = match layer == crate::layers::ARCADE {
        true => here,
        false => placing(reaches).of(here),
    };

    if from.distance(middle) > radius + AT_IT {
        return None;
    }

    // the ray's nearest approach to the middle, which is inside the
    // glass when you are looking into it
    let to = middle - from;
    let along = to.dot(facing);

    if along <= 0.0 {
        return None;
    }

    match (to - facing * along).length() <= radius {
        true => Some(middle),
        false => None,
    }
}

/// How long pushing into the glass takes to carry you through, in seconds,
/// and what the ball's index winds to on the way.
///
/// **Nothing is held down for it.** Walking into the glass starts it and it
/// finishes on its own: no leaning, nothing to keep up and nothing to fail
/// at. Jake, having tried two versions that asked him to hold: i don't
/// think leaning is a mechanism that works, if i walk at it without
/// stopping the transition should happen without delay.
///
/// So this is how long the room takes to fold away once you have walked
/// into it, and not how long you have to keep at it. His log has the first
/// version climbing to 0.89 and falling away, which is what leaning on
/// something that does not give gets you.
///
/// `glass::INDEX` is -1, which engine spec 0098 draws as a mirror; a
/// positive index bends what is behind it instead. Winding from one to the
/// other is the room letting go of its own reflection and swallowing what
/// is in front of it, which is the nearest thing in this engine to a hole
/// opening, and it costs no pass, no target and no shader.
///
/// **Half the crossing and not all of it.** Per [`fold`], the arc runs
/// nought to two: this is what each half takes, so walking into the glass
/// and standing in the far room with it square again is twice this.
pub const THROUGH: f32 = 0.7;

pub const SWALLOWS: f32 = 2.4;

/// What the ball's index is, a share `through` of the way into the
/// crossing.
///
/// Eased so the first part of the push does little and the last of it does
/// most: leaning on glass that gives way at once is a door, and this is
/// meant to read as something resisting and then not.
///
/// **Squared and not cubed.** A cube spends the first two thirds of the
/// crossing doing almost nothing, and with the fold now starting the
/// moment you walk at the glass rather than when the plinth stops you,
/// that dead stretch is the whole of what you see first.
pub fn bending(through: f32) -> f32 {
    let eased = through.clamp(0.0, 1.0).powi(2);

    crate::glass::INDEX + (SWALLOWS - crate::glass::INDEX) * eased
}

/// Where in the fold a crossing stands, given how far it has run.
///
/// **The crossing is an arc and not a ramp.** It ran nought to one and the
/// move happened at the end of it, so the room you left folded up over
/// most of a second and the room you arrived in was simply there, square
/// and unbent. Jake, on his own run: the room i move into snaps into
/// place, not a good transition, a sense of space warping.
///
/// So it runs nought to two. One is the top, where the move happens and
/// the glass has closed over you; the second half is the same fold read
/// backwards, with the copy's own ball in front of you at full size
/// shrinking back onto its plinth while the half turn swings the stair
/// into view. What you see is one gesture that carries you through, and
/// not a wind-up and a cut.
pub fn fold(through: f32) -> f32 {
    if through <= 1.0 {
        through.max(0.0)
    } else {
        (2.0 - through).max(0.0)
    }
}

/// How much wider the ball is drawn, a share `through` of the way across.
///
/// **The bend alone is not being swallowed.** Winding the index bows the
/// room and fringes it, which is a lens doing lens things: Jake, watching
/// his own run, no wormhole or blackhole like visual transformation. What
/// a hole does is take you in, so the ball grows until it is around you.
///
/// **Stopped just short of closing over you.** At 4.5 the sphere passed
/// the eye with a quarter of the crossing still to run, and inside it its
/// far side is wound away and culled: the last stills of that fold were a
/// flat brown frame with the room gone out of it. Three is the width at
/// which the bent room wraps the whole view and the glass is still in
/// front of you, which is the picture the fold should end on.
pub const SWELLS: f32 = 3.0;

/// How far the glass has stopped letting the room through, a share of the
/// way across the fold.
///
/// **The hole is the glass going out, and not a ball inside it.** The
/// first go at this pushed an opaque black sphere at the ball's own
/// middle. Concentric and smaller, the lens's own surface is nearer the
/// eye and hides it; bigger, it covers the bending it was meant to be the
/// middle of. Either way it is a sphere in front of a sphere.
///
/// So the glass itself darkens. The room goes on being bent and wrapped
/// round you by the index and the swell, and then the thing doing the
/// bending stops passing any of it: a bright bent rim closing on a middle
/// with nothing in it, which is what Jake asked for when he said rotation
/// is an interesting transition, but not space warping that evokes the
/// feeling of a blackhole or a wormhole.
///
/// **Cubed, so it goes out last.** The lens grows on a square. Straight,
/// the dark ran ahead of the glass and the first half of the crossing was
/// black before anything had bent.
pub fn darkens(fold: f32) -> f32 {
    (fold / taken()).clamp(0.0, 1.0).powi(5)
}

/// The fold by which it is black, which is the fold at which it starts
/// bending hard enough to gather the room into an image.
///
/// **Because a lens that is not black yet is a window.** `darkens` ran the
/// whole fold, so at 0.95 the glass was bending at 2.07 and still a seventh
/// transparent, and what a bend like that does is collect the room behind it
/// into a bright picture inside the sphere: the lamps and the colonnade,
/// legible, a tenth of a second before the room swaps.
///
/// Jake, off his own run: now there's a flash of the originating room on
/// other side of the ball before it gets swapped.
///
/// **And the fifth power rather than the third, which is what ending the
/// fold here costs.** Cubed over a fold that stops at 0.767 the glass is
/// 0.28 gone at the halfway mark, where cubing the whole fold had it at
/// 0.125, and `the_glass_is_itself_until_you_walk_into_it` refuses that for
/// its own reason: a glass half gone by the middle never shows the bending
/// it is the middle of. The fifth power puts that midpoint back at 0.118.
/// Solved for rather than tried, which is `ln 0.125 / ln (0.5 / taken)`.
///
/// Derived off [`bending`] rather than written down, because it is the same
/// moment read from the other side and two numbers for one moment come
/// apart. Lowering [`SWALLOWS`] was the other way and is worse: it is not
/// the bending that shows the room, it is the glass being clear while it
/// bends, and a gentler lens just leaves a mirror ball reflecting the place
/// you are leaving.
pub fn taken() -> f32 {
    ((1.0 - crate::glass::INDEX) / (SWALLOWS - crate::glass::INDEX)).sqrt()
}

/// How far the whole frame is covered, a share `through` of the way across
/// the crossing.
///
/// **Because the hole is in front of you and the turn is not.** The glass
/// darkening is the hole, and it covers whatever the ball covers; the half
/// turn at the top of the arc needs the frame itself covered, or you watch
/// the room swing. Jake, having watched it: after the sphere animation
/// there's still a rotation towards the stairs on the other side, they
/// should already be there.
///
/// The sixth power of the fold on the way in, so this is nothing for most
/// of the approach and the hole does the work, and seals only at the last
/// of it. Over [`SHUTS`] rather than over the whole fold, so that the swap
/// is in the dark whatever frame it lands on.
///
/// **And straight on the way out, which is the only gesture that half
/// has.** It was the one curve read backwards, and read backwards a sixth
/// power is a curve that is already gone: the black lifted inside two
/// tenths of a second and the remaining half second was a room standing
/// still. Jake, on that: it does still feel a bit binary, like there's a
/// warping effect but i land in the same room before it snaps to the next
/// one.
///
/// The swell and the bend carry the way in, and neither of them carries
/// the way out, because the sphere you came out of is behind your head:
/// facing the stair it is at -0.997 of your look, so the whole unwind is
/// drawn where you cannot see it. That leaves this. Straight, it is a room
/// arriving over the length of the half rather than a cut at the start of
/// it.
///
/// **Written on the fold and not on [`darkens`], which is what it used to
/// be.** It was that one squared, and that one was the fold cubed, so this
/// is the curve it has always computed. What broke the composition is
/// `darkens` saturating at [`taken`]: carried through, the whole frame
/// would go black there and stay black for a third of a second, which is a
/// blackout rather than a fold. The glass is the thing that had to shut
/// sooner; the frame did not.
pub fn seals(through: f32) -> f32 {
    let shut = (fold(through) / SHUTS).clamp(0.0, 1.0);

    match through <= 1.0 {
        true => shut.powi(6),
        false => shut,
    }
}

/// The slowest frame this will still hide a swap through.
///
/// Twenty, which is slower than anything this building has ever drawn at and
/// is the point: the cost of being generous here is a few hundredths of a
/// second more black, and the cost of being tight is the fault below coming
/// back on whichever machine is having a bad second.
const SLOWEST: f32 = 20.0;

/// How near the top of the arc the frame is wholly black by.
///
/// **Because the swap lands on a frame and not on a number.** It fires the
/// first frame `going_through` is past one, which can be anywhere inside a
/// step of `dt / THROUGH`, and [`fold`] reads back down from there. At sixty
/// frames a second the swap can land at fold 0.976 and at thirty at 0.952,
/// where the frame was 0.87 and 0.75 covered: the rest of it is the room you
/// are leaving, held for the frame before the other one arrives.
///
/// Jake, off his own run: still a little bit of the origin room before the
/// destination lands.
///
/// **And the test for this could not see it.** `the_room_swaps_behind_the
/// _black` drives sixty frames a second, and [`THROUGH`] is 0.7 of a second,
/// which is forty-two of them exactly: its arc lands on 1.000 every time and
/// the overshoot it is meant to catch never happens. A number that divides
/// is the worst kind of fixture.
///
/// Solved off [`SLOWEST`] rather than tried, so widening what this covers is
/// one number and not two.
pub const SHUTS: f32 = 1.0 - (1.0 / SLOWEST) / THROUGH;

/// The multiplier itself, squared like [`bending`] so the two move
/// together and the growing is the same gesture as the bending.
pub fn swelling(through: f32) -> f32 {
    1.0 + (SWELLS - 1.0) * through.clamp(0.0, 1.0).powi(2)
}

/// The hour this place keeps.
///
/// **An evening, and the building's clock does not carry it off.** The
/// building runs a day in `sky::DAY`, twenty seconds, and whatever hour you
/// arrive at is whatever hour it is. Here it is an evening whatever time
/// you come, which is half of what makes this somewhere else: spec 0133
/// wants three differences visible in the first frame and this is the one
/// you cannot miss.
///
/// **It wanders now rather than standing still**, per `WANDERS`. Held
/// exactly it made the sky a painted backdrop. Let off the leash it is a
/// beach by midday and gone by midnight, which is what the two faults
/// below were about.
///
/// **An hour, not a `since`.** `sky::hour` is a `since` divided by the
/// day and offset by `sky::OPENS_AT`, so the two are not the same number
/// and `sky::when` is the one function that turns this one into the
/// other. Written as a `since` instead, this read 0.95 of a day, which is
/// the small hours: Elysium was lit by nothing at all and the first three
/// faults reported off it were a dark sky, flat grey water and an unlit
/// room, all of them this. Dividing by `DAY` was wrong a second way, since
/// a run under `--film` or `--shot` sets its own day length.
///
/// **0.47, which is the sun on the horizon.** Spec 0334. It was 0.17,
/// a morning well up with shadows still long enough to have a
/// direction, which is a good hour and the wrong one: Jake, on the
/// sand, *it kind of just looks like a beach*, and sand under a bright
/// sky with ruins in the distance is a coast with ruins on it.
///
/// The hour is the accurate fix as well as the cheap one. Virgil's
/// Elysium is lit by a wider air clothed in purple light, and the souls
/// in it know their own sun and their own stars: a sun of its own is a
/// fact about the place, not a grade laid over it. At 0.47 the horizon
/// goes orange under violet, the sand takes the warmth, and the
/// colonnade across the water recedes into it.
///
/// **Low and not down.** `sky::sun_up` is a plain sine of the hour,
/// nought at 0.0, highest at 0.25 and nought again at 0.5. 0.44 is
/// still an afternoon and 0.49 has no light left in it to walk by.
///
/// The sun crosses in x and the walk runs in z, so this is sidelight
/// down the whole length of it: the water on your left, the sun going
/// down on your right, and shadows lying across the way you are going
/// rather than pointing along it.
pub const EVENING: f32 = 0.47;

/// And the weather, which is the other half of holding an hour.
///
/// **An hour pinned with the weather left running is half a pin.** The hour
/// here is the layer's and the building's clock does not move it, which is
/// what `the_hour_is_the_layers_and_not_the_buildings` holds. The weather
/// was not: `sky::which_sky` reads whichever day the building is on, so
/// morning here was a clear morning, or an overcast one, or a storm,
/// depending on nothing anybody here can see. Jake, looking at the near
/// shore under a black streaked deck: *elysium looks really bare.*
///
/// A place that is in daylight and stays an evening is one moment, and one
/// moment with the weather running through it is not one moment.
///
/// Fair, and it was clear until 2026-12-22. This spec's own words for the
/// place are a second paradise in daylight, and the three things that have
/// to differ in the first frame are the hour, the emptiness and the water.
/// None of those survives a storm, and clear kept all three.
///
/// **What clear does not have is any cloud at all.** Its `cover` is 0.0, so
/// the decks are cut away to nothing and there is nothing up there to go
/// anywhere: Jake, 2026-12-22, *in elysium the sky doesn't seem to move,
/// clouds sun and moon are static.* Measured at that spot, twenty seconds
/// apart, the worst-moving pixel in a clear sky changes by 3 parts in 255,
/// which is nothing. Fair is 84, and nearly a fifth of the sky moves by
/// more than 12 in the same twenty seconds.
///
/// Fair and not overcast or storm, which are the lid and the thing that
/// made this place look bare. At 0.60 it is a sky with weather crossing it
/// and the colonnade and the water still the first things you see.
pub const SKY: &str = "fair";

/// The moment this place wanders about: that hour, under that sky.
///
/// `sky::under` walks a fortnight for the first day whose weather at the
/// hour is this one, which is what every picture test in the building
/// already does to get a sky it can hold against a file. Falling back on
/// the plain hour rather than panicking, because a sky that never comes
/// round in fourteen days is a thing to fix in `SKIES` and not a reason for
/// the place to stop existing.
pub fn moment() -> f32 {
    crate::sky::under_where(EVENING, SKY, moon_is_up)
        .or_else(|| crate::sky::under(EVENING, SKY))
        .unwrap_or_else(|| crate::sky::when(EVENING))
}

/// Whether the moon is over the land here the whole way across the band.
///
/// **Which day this is decides where the moon stands**, and nothing ties
/// the moon's round to the roll that picks a day's weather. Asking for a
/// clear evening landed on day 16, which had the moon just over the
/// horizon; asking for a fair one on 2026-12-22 landed on day 0, which has
/// it half the sky under the land, and the moon went out of a place it had
/// always been in. Jake: *the moon used to be in the sky here.*
///
/// Both ends of the wander as well as the middle, since a moon that sets
/// partway through the drift is the same fault arriving slower. The band
/// is [`WANDERS`]'s own, not a second copy of it.
///
/// From the place's middle at reaches nought, and the reaches are not
/// passed in. They move this shore by metres on a world 1340 kilometres
/// round, which is nothing to a horizon.
fn moon_is_up(middle: f32) -> bool {
    let eye = at(0.0);
    let half = WANDERS * crate::sky::day();

    [middle - half, middle, middle + half]
        .iter()
        .all(|&since| crate::moon::showing(since, eye) > 0.0)
}

/// How far the hour wanders either side of [`EVENING`], and how long it
/// takes to cross from one edge of that to the other.
///
/// **Because a sky with nothing moving in it is a painted backdrop.** The
/// hour here was one number and stayed there, which gave the place its own
/// daylight and cost it every sign of being a live sky: Jake, 2026-12-22,
/// *in elysium the sky doesn't seem to move, clouds sun and moon are
/// static.*
///
/// **A band and not the whole day.** Rendered across six hours, the evening
/// is the frame the place was built for and the rest undoes it: at 0.20 and
/// 0.30 the sand and the ruins read as a coast, which is spec 0334's own
/// fault coming back, and past 0.65 there is nothing to see but a little
/// moonlight on the water.
///
/// **Two hundredths, which is what `sky::sun_up` leaves.** The sun has to
/// stay between 0.05 and 0.35 of the way up, which is the evening spec 0334
/// asks for, and that is the hours 0.4432 to 0.4920. [`EVENING`] sits
/// almost in the middle of that and the nearer edge is 0.022 off it, so
/// this is that with the rounding left over. Three hundredths was tried
/// first and put the sun at 0.368 at the early end, which is an afternoon.
/// `the_sun_over_elysium_is_low_and_is_up_the_whole_way_across` asks
/// `sun_up` rather than asking these two numbers to agree with each other.
///
/// **Half an hour across, because the building's day is twenty seconds.**
/// At the building's rate this band takes four fifths of a second, which is
/// not drift, it is a flicker. Half an hour means the sun's own motion is
/// not something you can catch happening, which is also true of the sun.
/// What you see moving is the cloud, which crosses on its own clock.
pub const WANDERS: f32 = 0.02;
pub const CROSSES_IN: f32 = 1800.0;

/// The moment here, `seconds` into a run.
///
/// **A triangle and not a sine**, so the hour crosses at one rate and never
/// slows to a stop at the turn. A sine spends its longest near the edges,
/// which is the stillness this is for.
///
/// Measured off [`moment`] rather than off [`EVENING`], so the wander stays
/// inside the one clear day that `sky::under` walked a fortnight to find.
/// Written off the hour instead, the weather would be whatever the building
/// was having.
pub fn drifting(seconds: f32) -> f32 {
    let through = (seconds / CROSSES_IN).rem_euclid(2.0);
    let there = if through <= 1.0 {
        through
    } else {
        2.0 - through
    };

    moment() + (there - 0.5) * 2.0 * WANDERS * crate::sky::day()
}

/// How tall the wheat stands, and how wide one stand of it is.
///
/// **To the hands and not to the chest.** Spec 0334. The shot this comes
/// from is a hand going through the heads of it, so the heads are at the
/// height of a hand: the eye here is 1.6 up and this is 1.05, which
/// leaves you looking over it at the water and the colonnade and walking
/// through it at the same time. Chest high is a crop you cannot see out
/// of, and this place is about seeing out.
pub const WHEAT_TALL: f32 = 1.05;
pub const WHEAT_WIDE: f32 = 0.45;

/// How many stands of it to a cell of ground, and how far out they grow.
///
/// **A hundred and ten, which is a crop rather than a lawn.** A cell is
/// `field::CELL` square, 8 metres, so this is 1.7 to the square metre
/// against the field's own 0.47 for tufts of grass. Grass at that spacing
/// reads as a meadow with ground showing through, which is what a meadow
/// is; wheat with ground showing through is a failed crop.
///
/// **And thirty metres, which is further than the field grows cover.**
/// `field::COVER_REACH` is 22, where the thing beyond it is more grass
/// of the same colour and the join is nothing. Here the thing beyond it
/// is sand, so the join is a line between gold and grey, and the further
/// out it is the lower in the frame it sits.
pub const WHEAT_A_CELL: u32 = 170;
pub const WHEAT_REACH: f32 = 100.0;

/// How many pictures of it there are to stand about.
pub const EARS: usize = 4;

/// How far one stand's colour may fall either side of
/// [`crate::aim::ELYSIUM_WHEAT`].
///
/// **Because one tint over a hundred metres is a painted wall.** Every
/// stand took the same gold, and a mass of one colour with a level top
/// is a hedge whatever is drawn on it. Jake, on a picture from the
/// shore. A crop is the same plant over and over and it is never the
/// same colour twice: a stand further on, a stand in another stand's
/// shade, a stand that caught the summer differently.
///
/// A sixth either way, which is enough to break the mass up and not
/// enough to read as two crops.
pub const WHEAT_SHADES: f32 = 0.17;

/// Which way the wind blows, how far a stand leans at the top of a gust,
/// how fast the gust travels and how far apart the crests are.
///
/// **A crop moves or it is scenery.** The clouds breathe and the water
/// has its chop; the wheat stood dead still between them, and a still
/// crop is the one thing in this place that says it is a model. The lean
/// is 0.22 of a radian, which is thirteen degrees, and it is a lean of
/// the whole stand rather than a bend: a stalk 1.05 tall tipping thirteen
/// degrees moves its ear by 24 centimetres, and the ear is the whole of
/// what reads from standing height.
pub const WIND_FROM: f32 = 0.9;
pub const WIND_LEANS: f32 = 0.22;
pub const WIND_RUNS: f32 = 2.6;
pub const WIND_WAVE: f32 = 11.0;

/// Which way a gust runs, as a flat direction.
pub fn blowing() -> glam::Vec2 {
    glam::vec2(WIND_FROM.cos(), WIND_FROM.sin())
}

/// How far a stand at a spot leans at a moment.
///
/// **Two waves and a bias.** One wave is a crop marching in step, which
/// is a flag rather than a field, so a second runs at a third of the
/// length and a little slower and the two never line up for long. The
/// bias is wind: a crop under a steady breeze leans downwind and gusts
/// about that, rather than swinging evenly either side of upright.
pub fn gust(at: Vec3, since: f32) -> f32 {
    let way = blowing();
    let along = at.x * way.x + at.z * way.y;
    let turn = |wave: f32, runs: f32| (along - since * runs) * std::f32::consts::TAU / wave;

    WIND_LEANS
        * (0.62 * turn(WIND_WAVE, WIND_RUNS).sin()
            + 0.38 * turn(WIND_WAVE * 0.31, WIND_RUNS * 0.7).sin()
            + 0.45)
}

/// One stand of it: where it grows, which way it faces, how big it is and
/// how its own gold falls against the crop's.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub at: Vec3,
    pub turn: f32,
    pub size: f32,
    pub shade: f32,
}

/// Where the wheat is, as a place, a turn, a size and a shade apiece.
///
/// **Out of the cell's own numbers, like the field's cover.** Nothing is
/// kept: walk away and back and the same cell grows the same crop, which
/// is what lets this be grown round the eye rather than built once.
///
/// **A circle and not the ring of squares.** `field::cells_round` keeps a
/// cell whose middle is within a cell's width of the reach, so its corners
/// run out past it; without this the crop ends on a scalloped edge.
pub fn wheat(reaches: f32, eye: Vec3) -> Vec<Stand> {
    let mut out = Vec::new();

    for cell in crate::field::cells_round(eye, WHEAT_REACH) {
        let mut rolls = crate::field::Rolls::of(cell, 0x3A1D_5E7B);
        let middle = crate::field::middle_of(cell);
        let off = (middle.x - eye.x).hypot(middle.z - eye.z);

        for _ in 0..thinned(off) {
            let (along, down) = (rolls.next(), rolls.next());
            let at_ = vec3(
                (cell.0 as f32 + along) * crate::field::CELL,
                0.0,
                (cell.1 as f32 + down) * crate::field::CELL,
            );
            let turn = rolls.next() * std::f32::consts::TAU;
            let size = 0.74 + rolls.next() * 0.52;
            let shade = 1.0 + (rolls.next() - 0.5) * 2.0 * WHEAT_SHADES;

            if (at_.x - eye.x).hypot(at_.z - eye.z) > WHEAT_REACH || bare(reaches, at_) {
                continue;
            }

            out.push(Stand {
                at: at_,
                turn,
                size,
                shade,
            });
        }
    }

    out
}

/// How many stands a cell that far off gets.
///
/// **Because the whole crop at full thickness costs sixteen milliseconds
/// of a sixteen millisecond frame.** At [`WHEAT_REACH`] the far shore is
/// twenty thousand stands and all of them are built, turned and pushed
/// every frame; the card drew them in three. The work is the list and
/// not the drawing.
///
/// **Thinner and not smaller.** The other way to cut it is fewer stands
/// grown bigger, and the sum of that is a crop that swells as you walk
/// towards it. This keeps every stand the size it is and drops the ones
/// at the back, which is invisible for the reason [`ELYSIUM_FIELD`] was
/// written: the ground they stand on is the crop's own colour, so thinner
/// cover over it reads as the same field further off.
///
/// [`ELYSIUM_FIELD`]: crate::aim::ELYSIUM_FIELD
///
/// **And continuously, so nothing pops.** In steps, a cell crossing a
/// boundary gains forty stands at once, thirty metres out, which is a
/// patch of ground growing a crop while you watch. Falling a stand at a
/// time, the one that appears is one stand at the far end of the field.
pub fn thinned(off: f32) -> u32 {
    let share = (1.0 - (off - THICK_TO) / (WHEAT_REACH - THICK_TO)).clamp(THINNEST, 1.0);

    (WHEAT_A_CELL as f32 * share) as u32
}

/// How far out the crop is full, and what share of it is left at the end.
pub const THICK_TO: f32 = 18.0;
pub const THINNEST: f32 = 0.10;

/// Where it does not grow: the water, the building, and the ruin's steps.
///
/// **The water's own footprint and not a band across the world.** Written
/// as a strip in z it would be the crossing's width running out to the
/// horizon both ways, and past the shores' ends that is a bald lane
/// through dry ground with nothing in it to explain itself.
///
/// The wet sand each side is in: `WETTED` is the strip the waterline is
/// drawn on, and a stalk standing in it is wheat growing out of the surf.
pub fn bare(reaches: f32, at_: Vec3) -> bool {
    let (middle, size) = water(reaches);

    if (at_.x - middle.x).abs() < size.x * 0.5 && (at_.z - middle.z).abs() < size.y * 0.5 + WETTED {
        return true;
    }

    let over = |box_: &Aabb| {
        at_.x > box_.min.x && at_.x < box_.max.x && at_.z > box_.min.z && at_.z < box_.max.z
    };

    let place = placing(reaches);

    crate::glass::under(reaches)
        .iter()
        .map(|box_| place.box_of(*box_))
        .any(|box_| over(&box_))
        || stylobate(reaches).iter().any(over)
        // nor on spec 0334's lane, nor in the house at the end of it:
        // a crop growing up the middle of the way to a door is a way
        // nobody has walked
        || over(&lane(reaches))
        || over(&house(reaches))
        || over(&porch_ground(reaches))
}

/// The lane up to the house: where it runs, and how wide it is.
///
/// **Because a door at the end of nothing is a door in a field.** Spec
/// 0334's third piece is a way out, and a way out has to be seen to be
/// one from the other side of the water. A line of bare ground from the
/// waterline, through the colonnade, to a door, is the whole of what
/// says there is somewhere to walk to.
///
/// On the crossing's own middle, which is where the stair puts you down
/// and so is where you come out of the water.
pub const LANE_WIDE: f32 = 2.6;

/// Which line the lane, the trees and the house all stand on.
///
/// **Half a column off the crossing's middle, so the way runs through a
/// bay.** The colonnade has an odd number of columns and is centred on
/// the same middle everything else here is, so the lane drawn down that
/// middle ran into the eighth column of fifteen: the walk up it stopped
/// dead at the ruin, 36 metres short of the door, which is what
/// `the_lane_is_walked_from_the_water_to_the_door` was written to catch
/// and did on its first run.
///
/// One function because three things read it. Written out three times
/// it is three things that agree until one of them is moved.
pub fn way_up(reaches: f32) -> f32 {
    at(reaches).x + crate::elysium::COLUMN_APART * 0.5
}

pub fn lane(reaches: f32) -> Aabb {
    let (_, far) = shores(reaches);
    let half = LANE_WIDE * 0.5;
    let middle = way_up(reaches);

    Aabb::new(
        vec3(middle - half, 0.0, house(reaches).min.z),
        vec3(middle + half, 0.0, far.max.z),
    )
}

/// The house at the end of it: the whole box it stands in.
///
/// **Low and long and plain.** It is the one thing in Elysium that is
/// not a ruin, and what it has to read as from two hundred metres is a
/// roof with a door under it. A tall one would argue with the colonnade
/// it stands behind.
pub fn house(reaches: f32) -> Aabb {
    let middle = way_up(reaches);
    let (_, far) = shores(reaches);
    let face = far.min.z + BEHIND;

    Aabb::new(
        vec3(middle - HOUSE_LONG * 0.5, 0.0, face - HOUSE_DEEP),
        vec3(middle + HOUSE_LONG * 0.5, HOUSE_TALL, face),
    )
}

/// How far up the far shore it stands, and how big it is.
///
/// **Past the colonnade and not beside it.** The ruin is at the shore's
/// own middle and this is up behind it, so the walk is water, then
/// ruin, then house: three things in a row rather than two things to
/// choose between.
pub const BEHIND: f32 = 24.0;
pub const HOUSE_LONG: f32 = 11.0;
pub const HOUSE_DEEP: f32 = 7.2;
pub const HOUSE_TALL: f32 = 3.5;
pub const HOUSE_THICK: f32 = 0.35;

/// How wide and how tall the door standing open in it is.
pub const DOOR_WIDE: f32 = 1.7;
pub const DOOR_TALL: f32 = 2.4;

/// The opening itself, as the space you walk into.
pub fn doorway(reaches: f32) -> Aabb {
    let whole = house(reaches);
    let middle = way_up(reaches);
    let half = DOOR_WIDE * 0.5;

    Aabb::new(
        vec3(middle - half, 0.0, whole.max.z - HOUSE_THICK),
        vec3(middle + half, DOOR_TALL, whole.max.z),
    )
}

/// The porch in front of the door: how far it stands out, how wide it
/// is, how high to the underside of its beam, and how thick the posts
/// and the beam are.
///
/// **Because the house was a pale block you could barely find.** Jake,
/// standing between two columns of the colonnade and looking up the
/// lane: *the building with the door could be more ornate or obvious in
/// some way, i can barely tell it's there.* It was a box with a dark
/// slot in it, two hundred metres off, behind seven pairs of trees.
///
/// Two posts and a beam is the smallest thing that is unmistakably a
/// front door, and it is the colonnade's own column at a tenth the
/// scale: the ruin is what this house would be if nobody kept it, and
/// saying so in the geometry costs one mesh that is already loaded.
pub const PORCH_OUT: f32 = 1.9;
pub const PORCH_WIDE: f32 = 4.2;
pub const PORCH_TALL: f32 = 2.9;
pub const PORCH_POST: f32 = 0.42;
pub const PORCH_BEAM: f32 = 0.44;

/// How many steps up to the threshold, and how high each is.
pub const STEPS_UP: usize = 2;
pub const STEP_UP: f32 = 0.15;

/// Where the two posts stand.
pub fn porch_posts(reaches: f32) -> [Vec3; 2] {
    let whole = house(reaches);
    let middle = way_up(reaches);
    let off = (PORCH_WIDE - PORCH_POST) * 0.5;

    [-1.0f32, 1.0].map(|side| vec3(middle + side * off, 0.0, whole.max.z + PORCH_OUT))
}

/// And what else it is made of: the beam over the posts, the slab over
/// that, and the steps up to the threshold.
pub fn porch_blocks(reaches: f32) -> Vec<Aabb> {
    let whole = house(reaches);
    let middle = way_up(reaches);
    let half = PORCH_WIDE * 0.5;
    let out = whole.max.z + PORCH_OUT + PORCH_POST * 0.5;
    let mut out_ = vec![
        // the beam across the posts, which runs back to the wall
        Aabb::new(
            vec3(middle - half, PORCH_TALL, whole.max.z - HOUSE_THICK),
            vec3(middle + half, PORCH_TALL + PORCH_BEAM, out),
        ),
        // and the slab over it, oversailing the way the roof does
        Aabb::new(
            vec3(middle - half - EAVES, PORCH_TALL + PORCH_BEAM, whole.max.z),
            vec3(
                middle + half + EAVES,
                PORCH_TALL + PORCH_BEAM + TILES,
                out + EAVES,
            ),
        ),
    ];

    for n in 0..STEPS_UP {
        // the bottom one is the widest and reaches furthest out, so the
        // count runs the other way: the colonnade's own stylobate
        let back = (STEPS_UP - n) as f32 * STEP_UP * 2.4;

        out_.push(Aabb::new(
            vec3(middle - half - back, 0.0, whole.max.z - HOUSE_THICK),
            vec3(
                middle + half + back,
                (n + 1) as f32 * STEP_UP,
                out + PORCH_POST * 0.5 + back,
            ),
        ));
    }

    out_
}

/// Everything the porch stands on, as one footprint, for the crop to
/// keep off.
pub fn porch_ground(reaches: f32) -> Aabb {
    let whole = house(reaches);
    let middle = way_up(reaches);
    let half = PORCH_WIDE * 0.5 + EAVES + STEPS_UP as f32 * STEP_UP * 2.4;

    Aabb::new(
        vec3(middle - half, 0.0, whole.max.z),
        vec3(
            middle + half,
            0.0,
            whole.max.z + PORCH_OUT + PORCH_POST + half - PORCH_WIDE * 0.5,
        ),
    )
}

/// How deep the opening is, how far the surround stands proud of the
/// wall and how wide its band is, and how thick the leaf is.
///
/// **Because a hole in a wall is not a door.** Jake, standing in front
/// of it: *it doesn't quite read like a door, just a flat panel in a
/// wall.* It was an opening the wall's own thickness deep, with the lit
/// panel filling it edge to edge, so what you saw was a rectangle of
/// one colour inside a rectangle of another: a picture, at the scale a
/// picture is hung.
///
/// Three things make a door, and it had none of them. Depth, so the
/// jamb's returns catch the light at an angle and the opening is a hole
/// rather than a patch. A surround standing clear of the wall, which is
/// what the eye reads as a frame. And a leaf, standing open against the
/// inside wall, which is the only one of the three that cannot be
/// anything else.
pub const REVEAL: f32 = 1.55;
pub const SURROUND_OUT: f32 = 0.12;
pub const SURROUND_BAND: f32 = 0.28;
pub const LEAF_THICK: f32 = 0.09;

/// The opening's reveal: the two returns and the soffit over them.
///
/// Drawn and not collided, because `walls` already stops you either
/// side of the way through and this is inside that.
pub fn reveal(reaches: f32) -> Vec<Aabb> {
    let door = doorway(reaches);
    let back = door.min.z - REVEAL;

    vec![
        Aabb::new(
            vec3(door.min.x - HOUSE_THICK, 0.0, back),
            vec3(door.min.x, door.max.y, door.min.z),
        ),
        Aabb::new(
            vec3(door.max.x, 0.0, back),
            vec3(door.max.x + HOUSE_THICK, door.max.y, door.min.z),
        ),
        Aabb::new(
            vec3(door.min.x - HOUSE_THICK, door.max.y, back),
            vec3(
                door.max.x + HOUSE_THICK,
                door.max.y + HOUSE_THICK,
                door.min.z,
            ),
        ),
    ]
}

/// The band round the opening, standing clear of the wall, and the
/// threshold under it.
pub fn surround(reaches: f32) -> Vec<Aabb> {
    let door = doorway(reaches);
    let (near, out) = (door.max.z, door.max.z + SURROUND_OUT);
    let (west, east) = (door.min.x - SURROUND_BAND, door.max.x + SURROUND_BAND);

    vec![
        Aabb::new(vec3(west, 0.0, near), vec3(door.min.x, door.max.y, out)),
        Aabb::new(vec3(door.max.x, 0.0, near), vec3(east, door.max.y, out)),
        Aabb::new(
            vec3(west, door.max.y, near),
            vec3(east, door.max.y + SURROUND_BAND, out),
        ),
        // and the threshold, which is the line you cross
        Aabb::new(
            vec3(door.min.x, 0.0, door.min.z - 0.04),
            vec3(door.max.x, STEP_UP * 0.4, out),
        ),
    ]
}

/// The leaf, swung in and standing against the reveal's west return.
///
/// **Open, and open is the whole of it.** Spec 0334 asked for an open
/// door and got an opening; a leaf is what tells you the thing was shut
/// once and is not now. Swung the way a door swings rather than laid
/// flat on the wall: its hinge edge is at the jamb and its free edge is
/// further in, so from up the lane you see it at an angle, dark against
/// the light behind it.
///
/// **Which is what sets [`REVEAL`].** A leaf this wide at that angle
/// reaches 1.47 metres back, so an opening shallower than that has a
/// door standing through the wall behind it. The first one was 0.85
/// and did. The two are written down once each and a test holds them
/// apart, because the depth of a hole and the swing of a door are two
/// questions that only happen to have near answers.
///
/// Returned as a middle, a size and the turn, because it is the one
/// thing here that is not square to the world.
pub fn leaf(reaches: f32) -> (Vec3, Vec3, f32) {
    let door = doorway(reaches);
    let wide = DOOR_WIDE - 0.08;
    // a third of a right angle short of flat against the return, which
    // is where a door that somebody pushed and let go comes to rest
    let swung = std::f32::consts::FRAC_PI_2 * 0.72;
    let hinge = vec3(door.min.x + LEAF_THICK, 0.0, door.min.z);
    let middle = hinge
        + vec3(
            swung.cos() * wide * 0.5,
            door.max.y * 0.5,
            -swung.sin() * wide * 0.5,
        );

    (middle, vec3(wide, door.max.y - 0.06, LEAF_THICK), swung)
}

/// The light inside the door, as a panel set back in the opening.
///
/// **Not a lamp, or not only one.** A lamp lights what is near it, and
/// what had to carry two hundred metres was the opening itself. A
/// surface whose colour is past one glows with no light on it, which is
/// how the neon in the cellar works, so the back of the doorway is a
/// warm rectangle you can pick out of a field from the colonnade. The
/// lamp is there too, for the posts and the jambs close up.
///
/// Set back by the wall's own thickness, so from off to one side the
/// jamb cuts it the way a real doorway cuts the light inside.
pub fn doorlight(reaches: f32) -> Aabb {
    let door = doorway(reaches);

    Aabb::new(
        vec3(door.min.x, 0.02, door.min.z - REVEAL - 0.06),
        vec3(door.max.x, door.max.y, door.min.z - REVEAL - 0.02),
    )
}

/// And the lamp in the doorway: where, how warm, how bright, how far.
pub fn door_lamp(reaches: f32) -> Vec3 {
    let door = doorway(reaches);

    vec3(door.center().x, DOOR_TALL * 0.8, door.min.z - REVEAL * 0.5)
}

pub const LAMP_COLOUR: Vec3 = vec3(1.0, 0.86, 0.66);
pub const LAMP_LIT: f32 = 1.4;
pub const LAMP_RANGE: f32 = 7.5;

/// What the house is made of: four walls with the door cut out of one,
/// and a floor under them.
///
/// **The near wall in three pieces and not one with a hole in it.** A
/// hole is a shape this building has no way to say; a jamb either side
/// and a lintel over is how every other opening here is built, and it
/// is the thing that makes the opening read as a door rather than as a
/// dark patch.
pub fn walls(reaches: f32) -> Vec<Aabb> {
    let whole = house(reaches);
    let door = doorway(reaches);
    let (in_x, in_z) = (HOUSE_THICK, HOUSE_THICK);
    let tall = HOUSE_TALL;

    vec![
        // the back and the two flanks
        Aabb::new(whole.min, vec3(whole.max.x, tall, whole.min.z + in_z)),
        Aabb::new(whole.min, vec3(whole.min.x + in_x, tall, whole.max.z)),
        Aabb::new(
            vec3(whole.max.x - in_x, 0.0, whole.min.z),
            vec3(whole.max.x, tall, whole.max.z),
        ),
        // and the front, as two jambs under a lintel
        Aabb::new(
            vec3(whole.min.x, 0.0, whole.max.z - in_z),
            vec3(door.min.x, tall, whole.max.z),
        ),
        Aabb::new(
            vec3(door.max.x, 0.0, whole.max.z - in_z),
            vec3(whole.max.x, tall, whole.max.z),
        ),
        Aabb::new(
            vec3(door.min.x, DOOR_TALL, whole.max.z - in_z),
            vec3(door.max.x, tall, whole.max.z),
        ),
    ]
}

/// The roof over it: two slopes meeting on a ridge down its length.
///
/// Returned as a middle, a size and a lean apiece, because a sloped slab
/// is a box that has been turned and an `Aabb` cannot say turned.
pub fn roof(reaches: f32) -> [(Vec3, Vec3, f32); 2] {
    let whole = house(reaches);
    let half = HOUSE_DEEP * 0.5 + EAVES;
    let long = (half * half + RIDGE * RIDGE).sqrt();
    let lean = RIDGE.atan2(half);
    let middle = whole.center();

    [-1.0f32, 1.0].map(|side| {
        (
            vec3(
                middle.x,
                HOUSE_TALL + RIDGE * 0.5,
                middle.z + side * half * 0.5,
            ),
            vec3(HOUSE_LONG + EAVES * 2.0, TILES, long),
            side * lean,
        )
    })
}

/// Where the two gable ends stand: a middle, a size and a turn apiece.
/// **Valhalla's own triangle, turned.** `valhalla::gable_mesh` is the
/// one flat gable this building has and it was written for the hall's
/// ends; a second one written here would be two accounts of a triangle.
/// It lies in its own x-y plane, so what stands it across the end of a
/// house running the other way is a quarter turn and not a new mesh.
///
/// **Because a pitched roof without them is a tent with the ends
/// open.** Jake, standing off the house's west side, which is the first
/// time anybody had looked at it from anywhere but straight down the
/// lane: *is this what a roof looks like in elysium?*
///
/// Two faults in that one picture. The roof's lean carried the wrong
/// sign, so the slopes rose outward from a ridge sitting at the wall
/// head: a valley, not a roof, which from the side is a wide V with the
/// sky coming through it. And above the wall head each end was open,
/// because a box with a pitched lid over it has a triangle at each end
/// that nothing fills.
///
/// Neither shows from the front, which is where every picture of this
/// house had been taken.
///
/// Flush with the flank wall under it, and not oversailing: the roof
/// does the oversailing and a gable that joined it would bury the
/// shadow that is the point of the eaves.
pub fn gables(reaches: f32) -> [(Vec3, Vec3, f32); 2] {
    let whole = house(reaches);
    let middle = whole.center();

    [-1.0f32, 1.0].map(|side| {
        let face = match side < 0.0 {
            true => whole.min.x,
            false => whole.max.x,
        };

        (
            vec3(face, HOUSE_TALL, middle.z),
            // the mesh runs -1 to 1 across and nought to one up, and
            // lies in its own x-y plane, so the turn is what stands it
            // across the house's end and the scale is a half-width
            vec3(HOUSE_DEEP * 0.5, RIDGE, 1.0),
            side * std::f32::consts::FRAC_PI_2,
        )
    })
}

/// How far the roof oversails, how high the ridge stands over the wall
/// head, and how thick the covering is.
///
/// **It oversails, because a roof flush with its walls is a lid.** The
/// shadow the eaves throw down the front is most of what says this is a
/// building and not a box, and it is the only shadow on a wall that
/// faces away from the sun at this hour.
pub const EAVES: f32 = 0.55;
pub const RIDGE: f32 = 1.7;
pub const TILES: f32 = 0.16;

/// Where the cypresses stand: a place and a height apiece.
///
/// **Two rows and an odd number is not the point.** What a cypress is
/// for here is the vertical: everything else in Elysium is lying down,
/// the water, the shore, the crop, the colonnade's own fallen half. A
/// line of them either side of the lane is the only thing standing up
/// between the ruin and the house, and the door is at the end of what
/// they make.
///
/// **Not evenly, and not all one height.** A row at one spacing and one
/// size is a fence. Each is given its own by the lane's own numbers, so
/// the row is a row that was planted rather than drawn.
pub fn cypresses(reaches: f32) -> Vec<(Vec3, f32, usize)> {
    let lane = lane(reaches);
    let middle = way_up(reaches);
    let house = house(reaches);
    let from = house.max.z + CYPRESS_OFF;
    let mut seed = 0xB17E_u64;
    let mut roll = move || {
        seed ^= seed >> 30;
        seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        seed ^= seed >> 27;
        seed = seed.wrapping_mul(0x94D0_49BB_1331_11EB);
        seed ^= seed >> 31;

        (seed >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut out = Vec::new();

    for n in 0..CYPRESSES {
        // from the house back towards the water, so the row ends at the
        // colonnade and the walk between them is between the two
        let along = from + n as f32 * CYPRESS_APART;

        for side in [-1.0f32, 1.0] {
            let off = lane.max.x - middle + CYPRESS_OFF + roll() * 0.7;

            out.push((
                vec3(middle + side * off, 0.0, along + (roll() - 0.5) * 1.6),
                CYPRESS_TALL * (0.78 + roll() * 0.44),
                (roll() * CYPRESS_KINDS as f32) as usize % CYPRESS_KINDS,
            ));
        }
    }

    out
}

/// How far apart the groves are planted, how far out they stand, how near
/// the middle they may come, what share of the places carry one, how many
/// trees that is at most and how wide a grove spreads.
///
/// **Because a field with nothing standing in it is a table.** Spec 0133
/// wrote down what this place is from 45 metres up: a flat plain with a
/// teal rectangle on it and a model in the middle of that. Ground that is
/// not the same colour twice fixes the plain and leaves the rest, because
/// what says how big a place is is a thing of a known size standing in
/// it, and past the colonnade there was none.
///
/// Eighty-five metres apart with three fifths of the places taken, which
/// is a hundred-odd groves within the reach, and a reach of 640 because
/// that is past the horizon you can see from the top of the stair.
///
/// **Cypresses and not a second tree.** There are three of them already,
/// stood in two rows up the lane, and this place does not need a second
/// kind of anything: what the groves are for is the vertical and the
/// shadow, which a tree it already has gives.
pub const GROVE_APART: f32 = 85.0;
pub const GROVE_REACH: f32 = 640.0;
pub const GROVE_BEYOND: f32 = 95.0;
pub const GROVE_IN: f32 = 0.6;
pub const GROVE_MOST: usize = 9;
pub const GROVE_SPREAD: f32 = 13.0;

/// Where the far country's trees stand, grown round the eye like the crop.
///
/// **Out of the lattice's own numbers and kept nowhere**, per [`wheat`]:
/// walk away and back and the same place grows the same grove. A grove is
/// a point on a lattice [`GROVE_APART`] across, jittered off it, with
/// trees scattered round that by the root of a roll, which spreads them
/// evenly over the circle rather than piling them in the middle.
///
/// **Nothing grows in the middle.** Within [`GROVE_BEYOND`] of this
/// place's own middle is the water, the crossing, the ruin, the lane and
/// the house, which are composed; a tree dropped into them by a lattice
/// is a tree in somebody's way. [`bare`] takes the rest.
pub fn groves(reaches: f32, eye: Vec3) -> Vec<(Vec3, f32, usize)> {
    let middle = at(reaches);
    let steps = (GROVE_REACH / GROVE_APART).ceil() as i32;
    let from = (
        (eye.x / GROVE_APART).round() as i32,
        (eye.z / GROVE_APART).round() as i32,
    );
    let mut out = Vec::new();

    for down in -steps..=steps {
        for along in -steps..=steps {
            let cell = (from.0 + along, from.1 + down);
            let mut rolls = crate::field::Rolls::of(cell, 0x6C2B_9A17);

            if rolls.next() > GROVE_IN {
                continue;
            }

            let stands = vec3(
                (cell.0 as f32 + (rolls.next() - 0.5) * 0.8) * GROVE_APART,
                0.0,
                (cell.1 as f32 + (rolls.next() - 0.5) * 0.8) * GROVE_APART,
            );
            let trees = 2 + (rolls.next() * (GROVE_MOST - 1) as f32) as usize;

            if (stands.x - eye.x).hypot(stands.z - eye.z) > GROVE_REACH {
                continue;
            }

            for _ in 0..trees {
                let turn = rolls.next() * std::f32::consts::TAU;
                let off = rolls.next().sqrt() * GROVE_SPREAD;
                let at_ = stands + vec3(turn.cos() * off, 0.0, turn.sin() * off);
                let tall = CYPRESS_TALL * (0.7 + rolls.next() * 0.7);
                let kind = (rolls.next() * CYPRESS_KINDS as f32) as usize % CYPRESS_KINDS;

                if (at_.x - middle.x).hypot(at_.z - middle.z) < GROVE_BEYOND || bare(reaches, at_) {
                    continue;
                }

                out.push((at_, tall, kind));
            }
        }
    }

    out
}

/// How many pairs of them, how far apart, how far off the lane, and how
/// tall the middling one is.
pub const CYPRESSES: usize = 7;
pub const CYPRESS_APART: f32 = 5.4;
pub const CYPRESS_OFF: f32 = 1.9;
pub const CYPRESS_TALL: f32 = 8.2;

/// How wide a cypress is at its widest, as a share of how tall it is.
pub const CYPRESS_WIDE: f32 = 0.17;

/// How many of them there are to stand, how many faces round and how
/// many rings up each is built from.
///
/// **Three, for `field::kinds`' reason.** Two reads as two and four is
/// a mesh nobody looks at. Fourteen round and forty up is what the
/// roughness below needs to have anywhere to put itself: at ten and
/// twenty-two it smoothed every spray back into the cone.
pub const CYPRESS_KINDS: usize = 3;
pub const CYPRESS_ROUND: u32 = 26;
pub const CYPRESS_RINGS: u32 = 64;

/// How far the foliage strays off the spindle it is grown on.
///
/// Jake, up the lane: *the cypresses could be more detailed and not so
/// smooth.* They were `cellar::turned` on a plain profile, which is a
/// solid of revolution: perfectly round at every height, and lit as one
/// smooth surface with a single lobe of shade down it.
///
/// A fifth either way, which breaks the outline without making a shrub
/// of it. The shape under it is still the spindle; what this does is
/// take the lathe off it.
pub const CYPRESS_RAGGED: f32 = 0.44;

/// One, turned: a spindle fattest a fifth of the way up and tapering to
/// a point, with the foliage strayed off it.
///
/// **No trunk.** A Mediterranean cypress carries foliage to within a
/// foot of the ground, and the foot of this one stands in wheat that is
/// a metre tall. A bole modelled here is a bole nobody can see.
///
/// **Its own surface rather than `cellar::turned`.** That one takes a
/// profile of height alone, which is what a lathe is, so the only
/// roughness it can carry is rings: a cypress with a waist. This reads
/// `u` as well, so a spray stands out on one side and not the other,
/// and `compute_normals` then has faces to shade rather than a barrel.
pub fn cypress_mesh(kind: usize) -> blitzkit::mesh::MeshData {
    let seed = 0x4F2B_u32.wrapping_add(kind as u32 * 7349);
    let mut mesh = blitzkit::mesh::MeshData::surface(CYPRESS_ROUND, CYPRESS_RINGS, |u, v| {
        let round = -u * std::f32::consts::TAU;
        let spindle = CYPRESS_WIDE * (v.powf(0.42) * std::f32::consts::PI).sin();
        let wide = (spindle * (1.0 + CYPRESS_RAGGED * sprays(seed, u, v))).max(0.010);

        vec3(round.cos() * wide * 0.5, v, round.sin() * wide * 0.5)
    });
    mesh.compute_normals();

    mesh
}

/// The roughness itself: three turns of different lengths added up.
///
/// **Whole turns round `u`, or the seam shows.** `u` runs nought to one
/// all the way round, so a wave that is not a whole number of turns
/// comes back to a different radius than it left and the tree has a
/// crease down one side. The counts are integers for that and for no
/// other reason.
///
/// Up the tree there is no seam to keep, so `v`'s wave is as long as it
/// likes.
fn sprays(seed: u32, u: f32, v: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let off = |n: u32| {
        let mixed = seed
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add(n.wrapping_mul(0x85EB_CA6B));

        (mixed >> 9) as f32 / (1u32 << 23) as f32 * turn
    };

    let round = (u * turn * 3.0 + off(1)).sin() * 0.46 + (u * turn * 7.0 + off(2)).sin() * 0.26;
    let up = (v * 29.0 + off(3)).sin() * 0.30 + (v * 11.0 + off(5)).sin() * 0.24;
    let both = (u * turn * 5.0 + v * 37.0 + off(4)).sin() * 0.40;

    round + up + both
}

/// Whether walking there takes you home, and where the doorway's middle
/// is if it does.
///
/// **The same shape as [`through`] and for the same reason.** Walking
/// into the glass is a crossing and not a slide, and so is walking into
/// the door: you hold forward, the frame folds, and you are somewhere
/// else. One answer, read by the same two lines in the game loop, so
/// the two ways out of this place cannot drift apart.
///
/// It asks the doorway and not the house, so walking at the wall beside
/// the door is walking at a wall.
pub fn home(reaches: f32, layer: crate::layers::Layer, from: Vec3, facing: Vec3) -> Option<Vec3> {
    if layer != crate::layers::ELYSIUM {
        return None;
    }

    let door = doorway(reaches);
    let middle = door.center();

    if from.distance(middle) > AT_IT + DOOR_WIDE {
        return None;
    }

    let to = middle - from;
    let along = to.dot(facing);

    if along <= 0.0 {
        return None;
    }

    let off = to - facing * along;

    match off.x.abs() <= DOOR_WIDE * 0.5 && off.y.abs() <= DOOR_TALL * 0.5 {
        true => Some(middle),
        false => None,
    }
}

/// Where a crossing puts you down, and which way you are then looking.
///
/// **In the room you came in by, beside the ball.** Elysium is the one
/// afterlife in the ancient world that is not final: a thousand years,
/// a summons, Lethe, and up again. The ball is how you got in and has
/// been the only way back, so the door at the far end makes this a
/// passage instead of a pocket. Spec 0334.
///
/// **Beside it and facing the stair**, which is the one placement that
/// does not undo itself. Put down in front of the glass still holding
/// forward, you walk straight back into it and never leave. Behind it
/// you face the room's dead end. Off to one side, looking the way the
/// stair is, holding forward walks you up the room and out.
///
/// **Every arrival, and not only the door's**, which is what Jake's own
/// clip settled: he came at the ball from the room's far end, crossed,
/// and walked into a blank wall with the stair seven metres behind him.
/// *Either the glass starting point needs to be on the other side or
/// something needs to change so that going through the ball doesn't
/// land you staring at a blank wall and not stairs.*
///
/// The glass used not to turn you, and the reason written down for that
/// was that the two rooms stand end for end so no turn is needed. True
/// of the direction and not of the arrival. End for end is exactly what
/// puts the far room's stair at the end the reflection sends you away
/// from, and which end that is depends on which way you happened to
/// walk at the ball. An arrival that faces the way on half the time is
/// a coin toss, and the half he threw was the wall.
///
/// So all three arrivals are one answer now, and it is read off the
/// room rather than written down: come out of the ball on the side the
/// stair is, looking at it. The ball is then behind you and the way on
/// is in front, whichever room you are in and however you came.
pub fn put_down(reaches: f32, layer: crate::layers::Layer) -> (Vec3, f32) {
    let (here, radius) = crate::glass::ball(reaches);
    let place = match layer == crate::layers::ARCADE {
        true => crate::glass::Placed::home(),
        false => placing(reaches),
    };
    let ball = place.of(here);
    let head = place.of(crate::glass::stair_head(reaches));

    // flat, because the stair's head is a floor below the ball's middle
    // and the way to it is not downhill
    let toward = vec3(head.x - ball.x, 0.0, head.z - ball.z).normalize();
    let at = ball + toward * (radius + CLEAR);

    (
        vec3(at.x, crate::glass::inside(reaches).min.y, at.z),
        // the yaw a `forward` of (sin, 0, -cos) would have to carry
        toward.x.atan2(-toward.z),
    )
}

/// How far clear of the glass you are put down, past its own face.
///
/// Enough that the first frame is not inside `through`'s reach, or the
/// way home is a turnstile.
pub const CLEAR: f32 = 1.6;

/// How many texels across a stand of wheat is drawn.
///
/// **Five hundred and twelve, where it was a hundred and twenty eight.**
/// A stalk is `thin` wide, which is 0.007 to 0.012 of the picture, and at
/// 128 that rounds to a single texel: the `|off / EAR| > wide` test in
/// `paint` keeps nothing but the middle one. A one-texel stalk is fine at
/// forty metres and is a blocky bar at one, because the cutout in
/// `mesh.wgsl` is a discard rather than a blend, so the silhouette can
/// only ever be as fine as the texture is. Jake, on a picture from the
/// shore, that the crop reads as a hedge. At 512 a stalk is four or five
/// texels and has an edge rather than a staircase.
pub const EAR: u32 = 512;

/// How many grains read up one ear, how many awns come off it, how far
/// out they fan and how long they are.
///
/// **Six grains, because that is what reads.** An ear carries far more
/// than six and drawing them is a serrated edge at this size rather than
/// a row of seeds.
pub const GRAINS: f32 = 6.0;
pub const AWNS: u32 = 9;
pub const AWN_OUT: f32 = 0.016;
pub const AWN_LONG: f32 = 0.085;

/// Wheat, as a picture of stalks with an ear on each.
///
/// **The field's own answer to what a plant is.** `field::blades` draws a
/// tuft of grass as a silhouette and lets the engine's cutout throw the
/// rest away, because grass is not a solid of any shape, and neither is
/// this. What differs is the outline: a blade bends and narrows to a
/// point, a stalk goes straight up and carries a fat ear on the end, and
/// the outline is the whole of what reads from standing height.
///
/// **Grey, because the colour is `aim::ELYSIUM_WHEAT`'s job.** Written in
/// gold and then drawn multiplied by a gold tint, the reflectance is one
/// wheat times another and the chroma comes out squared, which is
/// `field::TURF`'s lesson: a crop that cannot take the colour of the sky
/// over it, under the one hour in this building chosen for its sky.
pub fn ears(seed: u32) -> blitzkit::texture::TextureData {
    fn paint(pixels: &mut [u8], x: f32, up: f32, wide: f32, lit: f32) {
        let across = (wide * EAR as f32).ceil() as i32 + 1;
        let at_y = ((1.0 - up) * EAR as f32) as i32;

        for off in -across..=across {
            let at_x = (x * EAR as f32) as i32 + off;

            if (off as f32 / EAR as f32).abs() > wide
                || at_x < 0
                || at_x >= EAR as i32
                || at_y < 0
                || at_y >= EAR as i32
            {
                continue;
            }

            let at = ((at_y as u32 * EAR + at_x as u32) * 4) as usize;
            let shade = (235.0 * lit).min(255.0) as u8;

            for n in 0..3 {
                pixels[at + n] = shade;
            }

            pixels[at + 3] = 255;
        }
    }

    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;
    let mut pixels = vec![0u8; (EAR * EAR * 4) as usize];

    for _ in 0..11 {
        let foot = 0.06 + roll(next()) * 0.88;
        let lean = (roll(next()) - 0.5) * 0.26;
        // **The stalk takes back what the ear gave up.** `top` is
        // `stem + head` and the tallest stalk in a picture is what the
        // crop's height reads as; shortening the head from a third of
        // the picture to a tenth took a quarter off the crop with it and
        // left a stubble field. This was 0.44 to 0.64, which with the old
        // head put `top` between 0.68 and 1.0, and it is written to put
        // it there still.
        let stem = 0.60 + roll(next()) * 0.28;
        // **An ear and not a spindle.** This was 0.24 to 0.36 of the
        // picture, which on a stand 1.05 tall is a head between 25 and 38
        // centimetres: a bulrush. A wheat ear is eight to twelve, which
        // is this, and the difference is whether the top of the stalk
        // reads as a head at all or as the stalk tapering out. Jake, on a
        // picture from the shore, that the crop reads as a hedge.
        let head = 0.085 + roll(next()) * 0.032;
        let thin = 0.007 + roll(next()) * 0.005;
        let fat = 0.021 + roll(next()) * 0.011;
        let lit = 0.68 + roll(next()) * 0.32;
        let top = stem + head;

        for step in 0..EAR * 3 {
            let on = step as f32 / (EAR * 3) as f32;

            if on > top {
                break;
            }

            // the stalk leans a little the whole way up and the ear goes
            // with it, so the two are one line and not a head balanced
            // on a stick
            let along = on / top;
            let x = foot + lean * along * along;

            if on < stem {
                // darker at the foot, where the crop shades itself
                paint(
                    pixels.as_mut_slice(),
                    x,
                    on,
                    thin,
                    lit * (0.74 + 0.26 * along),
                );
            } else {
                // and the ear, which fattens fast off the stalk and
                // tapers the rest of the way to a point: a spindle
                // fattest in its own middle is a seed pod, and at this
                // size it reads as a lump on a stick
                let through = (on - stem) / head;
                let wide = fat * (through * 3.4).min(1.0) * (1.0 - through).powf(0.6);
                // **Grains, as lobes up the spike.** An ear is a double
                // row of them and at this size about six read; a smooth
                // outline is a grass seed head, which is the thing this
                // is meant not to be. The notch between two is a tenth
                // of the width, so the edge is scalloped rather than
                // serrated.
                let lobe = 1.0 - 0.1 * (through * GRAINS * std::f32::consts::TAU).cos();

                paint(pixels.as_mut_slice(), x, on, (wide * lobe).max(thin), lit);
            }
        }

        // **And the awns, which are most of what a wheat ear looks
        // like.** A bare spike is rye or a grass; the bristles off it are
        // the thing that says wheat from twenty metres, and they are the
        // whole of the silhouette above the grain. They fan upward and
        // out, longer the further up the ear they start, and each is one
        // texel wide because that is what a bristle is.
        for n in 0..AWNS {
            let up = n as f32 / (AWNS - 1).max(1) as f32;
            let from = stem + head * (0.18 + up * 0.78);
            let out = (1.0 - up * 0.45) * (AWN_OUT + roll(next()) * AWN_OUT * 0.5);
            let long = AWN_LONG * (0.55 + up * 0.45) * (0.8 + roll(next()) * 0.4);
            let side = match n % 2 {
                0 => 1.0,
                _ => -1.0,
            };

            for step in 0..EAR {
                let on = step as f32 / EAR as f32;

                if on > long {
                    break;
                }

                let along = on / long;
                let x = foot + lean * ((from + on) / top).powi(2) + side * out * along.powf(0.7);

                paint(
                    pixels.as_mut_slice(),
                    x,
                    from + on,
                    0.0,
                    lit * (0.9 - 0.3 * along),
                );
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(EAR, EAR, pixels)
}

/// The sand and the planes it is laid on, where the renderer has them.
///
/// Its own struct for `glass::Meshes`'s reason: one more parameter on a
/// draw that is already at the count clippy will take.
#[derive(Clone, Copy)]
pub struct Ground {
    pub sand: blitzkit::renderer::scene::TextureId,
    /// And the field's own, which is what the ball wears: see
    /// [`field_face`].
    pub field: blitzkit::renderer::scene::TextureId,
    /// One plane apiece, near shore then far, each with its own tile count.
    pub shores: [blitzkit::renderer::scene::MeshId; 2],
    /// What the bed wears and the plane it is laid on, per spec 0345.
    pub bed: blitzkit::renderer::scene::TextureId,
    pub bed_plane: blitzkit::renderer::scene::MeshId,
    /// The three cuts of stone lying in it, which are the garden's.
    pub stones: [blitzkit::renderer::scene::MeshId; 3],
    /// The water's own surface, which the renderer rebuilds every frame.
    pub sea: Option<blitzkit::renderer::scene::MeshId>,
    /// And what the crossing gives back, when the game hung a mirror in it
    /// this frame. Spec 0344.
    pub gives_back: Option<blitzkit::renderer::scene::TextureId>,
    /// And the ground beyond the shores, which is the world's own ball
    /// in sand: see [`crate::world::ground_mesh`].
    pub ball: Option<blitzkit::renderer::scene::MeshId>,
    /// What grows on all of it: see [`wheat`].
    pub crop: Option<Crop>,
    /// And the three meshes the trees up the lane are grown from: see
    /// [`cypress_mesh`].
    pub cypress: Option<[blitzkit::renderer::scene::MeshId; CYPRESS_KINDS]>,
    /// And the triangle the house's two ends are, which is
    /// [`crate::valhalla::gable_mesh`].
    pub gable: Option<blitzkit::renderer::scene::MeshId>,
}

/// The wheat's mesh and its pictures, where the renderer has them.
///
/// **The field's tuft mesh and not one of its own.** Three planes through
/// the upright, one unit each way, every normal pointing up: see
/// `field::tuft_mesh`. A stand of wheat wants exactly that and at a
/// different scale, and a second copy of it here is a second thing to fix
/// the day the first is wrong.
#[derive(Clone, Copy)]
pub struct Crop {
    pub stalk: blitzkit::renderer::scene::MeshId,
    pub ears: [blitzkit::renderer::scene::TextureId; EARS],
}

/// Draws it: the shores, the water, and the copy of the glass room.
///
/// **The room is `glass::draw` again, moved.** It was a loop over
/// [`solid`]'s boxes in one flat colour, which is a blocking model: Jake
/// walked it and the copy was a dark slab where the room he had just left
/// has a floor, a colonnade, coffering and a stair. Spec 0064's room is
/// drawn by one function and that function now takes where to put it, so
/// this is the same joinery and not a second account of it.
///
/// What is left here is the ground: the two shores, the bed and the water,
/// which belong to this place and to nothing else.
pub fn draw(
    scene: &mut blitzkit::renderer::scene::Scene,
    reaches: f32,
    since: f32,
    eye: Vec3,
    fold: crate::glass::Fold,
    ground_: Option<Ground>,
    meshes: crate::glass::Meshes,
) {
    use blitzkit::mesh::Transform;

    let cube = meshes.cube;
    let column = meshes.column;
    let [near, far] = paved_shores(reaches);

    // **The slabs sink a hair and the sand is laid on their true top.**
    // A textured plane at the same height as the box's own face is two
    // exposed faces in one plane, which is the fault this building has
    // found seven times. Dropping the box instead of lifting the plane
    // keeps the ground you walk on where `solid` says it is.
    let sunk = match ground_ {
        Some(_) => 0.03,
        None => 0.0,
    };

    // **The bed, and the picture that makes it a bottom and not a
    // floor.** Spec 0345. Laid piece by piece like the shores, so it
    // leans with the ball instead of lying flat across 150 metres of
    // it, with the box under it dropped the same hair for the same
    // reason. What holds you up is `lying`, which reads the bed itself
    // and not this.
    for piece in cut(&bed(reaches)) {
        let dropped = Aabb::new(piece.min - Vec3::Y * sunk, piece.max - Vec3::Y * sunk);

        scene.push_material(
            cube,
            &lying_at(&dropped),
            crate::aim::WET_SAND,
            crate::aim::MATTE,
        );

        if let Some(ground_) = ground_ {
            let size = piece.size();
            let top = Aabb::new(
                vec3(piece.min.x, piece.max.y, piece.min.z),
                vec3(piece.max.x, piece.max.y, piece.max.z),
            );
            let stood = crate::world::laid(&top);

            scene.push_textured(
                ground_.bed_plane,
                ground_.bed,
                &Transform::at(stood.at)
                    .with_rotation(stood.turn)
                    .with_scale(vec3(size.x, 1.0, size.z)),
                crate::aim::BED_SAND,
                // no highlight, for the shores' reason: a broad one on a
                // surface this size is a lit path down the middle of it
                crate::aim::VOID,
            );
        }
    }

    if let Some(ground_) = ground_ {
        // the stones lying in it, two thirds buried the way the
        // garden's are, since a stone in a river bed is mostly in it
        for (at, size, turn, cut_) in stones(reaches, eye) {
            let (stood, turned) = crate::world::stood(
                at + Vec3::Y * (size.y * (0.5 - crate::garden::BURIED)),
                turn,
            );

            scene.push_material(
                ground_.stones[cut_],
                &Transform::at(stood).with_rotation(turned).with_scale(size),
                crate::aim::RIVER_STONE,
                // **No highlight on a stone under water.** A pebble is
                // flatter than a boulder and its top face is square to
                // the sun, so the garden's pinpoint came back off every
                // one of them at once: a bed of white chips. What
                // glitters here is the surface over them.
                crate::aim::VOID,
            );
        }
    }

    // **And the sand, which is the whole ball.** Spec 0195 took the
    // field's flat ground away and its ring of hills with it, because a
    // ball has no edge to hide and its horizon is the curve. This place
    // kept both until 2026-12-22: a slab three hundred metres across
    // following the eye, with 56 hills standing round it at a fixed
    // bearing to hide the slab's edge. Jake, flying over it, *what is
    // this ring of solid grey and brown rectangle*, which is the two of
    // them seen from four hundred metres up.
    if let (Some(ground_), Some(ball)) = (ground_, ground_.and_then(|g| g.ball)) {
        scene.push_textured(
            ball,
            ground_.field,
            &Transform::at(crate::world::middle()),
            crate::aim::ELYSIUM_FIELD,
            // no highlight, for the shores' reason below
            crate::aim::VOID,
        );
    }

    for piece in near.iter().chain(far.iter()) {
        let sunk = Aabb::new(piece.min - Vec3::Y * sunk, piece.max - Vec3::Y * sunk);

        scene.push_material(cube, &lying_at(&sunk), crate::aim::SHORE, crate::aim::MATTE);
    }

    // the wet band each side of it, laid on the sand and cut the same
    // way: a strip in one piece hangs where the shore under it has
    // followed the curve down, which is 0.88 of a metre of wet sand in
    // the air at each end
    for strip in waterline(reaches) {
        for piece in cut(&strip) {
            scene.push_material(
                cube,
                &lying_at(&piece),
                crate::aim::WET_SAND,
                crate::aim::MATTE,
            );
        }
    }

    if let Some(ground_) = ground_ {
        for (plane, shore) in ground_.shores.iter().copied().zip([&near, &far]) {
            for piece in shore {
                let size = piece.size();

                // its own top, as a box of no thickness, so the plane
                // leans with the piece it is laid on rather than lying
                // flat across it
                let top = Aabb::new(
                    vec3(piece.min.x, piece.max.y, piece.min.z),
                    vec3(piece.max.x, piece.max.y, piece.max.z),
                );
                let stood = crate::world::laid(&top);

                scene.push_textured(
                    plane,
                    ground_.sand,
                    &Transform::at(stood.at)
                        .with_rotation(stood.turn)
                        .with_scale(vec3(size.x, 1.0, size.z)),
                    crate::aim::ELYSIUM_FIELD,
                    // no highlight, for the field ground's reason: a broad
                    // one on a hundred and fifty metres of sand with the
                    // sun low is a lit path down the middle that turns
                    // with you.
                    crate::aim::VOID,
                );
            }
        }
    }

    // **And the wheat on all of it, which is spec 0334's.** After the
    // ground and before the building, so what is drawn over a stalk is
    // the thing that is actually in front of it.
    if let Some(crop) = ground_.and_then(|g| g.crop) {
        let way = blowing();

        for stand in wheat(reaches, eye) {
            // the picture off the turn, the way the field picks a tuft's
            // blades: a stand that is turned differently is a different
            // stand, so one roll does both and neither has to be kept
            let picture = crop.ears[(stand.turn * 97.0) as usize % EARS];

            scene.push_textured(
                crop.stalk,
                picture,
                &{
                    // **Stood on the ball, like the field's own tufts.**
                    // A stand of wheat a hundred metres out on a plan is
                    // one and a half metres over the sand once that sand
                    // is a ball, which is a crop floating off the ground.
                    let (stood, turned) = crate::world::stood(stand.at, stand.turn);
                    // **And leaned downwind, about its own foot.** The
                    // axis is across the wind in the ground's own tangent
                    // plane rather than in the stand's, because every
                    // stand is spun a different way about the upright and
                    // a lean in its own frame is a crop blowing fifty
                    // ways at once. The mesh runs nought to one in y, so
                    // turning it about where it is put is turning it
                    // about its foot.
                    let across = crate::world::stands_at(stood) * vec3(-way.y, 0.0, way.x);
                    let blown = glam::Quat::from_axis_angle(across, gust(stand.at, since)) * turned;

                    Transform::at(stood).with_rotation(blown).with_scale(vec3(
                        WHEAT_WIDE * stand.size,
                        WHEAT_TALL * stand.size,
                        WHEAT_WIDE * stand.size,
                    ))
                },
                // its own gold, per [`WHEAT_SHADES`]. The alpha is left
                // alone: `mesh.wgsl` cuts a texel out only on a draw whose
                // own alpha is a whole one, so dimming that would turn the
                // cutout off and draw the picture's empty half.
                (crate::aim::ELYSIUM_WHEAT * stand.shade).with_w(1.0),
                crate::aim::NO_SHINE,
            );
        }
    }

    // **And the end of the lane: the house, its roof, and the trees
    // that line the way up to it.** Spec 0334. After the crop, because
    // the crop stands in front of all three of them.
    for wall in walls(reaches) {
        scene.push_material(
            cube,
            &lying_at(&wall),
            crate::aim::ELYSIUM_HOUSE,
            crate::aim::MATTE,
        );
    }

    for (middle, size, lean) in roof(reaches) {
        scene.push_material(
            cube,
            &{
                let at = crate::world::placed(middle);

                Transform::at(at)
                    .with_rotation(crate::world::stands_at(at) * glam::Quat::from_rotation_x(lean))
                    .with_scale(size)
            },
            crate::aim::ELYSIUM_TILES,
            crate::aim::MATTE,
        );
    }

    if let Some(gable) = ground_.and_then(|g| g.gable) {
        for (middle, size, turn) in gables(reaches) {
            scene.push_material(
                gable,
                &{
                    let (at, turned) = crate::world::stood(middle, turn);

                    Transform::at(at).with_rotation(turned).with_scale(size)
                },
                crate::aim::ELYSIUM_HOUSE,
                crate::aim::MATTE,
            );
        }
    }

    if let Some(trees) = ground_.and_then(|g| g.cypress) {
        for (foot, tall, kind) in cypresses(reaches).into_iter().chain(groves(reaches, eye)) {
            scene.push_material(
                trees[kind % CYPRESS_KINDS],
                &{
                    let (at, turned) = crate::world::stood(foot, 0.0);

                    Transform::at(at)
                        .with_rotation(turned)
                        .with_scale(Vec3::splat(tall))
                },
                crate::aim::CYPRESS,
                // no highlight: a cypress is foliage, and a pinpoint on
                // a shape this close to a cylinder smears into a lit
                // stripe down the whole length of it
                crate::aim::NO_SHINE,
            );
        }
    }

    // **The porch, which is what makes the house a house at two hundred
    // metres.** Its posts are the colonnade's own column at a tenth the
    // size, since the ruin is what this would be if nobody kept it.
    for block in porch_blocks(reaches) {
        scene.push_material(
            cube,
            &lying_at(&block),
            crate::aim::ELYSIUM_HOUSE,
            crate::aim::MATTE,
        );
    }

    for foot in porch_posts(reaches).iter().copied() {
        let Some(column) = column else {
            break;
        };

        scene.push_material(
            column,
            &{
                let (at, turned) = crate::world::stood(foot + Vec3::Y * (PORCH_TALL * 0.5), 0.0);

                Transform::at(at)
                    .with_rotation(turned)
                    .with_scale(vec3(PORCH_POST, PORCH_TALL, PORCH_POST))
            },
            crate::aim::ELYSIUM_HOUSE,
            // no highlight on a turned shaft, per the colonnade's own
            crate::aim::VOID,
        );
    }

    // the opening's own depth, which is what makes it a hole rather
    // than a patch, and the band round it standing clear of the wall
    for block in reveal(reaches) {
        scene.push_material(
            cube,
            &lying_at(&block),
            crate::aim::ELYSIUM_REVEAL,
            crate::aim::MATTE,
        );
    }

    for block in surround(reaches) {
        scene.push_material(
            cube,
            &lying_at(&block),
            crate::aim::ELYSIUM_SURROUND,
            crate::aim::MATTE,
        );
    }

    // and the leaf, standing open against the return
    {
        let (middle, size, swung) = leaf(reaches);

        scene.push_material(
            cube,
            &{
                let (at, turned) = crate::world::stood(middle, swung);

                Transform::at(at).with_rotation(turned).with_scale(size)
            },
            crate::aim::ELYSIUM_LEAF,
            crate::aim::MATTE,
        );
    }

    // and the light in the doorway, which is a colour past one and so
    // needs nothing shining on it
    {
        let lit = doorlight(reaches);

        scene.push_material(
            cube,
            &lying_at(&lit),
            crate::aim::ELYSIUM_DOORLIGHT,
            crate::aim::VOID,
        );
    }

    crate::glass::draw(scene, reaches, since, eye, fold, placing(reaches), meshes);

    // **And the two walls the wing borrows from its neighbours.** It has
    // no neighbours here, so the storey above stood on air along its
    // whole north edge: Jake, on the sand, *the building from the elysium
    // side is floating.* See `glass::borrowed_walls`, which leaves the
    // stair's bay open because that is the way out.
    for wall in crate::glass::borrowed_walls(reaches) {
        let wall = placing(reaches).box_of(wall);

        scene.push_material(
            cube,
            &lying_at(&wall),
            crate::aim::GLASS_WALL,
            crate::aim::MATTE,
        );
    }

    // and the water over the bed, which is the only thing here that is not
    // a thing you stand on. Drawn from `sea`'s own surface where the
    // renderer has it, per spec 0103: a quad is a lid.
    match ground_.and_then(|g| g.sea) {
        // **A mirror in it when the game hung one**, per engine spec 0159
        // and spec 0344. One draw and not the pond's two: the water shader
        // takes the picture, the angle, the colour and the depth together,
        // where the pond lays its own sheet over a pane of plain glass.
        Some(mesh) => match ground_.and_then(|g| g.gives_back) {
            Some(picture) => scene.water_glass(
                mesh,
                picture,
                &Transform::at(Vec3::ZERO),
                crate::aim::SHALLOWS,
                crate::aim::WET,
            ),
            None => scene.push_material(
                mesh,
                &Transform::at(Vec3::ZERO),
                crate::aim::SHALLOWS,
                crate::aim::WET,
            ),
        },
        None => {
            let (surface, size) = water(reaches);

            scene.push_material(
                cube,
                &{
                    let (at, turned) = crate::world::stood(surface, 0.0);

                    Transform::at(at)
                        .with_rotation(turned)
                        .with_scale(vec3(size.x, 0.02, size.y))
                },
                crate::aim::SHALLOWS,
                crate::aim::MATTE,
            );
        }
    }

    // and the colonnade on the far shore, which is the garden
    let Some(column) = column else {
        return;
    };

    let block = |scene: &mut blitzkit::renderer::scene::Scene, box_: Aabb, tint| {
        scene.push_material(cube, &lying_at(&box_), tint, crate::aim::MATTE);
    };

    // the steps it is set on, cut to the curve like the sand under them
    // per [`cut`], then what stands on them
    for step in stylobate(reaches).iter().flat_map(cut) {
        block(scene, step, crate::aim::RUIN_SHADE);
    }

    for (n, (stood, upright)) in columns(reaches).into_iter().enumerate() {
        // **The base is there either way.** A fallen column leaves its
        // footing: a bare patch in the run says nothing fell, it says
        // somebody forgot to draw one.
        let wide = COLUMN_WIDE + BASE_OUT * 2.0;

        block(
            scene,
            Aabb::from_center_size(
                stood + Vec3::Y * BASE_TALL * 0.5,
                vec3(wide, BASE_TALL, wide),
            ),
            crate::aim::RUIN_SHADE,
        );

        if !upright {
            for drum in drums(stood, n) {
                scene.push_material(
                    column,
                    &{
                        let at = crate::world::placed(drum.center());

                        Transform::at(at)
                            .with_rotation(
                                crate::world::stands_at(at)
                                    * glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                            )
                            .with_scale(vec3(COLUMN_WIDE, drum.size().x, COLUMN_WIDE))
                    },
                    crate::aim::RUIN_SHADE,
                    crate::aim::MATTE,
                );
            }

            continue;
        }

        let shaft = COLUMN_TALL - BASE_TALL - CAPITAL_TALL;

        scene.push_material(
            column,
            &{
                let (at, turned) =
                    crate::world::stood(stood + Vec3::Y * (BASE_TALL + shaft * 0.5), 0.0);

                Transform::at(at).with_rotation(turned).with_scale(vec3(
                    COLUMN_WIDE,
                    shaft,
                    COLUMN_WIDE,
                ))
            },
            crate::aim::RUIN,
            // no highlight on a turned shaft, for `glass::draw_the_room`'s
            // reason: a point lamp on a cylinder bands every one of them at
            // its own height.
            crate::aim::VOID,
        );

        let capital = COLUMN_WIDE + CAPITAL_OUT * 2.0;

        block(
            scene,
            Aabb::from_center_size(
                stood + Vec3::Y * (COLUMN_TALL - CAPITAL_TALL * 0.5),
                vec3(capital, CAPITAL_TALL, capital),
            ),
            crate::aim::RUIN,
        );
    }

    // and what it still carries across the top
    for span in architraves(reaches) {
        block(scene, span, crate::aim::RUIN);
    }
}

/// The colonnade on the far shore: how tall a column stands, how thick, how
/// far apart they are set and how many there are.
///
/// **A row of columns and nothing holding them up.** Spec 0133 asks for a
/// garden with nobody in it, and the thing that makes a garden read as one
/// without a single figure is something built standing in it with no use
/// left. This is the one shape in that language this building already owns:
/// `glass::column_mesh`, the same lathe the room you came from is full of.
///
/// Set across the way you walk in, so you come out of the water looking
/// down the length of it rather than at one end.
pub const COLUMN_TALL: f32 = 5.4;
pub const COLUMN_WIDE: f32 = 0.78;
pub const COLUMN_APART: f32 = 4.6;
pub const COLUMNS: usize = 15;

/// What a column is made of, which is four things and not one.
///
/// **A shaft on its own is a post.** The first build stood fifteen bare
/// cylinders of the shore's own colour on the shore's own sand, and from
/// the water they read as a fence: nothing under them to say they were
/// set, nothing over them to say they carried anything. Jake, looking at
/// that from halfway across: the other side of the sphere needs filling
/// out.
///
/// These are the pieces the eye reads a column by. The shaft keeps the
/// lathe; the rest are blocks, which is what they are in stone.
pub const BASE_TALL: f32 = 0.42;
pub const BASE_OUT: f32 = 0.17;
pub const CAPITAL_TALL: f32 = 0.40;
pub const CAPITAL_OUT: f32 = 0.23;

/// The stepped platform the whole run is set on.
///
/// **Because a building begins below the floor you walk on.** A column
/// rising straight out of sand has been dropped there. Three steps say
/// somebody levelled this ground first, and they give the run a line along
/// its foot that reads from across the water, where a column at that
/// distance is four pixels wide and its footing is the only thing with any
/// length to it.
pub const STEPS: usize = 3;
pub const STEP_RISE: f32 = 0.26;
pub const STEP_TREAD: f32 = 0.52;

/// What survives across the top, where anything does.
///
/// **Some of it and not all.** A full entablature is a building in repair
/// and this one is not; none of it is a row of posts again. What carries
/// is a handful of runs with gaps torn in them, which is the shape that
/// says there was once a roof here without claiming there still is.
pub const ARCHITRAVE_TALL: f32 = 0.74;
pub const ARCHITRAVE_DEEP: f32 = 1.12;

/// How many pieces a fallen column lies in.
///
/// **It broke, it did not topple.** A whole cylinder on the ground is a
/// pipe somebody put down, which is the note already in this file; drums
/// with gaps between them is a column that came apart where its courses
/// were.
pub const DRUMS: usize = 5;

/// How wide the wet strip is where each shore meets the water.
pub const WETTED: f32 = 1.3;

/// Those two strips, one along each shore's water edge.
///
/// **Because a shore is not an edge.** Sand meeting water on a ruled line
/// is a floor plan; what says water has been here is a band of darker
/// ground beside it that is not quite the same shape as the water. This
/// is drawn flat and untextured on purpose: wet sand is smoother than dry
/// and takes the grain out of it, so the one place here that wants no
/// texture is this.
pub fn waterline(reaches: f32) -> [Aabb; 2] {
    let (near, far) = shores(reaches);
    // proud by a hair, per the note on the sand: a strip at the shore's own
    // height is two exposed faces in one plane
    let up = 0.006;

    [
        Aabb::new(
            vec3(near.min.x, near.max.y, near.min.z),
            vec3(near.max.x, near.max.y + up, near.min.z + WETTED),
        ),
        Aabb::new(
            vec3(far.min.x, far.max.y, far.max.z - WETTED),
            vec3(far.max.x, far.max.y + up, far.max.z),
        ),
    ]
}

/// The water, as the engine simulates it.
///
/// **One account of it.** [`water`] says where the still surface is and
/// how far it reaches, which is what `wading` and the tests ask; this is
/// that, handed to `blitzkit::water::Water` so the surface has a shape.
/// It was one flat quad of a single colour, which from the shore was a
/// sheet of painted glass with a ruled edge.
///
/// **Sixty-four cells along a hundred and fifty metres**, which is a step
/// of a little over two. That is coarse for a wave and right for this:
/// spec 0133 calls this water a distance rather than an object, you are
/// never looking into it, and the fine detail of a surface is the chop,
/// which shades rather than moves. The pond spends seventy-two cells on
/// thirty metres because you stand over it.
pub const SEA_CELLS: u32 = 64;
/// Slower and longer than the pond's, which is what a width of water does
/// against a basin: `pond::RUNS` is 1.9 over thirty metres.
pub const SEA_RUNS: f32 = 2.6;
pub const SEA_SETTLES: f32 = 0.62;
/// Rougher than the pond's `CALM` and short of the engine's own `CHOP`,
/// because this is open and shallow and the sun is on it.
pub const SEA_CHOP: f32 = 0.52;

/// The water's surface, bent onto the ball.
///
/// **Because the lake was the one thing out here still on a plane.**
/// `blitzkit::water::Water` runs its simulation on a flat grid and
/// `Water::surface` hands back a flat sheet, which is drawn at the
/// identity. That was invisible while the sand under it was a flat slab
/// too. The day the sand was cut to the curve it stopped being: measured
/// against the shore beside it, the water stood 0.386 of a metre over the
/// sand at its own middle and 1.088 at its ends, which is a lake heaped up
/// in the air at both ends of a beach.
///
/// Bent here and not in the engine. The baths' pool and the garden's pond
/// are a few metres across and a fraction of a millimetre of sagitta
/// apiece; this one is 150 by 35 and is the only water in the project big
/// enough to know the world is round. The grid stays flat, which is what
/// the simulation wants and what every ripple in it is written in, and
/// only the mesh it hands over is carried onto the ball.
pub fn sea_laid(sea: &blitzkit::water::Water) -> blitzkit::mesh::MeshData {
    let mut mesh = sea.surface();

    for vertex in &mut mesh.vertices {
        let at = crate::world::placed(Vec3::from(vertex.position));
        let turn = crate::world::stands_at(at);

        vertex.position = at.to_array();
        vertex.normal = (turn * Vec3::from(vertex.normal)).to_array();
    }

    mesh
}

/// Where the crossing's mirror hangs: a point on the water and which way
/// it faces.
///
/// **On the ball and not at `Vec3::Y`.** The pond is a flat world's pond
/// and its plane is the world's own up; this water lies on a sphere, so
/// the plane is the one that touches the ball under the middle of it. The
/// surface itself curves away from that plane by 0.88 of a metre at each
/// end, per [`sea_laid`], which the reflection carries as a slip of about
/// twice that at the far corners and nothing at all in the middle.
pub fn mirror_plane(reaches: f32) -> (Vec3, Vec3) {
    let on = crate::world::placed(water(reaches).0);

    (on, crate::world::up_at(on))
}

/// Whether the crossing is worth reflecting this frame.
///
/// **A reflection is a whole pass over the scene**, per engine spec 0091,
/// and the engine draws every mirror it is handed, so the asking is the
/// game's. The same two questions the field's pond asks: whether it is in
/// front of you and whether you are near enough for it to be worth
/// anything.
///
/// **Half the crossing's width for the sphere**, which is [`pond::gives_back`]'s
/// reason: a frustum holds a sphere it is standing inside, so asking about
/// the whole 150 metres of it would buy a reflection of water behind your
/// head from anywhere in this place.
///
/// [`pond::gives_back`]: crate::pond::gives_back
pub fn gives_back(reaches: f32, camera: &blitzkit::camera::Camera, from: Vec3) -> bool {
    let (on, _) = mirror_plane(reaches);
    let (_, size) = water(reaches);

    from.distance(on) <= REFLECTS_WITHIN && camera.frustum().holds_sphere(on, size.y * 0.5)
}

/// How near you have to be for the crossing to be worth reflecting.
///
/// **Three hundred metres, which is this whole place.** The field's pond
/// is twelve metres across and stops at 120; this is 150 by 35 and is the
/// thing the place is built round, in frame from the stair, from the
/// colonnade, from the lane and from the air. Past here the far country
/// is what you are looking at and the water is a band at the bottom of
/// the frame.
pub const REFLECTS_WITHIN: f32 = 300.0;

pub fn sea(reaches: f32) -> blitzkit::water::Water {
    let (middle, size) = water(reaches);
    let mut sea = blitzkit::water::Water::new(middle, size, DEEP, SEA_CELLS);

    sea.damping = SEA_SETTLES;
    sea.speed = SEA_RUNS;
    sea.chop = SEA_CHOP;

    sea
}

/// How big one tile of the shore's sand is, and the texture's own size.
///
/// **Because a cube's face wears one tile however big the face is.** The
/// two shores are boxes 150 metres by 75 and by 6, drawn as boxes, so the
/// whole of each was a single untextured span: the flattest thing in the
/// frame, and the reason a hard straight line is all that separated the
/// sand from the water. Laid as a plane with its own tile count, per
/// `room::tiled_plane`, a metre and a half of sand is a metre and a half
/// of sand wherever it is.
///
/// **Four metres, which is `field::TILE`'s number for `field::TILE`'s
/// reason.** At 1.6 the shore wore ninety-odd copies of one square across
/// its width and read as a grid: a tiling texture shows its tile at the
/// distance where one tile is a few pixels, and the only cure that costs
/// nothing is fewer of them.
pub const SAND: u32 = 128;
pub const SAND_TILE: f32 = 4.0;

/// The bed's own picture, and how big one tile of it is.
///
/// **Closer than the beach's, because you stand over it.** The shore is
/// walked along and read at ten metres; the bed is looked straight down
/// into from a metre up through a third of a metre of water, and at the
/// shore's four metres a tile is three strides across and has nothing in
/// it that reads as the bottom of a river.
pub const BED: u32 = 256;
pub const BED_TILE: f32 = 3.0;

/// How far apart the ripples the current leaves in the sand are, as a
/// share of one tile, and how deep they read.
///
/// **Across the crossing and not along it.** Ripples in a bed stand
/// square to the water going over them, and this water goes the length
/// of the crossing, so the ridges run the way you wade. A quarter of a
/// metre apart is what the shallow end of a river does.
pub const BED_RIPPLES: f32 = 8.0;
pub const BED_RIDGE: f32 = 0.13;

/// A river bed, as a tiling texture.
///
/// **Ridges, gravel and grain, in that order of how far off they read.**
/// Through water everything fine is gone by a few metres and what is
/// left is the shape of the bottom, so the ripples carry the picture and
/// the rest is what holds up when you are standing in it. The crests
/// wander along their own length, the way spec 0043's chop does, because
/// six straight lines are corduroy and so is one.
pub fn bed_face(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let under = [198u8, 188, 167];
    let mut pixels = Vec::with_capacity((BED * BED * 4) as usize);

    for n in 0..BED * BED {
        let (x, z) = ((n % BED) as f32, (n / BED) as f32);
        let turn = std::f32::consts::TAU / BED as f32;
        // the ridges, with their crests bent along themselves and a
        // slow drift under the lot so one tile is not one pattern
        let wander = (z * turn * 2.0).sin() * 1.9 + (z * turn * 5.0).sin() * 0.8;
        let ridge = (x * turn * BED_RIPPLES + wander).sin() * BED_RIDGE
            // and a second set across the first at a shallow angle, so
            // the pattern is a bed and not corduroy: one wave however
            // bent is still one wave, which is spec 0043's own lesson
            + ((x * 0.91 + z * 0.41) * turn * 5.0).sin() * BED_RIDGE * 0.5;
        let drift = ((x * turn).sin() * (z * turn * 2.0).cos()
            + (x * turn * 3.0).cos() * (z * turn).sin())
            * 0.05;

        for one in under {
            pixels.push(((one as f32) * (1.0 + ridge + drift)).clamp(0.0, 255.0) as u8);
        }

        pixels.push(255);
    }

    // the gravel: a few hundred stones of two or three centimetres,
    // darker than the sand they are sitting in, each a blob rather than
    // a pixel so it survives a mip
    for _ in 0..BED * BED / 90 {
        let x = (roll(next()) * BED as f32) as i32;
        let z = (roll(next()) * BED as f32) as i32;
        let wide = 1 + (roll(next()) * 2.5) as i32;
        let lit = 0.62 + roll(next()) * 0.5;

        for down in -wide..=wide {
            for along in -wide..=wide {
                if along * along + down * down > wide * wide {
                    continue;
                }

                let at = (((z + down).rem_euclid(BED as i32) * BED as i32
                    + (x + along).rem_euclid(BED as i32))
                    * 4) as usize;

                for (n, one) in under.iter().enumerate() {
                    pixels[at + n] = ((*one as f32) * lit).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    // and the grain, which is the shore's own and is what the last
    // metre of it reads as
    for _ in 0..BED * BED / 6 {
        let x = (roll(next()) * BED as f32) as u32;
        let z = (roll(next()) * BED as f32) as u32;
        let lit = 0.88 + roll(next()) * 0.24;
        let at = ((z.min(BED - 1) * BED + x.min(BED - 1)) * 4) as usize;

        for n in 0..3 {
            pixels[at + n] = ((pixels[at + n] as f32) * lit).clamp(0.0, 255.0) as u8;
        }
    }

    blitzkit::texture::TextureData::from_pixels(BED, BED, pixels)
}

/// Sand, as a tiling texture.
///
/// **Grains and not strokes.** `field::turf` lays short strokes every way
/// at once because that is what grass does to the light; sand has no
/// direction, so this is specks over a ground with a little drift of
/// darker and lighter in patches, which is what keeps a tiled plane from
/// reading as a grid at a distance.
pub fn sand(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let under = [206u8, 196, 176];
    let mut pixels = Vec::with_capacity((SAND * SAND * 4) as usize);

    // the ground, with a slow drift over it so the tile has large shapes in
    // it as well as small ones. Two sines of different periods, which do not
    // repeat against each other inside one tile but do at its edge.
    for n in 0..SAND * SAND {
        let (x, z) = ((n % SAND) as f32, (n / SAND) as f32);
        let turn = std::f32::consts::TAU / SAND as f32;
        let drift = ((x * turn * 2.0).sin() * (z * turn).cos()
            + (x * turn).cos() * (z * turn * 3.0).sin())
            * 0.014;

        for one in under {
            pixels.push(((one as f32) * (1.0 + drift)).clamp(0.0, 255.0) as u8);
        }

        pixels.push(255);
    }

    // and the grains
    for _ in 0..SAND * SAND / 5 {
        let x = (roll(next()) * SAND as f32) as u32;
        let z = (roll(next()) * SAND as f32) as u32;
        let lit = 0.84 + roll(next()) * 0.3;
        let at = ((z.min(SAND - 1) * SAND + x.min(SAND - 1)) * 4) as usize;

        for (n, one) in under.iter().enumerate() {
            pixels[at + n] = ((*one as f32) * lit).clamp(0.0, 255.0) as u8;
        }
    }

    blitzkit::texture::TextureData::from_pixels(SAND, SAND, pixels)
}

/// How big one tile of the field is, and the picture's own size.
///
/// **Its own number and not the shore's.** [`SAND_TILE`] is the beach,
/// laid on two boxes you walk the length of; this is the ground past
/// them, which is the world's whole ball. They are the same question
/// asked of two surfaces and the answers are free to differ: the field
/// wants a longer tile, because what it is drawn for is the look of it
/// from the air and a short one has nothing in it at that range.
///
/// Sixteen metres at 1024, which is 64 pixels to the metre against the
/// sand's 32, so the near ground gained detail as the tile grew.
pub const FIELD: u32 = 2048;
pub const FIELD_TILE: f32 = 48.0;

/// How far the field's patches carry either side of its own colour.
///
/// **Because the thing that was missing is contrast and not scale.** The
/// sand carries a drift of two sines at 0.014, a tenth of a level of
/// output, and the ball wore it over the whole world: from 45 metres up
/// this place was one flat mauve plain with a teal rectangle on it, which
/// is written down in spec 0133 as what the fourth picture says. Laying
/// that same drift over 40 metres instead of 4 changed nothing anybody
/// could see — the picture is in spec 0343 — and the air itself takes
/// another quarter of what is left out of ground three hundred metres
/// off, per [`crate::sky::HAZES_BY`].
///
/// A fifth either way, which is a crop in patches rather than a crop in
/// stripes: at 0.4 the ground read as cloud shadow with no cloud over it.
pub const FIELD_PATCHES: f32 = 0.2;

/// And how far one pixel of stubble falls either side of its patch.
pub const FIELD_STUBBLE: f32 = 0.07;

/// One lattice corner's own number, nought to one, wrapped at `cells` so
/// the picture meets itself at its edge.
fn corner(cells: u32, along: u32, down: u32, seed: u32) -> f32 {
    let mut n =
        (along % cells).wrapping_mul(0x27D4_EB2D) ^ (down % cells).wrapping_mul(0x1656_67B1) ^ seed;

    n ^= n >> 15;
    n = n.wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    n ^= n >> 15;

    (n % 10_000) as f32 / 10_000.0
}

/// A field of soft blobs `cells` across the tile, read at a point in it.
///
/// **Blobs and not waves.** Two sines over a tile draw a swirl with a
/// middle, and a swirl eight metres across repeated over a world is the
/// one shape nobody can unsee. A lattice of numbers eased between has no
/// shape of its own, which is the whole of what is wanted here: ground
/// that is not the same twice and is not anything either.
fn blobs(cells: u32, along: f32, down: f32, seed: u32) -> f32 {
    let (x, z) = (along * cells as f32, down * cells as f32);
    let (ix, iz) = (x.floor(), z.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fz) = (ease(x - ix), ease(z - iz));
    let (ix, iz) = (ix as u32, iz as u32);
    let at = |x: u32, z: u32| corner(cells, x, z, seed);
    let near = at(ix, iz) * (1.0 - fx) + at(ix + 1, iz) * fx;
    let far = at(ix, iz + 1) * (1.0 - fx) + at(ix + 1, iz + 1) * fx;

    near * (1.0 - fz) + far * fz
}

/// How coarse each run of blobs is and what it is worth in the sum.
///
/// **Five runs, the longest eight metres.** One tile is as long a shape as
/// a tiling picture can hold, and the eye finds the join at that length,
/// so the longest run here is half of it and the rest fall by thirds. What
/// comes out has something in it at every size from eight metres down to
/// a quarter of one, which is the range this is for: eight metres reads
/// from the air and a quarter of one reads under your feet.
pub const FIELD_RUNS: [(u32, f32); 5] = [(2, 1.0), (4, 0.7), (8, 0.45), (24, 0.25), (64, 0.12)];

/// The field's ground, as a tiling picture.
///
/// **What the crop stands in, and what stands in for the crop.** Inside
/// [`WHEAT_REACH`] this is the floor under 20,000 stalks and barely shows;
/// past it it is the whole of the ground, and the field goes on to the
/// horizon as a painted one. So it carries both: stubble at the pixel for
/// the near half, and patches at two to eight metres for the far one.
///
/// **Two grounds mixed and not one dimmed.** A patch of crop and a patch
/// of bare earth are not the same colour darker: the crop is warm and the
/// earth beside it is grey. Mixing the pair by the patch turns the
/// variation that reads as light into variation that reads as ground.
pub fn field_face(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |n: u32| (n % 10_000) as f32 / 10_000.0;

    let stubble = [218.0f32, 203.0, 164.0];
    let earth = [182.0f32, 176.0, 170.0];
    let worth: f32 = FIELD_RUNS.iter().map(|(_, worth)| worth).sum();
    let mut pixels = Vec::with_capacity((FIELD * FIELD * 4) as usize);

    for n in 0..FIELD * FIELD {
        let along = (n % FIELD) as f32 / FIELD as f32;
        let down = (n / FIELD) as f32 / FIELD as f32;
        let patch = FIELD_RUNS
            .iter()
            .enumerate()
            .map(|(run, (cells, each))| {
                each * blobs(*cells, along, down, seed ^ (run as u32 * 977))
            })
            .sum::<f32>()
            / worth;
        let speck = 1.0 + (roll(next()) - 0.5) * 2.0 * FIELD_STUBBLE;
        let lit = (1.0 + (patch - 0.5) * 2.0 * FIELD_PATCHES) * speck;

        for (one, other) in stubble.iter().zip(earth.iter()) {
            let mixed = other + (one - other) * patch;

            pixels.push((mixed * lit).clamp(0.0, 255.0) as u8);
        }

        pixels.push(255);
    }

    blitzkit::texture::TextureData::from_pixels(FIELD, FIELD, pixels)
}

/// How far back from the water's edge the colonnade stands.
///
/// Past the far shore's own width, so you walk out of the water, up the
/// shore, and then to it rather than straight into it.
pub const COLONNADE_BACK: f32 = 16.0;

/// Which of them are still standing.
///
/// **Not every other one.** A gap on a beat is a pattern and reads as
/// design; what a ruin looks like is a run of them standing and then two
/// missing and then one. These are picked by hand because fifteen is few
/// enough to pick by hand, and a rule that made them look accidental would
/// be a rule nobody could check.
pub fn standing(n: usize) -> bool {
    !matches!(n, 3 | 4 | 9 | 12)
}

/// Where each column of the colonnade stands, with whether it is upright.
///
/// A fallen one lies where it stood, along the row, which is where a column
/// goes when it goes: outward would be a column somebody pushed.
/// How far behind the front row the second one stands, and how many of it
/// there are.
///
/// **Because one row is a fence however well it is built.** With the
/// columns given their bases and capitals the run read as architecture and
/// still had nothing behind it: between every pair you saw sand to the
/// horizon, so the whole far side was one line deep. A second row two bays
/// back puts a standing column in most of those gaps, and walking changes
/// which, which is the only thing that says depth without saying it.
///
/// Two bays and not one. At one the two rows read as a thick wall; at two
/// there is room to be between them, which is what a peristyle is for.
pub const ROWS_BACK: f32 = COLUMN_APART * 2.0;

/// Which of the back row are standing.
///
/// **Offset from the front's gaps on purpose.** The front is down at 3, 4,
/// 9 and 12; if the back were down in the same places you would see
/// through both at once and the second row would have bought nothing. What
/// it is down at instead is a different run of the same shape.
pub fn behind_standing(n: usize) -> bool {
    !matches!(n, 1 | 6 | 7 | 13)
}

/// The back row itself, set out like the front and two bays behind it.
pub fn behind(reaches: f32) -> Vec<(Vec3, bool)> {
    colonnade(reaches)
        .into_iter()
        .enumerate()
        .map(|(n, (stood, _))| {
            let foot = vec3(stood.x, stood.y, stood.z - ROWS_BACK);

            (
                foot,
                behind_standing(n) || across_the_lane(reaches, foot, n),
            )
        })
        .collect()
}

/// Both rows, which is what everything that draws or stands on them wants.
pub fn columns(reaches: f32) -> Vec<(Vec3, bool)> {
    let mut out = colonnade(reaches);

    out.extend(behind(reaches));
    out
}

/// How high the colonnade's own floor stands over the shore.
///
/// Named once because the steps, the columns, the fallen drums and the
/// boxes you walk into all need it, and five places saying `STEPS as f32 *
/// STEP_RISE` is five places to get it wrong one at a time.
pub fn stands_on() -> f32 {
    STEPS as f32 * STEP_RISE
}

/// The stepped platform, widest at the bottom.
///
/// Each step oversails the one above by [`STEP_TREAD`] on every side, so
/// the run has a moulded foot rather than an edge.
pub fn stylobate(reaches: f32) -> Vec<Aabb> {
    let stood = colonnade(reaches);
    let (first, last) = (stood[0].0, stood[COLUMNS - 1].0);
    let half = COLUMN_WIDE * 0.5 + BASE_OUT + STEP_TREAD;

    (0..STEPS)
        .map(|n| {
            // the bottom step is the widest, so the count runs the other way
            let out = (STEPS - n) as f32 * STEP_TREAD;
            let low = n as f32 * STEP_RISE;

            Aabb::new(
                // back far enough for the second row, which stands on this
                // too: a platform that stopped at the front row would leave
                // the row behind it rising out of sand
                vec3(
                    first.x - half - out,
                    low - 0.4,
                    first.z - half - out - ROWS_BACK,
                ),
                vec3(last.x + half + out, low + STEP_RISE, last.z + half + out),
            )
        })
        .collect()
}

/// Whether the run still carries its architrave over the bay that starts
/// at column `n`.
///
/// **Only where both ends are up**, which is arithmetic rather than taste,
/// and then not over all of those: the gaps are what keep it from reading
/// as a building in repair.
///
/// **One long stretch and two fragments, not three goalposts.** The first
/// pick took out bay 6, which is the middle of the only four-column run
/// `standing` leaves: that split the one surviving piece into two single
/// bays, and a lintel on two columns on its own is a gateway. Seen from
/// the water it was three little arches in a row. The run 5 to 8 carries
/// whole now, and what is dropped is at the ends, where a single bay reads
/// as the last of something rather than as a thing in itself.
pub fn carries(n: usize) -> bool {
    standing(n) && standing(n + 1) && !matches!(n, 1 | 10)
}

/// What survives across the top of the run, bay by bay.
pub fn architraves(reaches: f32) -> Vec<Aabb> {
    let stood = colonnade(reaches);
    let deep = ARCHITRAVE_DEEP * 0.5;
    let top = stands_on() + COLUMN_TALL;

    (0..COLUMNS - 1)
        .filter(|n| carries(*n))
        .map(|n| {
            let (a, b) = (stood[n].0, stood[n + 1].0);

            Aabb::new(
                vec3(a.x, top, a.z - deep),
                vec3(b.x, top + ARCHITRAVE_TALL, b.z + deep),
            )
        })
        .collect()
}

/// A fallen column, lying along the run in pieces.
///
/// **Deterministic and not random.** The same stones are in the same
/// places every run, which is what makes a ruin a place rather than a
/// scatter: `n` is which column it was, and the two of them together pick
/// the drift off a short table.
pub fn drums(foot: Vec3, n: usize) -> Vec<Aabb> {
    let shaft = COLUMN_TALL - BASE_TALL - CAPITAL_TALL;
    let long = shaft / DRUMS as f32;
    let radius = COLUMN_WIDE * 0.5;
    // how far each drum rolled from where it would have landed, and how far
    // it strayed across the run. A line of touching cylinders is a pipe cut
    // into lengths; these fell.
    let drift = [0.0, 0.14, -0.09, 0.26, 0.05, -0.17];
    let stray = [0.0, -0.11, 0.18, -0.06, 0.13, 0.08];

    (0..DRUMS)
        .map(|k| {
            let step = (k as f32 + 0.5) * long * 1.1;
            let along = foot.x + radius + step + drift[(n + k) % drift.len()] * step;
            let across = foot.z + stray[(n * 2 + k) % stray.len()];
            // sunk, per the note on a cylinder laid on open ground
            let middle = vec3(along, stands_on() + radius * 0.62, across);
            let half = vec3(long * 0.5, radius, radius);

            Aabb::new(middle - half, middle + half)
        })
        .collect()
}

pub fn colonnade(reaches: f32) -> Vec<(Vec3, bool)> {
    let middle = at(reaches);
    let (_, far) = shores(reaches);
    let run = (COLUMNS - 1) as f32 * COLUMN_APART;

    (0..COLUMNS)
        .map(|n| {
            let along = n as f32 * COLUMN_APART - run * 0.5;
            let foot = vec3(middle.x + along, stands_on(), far.max.z - COLONNADE_BACK);

            (foot, standing(n) || across_the_lane(reaches, foot, n))
        })
        .collect()
}

/// Whether a column that fell from there would lie across the lane.
///
/// **The lane's own footprint keeping the ruin off it.** This building
/// already does it this way for the village's carts, the bridge's
/// abutment and the pond's stone: a thing in the way of a way is kept
/// out by the way's own box, not by a number somebody wrote down.
/// Spec 0334.
///
/// **And the one that blocks it is not the one beside it.** A column
/// falls along the row off its own foot, so it reaches three and a half
/// metres on. The back row's seventh stood four metres short of the way
/// up and lay straight across it: the walk from the water stopped at
/// the ruin, 27 metres from the door, which is what
/// `the_lane_is_walked_from_the_water_to_the_door` found.
///
/// It stands instead of being shifted. The ruin's own lists say which
/// are down and this says which of those cannot be, so a lane costs the
/// colonnade one fallen column and nothing else.
pub fn across_the_lane(reaches: f32, foot: Vec3, n: usize) -> bool {
    let lane = lane(reaches);

    drums(foot, n).iter().any(|drum| {
        drum.max.x > lane.min.x
            && drum.min.x < lane.max.x
            && drum.max.z > lane.min.z
            && drum.min.z < lane.max.z
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0344: the mirror hangs in the water and faces out of it.
    ///
    /// **A stone is in the water or it is on the beach.** The lattice
    /// is laid round the eye rather than inside the crossing, so a cell
    /// a stride past the waterline is a boulder sitting on dry sand
    /// with a third of it underground.
    #[test]
    fn every_stone_is_in_the_bed_and_within_reach_of_the_eye() {
        let reaches = reaches();
        let bed = bed(reaches);
        let eye = vec3(-37.7, 1.0, -49.0);
        let stones = stones(reaches, eye);

        assert!(stones.len() > 20, "{} stones in the crossing", stones.len());

        for (at, size, _, cut) in stones {
            assert!(
                at.x >= bed.min.x && at.x <= bed.max.x && at.z >= bed.min.z && at.z <= bed.max.z,
                "a stone at {:?} is outside the bed {:?} to {:?}",
                at,
                bed.min,
                bed.max
            );
            assert!(
                (at.x - eye.x).hypot(at.z - eye.z) <= STONES_REACH,
                "a stone at {:?} is further out than it is drawn",
                at
            );
            assert!(cut < 3, "a stone is cut {}, and there are three", cut);
            // **Flatter than it is wide.** A boulder's own proportions
            // put a third of a metre of rock in a third of a metre of
            // water and the crossing came out cobbled.
            assert!(
                size.y < size.x * 0.8 && size.y < size.z * 0.8,
                "a stone {:?} stands as tall as it is wide",
                size
            );
        }
    }

    /// **A stone belongs to its cell and not to where you saw it
    /// from.** Walking the length of the crossing and back would
    /// otherwise lay a fresh bed each way.
    #[test]
    fn the_stones_stay_where_they_were_when_you_walk_past() {
        let reaches = reaches();
        let here = stones(reaches, vec3(-37.7, 1.0, -49.0));
        let there = stones(reaches, vec3(-25.0, 1.0, -45.0));

        let shared: Vec<_> = here
            .iter()
            .filter(|(at, ..)| (at.x - -25.0f32).hypot(at.z - -45.0) <= STONES_REACH)
            .collect();

        assert!(shared.len() > 10, "{} stones in both views", shared.len());

        for one in shared {
            assert!(
                there.iter().any(|two| (two.0 - one.0).length() < 1.0e-4
                    && (two.1 - one.1).length() < 1.0e-4
                    && (two.2 - one.2).abs() < 1.0e-4
                    && two.3 == one.3),
                "the stone at {:?} is not there from twelve metres away",
                one.0
            );
        }
    }

    /// **The bed is sand and not mud, and it is not one tone.** Both
    /// halves were wrong on the first build: at the waterline's own
    /// tint over a picture of wet sand the crossing read as a mud floor
    /// between two pale banks, and a bed with nothing in it is the
    /// featureless wash this spec is about. The numbers are the tile's
    /// own, which is why the picture is read here rather than the
    /// constants.
    #[test]
    fn the_bed_s_picture_is_sand_with_something_in_it() {
        let picture = bed_face(0x5B17);
        let lit: Vec<f32> = picture.levels[0]
            .pixels
            .chunks(4)
            .map(|one| (one[0] as f32 + one[1] as f32 + one[2] as f32) / 3.0)
            .collect();
        let mean = lit.iter().sum::<f32>() / lit.len() as f32;
        let darkest = lit.iter().copied().fold(f32::MAX, f32::min);
        let lightest = lit.iter().copied().fold(0.0f32, f32::max);

        assert!(
            (140.0..=195.0).contains(&mean),
            "the bed's mean tone is {}, and sand is around 175",
            mean
        );
        assert!(
            lightest - darkest > 70.0,
            "the bed runs {} to {}, which is one tone",
            darkest,
            lightest
        );
    }

    /// **The ripples run the way you wade.** Ridges in a bed stand
    /// square to the water going over them, and this water runs the
    /// length of the crossing, so the picture repeats along x and holds
    /// its tone along z. Laid the other way round it is a ploughed
    /// field pointing across the river.
    #[test]
    fn the_bed_s_ripples_stand_across_the_current() {
        let picture = bed_face(0x5B17);
        let lit: Vec<f32> = picture.levels[0]
            .pixels
            .chunks(4)
            .map(|one| (one[0] as f32 + one[1] as f32 + one[2] as f32) / 3.0)
            .collect();
        // **How much of the tile is a wave of this many cycles**, read
        // along a line one way and then the other. A spread would not
        // do it: the crests wander far enough along their own length
        // that a column of the tile swings as widely as a row does,
        // and what tells the two directions apart is not how much the
        // tone moves but whether it comes back eight times.
        let cycles = |line: &[f32]| {
            let turn = std::f32::consts::TAU * BED_RIPPLES / line.len() as f32;
            let (mut by, mut up) = (0.0, 0.0);

            for (n, one) in line.iter().enumerate() {
                by += one * (turn * n as f32).cos();
                up += one * (turn * n as f32).sin();
            }

            by.hypot(up) / line.len() as f32
        };
        let across = (0..BED)
            .map(|z| cycles(&lit[(z * BED) as usize..((z + 1) * BED) as usize]))
            .sum::<f32>()
            / BED as f32;
        let along = (0..BED)
            .map(|x| {
                let line: Vec<f32> = (0..BED).map(|z| lit[(z * BED + x) as usize]).collect();

                cycles(&line)
            })
            .sum::<f32>()
            / BED as f32;

        assert!(
            across > along * 3.0,
            "the bed ripples {} across the current and {} along it",
            across,
            along
        );
    }

    /// **Both halves, because a plane is a point and a direction and
    /// either of them alone is a mirror somewhere else.** The arcade's
    /// pond is flat-world water and its normal is `Vec3::Y`; this one is
    /// on a ball, where up has leaned nine tenths of a degree away from
    /// the pole's by the time it reaches the crossing, and a reflection
    /// in a plane tilted by that much puts the far bank twice as far out.
    /// `Vec3::Y` here is what the control measured.
    #[test]
    fn the_crossing_s_mirror_lies_in_the_water_facing_up() {
        let reaches = reaches();
        let (on, facing) = mirror_plane(reaches);
        let surface = crate::world::placed(water(reaches).0);

        assert!(
            on.distance(surface) < 0.001,
            "the mirror is {:.3} metres off the water it is meant to be in",
            on.distance(surface)
        );
        assert!(
            facing.dot(crate::world::up_at(on)) > 0.9999,
            "the mirror faces {:.3} off the world's own up here",
            facing.angle_between(crate::world::up_at(on)).to_degrees()
        );
    }

    /// Spec 0344: and is only asked for when it is worth a pass.
    ///
    /// **A reflection is a whole pass over the scene**, per engine spec
    /// 0091, and this frame costs about three milliseconds of the
    /// seventeen it has. The same three asks the field's pond answers,
    /// per spec 0129: standing at it, turned away from it, and from far
    /// enough off that the water is a band at the bottom of the frame.
    #[test]
    fn the_crossing_gives_back_only_what_is_looked_at() {
        let reaches = reaches();
        let (on, _) = mirror_plane(reaches);
        let (surface, size) = water(reaches);
        let bank =
            crate::world::placed(vec3(surface.x, crate::EYE, surface.z + size.y * 0.5 + 6.0));
        let mut camera = blitzkit::camera::Camera::new();

        // as far as the game's own camera sees out of doors, per the same
        // trap spec 0129's test records: a hundred-metre far plane
        // answers these questions itself
        camera.far = 4_000.0;
        camera.position = bank;
        camera.look_at(on);

        assert!(
            gives_back(reaches, &camera, camera.position),
            "the crossing does not reflect for somebody standing on its bank"
        );

        camera.look_along(camera.position - on);

        assert!(
            !gives_back(reaches, &camera, camera.position),
            "the crossing reflects for somebody facing away from it"
        );

        camera.position = on + crate::world::up_at(on) * (REFLECTS_WITHIN + 20.0);
        camera.look_at(on);

        assert!(
            !gives_back(reaches, &camera, camera.position),
            "the crossing reflects from {} metres up",
            REFLECTS_WITHIN + 20.0
        );
    }

    /// Spec 0334: the crop is not one colour.
    ///
    /// **Because a mass of one gold with a level top is a hedge.** Jake,
    /// on a picture from the shore. Every stand took
    /// `aim::ELYSIUM_WHEAT` exactly, so a hundred metres of crop was one
    /// flat tint however finely each stalk was drawn.
    ///
    /// Asked of the spread and of the middle, since either alone passes
    /// something wrong: a crop that varies but runs dark is a different
    /// crop, and one that averages right with every stand identical is
    /// what this is about.
    #[test]
    fn no_two_stands_of_wheat_take_the_same_gold() {
        let reaches = reaches();
        let grown = wheat(reaches, at(reaches));

        assert!(
            grown.len() > 1_000,
            "only {} stands grew, so this is asking almost nothing",
            grown.len()
        );

        let shades: Vec<f32> = grown.iter().map(|stand| stand.shade).collect();
        let low = shades.iter().copied().fold(f32::MAX, f32::min);
        let high = shades.iter().copied().fold(f32::MIN, f32::max);
        let middle = shades.iter().sum::<f32>() / shades.len() as f32;

        assert!(
            high - low > WHEAT_SHADES,
            "the whole crop's gold runs from {:.3} to {:.3}, which is less \
             than the {} it is allowed either way",
            low,
            high,
            WHEAT_SHADES
        );

        assert!(
            (middle - 1.0).abs() < 0.02,
            "the crop averages {:.3} of its own gold, so varying it has \
             moved the colour rather than broken it up",
            middle
        );

        assert!(
            low > 1.0 - WHEAT_SHADES - 1e-3 && high < 1.0 + WHEAT_SHADES + 1e-3,
            "a stand takes {:.3} to {:.3} of the gold, past the {} either \
             side that WHEAT_SHADES allows",
            low,
            high,
            WHEAT_SHADES
        );
    }

    /// Spec 0334: the wind runs across the crop rather than shaking it.
    ///
    /// **Three things, because each is a way to get movement wrong.** A
    /// crop that does not move is scenery, which is what this was: the
    /// clouds breathe and the water has its chop and the wheat stood dead
    /// still between them. A crop where every stand leans the same amount
    /// at once is one sheet flapping. And a crop that swings evenly about
    /// upright is a metronome rather than a field under a breeze, which
    /// is what the bias in [`gust`] is for.
    #[test]
    fn the_wind_runs_across_the_crop_rather_than_shaking_it() {
        let reaches = reaches();
        let middle = at(reaches);
        let way = blowing();
        let over: Vec<f32> = (0..240).map(|n| gust(middle, n as f32 * 0.05)).collect();
        let across: Vec<f32> = (0..240)
            .map(|n| gust(middle + vec3(way.x, 0.0, way.y) * n as f32 * 0.5, 3.0))
            .collect();

        for (which, these) in [("in a minute", &over), ("along the wind", &across)] {
            let low = these.iter().copied().fold(f32::MAX, f32::min);
            let high = these.iter().copied().fold(f32::MIN, f32::max);

            assert!(
                high - low > WIND_LEANS,
                "the lean {} runs only from {:.3} to {:.3}, which on a \
                 stand 1.05 tall is under two centimetres of ear",
                which,
                low,
                high
            );
        }

        let bias = over.iter().sum::<f32>() / over.len() as f32;

        assert!(
            bias > WIND_LEANS * 0.2,
            "the crop averages a lean of {:.3}, so it swings about \
             upright rather than leaning downwind",
            bias
        );

        let worst = over
            .iter()
            .chain(across.iter())
            .copied()
            .fold(0.0f32, |most, one| most.max(one.abs()));

        assert!(
            worst < 0.5,
            "a stand leans {:.3} of a radian at its worst, which is {:.0} \
             degrees and is a crop lying down",
            worst,
            worst.to_degrees()
        );
    }

    /// Spec 0133: the water lies on the ball like everything else here.
    ///
    /// **Because a lake is a plane until somebody bends it.**
    /// `Water::surface` is a flat grid and it is drawn at the identity, so
    /// before [`sea_laid`] the sheet stood 0.386 of a metre over the sand
    /// at its own middle and 1.088 at its ends. That was hidden while the
    /// shore was a flat slab too, and the day the sand was cut to the
    /// curve it was a lake heaped up in the air at both ends of a beach.
    ///
    /// Asked of every vertex against its own flat height rather than
    /// against the sand, because the surface carries procedural chop and a
    /// question about the ripples is not this question. The second half is
    /// what makes the first worth asking: the flat sheet this is bent from
    /// is itself out by more than [`SEAM_MOST`], so a mapping that did
    /// nothing would be caught.
    #[test]
    fn the_water_lies_on_the_ball_and_not_on_a_plane() {
        let reaches = reaches();
        let sea = sea(reaches);
        let flat = sea.surface();
        let laid = sea_laid(&sea);
        let core = crate::world::middle();
        let radius = crate::world::radius();

        assert_eq!(
            flat.vertices.len(),
            laid.vertices.len(),
            "bending the sheet changed how many vertices it has"
        );

        let mut worst_flat: f32 = 0.0;
        let mut worst_laid: f32 = 0.0;

        for (was, now) in flat.vertices.iter().zip(laid.vertices.iter()) {
            let wanted = was.position[1];
            let flat_up = Vec3::from(was.position).distance(core) - radius;
            let laid_up = Vec3::from(now.position).distance(core) - radius;

            worst_flat = worst_flat.max((flat_up - wanted).abs());
            worst_laid = worst_laid.max((laid_up - wanted).abs());
        }

        assert!(
            worst_flat > SEAM_MOST,
            "the flat sheet is already within {} of the ball at every \
             vertex, out by {:.3} at worst, so bending it proves nothing",
            SEAM_MOST,
            worst_flat
        );

        assert!(
            worst_laid < 1e-3,
            "a vertex of the bent sheet sits {:.4} off the height its own \
             flat one asks for, where the flat sheet is out by {:.3}",
            worst_laid,
            worst_flat
        );
    }

    /// Spec 0133: nothing lying out here hangs over the ball.
    ///
    /// **Asked of the whole outdoor list and not of the shores alone.**
    /// That list is spec 0136's outdoor half: everything in it leans with
    /// the ground, so everything in it is a box `world::laid` lays one
    /// tangent for, and any of them is wrong the moment it is long enough.
    /// Naming the three that were wrong would pass the day somebody
    /// widens a fourth. Anything out here that has to stay rigid belongs
    /// in [`room`] instead, which is the square half and is held by its
    /// own tests.
    ///
    /// The number this holds them to is [`SEAM_MOST`]. Before the cut the
    /// near shore stood 0.885 clear of the ball at its corners, the far
    /// one 1.104, the bed 0.932, the wet strips 0.884 and the colonnade's
    /// three steps 0.199, 0.192 and 0.185, against a designed step of
    /// 0.74: a beach that tilts out of the ground rather than a raised
    /// one, and a colonnade whose first step is 0.26 high at its middle
    /// and 0.46 at its ends.
    #[test]
    fn nothing_lying_out_here_hangs_over_the_ball() {
        let reaches = reaches();
        let strips: Vec<Aabb> = waterline(reaches).iter().flat_map(cut).collect();
        let lying = lying(reaches);

        assert!(
            lying.len() > 40,
            "only {} boxes lie out here, so the sand is barely being cut \
             and this test is asking almost nothing",
            lying.len()
        );

        for piece in lying.iter().chain(strips.iter()) {
            let proud = crate::world::standing_proud(piece);

            assert!(
                proud <= SEAM_MOST,
                "a box {:.1} by {:.1} out here stands {:.3} clear of the \
                 ball at its corners, and SEAM_MOST is {}",
                piece.size().x,
                piece.size().z,
                proud,
                SEAM_MOST
            );
        }
    }

    /// Spec 0133: the sand you see is the sand you stand on, cut once.
    ///
    /// **Because the cut is the new place the two could come apart.**
    /// [`lying_at`] holds that a drawn box is the collider's box; this
    /// holds the step before it, that the drawn shore is cut into the same
    /// pieces the walk collides. Two calls to `world::paving` with
    /// different allowances would pass `lying_at` and still leave a shore
    /// drawn in six pieces and stopped in one.
    #[test]
    fn the_drawn_shore_is_cut_into_the_boxes_that_stop_you() {
        let reaches = reaches();
        let [near, far] = paved_shores(reaches);
        let stopping = lying(reaches);

        assert!(
            near.len() > 1 && far.len() > 1,
            "the shores come back in {} and {} pieces, so there is no cut \
             here to check",
            near.len(),
            far.len()
        );

        for piece in near.iter().chain(far.iter()) {
            assert!(
                stopping.iter().any(|box_| box_ == piece),
                "a drawn piece of shore {:.1} by {:.1} at z {:.1} is in no \
                 box that stops you",
                piece.size().x,
                piece.size().z,
                piece.center().z
            );
        }
    }

    /// Spec 0133: one stair, and two places for it to come down in.
    ///
    /// **What is actually held is that there is one stair.** Every box of
    /// spec 0064's room is in [`room`] moved, `glass::solid` being the
    /// only account of it, so a tread added to that stair is a tread on
    /// this one. A second account would pass every other test in this file
    /// and come apart one tread at a time, which is the fault this
    /// building has written down under a dozen names.
    #[test]
    fn the_same_stair_has_two_bottoms() {
        let reaches = reaches();
        let place = placing(reaches);
        let over_there = room(reaches);
        let room = crate::glass::solid(reaches);

        assert!(
            !room.is_empty(),
            "that room is nothing, so this proves nothing"
        );

        for box_ in room {
            let want = place.box_of(box_);

            assert!(
                over_there.iter().any(|one| {
                    (one.min - want.min).length() < 1e-3 && (one.max - want.max).length() < 1e-3
                }),
                "the room's box at {:?} has no copy over here",
                box_.min
            );
        }

        // and the two bottoms, which is what one stair buys
        let ours = crate::glass::stair_foot(reaches);
        let theirs = place.of(ours);
        let (nook_at, nook_size) = crate::room::nook_floor(reaches);
        let nook = Aabb::from_center_size(
            vec3(nook_at.x, 1.0, nook_at.z),
            vec3(nook_size.x, 2.0, nook_size.z),
        );

        assert!(
            nook.contains_point(vec3(ours.x, 1.0, ours.z)),
            "the arcade's bottom tread is at {:?}, which is not in the nook",
            ours
        );
        assert!(
            shores(reaches)
                .0
                .contains_point(vec3(theirs.x, -DEEP * 0.5, theirs.z)),
            "this one's bottom tread is at {:?}, which is not on the near shore",
            theirs
        );
        assert!(
            ours.distance(theirs) > crate::glass::SPAN * 0.5,
            "the two bottoms are {:.1} apart, which is one place and not two",
            ours.distance(theirs)
        );
    }

    /// Spec 0133: coming through leaves you with the stair in front of you.
    ///
    /// **Which is the whole of why the copy stands end for end.** Walking
    /// at the glass means you came from the stair, so it is behind you;
    /// `Placed::of` is a reflection, so the way to a point of the room is
    /// negated by the crossing and what was behind is ahead. Nothing turns
    /// at the threshold and nothing needs to. A copy that was slid rather
    /// than turned leaves the stair behind you on both sides, which is the
    /// version this replaced.
    #[test]
    fn the_stair_is_ahead_of_you_on_the_far_side() {
        let reaches = reaches();
        let place = placing(reaches);
        let (ball, radius) = crate::glass::ball(reaches);
        let head = crate::glass::stair_head(reaches);
        let flat = |way: Vec3| vec3(way.x, 0.0, way.z).normalize();
        let facing = flat(ball - head);
        // at the plinth, having walked from the stair at the glass
        let at = ball - facing * (radius + AT_IT * 0.5);
        let ahead = |from: Vec3, to: Vec3| flat(to - from).dot(facing);

        assert!(
            ahead(at, head) < -0.5,
            "the stair you came up is {:.2} off your back, so this proves nothing",
            ahead(at, head)
        );
        assert!(
            through(reaches, crate::layers::ARCADE, at, facing).is_some(),
            "standing at {:?} is not walking into the glass, so this proves nothing",
            at
        );

        let over = place.of(at);

        assert!(
            ahead(over, place.of(head)) > 0.5,
            "coming through leaves the stair {:.2} off your line rather than ahead of you",
            ahead(over, place.of(head))
        );
    }

    /// Spec 0133: the sphere is the way in and nothing else is.
    ///
    /// **Swept rather than argued.** `standing_beside_it_is_not_going
    /// _through_it` holds the four ways to be at the glass and miss it;
    /// this one asks the rest of the building, where the answer has to be
    /// no from every spot in every direction. A door that opens anywhere
    /// else is spec 0036's rule broken, since somebody who never finds the
    /// trail would find this.
    #[test]
    fn only_the_sphere_lets_you_in() {
        let reaches = reaches();
        let place = placing(reaches);
        let room = crate::glass::inside(reaches);
        let rooms = [room, place.box_of(room)];
        let mut opened = 0;

        // both layers, because each room has a sphere of its own now and
        // the question is where a door may open at all
        for (step, layer) in (0..16).map(|n| {
            (
                n % 8,
                [crate::layers::ARCADE, crate::layers::ELYSIUM][n / 8],
            )
        }) {
            let turn = step as f32 * std::f32::consts::FRAC_PI_4;
            let facing = vec3(turn.sin(), 0.0, -turn.cos());

            for x in -30..=30 {
                for z in -30..=30 {
                    for up in [crate::EYE, crate::glass::UP + crate::EYE] {
                        let at = vec3(x as f32 * 2.0, up, z as f32 * 2.0);
                        // **The room's own footprint and not `AT_IT`
                        // again.** Asking whether a spot is inside the
                        // reach the door itself uses is asking the door
                        // what it just did, and would pass however far
                        // that reach were widened. Either copy of spec
                        // 0064's room is a bound this test does not set.
                        let in_the_room = rooms.iter().any(|one| {
                            at.x >= one.min.x
                                && at.x <= one.max.x
                                && at.z >= one.min.z
                                && at.z <= one.max.z
                        });

                        match through(reaches, layer, at, facing) {
                            None => continue,
                            Some(_) => assert!(
                                in_the_room,
                                "the glass opens at {:?} facing {:?}, which is \
                                 outside both copies of the room it stands in",
                                at, facing
                            ),
                        }

                        opened += 1;
                    }
                }
            }
        }

        assert!(
            opened > 0,
            "the glass opens nowhere on this sweep, so it proves nothing"
        );
    }

    /// Spec 0133: the garden is in sight from the head of the stair, with
    /// the water between you and it.
    ///
    /// **Both halves or the phrase does not read.** Landing on the far
    /// side spends the water as scenery you have already passed, and a
    /// garden you cannot see from the top is a descent towards nothing in
    /// particular. In sight is the camera's own half angle, 30 degrees of
    /// a `fov_y` of 60, with the view level: looking down is not needed.
    #[test]
    fn you_see_it_across_the_water_from_the_top() {
        let reaches = reaches();
        let place = placing(reaches);
        let eye = place.of(crate::glass::stair_head(reaches)) + Vec3::Y * crate::EYE;
        let (_, far) = shores(reaches);
        // where the garden starts, which is the near edge of its shore and
        // the steepest thing you have to look down at
        let starts = vec3(far.center().x, 0.0, far.max.z);
        let down = (eye.y - starts.y).atan2((starts - eye).truncate().distance(eye.truncate()));

        assert!(
            down < 30f32.to_radians(),
            "the garden starts {:.0} degrees below level, where half the view is 30",
            down.to_degrees()
        );

        let (middle, size) = water(reaches);
        let over_the_water = (1..40).any(|n| {
            let along = eye + (starts - eye) * (n as f32 / 40.0);

            (along.x - middle.x).abs() <= size.x * 0.5 && (along.z - middle.z).abs() <= size.y * 0.5
        });

        assert!(
            over_the_water,
            "nothing between the stair at {:?} and the garden at {:?} is water",
            eye, starts
        );
    }

    /// Spec 0133: the crossing is about twenty seconds of wading.
    ///
    /// **Held in seconds and not in metres**, because the number that
    /// matters is how long you are in the water and the width is only how
    /// that was arrived at. A later hand widening the water has to move this
    /// line and see what it is spending.
    #[test]
    fn the_crossing_takes_about_twenty_seconds() {
        let wading = crate::SPEED * crate::spa::WADE;
        let seconds = ACROSS / wading;

        assert!(
            (19.0..=22.0).contains(&seconds),
            "the crossing is {:.1} seconds at {:.2} a second",
            seconds,
            wading
        );
    }

    /// Spec 0133: you cross the water and cannot walk round it.
    ///
    /// **The water is wider than the shores it lies between**, so there is
    /// no way along the bank that gets you to the far side.
    #[test]
    fn the_water_is_crossed_and_not_skirted() {
        let (near, far) = shores(reaches());
        let (_, size) = water(reaches());

        for (which, shore) in [("the near shore", near), ("the far shore", far)] {
            assert!(
                shore.max.x - shore.min.x <= size.x + 1e-3,
                "{} runs {:.1} wide past water {:.1} wide",
                which,
                shore.max.x - shore.min.x,
                size.x
            );
        }

        assert!(far.max.z <= near.min.z, "the shores meet without water");
    }

    /// Spec 0133: wading here is the baths' own question asked of this
    /// water, so standing on either shore is not wading and standing in it
    /// is.
    #[test]
    fn the_crossing_is_waded_at_the_baths_own_pace() {
        let reaches = reaches();
        let (near, far) = shores(reaches);
        let (middle, _) = water(reaches);

        let in_it = vec3(middle.x, -DEEP + 0.05, middle.z);
        assert!(wading(reaches, in_it), "the middle of the water is dry");

        for (which, shore) in [("near", near), ("far", far)] {
            let on_it = vec3(
                (shore.min.x + shore.max.x) * 0.5,
                0.01,
                (shore.min.z + shore.max.z) * 0.5,
            );

            assert!(
                !wading(reaches, on_it),
                "standing on the {} shore counts as wading",
                which
            );
        }
    }

    /// Spec 0133: the glass takes you through from either end, and the two
    /// moves are each other's opposite, so the door works both ways.
    ///
    /// **Which is the whole reason there is no flag.** Both rooms stand in
    /// the world at once and where you are says which you are in. The way
    /// home is the way out read again: `Placed::of` is its own inverse, so
    /// if that ever stopped being true the door would strand somebody.
    ///
    /// The copy is turned, so arriving leaves its ball behind you and the
    /// stair ahead. Going back is walking at the ball you came out of,
    /// which is why the second look here faces the other way.
    #[test]
    fn the_glass_takes_you_through_and_back() {
        let reaches = reaches();
        let (here, _) = crate::glass::ball(reaches);
        let place = placing(reaches);
        let at = vec3(here.x, here.y, here.z + 1.0);
        let into = (here - at).normalize();

        let there = through(reaches, crate::layers::ARCADE, at, into)
            .expect("the building's glass is a door");

        assert!(
            (there - here).length() < 1e-3,
            "the building's own ball is not what it found"
        );

        let over = place.of(at);
        let back = through(reaches, crate::layers::ELYSIUM, over, -into)
            .expect("the copy's glass is a door too");

        assert!(
            (back - place.of(here)).length() < 1e-3,
            "the copy's ball is not what it found from {:?}",
            over
        );
        assert!(
            place.of(over).distance(at) < 1e-3,
            "going and coming back lands at {:?} rather than {:?}",
            place.of(over),
            at
        );
    }

    /// Spec 0133: looking at it is not going through it, and neither is
    /// being near it while looking elsewhere.
    ///
    /// **The pair that matters.** The walk is what triggers the crossing,
    /// and this holds the other half: the ray has to be in the glass. One of
    /// these without the other passes on a room you fall through by standing
    /// in it.
    #[test]
    fn standing_beside_it_is_not_going_through_it() {
        let reaches = reaches();
        let (here, radius) = crate::glass::ball(reaches);
        let at = vec3(here.x, here.y, here.z + 1.0);

        assert!(
            through(reaches, crate::layers::ARCADE, at, vec3(1.0, 0.0, 0.0)).is_none(),
            "looking across the room counts as looking into the glass"
        );
        assert!(
            through(reaches, crate::layers::ARCADE, at, vec3(0.0, 0.0, 1.0)).is_none(),
            "looking away from it counts as looking into it"
        );

        // **Ahead of you and still a miss**, which is the case the two
        // above do not reach: both of those are behind you, so the guard
        // that catches them is the one asking whether it is in front at
        // all. This one is in front and off to the side, and only the ray
        // itself can refuse it.
        let past = vec3(0.707, 0.0, -0.707);

        assert!(
            through(reaches, crate::layers::ARCADE, at, past).is_none(),
            "looking past it, {:.2} off its middle, counts as looking into it",
            (here - at - past * (here - at).dot(past)).length()
        );

        let far = vec3(here.x, here.y, here.z + radius + AT_IT + 1.0);

        assert!(
            through(
                reaches,
                crate::layers::ARCADE,
                far,
                (here - far).normalize()
            )
            .is_none(),
            "looking into it from across the room counts as being at it"
        );
    }

    /// Spec 0133: and the swap is in the dark whatever frame it lands on.
    ///
    /// **Jake, off his own run: still a little bit of the origin room before
    /// the destination lands.** The swap fires the first frame
    /// `going_through` is past one, which is anywhere inside a step of
    /// `dt / THROUGH`, and `fold` reads back down from there. Sealing on the
    /// fold alone left the frame 0.87 covered at sixty frames a second and
    /// 0.75 at thirty, and what is not covered is the room you came from.
    ///
    /// **Swept over frame rates rather than driven at one**, because the one
    /// the other test drives at is the one that hides this: `THROUGH` is 0.7
    /// of a second and sixty frames of it is forty-two exactly, so its arc
    /// lands on 1.000 and never overshoots at all.
    #[test]
    fn the_swap_is_in_the_dark_whatever_frame_it_lands_on() {
        for fps in [SLOWEST, 24.0, 30.0, 48.0, 60.0, 72.0, 120.0, 144.0] {
            let step = (1.0 / fps) / THROUGH;
            let worst = 1.0 + step;

            assert_eq!(
                seals(worst),
                1.0,
                "at {} frames a second the swap can land at fold {:.4}, where \
                 the frame is {:.3} covered and the rest of it is the room \
                 you are leaving",
                fps,
                fold(worst),
                seals(worst)
            );
        }

        // and the control on the other side: it is not simply black for the
        // whole crossing, which would pass the sweep above and be a cut
        assert!(
            seals(0.5) < 0.1,
            "the frame is {:.3} covered halfway across, so the fold is a \
             blackout rather than a hole",
            seals(0.5)
        );
    }

    /// Spec 0133: and the dark lifts slower than it fell.
    ///
    /// **Jake, off his own run: it does still feel a bit binary, like
    /// there's a warping effect but i land in the same room before it snaps
    /// to the next one.** `seals` was the one curve read in both
    /// directions, and a sixth power read backwards is a curve that has
    /// already finished: two tenths of a second of lift and half a second
    /// of nothing after it.
    ///
    /// Held as the asymmetry itself rather than at a figure, because the
    /// shape of either side is Jake's call and this is the only part of it
    /// that is not: at the same fold the way out is darker than the way
    /// in. Every fold under [`SHUTS`], since at or over it both sides are
    /// wholly black by `the_swap_is_in_the_dark_whatever_frame_it_lands_on`
    /// and there is nothing to compare.
    #[test]
    fn the_dark_lifts_slower_than_it_fell() {
        for n in 1..=92 {
            let fold = n as f32 / 100.0;

            assert!(
                fold < SHUTS,
                "fold {:.2} is at or past SHUTS, where both sides are black \
                 and this sweep is asking nothing",
                fold
            );

            assert!(
                seals(2.0 - fold) > seals(fold),
                "at fold {:.2} the way out is {:.3} covered and the way in \
                 {:.3}, so the lift is the fall backwards",
                fold,
                seals(2.0 - fold),
                seals(fold)
            );
        }

        // and it is a lift and not a hold: the far end of the arc is clear
        assert_eq!(
            seals(2.0),
            0.0,
            "the frame is still covered where the crossing ends"
        );
    }

    /// Spec 0133: and it is black before it is a lens worth looking through.
    ///
    /// **Jake, off his own run: now there's a flash of the originating room
    /// on other side of the ball before it gets swapped.** `darkens` ran the
    /// whole fold, so at 0.95 the glass bent at 2.07 while still a seventh
    /// clear, and a bend like that gathers the room behind it into a picture
    /// inside the sphere: the lamps and the colonnade, legible, a tenth of a
    /// second before the room swaps.
    ///
    /// Held at every hundredth of the fold rather than at the one number,
    /// because the two curves are read off each other and a test naming
    /// `taken` would be asking `darkens` what it just did.
    ///
    /// The second half is the other side of it: shutting the glass sooner
    /// must not shut the frame sooner, or the hole nobody can see through
    /// is a blackout. `seals` is the fold's sixth power, which is what
    /// `darkens` squared came to before any of this.
    #[test]
    fn it_is_black_before_it_gathers_the_room() {
        for n in 0..=100 {
            let fold = n as f32 / 100.0;

            if bending(fold) >= 1.0 {
                assert_eq!(
                    darkens(fold),
                    1.0,
                    "at fold {:.2} the glass bends {:.3} and is only {:.3} dark, \
                     so it is a window onto the room you are leaving",
                    fold,
                    bending(fold),
                    darkens(fold)
                );
            }
        }

        assert!(
            seals(taken()) < 0.5,
            "the frame is {:.3} covered by the time the glass goes black, so \
             the glass going black is a thing nobody sees",
            seals(taken())
        );
        assert_eq!(
            seals(1.0),
            1.0,
            "the frame is not covered at the top of the arc, where the room swaps"
        );
    }

    /// Spec 0133: the glass is a mirror until somebody leans on it, and a
    /// lens by the time they are through.
    ///
    /// **Both ends, because either alone is a crossing that looks like a
    /// cut.** Jake, on the first one: no wormhole or blackhole like visual
    /// transformation. Engine spec 0098 draws an index at or under nought
    /// as a mirror and a positive one as something that bends what is
    /// behind it, so the sign changing is the room letting go of its own
    /// reflection.
    #[test]
    fn the_glass_turns_from_a_mirror_into_a_lens() {
        assert!(
            (bending(0.0) - crate::glass::INDEX).abs() < 1e-6,
            "untouched it is {:.2} and the room draws {:.2}",
            bending(0.0),
            crate::glass::INDEX
        );
        assert!(
            bending(0.0) <= 0.0,
            "untouched it is already bending rather than reflecting"
        );
        assert!(
            bending(1.0) > 0.0,
            "all the way through it is still a mirror at {:.2}",
            bending(1.0)
        );

        // and it only ever goes one way on the trip in
        let mut was = bending(0.0);

        for n in 1..=10 {
            let now = bending(n as f32 / 10.0);

            assert!(
                now >= was,
                "it went back at {:.1}: {:.2} then {:.2}",
                n,
                was,
                now
            );
            was = now;
        }
    }

    /// Spec 0133: the colonnade stands on the far shore, across the way
    /// you walk in, and every column of it is on dry ground.
    ///
    /// **Across and not along.** You come out of the water looking down the
    /// length of it, which is the one arrangement where a row of columns
    /// reads as something that was a building. End on it is a column.
    #[test]
    fn the_colonnade_stands_across_the_way_in_on_dry_ground() {
        let reaches = reaches();
        let (_, far) = shores(reaches);
        let (middle, size) = water(reaches);
        let stood = colonnade(reaches);

        assert_eq!(stood.len(), COLUMNS);

        let (mut least, mut most) = (f32::MAX, f32::MIN);

        for (at_, _) in &stood {
            assert!(
                at_.z < middle.z - size.y * 0.5,
                "a column stands at {:.1}, which is in the water",
                at_.z
            );
            assert!(
                at_.z >= far.min.z && at_.z <= far.max.z,
                "a column stands at {:.1}, off the far shore which runs {:.1}..{:.1}",
                at_.z,
                far.min.z,
                far.max.z
            );

            least = least.min(at_.x);
            most = most.max(at_.x);
        }

        // and it runs across you rather than away from you
        let across = most - least;
        let deep = stood.iter().map(|(at_, _)| at_.z).fold(f32::MIN, f32::max)
            - stood.iter().map(|(at_, _)| at_.z).fold(f32::MAX, f32::min);

        assert!(
            across > deep,
            "the colonnade runs {:.1} across and {:.1} away, so you meet it end on",
            across,
            deep
        );
    }

    /// Spec 0133: some of it has fallen, and not on a beat.
    ///
    /// **A gap every other one is a pattern.** What a ruin looks like is a
    /// run standing, then two gone, then one. This holds that some are down,
    /// that most are not, and that the gaps are not evenly spaced.
    #[test]
    fn the_colonnade_is_a_ruin_and_not_a_pattern() {
        let down: Vec<usize> = (0..COLUMNS).filter(|n| !standing(*n)).collect();

        assert!(!down.is_empty(), "nothing has fallen, so it is a colonnade");
        assert!(
            down.len() * 3 < COLUMNS * 2,
            "{} of {} are down, which is a heap rather than a ruin",
            down.len(),
            COLUMNS
        );

        let gaps: Vec<usize> = down.windows(2).map(|two| two[1] - two[0]).collect();

        assert!(
            gaps.windows(2).any(|two| two[0] != two[1]),
            "the fallen ones are evenly spaced at {:?}, which reads as design",
            gaps
        );
    }

    /// Spec 0133: the copy of the glass room stands over the near shore, so
    /// its stair comes down on this side of the water.
    ///
    /// **It used to hold the distance as well**, asserting the stair foot
    /// was further from spec 0064's than `field::GROUND_REACH`, because
    /// what kept the two places off each other's horizon was six hundred
    /// metres of field. Spec 0134 took that over: they are a layer apart,
    /// which is not a distance, and the two stair feet now share their x
    /// and z exactly. That assertion failed the moment the place moved,
    /// which is the gate saying the design changed rather than the code
    /// breaking.
    #[test]
    fn the_stair_comes_down_on_the_near_shore() {
        let reaches = reaches();
        let foot = placing(reaches).of(crate::glass::stair_foot(reaches));
        let (near, _) = shores(reaches);
        let (middle, size) = water(reaches);

        assert!(
            foot.z >= near.min.z - 1e-3 && foot.z <= near.max.z + 1e-3,
            "the stair lands at {:.2} and the near shore runs {:.2}..{:.2}",
            foot.z,
            near.min.z,
            near.max.z
        );
        assert!(
            foot.z > middle.z + size.y * 0.5,
            "the stair lands in the water"
        );
    }

    /// The two rows are not down in the same places.
    ///
    /// **Which is the whole of what the second row buys.** It is there so
    /// that the gaps in the front one have something standing behind them:
    /// a back row down wherever the front is down would be a second fence
    /// behind the first, visible from nowhere, and the far side would read
    /// one line deep exactly as it did with one row.
    ///
    /// Asked of every bay rather than of the two lists, because the lists
    /// are picked by hand and the point is what the pair of them leaves.
    #[test]
    fn you_cannot_see_through_both_rows_at_once() {
        for n in 0..COLUMNS {
            assert!(
                standing(n) || behind_standing(n),
                "column {} is down in both rows, so that bay is open to the \
                 horizon and the back row bought nothing there",
                n
            );
        }

        // and the second row is a row, not a copy: some of it is down, or
        // it is a wall behind a ruin
        let down = (0..COLUMNS).filter(|n| !behind_standing(*n)).count();

        assert!(down > 0, "nothing in the back row has fallen");
        assert!(down < COLUMNS / 2, "more of the back row is down than up");
    }

    /// The ball is a mirror with a room in it until you walk into it.
    ///
    /// **What the darkening must not do is darken.** It is the lens's own
    /// tint falling away, and that tint is what the ball wears standing on
    /// its plinth with nobody near it: a share that is anything but nought
    /// at rest is spec 0064's room permanently dimmed to buy spec 0133 an
    /// effect.
    ///
    /// The second half is that it goes out late. Straight rather than
    /// cubed, the glass was half gone by the middle of the crossing and
    /// the bending it is the middle of was never seen.
    #[test]
    fn the_glass_is_itself_until_you_walk_into_it() {
        assert_eq!(darkens(0.0), 0.0, "the ball at rest is not its own tint");
        assert_eq!(darkens(1.0), 1.0, "the glass never goes out at all");

        let half = darkens(0.5);

        assert!(
            half < 0.2,
            "the glass is {:.2} gone halfway across, which is before the \
             bending it should be the middle of",
            half
        );
    }

    /// Spec 0265: this place has a roof on it, like the room it copies.
    ///
    /// **Flown and not listed.** The lid was missing from `solid` for as
    /// long as this place has existed, and nothing noticed, because every
    /// test here asks where a thing is rather than where a body ends up.
    /// So this flies: straight up at the game's own flying pace from the
    /// middle of the floor, for ten seconds, which is 168 m in open air.
    ///
    /// Its control is the list without the lid pushed onto it. The body
    /// leaves through the ceiling and the assert names the height.
    #[test]
    fn you_cannot_fly_out_through_this_roof() {
        let reaches = 9.0;
        let place = placing(reaches);
        let roof = place.box_of(crate::glass::lid(reaches));
        let solid = stops(reaches, Vec3::ZERO);
        let room = crate::glass::inside(reaches);
        let floor = vec3(
            (room.min.x + room.max.x) * 0.5,
            room.min.y + 0.5,
            (room.min.z + room.max.z) * 0.5,
        );
        let under = roof.min.y.min(roof.max.y);
        let step = 1.0 / 60.0;
        let mut at = floor;

        for _ in 0..600 {
            at = crate::world::flies(
                reaches,
                at,
                Vec3::Y * crate::SPEED * crate::FLIES,
                step,
                &solid,
            );
        }

        assert!(
            at.y < under,
            "flown straight up for ten seconds this place leaves you at \
             {:.2}, and its roof is at {:.2}",
            at.y,
            under
        );
    }

    /// The moon is over the land here, the whole way across the band.
    ///
    /// **Because the weather picks the day and the day picks the moon.**
    /// Nothing ties the two: `clear` landed on day 16 with the moon just
    /// over the horizon, and `fair` landed on day 0 with it half the sky
    /// under the land, so changing the weather on 2026-12-22 put the moon
    /// out. Jake, at the same shore: *the moon used to be in the sky
    /// here.* `moon_is_up` is what `moment` now asks of a day as well as
    /// its weather.
    ///
    /// Across the band and not at its middle, for the sun test's reason.
    #[test]
    fn the_moon_over_elysium_is_up_the_whole_way_across() {
        let eye = at(0.0);

        for step in 0..=20 {
            let seconds = CROSSES_IN * 2.0 * step as f32 / 20.0;
            let showing = crate::moon::showing(drifting(seconds), eye);

            assert!(
                showing > 0.0,
                "the moon is out over elysium {} seconds in, at {} of the way across",
                seconds,
                step
            );
        }
    }

    /// The sky here has cloud in it to cross.
    ///
    /// **Because it did not, and that is the whole of why it looked
    /// static.** `clear` is `cover: 0.0`, so every deck is cut away to
    /// nothing and the shell turning under it carries no cloud anywhere.
    /// Measured at the shore, twenty seconds apart, the worst-moving pixel
    /// in a clear sky changes by 3 parts in 255 and in a fair one by 84.
    /// Jake, 2026-12-22: *in elysium the sky doesn't seem to move, clouds
    /// sun and moon are static.*
    ///
    /// Asked of the weather's own `cover` rather than of the name, since
    /// the name is what was wrong.
    #[test]
    fn the_sky_here_has_cloud_in_it_to_cross() {
        let which = crate::sky::named(SKY)
            .unwrap_or_else(|| panic!("spec 0133's weather {} is not one of SKIES", SKY));

        assert!(
            crate::sky::SKIES[which].cover > 0.0,
            "spec 0133's weather {} has a cover of {}, so there is nothing up there to move",
            SKY,
            crate::sky::SKIES[which].cover
        );
    }

    /// The evening crosses its band at one rate, and gets all the way
    /// across.
    ///
    /// **A triangle and not a sine.** A sine spends its longest near the
    /// edges, which is a sky that slows to a stop twice a crossing, and
    /// standing still is the fault this is for.
    #[test]
    fn the_evening_crosses_at_one_rate() {
        let day = crate::sky::day();
        let hour = |t: f32| crate::sky::hour(drifting(t));

        // every tenth of a crossing moves the hour by the same amount
        let first = hour(CROSSES_IN * 0.1) - hour(0.0);

        for step in 1..10 {
            let moved =
                hour(CROSSES_IN * (step + 1) as f32 * 0.1) - hour(CROSSES_IN * step as f32 * 0.1);

            assert!(
                (moved - first).abs() < 1e-3,
                "the {}th tenth of a crossing moves the hour {:.5} where the first moved {:.5}",
                step + 1,
                moved,
                first
            );
        }

        // and a whole crossing is the whole band
        let across = (hour(CROSSES_IN) - hour(0.0)).abs();

        assert!(
            (across - 2.0 * WANDERS).abs() < 1e-3,
            "a crossing covers {:.4} of a day where the band is {:.4}",
            across,
            2.0 * WANDERS
        );

        // it comes back rather than jumping: a crossing and a crossing back
        // is where it started
        assert!(
            (drifting(0.0) - drifting(CROSSES_IN * 2.0)).abs() < 1e-3 * day,
            "the hour does not return, so there is a jump in it"
        );
    }

    /// The sun over this place is low, and it is up, everywhere in the
    /// band.
    ///
    /// **Both halves, because each has been wrong on its own.** Written as
    /// a `since` the constant read 0.95 of a day and the sun stood at
    /// -0.31: three faults reported off that one line, all of them a dark
    /// world. Then 0.17 put it well up and the place read as a beach, which
    /// is spec 0334.
    ///
    /// Asked of `sky::sun_up`, which is the thing that was wrong both
    /// times, rather than of `EVENING` and `WANDERS`, which is asking the
    /// numbers to agree with themselves.
    #[test]
    fn the_sun_over_elysium_is_low_and_is_up_the_whole_way_across() {
        for step in 0..=20 {
            let at = drifting(step as f32 * CROSSES_IN / 20.0);
            let up = crate::sky::sun_up(at);

            assert!(
                up > 0.05,
                "the sun stands at {:+.3} over Elysium, {} seconds in",
                up,
                step as f32 * CROSSES_IN / 20.0
            );
            assert!(
                up < 0.35,
                "the sun stands at {:+.3} over Elysium, which is an afternoon and not the hour spec 0334 asks for",
                up
            );
        }
    }

    /// Nothing grows in the water, in the building, or on the ruin's
    /// steps.
    ///
    /// **Walked and not read off the rule.** `bare` is the rule and a
    /// test that asks it the same question it answers is a test of
    /// nothing. This grows the crop, from eyes all round the crossing so
    /// that every part of it is inside somebody's reach, and asks where
    /// the stands came out.
    ///
    /// The water is the one that would be seen: a stalk standing in the
    /// sea is the only thing in this place that could not be anything
    /// else.
    #[test]
    fn nothing_grows_in_the_water_or_through_the_floor() {
        let reaches = 9.0;
        let (middle, size) = water(reaches);
        let place = placing(reaches);
        let room = place.box_of(crate::glass::under(reaches)[0]);
        let mut grown = 0;

        for along in -2..=2 {
            for down in -1..=1 {
                let eye = vec3(
                    middle.x + along as f32 * 30.0,
                    0.0,
                    middle.z + down as f32 * 25.0,
                );

                for stand in wheat(reaches, eye) {
                    let at_ = stand.at;

                    grown += 1;

                    assert!(
                        (at_.x - middle.x).abs() >= size.x * 0.5
                            || (at_.z - middle.z).abs() >= size.y * 0.5,
                        "a stand of wheat is up to its neck in the water at \
                         {:.1},{:.1}",
                        at_.x,
                        at_.z
                    );
                    assert!(
                        at_.x <= room.min.x
                            || at_.x >= room.max.x
                            || at_.z <= room.min.z
                            || at_.z >= room.max.z,
                        "a stand of wheat is growing up through the floor of \
                         the glass room at {:.1},{:.1}",
                        at_.x,
                        at_.z
                    );
                }
            }
        }

        assert!(grown > 20_000, "the crossing grew {} stands in all", grown);
    }

    /// Standing where the stair comes down, the far shore is a crop and
    /// not bare ground.
    ///
    /// **The reason `WHEAT_REACH` is a hundred metres.** At forty it was
    /// a fringe of stalks at the waterline with the shore running bare
    /// from there to the colonnade, which is the one view this place is
    /// always looked at from: you come out of the building onto the near
    /// shore and the far side is what is in front of you.
    ///
    /// Counted in bands across the water rather than in all, because the
    /// whole number is carried by the near shore under your feet.
    #[test]
    fn the_far_shore_is_a_crop_from_the_near_one() {
        let reaches = 9.0;
        let foot = placing(reaches).of(crate::glass::stair_foot(reaches));
        let (_, far) = shores(reaches);
        let eye = vec3(foot.x, 0.0, foot.z - 1.0);
        let grown = wheat(reaches, eye);

        for band in 0..3 {
            let (from, to) = (
                far.max.z - band as f32 * 10.0,
                far.max.z - (band + 1) as f32 * 10.0,
            );
            let many = grown
                .iter()
                .filter(|stand| stand.at.z <= from && stand.at.z > to)
                .count();

            assert!(
                many > 150,
                "the far shore from {:.0} to {:.0} out carries {} stands, \
                 which from the stair is bare ground across the water",
                foot.z - from,
                foot.z - to,
                many
            );
        }
    }

    /// The crop thins with distance, and never in steps.
    ///
    /// **Both halves.** Thinning is what keeps the frame inside its
    /// sixteen milliseconds; thinning in steps is a patch of ground
    /// growing a crop thirty metres away while you watch it. So: never
    /// thicker further out, full where you are, something left at the
    /// end, and never more than one stand lost to a metre.
    #[test]
    fn the_crop_thins_with_distance_and_never_in_steps() {
        assert_eq!(thinned(0.0), WHEAT_A_CELL, "the crop underfoot is thin");

        let end = thinned(WHEAT_REACH);

        assert!(
            end > 0,
            "the crop runs out before `WHEAT_REACH`, so it ends at a line"
        );

        let mut last = WHEAT_A_CELL;

        for step in 0..=(WHEAT_REACH as u32) {
            let now = thinned(step as f32);

            assert!(
                now <= last,
                "the crop is thicker at {} metres than at {}",
                step,
                step - 1
            );
            assert!(
                last - now <= WHEAT_A_CELL / 20,
                "the crop drops {} stands of its {} between {} metres and \
                 {}, which is a patch of ground growing a crop while you \
                 watch it",
                last - now,
                WHEAT_A_CELL,
                step - 1,
                step
            );

            last = now;
        }
    }

    /// A body can walk out of the water, up the lane and into the door.
    ///
    /// **Walked and not measured.** Spec 0334 put a lane through a
    /// colonnade that already had half its columns lying down, and
    /// whether a fallen drum is across the way is not a thing a
    /// clearance arithmetic answers: the drums are cylinders written as
    /// boxes and the lane is a strip somebody drew through them. The
    /// building's own `walk` is the only honest reading.
    ///
    /// Its control is the lane's own footprint taken out of `bare`, so
    /// the crop grows over the way: the walk still arrives, because
    /// wheat is a picture and not a wall. Which is why the control for
    /// this one is a column laid across it instead, and why the
    /// assertion is that you arrive rather than that the ground is
    /// clear.
    #[test]
    fn the_lane_is_walked_from_the_water_to_the_door() {
        let reaches = reaches();
        let (_, far) = shores(reaches);
        let door = doorway(reaches);
        let solid = stops(reaches, Vec3::ZERO);
        let make_for = door.center();
        let step = 1.0 / 60.0;
        let mut at = vec3(make_for.x, 0.4, far.max.z - 0.5);
        let mut falling = 0.0;

        for _ in 0..(40.0 / step) as u32 {
            let way = vec3(make_for.x - at.x, 0.0, make_for.z - at.z);
            let wish = match way.length_squared() > 1e-4 {
                true => way.normalize() * crate::SPEED,
                false => Vec3::ZERO,
            };

            let (now, fell) =
                crate::walk::walk_turned(at, wish, falling, crate::RADIUS, step, &solid, true);

            at = now;
            falling = fell;
        }

        let off = (at.x - make_for.x).hypot(at.z - make_for.z);

        assert!(
            off < 1.5,
            "forty seconds up the lane from the water leaves you \
             {:.1} metres short of the door, at {:.1},{:.1}",
            off,
            at.x,
            at.z
        );
    }

    /// Walking into the door is going home, and walking at the wall
    /// beside it is walking at a wall.
    ///
    /// **The four ways to be at a door and miss it**, which is what
    /// `standing_beside_it_is_not_going_through_it` does for the glass:
    /// on the other layer, too far off, past it, and looking at the
    /// jamb.
    #[test]
    fn only_the_doorway_takes_you_home() {
        let reaches = reaches();
        let door = doorway(reaches);
        let middle = door.center();
        let at = vec3(middle.x, middle.y, middle.z + 1.0);
        let into = Vec3::NEG_Z;
        let asking = |at: Vec3, way: Vec3| home(reaches, crate::layers::ELYSIUM, at, way);

        assert!(
            asking(at, into).is_some(),
            "standing a metre out from the door and walking at it is not \
             walking into it"
        );
        assert!(
            home(reaches, crate::layers::ARCADE, at, into).is_none(),
            "the door answers from the arcade, where there is no house"
        );
        assert!(
            asking(at, Vec3::Z).is_none(),
            "walking away from the door is walking into it"
        );
        assert!(
            asking(at + Vec3::Z * (AT_IT + DOOR_WIDE), into).is_none(),
            "the door answers from the other side of the lane"
        );
        assert!(
            asking(vec3(middle.x + DOOR_WIDE, middle.y, middle.z + 1.0), into).is_none(),
            "walking at the wall beside the door takes you home"
        );
    }

    /// A crossing is not a turnstile, and it leaves you looking at the
    /// way on.
    ///
    /// Put down inside the glass's own reach, still holding forward,
    /// you walk straight back into it: a way out of Elysium into
    /// Elysium. That is the one thing `CLEAR` is for.
    ///
    /// And the other half, which is Jake's clip: he came at the ball
    /// from the room's far end, crossed, and walked into a blank wall
    /// with the stair seven metres behind him. *Either the glass
    /// starting point needs to be on the other side or something needs
    /// to change so that going through the ball doesn't land you
    /// staring at a blank wall and not stairs.*
    ///
    /// **Both rooms, because the fault was in one of them only.** The
    /// arrival used to be `of` applied to where you stood, which is
    /// right about the direction and a toss-up about the view: the
    /// rooms stand end for end, so the far stair is at whichever end
    /// the reflection sends you away from.
    ///
    /// Its controls are `CLEAR` at nought, and the walk to the stair
    /// measured from behind you rather than in front.
    #[test]
    fn a_crossing_leaves_you_clear_of_the_glass_and_facing_the_stair() {
        let reaches = reaches();

        for layer in [crate::layers::ARCADE, crate::layers::ELYSIUM] {
            let (spot, looking) = put_down(reaches, layer);
            let eye = spot + Vec3::Y * crate::EYE;
            let facing = vec3(looking.sin(), 0.0, -looking.cos());

            // **Measured and not looked through.** Asking `through`
            // here proves nothing: it wants you walking at the glass,
            // and this arrival faces directly away from it, so the
            // answer is no at any distance. The first version of this
            // asked exactly that and passed with `CLEAR` at nought.
            //
            // What `CLEAR` is for is the turn: stand close enough and
            // looking back over your shoulder is a way out of a room
            // into itself. So the distance is the thing.
            let (here, radius) = crate::glass::ball(reaches);
            let place = match layer == crate::layers::ARCADE {
                true => crate::glass::Placed::home(),
                false => placing(reaches),
            };
            let ball = place.of(here);
            let off = vec3(ball.x - eye.x, 0.0, ball.z - eye.z).length();

            assert!(
                off > radius + AT_IT,
                "layer {:?} is put down {:.2} from a glass that answers inside {:.2}",
                layer,
                off,
                radius + AT_IT
            );

            // the stair's head, in the room you have arrived in
            let head = place.of(crate::glass::stair_head(reaches));
            let to = vec3(head.x - spot.x, 0.0, head.z - spot.z);

            assert!(
                to.normalize().dot(facing) > 0.9,
                "layer {:?} puts you down facing {:.2},{:.2} with the stair                  at {:.2},{:.2}, which is behind you",
                layer,
                facing.x,
                facing.z,
                to.x,
                to.z
            );
            assert!(
                to.length() > 1.0 && to.length() < 8.0,
                "layer {:?} puts you down {:.1} metres from the stair",
                layer,
                to.length()
            );
        }

        // and both of them are inside a room, which `of` used to give
        // for nothing and a named spot has to be asked for
        for layer in [crate::layers::ARCADE, crate::layers::ELYSIUM] {
            let (spot, _) = put_down(reaches, layer);
            let place = match layer == crate::layers::ARCADE {
                true => crate::glass::Placed::home(),
                false => placing(reaches),
            };
            let room = place.box_of(crate::glass::inside(reaches));

            assert!(
                spot.x > room.min.x
                    && spot.x < room.max.x
                    && spot.z > room.min.z
                    && spot.z < room.max.z,
                "layer {:?} puts you down at {:.1},{:.1}, which is outside \
                 the glass room",
                layer,
                spot.x,
                spot.z
            );
        }
    }

    /// Nothing stands in the lane, trees included.
    ///
    /// A cypress is a solid nobody wrote a collider for, so this is not
    /// about walking into one. It is about the row reading as a row: a
    /// tree on the way up is a tree in a hedge.
    #[test]
    fn the_cypresses_stand_off_the_lane() {
        let reaches = reaches();
        let lane = lane(reaches);
        let stood = cypresses(reaches);

        assert_eq!(stood.len(), CYPRESSES * 2, "the row is not two rows");

        for (foot, tall, _) in &stood {
            let half = CYPRESS_WIDE * tall * 0.5;

            assert!(
                foot.x + half < lane.min.x || foot.x - half > lane.max.x,
                "a cypress at {:.1} stands in a lane from {:.1} to {:.1}",
                foot.x,
                lane.min.x,
                lane.max.x
            );
            assert!(
                foot.z > lane.min.z && foot.z < lane.max.z,
                "a cypress at {:.1} stands off the end of the lane it lines",
                foot.z
            );
        }
    }

    /// Spec 0343: the field's own picture is not one colour.
    ///
    /// **At the size the air leaves, which is metres and not
    /// millimetres.** Grains average away in the first mip and a ground
    /// three hundred metres off is the mean of what it is made of: the
    /// sand's drift comes to three parts in a hundred over six metres of
    /// ground, which is below what the haze takes, and that is why this
    /// place read as one flat plain from the air. Blocks of six metres,
    /// and the spread across them against their own mean.
    ///
    /// A tenth is the floor rather than the mark: what is drawn comes to
    /// 0.19, and the number that sets it is [`FIELD_PATCHES`].
    #[test]
    fn the_field_is_not_one_colour_at_the_size_the_air_leaves() {
        let (spread, _) = field_spread();

        assert!(
            spread > 0.10,
            "the field's patches come to {:.3} of its own brightness over six \
             metres of ground, which the air will take",
            spread
        );
    }

    /// And spec 0343 again: it still has stubble in it.
    ///
    /// **Because the cure for a flat distance is not a flat foreground.**
    /// The patches are what reads at three hundred metres; what reads at
    /// three is the pixel, and a picture built of blobs alone is a wall
    /// of damp plaster to stand on. Neighbouring pixels, which the mips
    /// average away long before the patches go.
    #[test]
    fn the_field_still_has_stubble_in_it() {
        let (_, near) = field_spread();

        assert!(
            near > 0.02,
            "one pixel of the field differs from the next by {:.3} of the \
             mean, which is a smooth picture",
            near
        );
    }

    /// How far the field's picture varies over six metres of ground, and
    /// from one pixel to the next, as shares of its own mean.
    fn field_spread() -> (f32, f32) {
        let face = field_face(0x2E91);
        let pixels = &face.levels[0].pixels;
        let bright = |n: usize| {
            (pixels[n * 4] as f32 + pixels[n * 4 + 1] as f32 + pixels[n * 4 + 2] as f32) / 3.0
        };
        let across = (FIELD as f32 * 6.0 / FIELD_TILE) as u32;
        let blocks = FIELD / across;
        let mut means = Vec::new();

        for down in 0..blocks {
            for along in 0..blocks {
                let mut sum = 0.0;

                for z in 0..across {
                    for x in 0..across {
                        sum += bright(((down * across + z) * FIELD + along * across + x) as usize);
                    }
                }

                means.push(sum / (across * across) as f32);
            }
        }

        let mean = means.iter().sum::<f32>() / means.len() as f32;
        let least = means.iter().cloned().fold(f32::MAX, f32::min);
        let most = means.iter().cloned().fold(0.0f32, f32::max);
        let near = (0..(FIELD * FIELD - 1) as usize)
            .map(|n| (bright(n + 1) - bright(n)).abs())
            .sum::<f32>()
            / (FIELD * FIELD - 1) as f32;

        ((most - least) / mean, near / mean)
    }

    /// Spec 0343: nothing the lattice plants lands in the composed part.
    ///
    /// **A tree in the crossing is a tree nobody put there.** The water,
    /// the shore, the ruin, the lane and the house are placed by hand and
    /// read as a place; the groves are grown by a rule, and a rule that
    /// can reach into them will one day drop a cypress through the
    /// colonnade's roof.
    #[test]
    fn no_grove_stands_in_the_composed_middle() {
        let reaches = reaches();
        let middle = at(reaches);

        for eye in [
            at(reaches),
            at(reaches) + vec3(0.0, 0.0, 120.0),
            at(reaches) + vec3(-260.0, 0.0, -90.0),
        ] {
            for (foot, _, _) in groves(reaches, eye) {
                let off = (foot.x - middle.x).hypot(foot.z - middle.z);

                assert!(
                    off >= GROVE_BEYOND,
                    "a cypress stands {:.1} from the middle, inside the {} \
                     this place is composed within",
                    off,
                    GROVE_BEYOND
                );
                assert!(
                    !bare(reaches, foot),
                    "a cypress stands at {:?}, which is water, lane or floor",
                    foot
                );
            }
        }
    }

    /// Spec 0343: the far country is the same place from wherever it is
    /// looked at.
    ///
    /// **Grown round the eye and kept nowhere**, per the crop. Two eyes
    /// two hundred metres apart see the same trees in the ground between
    /// them, or the country rearranges itself while you cross it.
    #[test]
    fn the_far_country_grows_the_same_from_wherever_it_is_looked_at() {
        let reaches = reaches();
        let middle = at(reaches);
        let near = |eye: Vec3| {
            let mut stood: Vec<_> = groves(reaches, eye)
                .into_iter()
                .filter(|(foot, _, _)| (foot.x - middle.x).hypot(foot.z - middle.z + 300.0) < 150.0)
                .map(|(foot, tall, kind)| {
                    (
                        (foot.x * 100.0) as i64,
                        (foot.z * 100.0) as i64,
                        (tall * 100.0) as i64,
                        kind,
                    )
                })
                .collect();

            stood.sort();
            stood
        };
        let from_here = near(middle + vec3(0.0, 0.0, 120.0));
        let from_there = near(middle + vec3(-180.0, 0.0, -220.0));

        assert!(
            !from_here.is_empty(),
            "no trees grow in the ground this looks at, so it asks nothing"
        );
        assert_eq!(
            from_here, from_there,
            "the same ground grows a different wood depending where it is \
             looked at from"
        );
    }

    /// Spec 0343: and there are hundreds of them rather than thousands.
    ///
    /// **Because every one is 1,100 triangles and all of them are
    /// built every frame.** Six hundred trees cost 0.74 of a millisecond
    /// on the frame from 45 metres up, which went from 16.81 to 17.55,
    /// and 666,000 triangles of the 1.9 million in it. Ten times that
    /// is the crop's own mistake made again with a heavier mesh.
    #[test]
    fn the_far_country_is_hundreds_of_trees_and_not_thousands() {
        let reaches = reaches();
        let stood = groves(reaches, at(reaches) + vec3(0.0, 0.0, 120.0)).len();

        assert!(
            (200..1200).contains(&stood),
            "the groves come to {} trees",
            stood
        );
    }

    /// A cypress is not a solid of revolution.
    ///
    /// Jake, up the lane: *the cypresses could be more detailed and not
    /// so smooth.* They were `cellar::turned` on a plain profile, which
    /// is a lathe: the same radius all the way round at every height,
    /// and no roughness it can carry but rings.
    ///
    /// **Measured round a ring and not looked at.** Every vertex of one
    /// ring is the same height, so what this reads is how much the
    /// radius moves round it. A lathe answers nought.
    ///
    /// Its control is `CYPRESS_RAGGED` set to nought, which is the
    /// lathe back.
    #[test]
    fn a_cypress_is_rough_round_as_well_as_up() {
        for kind in 0..CYPRESS_KINDS {
            let mesh = cypress_mesh(kind);
            let mut rings: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();

            for one in mesh.vertices.iter() {
                let [x, y, z] = one.position;

                rings
                    .entry((y * 1000.0) as i32)
                    .or_default()
                    .push(x.hypot(z));
            }

            // the middle of the tree, where there is something to vary:
            // the two ends come to a point whatever this does
            let mut moved = 0;

            for (_, round) in rings.iter().filter(|(up, _)| **up > 100 && **up < 800) {
                let (low, high) = round
                    .iter()
                    .fold((f32::MAX, 0.0f32), |(a, b), r| (a.min(*r), b.max(*r)));

                if high > low * 1.15 {
                    moved += 1;
                }
            }

            assert!(
                moved > 30,
                "cypress {} has {} rings out of round, so it is a turned \
                 cone with a waist",
                kind,
                moved
            );
        }

        // and the three are three, not one mesh built three times
        let shapes: Vec<Vec<f32>> = (0..CYPRESS_KINDS)
            .map(|kind| {
                cypress_mesh(kind)
                    .vertices
                    .iter()
                    .map(|one| one.position[0])
                    .collect()
            })
            .collect();

        assert_ne!(shapes[0], shapes[1], "two of the cypresses are one tree");
        assert_ne!(shapes[1], shapes[2], "two of the cypresses are one tree");
    }

    /// The roof is a roof: the slopes meet on a ridge over the wall
    /// head, and each end is filled.
    ///
    /// Jake, standing off the house's west side, which is the first
    /// time anybody had looked at it from anywhere but down the lane:
    /// *is this what a roof looks like in elysium?*
    ///
    /// Two faults in that one picture. The lean carried the wrong sign,
    /// so the slopes rose outward from a ridge at the wall head, which
    /// is a valley: from the side, a wide V with the sky coming through
    /// it. And each end was open, because a box with a pitched lid over
    /// it has a triangle at each end that nothing fills.
    ///
    /// **Both are invisible from the front**, which is where every
    /// picture of this house had been taken. So this reads the slabs'
    /// own corners rather than the constants they were built from: the
    /// two inner edges have to arrive at one height, and that height
    /// has to be over the two outer ones.
    ///
    /// Its controls are the lean's sign, and `gables` cut to one end.
    #[test]
    fn the_roof_meets_on_a_ridge_and_both_ends_are_shut() {
        let reaches = reaches();
        let whole = house(reaches);

        // where a slab's two long edges come to rest, inner first
        let edges = |(middle, size, lean): (Vec3, Vec3, f32)| {
            [-1.0f32, 1.0].map(|end| {
                let along = end * size.z * 0.5;

                middle + vec3(0.0, -along * lean.sin(), along * lean.cos())
            })
        };

        let [west, east] = roof(reaches);
        let (one, other) = (edges(west), edges(east));

        // the inner edge of each is the one nearer the house's middle
        let ridge = |got: [Vec3; 2]| match (got[0].z - whole.center().z).abs()
            < (got[1].z - whole.center().z).abs()
        {
            true => (got[0], got[1]),
            false => (got[1], got[0]),
        };
        let (ridge_one, eave_one) = ridge(one);
        let (ridge_other, eave_other) = ridge(other);

        assert!(
            (ridge_one.y - ridge_other.y).abs() < 0.01
                && (ridge_one.z - ridge_other.z).abs() < 0.01,
            "the two slopes do not meet: one arrives at {:.2},{:.2} and the \
             other at {:.2},{:.2}",
            ridge_one.z,
            ridge_one.y,
            ridge_other.z,
            ridge_other.y
        );
        assert!(
            ridge_one.y > eave_one.y + 0.5 && ridge_one.y > eave_other.y + 0.5,
            "the slopes meet at {:.2} and their outer edges are at {:.2} and \
             {:.2}, so this is a valley and not a roof",
            ridge_one.y,
            eave_one.y,
            eave_other.y
        );
        assert!(
            eave_one.y >= HOUSE_TALL - 0.01 && eave_other.y >= HOUSE_TALL - 0.01,
            "an eave hangs below the wall head it sits on"
        );
        assert!(
            (ridge_one.y - (HOUSE_TALL + RIDGE)).abs() < 0.01,
            "the ridge stands at {:.2} where the wall head and RIDGE put it \
             at {:.2}",
            ridge_one.y,
            HOUSE_TALL + RIDGE
        );

        // and the triangle each end of that is filled, at the two ends
        let ends: Vec<f32> = gables(reaches)
            .iter()
            .map(|(middle, size, turn)| {
                assert!(
                    (middle.y - HOUSE_TALL).abs() < 0.01,
                    "a gable sits at {:.2} rather than on the wall head",
                    middle.y
                );
                assert!(
                    (size.y - RIDGE).abs() < 0.01 && (size.x * 2.0 - HOUSE_DEEP).abs() < 0.01,
                    "a gable is {:.2} by {:.2} where the roof over it is \
                     {:.2} by {:.2}",
                    size.x * 2.0,
                    size.y,
                    HOUSE_DEEP,
                    RIDGE
                );
                assert!(
                    (turn.abs() - std::f32::consts::FRAC_PI_2).abs() < 0.01,
                    "a gable has not been stood across the end of the house"
                );

                middle.x
            })
            .collect();

        for face in [whole.min.x, whole.max.x] {
            assert!(
                ends.iter().any(|at| (at - face).abs() < 0.01),
                "the end of the house at {:.2} is open to the roof",
                face
            );
        }
    }

    /// The leaf stands inside the opening it swings in, and the door is
    /// read by three values rather than one.
    ///
    /// Jake, standing in front of the first one: *it doesn't quite read
    /// like a door, just a flat panel in a wall.* What it was missing
    /// was depth, a frame, and a leaf, and the leaf is the one that
    /// brings a fault of its own: a door 1.6 wide swung two thirds of a
    /// right angle reaches a metre and a half back, and the opening it
    /// swings into was 0.85 deep. It stood through the wall behind it.
    ///
    /// **So this reads the swing and the depth off each other** rather
    /// than checking either against a number written here. The two are
    /// separate constants on purpose, since a hole's depth and a door's
    /// swing are two questions with near answers and not one.
    ///
    /// Its controls are `REVEAL` back to 0.85, and the three colours
    /// flattened to one.
    #[test]
    fn the_leaf_stands_in_the_opening_and_is_dark_against_the_light() {
        let reaches = reaches();
        let door = doorway(reaches);
        let (middle, size, swung) = leaf(reaches);
        let back = door.min.z - REVEAL;

        // the free edge, which is the corner that reaches furthest in
        let free = middle + vec3(swung.cos() * size.x * 0.5, 0.0, -swung.sin() * size.x * 0.5);

        assert!(
            free.z >= back,
            "the leaf reaches {:.2} and the opening ends at {:.2}, so the \
             door stands {:.2} through the wall behind it",
            free.z,
            back,
            back - free.z
        );
        assert!(
            free.z <= door.min.z,
            "the leaf's free edge is out in front of the opening"
        );
        assert!(
            swung > 0.9,
            "a door open {:.0} degrees reads as a door that is shut",
            swung.to_degrees()
        );
        assert!(
            middle.y * 2.0 <= door.max.y + 0.01 && size.y > door.max.y * 0.9,
            "the leaf is not the height of the way it fills"
        );

        // and the three values the eye reads it by: the light brightest,
        // the wall under it, the leaf far under that. A door with one
        // value is the flat panel Jake saw.
        let (light, wall, leaf_) = (
            crate::aim::ELYSIUM_DOORLIGHT.x,
            crate::aim::ELYSIUM_HOUSE.x,
            crate::aim::ELYSIUM_LEAF.x,
        );

        assert!(
            light > wall * 1.6,
            "the light in the door is {:.2} against a wall at {:.2}, which \
             is a panel and not an opening",
            light,
            wall
        );
        assert!(
            leaf_ < wall * 0.4,
            "the leaf is {:.2} against a wall at {:.2}, so it will not read \
             as dark against the light",
            leaf_,
            wall
        );
    }

    /// The porch stands clear of the door and the light sits inside it.
    ///
    /// Jake, from the colonnade: *the building with the door could be
    /// more ornate or obvious in some way, i can barely tell it's
    /// there.* What answers that is two posts, a beam and a lit panel,
    /// and the two ways that goes wrong are a post in the doorway and a
    /// light standing proud of the wall it is meant to be behind.
    #[test]
    fn the_porch_frames_the_door_rather_than_filling_it() {
        let reaches = reaches();
        let door = doorway(reaches);
        let lit = doorlight(reaches);

        for foot in porch_posts(reaches) {
            let half = PORCH_POST * 0.5;

            assert!(
                foot.x + half < door.min.x || foot.x - half > door.max.x,
                "a porch post at {:.2} stands in a doorway from {:.2} to \
                 {:.2}",
                foot.x,
                door.min.x,
                door.max.x
            );
        }

        assert!(
            lit.max.z <= door.min.z,
            "the light in the door stands {:.3} proud of the opening it \
             is behind",
            lit.max.z - door.min.z
        );
        assert!(
            lit.min.x >= door.min.x && lit.max.x <= door.max.x,
            "the light is wider than the door it shows through"
        );
        assert!(
            crate::aim::ELYSIUM_DOORLIGHT.x > 1.0,
            "the light in the door is a reflectance, so it needs \
             something shining on it and there is nothing out there"
        );
    }
}
