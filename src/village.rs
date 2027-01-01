//! A village out in the field, with people living in it. Spec 0068.
//!
//! **South of the way out, where the bridge is west.** Spec 0054's bridge runs
//! west along the gap's own middle line and the whole of the trail ends up
//! there. A village on that line is on the way to something; this one is off
//! it, so walking to it is a choice rather than a step.
//!
//! Nothing here is behind a door. The cabins are solid lumps with lit windows,
//! as spec 0056's outbuildings are: the hall at the top of the bridge is the
//! one building in this game you go into. What this place is for is being
//! walked through, and everything it has to show is on the ground.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How far west of the garden's ground the village's middle stands, and how
/// far south of the way out.
///
/// **Measured off the things it must not touch.** The bridge's foot is
/// `bridge::OUT` west of the garden on the way's own line, and it climbs west
/// from there, so south is the free direction. Forty-four is far enough that
/// the garden's wall does not frame it and near enough that you can see it
/// from the gap and decide to go.
///
/// **That last clause was not true for a long time.** Jake, 2026-11-15: the
/// village seems sort of just randomly out there with no obvious path to it
/// from anywhere until it is already in view. Standing in the gap and aiming
/// straight at this place put a stand of birch across the whole of it, and
/// seventy-two metres of undifferentiated grass under that. The distance was
/// never the problem and moving it would not have helped. Spec 0086 keeps
/// the promise two ways instead: `path` wears a line from the gap to where
/// the street's ruts run out, and `along_the_path` is what stops the field
/// sowing anything across the view down it.
pub const WEST: f32 = 56.0;
pub const SOUTH: f32 = 46.0;

/// The middle of the street, on the ground.
pub fn at(reaches: f32) -> Vec3 {
    vec3(
        crate::field::starts(reaches) - WEST,
        0.0,
        crate::garden::at(reaches).z - SOUTH,
    )
}

/// How long the street runs and how wide it is between the fronts.
///
/// **Ten across, which is two wagons and a walk.** A wagon here is 2.4 wide
/// and the rule this building furnishes by wants 1.05 clear of everything for
/// a body: a street of six would be a corridor with carts in it.
pub const STREET_LONG: f32 = 58.0;
pub const STREET_WIDE: f32 = 10.0;

/// What the staged shot of the village is asked for by, and the name of the
/// file it lands in.
///
/// The one account of it, like `beyond::slugged`: `--screenshot=village` and
/// `media/village.png` and nowhere else says so.
pub const SHOT: &str = "village";

/// What hour the staged shot is taken at, and under which sky.
///
/// **A shot of this place is a shot of a sky**, which no other staged shot
/// in this building is: the rest are in the hall or behind its wall. The
/// first day the building ever has is a storm, so the hour is not enough on
/// its own and `sky::under` is what finds a day that is both.
///
/// Mid-morning, with the sun off the street's own line, so the fronts down
/// one side are lit and the other side is in shade. Noon down a street that
/// runs east and west is a street with no shadow in it.
pub const SHOT_AT: f32 = 0.28;
pub const SHOT_SKY: &str = "fair";

/// How long a day lasts while the shot is being taken.
///
/// **Its own number rather than `tour::FILM_DAY`.** The two agree today and
/// are not the same question: that one is how long a fifty-eight second film
/// may take to cross one evening, this one is how little five seconds of
/// staging may move the sky. The photographer runs a game for five seconds
/// before it draws, which at `sky::DAY` is a quarter of a day: the first
/// take of this shot asked for mid-morning and got the middle of the night.
pub const SHOT_DAY: f32 = 20.0 * 60.0;

/// Where a staged shot of the village stands, which way it looks and how far
/// down, per spec 0071.
///
/// **Said as shares of the street rather than as metres.** A picture of this
/// place framed by three numbers in metres is a picture that comes apart the
/// day a cabin moves, which is the fault `around` was written to answer one
/// paragraph below. A third of the way out from the middle is a third of the
/// way out however long the street gets.
///
/// Down the street from inside its east end, which is the end you would
/// arrive at, and an eighth of the width off the middle so the ruts leave
/// the frame at a corner rather than running up the centre of it. Aimed a
/// little under the eye, because the street is what the picture is of and
/// the sky is not.
///
/// **A quarter of the width off was too far**, and in the way Jake has
/// already named once, on the arcade's own still: the near cabin on that
/// side stood across a third of the frame, and the picture's job is the
/// street rather than a cabin.
///
/// **And a third of the way out was too near the wagon.** Spec 0086. At
/// 0.34 the east cart stood 5.7 metres down the street and 5.1 across,
/// which is close enough to be seen end on and cropped by the frame: a
/// wheel, a man, and no wagon. Spec 0084 put a sack in his hands and the
/// picture still read as somebody wrestling a cartwheel, because what was
/// wrong with it by then was the camera. At 0.42 the whole cart is in and
/// side on, which is what makes the errand legible.
///
/// Half the width off instead of 0.12, for the same reason 0.12 replaced
/// 0.25 and in the other direction: standing back put the timber stacked
/// against the near cabin into the left of the frame as a dark mass. The
/// offset still has its original job, which is keeping the ruts out of
/// the middle, and 0.06 is the least that still does it. Nought was tried
/// and runs them straight up the centre.
pub fn posed(reaches: f32) -> (Vec3, f32, f32) {
    let middle = at(reaches);
    let stand = middle + vec3(STREET_LONG * 0.42, 0.0, STREET_WIDE * 0.06);
    let look = middle + vec3(-STREET_LONG * 0.24, crate::EYE - 0.3, STREET_WIDE * 0.1);
    let way = look - (stand + Vec3::Y * crate::EYE);
    let flat = vec3(way.x, 0.0, way.z).length();

    (stand, way.x.atan2(-way.z), way.y.atan2(flat))
}

/// And how far the whole place reaches, which is what keeps trees out of it
/// and what the tests measure against.
///
/// **Worked out from what is in it rather than written down.** A second
/// number for how big the village is drifts from the first the moment a
/// cabin moves, and the first build had exactly that: a box that said 38
/// metres while the barn stood at 43.
pub fn around(reaches: f32) -> Aabb {
    let middle = at(reaches);
    let mut box_ =
        Aabb::from_center_size(middle + Vec3::Y * 5.0, vec3(STREET_LONG, 10.0, STREET_WIDE));

    for one in built(reaches) {
        let walls = one.footprint();
        box_ = Aabb::new(box_.min.min(walls.min), box_.max.max(walls.max));
    }

    // and a margin, so the edge of it is not the wall of a cabin
    Aabb::new(
        box_.min - vec3(5.0, 0.0, 5.0),
        box_.max + vec3(5.0, 0.0, 5.0),
    )
}

/// Everything here carried onto the ground, as one rigid thing.
///
/// **A cluster and not a scatter.** Spec 0136. The field's trees each lean
/// with the ground under them, because each is its own thing standing on
/// its own spot. A street is not: its cabins are level with each other,
/// its well is level with its trough, and a village whose far end leaned
/// away from its near one would not be a village. So the whole of it is
/// carried by where it stands, and what answers for the ground falling
/// away under its edges is a base, which is the idiom the bridge's foot
/// already uses.
///
/// A `Transform` in and a `Transform` out, so a draw site wraps what it
/// already had rather than being rewritten.
pub fn rides(reaches: f32, stood: blitzkit::mesh::Transform) -> blitzkit::mesh::Transform {
    let (anchor, turn) = crate::world::riding(at(reaches));

    blitzkit::mesh::Transform {
        position: anchor + turn * (stood.position - at(reaches)),
        rotation: turn * stood.rotation,
        scale: stood.scale,
    }
}

/// And one point of it, for the things that are placed rather than drawn.
pub fn carries(reaches: f32, flat: Vec3) -> Vec3 {
    crate::world::about(at(reaches), flat)
}

/// Whether this is inside the village, for the field to keep its trees and
/// its flowers out.
///
/// **A share wider than `around`**, because a tree whose trunk is just
/// outside still has a crown over the roof.
pub fn shades(reaches: f32, at: Vec3) -> bool {
    let box_ = around(reaches);
    let out = 3.0;

    at.x > box_.min.x - out
        && at.x < box_.max.x + out
        && at.z > box_.min.z - out
        && at.z < box_.max.z + out
}

/// One building: the middle of its footprint, how far it runs each way, and
/// how high its eaves and its ridge stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Built {
    pub at: Vec3,
    /// What it is, which is not the same question as what it is painted.
    ///
    /// **It was `render.is_none()` until spec 0285.** One building with no
    /// render meant the barn, and that held for exactly as long as the barn
    /// was the only thing out here that was not a house. The chapel is open
    /// to its own roof like the barn and limewashed like a house, so the one
    /// flag could not say both.
    pub kind: Kind,
    /// East and west, and north and south.
    pub wide: f32,
    pub long: f32,
    pub eaves: f32,
    pub ridge: f32,
    /// Which way its gable looks, as a facing. The street is east and west,
    /// so the cabins face across it and the barn closes the end.
    pub faces: f32,
    /// Which render it wears, per spec 0123, or none at all if it is the
    /// barn. A barn is not a townhouse and painting it one would say the
    /// place has no working buildings in it.
    pub render: Option<usize>,
}

/// What a building out here is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// One of the six that front the street, floored into storeys.
    Cabin,
    /// The working building that closes the west end.
    Barn,
    /// The one set back off the street, open to its own roof.
    Chapel,
}

impl Built {
    /// The box of its walls, which is what you walk round.
    pub fn walls(&self) -> Aabb {
        Aabb::from_center_size(
            self.at + Vec3::Y * self.eaves * 0.5,
            vec3(self.wide, self.eaves, self.long),
        )
    }

    /// And the box its roof fills, which is what one building must not share
    /// with another.
    pub fn footprint(&self) -> Aabb {
        Aabb::from_center_size(
            self.at + Vec3::Y * self.ridge * 0.5,
            vec3(self.wide, self.ridge, self.long),
        )
    }
}

/// How thick a wall, a floor or a ceiling is.
///
/// One number for all three, because a building made of slabs wants its
/// joints to land on each other and three thicknesses is three chances for
/// them not to.
pub const WALL: f32 = 0.3;

/// How high the floor inside stands over the ground outside.
///
/// **A doorstep and no more.** [`crate::walk::RIDES`] is the rise somebody
/// walks over without it counting as a step, and half of it is comfortably
/// inside that, so going in through the door is one movement. It is not
/// nought because the ground is drawn under the building too, and two
/// surfaces in one plane fight.
pub const FLOOR_UP: f32 = crate::walk::RIDES * 0.5;

impl Built {
    /// Whether this one is open to its own roof.
    ///
    /// The barn is, the chapel is, and a townhouse is not: a barn and a
    /// chapel are each one volume with a roof over it, and the rows of
    /// windows up a townhouse's front say it has floors.
    pub fn open_to_the_roof(&self) -> bool {
        self.kind != Kind::Cabin
    }

    /// How high the ceiling over its ground floor stands.
    pub fn ceiling(&self) -> f32 {
        if self.open_to_the_roof() {
            self.eaves
        } else {
            STOREY
        }
    }

    /// The clear air inside it, which is what somebody stands in.
    pub fn inside(&self) -> Aabb {
        self.inside_at(0)
    }

    /// How many rooms stand on top of one another in it.
    ///
    /// The barn is one room whatever its height says, because it is open
    /// to its own roof and has no ceiling to stand a floor on.
    pub fn rooms(&self) -> usize {
        if self.open_to_the_roof() {
            1
        } else {
            storeys(self)
        }
    }

    /// The room on one floor, counted from the ground.
    pub fn inside_at(&self, floor: usize) -> Aabb {
        let walls = self.walls();
        let low = self.at.y + floor as f32 * self.ceiling();

        Aabb::new(
            vec3(walls.min.x + WALL, low + FLOOR_UP, walls.min.z + WALL),
            vec3(
                walls.max.x - WALL,
                low + self.ceiling() - WALL,
                walls.max.z - WALL,
            ),
        )
    }
}

/// How far a building runs out to the face it looks at, and how far across
/// that face.
///
/// **Named once because the barn looks the other way.** Six of the seven
/// face along z, so their front is `long` out and `wide` across; the barn
/// closes the end of the street and faces along x, where those two swap.
/// [`doors`] had `long` and `wide` written into it and put the barn's door
/// a metre and a half clear of the barn, hanging in the air, where it had
/// been since the village was built.
pub fn out_and_across(one: &Built, looks: Vec3) -> (f32, f32) {
    if looks.x.abs() > 0.5 {
        (one.wide, one.long)
    } else {
        (one.long, one.wide)
    }
}

/// Which way along a wall its bays run.
///
/// The same frame [`walls_of`] uses, so a door and the windows over it are
/// counted from the same end. Written twice and the two disagreed in sign,
/// which is how the door came to stand a hand's width off a window.
pub fn sideways(looks: Vec3) -> Vec3 {
    if looks.x.abs() > 0.5 {
        Vec3::Z
    } else {
        Vec3::X
    }
}

/// Where the middle of one bay of a wall falls, along [`sideways`].
pub fn bay_at(across: f32, bay: usize) -> f32 {
    let bays = bays(across);

    (bay as f32 + 0.5) * (across / bays as f32) - across * 0.5
}

/// Which bay of its front a building's door stands in.
///
/// **A bay and not a fraction of the front.** It was 0.22 of the width off
/// the middle, which on a seven metre front with two bays put the door 0.21
/// from the window beside it: close enough to read as a mistake once the
/// doorway was a hole rather than a board. A door is a bay of the facade
/// like a window is, and takes that bay's ground floor window with it.
pub fn door_bay(across: f32) -> usize {
    let bays = bays(across);
    let want = across * DOOR_ASIDE + across * 0.5;

    ((want / (across / bays as f32)).floor() as usize).min(bays - 1)
}

/// How far back from the street the fronts stand.
pub const SET_OFF: f32 = STREET_WIDE * 0.5;

/// The cabins and the barn.
///
/// **None of them the same size**, which is the whole of what tells a village
/// from a row of sheds. Spec 0056's steading has three outbuildings off a lane
/// and reads as a steading because they differ; four identical ones read as a
/// barracks, which is what this was on its first build.
pub fn built(reaches: f32) -> Vec<Built> {
    let middle = at(reaches);
    let one =
        |along: f32, side: f32, wide: f32, long: f32, eaves: f32, ridge: f32, render: usize| {
            Built {
                at: vec3(
                    middle.x + along,
                    middle.y,
                    middle.z + side * (SET_OFF + long * 0.5),
                ),
                wide,
                long,
                eaves,
                ridge,
                // **Looking at the street, which is the other way round from the
                // first build.** A facing of nought in this building looks down
                // -z, so the row standing north of the street has to be PI to
                // look back at it. Written the obvious way, every door and every
                // window was on the back of its own cabin and the street was a
                // run of blank gables.
                faces: if side > 0.0 { 0.0 } else { PI },
                kind: Kind::Cabin,
                render: Some(render),
            }
        };

    // **Three storeys and four, per spec 0123.** They stood 2.4 to 2.8 to
    // the eaves, which is one, and a ten metre street between one-storey
    // buildings is a frontier main street because that is what it is. The
    // smallest of them was 8.4, which is 2.9 storeys and floors to two, so
    // it carried two rows of windows where its neighbours carried three or
    // four. Three `STOREY`s exactly, 8.7, floors to two as well, which was
    // tried rather than worked out: the quotient lands just under three in
    // an f32, so the number has to clear three and not meet it.
    //
    // The street is not squeezed to answer any of that; the buildings are
    // given the height the street already had room for. Each still differs
    // from its neighbour, which is spec 0068's own argument for why this reads as a
    // village and not a row of sheds, and no two side by side take the same
    // render.
    vec![
        // the north side, nearest the way you come in
        one(-16.0, -1.0, 7.0, 6.0, 9.2, 13.0, 0),
        one(-4.0, -1.0, 9.0, 7.0, 11.6, 15.8, 2),
        // **Grown from 6 by 5.5 for the stair, per spec 0282.** A
        // flight is 1.1 clear of the door's wall and 3.3 long, so a room
        // 4.9 deep left half a metre of landing behind its head, and at
        // 5.4 across the gap between the table and the flight came out
        // 0.95 against a body 0.9. Space is free out here; the room is
        // grown rather than what is in it squeezed.
        one(9.0, -1.0, 7.0, 6.5, 8.9, 12.0, 4),
        // and the south, set along differently so the street is not a
        // corridor of pairs, and with a wide gap left between the last two
        // for the common the fire stands on
        one(-22.0, 1.0, 6.5, 6.0, 8.8, 12.4, 1),
        one(-11.0, 1.0, 8.0, 6.5, 10.4, 14.4, 3),
        one(11.0, 1.0, 7.5, 6.0, 9.6, 13.4, 5),
        // **And the barn, closing the west end from beyond it.** It was
        // put inside the street's own run on the first build, 15 deep
        // against a street 10 wide, so it lay across the thing it was
        // meant to close. `tests::the_street_is_clear` said so before
        // anything had been drawn.
        Built {
            at: vec3(middle.x - STREET_LONG * 0.5 - 8.0, middle.y, middle.z),
            wide: 12.0,
            long: 15.0,
            eaves: 6.0,
            ridge: 10.6,
            faces: FRAC_PI_2,
            kind: Kind::Barn,
            render: None,
        },
        // **And the chapel, set back off the north side at the east end.**
        // You come into the village from the east, so it is passed on the
        // way in and stands in view down the street's whole length, and
        // being off the line of the fronts it does not close the end you
        // arrive at. Standing a little apart is also what a chapel does.
        Built {
            at: vec3(
                middle.x + crate::chapel::ALONG,
                middle.y,
                middle.z - (SET_OFF + crate::chapel::SET_BACK + crate::chapel::LONG * 0.5),
            ),
            wide: crate::chapel::WIDE,
            long: crate::chapel::LONG,
            eaves: crate::chapel::EAVES,
            ridge: crate::chapel::RIDGE,
            // its gable and its door to the street, the way the fronts are
            faces: PI,
            kind: Kind::Chapel,
            render: Some(crate::chapel::RENDER),
        },
    ]
}

/// How far clear of a thing somebody stands when their errand is at it.
pub const CLEAR_OF: f32 = 1.6;

/// The firepit in the middle of the street, and the ring round it.
pub const RING_WIDE: f32 = 2.4;

/// How far from the middle of the fire somebody cooking on it stands.
///
/// **Nearer than `CLEAR_OF`, and it has to be.** The general clearance keeps
/// a body out of a thing it is walking past, which put the cook 2.8 metres
/// from a pot and gave him an arm 0.7 long: spec 0067's stir came out as a
/// man waving at a fire from across the common. This is the ring's own edge
/// and half a stride, which is where you stand to reach what is over it.
pub const TENDS_FROM: f32 = RING_WIDE * 0.5 + 0.5;
pub const RING_HIGH: f32 = 0.3;
pub const RING_STONES: usize = 13;
/// How hard the fire in the lane burns, in kilowatts.
///
/// **A third of the yard's, because this one has a pot over it.**
/// `POT_UP` hangs the pot 1.15 over the ring and it is 0.78 across, so
/// its underside is at 0.76 and anything taller than that is a fire
/// wearing a black hat. At this it tops out just under the pot, which
/// is what the tripod is for; at the yard's 240 it stood at 1.45 and
/// the first picture of it was a black mushroom.
pub const RING_KILOWATTS: f32 = 85.0;

/// **On the common and not in the street.** It was in the middle of the way
/// through on the first build, which is where a village puts a fire in a
/// picture and nowhere a village would put one: a street is walked down
/// before it is looked at, and `tests::the_street_is_clear` said so.
///
/// The common is the wide gap left in the south side between the last two
/// cabins, which `fences` leaves open for the same reason.
pub fn ring(reaches: f32) -> Vec3 {
    let middle = at(reaches);

    vec3(middle.x + 0.5, middle.y, middle.z + SET_OFF + 3.6)
}

/// The stones round it, each a lump of its own.
pub fn ring_stones(reaches: f32) -> Vec<(Vec3, f32)> {
    let middle = ring(reaches);

    (0..RING_STONES)
        .map(|n| {
            let round = n as f32 / RING_STONES as f32 * TAU;
            // not evenly, because a ring of even stones is a wheel
            let out = RING_WIDE * 0.5 * (0.93 + 0.14 * (round * 2.0).sin());

            (
                vec3(
                    middle.x + round.cos() * out,
                    middle.y + RING_HIGH * 0.5,
                    middle.z + round.sin() * out,
                ),
                round,
            )
        })
        .collect()
}

/// How high the pot hangs over it and how big it is.
pub const POT_UP: f32 = 1.15;
pub const POT_WIDE: f32 = 0.78;

/// The tripod the pot hangs from: three legs meeting over the fire.
pub fn tripod(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let middle = ring(reaches);
    let foot = RING_WIDE * 0.62;

    (0..3)
        .map(|n| {
            let round = n as f32 / 3.0 * TAU + 0.4;

            (
                vec3(
                    middle.x + round.cos() * foot,
                    middle.y,
                    middle.z + round.sin() * foot,
                ),
                vec3(middle.x, middle.y + POT_UP + 0.5, middle.z),
            )
        })
        .collect()
}

/// The cook pot that hangs over the fire.
///
/// **Turned, because a pot is.** `cellar::turned` is what everything round
/// in this building comes off and a box with a lid on it is a crate. Open
/// at the top and two sided, or you see through the far wall of it.
pub fn pot_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(18, 12, |v| {
        // a base that flares, a belly, a shoulder and a lid that closes.
        // **Closed at the top**, because `turned` makes one surface and an
        // open pot is one you see the far wall through from above, which is
        // where a pot over a fire is looked at from.
        let waist = if v < 0.14 {
            0.6 + v / 0.14 * 0.34
        } else if v < 0.72 {
            0.94 + ((v - 0.14) / 0.58 * PI).sin() * 0.1
        } else {
            let t = (v - 0.72) / 0.28;

            0.94 * (1.0 - t * t)
        };

        (v, waist)
    })
}

/// Where the well stands, and the trough beside it.
pub const WELL_WIDE: f32 = 1.5;
pub const WELL_HIGH: f32 = 0.85;
pub const TROUGH_LONG: f32 = 2.6;
pub const TROUGH_WIDE: f32 = 0.8;
pub const TROUGH_HIGH: f32 = 0.55;

/// Against the fronts on the south side, in the gap between two cabins, so
/// it is off the lane a wagon takes and still in the street.
pub fn well(reaches: f32) -> Vec3 {
    let middle = at(reaches);

    vec3(
        middle.x - 16.5,
        middle.y,
        middle.z + SET_OFF - WELL_WIDE * 0.7,
    )
}

pub fn trough(reaches: f32) -> Aabb {
    let one = well(reaches);

    Aabb::from_center_size(
        vec3(one.x + 2.6, one.y + TROUGH_HIGH * 0.5, one.z),
        vec3(TROUGH_LONG, TROUGH_HIGH, TROUGH_WIDE),
    )
}

/// How big a wagon is: the bed, and the wheels at its corners.
pub const WAGON_LONG: f32 = 3.6;
pub const WAGON_WIDE: f32 = 2.0;
pub const WAGON_BED: f32 = 0.95;
pub const WAGON_SIDE: f32 = 0.55;
pub const WHEEL_WIDE: f32 = 1.1;
pub const WHEEL_THICK: f32 = 0.16;
pub const SPOKES: usize = 10;

/// Where the wagons stand and which way they are pointed.
///
/// **Off the street and not on it.** A wagon in the middle of the way
/// through is the thing `tests::the_street_is_clear` exists to stop: this
/// village is walked down before it is looked at.
pub fn wagons(reaches: f32) -> Vec<(Vec3, f32)> {
    let middle = at(reaches);

    vec![
        (
            vec3(middle.x + 14.0, middle.y, middle.z - SET_OFF + 1.1),
            0.12,
        ),
        (
            vec3(middle.x - 24.0, middle.y, middle.z + SET_OFF - 1.3),
            PI - 0.2,
        ),
    ]
}

/// The hitching rail: two posts and a bar between them.
pub const RAIL_LONG: f32 = 5.0;
pub const RAIL_HIGH: f32 = 1.15;
pub const RAIL_THICK: f32 = 0.14;

pub fn rail(reaches: f32) -> Vec3 {
    let middle = at(reaches);

    vec3(middle.x + 19.5, middle.y, middle.z + SET_OFF - 1.2)
}

/// How big a horse is, as four heights off the ground and two across.
///
/// **Measured against a body**, which is `people::TALL` at 1.78. A horse's
/// back is about 1.5 and it is a bit over two metres nose to tail, so the
/// one standing next to somebody is lower at the shoulder and a good deal
/// longer. Drawn smaller it reads as a dog.
///
/// **Each one is a height and not an offset**, which is the lesson of the
/// first build: the legs were given the back's height and hung from the
/// barrel's middle, so they ran twenty centimetres into the ground and the
/// whole animal read as a table somebody had left out.
pub const HORSE_LONG: f32 = 2.1;
pub const HORSE_WIDE: f32 = 0.6;
/// The top of the back, the bottom of the barrel, and so how deep it is.
pub const HORSE_BACK: f32 = 1.5;
pub const HORSE_BELLY: f32 = 0.82;
pub const HORSE_DEEP: f32 = HORSE_BACK - HORSE_BELLY;
/// And how high the head is carried.
pub const HORSE_HEAD: f32 = 1.82;

/// Where the horses stand, and which way each faces.
///
/// At the rail, nose to it, which is where a horse that has been left is.
pub fn horses(reaches: f32) -> Vec<(Vec3, f32)> {
    let one = rail(reaches);

    (0..2)
        .map(|n| {
            let along = (n as f32 - 0.5) * RAIL_LONG * 0.46;

            (vec3(one.x + along, one.y, one.z + 1.3), 0.0)
        })
        .collect()
}

/// The fences between the cabins, each as the two ends of a run.
///
/// **So the street is a street.** Without them the gaps between the cabins
/// are ways out of it, and a village you can leave sideways from anywhere is
/// a scattering of sheds.
pub const FENCE_HIGH: f32 = 1.05;
pub const FENCE_POSTS: f32 = 1.5;

pub fn fences(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let houses = built(reaches);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        let mut along: Vec<&Built> = houses
            .iter()
            .filter(|one| one.faces != FRAC_PI_2 && (one.at.z - at(reaches).z).signum() == side)
            .collect();
        along.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));

        for pair in along.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            let z = at(reaches).z + side * (SET_OFF + 0.4);
            let from = left.at.x + left.wide * 0.5;
            let to = right.at.x - right.wide * 0.5;

            // **A gap wide enough to take a wagon is a way in and not a
            // hole to patch.** Fencing every gap closes the common the
            // fire stands on, and a village with one way into it is a
            // stockade.
            if to - from > WAGON_LONG * 2.0 {
                continue;
            }

            out.push((vec3(from, 0.0, z), vec3(to, 0.0, z)));
        }
    }

    out
}

/// The beaten earth of the street, which is what tells it from a field.
///
/// **A village has a track through it and a field does not.** Without this
/// the street was grass between two rows of cabins, which reads as a mown
/// gap rather than as the way everybody walks. Laid a hair over the field's
/// own ground, as every floor in this building is laid over what is under
/// it, because two surfaces in one plane is the fault this place keeps
/// making.
pub const TRACK_UP: f32 = 0.015;

pub fn track(reaches: f32) -> Aabb {
    let middle = at(reaches);

    Aabb::from_center_size(
        middle + Vec3::Y * (TRACK_UP - 0.05),
        vec3(STREET_LONG + 14.0, 0.1, STREET_WIDE),
    )
}

/// How wide the way there is worn, and how far clear of it the field keeps
/// its trees.
///
/// **A footpath and not a cart track.** The street's own ruts are two lines
/// at a wagon's wheel spacing, because a cart goes up and down it. Nothing
/// drives out to the gap in the garden wall, so what wears this is feet: one
/// band, wide enough for two to pass, and `RUT_WIDE` deliberately not reused.
///
/// `PATH_CLEAR` is not the crown's reach but the sightline's. The village's
/// own keep-out is a share wider than `around` so a trunk just outside does
/// not hang a crown over a roof, which is a question about what is above
/// you. This one is a question about what you can see along: the whole
/// reason the way there exists is that the module header promises you can
/// see this place from the gap and decide to go, and the field had grown a
/// stand of birch across that line. Crowns meeting overhead are welcome and
/// do not close the view.
///
/// **Four and not two and a half**, which was tried and is in a picture.
/// Two and a half keeps the run itself clear of trunks, which is all a
/// footpath needs, and left a conifer standing square across the view of
/// the village from the gap. The run and the sightline are not the same
/// line: the run meets the street's east end and the village's middle is
/// most of thirty degrees west of it, so a tree beside the path can still
/// be in front of the place. Four is what took that one out. This clears
/// the view by happening to rather than by aiming, and a second keep-out
/// along gap to middle would be two bare stripes crossing in a field.
pub const PATH_WIDE: f32 = 1.2;
pub const PATH_CLEAR: f32 = 4.0;

/// How far the way there bows off the straight line between its ends, and in
/// how many steps the ribbon that carries it is built.
///
/// **Jake, 2026-11-22: it looks like a series of rectangles and not a true
/// curved path.** Both halves of that were true and they are separate
/// faults. The rectangles were forty boxes laid end to end, each the run's
/// one heading, each thrown a tenth of a metre sideways of the last: the
/// joins notched the edges and the end faces showed. The straightness was
/// the line itself. What it had was a wander of a seventh of a metre over
/// fifty, which is a surveyed road with a tremor in it.
///
/// A bow of three and a half is a path that visibly goes somewhere other
/// than straight, and it leans toward the village's own middle rather than
/// away from it: `PATH_CLEAR` clears the sightline from the gap by lying
/// near it, so a bow the other way would walk the cleared strip off the
/// view it exists to keep open.
///
/// Ninety-six steps over fifty-two metres is a vertex every half metre,
/// which carries a bow of this size with no corner you can find by walking
/// along it.
pub const PATH_BOW: f32 = 3.6;
pub const PATH_STEPS: usize = 96;

/// How much of the way there one tile of [`grit`] covers, in metres.
///
/// A little over a pace, so a chip in it is a chip and the tile's own
/// repeat is longer than the path is wide. The path's uv is laid in these
/// rather than nought to one over the whole run: a 52 metre ribbon with one
/// tile stretched down it would be a chip half a metre long.
pub const PATH_TILE: f32 = 1.1;

/// How far out of the gap the way there begins.
///
/// **Clear of the wall it comes through**, so it reads as leaving the gap
/// rather than as a floor laid in it. The garden's own ground is two
/// centimetres over the field's and covers whatever it overlaps, so a piece
/// started in the opening would be a piece nobody sees.
pub const PATH_OFF: f32 = 2.0;

/// The two ends of the way there: out of the gap, to where the street's own
/// ruts run out.
///
/// **It ends where the ruts do and not where the street does.** They run
/// seven metres past each end already, because a cart that stops at the
/// first cabin is a cart that was lowered in. Meeting them there is what
/// makes one way of getting here rather than two things that nearly touch.
pub fn path_runs(reaches: f32) -> (Vec3, Vec3) {
    let (from, to) = crate::field::way(reaches);
    let middle = at(reaches);

    (
        vec3(
            crate::field::starts(reaches) - PATH_OFF,
            0.0,
            (from + to) * 0.5,
        ),
        vec3(middle.x + (STREET_LONG + 14.0) * 0.5, 0.0, middle.z),
    )
}

/// A point on the middle of the way there, from nought at the gap to one
/// where the street's own ruts take over.
///
/// **One account of the line**, which is the lesson the ruts already carry:
/// the ribbon is built from this, the trees are kept off it by this, and
/// the two would have come apart the first time either moved.
///
/// The bow leans toward the village and returns to the straight line at
/// both ends, because both ends are fixed: the gap is a hole in a wall and
/// the far end is where the ruts run out. The short wander on top of it is
/// the one the pieces always had, read off the distance down the run rather
/// than off a step number, so it is a wave in the line and not a tremor in
/// it.
pub fn path_at(reaches: f32, on: f32) -> Vec3 {
    let (from, to) = path_runs(reaches);
    let way = to - from;
    let long = way.length();
    let along = way / long;
    // across the run, which is the heading turned a quarter
    let across = vec3(-along.z, 0.0, along.x);
    // which side of the straight line the village's own middle is on, named
    // rather than written as a sign: the run ends at the street's east end
    // and the place itself is most of thirty degrees west of that, so
    // "toward the village" and "to the left" are not the same claim and only
    // one of them stays true if either end moves
    let toward = (at(reaches) - to).dot(across).signum();
    let down = on * long;

    // **One envelope over both of them.** The bow and the wander are each
    // how far off the straight line the walk goes, and both ends of the walk
    // are pinned: a wander that does not fade with the bow leaves the line
    // five centimetres clear of the gap it comes out of.
    from + along * down
        + across
            * (on * PI).sin()
            * (PATH_BOW * toward + (down * 0.21).sin() * 0.14 + (down * 0.53).sin() * 0.07)
}

/// Which way the way there is heading at a point on it, and which way is
/// across it there.
///
/// **Public since spec 0295**, which stands a bridge on the path and has to
/// turn it the way the walk is going. A bridge that worked out its own
/// heading off two samples of `path_at` would be a second account of which
/// way the path points, and the path bows and wanders.
pub fn path_heads(reaches: f32, on: f32) -> (Vec3, Vec3) {
    let step = 0.5 / PATH_STEPS as f32;
    let ahead = path_at(reaches, (on + step).min(1.0)) - path_at(reaches, (on - step).max(0.0));
    let along = ahead.normalize_or_zero();

    (along, vec3(-along.z, 0.0, along.x))
}

/// How far the way there is worn out from its middle at a share of the run,
/// on the given side.
///
/// **A path has two edges and neither is a line.** Worn by feet that mostly
/// go down the middle, so the band is about as wide everywhere and about is
/// the whole of it: an edge off one number is a kerb. Each side has its own
/// phase, so the two do not swell and shrink together like a throat.
///
/// **Read off the share of the run and not off the metres walked**, which
/// are two numbers that nearly agree and are wanted in two places. The
/// ribbon's uv needs the metres actually walked, or the grit stretches
/// where the line bends. Its edge needs a number anything asking about the
/// edge can work out for itself: `on_the_way` is handed a spot in a field
/// and has no walk behind it, and an edge it reckoned a different way from
/// the one the mesh is built on is the grass line and the real line coming
/// apart.
fn path_edge(reaches: f32, on: f32, side: f32) -> f32 {
    let (from, to) = path_runs(reaches);
    let down = (to - from).length() * on;

    PATH_WIDE * 0.5
        + (down * 0.9 + side * 5.0).sin() * 0.09
        + (down * 2.3 + side * 11.0).sin() * 0.05
}

/// How far in from its edge the way there is trodden bare.
///
/// **Grass comes over the edge of a path, and the edge is where it starts.**
/// Spec 0126 left the grit stopping dead at a line with mown turf beside it,
/// because `field::cover` was kept off `along_the_path`: four metres either
/// side of a path 1.2 wide, so the one thing that could have broken the line
/// was the one thing not allowed within three metres of it. A hand's breadth
/// in from each side is what a tuft may stand on.
pub const PATH_OVER: f32 = 0.18;

/// Whether a spot is on the worn part of the way there, where nothing grows.
///
/// **The footprint and not the sightline.** [`along_the_path`] is the view
/// down the run, which is why it is four metres wide and why the trees
/// honour it. Ground cover honours this instead, which is the ribbon itself
/// less [`PATH_OVER`] at each side. The bridge's abutment is the same
/// lesson written down two specs earlier: its own footprint and not
/// `bridge::shades`, or there is a bald stripe down the field.
pub fn on_the_way(reaches: f32, at: Vec3) -> bool {
    beside_the_way(reaches, at).is_some_and(|off| off < 0.0)
}

/// How far a spot lies outside the worn part of the way there, in metres,
/// or nothing at all if it is not near it.
///
/// Negative on the path itself. [`on_the_way`] is this and a sign test; the
/// number is here because whether the grit's edge is broken is a question
/// about how near the nearest tuft gets to it, and a test that can only ask
/// yes or no cannot tell a verge from a path.
pub fn beside_the_way(reaches: f32, at: Vec3) -> Option<f32> {
    // the four metre corridor first, which is the cheap half of this and
    // takes nearly every spot the field asks about
    if !along_the_path(reaches, at) {
        return None;
    }

    let (from, to) = path_runs(reaches);
    let way = to - from;
    let how_far = way.length_squared();

    if how_far < 1e-6 {
        return None;
    }

    // and then the curve itself, finely, because a tuft judged off the path
    // when it is on it stands in the middle of the gravel
    let part = ((at - from).dot(way) / how_far).clamp(0.0, 1.0);
    let (on, near) = (-20..=20)
        .map(|n| (part + n as f32 * 0.005).clamp(0.0, 1.0))
        .map(|on| (on, path_at(reaches, on)))
        .min_by(|a, b| {
            a.1.distance_squared(at)
                .total_cmp(&b.1.distance_squared(at))
        })?;

    let (_, across) = path_heads(reaches, on);
    let off = (at - near).dot(across);

    Some(off.abs() - (path_edge(reaches, on, off.signum()) - PATH_OVER))
}

/// The way there, as one worn ribbon laid on the field.
///
/// **One mesh and not forty boxes.** Each box carried the run's one heading
/// and was thrown sideways of the last, so every join notched both edges
/// and showed an end face: Jake read it off a screenshot as a series of
/// rectangles. A strip built from [`path_at`] turns where the line turns,
/// has no joins to notch, and costs a tenth of the triangles the boxes did.
///
/// Its uv runs in [`PATH_TILE`]s along the walk and across the width, so
/// [`grit`] tiles down it at the size a chip of gravel actually is, and the
/// bump the engine bends by is read in the same units.
pub fn path_mesh(reaches: f32) -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    // laid on the field's own ground, which sits `field::DROP` under the
    // garden's, and only far enough proud of it to keep the two out of one
    // plane
    //
    // **And riding over spec 0294's brook where it meets it**, since the
    // brook's berm stands a quarter of a metre over the field and a path
    // laid flat under it is a path that vanishes for ten metres and comes
    // back. `brook::rides` holds at the lip, so the gravel walks up the
    // bank and stops, and the span between is cut out below and carried by
    // spec 0295's bridge.
    let laid = -crate::field::DROP + 0.002;
    let up = [0.0, 1.0, 0.0];

    let mut vertices = Vec::with_capacity((PATH_STEPS + 1) * 2);
    let mut indices = Vec::with_capacity(PATH_STEPS * 6);
    // metres walked rather than the share of the run, because the bow makes
    // the line longer than the line between its ends and a texture laid in
    // shares would stretch where it bends. The edge is reckoned off the
    // share instead, and `path_edge` says why the two are not one number.
    let mut walked = 0.0f32;
    let mut last = path_at(reaches, 0.0);

    for n in 0..=PATH_STEPS {
        let on = n as f32 / PATH_STEPS as f32;
        let here = path_at(reaches, on);
        let (_, across) = path_heads(reaches, on);

        walked += here.distance(last);
        last = here;

        for side in [-1.0f32, 1.0].iter().copied() {
            let half = path_edge(reaches, on, side);
            let at = here + across * (half * side);

            // **u in tiles and v edge to edge.** Along the walk a tile has
            // to be a fixed size on the ground or the grit stretches where
            // the path bends. Across it, nought and one are the two edges
            // whatever the edge is doing there, which is what lets the tile
            // know where its own edges are: `grit` wears itself thin at
            // nought and one and the worn part lands on the edge of the
            // path rather than near it. The width wobbles by a sixth, so
            // the grit is stretched across by that much and no eye finds it
            // on a stone.
            vertices.push(Vertex::new(
                [at.x, laid + crate::brook::rides(reaches, at), at.z],
                up,
                [walked / PATH_TILE, 0.5 + side * 0.5],
            ));
        }

        // **And nothing laid over the channel itself.** The bridge is what
        // crosses it, and a step of gravel drawn under the planks is a
        // ford nobody asked for. Asked of the middle of each step rather
        // than of its corners: the ribbon is 1.2 wide and the channel is
        // five, so a corner in and a corner out is a step that is mostly
        // over water either way.
        let wet = crate::brook::inside(reaches, here, 0.0)
            || crate::brook::inside(
                reaches,
                path_at(reaches, (on + 1.0 / PATH_STEPS as f32).min(1.0)),
                0.0,
            );

        if n < PATH_STEPS && !wet {
            // wound so the face looks up: the two on this step, then the far
            // side of the next, which is `across` crossed into `along` and
            // not the other way about
            let (near, far) = ((n * 2) as u32, (n * 2 + 2) as u32);

            indices.extend_from_slice(&[near, near + 1, far + 1, near, far + 1, far]);
        }
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// Whether this is on the way there, for the field to keep its trees off it.
///
/// **The nearest point on the run and not a box round it.** A box round a
/// diagonal fifty metres long is a box with most of a field in it, and the
/// trees it took out would be a rectangle of bare ground with a path
/// somewhere inside it.
pub fn along_the_path(reaches: f32, at: Vec3) -> bool {
    let (from, to) = path_runs(reaches);
    let way = to - from;
    let how_far = way.length_squared();

    if how_far < 1e-6 {
        return false;
    }

    let part = ((at - from).dot(way) / how_far).clamp(0.0, 1.0);

    // **Measured to the line that is walked and not to the line between its
    // ends.** The bow stands three and a half metres off the straight one,
    // which is most of `PATH_CLEAR`: measured to the straight, the keep-out
    // would hang off the far edge of the path altogether and leave room for
    // a tree on it. The foot of the perpendicular on the straight line is
    // near enough the right place to look on a curve this gentle, and the
    // two steps either side of it cover where it is not.
    [-0.06f32, -0.03, 0.0, 0.03, 0.06]
        .iter()
        .map(|off| path_at(reaches, (part + off).clamp(0.0, 1.0)))
        .any(|near| vec3(at.x - near.x, 0.0, at.z - near.z).length() < PATH_CLEAR)
}

/// How wide a wheel rut is worn.
///
/// **A track and not two painted lines.** The street was one flat slab of
/// earth, which is a surface and not a place anybody has driven over. What
/// says a cart goes up and down here is a pair of ruts at a wagon's own
/// wheel spacing, and what stops them reading as road markings is that they
/// wander, the way a wheel follows the last wheel without following it
/// exactly.
///
/// They were 58 slabs a side until spec 0096 painted them into the track's
/// own face instead. `RUT_PIECES` went with them, and so did the comment
/// about keeping each piece barely proud of the track: nothing stands proud
/// of anything now.
pub const RUT_WIDE: f32 = 0.34;

/// One channel of a colour as this engine's textures hold it.
///
/// **sRGB and not the number.** `texture::FORMAT` is `Rgba8UnormSrgb`, so
/// the sampler decodes every texel on the way in, where an instance's own
/// colour is handed to the shader as it stands. Written straight, the
/// track's earth of 0.235 came back as 0.045 and the street was nearly
/// black: the same colour, read twice.
fn encoded(channel: f32) -> u8 {
    let channel = channel.clamp(0.0, 1.0);
    let srgb = if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    };

    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

/// How far the rut on this side has wandered at this point along the street.
///
/// **One account of the curve**, because the track's own face is painted
/// from it and the pieces used to be laid from it, and two would have come
/// apart the first time either moved. Spec 0096.
pub fn rut_wander(along: f32, side: f32) -> f32 {
    let seed = along * 0.37 + side * 11.0;

    (seed * 1.3).sin() * 0.22 + (seed * 0.47).sin() * 0.16
}

/// Where the middle of the rut on this side runs, across the street.
pub fn rut_runs(side: f32, along: f32) -> f32 {
    (WAGON_WIDE * 0.5 + WHEEL_THICK) * side + rut_wander(along, side)
}

/// How wide and tall the track's own face is drawn, in texels.
///
/// The track is 72 metres by 10, so this is a texel every 35 millimetres
/// along it and every 39 across, which puts nine of them across a rut. A
/// power of two each way because the mips halve to a pixel and a run of
/// odd sizes rounds differently every level.
pub const FACE_WIDE: u32 = 8192;

/// **Seven hundred and sixty eight across, and four thousand along.** The
/// face is one texture over a street 58 by 10. At 256 across, a texel was
/// 3.9 centimetres and spec 0123's joint was 3.5: the joints fell under a
/// texel, aliased away, and the street read as a chequer of bare stones. 512
/// bought a joint two and a half texels wide. Spec 0124 wants the stones of
/// Jake's second photograph, which are a hand across and rounded, so the
/// setts came down to 0.20 and the face went up again: a texel is now 1.4
/// centimetres along and 1.3 across, which is fifteen to a stone, enough to
/// carry a dome and a joint. Twelve megabytes, built once.
pub const FACE_TALL: u32 = 1536;

/// How much coarser the street is cut where it is cut on one thread.
///
/// **Because a browser has one thread and a page nobody waits for is a
/// dead page.** Spec 0291. The two faces are twelve megabytes of texels
/// each and the bake is twenty seconds of them on one hand, against two
/// and a half on eight: the arcade's own page was about a minute of black
/// screen before the hall arrived, and this was most of it.
///
/// **Keyed on the target and not on how many hands there are.** A machine
/// with one core would want this too, by the same arithmetic, and keying
/// it there would make the street a different picture depending on which
/// machine blessed the gate's pictures. The reason is a page somebody is
/// waiting in front of, which is a thing only a browser has.
pub const COARSER_IN_A_BROWSER: u32 = 4;

/// What the street's face is actually cut at here.
///
/// A quarter each way is a sixteenth of the texels, so twenty seconds
/// comes down to a little over one.
pub fn coarser() -> u32 {
    #[cfg(target_arch = "wasm32")]
    return COARSER_IN_A_BROWSER;

    // **Read once and kept.** This is asked inside the bake's own inner
    // loop, twelve million times a face, and `std::env::var` walks the
    // environment every time it is called.
    //
    // `XANADU_COARSER=browser` cuts the street here exactly as a browser
    // cuts it, which is the only way to look at what a reader gets
    // without opening the page. Any other number is a number.
    #[cfg(not(target_arch = "wasm32"))]
    {
        static ASKED: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

        *ASKED.get_or_init(|| match std::env::var("XANADU_COARSER").ok().as_deref() {
            Some("browser") => COARSER_IN_A_BROWSER,
            Some(said) => said.parse().unwrap_or(1).max(1),
            None => 1,
        })
    }
}

pub fn face_wide() -> u32 {
    FACE_WIDE / coarser()
}

pub fn face_tall() -> u32 {
    FACE_TALL / coarser()
}

/// How big one sett is and how wide the joint between two of them.
pub const SETT: f32 = 0.20;
pub const JOINT: f32 = 0.020;

/// How far apart the fans' middles are set, how far one wanders off its own
/// place on that grid, and how much one fan's stones differ in size from
/// the next's.
///
/// Jake, 2026-12-13, having asked for courses and got them: *texture
/// lighting and depth work, cobblestone usually has a circular pattern to
/// it.* So the arcs come back and the stones stay as the courses left them.
/// His three photographs were about what a stone is, not about how they are
/// laid, and reading them as a layout was my mistake.
///
/// **A metre and not five.** Laid at half the street's width every middle
/// sits on the centre line and the street is a row of targets, which is
/// what he called algorithmic the first time.
pub const ARC: f32 = 1.3;
pub const FAN_WANDER: f32 = 0.40;
pub const FAN_SIZE: f32 = 0.2;

/// How far a fan's stones run from its middle, in cells, and how much that
/// wanders.
///
/// **Well over one.** Every spot has to be inside some fan behind it or it
/// falls through to the nearest, and the furthest a spot can be from the
/// nearest middle behind it is about a cell and two thirds once the stagger
/// and the wander are both against it. The overlap is also the pattern.
pub const REACH: f32 = 1.45;
pub const REACH_WANDER: f32 = 0.45;

/// How far a joint wanders off where the arithmetic would put it, in setts.
pub const GNARL: f32 = 0.26;
/// How far you walk for the wander to come round again, in setts.
pub const GNARL_WIDE: f32 = 2.1;

/// How many cells about a spot are looked at for the fan it belongs to.
const NEAR: usize = 42;

/// Which fan a spot belongs to, and what that fan is.
#[derive(Clone, Copy, Debug)]
pub struct Fan {
    pub cell: (f32, f32),
    pub at: (f32, f32),
    pub sett: f32,
    pub spin: f32,
    pub far: f32,
    pub to_seam: f32,
    /// Which way this fan's rings close. See `sett_at`.
    pub turn: f32,
}

/// One fan, as the grid lays it.
#[derive(Clone, Copy)]
struct Laid {
    at: (f32, f32),
    sett: f32,
    spin: f32,
    reach: f32,
    turn: f32,
}

fn fan(cell: (f32, f32)) -> Laid {
    let wobble = |k: f32| ((cell.0 * 12.9898 + cell.1 * 78.233 + k) * 43758.547).sin();

    // **And every other row set half a fan along.** A square grid lying
    // square with the street puts every seam between two fans in a row over
    // the seam in the row behind, and no amount of wander breaks that. A
    // paver does not start each row where the last one started.
    let stagger = (cell.1 * 0.5).fract().abs();

    Laid {
        at: (
            (cell.0 + 0.5 + stagger + FAN_WANDER * wobble(0.0)) * ARC,
            (cell.1 + 0.5 + FAN_WANDER * wobble(1.0)) * ARC,
        ),
        sett: SETT * (1.0 + FAN_SIZE * wobble(2.0)),
        spin: 0.5 + 0.5 * wobble(3.0),
        reach: ARC * (REACH + REACH_WANDER * wobble(6.0)),
        turn: std::f32::consts::PI * wobble(7.0),
    }
}

pub fn fan_at(along: f32, across: f32) -> Fan {
    let cell = ((along / ARC).floor(), (across / ARC).floor());
    let mut cells = [(0.0f32, 0.0f32); NEAR];
    let mut laid = [fan((0.0, 0.0)); NEAR];
    let mut fars = [f32::MAX; NEAR];
    let mut over = [false; NEAR];
    let mut n = 0;

    // **Three cells each way along the street**, which is two more than
    // the choice needs and is set by the seam instead. A fan's arc is
    // `REACH` cells across, so a fan whose arc passes within a stone of
    // this spot can have its middle two and a half cells away, and a fan
    // that is outside the walk contributes no seam at all. Dropping in and
    // out of the walk, such a fan took `to_seam` from 0.012 to 0.270
    // between one texel and the next, which is a centimetre and a half of
    // cliff in the middle of a stone: the street's own test read it as a
    // stone leaning 85 out of 128.
    //
    // Past three the terms are all over a stone wide, and `near` is the
    // smaller of the seam and the stone's own two joints, so they can
    // never be the one that counts.
    for dx in -3..=3 {
        for dz in -3..=2 {
            let at = (cell.0 + dx as f32, cell.1 + dz as f32);
            let one = fan(at);

            cells[n] = at;
            laid[n] = one;

            // **Only the fans behind the spot.** Given every middle round
            // it, a spot takes the nearest, and the nearest owns the whole
            // ring of ground about itself: a bullseye. A fan in a street is
            // laid open one way, so the row ahead nests into the scallops
            // this row leaves and what you walk on is scales.
            //
            // **Barred and not charged.** A price per metre ahead was
            // tried, on the argument that a price starting at nought is
            // continuous where a bar is a cliff. It is continuous and it
            // does not lay a fan: anything less than a bar leaves the ring
            // closed and the street goes back to targets.
            let far = (along - one.at.0).hypot(across - one.at.1);

            fars[n] = far;
            over[n] = far <= one.reach;

            n += 1;
        }
    }

    // **The fan laid last that still reaches here, and not simply the
    // nearest.** Taking the nearest puts the boundary between two fans
    // halfway between their middles, and middles a row apart put that
    // halfway line straight down the street: looking along it you saw five
    // or six of them, one every `ARC`, running to the end. Jake named it as
    // clear linear patterns.
    //
    // A paver lays a row over the row behind and what cuts the row behind
    // off is the new row's own outer arc, so a spot belongs to the last row
    // that still covers it. Every boundary across the street is then
    // somebody's arc, which is the scallop. The boundaries along it are
    // still halfway lines between two fans of one row, which is what a
    // paver gets as well: those run across the street rather than down it,
    // which is where a real fan street has its straight joints.
    //
    // **And nothing bends them.** A wave carried in the distance that
    // decides whose ground this is bends the boundary, which was the first
    // answer to the straight lines. It also squashes the gradient of that
    // distance along the boundary, so the half-gap reckoned from it reads
    // far smaller than it is, and the street wore a metre-wide band of
    // nothing but joint wherever two fans ran close to tied. Measured
    // across the street at one place: `to_seam` sat between 0.000 and
    // 0.035 for 1.2 metres, where a stone is 0.2.
    // **How deep inside a fan the spot is**, negative within the arc and
    // positive outside it, which is the one number the choice, the seam
    // and the fallback are all reckoned in.
    //
    // **And not the plain distance.** Two fans of a row that are ranked by
    // distance part their ground on the line halfway between them, which
    // is dead straight for as far as the two of them reach: Jake has
    // called those out three times. Ranked by depth, the line is where
    // `far` differs by what `reach` differs by, which is a hyperbola about
    // the two of them, and the fans vary enough in reach that it is a
    // visibly bent one.
    let deep = |i: usize| fars[i] - laid[i].reach;
    let mut best = usize::MAX;

    for i in 0..NEAR {
        if !over[i] {
            continue;
        }
        if best == usize::MAX
            || cells[i].1 > cells[best].1
            || (cells[i].1 == cells[best].1 && deep(i) < deep(best))
        {
            best = i;
        }
    }

    // **And a spot no fan reaches takes the one it is least far outside
    // of, which is not the nearest.** It has to take something: without a
    // fallback such a spot comes out as joint rather than as stone, and
    // the first build of this drew one as a black wedge a metre across.
    //
    // Ranked by the plain distance, the choice jumps the instant the last
    // fan stops covering the spot, because a covering fan is picked by its
    // row and an uncovered one by its distance, and those pick different
    // fans. Ranked by how far outside the arc the spot is, the fan that
    // was covering it is still the answer at nought, so the two agree
    // where they meet. Widening the wander without this read as a stone
    // leaning 96 out of 128 in its own middle.
    if best == usize::MAX {
        best = (0..NEAR).fold(0, |a, b| match deep(b) < deep(a) {
            true => b,
            false => a,
        });
    }

    // How far the spot stands from the nearest edge of the patch of fan it
    // is on: its own fan's outer arc, the arc of a fan laid after it, or
    // the line halfway to a fan of its own row that covers it as well.
    let mut seam = laid[best].reach - fars[best];

    for i in 0..NEAR {
        if i == best || fars[i] == f32::MAX {
            continue;
        }

        let edge = if cells[i].1 > cells[best].1 {
            deep(i)
        } else if cells[i].1 == cells[best].1 {
            // half the depth between us, which is the half-gap to the
            // hyperbola the two of us part our ground on
            (deep(i) - deep(best)) * 0.5
        } else {
            continue;
        };

        seam = seam.min(edge.abs());
    }

    Fan {
        cell: cells[best],
        at: laid[best].at,
        sett: laid[best].sett,
        spin: laid[best].spin,
        far: fars[best],
        to_seam: seam.max(0.0),
        turn: laid[best].turn,
    }
}

/// A spot on the street, as the stone it is on sees it.
#[derive(Clone, Copy, Debug)]
pub struct Sett {
    /// The fan's cell folded to one number, which ring of it, and which
    /// stone round that ring. All a tone ever wants.
    pub id: (f32, f32, f32),
    /// How far the spot is from the nearest edge of its stone, in metres.
    pub near: f32,
    /// And where it stands on the stone's own top: out along the radius and
    /// round the arc, in metres from the middle of the stone.
    pub on: (f32, f32),
}

pub fn sett_at(along: f32, across: f32, middle: f32) -> Sett {
    let one = fan_at(along, across - middle);
    let (far, sett, to_seam) = (one.far, one.sett, one.to_seam);
    // **And no two of them the same shape.** A ring cut into a whole number
    // of equal steps is a ring of identical stones, and a street of those
    // is a street somebody printed. What makes them irregular is not a
    // wobble on each stone, which would put a joint in two places at once
    // and leave a step where the two sides disagreed, but a bend in the
    // ground the whole pattern is reckoned on: both sides of a joint read
    // the same bent coordinate, so the joint stays one line and the stones
    // either side of it come out their own shapes.
    //
    // The wander comes round over about two stones. Tighter than that and a
    // stone's own edges crinkle rather than the stone being a different
    // shape; the amplitude is held under half the span for the same reason,
    // since a bend steeper than one to one folds the ground over and turns
    // a joint inside out.
    let bend = |x: f32, y: f32| (grain(x, y) - 0.5) * (GNARL * sett * 2.0);
    let span = 1.0 / (sett * GNARL_WIDE);
    let far = (far + bend(along * span, across * span)).max(0.0);
    // the cell's two numbers folded into the one the colour wants as a
    // seed, which is all the caller ever does with it
    let mine = one.cell.0 * 37.0 + one.cell.1;

    // **The keystone.** Every radial joint in a fan meets at its middle, so
    // reckoned the same way as the rest the middle is a point with three
    // joints running out of it and `atan2` swinging a whole turn across one
    // texel. In the colour that is a fleck and in `bumps` it was a
    // starburst leaning fifty three out of a hundred and twenty eight, in
    // the middle of what should be the flattest stone on the street. A fan
    // is laid from one stone and not from a point, which is what this is.
    let keystone = sett * 0.5;

    if far < keystone {
        return Sett {
            id: (mine, -1.0, 0.0),
            near: (keystone - far).min(to_seam),
            on: (0.0, 0.0),
        };
    }

    // the rings are reckoned from the keystone's edge, so every one of them
    // is a whole sett deep
    let ring = ((far - keystone) / sett).floor();
    let inner = keystone + ring * sett;

    // **How many stones go round this ring, as a whole number.** A stone's
    // width in arc length rather than in angle, so the outer rings hold
    // more of them, which is what a fan is. Reckoned off the spot's own
    // radius instead, as `sett / far`, a stone's width in angle changes as
    // you cross it, so the joints are spirals and not radii and which stone
    // you are standing on changes every second texel as you walk out: the
    // street's own test caught it as a stone's middle leaning 52 out of 128.
    let count = (std::f32::consts::TAU * (inner + sett * 0.5) / sett)
        .round()
        .max(3.0);
    let step = std::f32::consts::TAU / count;
    // **And every ring turned half a stone off the one inside it.** The
    // joints of a ring fall at whole multiples of its own step, so without
    // this there is a joint at nought radians in every ring of every fan,
    // and the fan wears a spoke from its keystone out to its last ring.
    // Drawn, the street was a field of spider webs.
    //
    // **The fan's share is a fraction of a stone and not its cell's
    // number.** Folded in as the seed, the turn came to a couple of hundred
    // radians, and `step` shrinks as the radius grows, so the whole thing
    // spun three radians from one texel to the next.
    let phase = step * (0.5 * ring + one.spin);
    // **And the ray it wraps on turned with the fan.** `atan2` answers
    // between minus pi and pi, so the ray it wraps on points the same way
    // for every fan on the street: down it. Every fan then drew a straight
    // joint from its own middle to the back of the street, all of them
    // parallel, which is what Jake read as vertical patterns in the stones.
    // Turned by the fan's own share of a half turn, each one closes
    // somewhere else.
    let raw = (across - middle - one.at.1).atan2(along - one.at.0) - one.turn;
    let raw = raw
        - std::f32::consts::TAU * ((raw + std::f32::consts::PI) / std::f32::consts::TAU).floor();
    // and the same bend round the arc, in arc length so that it is the same
    // wander out at the last ring as it is at the keystone
    let round = raw - phase + bend(across * span + 31.7, along * span - 17.3) / far.max(sett);
    let nth = (round / step).floor();
    // **And the ring closes on itself.** `count` is a whole number and
    // `step` is a whole turn divided by it, so the stone that straddles the
    // ray `atan2` wraps on is one stone whichever side you reckon it from:
    // its two halves agree on where its joints are and how high it stands.
    // What they did not agree on was its name, which is what the colour,
    // the tilt and the growth are all drawn from, so the stone came out in
    // two colours with a straight joint between them, and that joint ran
    // from the fan's middle to its last ring. Jake, three times, on the
    // straight seams. Cutting it as a joint was the first answer and it is
    // the seam; naming it once is the fix.
    let named = nth.rem_euclid(count);

    let to_ring = (far - inner).min(inner + sett - far);

    // **And the ray the angle wraps on is a joint as well.** `atan2` answers
    // between minus pi and pi, so the one stone in every ring that straddles
    // the far side of a fan's middle is cut in two by the arithmetic rather
    // than by a joint, and its two halves sit at whatever height each of
    // them reckons.
    let to_side = (round - nth * step).min((nth + 1.0) * step - round) * far;

    Sett {
        id: (mine, ring, named),
        // **And the two joints count for the same.** The radial one was
        // worth three quarters of the one round the arc, on the argument
        // that a street is looked down and a joint running away along the
        // view is not seen. That is exactly what made the rings read as
        // grooves.
        near: to_ring.min(to_side).min(to_seam),
        // measured from the stone's own middle, which is half a sett out
        // from its inner edge and half a step round from its first joint
        on: (far - inner - sett * 0.5, (round - (nth + 0.5) * step) * far),
    }
}

/// How tight the highlight is on a floor or a paved ground.
///
/// Jake, 2026-12-13: *add detail, texture, mip maps, reflective lighting on
/// surfaces where it makes sense like floors and ground.*
///
/// **Tighter than `aim::MATTE` and far short of `aim::WET`.** Matte is 64,
/// which is a lobe so broad that a horizontal surface under a high sun
/// shows nothing of it anywhere a standing body can be: the street had a
/// normal map on it and no light ever found it. Wet is 420, which is a
/// puddle. What a swept stone street and a scrubbed board floor do is
/// return a sheen you catch at a glancing angle, which is a lobe about
/// three times as tight as matte.
pub const SHEEN: f32 = 190.0;

/// How tight the catch on a stone is, and how much of the sun it throws
/// back. Spec 0124.
///
/// **The strength is what holds the stipple down, not the tightness.** A
/// joint wall drops 19 millimetres over 20, so it sweeps forty degrees
/// across two or three texels and some texel on it always meets the sun
/// square: the catch is thinner than a pixel and lands on scattered ones,
/// which Jake found as stippling along the joints in a clip. Widening the
/// lobe makes it worse rather than better, measured at that spot: 608
/// blown pixels at a pinpoint against 1532 at a lobe five times wider,
/// because a wider lobe lights more of the wall. Turning the strength down
/// is what dims them, and it is in proportion, 389 at six tenths and 197
/// at a third.
/// How deep the street's own height field runs, in metres, which is what
/// the eye walks into when it looks at the stones at a slant. Spec 0124, on
/// the engine's 0144.
///
/// **One number for the bake and for the draw.** The bake has to squeeze the
/// field into a byte and the draw has to say what that byte is worth in the
/// world, and those are the same question asked twice. Measured, the field
/// runs from nought at the bottom of a joint to 0.0485 at the crown of a
/// stone bedded proud, so this is that with a little room over it.
///
/// **Off the thickness and not written down**, because the thickness is a
/// dial Jake turns while the street is in front of him and a depth that did
/// not follow it would read the stones at whatever the last value was.
pub fn deep_for(thick: f32) -> f32 {
    thick * (1.0 + THICK_WANDER) + DOMED + TILTED + ROUGH + MOSSY + CRUSTY
}

pub const CATCH: f32 = 900.0;
pub const GLINT: f32 = 0.35;

/// How wide the kerb either side of the street is and how far it stands over
/// the paving.
///
/// **What gives the stone a thickness you can see.** A groove shows a sett
/// has a top; a kerb shows the whole street is a course of stone laid on the
/// ground rather than a pattern printed on it.
pub const KERB_WIDE: f32 = 0.3;
pub const KERB_UP: f32 = 0.11;

pub fn kerbs(reaches: f32) -> Vec<Aabb> {
    let ground = track(reaches);
    let standing: Vec<Aabb> = built(reaches).iter().map(|one| one.walls()).collect();

    [-1.0f32, 1.0]
        .iter()
        .map(|side| {
            let at = ground.center().z + side * (ground.size().z * 0.5 + KERB_WIDE * 0.5);

            Aabb::new(
                vec3(ground.min.x, ground.max.y - KERB_UP, at - KERB_WIDE * 0.5),
                vec3(ground.max.x, ground.max.y + KERB_UP, at + KERB_WIDE * 0.5),
            )
        })
        .flat_map(|kerb| clear_of_the_buildings(kerb, &standing))
        .collect()
}

/// One kerb, as the lengths of it that no building stands on.
///
/// **A kerb stops at a wall.** It ran the whole length of the track at both
/// edges, and the barn stands with its end over one of them, so a course of
/// `VILLAGE_STONE` ran across the barn's floor and up to its far wall.
/// Nobody could get in to see it until spec 0277.
fn clear_of_the_buildings(kerb: Aabb, standing: &[Aabb]) -> Vec<Aabb> {
    let mut runs = vec![(kerb.min.x, kerb.max.x)];

    for one in standing {
        if one.min.z > kerb.max.z || one.max.z < kerb.min.z {
            continue;
        }

        runs = runs
            .into_iter()
            .flat_map(|(from, to)| {
                let mut out = Vec::new();

                if from < one.min.x {
                    out.push((from, to.min(one.min.x)));
                }

                if to > one.max.x {
                    out.push((from.max(one.max.x), to));
                }

                out
            })
            .filter(|(from, to)| to - from > KERB_WIDE)
            .collect();
    }

    runs.into_iter()
        .map(|(from, to)| {
            Aabb::new(
                vec3(from, kerb.min.y, kerb.min.z),
                vec3(to, kerb.max.y, kerb.max.z),
            )
        })
        .collect()
}

/// A number between nought and one from two, which is what gives one sett a
/// different grey from the one beside it.
///
/// Its own here rather than reached for out of `plasma`: that one is a dice
/// for an arm of a plasma globe and this one is a dice for a paving stone,
/// and a module borrowing another module's randomness is a coupling that
/// says the two have something to do with each other.
fn speckle(a: f32, b: f32) -> f32 {
    let x = (a * 12.9898 + b * 78.233).sin() * 43758.547;

    x - x.floor()
}

/// How far into one of the polished lines the wheels run in a spot is,
/// nought to one, soft over the last fifth of the width so the edge is worn
/// rather than cut.
///
/// **Its own function because three things want it.** The colour lerps to
/// the rut, and both the moss and the lichen are kept off it: an iron tyre
/// passing twice a day is what decides where nothing grows.
/// How far a spot stands from the nearer of the two lines the wheels run
/// on.
pub fn off_the_ruts(along: f32, across: f32, middle: f32) -> f32 {
    [-1.0f32, 1.0]
        .iter()
        .map(|side| (across - (middle + rut_runs(*side, along))).abs())
        .fold(f32::MAX, f32::min)
}

pub fn worn_at(along: f32, across: f32, middle: f32) -> f32 {
    let off = off_the_ruts(along, across, middle);
    let wear = RUT_WIDE * 0.1;

    ((RUT_WIDE * 0.5 + wear - off) / (wear * 2.0)).clamp(0.0, 1.0)
}

/// How much is growing on the street at a spot: moss, then lichen, each
/// nought to one.
///
/// Jake, 2026-12-13: *add some lichen and moss, as realistically as you
/// can.* Realistic here is mostly about where they are not. Both want
/// ground nobody disturbs, so both are barred from the wheel lines
/// outright, and both are thinnest down the middle of the street where
/// feet go.
///
/// **Moss is a joint plant.** It roots in the grit between two stones and
/// creeps a few millimetres onto the stone either side; it does not grow
/// on an open face, because there is nothing there to hold water. So it is
/// the joint's own nearness, run out to a little over twice the joint's
/// width, times a slow patchy field of where the street stays damp.
///
/// **Lichen is a face plant, and one colony to a stone.** A crustose
/// thallus is a single organism spreading from where its spore landed, so
/// it is round-ish with a lobed rim, it does not cross a joint, and a
/// stone either has one or it does not. Scattering a lichen field across
/// the street instead gives a green wash that runs over joints as if the
/// street were one rock, which is the tell.
///
/// **One account of both**, because the colour paints them and the bump
/// pads the joint out where the moss is, and moss in two places is moss
/// that comes apart the first time either moves.
pub fn growth(along: f32, across: f32, middle: f32, stone: &Sett) -> (f32, f32) {
    let (fan, ring, nth) = stone.id;
    // **Nothing grows for a stride either side of a rut, not just in
    // it.** The wheel's own width is where `worn_at` stops, and moss
    // taken right up to that line grows against the rut's edge and reads
    // darker than the rut does, so the ruts come out as the pale thing on
    // a dark street. What keeps that band clear is the horse and the feet
    // that follow the same line the wheels do.
    let off = off_the_ruts(along, across, middle);
    let quiet = ((off - RUT_WIDE * 1.1) / (RUT_WIDE * 1.6)).clamp(0.0, 1.0);
    // damp in slow patches, and damper at the edges, where the water
    // stands against the kerb and the traffic does not go
    let edge = ((across - middle).abs() / (STREET_WIDE * 0.5)).clamp(0.0, 1.0);
    // **Two sizes of patch and a high bar.** A damp field that is mostly
    // the distance to the kerb makes a green stripe down both sides of the
    // street, every joint in it filled alike, which is a lawn with stones
    // in it. What a street actually has is runs of three or four joints
    // together and then nothing for a yard: a wide field for where the
    // water lies and a narrower one inside it for where it holds, and a
    // bar high enough that most of the street is under it.
    let damp = (grain(along * 0.5, across * 0.5) * 0.72
        + grain(along * 1.7, across * 1.7) * 0.4
        + edge * edge * 0.40
        - 0.44)
        .clamp(0.0, 1.0)
        * quiet;

    // and it sits in the bottom of the joint rather than reaching up the
    // stone, so what you see is the slot filled in and not a line drawn
    // round every stone
    let bed = (1.0 - (stone.near / (JOINT * 2.2)).clamp(0.0, 1.0)).powi(2);
    // **And a little of it out on the stone.** Moss kept to the slot draws
    // a green net and leaves every face bare, where a street that nobody
    // scrubs carries it in the pits of the stones as well.
    let moss = (damp * 3.2).min(1.0)
        * (0.42 + 0.58 * bed)
        * (0.3 + 0.7 * grain(along * 22.0, across * 22.0));

    // whether this stone carries a colony at all, and where on it the
    // spore landed
    let has = speckle(fan * 2.3 + nth, ring * 6.1);
    let from = (
        stone.on.0 - (speckle(fan + ring * 1.3, nth * 2.2) - 0.5) * SETT * 0.4,
        stone.on.1 - (speckle(nth + fan * 1.7, ring * 3.4) - 0.5) * SETT * 0.4,
    );
    let out = from.0.hypot(from.1);
    let turn = from.1.atan2(from.0);
    let rim = SETT
        * LICHEN
        * (has - 0.46).max(0.0)
        * (1.0 + 0.34 * (turn * 3.0 + has * 21.0).sin() + 0.22 * (turn * 5.0 - has * 13.0).sin());
    // soft at the rim, gone at the joint, and thinner where the street is
    // walked than where it is not
    let crust = ((rim - out) / (SETT * 0.06)).clamp(0.0, 1.0)
        * (stone.near / JOINT).clamp(0.0, 1.0)
        * quiet
        * (0.35 + 0.65 * damp);

    (moss * (1.0 - crust), crust)
}

/// How far a lichen colony spreads across the stone it is on, as a share of
/// a sett, before the thinning above cuts it back.
pub const LICHEN: f32 = 1.9;

/// How far the moss pads the joint out and how thick a lichen crust lies,
/// in metres.
pub const MOSSY: f32 = 0.005;
pub const CRUSTY: f32 = 0.0009;

/// The street's face: setts, with the two polished lines the wheels run in.
/// Spec 0096, paved by spec 0123.
///
/// **Painted and not built.** The ruts were 116 slabs standing two
/// millimetres proud of the track, 58 a side, which is a texture's job done
/// with geometry: each one cast its own shadow, so the lines swung across
/// the street as the sun went round and aliased into a crawl at distance.
/// Jake, who found it: textured surfaces should have small shadows, mipmaps
/// are a thing for a reason. The engine's `build_mips` says the same in its
/// own words, that without it a textured floor seen at an angle shimmers.
/// Setts are the same argument at a smaller size: a street of little boxes
/// would be nine thousand of them.
///
/// **And the ruts stayed when the earth went.** A paved street does not rut,
/// but it polishes: the stone where the wheels run is darker and smoother
/// than the stone either side, which is the same two lines down the same
/// curve and keeps the picture's own account of itself true.
pub fn face(reaches: f32) -> blitzkit::texture::TextureData {
    let ground = track(reaches);
    let (from, size) = (ground.min, ground.size());
    let sett = crate::aim::VILLAGE_SETT;
    // **Darker than the palette's own joint.** Jake's references are
    // streets whose joints read as shadow: the stone stops and the light
    // stops with it. At the palette's value the joint comes out within a
    // shade or two of the paler stones and the street reads as tiling
    // rather than as setts with gaps between them. `aim` is signed, so the
    // number stays there and the shade is taken here.
    let joint = crate::aim::VILLAGE_JOINT * glam::vec4(0.52, 0.52, 0.54, 1.0);
    let rut = crate::aim::VILLAGE_RUT;
    let mut pixels = vec![0u8; (face_wide() * face_tall() * 4) as usize];

    // a band of rows to each hand, for the reason `bumps` gives
    in_bands(&mut pixels, (face_wide() * 4) as usize, |y, row| {
        for (x, texel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            // the texel's own place on the track, in the world's own numbers,
            // so the curve below is the one the wheels wore
            let along = from.x + (x as f32 + 0.5) / face_wide() as f32 * size.x;
            let across = from.z + (y as f32 + 0.5) / face_tall() as f32 * size.z;

            // which stone this is, and how far from its own edge
            let stone = sett_at(along, across, ground.center().z);
            let (fan, ring, nth) = stone.id;
            let near = stone.near;
            // **Its own joint, wider or narrower than its neighbour's.** A
            // fan laid off one arithmetic is a perfect fan, and a perfect
            // fan reads as a moulding rather than as stones somebody set by
            // hand. A fifth of the joint either way is enough to break it.
            let wonky = speckle(ring * 2.7 + nth, fan * 5.9);
            let near = near - JOINT * 0.35 * wonky;
            // over the joint's whole width and not half of it: at half,
            // the dark band saturates a centimetre and a half from the edge
            // and the street washes out to one grey
            let laid = (near / JOINT).clamp(0.0, 1.0);
            let laid = laid * laid * (3.0 - 2.0 * laid);

            // **Its own grey, warm or cool.** Jake's second photograph is a
            // street of stones that are each a different stone: one pale,
            // one blue, one brown, none of them the same. One grey varied
            // in brightness alone reads as one stone cut up.
            let own = speckle(fan * 7.3 + ring, nth);
            let own = own * own * (3.0 - 2.0 * own);
            let warm = speckle(nth * 3.1 + ring, fan);
            // **A wide spread and not a narrow one.** Jake's references are
            // streets with a near black stone next to a near white one, and
            // half of what makes them read as stone somebody carted in is
            // that spread. A fifth either side of one grey is a street
            // printed on a single tone.
            let mine = sett
                * (0.58 + 0.86 * own)
                // **And mottled across its own face.** A stone that is
                // one grey from edge to edge is a tile however rough its
                // shape is, because the eye reads an even surface as a
                // made one. Rock is banded and flecked at a hand's width
                // as well as pitted at a fingernail's, so this is two
                // scales and not one.
                * (0.90 + 0.20 * grain(along * 11.0, across * 11.0))
                * (0.93 + 0.14 * grain(along * 22.0, across * 22.0))
                // **And a grain at the texel.** Jake: they seem polished,
                // and they want to look taken out of the earthen ground.
                // The face is 1.8 cm a texel along and 1.3 across, so a
                // stone's grit can only be drawn at about that size: the
                // roughness in the normals runs finer than that and the
                // bake smooths it away before the sun ever sees it. This is
                // the one scale the picture can hold, and it is in the
                // colour, where nothing has to be resolved twice.
                * (0.80 + 0.40 * grain(along * 96.0, across * 96.0))
                * vec3(0.94 + 0.12 * warm, 1.0, 1.07 - 0.14 * warm).extend(1.0);

            // **The dome stays, and it is the occlusion half of it.** It
            // was written when this engine had no normal maps and stood in
            // for the shape of a stone altogether. `bumps` carries the
            // shape now, so the obvious thing was to take this out, and
            // taking it out washed the street pale: it falls away in every
            // direction at once rather than toward the sun, which is what
            // occlusion looks like and what a slot between two stones
            // actually does to the light reaching the bottom of it. What
            // `bumps` adds is the part this one cannot have, which is a
            // stone lit on the side the sun is on.
            // and a stone darker at its edges than at its crown, which is
            // the occlusion of the slot it sits in. Wider than it was, for
            // the same reason the joint is darker.
            let dome = 0.40 + 0.7 * crowned(near);
            let stoned = joint.lerp(mine * dome, laid);

            // how far off the nearer polished line it is, soft over the last
            // fifth of its width so the edge is worn rather than cut
            let worn = worn_at(along, across, ground.center().z);

            // **The joints run through the polished line too.** Lerped to
            // the rut's own colour alone, the wheel lines came out as two
            // bands with no stones in them, which reads as a strip laid over
            // the paving rather than as the paving worn, and averaged
            // lighter than the street beside them because the street's
            // average has its joints in it.
            let wet = joint.lerp(rut * (0.92 + 0.16 * own) * dome, laid);
            let colour = stoned.lerp(wet, worn);

            // and what is growing on it. The lichen goes under the moss
            // because a joint full of moss is what the crust on the stone
            // beside it ends at.
            let (moss, crust) = growth(along, across, ground.center().z, &stone);
            // **Two lichens and not one.** A street with one lichen on it
            // is a street somebody painted: the pale grey-green crustose
            // kind and the ochre kind grow on the same stones, and the eye
            // reads the pair as living where it reads one as a stain.
            let lichen = match speckle(ring * 1.1, fan * 9.3) < 0.7 {
                true => crate::aim::VILLAGE_SHUTTER * glam::vec4(1.28, 1.36, 1.2, 1.0),
                false => crate::aim::VILLAGE_SACK * glam::vec4(1.18, 1.02, 0.6, 1.0),
            };
            let colour = colour.lerp(
                lichen * dome * (0.82 + 0.3 * speckle(nth * 4.3, fan + ring)),
                // **Not opaque.** A crustose lichen is thin and the stone
                // reads through it; painted solid, every colony is a
                // sticker and the street's own greys go with them.
                crust * 0.66,
            );
            let colour = colour.lerp(
                // **Dark, and nowhere near the leaf it comes from.** Moss
                // in a joint is in its own shade all day and never reads as
                // bright as a leaf in the sun. At the palette's own value
                // the joints came out as piping.
                crate::aim::LEAF
                    * glam::vec4(0.42, 0.54, 0.3, 1.0)
                    * (0.45 + 0.5 * grain(along * 22.0, across * 22.0)),
                moss,
            );
            texel.copy_from_slice(&[encoded(colour.x), encoded(colour.y), encoded(colour.z), 255]);
        }
    });

    blitzkit::texture::TextureData::from_pixels(face_wide(), face_tall(), pixels)
}

/// **How thick a stone stands out of the ground**, in metres, and how much
/// of that one stone has over the next. This is the dial for it: everything
/// else about a stone's height is measured off this one, so turning it is
/// the whole of saying how deep the street is cut. Spec 0124.
///
/// **A hand deep is not what a street is.** Spec 0124 reached for thirty five
/// millimetres of groove when it was cutting them as geometry, which is a
/// gutter rather than a joint; a sett is set in sand with a centimetre or so
/// of it showing.
///
/// **One wander and not two.** A stone's own thickness and how proud it sits
/// of its neighbours are the same fact said twice: a thicker stone standing
/// in the same sand stands higher. They were two numbers and they drifted
/// apart within a day of being written.
/// **The rungs the key walks.** Spec 0124. A dial you turn while looking at
/// the thing is worth more than a number you edit and rebuild for, and five
/// rungs an eye can tell apart is what a key is for. Thirteen millimetres is
/// a street that is nearly paint; fifty eight is one whose joints read as
/// channels.
///
/// **A sixth rung over the top of the first five.** Jake, having walked
/// them: *thicker looks better so far.* A ladder whose top rung is the
/// answer is a ladder that was too short to ask the question.
pub const THICKS: [f32; 6] = [0.013, 0.020, 0.026, 0.034, 0.045, 0.058];

/// **Which rung the street is laid at** when nothing has touched it. Jake,
/// having walked all six with the key: *i like it here.* The top rung is
/// where he stopped rather than where he ran out, which is a different thing
/// from the sixth rung's own reason for existing, and is why there is no
/// seventh.
pub const THICK_RUNG: usize = 5;

pub const THICK_WANDER: f32 = 0.38;

/// How far the stone domes over its own joint, in metres.
///
/// Smaller than the thickness on purpose: a cobble is rounded and a sett is
/// cut, and what reads as stone laid by hand is the slot between them rather
/// than the curve on top. Spec 0124.
pub const DOMED: f32 = 0.014;

/// How far a stone's far edge stands off its near one, and how rough its own
/// face is, both as heights. Spec 0124.
pub const TILTED: f32 = 0.006;
pub const ROUGH: f32 = 0.008;

/// How high the street stands at one spot, in metres over its own plane.
///
/// Off `sett_at`'s one number, so the shape the sun shades and the joint the
/// colour draws cannot come apart: this is the same stone falling away toward
/// the same edge.
/// How high a stone stands at a given distance in from its own edge, as a
/// fraction of its crown.
///
/// **A plateau and a shoulder, not a cushion.** The crown ran as the square
/// root of the distance in, which is a dome over the whole face: lit, every
/// stone is a pillow and the street is quilted. A cut sett is flat on top
/// with its arris worn back a centimetre or two, so the light is one tone
/// across the face and turns over in the last of it. Jake: the stones
/// aren't defined enough.
fn crowned(near: f32) -> f32 {
    let t = (near / (SETT * 0.22)).clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

fn proud_at(along: f32, across: f32, middle: f32, thick: f32) -> f32 {
    let stone = sett_at(along, across, middle);
    let near = stone.near;
    // the joint's wall, over the joint's own width, and smoothed because a
    // step of one texel is a seam rather than an edge once the mips average
    // it
    let up = (near / JOINT).clamp(0.0, 1.0);
    let wall = up * up * (3.0 - 2.0 * up);

    // **And each stone set at its own angle.** Jake, 2026-12-13, with the
    // fans working: *the stones themselves should have depth and lighting,
    // texture.* A sett is bedded in sand by hand and no two tops are
    // level, which is the whole of why a real street glitters unevenly and
    // a drawn one does not: every stone here returned the sun at the same
    // angle, so a hundred of them were one surface with lines on it.
    //
    // **Faded out by the joint's own wall.** Carried to the edge, two
    // stones at different angles meet at a step in the bottom of the joint
    // between them, which is a crack and not a joint. At the bottom every
    // stone is at nought and they agree.
    let (ra, ta) = (
        speckle(stone.id.0 * 5.7 + stone.id.1, stone.id.2) * 2.0 - 1.0,
        speckle(stone.id.2 * 2.9 + stone.id.1, stone.id.0) * 2.0 - 1.0,
    );
    let tilt = TILTED * (ra * stone.on.0 + ta * stone.on.1) / (SETT * 0.5);

    // **And the face of it is rock.** Jake: the stones need to look less
    // like tile, and more like rock. One octave at four centimetres is
    // under two degrees of lean and the stone still returns the sun as one
    // flat plane, which is the tile. Three octaves from half a stone down
    // to a fleck break the highlight instead of dulling it, which is the
    // difference: a rock is not a dull tile, it is a face that catches the
    // light in patches.
    let rough = ROUGH
        * ((grain(along * 14.0, across * 14.0) - 0.5)
            + 0.5 * (grain(along * 33.0, across * 33.0) - 0.5)
            + 0.22 * (grain(along * 76.0, across * 76.0) - 0.5)
            // **Down to the texel and no further.** The street is 72 metres
            // on one picture, so a texel is under a centimetre and the grit
            // on a stone cannot be drawn finer than that however fine real
            // grit is. This octave is two texels, which is the end of it.
            + 0.1 * (grain(along * 128.0, across * 128.0) - 0.5));

    // **And no two of them the same thickness.** Every top on this street
    // averaged out level, so the street was a plane with stones drawn on it
    // however much each one was tilted. A sett is cut from rock and set in
    // sand by hand, and a few millimetres either way is what you catch your
    // foot on.
    let thick = thick
        * (1.0 + THICK_WANDER * (speckle(stone.id.1 * 7.3 + stone.id.0, stone.id.2) * 2.0 - 1.0));

    // and what is growing in the joint and on the stone, which the colour
    // paints off this same call: moss pads the slot out and a crust of
    // lichen lies on the face
    let (moss, crust) = growth(along, across, middle, &stone);

    thick * wall + DOMED * crowned(near) + (tilt + rough) * wall + MOSSY * moss + CRUSTY * crust
}

/// A smooth hill field for the stones' own roughness: value noise, bilinear
/// between one cell of `speckle` and the next.
///
/// **Smooth and not a fleck a texel.** A texel of the street is a
/// centimetre and a half, so noise drawn at the texel is below what the
/// mips keep and comes back as a crawl at any distance. This runs over a
/// cell three centimetres across, which is the scale a stone is pitted at
/// and is two texels the mips can hold.
fn grain(x: f32, y: f32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ax, ay) = (x - fx, y - fy);
    let (sx, sy) = (ax * ax * (3.0 - 2.0 * ax), ay * ay * (3.0 - 2.0 * ay));
    let at = |dx: f32, dy: f32| speckle(fx + dx, fy + dy);

    (at(0.0, 0.0) * (1.0 - sx) + at(1.0, 0.0) * sx) * (1.0 - sy)
        + (at(0.0, 1.0) * (1.0 - sx) + at(1.0, 1.0) * sx) * sy
}

/// The street's shape, as a normal map in register with [`face`]. Spec 0125,
/// on the engine's spec 0110.
///
/// **This is the thing spec 0124 put out of scope.** That spec baked the
/// depth into the colour and said in as many words what it cost: a stone
/// that falls away toward its joint in the albedo does not move when the sun
/// does, so at eight in the morning and at noon the street was lit exactly
/// alike. The engine can be told now, so it is told, and [`face`]'s dome came
/// down to the part of it that was never about the sun.
///
/// **Raw bytes and not [`encoded`].** The bump binding reads the upload
/// through `texture::DATA`, which is the same bytes as numbers rather than as
/// a colour. Put the sRGB curve on a direction and it is not that direction:
/// a half encodes to 188, so a surface meant to lean a little leans a long
/// way and the whole street tilts one way. Every other texture in this
/// building goes through `encoded` and this one must not.
///
/// The field is built first and differenced after, rather than asking
/// `sett_at` five times a texel: it is 3.1 million texels and four of the
/// five answers would be thrown away.
/// Fill a field a row at a time, a band of rows to each hand the machine
/// has. `fill` is handed a row's own number and its slice.
///
/// **Rows and not texels.** A row is 4096 of them, so the hands are handed
/// work in pieces big enough that nothing is spent handing it out, and the
/// bands are whole rows so each one knows its own `y` without arithmetic.
fn in_bands<T: Send>(field: &mut [T], wide: usize, fill: impl Fn(usize, &mut [T]) + Sync) {
    let hands = crate::bands::hands();
    let per = (field.len() / wide).div_ceil(hands).max(1);
    let fill = &fill;

    // **Through `bands` and not a scope of its own.** Spec 0290. That
    // module's whole reason to exist is that `std::thread::scope` panics in
    // a browser, and this was the fifth copy of the shape written without
    // it: the arcade's web build was dead on the live site for four days
    // before anybody loaded the page.
    // `bands::only_this_module_spawns_anything` is what stops the sixth.
    crate::bands::done(
        field
            .chunks_mut(per * wide)
            .enumerate()
            .map(|(n, band)| {
                move || {
                    for (y, row) in band.chunks_exact_mut(wide).enumerate() {
                        fill(n * per + y, row);
                    }
                }
            })
            .collect(),
    );
}

pub fn bumps(reaches: f32, thick: f32) -> blitzkit::texture::TextureData {
    let ground = track(reaches);
    let (from, size) = (ground.min, ground.size());
    let middle = ground.center().z;
    let (wide, tall) = (face_wide() as usize, face_tall() as usize);

    let mut high = vec![0.0f32; wide * tall];
    // **A band of rows to a hand.** Every texel of this is `sett_at`, which
    // walks six rows of fans and forty two of their stones, and there are
    // three million of them. Done on one thread it is half the wait at a
    // launch, and it is the thing that decides how fine the street can be
    // drawn: a grain finer than a texel cannot be baked at all, and `./stand`
    // rebuilds before it runs, so the bake is in Jake's own loop.
    in_bands(&mut high, wide, |y, row| {
        let across = from.z + (y as f32 + 0.5) / face_tall() as f32 * size.z;

        for (x, at) in row.iter_mut().enumerate() {
            let along = from.x + (x as f32 + 0.5) / face_wide() as f32 * size.x;
            *at = proud_at(along, across, middle, thick);
        }
    });

    // how much world a texel is worth each way, which is what turns a
    // difference in height into a slope. The street is 72 along by 10
    // across, so they are not the same number.
    //
    // **The quad's own u and v, which `room::tiled_plane` lays along x and z
    // in that order.** The shader builds its frame off those, so red leans
    // the normal along the street and green across it. Swapped, the joints
    // would light as if the sun were somewhere else.
    let (per_u, per_v) = (size.x / face_wide() as f32, size.z / face_tall() as f32);
    // laid once on the one street, so its edge is the kerb and not another
    // copy of itself
    let mut pixels = blitzkit::texture::normals_of(wide, tall, &high, per_u, per_v, false);

    // **And the height itself in the alpha**, which is what the engine's
    // spec 0144 walks to find the texel a slanted ray actually meets.
    // `normals_of` leaves it at 255, which is a field flat on its top: the
    // march ends on its first read and the surface is the plain bumped one.
    //
    // One at the top, because the ray starts at one and walks down until the
    // field is above it.
    for (texel, at) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(high.iter()) {
        texel[3] = ((at / deep_for(thick)).clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    blitzkit::texture::TextureData::from_pixels(face_wide(), face_tall(), pixels)
}

/// How many texels across one tile of grit, how many chips are scattered
/// into it, how big the smallest and biggest of them are across their own
/// middle, and how far the biggest stands proud. Metres, all three of the
/// last.
///
/// **Five hundred and twelve for a tile of 1.1 metres**, which is a texel
/// every 2.1 millimetres: a chip two centimetres across is nine texels and
/// carries a shape, where at 256 it was four and carried a smudge. One
/// megabyte, built once.
///
/// Twelve hundred and fifty chips of this size cover about three fifths of
/// the tile once they overlap. Two thousand covered four fifths and the
/// path came out the palest thing in the frame, a ribbon of salt laid on a
/// field: what makes it read as a track is the earth between the stones,
/// and at four fifths there was none of it left to see. The chips are
/// scattered into the field rather than the field asked of every chip, so
/// the work is the area of the chips and not the area of the tile times
/// their number.
pub const GRIT_TEXELS: u32 = 512;
pub const CHIPS: usize = 1250;
pub const CHIP_SMALL: f32 = 0.008;
pub const CHIP_BIG: f32 = 0.034;
pub const CHIP_PROUD: f32 = 0.009;

/// One tile of grit: how high it stands at each texel, and the dice of
/// whichever chip is the one standing there.
///
/// **Both answers from one scattering**, so the chip the colour gives its
/// own grey to is the chip the sun shades. The street learned this the
/// expensive way and `proud_at` says so.
///
/// It wraps. A chip sown near an edge is written out of the other side as
/// well, because the tile is repeated down the path and a chip cut off at a
/// border is a border you can see from forty metres.
fn grit_field() -> (Vec<f32>, Vec<f32>) {
    let many = GRIT_TEXELS as usize;
    let per_metre = GRIT_TEXELS as f32 / PATH_TILE;
    let mut high = vec![0.0f32; many * many];
    let mut whose = vec![0.0f32; many * many];

    for chip in 0..CHIPS {
        // kept small, because `speckle` is a sine of its arguments and two
        // thousand of them unscaled is a sine of twenty-six thousand, where
        // a float has no decimals left to tell one chip from the next
        let seed = chip as f32 * 0.113;
        let dice = speckle(seed, 4.1);
        // squared, so there are many small chips and few big ones. Evenly
        // spread, every chip is nearly the biggest and the tile reads as
        // peas
        let wide = CHIP_SMALL + (CHIP_BIG - CHIP_SMALL) * dice * dice;
        let proud = CHIP_PROUD * (0.45 + 0.55 * wide / CHIP_BIG);
        let (at_x, at_y) = (speckle(seed, 2.3), speckle(seed, 8.7));
        let own = speckle(seed, 6.9);

        let middle = |share: f32| (share * GRIT_TEXELS as f32) as isize;
        let (mid_x, mid_y) = (middle(at_x), middle(at_y));
        let reach = (wide * per_metre).ceil() as isize;

        for down in -reach..=reach {
            for along in -reach..=reach {
                let far = ((along * along + down * down) as f32).sqrt() / (wide * per_metre);

                if far >= 1.0 {
                    continue;
                }

                // **Flatter than a dome.** A chip of road metal is a pebble
                // trodden into the earth and not a ball sitting on it, and
                // a hemisphere's edge is a cliff the mips turn into a ring.
                let stands = proud * (1.0 - far * far);
                let x = (mid_x + along).rem_euclid(many as isize) as usize;
                let y = (mid_y + down).rem_euclid(many as isize) as usize;
                let n = y * many + x;

                if stands > high[n] {
                    high[n] = stands;
                    whose[n] = own;
                }
            }
        }
    }

    // **And worn thin at the two edges.** A path is walked down its middle,
    // so the stone at its sides is the stone that has been trodden furthest
    // into the earth. Left alone, the band of grit stopped dead at a line
    // and read as a carpet runner laid on a field. The tile's v is the path
    // edge to edge, so nought and one here are exactly its two sides.
    for (y, row) in high.chunks_exact_mut(many).enumerate() {
        let share = (y as f32 + 0.5) / many as f32;
        let worn = 0.30 + 0.70 * (share * PI).sin();

        for at in row.iter_mut() {
            *at *= worn;
        }
    }

    (high, whose)
}

/// The grit of the way there, as a tile to be repeated down it. Spec 0126.
///
/// **A tile and not a face.** The street's own surface is one texture laid
/// on it once, because the ruts follow a curve down the street in the
/// world's own numbers and nothing repeating can carry that. Nothing about
/// this path varies along it: it is the same grit at the gap as at the
/// ruts, so a tile of it repeated is the same picture for a thousandth of
/// the memory.
pub fn grit() -> blitzkit::texture::TextureData {
    let (high, whose) = grit_field();
    let many = GRIT_TEXELS as usize;
    let chip = crate::aim::VILLAGE_GRIT;
    let earth = crate::aim::VILLAGE_GRIT_EARTH;
    let mut pixels = Vec::with_capacity(many * many * 4);

    for y in 0..many {
        for x in 0..many {
            let n = y * many + x;
            let up = (high[n] / CHIP_PROUD).clamp(0.0, 1.0);

            // the earth between, speckled fine, because a flat colour
            // between the stones is a sheet of card with stones on it
            let grain = speckle(x as f32 * 0.37, y as f32 * 0.71);
            let under = earth * (0.82 + 0.36 * grain);

            // **Each chip its own grey, warm or cool.** Two chips that
            // touch share an outline and nothing else; given one colour
            // they are a puddle of stone with dents in it. This is the
            // street's own argument at a quarter of the size.
            let own = whose[n];
            let tint = vec3(1.0 + 0.07 * (own - 0.5), 1.0, 1.0 - 0.09 * (own - 0.5));
            let mine = chip * (0.70 + 0.52 * own) * tint.extend(1.0);

            // and the occlusion half of the shape, as the street's dome is:
            // the bump says which way a chip faces, and what it cannot say
            // is that the gap between two of them is a hole the light has
            // to get into
            let lit = 0.70 + 0.30 * up.sqrt();
            // over the chip's own rim rather than its whole height, so a
            // chip has an edge and not a halo
            let colour = under.lerp(mine * lit, (up * 3.5).clamp(0.0, 1.0));

            pixels.extend_from_slice(&[
                encoded(colour.x),
                encoded(colour.y),
                encoded(colour.z),
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(GRIT_TEXELS, GRIT_TEXELS, pixels)
}

/// And its shape, as a normal map in register with [`grit`]. Spec 0126, on
/// the engine's spec 0110.
///
/// Wrapped, which `blitzkit::texture::normals_of` says the most about:
/// this one is repeated and the street's is not.
pub fn grit_bumps() -> blitzkit::texture::TextureData {
    let (high, _) = grit_field();
    let many = GRIT_TEXELS as usize;
    let per = PATH_TILE / GRIT_TEXELS as f32;

    blitzkit::texture::TextureData::from_pixels(
        GRIT_TEXELS,
        GRIT_TEXELS,
        blitzkit::texture::normals_of(many, many, &high, per, per, true),
    )
}

/// And the common off it, where the fire stands.
pub fn common(reaches: f32) -> Aabb {
    let fire = ring(reaches);

    Aabb::from_center_size(
        vec3(fire.x, at(reaches).y + TRACK_UP - 0.05, fire.z),
        vec3(13.0, 0.1, 11.0),
    )
}

/// How deep a building's room is, out from the wall opposite its door,
/// and how long it runs along that wall.
///
/// **One frame for every room in the village.** Written per room it would
/// be written seven times, and the barn faces along x where the six cabins
/// face along z, so the seventh would be the one that was wrong.
pub fn room(one: &Built) -> (f32, f32) {
    let inside = one.inside();

    if looks(one.faces).x.abs() > 0.5 {
        (inside.size().x, inside.size().z)
    } else {
        (inside.size().z, inside.size().x)
    }
}

/// Where the door falls along that wall.
pub fn door_along(one: &Built) -> f32 {
    let inside = one.inside();
    let door = doorway(one);

    if looks(one.faces).x.abs() > 0.5 {
        door.z - inside.min.z
    } else {
        door.x - inside.min.x
    }
}

/// A box in a room's own frame: how far out from the wall opposite the
/// door, how far along it, and how high.
pub fn place(one: &Built, deep: (f32, f32), along: (f32, f32), up: (f32, f32)) -> Aabb {
    let inside = one.inside();
    let out = looks(one.faces);
    let back = |d: f32| {
        if out.x > 0.5 {
            inside.min.x + d
        } else if out.x < -0.5 {
            inside.max.x - d
        } else if out.z > 0.5 {
            inside.min.z + d
        } else {
            inside.max.z - d
        }
    };
    let end = |l: f32| {
        if out.x.abs() > 0.5 {
            inside.min.z + l
        } else {
            inside.min.x + l
        }
    };
    let (d0, d1) = (back(deep.0), back(deep.1));
    let (l0, l1) = (end(along.0), end(along.1));
    let (deep, along) = ((d0.min(d1), d0.max(d1)), (l0.min(l1), l0.max(l1)));

    if out.x.abs() > 0.5 {
        Aabb::new(vec3(deep.0, up.0, along.0), vec3(deep.1, up.1, along.1))
    } else {
        Aabb::new(vec3(along.0, up.0, deep.0), vec3(along.1, up.1, deep.1))
    }
}

/// An opening cut through one wall of a building.
///
/// A door reaches the floor and a window does not, which is the whole
/// difference between them here: a door leaves a lintel over it and a
/// window leaves a breast under it as well.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub kind: Hole,
    /// Which way the wall it is in looks out.
    pub looks: Vec3,
    /// Its middle, on the outer face of that wall.
    pub middle: Vec3,
    pub wide: f32,
    pub low: f32,
    pub high: f32,
}

/// Which of the two an opening is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hole {
    Door,
    Window,
    /// A chapel's: tall, narrow, and with no sill, lintel or shutter of
    /// the village's own. `casements` takes windows only, so this is left
    /// to `chapel::glazing` by being its own kind rather than by a filter
    /// somebody has to remember.
    Lancet,
}

impl Opening {
    /// Where its middle falls along its own wall, on whichever of x or z
    /// that wall runs.
    pub fn along(&self) -> f32 {
        if self.looks.x.abs() > 0.5 {
            self.middle.z
        } else {
            self.middle.x
        }
    }
}

/// Each of a building's four walls: which way it looks, where its face is,
/// how wide it is and which way along it the bays run.
///
/// **All four and not the front alone, per spec 0123.** A terrace shows one
/// face and these stand free, so three of their four walls were blank. It
/// matters more now than it did: a blank wall two and a half metres high is
/// a shed and the same wall at eleven is a slab, and the staged shot looks
/// along the street, where the fronts are side on and the flanks are what
/// you see.
pub fn walls_of(one: &Built) -> Vec<(Vec3, Vec3, f32, Vec3)> {
    [
        (Vec3::Z, one.long, one.wide, Vec3::X),
        (-Vec3::Z, one.long, one.wide, Vec3::X),
        (Vec3::X, one.wide, one.long, Vec3::Z),
        (-Vec3::X, one.wide, one.long, Vec3::Z),
    ]
    .iter()
    .copied()
    .map(|(looks, deep, across, sideways)| {
        // **On the wall's face.** It was three tenths inside it, which is
        // a pane inside a solid box, which the engine draws nowhere at all:
        // every window in this village had been buried since it was built,
        // and nobody saw it because a one-storey cabin at thirty metres is
        // a shape rather than a facade.
        (looks, looks * (deep * 0.5), across, sideways)
    })
    .collect()
}

/// Every opening in one building: the door, and the ground floor's
/// windows.
///
/// **The windows above the ground floor are not in here.** They are still
/// painted on, because the storeys over the ceiling are the filled block
/// they have always been and a hole into a solid is a black rectangle.
pub fn openings(one: &Built) -> Vec<Opening> {
    // the chapel takes none of these: square panes in bays with shutters
    // on them are what says house, and that is what it is not
    if let Some(own) = crate::chapel::openings(one) {
        return own;
    }

    let front = looks(one.faces);
    let door = doorway(one);
    let mut out = vec![Opening {
        kind: Hole::Door,
        looks: front,
        middle: door,
        wide: DOORWAY_WIDE,
        low: one.at.y,
        high: one.at.y + DOOR_HIGH,
    }];

    for (looks, face, across, sideways) in walls_of(one) {
        let bays = bays(across);
        let step = across / bays as f32;

        for bay in 0..bays {
            // the door has that bay
            if looks.dot(front) > 0.5 && bay == door_bay(across) {
                continue;
            }

            let off = (bay as f32 + 0.5) * step - across * 0.5;

            for floor in 0..one.rooms() {
                let up = floor as f32 * one.ceiling();
                // **The ground floor's starts where the stone stops**,
                // which is one fact and not two heights that happen to be
                // close. Taken as `WINDOW_UP - WINDOW_HIGH * 0.5` it lands
                // two and a half centimetres under the course's top, so
                // the cut took a notch out of the stone that the sill then
                // sat below. No course reaches the floors above it, so
                // theirs are the height they are drawn.
                let low = if floor == 0 {
                    one.at.y + STONE_UP
                } else {
                    one.at.y + up + WINDOW_UP - WINDOW_HIGH * 0.5
                };

                out.push(Opening {
                    kind: Hole::Window,
                    looks,
                    middle: one.at + face + sideways * off + Vec3::Y * (WINDOW_UP + up),
                    wide: WINDOW_WIDE,
                    low,
                    high: one.at.y + up + WINDOW_UP + WINDOW_HIGH * 0.5,
                });
            }
        }
    }

    // and the barn's hay door, which is the one opening a building has
    // that is not a door on the ground or a window in a bay
    out.extend(crate::barn::hay_door(one));

    out
}

/// Every ground-floor window in the village, as the middle of its opening
/// on the wall's outer face and the way that wall looks.
///
/// These are holes and the ones above them are painted panes, so they are
/// dressed differently: a sill and a lintel rather than a surround and a
/// pane. Both wear the same shutters.
pub fn casements(reaches: f32) -> Vec<(Vec3, Vec3)> {
    built(reaches)
        .iter()
        .flat_map(|one| {
            openings(one)
                .into_iter()
                .filter(|hole| hole.kind == Hole::Window)
                .map(|hole| (hole.middle, hole.looks))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// How thick the sill under an open window is and how far it oversails the
/// wall on each face.
pub const SILL_UP: f32 = 0.08;
pub const SILL_OUT: f32 = 0.07;

/// One box with the openings in its own wall taken out of it: a piece
/// either side of each, a breast under it and a lintel over it, wherever
/// the box reaches past them.
///
/// Three things are cut by these, which is why this is a function rather
/// than written into [`shell`]: the wall, the stone course at the foot of
/// a rendered building, and the boards on the barn. The course stands a
/// metre high and a door is 1.95, so uncut it walled off the bottom half
/// of every door in the village the day the doors became holes, and uncut
/// the boards were drawn straight across the barn's.
pub fn cut_for(box_: Aabb, wall: Vec3, openings: &[Opening]) -> Vec<Aabb> {
    // a wall across x runs along z, and the other way about
    let along_x = wall.x.abs() <= 0.5;
    let piece = |a: f32, b: f32, low: f32, high: f32| {
        if along_x {
            Aabb::new(vec3(a, low, box_.min.z), vec3(b, high, box_.max.z))
        } else {
            Aabb::new(vec3(box_.min.x, low, a), vec3(box_.max.x, high, b))
        }
    };
    let mut out = vec![box_];

    for hole in openings.iter().filter(|hole| hole.looks.dot(wall) > 0.5) {
        let (from, to) = (
            hole.along() - hole.wide * 0.5,
            hole.along() + hole.wide * 0.5,
        );

        out = out
            .into_iter()
            .flat_map(|p| {
                let (near, far) = if along_x {
                    (p.min.x, p.max.x)
                } else {
                    (p.min.z, p.max.z)
                };

                if to <= near || from >= far || hole.high <= p.min.y || hole.low >= p.max.y {
                    return vec![p];
                }

                let (cut_from, cut_to) = (from.max(near), to.min(far));
                let mut kept = Vec::new();

                if near < from {
                    kept.push(piece(near, from, p.min.y, p.max.y));
                }
                if far > to {
                    kept.push(piece(to, far, p.min.y, p.max.y));
                }
                if p.min.y < hole.low {
                    kept.push(piece(cut_from, cut_to, p.min.y, hole.low));
                }
                if p.max.y > hole.high {
                    kept.push(piece(cut_from, cut_to, hole.high, p.max.y));
                }

                kept
            })
            .collect();
    }

    out
}

/// How much floor one patch of boards covers, and how much wall one
/// patch of limewash does.
///
/// **The village's own number and not [`crate::carpet::BOARD_TILE`]**,
/// which is the nook's. They would have agreed at 2.4 and they are not the
/// same question: the nook is one small floor seen from a chair, and out
/// here the same picture is laid on every floor and every ceiling in eight
/// buildings, where its butt joints repeating every stride read as a grid
/// of panels rather than as boards. Wider planks, fewer lines.
///
/// A plaster has no size of its own the way a plank has, so the wall's
/// number is only how coarse the mottle comes out: at a stride it is
/// grain and at a room's width it is clouds.
pub const FLOOR_TILE: f32 = 3.6;
pub const WALL_TILE: f32 = 1.3;

/// A slab, cut into the patches it is drawn as, each taking one tile.
///
/// **A cube's texture runs nought to one on every face whatever the face
/// is**, so a boarded floor drawn as one slab is one plank the width of
/// the room. The arcade got round this in the nook by laying a tile count
/// on a quad; out here the slabs are cubes, so the tiling has to be
/// geometry: one box a patch, each taking the picture once.
///
/// The patches divide the slab evenly rather than being cut to a fixed
/// size with a short one left at the end. A short patch takes a whole
/// picture too, so its planks come out narrow and the last stride of
/// every room is visibly finer than the rest. This way a plank's width
/// wanders a little from room to room instead, which nobody can see
/// because no two rooms are in view at once.
pub fn patches(slab: Aabb, tile: f32) -> Vec<Aabb> {
    let size = slab.size();
    // the thin way is the slab's thickness, whether it is lying down or
    // standing up, and a patch runs the other two
    let thin = if size.x <= size.y && size.x <= size.z {
        0
    } else if size.y <= size.z {
        1
    } else {
        2
    };
    let run = [size.x, size.y, size.z];
    let count = |n: usize| {
        if n == thin {
            1
        } else {
            ((run[n] / tile).round() as usize).max(1)
        }
    };
    let (a, b, c) = (count(0), count(1), count(2));
    let cut = |n: usize, k: usize, of: usize| {
        let from = [slab.min.x, slab.min.y, slab.min.z][n];

        (
            from + run[n] * k as f32 / of as f32,
            from + run[n] * (k + 1) as f32 / of as f32,
        )
    };
    let mut out = Vec::with_capacity(a * b * c);

    for i in 0..a {
        let (x0, x1) = cut(0, i, a);

        for j in 0..b {
            let (y0, y1) = cut(1, j, b);

            for k in 0..c {
                let (z0, z1) = cut(2, k, c);

                out.push(Aabb::new(vec3(x0, y0, z0), vec3(x1, y1, z1)));
            }
        }
    }

    out
}

/// How far apart the joists under a lid are, how wide one is, and how far
/// it hangs below the boards.
///
/// A span of a hand and a half, which is what carries a floor you walk on
/// and is close enough that the room reads as ceiled rather than as
/// beamed. The drop is what you see; the rest of the joist is in the slab.
pub const JOIST_PITCH: f32 = 0.56;
pub const JOIST_WIDE: f32 = 0.085;
pub const JOIST_DROP: f32 = 0.12;

/// The joists under one piece of a lid, hanging into the room below it.
///
/// **Taken from the piece and not from the whole lid**, which is the
/// reason this takes an `Aabb` rather than a `Built` and a floor. The
/// shell has already cut the slab round the stairwell, so joists worked
/// out per piece stop at the well without being told it is there; worked
/// out across the building they would run over the hole and you would
/// climb through one.
///
/// They run the short way, which is the way a joist spans, and sit on an
/// even division of the long way with half a pitch at each wall, so none
/// of them is buried in one.
pub fn joists(slab: Aabb) -> Vec<Aabb> {
    let size = slab.size();
    // across the short way, laid out along the long one
    let along = if size.x >= size.z { 0 } else { 2 };
    let run = if along == 0 { size.x } else { size.z };
    let count = ((run / JOIST_PITCH).round() as usize).max(1);

    (0..count)
        .map(|n| {
            let at = run * (n as f32 + 0.5) / count as f32;
            let (from, to) = if along == 0 {
                (slab.min.x + at, slab.min.x + at)
            } else {
                (slab.min.z + at, slab.min.z + at)
            };
            let half = JOIST_WIDE * 0.5;
            let (low, high) = (slab.min.y - JOIST_DROP, slab.min.y + JOIST_DROP);

            if along == 0 {
                Aabb::new(
                    vec3(from - half, low, slab.min.z),
                    vec3(to + half, high, slab.max.z),
                )
            } else {
                Aabb::new(
                    vec3(slab.min.x, low, from - half),
                    vec3(slab.max.x, high, to + half),
                )
            }
        })
        .collect()
}

/// The boxes one building is made of, which stand in for the single filled
/// block it was.
///
/// **Slabs rather than one block, which is what gives it an inside at
/// all.** A box's inward faces are wound away from somebody standing in it
/// and are drawn nowhere, so flying into one of these showed the world
/// through every wall of it: the only things with a face turned inward were
/// the shingle courses, the window frames and the stone footing, seen edge
/// on. Spec 0277.
///
/// Only the ground floor is hollow. What stands over its ceiling is the
/// filled block it always was, because nothing goes up there yet and a
/// collider with nothing behind it is a way to fall through a building.
pub fn shell(one: &Built) -> Vec<(Part, Aabb)> {
    let walls = one.walls();
    let holes = openings(one);
    let rooms = one.rooms();
    // **Half a wall in from the faces**, so a slab's own sides are buried
    // rather than lying in the walls' planes, which two drawn faces must
    // not do.
    let flat = |from: f32, to: f32| {
        Aabb::new(
            vec3(walls.min.x + WALL * 0.5, from, walls.min.z + WALL * 0.5),
            vec3(walls.max.x - WALL * 0.5, to, walls.max.z - WALL * 0.5),
        )
    };
    let mut out = Vec::new();

    // **One slab between two rooms and not two.** A ceiling laid under a
    // floor is a box wholly inside another box, and its underside is in
    // the same plane as the other's: the one you stand on is the one the
    // room below looks up at.
    for floor in 0..=rooms {
        let at = one.at.y + floor as f32 * one.ceiling();
        let slab = flat(at - WALL, at + FLOOR_UP);
        let part = match floor {
            0 => Part::Floor,
            n if n == rooms => Part::Ceiling,
            _ => Part::Boards,
        };

        if floor == rooms {
            out.push((part, flat(at - WALL, at)));
        } else {
            for piece in cut_the_way_up(one, floor, slab) {
                out.push((part, piece));
            }
        }
    }

    // and whatever wall is left between the top room and the eaves
    let top = one.at.y + rooms as f32 * one.ceiling();

    if top < walls.max.y {
        out.push((
            Part::Over,
            Aabb::new(
                vec3(walls.min.x, top - WALL, walls.min.z),
                vec3(walls.max.x, walls.max.y, walls.max.z),
            ),
        ));
    }

    for floor in 0..rooms {
        for (looks, box_) in wall_slabs_at(one, floor).iter().copied() {
            out.extend(
                cut_for(box_, looks, &holes)
                    .into_iter()
                    .map(|piece| (Part::Wall, piece)),
            );
        }
    }

    out
}

/// A slab between two rooms, with the way up taken out of it.
///
/// **The hole is its own box and not the stair's.** A flight, the hole it
/// rises through and the room it arrives in all want a number near the
/// ceiling, and written once above them every fix to one moves the others.
fn cut_the_way_up(one: &Built, floor: usize, slab: Aabb) -> Vec<Aabb> {
    match crate::cabin::stairwell(one, floor) {
        Some(hole) => cut_hole(slab, hole),
        None => vec![slab],
    }
}

/// One slab with a rectangle taken out of it: up to four pieces, laid so
/// that no two of them share a drawn face.
pub fn cut_hole(slab: Aabb, hole: Aabb) -> Vec<Aabb> {
    if hole.min.x >= slab.max.x
        || hole.max.x <= slab.min.x
        || hole.min.z >= slab.max.z
        || hole.max.z <= slab.min.z
    {
        return vec![slab];
    }

    let (from_x, to_x) = (hole.min.x.max(slab.min.x), hole.max.x.min(slab.max.x));
    let (from_z, to_z) = (hole.min.z.max(slab.min.z), hole.max.z.min(slab.max.z));
    let mut out = Vec::new();

    // the two pieces across x run the slab's whole depth, and the two
    // across z fit between them, the way the walls themselves are laid
    if slab.min.x < from_x {
        out.push(Aabb::new(slab.min, vec3(from_x, slab.max.y, slab.max.z)));
    }
    if slab.max.x > to_x {
        out.push(Aabb::new(vec3(to_x, slab.min.y, slab.min.z), slab.max));
    }
    if slab.min.z < from_z {
        out.push(Aabb::new(
            vec3(from_x, slab.min.y, slab.min.z),
            vec3(to_x, slab.max.y, from_z),
        ));
    }
    if slab.max.z > to_z {
        out.push(Aabb::new(
            vec3(from_x, slab.min.y, to_z),
            vec3(to_x, slab.max.y, slab.max.z),
        ));
    }

    out
}

/// What one of a building's slabs is.
///
/// The collider does not care and the drawing does: a floor you cannot tell
/// from the wall over it is a room nobody believes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Floor,
    /// A slab between two rooms: the one you stand on upstairs and the one
    /// the room below looks up at.
    Boards,
    Ceiling,
    /// A wall round the ground floor, which is the only hollow one.
    Wall,
    /// The filled block of whatever storeys stand over it.
    Over,
}

/// How high the skirting round a room stands, how far it comes out from
/// the wall, and how far its back is buried in one.
///
/// Moved out of `cabin` in spec 0286. It was four strips round the one
/// room a cabin had when spec 0280 wrote it, which left every storey
/// above that one and the whole chapel without any, and ran straight
/// across the doorway.
pub const SKIRTING_UP: f32 = 0.16;
pub const SKIRTING_OUT: f32 = 0.035;
const SKIRTING_IN: f32 = 0.01;

/// The skirting round one room: four strips at the foot of its walls, cut
/// where a doorway comes through.
///
/// **A wall with nothing on it is one slab.** These rooms are between five
/// and eight metres of flat render, and without this the only thing saying
/// where the floor stops is a change of colour.
///
/// The two along the room's length run full and the two across are fitted
/// between them, the way the walls themselves are. The back of each is
/// buried a hair in the wall rather than laid against its face, two drawn
/// faces in one plane being the fault this building has hit more than any
/// other.
///
/// Every opening is offered to the cut and only a doorway takes it, a
/// window's foot standing a metre up and this being a hand and a half.
pub fn skirting(one: &Built, floor: usize) -> Vec<Aabb> {
    if one.kind == Kind::Barn {
        return Vec::new();
    }

    let inside = one.inside_at(floor);
    let holes = openings(one);

    bands(
        inside,
        inside.min.y,
        inside.min.y + SKIRTING_UP,
        SKIRTING_OUT,
    )
    .iter()
    .copied()
    .flat_map(|(looks, run)| cut_for(run, looks, &holes))
    .collect()
}

/// Four runs round a room between two heights, each standing `out` into it
/// and buried a hair in the wall behind.
///
/// **Written once because a skirting and a wall plate are the same four
/// boxes at different heights**, and two lists of one thing drift. The two
/// along the room's length run full and the two across are fitted between
/// them, the way the walls themselves are.
///
/// The burial is why this takes the room and not the wall: two drawn faces
/// in one plane is the fault this building has hit more than any other,
/// and a trim laid on a wall's face rather than a centimetre into it is
/// exactly that.
fn bands(inside: Aabb, low: f32, high: f32, out: f32) -> [(Vec3, Aabb); 4] {
    let into = SKIRTING_IN;

    [
        (
            -Vec3::X,
            Aabb::new(
                vec3(inside.min.x - into, low, inside.min.z),
                vec3(inside.min.x + out, high, inside.max.z),
            ),
        ),
        (
            Vec3::X,
            Aabb::new(
                vec3(inside.max.x - out, low, inside.min.z),
                vec3(inside.max.x + into, high, inside.max.z),
            ),
        ),
        (
            -Vec3::Z,
            Aabb::new(
                vec3(inside.min.x + out, low, inside.min.z - into),
                vec3(inside.max.x - out, high, inside.min.z + out),
            ),
        ),
        (
            Vec3::Z,
            Aabb::new(
                vec3(inside.min.x + out, low, inside.max.z - out),
                vec3(inside.max.x - out, high, inside.max.z + into),
            ),
        ),
    ]
}

/// How far a wall plate stands into the room and how deep it hangs.
///
/// Deeper than [`JOIST_DROP`], so the joists' ends run into it rather than
/// stopping flush with it: a joist is housed in the plate and that is what
/// the two of them are for.
pub const PLATE_OUT: f32 = 0.1;
pub const PLATE_DROP: f32 = 0.21;

/// The wall plate at the head of each wall, which the joists land on.
///
/// **A plate and not a cornice.** A cornice is plaster and belongs to a
/// plastered ceiling; these rooms have their joists showing, and what
/// belongs at the head of a wall under open joists is the timber they sit
/// on. It also keeps the trim out of the joists' way, a moulding standing
/// proud at that height running straight through every one of them.
///
/// Where the joists are: the barn and the chapel are open to their own
/// roofs and have neither.
///
/// No cut. A plate runs at the head of the wall, over every opening in it,
/// a door's head being nearly a metre below.
pub fn plate(one: &Built, floor: usize) -> Vec<Aabb> {
    if one.open_to_the_roof() {
        return Vec::new();
    }

    let inside = one.inside_at(floor);

    bands(inside, inside.max.y - PLATE_DROP, inside.max.y, PLATE_OUT)
        .iter()
        .map(|(_, run)| *run)
        .collect()
}

/// The four walls round a building's ground floor, each with the way it
/// looks out.
///
/// The two across the x faces run the whole length and the two across z fit
/// between them, so no corner puts two drawn faces in one plane.
pub fn wall_slabs_at(one: &Built, floor: usize) -> [(Vec3, Aabb); 4] {
    let walls = one.walls();
    let low = one.at.y + floor as f32 * one.ceiling();
    // **Up to the ceiling's top and not its underside.** Stopping a wall
    // under the ceiling slab, which is inset so its own sides are buried,
    // leaves a ring open all round the top of the room: half a wall wide,
    // a wall deep, and in the barn it looked straight out through the open
    // gable at the sky. Spec 0279.
    let high = low + one.ceiling();

    [
        (
            -Vec3::X,
            Aabb::new(
                vec3(walls.min.x, low, walls.min.z),
                vec3(walls.min.x + WALL, high, walls.max.z),
            ),
        ),
        (
            Vec3::X,
            Aabb::new(
                vec3(walls.max.x - WALL, low, walls.min.z),
                vec3(walls.max.x, high, walls.max.z),
            ),
        ),
        (
            -Vec3::Z,
            Aabb::new(
                vec3(walls.min.x + WALL, low, walls.min.z),
                vec3(walls.max.x - WALL, high, walls.min.z + WALL),
            ),
        ),
        (
            Vec3::Z,
            Aabb::new(
                vec3(walls.min.x + WALL, low, walls.max.z - WALL),
                vec3(walls.max.x - WALL, high, walls.max.z),
            ),
        ),
    ]
}

/// The stone course at a building's foot, as the pieces it is laid in.
///
/// **Laid against the walls rather than filling the building.** It was one
/// block the size of the whole footprint, a metre high, which outside is
/// exactly the right picture and inside is a stone plinth standing in the
/// middle of the room at waist height. Nobody had been inside to see it.
pub fn stone_courses(one: &Built) -> Vec<Aabb> {
    let low = one.at.y;
    let holes = openings(one);

    wall_slabs_at(one, 0)
        .iter()
        .copied()
        .flat_map(|(looks, box_)| {
            // **Only the outer part of the wall's thickness.** Taking the
            // whole of it puts the course's inner face in the wall's own
            // plane, and two drawn faces in one plane fight. Half buried,
            // it is a face outside and nothing at all inside.
            let mut near = vec3(box_.min.x, low, box_.min.z);
            let mut far = vec3(box_.max.x, low + STONE_UP, box_.max.z);

            if looks.x > 0.5 {
                near.x = far.x - WALL * 0.5;
                far.x += STONE_OUT;
            } else if looks.x < -0.5 {
                far.x = near.x + WALL * 0.5;
                near.x -= STONE_OUT;
            } else if looks.z > 0.5 {
                near.z = far.z - WALL * 0.5;
                far.z += STONE_OUT;
            } else {
                far.z = near.z + WALL * 0.5;
                near.z -= STONE_OUT;
            }

            cut_for(Aabb::new(near, far), looks, &holes)
        })
        .collect()
}

/// A cabin's door, which is a board a shade darker than its wall.
pub const DOOR_WIDE: f32 = 0.95;
pub const DOOR_HIGH: f32 = 1.95;

/// Where each one is, and which way it looks.
pub fn doors(reaches: f32) -> Vec<(Vec3, Vec3)> {
    built(reaches)
        .into_iter()
        .map(|one| (doorway(&one), looks(one.faces)))
        .collect()
}

/// How wide the opening is cut, which is not how wide the leaf is.
///
/// **Two questions that happen to have near enough the same answer.** The
/// leaf is a door, 0.95, which is what a door is. The opening is what a
/// body fits through: `crate::RADIUS` is 0.45, so somebody is 0.9 across
/// and 0.95 leaves two and a half centimetres a side. The arcade's own rule
/// is 1.05 clear anywhere somebody has to pass, and a frame is wider than
/// the door in it anyway.
pub const DOORWAY_WIDE: f32 = crate::RADIUS * 2.0 + 0.4;

/// How far off the middle of its front a building's door stands.
///
/// A stride, so the door and the window above it are not on one line.
pub const DOOR_ASIDE: f32 = 0.22;

/// The middle of one building's doorway, which is both where the opening is
/// cut and where the leaf hangs.
pub fn doorway(one: &Built) -> Vec3 {
    let looks = looks(one.faces);
    let (out, across) = out_and_across(one, looks);

    // **The chapel's is in the middle of its gable.** A house's door takes
    // a bay off to one side, which is what a front with four windows and a
    // door in it looks like; a chapel has one door, one window over it and
    // nothing else on that wall, and off-centre they read as a mistake
    // rather than as a facade. Caught from inside, looking back at a door
    // and the window above it standing apart.
    let off = if one.kind == Kind::Chapel {
        0.0
    } else {
        bay_at(across, door_bay(across))
    };

    one.at + looks * (out * 0.5) + sideways(looks) * off + Vec3::Y * DOOR_HIGH * 0.5
}

/// How far a roof oversails its gable, as a share of the building's length.
///
/// Spec 0056's roofs use 0.52 of the length either way. A pioneer cabin
/// wants more of an overhang than a longhouse, because the eaves are what
/// read as folksy at any distance.
pub const OVERSAILS: f32 = 0.58;

/// The run of one pitch, from eaves to ridge.
pub fn slope_run(one: &Built) -> f32 {
    (one.wide * 0.5).hypot(one.ridge - one.eaves)
}

/// How wide a board is, the gap between two, and how far they stand proud.
///
/// **Boards rather than a picture of boards.** The cellar's panelling says
/// why, and it is the same reason here: a cube's corners run nought to one
/// however big it is, so a timber texture on a cabin's wall would be a
/// single plank seven metres long. What makes sawn boards read is the
/// shadow line between one and the next, and a shadow line wants an edge.
pub const BOARD: f32 = 0.3;
pub const BOARD_GAP: f32 = 0.025;
pub const BOARD_OUT: f32 = 0.035;

/// How far a board's back is buried in the wall it is nailed to.
///
/// **Because a board laid on a wall's face puts two drawn faces in one
/// plane.** A building's `wide` is measured to the outside of its walls,
/// so a board standing `BOARD_OUT` proud of `wide * 0.5` had its back
/// exactly on `walls.max.x`, which is the wall slab's own outer face.
/// The two fought, and Jake saw it as stippling across the barn: a fine
/// diagonal moire with warm patches breaking through it in interlocking
/// sawteeth that reorganised wholesale if the camera moved ten
/// centimetres.
///
/// It looked like a band rather than the whole wall because the wall is
/// seen at a grazing angle and the fight only wins out where the two
/// faces happen to land on the same side of a depth step. There was
/// nothing special about the band's height, which is why looking for
/// something at that height found nothing.
///
/// `bands` has said this in its own doc comment since spec 0280 — *a
/// trim laid on a wall's face rather than a centimetre into it is
/// exactly that* — and the skirting and the plate are both buried for
/// it. The siding was the one trim on these buildings that was not.
///
/// Four centimetres, against a `WALL` of thirty. The outer face does not
/// move: the box grows inwards, so nothing about how the village looks
/// changes but this.
pub const BOARD_BURIED: f32 = 0.04;

/// Every board on one building: where it is, how big, and how its own tone
/// stands against its neighbours.
///
/// **No two the same shade.** A wall of identical boards is a wall with
/// lines ruled on it. Weathered sawn timber goes patchy, and the patchiness
/// is most of what says this was built by hand out of what was to hand.
///
/// Off the board's own place rather than off a roll, so one building is one
/// building from one frame to the next and nothing has to be remembered.
pub fn boarding(one: &Built) -> Vec<(Vec3, Vec3, f32, usize)> {
    let courses = ((one.eaves / (BOARD + BOARD_GAP)).floor() as usize).max(1);
    let holes = openings(one);
    let mut out = Vec::new();

    for course in 0..courses {
        let up = (course as f32 + 0.5) * (BOARD + BOARD_GAP);

        // **Grown inwards rather than moved out**, per `BOARD_BURIED`:
        // the face you see stays exactly where it was and the back goes
        // into the wall, so this fixes the fight and changes nothing
        // else.
        let thick = BOARD_OUT + BOARD_BURIED;
        let stands = one.wide * 0.5 + BOARD_OUT * 0.5 - BOARD_BURIED * 0.5;
        let along = one.long * 0.5 + BOARD_OUT * 0.5 - BOARD_BURIED * 0.5;

        for (face, size) in [
            (vec3(stands, up, 0.0), vec3(thick, BOARD, one.long)),
            (vec3(-stands, up, 0.0), vec3(thick, BOARD, one.long)),
            (vec3(0.0, up, along), vec3(one.wide, BOARD, thick)),
            (vec3(0.0, up, -along), vec3(one.wide, BOARD, thick)),
        ] {
            let seed = face.x * 3.1 + face.z * 7.7 + up * 13.3;
            // two sines that do not divide, so the pattern up a wall never
            // repeats and no two walls of one building agree
            let tone = 1.0 + (seed * 1.7).sin() * 0.07 + (seed * 0.41).sin() * 0.05;
            let pick = crate::carpet::pick(seed);
            let at = one.at + face;
            let box_ = Aabb::from_center_size(at, size);

            // **And cut at the openings, per specs 0279 and 0281.** The
            // boards are the barn's whole outside, laid over the wall and
            // over the holes in it alike, so the door Jake walked through
            // had the siding drawn across it.
            let wall = (face * vec3(1.0, 0.0, 1.0)).normalize_or_zero();

            for piece in cut_for(box_, wall, &holes) {
                out.push((piece.center(), piece.size(), tone, pick));
            }
        }
    }

    out
}

/// How far apart a gable's two faces stand, which is how thick it reads
/// where the roof's oversail does not hide its edge.
pub const GABLE_DEEP: f32 = 0.2;

/// The triangle at each end of a roof: where it stands, how big it is, and
/// which way it is turned.
///
/// **The wall the two pitches leave.** The roof is two slabs leaning on
/// each other and nothing closed the ends, so every building in the village
/// has had an open triangle under its eaves since spec 0068. From the
/// street it is a dark recess under an oversail and easy to miss. From
/// inside the barn, which is the one room open to its own eaves, it is the
/// sky. Spec 0279.
///
/// Two faces an end, because `valhalla::gable_mesh` is one surface with one
/// side: the second is turned about `y` rather than scaled by a negative,
/// which is the thing that turns a mesh inside out quietly.
pub fn gables(one: &Built) -> Vec<(Vec3, Vec3, f32)> {
    let rise = one.ridge - one.eaves;
    let size = vec3(one.wide * 0.5, rise, 1.0);
    let mut out = Vec::new();

    for end in [-1.0f32, 1.0] {
        let z = one.at.z + end * one.long * 0.5;
        let (out_turn, in_turn) = if end > 0.0 {
            (0.0, std::f32::consts::PI)
        } else {
            (std::f32::consts::PI, 0.0)
        };

        out.push((vec3(one.at.x, one.at.y + one.eaves, z), size, out_turn));
        out.push((
            vec3(one.at.x, one.at.y + one.eaves, z - end * GABLE_DEEP),
            size,
            in_turn,
        ));
    }

    out
}

/// How thick a roof's pitch is, which is the slab the courses lie on.
///
/// **Here rather than only where it is drawn.** `shingling` has to stand
/// its courses clear of this and the two were written in two places: the
/// courses came off the pitch's middle line by five centimetres and the
/// pitch is twenty thick, so every shingle on every roof in the village
/// was inside the slab it was laid on. Nothing showed, and nothing could.
/// `tests::every_course_stands_proud_of_its_pitch` holds it now.
pub const PITCH_DEEP: f32 = 0.2;

/// How deep one course of shingles is up the slope, the gap between one
/// course and the next, and how far each stands proud of the pitch.
///
/// Laid proud and lapped, so the shadow line under a course is what the eye
/// reads and there is no hole behind it.
///
/// **This said "with a gap", and the gap was the fault.** Lapping was the
/// first try here and was dropped because it put two courses' outer faces
/// in one plane over the lap, which is this building's oldest fault. That
/// objection was right and [`SHINGLE_STEP`] answers it. What replaced
/// lapping was a gap taken both ways, so every shingle stood clear of the
/// course above as well as of its neighbour, and a shingle is
/// `SHINGLE_OUT` thick: each one showed all four of its own edges with the
/// dark pitch in the trench between. Jake, 2026-12-15, of the steading's
/// roofs, which are cut by the same code: *these roofs all look broken.*
///
/// A joint across the slope is a joint. A joint up the slope is a hole,
/// because that is the way the water runs.
pub const SHINGLE: f32 = 0.42;
pub const SHINGLE_GAP: f32 = 0.015;
pub const SHINGLE_OUT: f32 = 0.05;

/// How far one course laps over its neighbours up the pitch, and how much
/// proud of them an alternate course sits.
///
/// **The step is what makes the lap legal.** Lapped at one depth the
/// overlap is the same plane drawn twice and flickers as you move, which
/// is why the gap was there instead. Every other course stands
/// `SHINGLE_STEP` further out, so in each lap there is a course over and a
/// course under and nothing is coplanar with anything. A sixth of the
/// shingle's own thickness, which is also about how far a split shingle
/// stands off a true one.
pub const SHINGLE_LAP: f32 = 0.07;
pub const SHINGLE_STEP: f32 = 0.008;

/// And how wide one shingle is across the roof.
///
/// **Because a course in one piece is a plank.** Jake, 2026-11-13: make
/// the village roofs read as shingle, not planks. A course that ran the
/// whole length of the building gable to gable had no vertical joint
/// anywhere in it, and an unbroken band is what a sawn board looks like
/// however many of them you stack. What says shingle is the short joints
/// between one and its neighbour, staggered course to course so they
/// never line up into a seam.
pub const SHINGLE_WIDE: f32 = 0.48;

/// The courses on one roof: where each sits, how big, which way it leans,
/// and its own tone.
///
/// **Laid from the eaves up, each standing off the pitch.** A roof drawn as
/// two flat slabs is a roof nobody has been on. What reads as shingle at
/// thirty metres is the line of shadow under every course, which is why
/// each one stands `SHINGLE_OUT` off the face of the pitch it lies on.
pub fn shingling(one: &Built) -> Vec<(Vec3, Vec3, f32, f32)> {
    let run = slope_run(one);
    let rise = one.ridge - one.eaves;
    let slope = (rise / (one.wide * 0.5)).atan();
    let over = one.long * OVERSAILS;
    let courses = ((run / SHINGLE).floor() as usize).max(2);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        let eaves = vec3(one.at.x + side * one.wide * 0.5, one.at.y + one.eaves, 0.0);
        let ridge = vec3(one.at.x, one.at.y + one.ridge, 0.0);

        for course in 0..courses {
            let along = (course as f32 + 0.5) / courses as f32;
            let on = eaves + (ridge - eaves) * along;
            // **Out of the pitch along its own normal, far enough to clear
            // it.** Half the pitch and half the course, so the course sits
            // on the pitch's face the way a board sits on a wall.
            let deep = (PITCH_DEEP + SHINGLE_OUT) * 0.5 + (course % 2) as f32 * SHINGLE_STEP;
            let up = vec3(side * slope.sin() * deep, slope.cos() * deep, 0.0);
            // **Across the roof in shingles, not in one band.** Spec
            // 0068, and `roofing::coursed` does the cutting for the
            // steading's turf as well.
            let long = over * 2.0 - 0.04;

            for (at_z, wide) in crate::roofing::coursed(long, SHINGLE_WIDE, SHINGLE_GAP, course) {
                let at_z = one.at.z + at_z;
                let seed = along * 23.0 + side * 5.0 + one.at.x * 0.7 + at_z * 1.9;
                let tone = 1.0 + (seed * 2.3).sin() * 0.09 + (seed * 0.57).sin() * 0.06;

                out.push((
                    vec3(on.x + up.x, on.y + up.y, at_z),
                    vec3(run / courses as f32 + SHINGLE_LAP, SHINGLE_OUT, wide),
                    -side * slope,
                    tone,
                ));
            }
        }
    }

    out
}

/// The roof as something you cannot fly through. Spec 0288.
///
/// Jake, 2026-12-13, from a clip taken under one: *while in fly the roofs
/// shouldn't be penetrable.* `Going::Flying` has said "stopped by what it
/// meets" since spec 0258 and the roofs were simply never in the list, so
/// a flight up out of a cabin came out in the dark under the tiles.
///
/// **The stepping is `roof::stepped` and not a second copy of it.** The
/// arcade's own roofs wanted the same thing on the same day, and the one
/// number that decides how closely a stair follows a slope is not a thing
/// two modules should each hold an opinion about.
pub fn roof_solid(one: &Built) -> Vec<Aabb> {
    crate::roof::stepped(&crate::roof::Roof {
        over: Aabb::new(
            vec3(
                one.at.x - one.wide * 0.5,
                one.at.y + one.eaves,
                one.at.z - one.long * OVERSAILS,
            ),
            vec3(
                one.at.x + one.wide * 0.5,
                one.at.y + one.eaves,
                one.at.z + one.long * OVERSAILS,
            ),
        ),
        along_z: true,
        rise: one.ridge - one.eaves,
    })
}

/// Where a cabin's lit window is, and which way it looks.
///
/// One a cabin, in the gable that faces the street. Spec 0056 lights its
/// outbuildings from inside and the opening is a hole in the same room;
/// this does the same thing with one opening instead of a row.
pub const WINDOW_WIDE: f32 = 0.85;
pub const WINDOW_HIGH: f32 = 0.95;

/// How far the painted surround stands out past the pane, and how far off
/// the wall each of the three layers sits.
///
/// **A pane alone is invisible in daylight.** It is drawn through
/// `sky::gives_off`, which is never under one, so by day it is a pale
/// warm patch on a pale warm render and by night it is a lit window. The
/// surround is what gives it an edge at noon, which is what every Altstadt
/// facade has in white against its colour.
pub const SURROUND: f32 = 0.09;
pub const PROUD: f32 = 0.03;
pub const WINDOW_UP: f32 = 1.45;

/// How tall a storey is, and how wide a bay.
///
/// **What the rows are spaced by, per spec 0123.** There was one window to a
/// building, at 1.25, which says nothing about how tall the building is. A
/// row to each floor is the other half of what three storeys look like, and
/// the bays across are what stop a four-window row on a nine metre front
/// reading as portholes.
pub const STOREY: f32 = 2.9;

/// How wide a shutter leaf is.
pub const SHUTTER_WIDE: f32 = 0.34;
pub const BAY: f32 = 3.0;

/// How many floors of windows one of them carries.
///
/// Its eaves in whole storeys, so a taller building has more of them without
/// anything being written down twice.
pub fn storeys(one: &Built) -> usize {
    ((one.eaves / STOREY).floor() as usize).max(1)
}

/// And how many windows across its front.
pub fn bays(across: f32) -> usize {
    ((across / BAY).round() as usize).max(2)
}

/// What each one is rendered in, which is a colour from spec 0123's palette
/// or the barn's own brown.
pub fn rendered(one: &Built) -> glam::Vec4 {
    match one.render {
        Some(n) => crate::aim::VILLAGE_RENDERS[n % crate::aim::VILLAGE_RENDERS.len()],
        None => crate::aim::VILLAGE_WALL,
    }
}

/// How high the stone course at the foot of a rendered wall stands.
pub const STONE_UP: f32 = 1.0;

/// And how far it stands proud of the render, so it reads as stone laid
/// against the wall rather than as a stripe painted on it.
pub const STONE_OUT: f32 = 0.08;

/// Where the lamp inside each one sits, which is what the window shows.
///
/// Inside and back from the opening, so what you see through it is a room
/// and not a bulb. Spec 0056 learnt this at five metres; a cabin is four.
pub fn lamps(reaches: f32) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = built(reaches)
        .iter()
        .flat_map(|one| (0..one.rooms()).map(move |floor| lamp_in(one, floor)))
        .collect();

    // and the barn's loft, which `rooms` does not count because the barn is
    // one room open to its own eaves and the loft is a shelf in it
    out.extend(crate::barn::built(reaches).map(|one| crate::barn::loft_lamp(&one)));

    out
}

/// Where one building's lamp is.
///
/// **In the room you can be in.** It sat at 0.45 of the eaves in every
/// building, which in a cabin nine metres to its eaves is four metres up,
/// inside the filled block over the ground floor's ceiling: a light with
/// nothing making it, washing the one room you can stand in from above its
/// ceiling. In a cabin it is the fire in the hearth now. The barn has no
/// storey over it, so its lamp stays where it was and
/// [`crate::barn::lantern`] is built round it.
pub fn lamp_in(one: &Built, floor: usize) -> Vec3 {
    if one.kind == Kind::Chapel {
        crate::chapel::lamp(one)
    } else if one.open_to_the_roof() {
        one.at + Vec3::Y * (one.eaves * 0.45)
    } else if floor == 0 {
        crate::cabin::fire(one)
    } else {
        crate::cabin::candle(one, floor)
    }
}

/// How far to one side of a stop something set down at somebody's feet
/// stands. Spec 0080.
///
/// **Clear of the body and inside a stoop's reach.** A body is 0.9 across,
/// so anything nearer than about 0.45 is under a shoulder and never seen,
/// and an arm is 0.74 long, so anything much past this cannot be reached
/// from a stoop without a stride.
pub const SETS_DOWN: f32 = 0.52;

/// Which way somebody facing `facing` is looking.
///
/// **Written out three times before this.** `doors` and `fronts` each said
/// it and so did the sack in the wagon, which is three accounts of one
/// convention and the fault this file already names for the stair's foot.
pub fn looks(facing: f32) -> Vec3 {
    vec3(facing.sin(), 0.0, -facing.cos())
}

/// A point `how_far` to one side of somebody standing at `at` and facing
/// `facing`.
///
/// Forward is [`looks`], so across it is `(cos, 0, sin)`.
pub fn aside(at: Vec3, facing: f32, how_far: f32) -> Vec3 {
    vec3(
        at.x + facing.cos() * how_far,
        at.y,
        at.z + facing.sin() * how_far,
    )
}

/// Where somebody stands to use a thing: clear of it, facing it.
fn at_the(thing: Vec3, from: Vec3, clear: f32) -> (Vec3, f32) {
    let way = (from - thing).normalize_or_zero();
    let at = vec3(thing.x + way.x * clear, 0.0, thing.z + way.z * clear);

    // facing the thing, which is back down the way we came out
    (at, crate::people::facing(at, thing))
}

/// What the people here are doing, as a round apiece. Spec 0068, over spec
/// 0067's machinery.
///
/// **One errand each, and each one Jake's.** From a cabin to the cook fire,
/// from the wagons to the horses, from the well to a cabin, and one that
/// walks the length of the street, which is somebody going somewhere you are
/// not. Four rounds in a village of seven buildings is not a crowd, and a
/// crowd is not what this is: what makes a place read as lived in is that
/// something is always happening somewhere in it.
pub fn rounds(reaches: f32) -> Vec<Vec<crate::people::Stop>> {
    use crate::gesture::Errand;
    use crate::people::Stop;

    let middle = at(reaches);
    let fire = ring(reaches);
    let houses = built(reaches);
    let doors = doors(reaches);
    let carts = wagons(reaches);
    let rail_at = rail(reaches);
    let water = well(reaches);
    let stop = |at: Vec3, facing: f32, stays: f32| Stop {
        at,
        facing,
        stays,
        doing: Errand::Wait,
        carries: None,
        sits: None,
        puts_at: None,
        takes_at: None,
    };
    let doing = |at: Vec3, facing: f32, stays: f32, doing: Errand| Stop {
        at,
        facing,
        stays,
        doing,
        carries: None,
        sits: None,
        puts_at: None,
        takes_at: None,
    };
    // the same, leaving with something in hand. Spec 0073.
    let carrying =
        |at: Vec3, facing: f32, stays: f32, errand: Errand, carries: crate::people::Load| Stop {
            carries: Some(carries),
            ..doing(at, facing, stays, errand)
        };
    let before = |thing: Vec3, looks: Vec3, stays: f32| {
        let (at, facing) = at_the(thing, thing + looks * 4.0, CLEAR_OF);

        doing(at, facing, stays, Errand::Knock)
    };
    // the lane a round walks along, which is the middle of the street and
    // where nothing stands
    let lane = |x: f32| stop(vec3(x, 0.0, middle.z), 0.0, 0.0);

    vec![
        // **Cooking**: out of the south cabin nearest the common, to the
        // fire, and back. This is the errand Jake named first.
        {
            let (by_fire, at_fire) = at_the(fire, vec3(fire.x + 6.0, 0.0, fire.z), TENDS_FROM);
            // **Out past the cabin's own corner before turning for the
            // fire.** Walked straight, the leg from the doorstep cut the
            // south-west corner of the cabin it had just come out of, which
            // is what `tests::nobody_walks_through_anything` said twice:
            // once for cutting it and once for not cutting it far enough.
            // The corner is due south of where they end up, so the last
            // run is straight up a line nothing stands on.
            let round = stop(
                vec3(by_fire.x, 0.0, doors[5].0.z + doors[5].1.z * 4.0),
                0.0,
                0.0,
            );

            vec![
                before(doors[5].0, doors[5].1, 5.0),
                round,
                doing(by_fire, at_fire, 7.0, Errand::Stir),
                round,
            ]
        },
        // **Loading**: between the wagon at the east end and the horses at
        // the rail, which is the other errand he named.
        vec![
            {
                let (at, facing) = at_the(
                    carts[0].0,
                    carts[0].0 + vec3(0.0, 0.0, 4.0),
                    WAGON_WIDE * 0.5 + CLEAR_OF,
                );
                // **And what is in the wagon is feed for the horses.**
                // Jake, 2026-11-14. Spec 0073 left this stop empty-handed
                // because what a wagon holds is not a thing arithmetic can
                // answer, and this round has gone from a wagon to a rail
                // of horses carrying nothing since spec 0068.
                //
                // **The sack is in the bed up to the moment he has it.**
                // Spec 0084. Spec 0078 said a load that vanishes when a
                // foot leaves a stop is not a transfer and spec 0080 said
                // the same of the other end, and this was the one stop
                // neither converted: five and a half seconds of a
                // two-handed heave with nothing in it, and the feed
                // appearing as he walked off. It was in the picture before
                // it was in a test.
                //
                // Taken from the cart and not from the man, though he is
                // stood at it: a sack on a bed is in the bed's place, and
                // the day the wagons move this moves with them. He is
                // `CLEAR_OF` clear of the near side, so the bed starts
                // that far ahead of him and the sack sits a little into it.
                let bed = at + looks(facing) * (CLEAR_OF + WAGON_WIDE * 0.25) + Vec3::Y * WAGON_BED;

                Stop {
                    takes_at: Some(bed),
                    ..carrying(at, facing, 5.5, Errand::Lift, crate::people::Load::Feed)
                }
            },
            lane(rail_at.x - 2.0),
            // **Down at their feet before anybody is patted.** Spec 0078.
            // Two stops in one place, because a stop has one errand and
            // this is two things: you set the sack down, and then you see
            // to the horse. The sack goes a little short of the rail,
            // which is where a horse can reach it and nobody trips on it.
            {
                let (at, facing) =
                    at_the(rail_at, rail_at + vec3(0.0, 0.0, -4.0), RAIL_LONG * 0.36);

                Stop {
                    // most of the way to the rail and not half, because
                    // half is at their own feet: a body is 0.9 across and
                    // they stand `RAIL_LONG * 0.36` off it, so the sack
                    // went down under them and was never once visible
                    puts_at: Some(vec3(at.x, 0.0, at.z + (rail_at.z - at.z) * 0.82)),
                    ..doing(at, facing, 3.5, Errand::Stoop)
                }
            },
            {
                let (at, facing) =
                    at_the(rail_at, rail_at + vec3(0.0, 0.0, -4.0), RAIL_LONG * 0.36);
                doing(at, facing, 6.0, Errand::Tend)
            },
            lane(rail_at.x - 2.0),
        ],
        // **Water**: the well to the cabin across the street and back.
        //
        // **And the pail goes with them.** Spec 0073. `Draw` is a bucket
        // up a well hand over hand, so the thing at the end of it is not a
        // decision: they leave here holding it, carry it across the street
        // and stand at the door with it, and come back empty.
        //
        // **And it comes up off the ground.** Spec 0080. Hauling is both
        // hands on a rope and the pail lands at the wellhead, so what the
        // hand does next is bend and lift it: two stops at the wellhead,
        // because a stop has one errand and hauling and lifting are two.
        {
            let (at, facing) = at_the(
                water,
                water + vec3(0.0, 0.0, -4.0),
                WELL_WIDE * 0.5 + CLEAR_OF,
            );
            // **Beside them and not in front.** Spec 0079 put a sack
            // halfway to the thing the stop was at and found it under the
            // body; the other answer is to one side, where nothing of
            // theirs is over it and a stooping hand still reaches.
            let beside = aside(at, facing, SETS_DOWN);

            vec![
                doing(at, facing, 6.0, Errand::Draw),
                Stop {
                    takes_at: Some(beside),
                    ..carrying(at, facing, 2.5, Errand::Stoop, crate::people::Load::Pail)
                },
                lane(water.x + 1.0),
                before(doors[1].0, doors[1].1, 4.5),
                lane(water.x + 1.0),
            ]
        },
        // **And somebody walking the length of it**, barn end to the east
        // end and back, which is what makes the street a street rather than
        // three errands that happen to be near each other.
        vec![
            stop(
                vec3(
                    houses[6].at.x + houses[6].wide * 0.5 + CLEAR_OF * 2.0,
                    0.0,
                    middle.z,
                ),
                -std::f32::consts::FRAC_PI_2,
                4.0,
            ),
            lane(middle.x),
            stop(
                vec3(middle.x + STREET_LONG * 0.5 - 3.0, 0.0, middle.z),
                std::f32::consts::FRAC_PI_2,
                4.0,
            ),
            lane(middle.x),
        ],
    ]
}

/// How far below the ground a footing reaches.
///
/// Two metres, the same as `base::DEEP` and for the same reason: enough
/// that it is standing in the ground rather than resting on it, wherever
/// the ground happens to be.
pub const FOOTING: f32 = 2.0;

/// How far past its walls a building's own footing shows.
///
/// **Nothing at all, because a footing is not a plinth.** It was a third of
/// a metre, meant to read as a course of stone, and Jake flew over the
/// village at night and said it all looks terrible: what a proud footing
/// actually reads as is a bright kerb round a trough, with the street
/// sitting in it like a bath. The job here is to fill the hole the curve
/// leaves under a thing, and a hole that is filled is a hole nobody sees.
///
/// Kept as a number rather than deleted, since the width of what shows is
/// exactly the thing that was wrong and the next hand should be able to see
/// it was chosen.
pub const FOOTING_OUT: f32 = 0.0;

/// The ground this village stands on, once the world curves under it.
///
/// **Because a cluster is carried rigidly and the ground is not.**
/// `world::riding` says so and says what a base is for. This place is 81
/// metres from the middle of the world and 58 long, so laid tangent it
/// leaves its far corners in the air: measured on 2026-11-30, every one of
/// the seven buildings floated and the barn stood 2.98 metres clear at one
/// corner and 1.59 at the other. None was buried, which is the better of
/// the two ways to be wrong and is why nobody had seen it.
///
/// **A top and a skirt, the same pair the building has.** The top is this
/// village's own level ground across its whole footprint, which is what the
/// cabins and the street actually stand on. The skirt is `base::courses`,
/// written there once because the building is not the only cluster, falling
/// from the footprint's edge to the ground over `base::OUT`.
///
/// Measured out from this village's own middle and not from the world's,
/// since that is the spot it is carried from and so the plane the ground
/// falls away from.
///
/// All of it in the flat frame the village is built in. `rides` and
/// `carries` put it on the world, like everything else here.
pub fn footings(reaches: f32) -> Vec<Aabb> {
    let anchor = at(reaches);
    // Everything here is walked on or stood on: the buildings, the street
    // and the common round the fire. What is between them is grass, and
    // grass is the curved ground doing what it does.
    let stood: Vec<Aabb> = built(reaches)
        .iter()
        .map(|one| one.footprint())
        .chain([track(reaches), common(reaches)])
        .collect();

    stood
        .into_iter()
        .map(|on| {
            // how far the ground has fallen away under the middle of this
            // one, measured out from the spot the village is carried from
            let middle = on.center();
            let away = glam::vec2(middle.x - anchor.x, middle.z - anchor.z).length();
            let falls = crate::world::drops_over(away);

            Aabb::new(
                vec3(
                    on.min.x - FOOTING_OUT,
                    on.min.y.min(0.0) - falls - FOOTING,
                    on.min.z - FOOTING_OUT,
                ),
                vec3(
                    on.max.x + FOOTING_OUT,
                    on.min.y.min(0.0),
                    on.max.z + FOOTING_OUT,
                ),
            )
        })
        .collect()
}

/// What you cannot walk through out here.
/// **Read by tests and no longer by the game.** The walk takes
/// `solid_turned` below, since a village carried onto curved ground is a
/// cluster of leaning boxes. What is left wanting a flat reading is the
/// handful of tests that ask where this village roughly is, which is a
/// fair question about a floor plan and a wrong thing to walk on.
#[cfg(test)]
pub fn solid(reaches: f32) -> Vec<Aabb> {
    solid_turned(reaches)
        .iter()
        .map(|box_| box_.bounds())
        .collect()
}

/// The same, carried onto the ground as one rigid thing. Spec 0136, and
/// `rides` above for why a cluster moves together.
/// How fast you go up a ladder.
///
/// Half again under a walk, because a ladder is climbed hand over hand and
/// because the one in the barn is 2.9 long: at walking pace it goes by in
/// two thirds of a second and reads as being lifted rather than climbing.
pub const UP_A_LADDER: f32 = 2.2;

/// Up a ladder, if you have hold of one.
///
/// This runs before the walk and instead of it: inside a ladder's reach,
/// what you ask for towards the ladder is height rather than ground. See
/// [`crate::barn::ladder_hold`] for why the step cannot do it.
///
/// `None` means you are not on a ladder and the walk should have you, which
/// covers standing at the foot of one with nothing asked for: a ladder you
/// cannot let go of at the bottom is a post you are tied to.
pub fn on_a_ladder(reaches: f32, you: Vec3, wish: Vec3, dt: f32) -> Option<Vec3> {
    let (_, turn) = crate::world::riding(at(reaches));
    let back = turn.inverse();
    let one = crate::barn::built(reaches)?;
    let hold = crate::barn::ladder_hold(&one);
    let half = hold.reach.size() * 0.5;
    let here = back * (you - carries(reaches, hold.reach.center()));
    // and a hair of slack, because standing on the barn's floor puts your
    // feet exactly on the bottom of the reach. Seen once, from a body
    // placed behind the ladder, which came out a float's width under the
    // box that would have had it. No test holds this: which way that float
    // falls is not a thing a test can pin, which is the whole reason for
    // the slack rather than an argument against it.
    let slack = 1e-3;

    if here.x.abs() > half.x + slack
        || here.y.abs() > half.y + slack
        || here.z.abs() > half.z + slack
    {
        return None;
    }

    let lean = wish.dot(turn * hold.faces).clamp(-UP_A_LADDER, UP_A_LADDER);
    let past = here.dot(hold.faces) - hold.plane;

    // **Past the ladder is the loft and not the ladder.** The reach runs
    // over the loft's lip, because the last of a climb is a carry across
    // it, and below the boards that same ground is the loft's own floor
    // with the barn under it. Read as ladder, a body standing behind the
    // ladder and asked to go forward rose into the underside of the
    // boards, and one backing off the loft's edge went down through them:
    // Jake, from a clip, *trying the ladder from the other side is a jerky
    // experience*. Over the lip the ladder only carries you across it.
    if past > 0.0 {
        if here.y < hold.boards - crate::walk::RIDES {
            return None;
        }

        return Some(you + turn * hold.faces * (lean * dt));
    }

    if lean <= 0.0 && here.y <= -half.y + slack {
        return None;
    }

    let risen = (here.y + lean * dt).clamp(-half.y, half.y);

    // **Off the top as a carry and not as a walk.** At the head of a ladder
    // your feet are at the loft's level and your body is still a radius out
    // from its edge, so there is nothing under you to walk on until you are
    // over it: handed back to the walk here you fall off the ladder every
    // frame. The reach is clear above the boards, which
    // `barn::tests::the_head_of_the_ladder_is_clear` holds.
    if risen >= half.y - slack && lean > 0.0 {
        return Some(you + turn * hold.faces * (lean * dt));
    }

    Some(you + turn * Vec3::Y * (risen - here.y))
}

pub fn solid_turned(reaches: f32) -> Vec<blitzkit::collision::Obb> {
    let flat = solid_flat(reaches);
    let (_, turn) = crate::world::riding(at(reaches));

    flat.iter()
        .map(|box_| {
            blitzkit::collision::Obb::new(carries(reaches, box_.center()), turn, box_.size() * 0.5)
        })
        .collect()
}

pub(crate) fn solid_flat(reaches: f32) -> Vec<Aabb> {
    // **The slabs rather than the block**, per spec 0277: a doorway you
    // can walk through is a gap in the collider, not a gap in the picture.
    let mut out: Vec<Aabb> = built(reaches)
        .iter()
        .flat_map(|one| shell(one).into_iter().map(|(_, box_)| box_))
        .collect();

    // and the roofs over them, so a flight out of one stops at the tiles
    out.extend(built(reaches).iter().flat_map(roof_solid));

    // and what each of them stands on. See `footings`.
    out.extend(footings(reaches));

    // and what is in the barn. Spec 0278.
    if let Some(one) = crate::barn::built(reaches) {
        out.extend(crate::barn::solid(&one));
    }

    // and in the chapel. Spec 0285.
    if let Some(one) = crate::chapel::built(reaches) {
        out.extend(crate::chapel::solid(&one));
    }

    // and in the cabins, on every floor. Specs 0280 and 0282.
    for one in crate::cabin::built(reaches) {
        for floor in 0..one.rooms() {
            out.extend(crate::cabin::solid_at(&one, floor));
        }
    }

    out.push(Aabb::from_center_size(
        ring(reaches) + Vec3::Y * crate::walk::RIDES * 1.5,
        vec3(RING_WIDE, crate::walk::RIDES * 3.0, RING_WIDE),
    ));
    out.push(Aabb::from_center_size(
        well(reaches) + Vec3::Y * WELL_HIGH * 0.5,
        vec3(WELL_WIDE, WELL_HIGH, WELL_WIDE),
    ));
    out.push(trough(reaches));

    for (at, _) in wagons(reaches) {
        out.push(Aabb::from_center_size(
            at + Vec3::Y * (WAGON_BED + WAGON_SIDE) * 0.5,
            vec3(WAGON_LONG, WAGON_BED + WAGON_SIDE, WAGON_WIDE),
        ));
    }

    let one = rail(reaches);
    out.push(Aabb::from_center_size(
        one + Vec3::Y * RAIL_HIGH * 0.5,
        vec3(RAIL_LONG, RAIL_HIGH, RAIL_THICK * 2.0),
    ));

    for (from, to) in fences(reaches) {
        let middle = (from + to) * 0.5;
        out.push(Aabb::from_center_size(
            middle + Vec3::Y * FENCE_HIGH * 0.5,
            vec3((to.x - from.x).abs().max(0.1), FENCE_HIGH, 0.12),
        ));
    }

    out
}

#[cfg(test)]
mod tests {

    /// Jake, 2026-12-13, from a clip over one: *while in fly the roofs
    /// shouldn't be penetrable.*
    ///
    /// Flown straight down at a roof, from three metres over the ridge and
    /// at four places across the slope, a body never ends up under it.
    /// Controlled by leaving `roof_solid` out of the list, which drops
    /// every one of them through to the floor.
    ///
    /// **Over the tiles, and not merely above the eaves.** Above the eaves
    /// was the first thing written here and it holds with the roofs taken
    /// out, because what catches a body that has gone through the tiles is
    /// the ceiling slab, whose top is the eaves exactly. The roof's void
    /// is the whole of what was enterable and the whole of what Jake's
    /// clip is a picture of, so the line to hold is the slope itself.
    ///
    /// Pressed down on a slope a body slides, which is what a roof is for,
    /// and from the outer quarter it slides off the edge and falls down
    /// the outside of the wall. That is not flying through anything, so a
    /// body no longer over the building is not asked about.
    ///
    /// **In the flat frame and not on the globe.** The question is the
    /// roof's own shape; carrying it onto the ground first adds the whole
    /// of `riding` to an arithmetic error's possible causes and tells you
    /// nothing the flat answer does not.
    #[test]
    fn a_roof_cannot_be_flown_into() {
        use super::*;
        use blitzkit::collision::Obb;

        let reaches = 9.0;
        let solid: Vec<Obb> = solid_flat(reaches)
            .iter()
            .map(|box_| Obb::new(box_.center(), glam::Quat::IDENTITY, box_.size() * 0.5))
            .collect();

        for one in built(reaches) {
            for across in [0.2f32, 0.45, 0.7, 0.9] {
                let mut at = vec3(
                    one.at.x + one.wide * 0.5 * across,
                    one.at.y + one.ridge + 3.0,
                    one.at.z,
                );

                for _ in 0..180 {
                    at = crate::walk::flies(
                        at,
                        Vec3::NEG_Y * 6.0,
                        crate::RADIUS,
                        1.55,
                        1.0 / 60.0,
                        &solid,
                    );
                }

                let out = (at.x - one.at.x).abs() / (one.wide * 0.5);

                if out >= 1.0 {
                    continue;
                }

                let rise = one.ridge - one.eaves;
                let tiles = one.eaves + rise * (1.0 - out);

                assert!(
                    at.y + 1.55 > one.at.y + tiles - rise / crate::roof::STEPS as f32,
                    "flown down at {:?} across {} of the slope, a body's eye ended \
                     {:.2} up at {:.2} of the way out, with the tiles there at {:.2}",
                    one.kind,
                    across,
                    at.y + 1.55 - one.at.y,
                    out,
                    tiles
                );
            }
        }
    }

    /// Spec 0286: no skirting runs across a doorway.
    ///
    /// **A skirting is the one trim at the height a door is open at.** A
    /// window's foot is a metre up and a lancet's higher, so neither has
    /// ever been able to break one; a door reaches the floor, and the
    /// strip ran straight through the one you walk in at from spec 0280
    /// until this.
    ///
    /// The doorway is taken as the hole through the wall rather than as
    /// the leaf, since a door stands open out here and what you walk over
    /// is the opening.
    #[test]
    fn no_plate_runs_across_an_opening() {
        use super::*;

        // **The claim the plate makes by not cutting itself.** The
        // skirting has to be cut at a doorway and the plate says it does
        // not, a door's head being the better part of a metre below the
        // head of the wall. That is arithmetic and so it is checked here
        // rather than asserted in a comment.
        for one in built(9.0) {
            let holes: Vec<Aabb> = openings(&one)
                .into_iter()
                .map(|hole| {
                    let across = vec3(hole.looks.z.abs(), 0.0, hole.looks.x.abs());
                    let corner = across * hole.wide * 0.5 + hole.looks * WALL;
                    let (one, two) = (hole.middle - corner, hole.middle + corner);

                    Aabb::new(
                        vec3(one.x.min(two.x), hole.low, one.z.min(two.z)),
                        vec3(one.x.max(two.x), hole.high, one.z.max(two.z)),
                    )
                })
                .collect();

            for floor in 0..one.rooms() {
                for run in plate(&one, floor) {
                    for hole in &holes {
                        assert!(
                            !run.intersects(hole),
                            "a plate of {:?} at {:?} runs across an opening at {:?}",
                            one.kind,
                            run.center(),
                            hole.center()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_skirting_runs_across_a_doorway() {
        use super::*;

        for one in built(9.0) {
            let doors: Vec<Aabb> = openings(&one)
                .into_iter()
                .filter(|hole| hole.kind == Hole::Door)
                .map(|hole| {
                    let across = vec3(hole.looks.z.abs(), 0.0, hole.looks.x.abs());
                    let corner = across * hole.wide * 0.5 + hole.looks * WALL;

                    Aabb::new(
                        vec3(
                            (hole.middle - corner).x.min((hole.middle + corner).x),
                            hole.low,
                            (hole.middle - corner).z.min((hole.middle + corner).z),
                        ),
                        vec3(
                            (hole.middle - corner).x.max((hole.middle + corner).x),
                            hole.high,
                            (hole.middle - corner).z.max((hole.middle + corner).z),
                        ),
                    )
                })
                .collect();

            for floor in 0..one.rooms() {
                for board in skirting(&one, floor) {
                    for door in doors.iter().copied() {
                        let apart = board.min.x >= door.max.x
                            || board.max.x <= door.min.x
                            || board.min.y >= door.max.y
                            || board.max.y <= door.min.y
                            || board.min.z >= door.max.z
                            || board.max.z <= door.min.z;

                        assert!(
                            apart,
                            "a skirting of {:?} at {:?} runs across the doorway at {:?}",
                            one.kind, board, door
                        );
                    }
                }
            }
        }
    }

    /// Spec 0286: no joist runs across the stairwell.
    ///
    /// **Because the shell cut the lid and the joists come off the cut
    /// pieces**, which is the whole reason [`joists`] takes a piece rather
    /// than a building and a floor. Run across the building instead and
    /// every one of them crosses the hole you climb through, a hand under
    /// the boards, where your head goes.
    ///
    /// Also that a joist hangs below its lid rather than standing on it,
    /// since the two are a sign apart and the one that stands on it is
    /// invisible and still right in every other way.
    #[test]
    fn no_joist_runs_across_the_stairwell() {
        use super::*;

        for one in built(9.0) {
            // **The floor read back off the slab's own height**, since
            // `shell` hands out a part and a box and not which storey it
            // is the lid of, and a joist has to be checked against the
            // well in its own lid rather than against every well in the
            // house: the flights turn and turn about, so one storey's
            // well is over solid boards on the storey below.
            let lids: Vec<(usize, Aabb)> = shell(&one)
                .into_iter()
                .filter(|(part, _)| matches!(part, Part::Boards | Part::Ceiling))
                .map(|(_, slab)| {
                    let at = slab.min.y + WALL;
                    let floor = ((at - one.at.y) / one.ceiling()).round().max(0.0) as usize;

                    (floor, slab)
                })
                .collect();

            for (floor, slab) in lids {
                let well = crate::cabin::stairwell(&one, floor);

                for joist in joists(slab) {
                    assert!(
                        joist.min.y < slab.min.y && joist.max.y <= slab.max.y,
                        "a joist of {:?} at {:?} does not hang under it",
                        one.kind,
                        slab
                    );

                    if let Some(well) = well {
                        let apart = joist.min.x >= well.max.x
                            || joist.max.x <= well.min.x
                            || joist.min.z >= well.max.z
                            || joist.max.z <= well.min.z;

                        assert!(
                            apart,
                            "a joist at {:?} runs across the stairwell at {:?}",
                            joist, well
                        );
                    }
                }
            }
        }
    }

    /// Spec 0286: every patch of a slab lies in it, and together they fill
    /// it.
    ///
    /// **The patches are what is drawn and the slab is only the collider**,
    /// so a patch that falls short leaves a hole you can see the orchard
    /// through and one that runs over pokes out of the house. Neither shows
    /// in a walk, because nothing here touches where a body can go.
    ///
    /// Volume rather than the boxes themselves: patches that lie inside the
    /// slab and add up to its volume cannot overlap, since overlapping ones
    /// would have to leave as much of it uncovered.
    #[test]
    fn the_patches_of_a_slab_fill_it_and_no_more() {
        use super::*;

        let slabs = [
            // a floor, a wall the long way, a wall the short way, and one
            // too small to cut at all
            Aabb::new(vec3(-3.4, 0.0, 1.0), vec3(3.6, 0.3, 10.2)),
            Aabb::new(vec3(-3.4, 0.0, 1.0), vec3(-3.1, 2.9, 10.2)),
            Aabb::new(vec3(-3.4, 0.0, 1.0), vec3(3.6, 2.9, 1.3)),
            Aabb::new(vec3(0.0, 0.0, 0.0), vec3(0.4, 0.5, 0.2)),
        ];

        for slab in slabs.iter().copied() {
            for tile in [FLOOR_TILE, WALL_TILE] {
                let cut = patches(slab, tile);
                let room = |it: Aabb| {
                    let size = it.size();

                    size.x * size.y * size.z
                };
                let filled: f32 = cut.iter().copied().map(room).sum();

                assert!(!cut.is_empty(), "{:?} at {} cut into nothing", slab, tile);

                for patch in cut.iter().copied() {
                    assert!(
                        patch.min.cmpge(slab.min - 1e-4).all()
                            && patch.max.cmple(slab.max + 1e-4).all(),
                        "a patch of {:?} at {} runs out to {:?}",
                        slab,
                        tile,
                        patch
                    );
                }

                assert!(
                    (filled - room(slab)).abs() < room(slab) * 1e-4,
                    "{:?} at {} is {} of {} covered",
                    slab,
                    tile,
                    filled,
                    room(slab)
                );
            }
        }
    }

    /// Spec 0279: a room is closed all the way round its ceiling, except
    /// where the stair comes up through it.
    ///
    /// The walls stopped under the ceiling slab, which is inset so its own
    /// sides are buried, and that left a ring open all round the top of
    /// every room. In the barn, which is the one room open to its own
    /// eaves, you looked through it and out of the roof's open gable at the
    /// sky.
    ///
    /// **The stairwell is the one hole allowed**, and only where
    /// [`crate::cabin::stairwell`] says it is: spec 0282 cut it, and
    /// without naming it here this test is one that nothing can ever
    /// satisfy once there is a way upstairs.
    #[test]
    fn nothing_of_a_room_is_open_at_the_ceiling() {
        let reaches = 9.0;

        for one in built(reaches) {
            let shell = shell(&one);
            let walls = one.walls();
            let steps = 40;

            for floor in 0..one.rooms() {
                let at = one.at.y + (floor + 1) as f32 * one.ceiling() - WALL * 0.5;
                let well = crate::cabin::stairwell(&one, floor + 1);

                for down in 0..=steps {
                    for across in 0..=steps {
                        let point = vec3(
                            walls.min.x + walls.size().x * down as f32 / steps as f32,
                            at,
                            walls.min.z + walls.size().z * across as f32 / steps as f32,
                        );

                        if well.is_some_and(|well| well.contains_point(point)) {
                            continue;
                        }

                        assert!(
                            shell.iter().any(|(_, box_)| box_.contains_point(point)),
                            "{:?} is at the ceiling of floor {} of the building at \
                             {:?} and nothing is there",
                            point,
                            floor,
                            one.at
                        );
                    }
                }
            }
        }
    }

    /// Spec 0279: the barn's boards are cut at its doorway.
    #[test]
    fn nothing_is_laid_across_an_opening() {
        let reaches = 9.0;

        // **The opening and not its middle point.** Asked about one point
        // the test says nothing: the doorway's own point lies exactly on
        // the boards' inner face, and a hand higher or lower it falls in
        // the gap between two courses.
        let over = |a: &Aabb, b: &Aabb| {
            a.min.x < b.max.x - 0.01
                && a.max.x > b.min.x + 0.01
                && a.min.y < b.max.y - 0.01
                && a.max.y > b.min.y + 0.01
                && a.min.z < b.max.z - 0.01
                && a.max.z > b.min.z + 0.01
        };

        for one in built(reaches) {
            for hole in openings(&one) {
                let aside = sideways(hole.looks) * hole.wide;
                // through the wall and out past the boards on both faces,
                // because three different things are laid over this hole
                // and they stand at three different depths
                let through = hole.looks * (WALL + BOARD_OUT * 4.0);
                let box_ = Aabb::from_center_size(
                    vec3(hole.middle.x, (hole.low + hole.high) * 0.5, hole.middle.z),
                    (aside + through + Vec3::Y * (hole.high - hole.low)).abs(),
                );
                let laid = boarding(&one)
                    .into_iter()
                    .map(|(at, size, _, _)| Aabb::from_center_size(at, size))
                    .chain(stone_courses(&one))
                    .chain(
                        shell(&one)
                            .into_iter()
                            .filter_map(|(part, slab)| (part == Part::Wall).then_some(slab)),
                    );

                for thing in laid {
                    assert!(
                        !over(&thing, &box_),
                        "something at {:?} is laid across the {:?} of the \
                         building at {:?}, whose opening is {:?}",
                        thing.center(),
                        hole.kind,
                        one.at,
                        box_
                    );
                }
            }
        }
    }

    /// **A hole in a wall you can get through is a way out.** The door is
    /// one on purpose; a window is not, and two things hold it shut: it is
    /// 0.85 across where a body is 0.9, and its sill stands on the stone
    /// course a metre up, which is over the walk's own step.
    ///
    /// Both, and not either. Taken down to the floor on its own it still
    /// passed, because nothing 0.85 wide lets a body by; widened on its
    /// own it still passed, because the sill is too high to step onto.
    /// Broken together the body goes out and keeps going, and in the run
    /// that showed it ended fifty-three metres below the village, because
    /// outside the walls there is nothing under it.
    #[test]
    fn nobody_walks_out_through_a_window() {
        let reaches = 9.0;
        let solid = solid_flat(reaches);

        for one in built(reaches) {
            // **Every hole that is not a door**, which since spec 0285
            // means the chapel's lancets too. They are the one shape in
            // the village that could fail this: taller than a window by a
            // long way, and only held narrow and high-silled on purpose.
            let holes = openings(&one);
            // **And not one standing over a door.** This drives a body at
            // the hole's own place on the plan and asks whether it is
            // still indoors, which cannot tell a window it went out of
            // from the doorway underneath it. The chapel has its one
            // window over its door, where a chapel's goes, and walked at
            // it the body goes out of the door every time. The lancet
            // itself is held by
            // `crate::chapel::tests::no_lancet_is_a_way_out_of_the_chapel`.
            let over_a_door = |hole: &Opening| {
                holes.iter().any(|door| {
                    door.kind == Hole::Door
                        && door.looks.dot(hole.looks) > 0.5
                        && (door.along() - hole.along()).abs() < (door.wide + hole.wide) * 0.5
                })
            };

            for hole in holes
                .iter()
                .filter(|h| h.kind != Hole::Door && !over_a_door(h))
            {
                let inside = one.inside();
                let middle = inside.center();
                let from = vec3(middle.x, inside.min.y + 0.1, middle.z);
                let to = hole.middle + hole.looks * 3.0;
                let mut at = from;
                let mut falling = 0.0;

                for _ in 0..(8 * 60) {
                    let way = vec3(to.x - at.x, 0.0, to.z - at.z);
                    let wish = if way.length_squared() > 1e-4 {
                        way.normalize() * crate::SPEED
                    } else {
                        Vec3::ZERO
                    };
                    let (next, fell) = crate::walk::walk(
                        at,
                        wish,
                        falling,
                        crate::RADIUS,
                        1.0 / 60.0,
                        &solid,
                        true,
                    );

                    at = next;
                    falling = fell;
                }

                assert!(
                    inside.contains_point(vec3(at.x, inside.center().y, at.z)),
                    "walked at the window at {:?} of the building at {:?} and \
                     ended at {:?}, which is outside the room",
                    hole.middle,
                    one.at,
                    at,
                );
            }
        }
    }

    /// Spec 0278: no kerb is laid across a floor somebody stands on.
    ///
    /// The barn's end stood over one, and a course of stone ran across its
    /// floor to the far wall for as long as the village has existed.
    #[test]
    fn no_kerb_is_laid_inside_a_building() {
        let reaches = 9.0;
        let laid = kerbs(reaches);

        assert!(!laid.is_empty(), "the street has no kerbs at all");

        for one in built(reaches) {
            let walls = one.walls();

            for kerb in &laid {
                assert!(
                    kerb.min.x >= walls.max.x
                        || kerb.max.x <= walls.min.x
                        || kerb.min.z >= walls.max.z
                        || kerb.max.z <= walls.min.z,
                    "the kerb {:?} is laid through the building at {:?}, whose walls are {:?}",
                    kerb,
                    one.at,
                    walls
                );
            }
        }
    }

    /// Spec 0277: every building is walked into through its own door, and
    /// through nothing else.
    ///
    /// **Walked and not measured.** A doorway wide enough on paper is a
    /// doorway a body gets wedged in, and the arcade has had that twice:
    /// the pool's steps passed every rise and were one solid block. So this
    /// drives somebody from the street to the middle of the room with the
    /// game's own `walk`.
    ///
    /// The control is the back wall. A walk that only ever arrives proves
    /// the walls are not there.
    #[test]
    fn every_building_is_walked_into_through_its_door() {
        let reaches = 9.0;
        let solid = solid_flat(reaches);

        let walked = |from: Vec3, to: Vec3| {
            let step = 1.0 / 60.0;
            let mut at = from;
            let mut falling = 0.0;

            for _ in 0..(6.0 / step) as u32 {
                let way = vec3(to.x - at.x, 0.0, to.z - at.z);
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

            at
        };

        for one in built(reaches) {
            let inside = one.inside();
            let middle = vec3(inside.center().x, one.at.y + FLOOR_UP, inside.center().z);
            let looks = looks(one.faces);
            let door = doorway(&one);

            // **Half a metre over the feet**, because the ground between
            // the buildings is the globe's own curve and is in nothing this
            // test holds: somebody who walks off a footing falls for ever,
            // and their feet pass through the room on the way down.
            let in_it = |at: Vec3| inside.contains_point(at + Vec3::Y * 0.5);
            let (out, _) = out_and_across(&one, looks);
            // **Through the opening first and across the room after**, which
            // is what a person does. Aimed straight at the middle from
            // outside, the body walks diagonally into the front wall and
            // slides along it, and what the test then reports is a doorway
            // that does not open when the fault is that nobody aimed at it.
            let on_the_step = vec3(door.x, one.at.y + 0.5, door.z);
            let got = walked(
                walked(on_the_step + looks * 1.2, on_the_step - looks * 1.5),
                middle,
            );

            assert!(
                in_it(got),
                "walking in at the door of the building at {:?} ended at {:?}, and inside is {:?}",
                one.at,
                got,
                inside
            );

            // and the back of it, which is a wall. Started on the building's
            // own footing, so what stops it is the wall rather than the drop.
            let back = vec3(middle.x, one.at.y + 0.5, middle.z) - looks * (out * 0.5 + 0.4);
            let stopped = walked(back, middle);

            assert!(
                !in_it(stopped),
                "walking at the back wall of the building at {:?} ended inside it, at {:?}",
                one.at,
                stopped
            );
        }
    }

    /// Spec 0124: the street's own height field fits in `DEEP` and nearly
    /// fills it.
    ///
    /// **Both halves, because `DEEP` is one number answering two
    /// questions.** The bake squeezes the field into a byte of the bump
    /// map's alpha and the draw says what that byte is worth in metres, and
    /// those have to be the same number or the street reads deeper or
    /// shallower than it is cut. Too small and the crowns of the proudest
    /// stones are clipped flat; too large and the field uses a fraction of
    /// the byte it is read from.
    ///
    /// This is what holds `THICK` honest when Jake turns it: `DEEP` is
    /// reckoned off that constant and its wander rather than measured, so
    /// the sum has to keep up with whatever is added to `proud_at`.
    /// Spec 0291: the street a browser cuts is a sixteenth of the texels
    /// and still has stones in it.
    ///
    /// **Both the saving and the floor, because either alone is half the
    /// question.** A coarseness that did not divide the face evenly would
    /// round the two directions differently and the mips would stop
    /// halving to a pixel; one that went further than this would stop the
    /// setts being setts.
    ///
    /// Four texels to a stone each way is the floor, and a quarter is just
    /// over it: five and a half along and seven and a half across. An
    /// eighth fails this, which is its control, and a joint is already
    /// under a texel at a quarter. What carries the joints there is not
    /// the picture at all but spec 0144's relief, which is cut fifty eight
    /// millimetres deep against a texel of thirty five.
    #[test]
    fn a_browser_cuts_a_sixteenth_of_the_street_and_keeps_its_stones() {
        let coarse = COARSER_IN_A_BROWSER;

        assert_eq!(
            (FACE_WIDE % coarse, FACE_TALL % coarse),
            (0, 0),
            "{} by {} does not divide by {} evenly",
            FACE_WIDE,
            FACE_TALL,
            coarse
        );
        assert_eq!(
            (FACE_WIDE / coarse) * (FACE_TALL / coarse) * coarse * coarse,
            FACE_WIDE * FACE_TALL,
            "the saving is not what it is written to be"
        );

        let ground = track(9.0);
        let size = ground.size();
        let along = size.x / (FACE_WIDE / coarse) as f32;
        let across = size.z / (FACE_TALL / coarse) as f32;

        println!(
            "a browser's texel is {:.1} mm along and {:.1} across, against a \
             sett of {:.0} and a joint of {:.0}",
            along * 1000.0,
            across * 1000.0,
            SETT * 1000.0,
            JOINT * 1000.0
        );

        for (way, wide) in [("along", along), ("across", across)] {
            assert!(
                SETT / wide >= 4.0,
                "a browser gets {:.1} texels to a sett {}, which is not a \
                 street of stones any more",
                SETT / wide,
                way
            );
        }
    }

    #[test]
    fn the_street_fits_the_depth_it_says_it_has() {
        let ground = track(9.0);
        let (from, size) = (ground.min, ground.size());
        let middle = ground.center().z;

        // **Every rung and not the one it starts on.** The key walks the
        // whole ladder while Jake is standing on the street, so a rung that
        // does not fit is a rung he finds rather than this does.
        for thick in THICKS {
            let deep = deep_for(thick);
            let mut high = f32::MIN;

            for y in (0..face_tall()).step_by(11) {
                for x in (0..face_wide()).step_by(11) {
                    let along = from.x + (x as f32 + 0.5) / face_wide() as f32 * size.x;
                    let across = from.z + (y as f32 + 0.5) / face_tall() as f32 * size.z;

                    high = high.max(proud_at(along, across, middle, thick));
                }
            }

            println!(
                "at {:.3} thick the street stands {:.4} of {:.4}",
                thick, high, deep
            );
            assert!(
                high <= deep,
                "at {:.3} thick the street stands {:.4} proud where its depth says {:.4}, so \
                 the proudest stones are clipped flat in the bump map's alpha",
                thick,
                high,
                deep
            );
            assert!(
                high > deep * 0.75,
                "at {:.3} thick the street only reaches {:.4} of the {:.4} its depth says, so \
                 three quarters of the alpha the relief is read from is never used",
                thick,
                high,
                deep
            );
        }
    }

    /// Spec 0096: the track's face is worn where the wheels run, and the
    /// earth between comes back the colour it went in.
    ///
    /// **Both halves were faults, in that order.** The ruts were built as
    /// 116 slabs standing proud of the track, so each cast a shadow and the
    /// lines swung across the street as the sun went round; painted, they
    /// can instead land in the wrong place, because the texture and the
    /// wheels are two readings of one curve. And the first painting came
    /// out nearly black: `texture::FORMAT` is sRGB and the colour was
    /// written straight, so 0.235 was read back as 0.045.
    #[test]
    fn the_track_is_worn_where_the_wheels_run() {
        let reaches = 9.0;
        let ground = track(reaches);
        let face = face(reaches);
        let (from, size) = (ground.min, ground.size());

        let texel = |along: f32, across: f32| {
            let x = (((along - from.x) / size.x) * face_wide() as f32) as u32;
            let y = (((across - from.z) / size.z) * face_tall() as f32) as u32;
            let n = ((y.min(face_tall() - 1) * face_wide() + x.min(face_wide() - 1)) * 4) as usize;
            let level = face.levels.first().expect("a base level");

            level.pixels[n]
        };
        let texel_blue = |along: f32, across: f32| {
            let x = (((along - from.x) / size.x) * face_wide() as f32) as u32;
            let y = (((across - from.z) / size.z) * face_tall() as f32) as u32;
            let n =
                ((y.min(face_tall() - 1) * face_wide() + x.min(face_wide() - 1)) * 4 + 2) as usize;
            let level = face.levels.first().expect("a base level");

            level.pixels[n]
        };

        // a quarter, a half and three quarters of the way down it
        for share in [0.15f32, 0.35, 0.55] {
            let along = from.x + size.x * share;

            // **Averaged over a stride and not read off one texel.** The
            // street was one flat colour when this was written, so one
            // texel answered for it. Spec 0124 gave every stone its own
            // grey and a dark joint round it, so a single texel on the rut
            // can land on a stone while the one beside it lands in a joint,
            // and the rut reads lighter than the street it is worn into.
            // and the line is followed as it wanders, rather than held at
            // one z while the walk goes on without it
            //
            // **And off the stones, not off whatever the step lands on.**
            // The claim is about the stone the wheels run on. A joint is
            // darker than either answer and there are a lot of them, so a
            // walk that counts them is reading joint density as much as
            // wear: both sides came back within four of each other, on a
            // street where the rut's own colour is five eighths of the
            // sett's.
            let steps = 160;
            let mean = |off: &dyn Fn(f32) -> f32| {
                let (mut total, mut seen) = (0u32, 0u32);

                for n in 0..steps {
                    let a = along + n as f32 * SETT * 0.5;
                    let across = off(a);

                    if sett_at(a, across, ground.center().z).near < SETT * 0.2 {
                        continue;
                    }

                    total += texel(a, across) as u32;
                    seen += 1;
                }

                assert!(
                    seen > 12,
                    "only {} of {} steps found a stone, where an eighth of the street is more \
                     than a quarter of a sett from a joint",
                    seen,
                    steps
                );

                total as f32 / seen as f32
            };

            for side in [-1.0f32, 1.0] {
                // beside the line rather than at the street's middle: the
                // claim is that the stone the wheels run on is darker than
                // the stone next to it, and the middle of the street is a
                // different question
                let on = mean(&|a| ground.center().z + rut_runs(side, a));
                let off = mean(&|a| ground.center().z + rut_runs(side, a) + RUT_WIDE * 2.0);

                assert!(
                    on < off,
                    "at {:.1} along, the {} rut reads {:.0} against the street at {:.0}",
                    along,
                    if side < 0.0 { "near" } else { "far" },
                    on,
                    off
                );
            }
        }

        // and what is between them is paving, read back through the sRGB
        // the sampler will undo.
        //
        // **By its hue and not by its brightness.** This asked for
        // `VILLAGE_EARTH` exactly, which was right while the street was one
        // flat colour, and spec 0123 paved it: a sett is its own tenth
        // either side of `VILLAGE_SETT`, the joints are darker and the band
        // between the two is every value in between, so no brightness is
        // the right answer any more. The earth and the joint are within a
        // thousandth of each other in red, which is what made the first
        // try of this fail: what tells them apart is that earth is warm and
        // stone is not.
        let linear = |texel: u8| {
            let one = texel as f32 / 255.0;

            if one <= 0.040_45 {
                one / 12.92
            } else {
                ((one + 0.055) / 1.055).powf(2.4)
            }
        };
        let warmth = |colour: glam::Vec4| colour.z / colour.x;

        // **Over a stretch of it and not off one texel.** A colony of
        // lichen or a joint filled with moss is a texel the right colour
        // for what it is and the wrong one for this question, and spec
        // 0124 put enough of both on the street that a single sample lands
        // on one: the street read 1.05 blue to red where a sett reads
        // 0.91. A metre of it averaged is what the claim was always about.
        for share in [0.2f32, 0.4, 0.6, 0.8] {
            let along = from.x + size.x * share;
            let step = size.x / face_wide() as f32;
            let (mut red, mut blue) = (0.0f32, 0.0f32);

            for n in 0..64 {
                let a = along + n as f32 * step;

                red += linear(texel(a, ground.center().z));
                blue += linear(texel_blue(a, ground.center().z));
            }

            let mine = blue / red;

            assert!(
                mine > warmth(crate::aim::VILLAGE_EARTH) + 0.1,
                "the street reads {:.2} blue to red at {:.1} along, and the earth it was paved \
                 over reads {:.2}",
                mine,
                along,
                warmth(crate::aim::VILLAGE_EARTH)
            );
            assert!(
                (mine - warmth(crate::aim::VILLAGE_SETT)).abs() < 0.12,
                "the street reads {:.2} blue to red at {:.1} along, where a sett reads {:.2}",
                mine,
                along,
                warmth(crate::aim::VILLAGE_SETT)
            );
        }
    }

    /// Spec 0125: the street's shape is in a normal map, it leans the way
    /// the stone it is on falls, and it is written as numbers rather than
    /// as a colour.
    ///
    /// **The last of those three is the one that cannot be seen.** A bump
    /// map put through `encoded` still looks like a bump map and still
    /// bends every draw on the street, by the wrong amount and in a way no
    /// picture names: a flat texel's 128 encodes to 188, so the middle of
    /// every stone leans a quarter turn off the surface it is on. The check
    /// for it is the flat half of this test, which is why the bound there
    /// is tight.
    #[test]
    fn the_street_leans_at_its_joints_and_lies_flat_on_its_stones() {
        let reaches = 9.0;
        let ground = track(reaches);
        let map = bumps(reaches, THICKS[THICK_RUNG]);
        let (from, size) = (ground.min, ground.size());
        let level = map.levels.first().expect("a base level");

        assert_eq!(
            (map.width(), map.height()),
            (face_wide(), face_tall()),
            "the shape and the colour are read off one set of texture \
             coordinates, so they have to be the same size"
        );

        // nothing on the street leans into the ground it is laid on
        let under = level
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|texel| texel[2] < 128)
            .count();
        assert_eq!(
            under, 0,
            "{} texels of the street lean into the earth",
            under
        );

        let world = |x: usize, y: usize| {
            (
                from.x + (x as f32 + 0.5) / face_wide() as f32 * size.x,
                from.z + (y as f32 + 0.5) / face_tall() as f32 * size.z,
            )
        };
        let lean = |x: usize, y: usize| {
            let n = (y * face_wide() as usize + x) * 4;

            (
                level.pixels[n] as f32 - 128.0,
                level.pixels[n + 1] as f32 - 128.0,
            )
        };

        let (mut flattest, mut keenest) = (0.0f32, 0.0f32);
        let (mut stones, mut joints, mut steep) = (0, 0, 0);

        // **Every fourth row of the street and not three of them.** Three
        // rows is a thousand-odd stone texels, and what this counts is
        // rare enough that three rows cannot tell a scatter from a line.
        for y in (4..face_tall() as usize - 4).step_by(4) {
            for x in 1..face_wide() as usize - 1 {
                let (along, across) = world(x, y);
                let near = sett_at(along, across, ground.center().z).near;
                let (du, dv) = lean(x, y);
                let most = du.abs().max(dv.abs());

                if near >= SETT * 0.3 {
                    // The middle of a stone, where the dome is all there
                    // is. Three tenths and not a half: `sett_at` answers
                    // with the nearer of two edges and the one round the
                    // arc is counted at three quarters, so the furthest
                    // from an edge anywhere on this street can be is
                    // 0.075 and a half of a sett is unreachable.
                    stones += 1;
                    flattest = flattest.max(most);

                    if most > 40.0 {
                        steep += 1;
                    }
                } else if near < JOINT * 0.3 {
                    // and the bottom of a joint, where the wall is
                    joints += 1;
                    keenest = keenest.max(most);
                }
            }
        }

        assert!(
            stones > 100 && joints > 100,
            "{} stone texels and {} joint ones is not enough of either to be reading the street",
            stones,
            joints
        );
        // **How many of them lean, and not how much the worst one does.**
        // The worst texel on the street was the measure while a stone's
        // top was a dome and nothing else. A stone carries its own angle,
        // its own pitting and its own moss now, and those add up to a
        // smooth spread with a tail: half the street is over a tenth of
        // the way to this bar and the worst texel on it sits just under
        // the bar, with nothing wrong anywhere. Read as a maximum that is
        // a fail, and the fail says nothing about where or whether it is
        // one place or a hundred thousand.
        //
        // What this is for is a crease: a seam running through the middles
        // of stones rather than between them, which is a connected line
        // across or along the street and so is thousands of texels at the
        // bar rather than a scatter of tens. Both of the creases this
        // caught in a day were over a tenth of the street. A twentieth of
        // one per cent is a hundred times the scatter and a hundredth of a
        // crease.
        println!(
            "the street: {} stone texels, {} of them leaning over 40, worst {:.0}",
            stones, steep, flattest
        );
        assert!(
            (steep as f32) < stones as f32 * 0.0005,
            "{} of {} stone texels lean over 40 out of 128, which is {:.3}% of the street and \
             not the scatter a stone's own angle and pitting make: a crease runs through the \
             middles of stones somewhere",
            steep,
            stones,
            steep as f32 / stones as f32 * 100.0
        );
        assert!(
            keenest > 60.0,
            "the keenest joint in the street leans {:.0} out of 128, where a wall of {} over a \
             joint of {} is worth eighty: a street the sun cannot find the joints in",
            keenest,
            THICKS[THICK_RUNG],
            JOINT
        );

        // **And each joint wall leans up out of the joint.** The sign the
        // other way round lights every joint as a ridge, which is a street
        // of raised lines rather than of set stones and reads at a glance
        // as the same street. Read on a radius out of a fan's own middle,
        // at the angular middle of a stone, where the radial joint cannot
        // be the nearer edge: what the gradient has left in it is the ring
        // wall alone, and the inner and outer walls of one stone must lean
        // opposite ways.
        //
        // The angle is not along either axis, so a street whose red and
        // green were swapped fails this as well.
        //
        // **The fan and the angle are both asked for rather than worked
        // out.** The middles wander and the stones of one fan are not the
        // size of another's, so there is no arithmetic left to repeat
        // here: `fan_at` says where a real one is and `sett_at` says which
        // way round it is the middle of a stone.
        let middle = ground.center().z;
        // **A fan that still owns its outer rings.** Every fan is a whole
        // disc and the rows in front are laid over it, so plenty of them
        // keep only their keystone and ring 0 and there is no wall out at
        // ring 2 to read. Walk the street until one of them does.
        let one = (0..240)
            .map(|n| fan_at(ground.center().x + n as f32 * 0.3, 0.0))
            .find(|one| {
                [1.0f32, 2.0].iter().all(|ring| {
                    let out = one.sett * (1.0 + ring);
                    let mine = one.cell.0 * 37.0 + one.cell.1;

                    (0..240).any(|n| {
                        let turn = n as f32 / 240.0 * std::f32::consts::TAU;
                        let at = sett_at(
                            one.at.0 + turn.cos() * out,
                            one.at.1 + middle + turn.sin() * out,
                            middle,
                        );

                        at.id.0 == mine && at.near > one.sett * 0.3
                    })
                })
            })
            .expect("a fan on this street that still shows its first two rings");
        let (centre, sett) = ((one.at.0, one.at.1 + middle), one.sett);
        let mut walls = 0;

        for ring in [1.0f32, 2.0] {
            let inner = sett * 0.5 + ring * sett;
            let out = inner + sett * 0.5;
            let mine = one.cell.0 * 37.0 + one.cell.1;
            // **Only where this fan still owns the ground.** A fan is a
            // whole disc and the rows in front are laid over it, so a
            // point on its ring 2 can belong to a fan a row nearer. Read
            // there, the wall being measured is somebody else's and points
            // whichever way that fan's rings run: the first build of this
            // read an inner wall as 29 the wrong way.
            let near = |turn: f32| {
                let at = sett_at(
                    centre.0 + turn.cos() * out,
                    centre.1 + turn.sin() * out,
                    middle,
                );

                match at.id.0 == mine {
                    true => at.near,
                    false => -1.0,
                }
            };
            // the way round where this ring is furthest from a joint,
            // which is the middle of one of its stones
            let turn = (1..400)
                .map(|n| (n as f32 / 400.0) * std::f32::consts::TAU)
                .max_by(|a, b| near(*a).total_cmp(&near(*b)))
                .expect("a way round the ring");
            let stood = near(turn);

            assert!(
                stood > sett * 0.3,
                "the best this fan does anywhere round ring {} is {:.3} from a joint, so \
                 there is no stone out there to read a wall off",
                ring,
                stood
            );

            for (reach, sense) in [
                (inner + JOINT * 0.5, -1.0f32),
                (inner + sett - JOINT * 0.5, 1.0),
            ] {
                let (cos, sin) = (turn.cos(), turn.sin());
                let (along, across) = (centre.0 + cos * reach, centre.1 + sin * reach);
                let x = ((along - from.x) / size.x * face_wide() as f32) as usize;
                let y = ((across - from.z) / size.z * face_tall() as f32) as usize;
                let (du, dv) = lean(x, y);
                // how far the lean points out along the radius it was read
                // on, which is the whole claim in one number
                let outward = (du * cos + dv * sin) * sense;

                walls += 1;
                assert!(
                    outward > 8.0,
                    "the {} wall of ring {} at {:.2} radians leans {:.0} {:.0}, which is \
                     {:.0} up out of its own joint",
                    match sense < 0.0 {
                        true => "inner",
                        false => "outer",
                    },
                    ring,
                    turn,
                    du,
                    dv,
                    outward
                );
            }
        }

        assert_eq!(
            walls, 4,
            "{} joint walls is not the two faces of each of two stones",
            walls
        );
    }
    use super::*;

    const REACHES: f32 = 20.0;

    /// Spec 0407: no part of anybody in the village is inside anything.
    ///
    /// **Jake, 2026-12-31:** *no part of any figure should ever cross
    /// a surface like that, flat rule. not just this clip.* The same
    /// question the steading's own
    /// `valhalla::tests::no_part_of_anybody_is_inside_anything` asks,
    /// of the other set of rounds. The ground out here is one plane,
    /// so what this reaches that the steading's does not is the
    /// furniture: the well, the wagon, the rail, the troughs and the
    /// walls every round walks between.
    #[test]
    fn no_part_of_anybody_is_inside_anything() {
        let solid = solid(REACHES);
        let rounds = rounds(REACHES);
        let mut worst = (
            0.0f32,
            0usize,
            "",
            Vec3::ZERO,
            Aabb::new(Vec3::ZERO, Vec3::ZERO),
        );

        for (n, round) in rounds.iter().enumerate() {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(i, stop)| {
                    stop.stays
                        + stop.at.distance(round[(i + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();
            let steps = (whole / 0.25).ceil() as usize;

            for step in 0..steps {
                let since = whole * step as f32 / steps as f32;
                let mut doings: Vec<crate::people::Doing> = rounds
                    .iter()
                    .enumerate()
                    .map(|(i, one)| crate::people::doing(one, since + i as f32 * 5.7))
                    .collect();
                let mut where_they_are: Vec<Vec3> = doings.iter().map(|doing| doing.at).collect();

                crate::people::apart(&mut where_they_are);

                let doing = &mut doings[n];
                doing.at = where_they_are[n];

                // the draw numbers the village's builds on from the
                // steading's three, per `Look::Guest`
                let shade = n + 3;
                let build = crate::people::built(shade);
                let stance = crate::gesture::stance_of(
                    shade,
                    doing.walked,
                    doing.stopped,
                    doing.seated,
                    doing.holding,
                );
                let rise = match (doing.walked, doing.seated) {
                    (_, Some(seat)) => crate::people::sat_at(&build, seat, &stance),
                    (Some(walked), _) => {
                        (crate::people::hips(walked) - crate::people::LEG_TALL) * build.tall
                            + stance.rise
                    }
                    _ => stance.rise,
                };
                let facing = doing.facing + stance.turn;
                let side = vec3(facing.cos(), 0.0, facing.sin());
                let ahead = vec3(facing.sin(), 0.0, -facing.cos());

                for (on, what) in crate::people::skin(&build, &stance, doing.walked, rise) {
                    let at = doing.at + side * on.x + Vec3::Y * on.y - ahead * on.z;

                    for one in solid.iter() {
                        if !(at.cmpge(one.min).all() && at.cmple(one.max).all()) {
                            continue;
                        }

                        let into = (one.max - at).min(at - one.min).min_element();

                        if into > worst.0 {
                            worst = (into, n, what, at, *one);
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 < 0.001,
            "round {} has {} {:.4} inside {:?} at {:?}",
            worst.1,
            worst.2,
            worst.0,
            worst.4,
            worst.3
        );
    }

    /// Spec 0123: no two that stand together take the same render.
    ///
    /// **Next to each other is the street's own width.** Two fronts facing
    /// across it stand ten apart, two in a row stand four to five and a
    /// half, and the gap left for the common is fourteen, so the one number
    /// already written down separates the pairs somebody reads as a pair
    /// from the two ends of a village. It catches the barn against the
    /// cabin nearest it as well, which is a pair the eye does put together.
    #[test]
    fn no_two_neighbours_are_the_same_colour() {
        let houses = built(REACHES);
        let apart = |one: &Built, two: &Built| {
            let (a, b) = (one.footprint(), two.footprint());
            let along = (b.min.x - a.max.x).max(a.min.x - b.max.x).max(0.0);
            let across = (b.min.z - a.max.z).max(a.min.z - b.max.z).max(0.0);

            along.max(across)
        };

        for (n, one) in houses.iter().enumerate() {
            // **Every one of them has a neighbour**, which is what makes
            // the rule above worth stating: a palette with a colour each
            // passes any test that reaches no pairs.
            let mut neighbours = 0;

            for (m, two) in houses.iter().enumerate() {
                if n == m || apart(one, two) > STREET_WIDE {
                    continue;
                }

                neighbours += 1;

                assert_ne!(
                    rendered(one),
                    rendered(two),
                    "two buildings {:.1} apart are rendered alike, at {:?} and {:?}",
                    apart(one, two),
                    one.at,
                    two.at
                );
            }

            assert!(
                neighbours > 0,
                "the building at {:?} stands next to nothing",
                one.at
            );
        }
    }

    /// Spec 0123: the street has something to be a street between.
    ///
    /// **Three storeys to the eaves is what makes it one.** They stood 2.4
    /// to 2.8, which is one storey, and ten metres of street between
    /// one-storey buildings is a frontier main street because that is what
    /// it is. `storeys` is also what lays the window rows, so a front under
    /// three carries two rows and reads as the cabin it used to be.
    ///
    /// **The barn and the chapel are not among them.** Neither fronts the
    /// street: the barn closes the west end from beyond it and the chapel
    /// stands back off the north side. Both are one volume open to their
    /// own roof, so `storeys` says nothing about either.
    #[test]
    fn the_street_has_something_to_be_a_street_between() {
        let fronts: Vec<Built> = built(REACHES)
            .into_iter()
            .filter(|one| one.kind == Kind::Cabin)
            .collect();

        assert!(
            fronts.len() >= 4,
            "{} rendered fronts is not a street",
            fronts.len()
        );

        for one in &fronts {
            assert!(
                storeys(one) >= 3,
                "the front at {:?} is {} storeys to its eaves of {}",
                one.at,
                storeys(one),
                one.eaves
            );
        }
    }

    /// Spec 0071. The one thing a staged shot can get wrong that nobody
    /// notices until it is published: a camera pointing somewhere else.
    #[test]
    fn the_staged_shot_looks_down_the_street() {
        let (stand, yaw, pitch) = posed(REACHES);
        let around = around(REACHES);

        assert!(
            stand.x > around.min.x
                && stand.x < around.max.x
                && stand.z > around.min.z
                && stand.z < around.max.z,
            "the shot stands at {:?}, which is outside the village",
            stand
        );

        // the street runs east and west, and this looks west along it, so
        // the way ahead is nearly all -x. Yaw nought faces -z and grows
        // toward +x, so west is -pi/2.
        let ahead = vec3(yaw.sin(), 0.0, -yaw.cos());

        assert!(
            ahead.x < -0.9,
            "the shot looks {:?}, which is not down the street",
            ahead
        );

        // and a little under the eye rather than at the sky or at its own
        // feet
        assert!(
            (-0.1..0.0).contains(&pitch),
            "the shot is pitched {:.3}, which is not a look along a street",
            pitch
        );
    }

    /// Spec 0071. The first three takes of this were the middle of the
    /// night, so the hour is worth a test of its own.
    ///
    /// **Asked of the garden rather than of the number.** A range written
    /// round a constant is checked by the compiler and proves nothing; what
    /// this wants to know is whether the sun is up at that hour, which only
    /// the thing that moves the sun can say.
    #[test]
    fn the_shot_is_taken_in_daylight() {
        let shot = crate::sky::when(SHOT_AT);

        assert!(
            crate::sky::sun_up(shot) > 0.5,
            "the sun stands at {:.2} at the hour of the shot, which is not \
             a street anybody can see",
            crate::sky::sun_up(shot)
        );

        // and the five seconds the photographer runs for have to leave it
        // there, which is the whole of why `SHOT_DAY` exists: at
        // `sky::DAY` those five seconds are a quarter of a day.
        let drawn = crate::sky::when(SHOT_AT + 5.0 / SHOT_DAY);

        assert!(
            crate::sky::sun_up(drawn) > 0.5,
            "the sun has fallen to {:.2} by the time the picture is drawn",
            crate::sky::sun_up(drawn)
        );
    }

    /// Spec 0068: a roof is pieces, and two courses do not line up.
    ///
    /// **Which is a look, so this holds the two things under it.** A course
    /// in one piece has no vertical joint anywhere in it, and that is a
    /// sawn board however many you stack; courses that line up are a seam
    /// running up the pitch. Jake, 2026-11-13: make the village roofs read
    /// as shingle, not planks.
    ///
    /// Where the pieces fall is `roofing::coursed`'s own business and its
    /// own tests. What this holds is that `shingling` asks for them and hands
    /// it the course it is on.
    #[test]
    fn a_roof_is_pieces_and_two_courses_do_not_line_up() {
        for one in built(REACHES) {
            // one pitch of it, since both carry the same courses at the
            // same heights and merging them says nothing
            let mut courses: Vec<(f32, Vec<f32>)> = Vec::new();

            for (at, _, _, _) in shingling(&one).into_iter().filter(|one| one.2 < 0.0) {
                match courses.iter_mut().find(|(up, _)| (up - at.y).abs() < 1e-3) {
                    Some((_, along)) => along.push(at.z),
                    None => courses.push((at.y, vec![at.z])),
                }
            }

            courses.sort_by(|a, b| a.0.total_cmp(&b.0));

            for (_, along) in courses.iter() {
                assert!(
                    along.len() > 1,
                    "a course of a {:.1} by {:.1} roof is one piece across the whole of it",
                    one.wide,
                    one.long
                );
            }

            for pair in courses.windows(2) {
                assert!(
                    pair[0].1.len() != pair[1].1.len()
                        || pair[0]
                            .1
                            .iter()
                            .zip(pair[1].1.iter())
                            .any(|(under, over)| (under - over).abs() > 1e-3),
                    "two courses next to each other have their pieces in the same places"
                );
            }
        }
    }

    /// Spec 0068: the courses lap, so there is no hole up the pitch.
    ///
    /// **Because the gap was taken both ways.** One number said how far a
    /// piece stood from its neighbour across the slope, which is a joint,
    /// and how far a course stood from the one above it, which is a hole:
    /// the water's own way down the roof had a SHINGLE_GAP gap in it every course,
    /// and a shingle is SHINGLE_OUT thick, so each one showed all four of its edges with
    /// the dark pitch in the trench between. Jake, 2026-12-15: *these roofs
    /// all look broken.*
    ///
    /// Asked of the laying rather than of the constant, because what
    /// decides it is the course's length against the course's spacing and
    /// either can move. `roofing::worst_gap_up_the_pitch` does the
    /// measuring for both roofs, two copies of it being two copies that
    /// drift.
    #[test]
    fn the_courses_lap_rather_than_leave_a_hole() {
        for one in built(REACHES) {
            let worst = crate::roofing::worst_gap_up_the_pitch(&shingling(&one));

            assert!(
                worst < -1e-3,
                "a roof leaves {:.3} of its pitch open between two courses, \
                 which is a hole the way the water runs",
                worst
            );
        }
    }

    /// Spec 0068: a course lies on the face of its pitch, not inside it.
    ///
    /// **Because the course and the pitch were written in two places.**
    /// The pitch's thickness lived where it was drawn and the courses came
    /// off the pitch's middle line, so every shingle on every roof was
    /// buried in the slab it was laid on and the roofs read as two smooth
    /// planes. Nothing in either file was wrong on its own.
    #[test]
    fn every_course_stands_proud_of_its_pitch() {
        for one in built(REACHES) {
            let slope = ((one.ridge - one.eaves) / (one.wide * 0.5)).atan();

            for (at, size, lean, _) in shingling(&one) {
                // which pitch it is on, which its own lean says
                let side = if lean < 0.0 { 1.0f32 } else { -1.0 };
                let eaves = vec3(one.at.x + side * one.wide * 0.5, one.at.y + one.eaves, 0.0);
                let normal = vec3(side * slope.sin(), slope.cos(), 0.0);
                let off = (vec3(at.x, at.y, 0.0) - eaves).dot(normal);

                assert!(
                    off - size.y * 0.5 >= PITCH_DEEP * 0.5 - 1e-3,
                    "a course's underside is {:.3} off the pitch's middle and the pitch is {:.3} thick",
                    off - size.y * 0.5,
                    PITCH_DEEP
                );
                assert!(
                    off + size.y * 0.5 >= PITCH_DEEP * 0.5 + SHINGLE_OUT - 1e-3,
                    "a course stands {:.3} proud of the pitch's face",
                    off + size.y * 0.5 - PITCH_DEEP * 0.5
                );
            }
        }
    }

    /// Spec 0068: there is a clear way down the street.
    ///
    /// **A lane through it and not an empty rectangle.** The street is the
    /// one thing here everybody uses and a village you have to pick your
    /// way through is a yard, but a well and a trough standing against the
    /// fronts are what a street has in it. What has to hold is that a
    /// wagon can go from one end to the other, which is `WAGON_WIDE` and
    /// a body either side.
    #[test]
    fn the_street_is_clear() {
        let middle = at(REACHES);
        let body = crate::RADIUS * 2.0;
        let lane = Aabb::from_center_size(
            middle + Vec3::Y * 1.0,
            vec3(STREET_LONG - 2.0, 2.0, WAGON_WIDE + body * 2.0),
        );

        for one in solid(REACHES) {
            assert!(
                !lane.intersects(&one),
                "something stands in the street: {:?} to {:?}",
                one.min,
                one.max
            );
        }
    }

    /// Spec 0068: no two buildings share ground.
    #[test]
    fn no_two_buildings_overlap() {
        let houses = built(REACHES);

        for (n, one) in houses.iter().enumerate() {
            for two in houses.iter().skip(n + 1) {
                assert!(
                    !one.footprint().intersects(&two.footprint()),
                    "two buildings share ground at {:?} and {:?}",
                    one.at,
                    two.at
                );
            }
        }
    }

    /// Spec 0068: it stands clear of everything else out there.
    ///
    /// **The garden, the bridge and the field's own stone.** Each of those
    /// was put where it is by its own spec and none of them knows this
    /// place exists, so the clearance is this file's to keep.
    #[test]
    fn it_stands_clear_of_everything_else() {
        let box_ = around(REACHES);
        let trail = {
            let mut trail = crate::trail::Trail::new();
            for one in crate::trail::Asked::every() {
                trail.gave(*one);
            }
            trail
        };

        for one in crate::bridge::solid(REACHES, crate::bridge::reach(&trail), &trail) {
            assert!(
                !box_.intersects(&one),
                "the bridge runs through the village at {:?}",
                one.min
            );
        }

        let garden = crate::garden::at(REACHES);
        let half = crate::garden::half();

        assert!(
            box_.max.x < garden.x - half.x,
            "the village reaches the garden: {} against {}",
            box_.max.x,
            garden.x - half.x
        );
    }

    /// Spec 0068: nobody on a round walks through anything.
    ///
    /// **Walked rather than measured**, as spec 0067's is at the steading
    /// and for the reason this repo keeps relearning: a stop that is clear
    /// and the stop after it that is clear say nothing about the cabin
    /// between them.
    #[test]
    fn nobody_walks_through_anything() {
        let solid = solid(REACHES);
        let body = vec3(
            crate::RADIUS * 2.0,
            crate::people::TALL,
            crate::RADIUS * 2.0,
        );

        for (n, round) in rounds(REACHES).into_iter().enumerate() {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(i, stop)| {
                    stop.stays
                        + stop.at.distance(round[(i + 1) % round.len()].at) / crate::people::PACE
                })
                .sum();
            let steps = (whole / 0.15).ceil() as usize;

            for step in 0..steps {
                let doing = crate::people::doing(&round, whole * step as f32 / steps as f32);
                let stands =
                    Aabb::from_center_size(doing.at + Vec3::Y * crate::people::TALL * 0.5, body);

                for one in solid.iter() {
                    assert!(
                        !stands.intersects(one),
                        "round {} is inside {:?} to {:?} at {:?}",
                        n,
                        one.min,
                        one.max,
                        doing.at
                    );
                }
            }
        }
    }

    /// Spec 0079: the feed gets from the wagon to the horses and is put
    /// down where one of them could reach it.
    ///
    /// **Where it lands is the half that can go wrong.** Half way from the
    /// stop to the rail is under the body that carried it: somebody stands
    /// `RAIL_LONG * 0.36` off the rail and is 0.9 across, so the sack was
    /// at their own feet and never once showed.
    #[test]
    fn the_feed_gets_from_the_wagon_to_the_horses() {
        let rail_at = rail(REACHES);
        let carts = wagons(REACHES);
        let round = &rounds(REACHES)[1];
        let mut at_the_wagon = false;
        let mut laid = None;
        let mut held = false;

        for step in 0..6_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);
            let holding = doing.holding == Some(crate::people::Load::Feed);

            if holding {
                at_the_wagon |= doing.at.distance(carts[0].0) < 5.0;
            }

            // **The step it leaves his hands, and not every step it is on
            // the ground.** Spec 0084 gave the wagon stop a `takes_at`, so
            // `left` now says "lying here" at both ends of the errand
            // rather than only after one: read as it was, this took the
            // sack waiting in the wagon bed for the sack laid at the rail
            // and measured nine metres. What this is after is the moment
            // the carrier lets go, which is the step after one he was
            // holding it on.
            if let Some(put) = doing.left {
                if held {
                    laid = Some((put, doing.at));
                }
            }

            held = holding;
        }

        assert!(at_the_wagon, "the feed is never picked up at the wagon");

        let Some(((load, where_), stood)) = laid else {
            panic!("the feed is never put down");
        };

        assert_eq!(
            load,
            crate::people::Load::Feed,
            "something else is put down"
        );
        // **Within a head's reach of the rail**, which is the whole of
        // where it should be: half way from the stop to the rail is a
        // sack at the carrier's own feet, and that measures a metre from
        // the rail and a metre from them, so a looser bound passes it.
        let to_rail = where_.distance(vec3(rail_at.x, where_.y, rail_at.z));
        let to_them = where_.distance(vec3(stood.x, where_.y, stood.z));

        assert!(
            to_rail < 0.5,
            "the feed is laid {:.2} from the rail and {:.2} from the person, \
             which is nearer them than the horses",
            to_rail,
            to_them
        );
    }

    /// Spec 0073: the pail leaves the well and comes back without it.
    ///
    /// **Asked of the round rather than of the stop that sets it**, because
    /// what this wants to know is whether anybody in this village is ever
    /// seen carrying anything, and a field set on a struct is not that.
    #[test]
    fn the_pail_leaves_the_well_and_comes_back_empty() {
        let water = well(REACHES);
        let round = &rounds(REACHES)[2];
        let mut carried = 0;
        let mut empty = 0;
        let mut furthest: f32 = 0.0;

        for step in 0..4_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);

            if doing.holding == Some(crate::people::Load::Pail) {
                carried += 1;
                furthest = furthest.max(doing.at.distance(water));
            } else {
                empty += 1;
            }
        }

        assert!(carried > 0, "nobody ever carries the pail");
        assert!(empty > 0, "the pail is never put down");
        assert!(
            furthest > 6.0,
            "the pail never gets more than {:.1} metres from the well, so it \
             is not being taken anywhere",
            furthest
        );
    }

    /// Spec 0080: and it comes up off the wellhead rather than out of a
    /// hand.
    ///
    /// **Where it lies is the half of this a test can see.** That the hand
    /// closes on it is `people::tests::a_load_comes_up_off_the_ground`'s;
    /// what this one is for is that the place it lies is beside the body
    /// and not under it, which is the mistake spec 0079 made and which no
    /// amount of correct timing fixes.
    #[test]
    fn the_pail_comes_up_off_the_wellhead() {
        let water = well(REACHES);
        let round = &rounds(REACHES)[2];
        let mut lay: Option<Vec3> = None;
        let mut stood = Vec3::ZERO;

        for step in 0..4_000 {
            let doing = crate::people::doing(round, step as f32 * 0.05);

            if let Some((load, where_)) = doing.left {
                assert_eq!(
                    load,
                    crate::people::Load::Pail,
                    "something other than the pail is on the ground"
                );
                lay = Some(where_);
                stood = doing.at;
            }
        }

        let lay = lay.expect("the pail is never on the ground at all");
        let aside = lay.distance(stood);

        assert!(
            aside > crate::RADIUS,
            "the pail stands {:.2} metres from the feet of the person who \
             lifts it, and a body is {:.2} across, so it is under them",
            aside,
            crate::RADIUS * 2.0
        );
        assert!(
            aside < crate::people::ARM_REACH,
            "the pail stands {:.2} metres away, which is past a reach of {:.2}",
            aside,
            crate::people::ARM_REACH
        );
        assert!(
            lay.distance(water) < WELL_WIDE * 0.5 + CLEAR_OF + SETS_DOWN,
            "the pail is lifted {:.2} metres from the well, which is not a \
             wellhead",
            lay.distance(water)
        );
        assert_eq!(lay.y, 0.0, "the pail is lying off the ground");
    }

    /// Spec 0084: and the feed is in the wagon up to the moment he has it.
    ///
    /// **The wellhead's test one errand along, asking a different thing.**
    /// That one asks whether the pail is beside the body rather than under
    /// it, because a pail on the ground is somewhere a stoop can reach and
    /// the mistake worth guarding is putting it where nobody can see it.
    /// A sack in a wagon has a height as well as a place, and a sack on the
    /// ground beside a wagon is not what is in a wagon.
    ///
    /// **It does not ask whether he can reach it, and that is not an
    /// oversight.** `CLEAR_OF` stands everybody 1.6 metres clear of the
    /// thing their errand is at, and an arm is `people::ARM_TALL`, 0.74. So
    /// nobody in this street touches what they work at: the drawer at the
    /// well hauls a rope that is not there either. Asserting a reach here
    /// would be asserting against the convention rather than against this
    /// change.
    ///
    /// **Nor whether it is in front of him**, which was written and taken
    /// out: the wagon is what he faces, so anything inside its footprint is
    /// ahead of him by construction and the assertion could not fail. Its
    /// negative control failed on the footprint instead, which is how it
    /// was caught.
    ///
    /// Found by walking the rounds rather than by naming one. The wellhead's
    /// test says `rounds(REACHES)[2]`, and the day an errand is added before
    /// it that index is a different person.
    #[test]
    fn the_feed_is_in_the_wagon_until_it_is_lifted() {
        let cart = wagons(REACHES)[0].0;
        let mut lay: Option<Vec3> = None;

        for round in rounds(REACHES).iter() {
            for step in 0..4_000 {
                let doing = crate::people::doing(round, step as f32 * 0.05);

                if let Some((crate::people::Load::Feed, where_)) = doing.left {
                    lay = Some(where_);
                }
            }
        }

        let lay = lay.expect("the feed is never lying anywhere at all");

        assert!(
            (lay.y - WAGON_BED).abs() < 1e-4,
            "the feed lies at {:.2} and a wagon's bed is at {:.2}, so it is \
             not in the wagon",
            lay.y,
            WAGON_BED
        );

        let across = vec3(lay.x - cart.x, 0.0, lay.z - cart.z).length();

        assert!(
            across < WAGON_LONG * 0.5,
            "the feed lies {:.2} metres from the middle of a wagon {:.2} \
             long, so it is beside one rather than in one",
            across,
            WAGON_LONG
        );
    }

    /// Spec 0067: and being moved out of each other does not move anybody
    /// into a wall.
    ///
    /// **The push has no idea what is around it.** `people::apart` moves two
    /// people along the line between them and knows nothing else, so the
    /// thing to ask is not whether it is careful but whether it ever lands
    /// anybody somewhere solid. Ten minutes of every round, nudged, against
    /// the same boxes the walk above is held to.
    #[test]
    fn being_moved_apart_never_puts_anybody_in_a_wall() {
        let solid = solid(REACHES);
        let rounds = rounds(REACHES);
        let body = vec3(
            crate::RADIUS * 2.0,
            crate::people::TALL,
            crate::RADIUS * 2.0,
        );

        for step in 0..12_000 {
            let since = step as f32 * 0.05;
            let mut here: Vec<Vec3> = rounds
                .iter()
                .enumerate()
                .map(|(n, round)| crate::people::doing(round, since + n as f32 * 5.7).at)
                .collect();

            crate::people::apart(&mut here);

            for (n, at) in here.iter().enumerate() {
                let stands =
                    Aabb::from_center_size(*at + Vec3::Y * crate::people::TALL * 0.5, body);

                for one in solid.iter() {
                    assert!(
                        !stands.intersects(one),
                        "round {} is pushed inside {:?} to {:?} at {:.1} seconds",
                        n,
                        one.min,
                        one.max,
                        since
                    );
                }
            }
        }
    }

    /// Spec 0068: you can walk in from the garden and out again.
    ///
    /// **With the game's own `walk`**, because the baths' steps had four
    /// legal rises and were one solid block. A village you can see and
    /// cannot get into is scenery.
    #[test]
    fn you_can_walk_into_it() {
        let mut solid = solid(REACHES);
        solid.push(crate::field::ground(at(REACHES)));

        let middle = at(REACHES);
        let from = vec3(middle.x + STREET_LONG * 0.5 + 6.0, 1.0, middle.z);
        let to = vec3(middle.x - 10.0, 0.0, middle.z);
        let (mut body, mut falling) = (from, 0.0);

        // walked at the game's own step, dropped in from above rather than
        // placed, because a point on the ground can be inside the furniture
        for _ in 0..1_200 {
            let way = (to - body) * vec3(1.0, 0.0, 1.0);
            let wish = if way.length() < 1.0 {
                Vec3::ZERO
            } else {
                way.normalize() * crate::SPEED
            };

            (body, falling) =
                crate::walk::walk(body, wish, falling, crate::RADIUS, 1.0 / 60.0, &solid, true);
        }

        assert!(
            (body - to).length() < 2.5,
            "walking in from the east stopped at {:?}, short of {:?}",
            body,
            to
        );
    }

    /// Spec 0068: no tree grows inside it.
    /// Spec 0086: and there is a way there, with nothing growing across it.
    ///
    /// **The field's own trees and not just the predicate.** The sibling
    /// below asks `shades` at a grid of points, which says what the rule
    /// answers and not what the field does with it. This one walks the
    /// cells the run crosses and asks `field::trees` and `field::cover`
    /// what they actually put there, because the fault being fixed was a
    /// stand of birch standing exactly where the rule now says it may not:
    /// a rule nothing consults reads the same as no rule.
    #[test]
    fn nothing_grows_across_the_way_to_the_village() {
        let pad = crate::field::Pad::of(&crate::room::Room::of(crate::games()));
        let (from, to) = path_runs(REACHES);

        // it leaves the gap and meets the ruts where they run out, which
        // is what makes it one way of getting here
        let (a, b) = crate::field::way(REACHES);
        let gap = vec3(crate::field::starts(REACHES), 0.0, (a + b) * 0.5);
        let middle = at(REACHES);

        assert!(
            from.distance(gap) < PATH_OFF + 0.01,
            "the way there starts {:.1} metres from the gap",
            from.distance(gap)
        );
        assert!(
            (to.x - (middle.x + (STREET_LONG + 14.0) * 0.5)).abs() < 0.01
                && (to.z - middle.z).abs() < 0.01,
            "the way there ends at {:?}, which is not where the ruts run out",
            to
        );

        // every cell the run passes through, which is what the field is
        // asked for a cell at a time
        let cell = crate::field::CELL;
        let mut stood = 0;

        for n in 0..=120 {
            // the line that is walked and not the line between its ends,
            // which spec 0126 bowed three and a half metres apart
            let on = path_at(REACHES, n as f32 / 120.0);
            let (i, j) = ((on.x / cell).round() as i32, (on.z / cell).round() as i32);

            for about in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let at = (i + about.0, j + about.1);

                // **A tree and a tuft are kept off two different things.**
                // The trees honour the sightline, which is what spec 0086
                // wore this run for. Ground cover honours the footprint,
                // since spec 0127: kept off the sightline it left a mown
                // verge three metres wide either side, and the one thing
                // that could break the grit's edge was the one thing not
                // allowed near it.
                for one in crate::field::trees(REACHES, at) {
                    stood += 1;

                    assert!(
                        !along_the_path(REACHES, one.at),
                        "a tree grows at {:?}, which is in the view down the \
                         way to the village",
                        one.at
                    );
                }

                for one in crate::field::cover(REACHES, &pad, at) {
                    stood += 1;

                    assert!(
                        !on_the_way(REACHES, one.at),
                        "something grows at {:?}, which is on the way to the \
                         village and not beside it",
                        one.at
                    );
                }
            }
        }

        // and the sweep found things to check, or it says nothing at all
        assert!(
            stood > 100,
            "only {} things stand anywhere near the run, so this sweep is \
             not looking at the field it thinks it is",
            stood
        );

        // and the far side of the field is not on it
        assert!(!along_the_path(REACHES, to + vec3(0.0, 0.0, -60.0)));
    }

    /// Spec 0126: the way there is a curve, and it leans toward the place
    /// it goes to.
    #[test]
    fn the_way_there_bends_toward_the_village() {
        let (from, to) = path_runs(REACHES);

        // both ends are still the ends: the gap is a hole in a wall and the
        // far end is where the ruts run out, so the bow has to come back to
        // them
        for (on, end) in [(0.0f32, from), (1.0, to)] {
            let at = path_at(REACHES, on);

            assert!(
                at.distance(end) < 0.01,
                "at {} the way there is {:?} and not {:?}",
                on,
                at,
                end
            );
        }

        // and the middle of it stands well off the line between them, which
        // is the whole of what Jake asked for: a tenth of a metre of wander
        // over fifty is a surveyed road
        let straight = (from + to) * 0.5;
        let bowed = path_at(REACHES, 0.5);
        let off = bowed.distance(straight);

        assert!(
            off > 3.0,
            "the middle of the way there is {:.2} off the straight line, \
             which reads as straight",
            off
        );

        // toward the village and not away from it, because `PATH_CLEAR`
        // keeps the view open by lying near the sightline
        let middle = at(REACHES);

        assert!(
            bowed.distance(middle) < straight.distance(middle),
            "the bow leans away from the village: {:.1} against {:.1}",
            bowed.distance(middle),
            straight.distance(middle)
        );

        // and it goes there without a corner in it or a step back
        let walk: Vec<Vec3> = (0..=PATH_STEPS)
            .map(|n| path_at(REACHES, n as f32 / PATH_STEPS as f32))
            .collect();

        for (n, three) in walk.windows(3).enumerate() {
            let (one, two) = (three[1] - three[0], three[2] - three[1]);
            let turn = one.normalize().dot(two.normalize()).clamp(-1.0, 1.0).acos();

            assert!(
                turn < 0.09,
                "the way there turns {:.1} degrees at step {}, which is a \
                 corner and not a bend",
                turn.to_degrees(),
                n
            );
            assert!(
                two.dot(to - from) > 0.0,
                "the way there doubles back at step {}",
                n
            );
        }
    }

    /// Spec 0126: and it is one ribbon rather than a row of boxes.
    ///
    /// **With one gap in it since spec 0295**, where the brook's channel
    /// is and the plank bridge carries the walk instead. One, and in one
    /// place: a ribbon cut in two places has a stretch of gravel standing
    /// alone in the water, and the thing that would do that is
    /// `brook::along_it` picking a different share of the run for two
    /// steps that are forty centimetres apart.
    #[test]
    fn the_ribbon_lies_face_up_with_no_notch_in_it() {
        let mesh = path_mesh(REACHES);

        assert_eq!(mesh.vertices.len(), (PATH_STEPS + 1) * 2);

        let cut: Vec<usize> = (0..PATH_STEPS)
            .filter(|n| {
                let here = *n as f32 / PATH_STEPS as f32;
                let next = ((*n + 1) as f32 / PATH_STEPS as f32).min(1.0);

                crate::brook::inside(REACHES, path_at(REACHES, here), 0.0)
                    || crate::brook::inside(REACHES, path_at(REACHES, next), 0.0)
            })
            .collect();

        assert!(!cut.is_empty(), "the way there is not cut at all");
        assert_eq!(
            cut.last().unwrap() - cut.first().unwrap() + 1,
            cut.len(),
            "the gravel is cut at steps {:?}, which is more than one gap",
            cut
        );
        assert_eq!(mesh.indices.len(), (PATH_STEPS - cut.len()) * 6);

        // **Every triangle faces up.** Wound the other way they are culled
        // and the path is not drawn at all, which is the one fault here
        // that a picture would show as nothing rather than as something
        // wrong.
        for (n, triangle) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
            let corner = |at: u32| {
                let one = mesh.vertices[at as usize].position;

                vec3(one[0], one[1], one[2])
            };
            let (a, b, c) = (
                corner(triangle[0]),
                corner(triangle[1]),
                corner(triangle[2]),
            );
            let up = (b - a).cross(c - a);

            assert!(
                up.y > 0.0,
                "triangle {} faces {:?}, which is away from the sky",
                n,
                up.normalize_or_zero()
            );
        }

        // the two sides are the two sides, each about a half width off the
        // middle of the line, and neither of them a ruled edge
        let mut widths = Vec::new();
        let mut walked = 0.0f32;
        let mut last = path_at(REACHES, 0.0);

        for n in 0..=PATH_STEPS {
            let on = n as f32 / PATH_STEPS as f32;
            let middle = path_at(REACHES, on);
            let (left, right) = (&mesh.vertices[n * 2], &mesh.vertices[n * 2 + 1]);

            walked += middle.distance(last);
            last = middle;

            // v is the path edge to edge, which is what lets the grit know
            // where the edges of it are
            assert_eq!((left.uv[1], right.uv[1]), (0.0, 1.0));
            // and u is the metres walked, in tiles of them
            assert!(
                (left.uv[0] - walked / PATH_TILE).abs() < 0.01,
                "at step {} the grit has run {:.2} tiles and the walk {:.2}",
                n,
                left.uv[0],
                walked / PATH_TILE
            );

            let across = vec3(
                right.position[0] - left.position[0],
                0.0,
                right.position[2] - left.position[2],
            );

            widths.push(across.length());
        }

        let (narrow, wide) = widths
            .iter()
            .fold((f32::MAX, 0.0f32), |(a, b), one| (a.min(*one), b.max(*one)));

        assert!(
            narrow > PATH_WIDE * 0.7 && wide < PATH_WIDE * 1.4,
            "the way there runs from {:.2} to {:.2} wide",
            narrow,
            wide
        );
        assert!(
            wide - narrow > 0.1,
            "both edges of the way there are ruled lines: {:.2} to {:.2}",
            narrow,
            wide
        );
    }

    /// Spec 0126: the grit is a direction and not a colour, and it is a tile
    /// rather than a picture with a border.
    #[test]
    fn the_grit_tiles_without_a_seam_and_leans_out_of_the_earth() {
        let map = grit_bumps();
        let many = GRIT_TEXELS as usize;

        assert_eq!((map.width(), map.height()), (GRIT_TEXELS, GRIT_TEXELS));

        let texel = &map.levels[0].pixels;
        let blue = |x: usize, y: usize| texel[(y * many + x) * 4 + 2];
        let lean = |x: usize, y: usize| {
            let n = (y * many + x) * 4;

            (texel[n] as f32 - 128.0).hypot(texel[n + 1] as f32 - 128.0)
        };

        // nothing leans into the ground it is laid on
        for y in 0..many {
            for x in 0..many {
                assert!(
                    blue(x, y) >= 128,
                    "the grit at {} {} leans into the earth at {}",
                    x,
                    y,
                    blue(x, y)
                );
            }
        }

        // **And the earth between the chips lies flat**, which is also the
        // check that this was not written as a colour: put through sRGB a
        // flat texel is 188 rather than 128 and the whole tile tips a
        // quarter turn off the path
        let flattest = (0..many)
            .flat_map(|y| (0..many).map(move |x| (x, y)))
            .map(|(x, y)| lean(x, y))
            .fold(f32::MAX, f32::min);

        assert!(
            flattest < 8.0,
            "the flattest texel in the grit leans {:.0} out of 128, so none \
             of it is lying down",
            flattest
        );

        // and the chips themselves have sides on them
        let keenest = (0..many)
            .flat_map(|y| (0..many).map(move |x| (x, y)))
            .map(|(x, y)| lean(x, y))
            .fold(0.0f32, f32::max);

        assert!(
            keenest > 25.0,
            "the keenest slope in the grit is {:.0} out of 128, which is not \
             a stone",
            keenest
        );

        // **And the chips cross the border.** The tile is repeated down the
        // path, so a chip sown near one edge has to come in at the other
        // one. Dropped instead, each border loses the chips sown on the far
        // side of it and the way there wears a bare line across it every
        // 1.1 metres.
        //
        // Read off the two outermost columns, which hold 0.76 of the tile's
        // own mean as this is written and 0.53 with the wrap taken out. The
        // first of those is not 1.0 because twelve hundred chips thrown at
        // a tile clump, and a single column of it runs from 0.72 to 1.36 of
        // the mean wherever you read it: this separates the two cases and
        // is not a measure of anything on its own.
        //
        // The two borders the wear above does not touch, since it thins the
        // other two on purpose and one mean cannot tell the two reasons
        // apart.
        let (high, _) = grit_field();
        let mean = |of: Vec<f32>| of.iter().sum::<f32>() / of.len() as f32;
        let all = mean(high.clone());
        let border = mean(
            (0..many)
                .flat_map(|y| [0usize, 1, many - 2, many - 1].map(|x| high[y * many + x]))
                .collect(),
        );

        assert!(
            border > all * 0.65,
            "the grit stands {:.4} high at the tile's two side borders and \
             {:.4} across the whole of it, so its chips stop at the edge",
            border,
            all
        );
    }

    /// Spec 0126: and what the field keeps clear is the line that is
    /// walked.
    #[test]
    fn the_keep_out_follows_the_curve() {
        let (from, to) = path_runs(REACHES);
        let straight = (from + to) * 0.5;
        let bowed = path_at(REACHES, 0.5);

        assert!(
            along_the_path(REACHES, bowed),
            "the middle of the way there is not on the way there"
        );

        // **The far side of the straight line.** It is as far from the line
        // between the ends as the path itself is, and nearly seven metres
        // from the path: measured to the straight one, as this was until
        // spec 0126 bowed the line, a tree could stand here.
        let other = straight + (straight - bowed);

        assert!(
            !along_the_path(REACHES, other),
            "a tree may not grow at {:?}, which is {:.1} metres off the way \
             there and {:.1} off the line between its ends",
            other,
            other.distance(bowed),
            other.distance(straight)
        );
    }

    /// Spec 0127: and the field grows up to the edge of it.
    #[test]
    fn the_grass_comes_over_the_edge_of_the_way_there() {
        let pad = crate::field::Pad::of(&crate::room::Room::of(crate::games()));
        // the middle of the path is the path, and a step off it is not
        let middle = path_at(REACHES, 0.5);
        let (_, across) = path_heads(REACHES, 0.5);

        assert!(
            on_the_way(REACHES, middle),
            "the middle of the way there is not on it"
        );
        assert!(
            !on_the_way(REACHES, middle + across * (PATH_WIDE * 0.5 + 0.2)),
            "a hand's breadth past the edge is still counted as the path"
        );

        // **And the thing that was actually wrong.** Kept off the
        // sightline, ground cover stopped three metres short of the grit on
        // both sides and the edge had nothing to break it. So this counts
        // what stands near enough to do so, which is the number the change
        // was made for: a yes or no about the path itself would pass just
        // as well with the verge back.
        let cell = crate::field::CELL;
        let mut near = 0;
        let mut nearest: Option<f32> = None;

        for n in 0..=120 {
            let on = path_at(REACHES, n as f32 / 120.0);
            let (i, j) = ((on.x / cell).round() as i32, (on.z / cell).round() as i32);

            for about in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                for one in crate::field::cover(REACHES, &pad, (i + about.0, j + about.1)) {
                    let Some(off) = beside_the_way(REACHES, one.at) else {
                        continue;
                    };

                    nearest = Some(nearest.map_or(off, |was: f32| was.min(off)));

                    if off < 0.3 {
                        near += 1;
                    }
                }
            }
        }

        assert!(
            near > 20,
            "only {} things the field sows stand within a third of a metre \
             of the way there, and the nearest of anything it sows is {}: \
             the grit ends at a line with a verge beside it",
            near,
            nearest.map_or(
                "nothing within four metres at all".to_string(),
                |off| format!("{off:.2} off its edge")
            )
        );
    }

    #[test]
    fn nothing_is_sown_in_the_village() {
        let box_ = around(REACHES);

        for n in 0..40 {
            for m in 0..40 {
                let at = vec3(
                    box_.min.x + (box_.max.x - box_.min.x) * n as f32 / 39.0,
                    0.0,
                    box_.min.z + (box_.max.z - box_.min.z) * m as f32 / 39.0,
                );

                assert!(shades(REACHES, at), "a tree may grow at {:?}", at);
            }
        }

        // and the far side of the field is not shaded, or this says nothing
        assert!(!shades(REACHES, vec3(box_.min.x - 60.0, 0.0, box_.min.z)));
    }
}

#[cfg(test)]
mod boarded {
    use super::*;

    /// Spec 0415: no board's back lies in the plane of the wall it is
    /// nailed to.
    ///
    /// **The specific relationship and not the general rule.** Two boxes
    /// overlapping is fine and this building does it everywhere; what is
    /// never allowed is two *drawn* faces in one plane, and a list of
    /// boxes cannot say which faces are drawn. This knows: a board's
    /// back is drawn unless it is inside the wall, and the wall's outer
    /// face is drawn unless a board is over it.
    #[test]
    fn a_board_is_nailed_into_the_wall_and_not_onto_it() {
        for one in built(20.0) {
            let walls = one.walls();

            for (at, size, _, _) in boarding(&one) {
                let board = Aabb::from_center_size(at, size);
                // the axis it is laid on is the thin one
                let (into, wall_at, board_at) = match size.x < size.z {
                    true if at.x > one.at.x => ("+x", walls.max.x, board.min.x),
                    true => ("-x", walls.min.x, board.max.x),
                    false if at.z > one.at.z => ("+z", walls.max.z, board.min.z),
                    false => ("-z", walls.min.z, board.max.z),
                };

                assert!(
                    (wall_at - board_at).abs() > BOARD_BURIED * 0.5,
                    "{:?}: a board on the {} face has its back at {:.4}, and the wall's own face is at {:.4}",
                    one.kind,
                    into,
                    board_at,
                    wall_at
                );
            }
        }
    }

    /// Spec 0415: and the face you see has not moved.
    ///
    /// **Because the fix is allowed to change nothing but the fault.**
    /// Burying a board by moving it inwards would have taken the siding
    /// four centimetres into every wall of the village, which is a
    /// different building.
    #[test]
    fn the_face_a_board_shows_stands_where_it_always_did() {
        for one in built(20.0) {
            let walls = one.walls();

            for (at, size, _, _) in boarding(&one) {
                let board = Aabb::from_center_size(at, size);
                let (out, proud) = match size.x < size.z {
                    true if at.x > one.at.x => ("+x", board.max.x - walls.max.x),
                    true => ("-x", walls.min.x - board.min.x),
                    false if at.z > one.at.z => ("+z", board.max.z - walls.max.z),
                    false => ("-z", walls.min.z - board.min.z),
                };

                assert!(
                    (proud - BOARD_OUT).abs() < 1e-4,
                    "{:?}: a board on the {} face stands {:.4} proud, against {:.4}",
                    one.kind,
                    out,
                    proud,
                    BOARD_OUT
                );
            }
        }
    }
}
