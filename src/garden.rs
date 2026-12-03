//! The garden off the entrance: gravel, trees, stone lanterns and a koi pond.
//! See `specs/0010-a-garden-off-the-entrance.md`.
//!
//! Everything here is laid out from the hall's own numbers rather than from
//! constants of its own, because the one thing that has gone wrong in every
//! room of this building is two pieces of code saying where something is.

use blitzkit::collision::Aabb;
use glam::{vec2, vec3, Vec2, Vec3};

use crate::room::{CABINET, NOOK_DEEP, NOOK_SPAN, THICK, WALL};

/// How far the garden cuts back behind the left wall, and how far it runs.
///
/// Sixteen by sixteen, against the nook's six by fourteen. Every room in this
/// building has been too small on its first build and has been sent back for
/// it: the nook twice, the baths three times. This one was eleven by eleven
/// and Jake made it bigger before anything was built in it, which costs
/// nothing now and a rebuild later.
///
/// It has to hold a pond with walking room on four sides, trees with room to
/// stand back from, and a sky worth looking up at.
pub const DEEP: f32 = 16.0;
pub const SPAN: f32 = 16.0;

/// How high its walls stand. Taller than the hall's, because a garden under a
/// low lid is a cupboard with a tree in it.
pub const HIGH: f32 = 4.2;

/// How thick the garden's own walls are.
///
/// **Its own number and not the building's.** `room::THICK` is 0.3, which is
/// a partition between two rooms with floors either side of it holding it up.
/// These three stand four metres and a bit on their own with a field on one
/// side, and at 0.3 Jake said they were unrealistically thin and they were:
/// that is a garden wall you could push over.
///
/// **Grown outward, so nothing inside the garden moves.** The faces the
/// garden looks at are where the linings are, the trees stand back from them
/// and the gravel runs up to them. Thickened about their middles, every one
/// of those numbers would have shifted by a hand's breadth for a change that
/// is about the other side of the wall.
///
/// The two borrowed sides stay the building's. The hall's wall is a wall of
/// the hall first and the garden's second, and [`COPE_WIDE`] is what makes
/// the four read as one wall head.
pub const WALL_THICK: f32 = 0.55;

/// The way in: how wide the opening is, and how far short of the near wall it
/// stops.
///
/// Named here and nowhere else. The hall's wall is cut for it and the garden
/// lines it, and those are the two places that would otherwise drift.
///
/// Measured back from the near end rather than written down as a place. It was
/// a place, `z` 8.35, which is right for the fourteen cabinets this project has
/// and wrong for any other number: the tests build a room of twelve, where the
/// hall is a cabinet and a half shorter, and the opening fell outside the
/// building. One of the two wall pieces either side of it came out with a
/// negative length.
///
/// Measured back, it lands in the bare stretch past the last cabinet whatever
/// the count, which is where this spec always said the garden opens.
///
/// The ground inside is level with the hall's floor and not a step below it.
/// A step down is what ground wants and three things said no: the hall's floor
/// slab, the nook's end wall, which stands on the nook's floor and left a slot
/// under itself, and the doorway, which had no ground under its threshold at
/// all. A sunk garden is a spec about where the building's floors stop, and
/// this one is about a garden.
/// Open to the top, with no beam over it. A garden you step into under a
/// lintel is a garden through a door, and a doorway is a thing a building
/// does: what this wants is the wall simply stopping and the sky carrying on
/// over the gap.
pub const WAY_WIDE: f32 = 1.7;
pub const WAY_SHORT: f32 = 0.25;

/// Which side of the hall the garden is on, as a sign on x.
pub const SIDE: f32 = -1.0;

/// The hall's left wall, as the garden measures from it.
pub fn wall_at() -> f32 {
    SIDE * (WALL + CABINET.x)
}

/// Where the garden's near edge is, which is the nook's end wall.
pub fn near(reaches: f32) -> f32 {
    -reaches + NOOK_SPAN + THICK * 0.5
}

/// Whether somebody standing here has the sky over them.
///
/// **The one account of where the weather reaches.** It was two, and the
/// second one was wrong: the storm of spec 0016 asked what was under your
/// feet and played where that was gravel. Gravel is what this garden's floor
/// happens to be made of and not a fact about the sky, and the moment some
/// later room has a gravel path through it, that room is in a thunderstorm.
/// Jake's point, and it is the right one.
///
/// So it is a place and not a material. `noise::underfoot` reads this too,
/// which is what keeps it to one account: what you are walking on and what is
/// over you are different questions about the same spot, and the second is
/// the one the first was standing in for.
///
/// Above ground as well as on the right side of the wall. The cellar and the
/// baths run under the garden, and a point in the garden's own footprint two
/// and a half metres down is in the baths, with the garden's floor between it
/// and any weather.
pub fn under_the_sky(reaches: f32, stood: Vec3) -> bool {
    stood.y > -0.1 && stood.x < wall_at() && stood.z > at(reaches).z - SPAN * 0.5
}

/// The middle of the garden's ground.
pub fn at(reaches: f32) -> Vec3 {
    vec3(
        wall_at() + SIDE * (THICK * 0.5 + DEEP * 0.5),
        0.0,
        near(reaches) + SPAN * 0.5,
    )
}

/// How far the ground reaches from that middle, along x and z.
pub fn half() -> Vec2 {
    vec2(DEEP * 0.5, SPAN * 0.5)
}

/// The opening in the hall's left wall, as the two pieces of wall left either
/// side of it and the lintel over it.
///
/// The hall's wall used to be one box from the nook's door to the near end.
/// It is three now, and this is the only place that says where the gap is.
pub fn way(reaches: f32) -> (f32, f32) {
    let to = reaches - WAY_SHORT;

    (to - WAY_WIDE, to)
}

/// The band over the hall's wall: the metre between the hall's ceiling and
/// the top of the garden's own walls, as a bottom and a top.
///
/// Named because it was written twice and the two came apart. The parapet
/// was in two pieces either side of the way in, one of them sprung from
/// `(TALL + HIGH) * 0.5` and the other from `HIGH * 0.55`, which is 2.31
/// against 3.70. The low one sat inside the wall and left the strip over it
/// open, and from the garden you were looking at a slot of sky over the way
/// in.
pub fn parapet() -> (f32, f32) {
    (crate::room::TALL, HIGH)
}

/// The ground of the garden, which `room::Room::grounds` gathers with every
/// other room's.
///
/// A step below the hall's floor, which is deliberate and is why the rule
/// that holds the building's floors allows a step rather than asking for one
/// level plane.
///
/// It runs under the wall to meet that floor's edge rather than stopping at
/// the wall's outer face. Stopped there it left the width of the wall with no
/// ground under it at all, which is a hole in the doorway: you could walk up
/// to the opening from either side and not through it.
pub fn ground(reaches: f32) -> Aabb {
    let middle = at(reaches);
    let west = middle.x - half().x;

    Aabb::from_center_size(
        vec3((west + wall_at()) * 0.5, -THICK * 0.5, middle.z),
        vec3(wall_at() - west, THICK, SPAN),
    )
}

/// Everything solid in the garden: its three new walls, and the ground.
///
/// Three and not four. The hall's left wall is the garden's east side and the
/// nook's end wall is most of its south, and both already exist: a second box
/// in the same place is two surfaces in one plane, which this building has
/// fought four times.
/// The two `z` the garden's own west wall runs between, which is its own
/// span plus the thickness of the walls it returns into at each end.
///
/// **Said once because three things read it.** The collider, the plaster
/// on its outer face, and `field::wall`, which is the same wall carried on
/// past the garden. The outer plaster ran to the garden's own edge rather
/// than to the corner, and `field::wall` started at the corner, so there
/// was a slot one wall thick with nothing drawn in it: from the field you
/// looked through the garden's north west corner at the grass beyond.
pub fn west_ends(reaches: f32) -> (f32, f32) {
    let middle = at(reaches);
    let half = half();

    // the outer faces of the two walls it returns into, and not the garden's
    // own span plus a wall's thickness, which is the same number only while
    // both of those walls sit squarely behind the plane they close. The south
    // one does not: it straddles, so its outside is a hand's breadth nearer
    // than a wall's thickness out. Taken as the straight sum, the west wall
    // ran that much past the corner and buried the plaster on the south
    // wall's outer face inside itself.
    (
        middle.z - half.y + THICK * 0.5 - WALL_THICK,
        middle.z + half.y + WALL_THICK,
    )
}

pub fn solid(reaches: f32) -> Vec<Aabb> {
    let middle = at(reaches);
    let half = half();
    let (west, north) = (middle.x - half.x, middle.z + half.y);
    let south = middle.z - half.y;

    let (from, to) = crate::field::way(reaches);
    let (south_end, north_end) = west_ends(reaches);

    let mut out = vec![
        // the west wall, in two pieces with the way out to the field between
        // them. Spec 0040: the field is through here, and a wall with a slot
        // in it makes a field look like a painting hung in a doorway, so the
        // slot is wide.
        Aabb::from_center_size(
            vec3(
                west - WALL_THICK * 0.5,
                HIGH * 0.5,
                (south_end + from) * 0.5,
            ),
            vec3(WALL_THICK, HIGH, from - south_end),
        ),
        Aabb::from_center_size(
            vec3(west - WALL_THICK * 0.5, HIGH * 0.5, (to + north_end) * 0.5),
            vec3(WALL_THICK, HIGH, north_end - to),
        ),
        // the north wall, across the top
        Aabb::from_center_size(
            vec3(middle.x, HIGH * 0.5, north + WALL_THICK * 0.5),
            vec3(DEEP, HIGH, WALL_THICK),
        ),
        // the south wall, only the part the nook's end wall does not already
        // close, which is the garden's own depth less the nook's.
        //
        // Out from the face it already presented and not about its middle.
        // This one straddled the garden's south plane rather than sitting
        // behind it, so its inside is `THICK * 0.5` in from that plane; grown
        // about the middle it would have taken another eighth of a metre of
        // the garden with it.
        Aabb::from_center_size(
            vec3(
                west + (DEEP - NOOK_DEEP) * 0.5,
                HIGH * 0.5,
                south + THICK * 0.5 - WALL_THICK * 0.5,
            ),
            vec3(DEEP - NOOK_DEEP, HIGH, WALL_THICK),
        ),
        // a parapet over the hall's wall, which is shorter than the garden's,
        // in two pieces with the way in between them.
        //
        // The hall is 3.2 to the garden's 4.2, so along the stretch they share
        // there was a metre of nothing above the wall, and over it you were
        // looking at the roof of the hall from outside: a dark slab hanging in
        // the garden's sky with the lanterns catching its underside.
        //
        // In one piece it crossed the opening, which put a beam back over the
        // way in the moment the lintel came out of it. From the garden that
        // beam's underside was a ledge hanging over the entrance, which is the
        // same dark slab wearing a different hat.
        //
        // In one piece and not two. Two is what the way in asked for, since a
        // parapet across the opening was a beam over the entrance while the
        // opening still had a lintel in it. The lintel is gone and the
        // opening stops at the hall's own ceiling, so the band over it is the
        // head of the doorway and not a beam. Left out, it was a notch of sky
        // over the way in, which is what Jake saw from the garden.
        Aabb::from_center_size(
            vec3(
                wall_at(),
                (parapet().0 + parapet().1) * 0.5,
                (near(reaches) + reaches) * 0.5,
            ),
            vec3(THICK, parapet().1 - parapet().0, reaches - near(reaches)),
        ),
        // and a parapet over the rest of it, where the nook's end wall closes
        // the garden. That wall stops at the nook's ceiling and the garden is a
        // metre taller, so there was a strip of nothing along the whole of it:
        // from inside the nook, looking up near that end, a wedge of the
        // garden's sky came through the ceiling.
        //
        // The same fault as the parapet over the hall's wall, on the other
        // borrowed wall. Both were borrowed and only one was topped.
        {
            // on the wall it tops, and not on the garden's own south plane.
            //
            // Those are a sixth of a metre apart: the nook's end wall is at
            // `-reaches + NOOK_SPAN` and the garden's south side is half a
            // wall further out. Sprung from the garden's, the parapet
            // overhung into the garden along two sides and stopped short on
            // the other two, which from underneath is a ledge running the
            // width of the nook. Found by outlining the colliders and
            // looking at the corner, which is spec 0013.
            let (wall, size) = crate::room::nook_end(reaches);
            let (low, high) = parapet();

            // and it runs from where the garden's own south wall stops to
            // where the nook's end wall does, which is a sixth of a metre
            // wider than that wall. Stopped at the wall instead, there was a
            // hole of exactly that width where the two meet: the garden's own
            // wall ends at `west + DEEP - NOOK_DEEP` and the nook's begins a
            // sixth of a metre east of it.
            let from = west + DEEP - NOOK_DEEP;
            let to = wall.x + size.x * 0.5;

            Aabb::from_center_size(
                vec3((from + to) * 0.5, (low + high) * 0.5, wall.z),
                vec3(to - from, high - low, size.z),
            )
        },
        // the east wall past the hall, where the hall's own wall has run out
        Aabb::from_center_size(
            vec3(wall_at(), HIGH * 0.5, (reaches + north + THICK) * 0.5),
            vec3(THICK, HIGH, north + THICK - reaches),
        ),
        ground(reaches),
    ];

    // the pond's stone, which you stand on rather than in
    out.extend(basin(reaches));
    // and the trees and lanterns, which you walk round
    out.extend(trees(reaches).iter().map(trunk_box));
    out.extend(lanterns(reaches).into_iter().map(|(where_, tall)| {
        Aabb::from_center_size(where_ + Vec3::Y * tall * 0.5, vec3(0.5, tall, 0.5))
    }));
    // and the set stones, one box each: a group is three things to walk round
    // and not one, and the gaps between them are where your foot goes
    out.extend(rocks(reaches).into_iter().map(|stone| {
        let up = stands(stone.size);

        Aabb::from_center_size(
            stone.at + Vec3::Y * up * 0.5,
            vec3(stone.size.x, up, stone.size.z),
        )
    }));

    out
}

/// How big the sky's picture is, and how high the dome stands over the garden.
///
/// The dome springs from below the top of the walls and is half as wide again
/// as the garden, so the walls hide its rim and every way you can look up from
/// inside lands on cloud. Sprung level with the wall tops and only as wide as
/// the room, there was a wedge of black over one corner where the sky ran out
/// and the roof of the hall showed behind it.
/// **A thousand and twenty-four since spec 0099.** At 512 over a whole sky a
/// texel is the better part of a degree, and once the breaks between the
/// cloud became real breaks rather than a change of shade, every edge in the
/// picture was a coastline you could count the steps of. Jake: the sky reads
/// like an atlas of continents.
///
/// Four of them at this size is fifty milliseconds at load, against the
/// moon's five hundred and forty.
///
pub const SKY: u32 = 4096;
pub const DOME: f32 = 19.0;
/// How high the vault goes at its middle.
///
/// Twelve, which is what it has always been. It went to twenty four for an
/// afternoon, to clear an eight metre room next door, and that did not work
/// and could not: a vault's edge is at no height at all, so anything standing
/// outside the rim and taller than the springing pokes past the sky whatever
/// the middle of it does. The room next door came down instead. See
/// `the_sky_clears_the_room_next_door`.
pub const DOME_UP: f32 = 12.0;

/// How long a day in the garden lasts, in seconds, and where in one the
/// building opens.
///
/// Twenty minutes, per spec 0019. The rule there is that the second minute
/// has to differ from the first, and the measure of it is whether you can tell
/// how long you have been in the room by looking at it. Twenty is long against
/// any one visit and short enough that a change is plain inside a minute: the
/// sun moves eighteen degrees a minute, which is a shadow you can see swing.
///
/// A day is a loop, and spec 0019 as first drafted ruled loops out. That was
/// wrong and is corrected there: a flicker and a day are not the same kind of
/// thing, and what separates them is the period against the length of a visit.
/// Anything that truly never repeats eventually stops changing, which fails
/// the next person through the door.
///
/// **The building opens in the late afternoon**, and the hour matters as much
/// as the length. It opened at a fifth past dawn, which is just short of noon,
/// and Jake could not tell the garden was doing anything: that is the flattest
/// part of the whole day. Two minutes there takes the sun from 0.95 of its
/// height to 0.95 of its height on the other side, and the brightness does not
/// move at all.
///
/// At four tenths the sun is low and falling, which is the stretch of the day
/// that shows the room is alive soonest.
///
/// **Twenty seconds, cut from twenty minutes on 2026-11-12.** Jake: twenty
/// minutes is too long for a day, for now it is more important to be able to
/// see the changes quickly. Then, having watched a moonset at two minutes:
/// maybe even twenty seconds, it took about two minutes to see.
///
/// That trades away the half of this the old number was chosen for, which was
/// a day long enough that nobody watched it loop, and it is the right trade
/// while the sky, the weather and the moon are all being built and every one
/// of them has to be waited for. Midnight was seven minutes from a standing
/// start and is seven seconds.
///
/// **It is a working setting and it makes some things here untestable.** Any
/// claim of the form "a person can see this happen" is about seconds, and at
/// this length everything in the sky happens faster than anybody would call
/// gradual. The lantern fade's own test says what that cost. Put a longer one
/// back when the building is being played rather than worked on.
pub const DAY: f32 = 20.0;
pub const OPENS_AT: f32 = 0.4;

/// What a run is actually using, which is `DAY` unless it has been told
/// otherwise before it started.
///
/// **Because a film is not a session.** A day this short is for watching the
/// sky change while working on it, and a clip of the building is fifty-six
/// seconds long, so at `DAY` it crosses nearly three days: every shot gets
/// whichever sky its second lands on, the garden is a different hour each
/// time the route passes it, and staging anything by the clock means pinning
/// a number that every edit to the route re-rolls. A film wants one evening.
///
/// Set once, before the first frame and before anything has read it. Unset
/// it cannot be, which is the point: a length that changed halfway through
/// would move every hour that had already happened.
pub fn day() -> f32 {
    *RUNS_FOR.get().unwrap_or(&DAY)
}

/// Says how long a day is for this run. Later calls do nothing, so the
/// first caller wins and there is no way to change it under something that
/// has already asked.
pub fn runs_for(seconds: f32) {
    let _ = RUNS_FOR.set(seconds);
}

static RUNS_FOR: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

/// What `--sky` names, if it names one of `SKIES`.
/// Which of `SKIES` goes by this name, for anything that wants to hold one.
pub fn named(sky: &str) -> Option<usize> {
    SKIES.iter().position(|one| one.name == sky)
}

fn pinned_sky() -> Option<usize> {
    let said = blitzkit::one_argument("--sky")?;
    named(said.trim().to_lowercase().as_str())
}

/// And held, because it cannot change under a running game. Spec 0066.
static PINNED: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();

#[cfg(test)]
thread_local! {
    static HELD: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Holds the sky at one of `SKIES` while `look` runs, on this thread.
///
/// **Because the weather no longer stops anywhere.** `TURNS_OVER` is the
/// whole day, so the cover is always between two named skies and asking for
/// a day that *is* fair is asking for a moment that does not come. Anything
/// that wants to photograph one weather says which, rather than searching
/// for it.
///
/// A thread local and not another `OnceLock`, because `the_skies_are_drawn`
/// wants all four inside one test and a lock that can only be set once can
/// only answer the first of them. `--sky` is the same idea from the command
/// line and is process wide, since a running game has one sky.
/// Nothing that runs wants this, `--sky` being the running game's way to
/// say the same thing, so it is not built into one.
#[cfg(test)]
pub fn holding<T>(sky: usize, look: impl FnOnce() -> T) -> T {
    let was = HELD.with(|held| held.replace(Some(sky)));
    let out = look();
    HELD.with(|held| held.set(was));

    out
}

/// How far through a day it is, nought at dawn and a half at dusk.
pub fn hour(since: f32) -> f32 {
    (since / day() + OPENS_AT).rem_euclid(1.0)
}

/// And back: how long the building has been open at a given hour.
///
/// Its own function because the two are `OPENS_AT` apart and doing that sum
/// by hand is a trap I fell into three times in one sitting, each time asking
/// for noon and measuring mid-afternoon.
///
/// Nothing that runs used to want it: the game asks what the light is
/// doing, which is `sunlit` and its neighbours, rather than what time it
/// is. `--at` wants it, because the one place the hour itself is the
/// question is in setting the clock before a picture.
pub fn when(hour: f32) -> f32 {
    (hour - OPENS_AT).rem_euclid(1.0) * day()
}

/// How high the sun stands, one overhead and negative when it is down.
///
/// A plain sine, so the two twilights take as long as each other and the night
/// is as long as the day. A garden is not a planet and nothing here is worth
/// an axial tilt.
pub fn sun_up(since: f32) -> f32 {
    (hour(since) * std::f32::consts::TAU).sin()
}

/// Which way the light comes from: round the sky once a day, east to west, and
/// leaning a little so it is never straight down the dome's axis.
///
/// Pointing the way the light travels, which is what `Light::direction` holds,
/// so this is the sun's own place negated.
pub fn sunlight(since: f32) -> Vec3 {
    let turn = hour(since) * std::f32::consts::TAU;

    -vec3(turn.cos(), turn.sin(), LEAN).normalize()
}

/// How far the sun's line leans off the dome's axis.
///
/// Named rather than written into `sunlight`, because [`sun_up_at`] has to
/// take it back out again: `sun_up` is the plain sine of the hour and the
/// sun's own height is that sine shortened by this.
pub const LEAN: f32 = 0.22;

/// How high the sun stands over the horizon you have, one overhead and
/// negative when it is down.
///
/// **The hour belongs to where you are, since spec 0136.** `sun_up` is the
/// sun over the middle of the world, which on a flat earth is the sun over
/// everywhere. On a ball the ground has turned under you and your own
/// height has dropped your horizon, and either one is a sun that is up for
/// you while the middle of the world is still in the dark. Jake, with the
/// disc up over a black field: the globe doesn't light up in sync.
///
/// **Both halves of it, which took two goes.** The first answer counted
/// the turn of the ground and not the drop from your height, on the
/// reasoning that the ground below a flyer is genuinely still in its own
/// night and should not be lit by his horizon. True, and it leaves a sun
/// in a blue sky over a black world, which is what he said again and what
/// the thing is called in the first place. The dip counts.
///
/// What that costs is the far side: from four hundred metres up, ground a
/// kilometre away is lit by your hour rather than its own. The normals
/// hold the worst of it, a surface facing away from the sun taking none of
/// it whatever the hour says, so what is wrong out there is the fill and
/// not the light.
pub fn sun_up_at(since: f32, eye: Vec3) -> f32 {
    if !crate::world::round() {
        return sun_up(since);
    }

    crate::world::over_the_horizon(eye, sun_at(since)) * straightened()
}

/// What takes the lean back out, so both of the above are in `sun_up`'s own
/// units and the numbers written against it all still mean what they meant.
fn straightened() -> f32 {
    vec3(1.0, 0.0, LEAN).length()
}

/// How bright the sun is and what colour, through the day.
///
/// Zero while it is down, and the last of it is warm: the low sun is reddened
/// because its light is coming the long way through the storm, which is the
/// one piece of this that is a reason rather than a taste.
pub fn sunlit(since: f32, eye: Vec3) -> (Vec3, f32) {
    let up = sun_up_at(since, eye).max(0.0);
    // the edge of the day, where the light is lowest and reddest
    let low = (1.0 - up).powi(3);
    // off `aim::SUN` rather than repeating its numbers, so noon is the colour
    // the garden has always had by construction and not by my arithmetic
    // happening to match it
    let colour = crate::aim::SUN - vec3(0.0, low * 0.30, low * 0.42);

    (colour, burns(up))
}

/// How hard the sun burns, for a sun `up` over your own horizon.
///
/// **Flat, that is the whole of what makes night.** A plane has no geometry
/// to be night with, so night is the light being turned down, and the
/// number is worked out at your eye. It is right for the ground under your
/// feet and wrong about everything else: a wall at midnight is dark because
/// the number is nought rather than because anything is in the way, and
/// anything not near the eye gets your night instead of its own. A moon in
/// orbit is the case that found it, going out when you walk into the shade.
///
/// **Round, the world is in the way and the sun stays on.** The engine's
/// spec 0121 is told where the ball is, and the same test runs at every
/// point rather than one number standing for all of them. It gives night on
/// the ground, night on a wall however it is turned, the dip that lets a
/// tower catch the sun first, and an eclipse out on a ring.
///
/// The colour still runs with the hour either way, that being the air and
/// not the sun.
pub fn burns(up: f32) -> f32 {
    if crate::world::round() {
        return crate::aim::SUN_STRENGTH;
    }

    up.powf(0.7) * crate::aim::SUN_STRENGTH
}

/// How much of a flame's colour shows, against how light it is out.
///
/// **Multiplied into what a flame wants to be**, which [`gives_off`] then
/// divides the ambient out of. That one makes a colour land on screen as
/// written whatever the hour; this one says what it should be asking for in
/// the first place.
///
/// `aim::HEARTH_FIRE` asks for 3.6 in red and 1.65 in green, and two
/// channels past one is white. Against the dark that reads as a fire,
/// because nothing near it is bright. At noon it is a white blob in a lane,
/// which is what spec 0067 wrote down as out of scope and is the only hour
/// nobody had taken a picture at.
///
/// So the want comes down as the sun goes up, until the red still clips and
/// the green is well under it: a flame that is still alight and is orange
/// again. Nothing about a fire actually dims at noon. What changes is that
/// there is no exposure here to do it for us, and that a real fire at
/// midday is pale and hard to pick out, which is the same picture by
/// another route.
///
/// Spec 0067.
pub fn firelight(since: f32, eye: Vec3) -> f32 {
    const AT_NOON: f32 = 0.10;

    let up = sun_up_at(since, eye).max(0.0);

    1.0 - (1.0 - AT_NOON) * up.powf(0.6)
}

/// What fills the shade, which is the sky rather than the sun.
///
/// Never nought: a storm at midnight is still a lid over the garden and a
/// garden with no fill at all is a black rectangle. It goes from deep blue to
/// the daylight fill of `aim::FILL`.
/// What fills a room the sky cannot reach. Spec 0095.
///
/// **The same two colours as the sky's own fill, at the hour it is level.**
/// Jake: if the light cannot reach a room, it should not make it to that
/// room. A roofed room was taking `filled` whole, so the gallery ran a
/// complete day every twenty seconds with no window to run it through, and
/// standing still you watched the pool on the floor swell and fade.
///
/// A number of its own was the other way to write this and would have been
/// a second palette: this is `filled` at `sun_up` nought, which is the hour
/// every indoor picture in the suite was blessed under, so the rooms look
/// like they already did rather than like somebody picked a grey.
pub fn indoors() -> Vec3 {
    let night = vec3(0.03, 0.04, 0.09);

    night + (crate::aim::FILL - night) * 0.5f32.powf(1.4)
}

pub fn filled(since: f32, eye: Vec3) -> Vec3 {
    let up = (sun_up_at(since, eye) * 0.5 + 0.5).clamp(0.0, 1.0);
    let night = vec3(0.03, 0.04, 0.09);

    night + (crate::aim::FILL - night) * up.powf(1.4)
}

/// What to hand the engine so a surface comes out at `want` whatever the
/// hour.
///
/// **Because the shader multiplies a colour by the light on it.** A colour
/// past one is called a thing lit with nothing lighting it, and that is
/// true of the intent and not of the arithmetic: what is worked out is the
/// colour times the ambient plus the sun. The fill over this field runs
/// from a third of white at noon to three hundredths at the bottom of the
/// night, so a fixed multiplier is a thing that goes out as the world
/// does, which is backwards for anything that is its own light.
///
/// So the fill is divided out, and `want` is what lands on screen. Past
/// one in a channel is a channel that clips, which on an eight bit canvas
/// is the whole of what a glow is.
///
/// **One place, because two would drift.** The runestone's carving found
/// this and the painted night under Valhalla's ridge needs the same thing,
/// and a second copy of these three lines is how the two come apart.
pub fn gives_off(want: Vec3, since: f32, eye: Vec3) -> Vec3 {
    // a black sky is not a division by nothing
    want / filled(since, eye).max(Vec3::splat(0.02))
}

/// How much of the sun a cloud deck takes, per spec 0123.
///
/// All of it. A cloud top is a diffuse surface in daylight, and what lights
/// it besides the sun is the sky, which is the fill and arrives as the
/// engine's ambient rather than through this.
pub const DECK_TAKES_THE_SUN: f32 = 1.0;

/// And what to hand a surface the sun is going to fall on, so it comes out
/// at `want` where the sun is square on it. Spec 0123.
///
/// **Because `gives_off` is for a thing that is its own light.** That one
/// divides the fill out and nothing else, which is right for a carving, a
/// painted night or a sky the engine shades with the fill alone. A deck
/// drawn under spec 0123 is a surface: the engine puts the fill *and* the
/// sun's own angle on it, so handed a colour that only cancels the fill its
/// lit face comes out four or five times brighter than it was and clips to
/// white.
///
/// So the sun goes into the divisor too. The lit face lands on `want`, and
/// what the lambert takes off is the terminator, which is the whole point of
/// the field.
///
/// **Off `sunlit` and `filled`, which are the two the engine is handed.**
/// Those are the numbers in `scene.light` and `scene.ambient` for this frame,
/// so there is one place each and no second copy to drift. What this does not
/// know about is the lightning, which main.rs adds to the light after this,
/// and that is the right way round: a flash is brightest at night, when the
/// sun's strength is nothing and this divisor is the fill, so a struck deck
/// comes out where it always did.
pub fn lit_as(want: Vec3, since: f32, eye: Vec3) -> Vec3 {
    let (colour, strength) = sunlit(since, eye);

    want / (filled(since, eye) + colour * strength).max(Vec3::splat(0.02))
}

/// What the sky's own picture is multiplied by, through the day.
///
/// The storm is past one in every channel, per `aim::SKY`, which is this
/// engine's way of saying a thing is lit rather than being lit. At night it
/// has nothing lighting it either, so the multiplier comes down rather than
/// the picture changing: the same cloud, with no day behind it.
pub fn skylit(since: f32, eye: Vec3) -> glam::Vec4 {
    let up = (sun_up_at(since, eye) * 0.5 + 0.5).clamp(0.0, 1.0);
    let day = crate::aim::SKY;
    // not nought at midnight. A sky you cannot see at all is a ceiling, and
    // what is overhead at night still has to read as weather.
    let night = glam::vec4(0.055, 0.062, 0.085, 1.0);
    let share = up.powf(1.6);

    night + (day - night) * share
}

// The moon is in `moon.rs`, which owns where it stands, how big it is drawn,
// which way it faces and what is written on it. It reads this file's clock,
// its `gives_off` and its `smoothstep`.
//
// The sun below is here and not beside it, because where the sun is, is
// `sunlight` negated and that is already in this file. The two things this
// side reads back are `moon::off`, which is the shell both bodies hang on,
// and `moon::dir`, which is a unit sphere and nothing about the moon.

/// Where the sun stands, as a direction from the eye.
///
/// Off `sunlight`, which is the direction the light travels, so this is
/// that negated. One account of where the sun is: the thing you can see and
/// the thing that casts the shadows are the same thing, which is the whole
/// reason this is here and not a second angle of its own.
pub fn sun_at(since: f32) -> Vec3 {
    -sunlight(since)
}

/// How wide the sun is drawn, as an angle across the sky.
///
/// It hangs on the moon's own shell, `moon::off`, so the two share a sky,
/// and like the moon it is an angle rather than a width because that shell
/// moves with where you stand. Spec 0099.
///
/// **Six degrees, which is eleven times life.** The real sun is half a
/// degree, which on this shell is two metres and reads as a bright speck.
/// The moon next to it is drawn at twenty, forty times life, because its
/// craters do not read otherwise and spec 0065 writes that down as a lie
/// told on purpose. A sun has nothing on it to read, so it needs far less
/// of a lie: this is the smallest size that is a disc rather than a dot,
/// and it is the number to turn.
pub const SUN_ACROSS: f32 = 5.97;

/// What that comes to in metres, at a given distance.
pub fn sun_wide(off: f32) -> f32 {
    2.0 * off * (SUN_ACROSS.to_radians() * 0.5).tan()
}

/// How far under the horizon the disc is gone, and over how much of a drop
/// it goes.
///
/// **Its own pair rather than the moon's, which these happen to agree
/// with.** `moon::SETS_AT` is reasoned from a disc ten degrees of radius;
/// this one is three. The two numbers are near enough today to look like
/// one, and they are answers to different questions: a change to either
/// body's drawn size moves one of them and not the other.
///
/// The land does the hiding, as it does for the moon. The disc is whole
/// until its middle is three degrees under, which is the bottom of it on
/// the horizon, and out by nine, and the field's hills stand about five, so
/// nothing of it is ever cut off in open sky.
pub const SUN_SETS_AT: f32 = -0.05;
pub const SUN_SETS_OVER: f32 = 0.10;

/// How much of it there is to see.
///
/// Read off the height of the thing being drawn rather than off `sun_up`,
/// which is the plain sine before the lean in `sunlight` shortens it.
///
/// **And over the horizon rather than over `y` nought, since spec 0136.**
/// See [`crate::world::over_the_horizon`]: on the ball the horizon dips
/// with how high you stand and turns with where you stand, and a sun that
/// fades at `y` nought goes out in open sky.
pub fn sun_showing(since: f32, eye: Vec3) -> f32 {
    let over = crate::world::over_the_horizon(eye, sun_at(since));
    let up = ((over - SUN_SETS_AT) / SUN_SETS_OVER + 1.0).clamp(0.0, 1.0);

    // and what the weather leaves of it, per spec 0066
    up * weather(since).sun_through()
}

/// The ball it is drawn as.
///
/// **A ball and not a billboard**, so it sits in the depth buffer and the
/// hills in front of it cut it off the way they cut off the moon. Thirty-two
/// round and sixteen up, against the moon's sixty-four and thirty-two: the
/// moon is drawn three times wider with craters on it, where this is a flat
/// disc whose limb at `SUN_WIDE` is already smooth at a quarter of that.
pub fn sun_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(32, 16, |u, v| crate::moon::dir(u, v) * 0.5);
    mesh.compute_normals();

    mesh
}

/// What the disc comes to, whatever the hour.
///
/// The moon's own shape, in `moon::lit`: the fade rides on the colour and
/// not on the alpha, because taking the fourth channel with it puts a half
/// transparent sun in the sky with the storm showing through it.
pub fn sunlit_disc(since: f32, eye: Vec3) -> glam::Vec4 {
    gives_off(crate::aim::SUN_DISC * sun_showing(since, eye), since, eye).extend(1.0)
}

/// How much of their light the lanterns are giving.
///
/// On through the night and out through the day, and they take a while over
/// both: a lamp that snaps on is a switch, and nothing in this garden is
/// switched. They are already lit by the time the sun is on the horizon, which
/// is when a garden's lanterns are lit.
pub fn lanterns_lit(since: f32, eye: Vec3) -> f32 {
    let up = sun_up_at(since, eye);
    let out = ((up - 0.06) / 0.22).clamp(0.0, 1.0);

    1.0 - out * out * (3.0 - 2.0 * out)
}

/// How fast the weather goes over, as a share of the picture a second, and in
/// which two directions.
///
/// **Fast enough to watch.** It was slow enough that nothing was seen to move,
/// on the reasoning that a sky is different when you look up again. Jake's
/// answer to that is the one that matters: nobody is in the garden long enough
/// to look up again. A pondoria is a room you stay in, per spec 0019, and a
/// sky that only moves while you are not watching gives you no reason to.
///
/// At these rates a cloud crosses the whole sky in about a minute, which is
/// weather you can see going over rather than weather you can catch moving if
/// you stare.
///
/// **Two directions, at rates that do not divide.** One alone is the picture
/// sliding past, and you see the same cloud again as soon as it has gone by.
/// Crossways as well, the disc walks about the square picture and never takes
/// the same path twice, so the shapes themselves keep changing. The noise
/// `storm` lays down wraps in both axes, which is what lets this run for ever
/// without a seam.
pub const WEATHER: f32 = 0.0110;
pub const DRIFT: f32 = 0.0067;

/// How fast sound goes, in metres a second.
///
/// The whole exhibit rests on this one number being the real one. Everybody
/// knows you count the seconds between the flash and the bang and almost
/// nobody has watched a thing demonstrate it, so a storm that fudged it would
/// be worth nothing at all.
pub const SOUND: f32 = 343.0;

/// How near and how far a strike may be, and how long between them on average.
///
/// 250 to 2,800 metres, which is three quarters of a second to eight. Short
/// enough at one end that the bang is nearly on the flash, long enough at the
/// other that you can count to eight, and a spread between so that no two
/// strikes running teach the same lesson.
///
/// Not further. At eleven seconds between strikes a delay longer than that
/// puts a flash before the last thunder has arrived, which is true of real
/// storms and is a muddle in an exhibit about one flash and one bang.
pub const NEAR: f32 = 250.0;
pub const FAR: f32 = 2_800.0;
pub const STRIKES: f32 = 11.0;

/// One strike: when it flashes, how far off it is, and where on the dome.
///
/// **How far off is the only number in it that matters.** Everything else
/// comes out of that one: when the thunder arrives, how bright the flash is,
/// how much of the garden it lights, how loud the bang is and what it sounds
/// like. One number into five, all moving together, which is what makes it
/// worth building rather than a light that blinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    /// When the flash is, in seconds since the building opened.
    pub at: f32,
    /// How far off, in metres.
    pub away: f32,
    /// And where on the dome: round it, and how far up it.
    pub bearing: f32,
    pub high: f32,
}

impl Strike {
    /// How long after the flash the thunder arrives.
    pub fn late(&self) -> f32 {
        self.away / SOUND
    }

    /// When it arrives.
    pub fn heard(&self) -> f32 {
        self.at + self.late()
    }
}

/// The `n`th strike of the storm.
///
/// Worked out from its number rather than rolled and remembered, so there is
/// no state to keep and a test can ask about the four hundredth strike without
/// waiting an hour for it. The storm is the same storm every time the building
/// opens, which nobody can tell and every check can rely on.
pub fn strike(n: u32) -> Strike {
    // mixed first and then kept off nought, rather than the other way about.
    // `n | 1` before the multiply is what every other seed in this building
    // does and it is wrong here, because those seeds are constants chosen to
    // differ and these are 0, 1, 2, 3: it sends 0 and 1 to the same number,
    // and 2 and 3, so the storm struck twice from one place at one distance
    // and then twice from another.
    let mut rng = (n.wrapping_mul(0x9E37_79B9) ^ 0x5706_0016) | 1;
    let mut roll = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;

        (rng >> 8) as f32 / 16_777_216.0
    };

    // spread about its own slot rather than stacked on the beat. Four tenths
    // either way, so two strikes can come close together and never in the same
    // instant.
    let when = (n as f32 + 0.5 + (roll() - 0.5) * 0.8) * STRIKES;

    Strike {
        at: when,
        away: NEAR + (FAR - NEAR) * roll(),
        bearing: roll() * std::f32::consts::TAU,
        // between a quarter and three quarters of the way up the dome. On the
        // horizon it is behind the garden's own walls and at the top it is
        // over your head, and a storm is neither.
        high: 0.25 + roll() * 0.5,
    }
}

/// Whether a strike happens at all, which is whether its own hour thunders.
/// Spec 0066.
///
/// **Asked of the strike's hour and not of now.** A strike eight seconds off
/// flashes in one hour and is heard in the next, and the weather can turn
/// between them: taken off `since` the thunder of a strike you saw would go
/// missing because the sky had cleared since.
fn lands(n: u32) -> bool {
    weather(strike(n).at).thunders
}

/// Which strike is the latest to have flashed by `since`, if any has.
///
/// The strikes run in order of their slot, and the jitter is under half a slot
/// either way, so a strike never overtakes its neighbour and a walk outward
/// from the slot `since` falls in finds it.
///
/// **One filter for the whole storm.** Everything downstream of this and
/// `heard` is the flash on the dome, the light thrown into the garden, the
/// thunder and its delay, and none of them has to be told about the weather.
pub fn struck(since: f32) -> Option<u32> {
    let slot = (since / STRIKES).floor().max(0.0) as u32;

    (slot.saturating_sub(1)..=slot + 1).rfind(|n| strike(*n).at <= since && lands(*n))
}

/// Which strike is the latest whose thunder has had time to reach you.
///
/// Its own walk rather than `struck`'s, because a strike eight seconds off
/// flashes in one slot and is heard in the next, so the one you can see and
/// the one you can hear are not the same strike.
pub fn heard(since: f32) -> Option<u32> {
    let slot = (since / STRIKES).floor().max(0.0) as u32;

    (slot.saturating_sub(2)..=slot + 1).rfind(|n| strike(*n).heard() <= since && lands(*n))
}

/// How far a strike's light leans toward the strike, against coming straight
/// down.
///
/// **Mostly down**, which follows from what is glowing. If the flash were the
/// bolt then its light would come from wherever the bolt was, and a bolt low
/// on the horizon would light nothing in a walled garden at all: that was
/// measured, with a strike 297 metres off lifting the sky eight times over and
/// the ground under it by nothing whatever, because the garden's own west wall
/// stood in the way of a light coming in at twenty degrees.
///
/// What is glowing is the whole cloud deck, and a deck is overhead. So the
/// light comes down out of it and leans toward the strike by about half, which
/// is enough to throw the shadows one way and not enough to put them flat
/// along the ground.
pub const FLASH_LEANS: f32 = 0.55;

/// Which way the light of a strike travels.
///
/// Down out of the lit deck, leaning toward the strike, so the shadows a near
/// one throws fall away from the part of the sky that lit up. Getting that
/// wrong is the sort of thing nobody can name and everybody feels.
pub fn flashlight(strike: &Strike) -> Vec3 {
    let out = (strike.high * std::f32::consts::FRAC_PI_2).cos();

    vec3(
        -strike.bearing.cos() * out * FLASH_LEANS,
        -1.0,
        -strike.bearing.sin() * out * FLASH_LEANS,
    )
    .normalize()
}

/// How much of itself the flash is giving, `after` seconds in.
///
/// Three strokes rather than one. A single rise and fall is a light being
/// switched on, and what tells an eye it is lightning is that it comes back:
/// a flash flickers because a bolt is several strokes down one channel, a
/// few hundredths of a second apart.
pub fn flashing(after: f32) -> f32 {
    if after < 0.0 {
        return 0.0;
    }

    // when each stroke is and how much of the first it carries
    const STROKES: [(f32, f32); 3] = [(0.0, 1.0), (0.085, 0.62), (0.20, 0.34)];
    const FADES: f32 = 0.055;

    STROKES
        .iter()
        .copied()
        .map(|(at, much)| {
            let since = after - at;

            if since < 0.0 {
                0.0
            } else {
                much * (-since / FADES).exp()
            }
        })
        .sum::<f32>()
        .min(1.0)
}

/// How long a flash is worth drawing for.
pub const FLASHES: f32 = 0.55;

/// How much the whole cloud deck lights up, for a strike this far off.
///
/// **The whole deck and not a patch of it**, which is not what this spec first
/// said and is what the engine allows. A soft bright patch wants a picture
/// whose alpha fades, and in this engine a texture's alpha is a stencil rather
/// than a blend: `CUTOUT` in the shader throws away every texel under 0.35,
/// and the one blend the translucent pass has is alpha over rather than
/// additive. A patch drawn that way is a disc with a rim you can point at,
/// which is a moon. It was built and photographed before this was written.
///
/// Lighting the whole deck loses little. Ninety-nine strikes in a hundred are
/// a flash behind cloud rather than a bolt, the cloud's own shape is a better
/// picture of it than any patch, and the direction still arrives: `flashlight`
/// throws the garden's shadows from the strike, which is the half of the
/// direction you can read without being told.
///
/// It falls off slowly, because what lights up is not the bolt but a mile of
/// cloud lit from inside.
pub fn flash_lit(away: f32) -> f32 {
    (away / NEAR).max(1.0).powf(-0.6)
}

/// And how much of it reaches the garden itself.
///
/// This one does fall off hard. A near strike lights the walls and the gravel
/// and throws the trees against them; a far one lights the cloud and nothing
/// else, and that difference at a glance is how far away it was.
pub fn flash_fills(away: f32) -> f32 {
    (away / NEAR).max(1.0).powi(-2)
}

/// The ramp everything here softens with.
///
/// **One account of it**, in the file the rest of the building's shared
/// arithmetic is in. It was private in `moon.rs` and wanted here too, and a
/// second copy of three lines is how two curves come apart.
pub fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

/// What the sky is doing on a given day. Spec 0066.
///
/// **One knob and two colours**, which is what the bake already had buried in
/// it as constants. Everything else about a sky, the noise, the octaves, the
/// lean toward the apex, is the same under all four: weather here is a curve
/// over one field rather than four fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    /// What to call it, for `--sky` and for a failing test's message.
    pub name: &'static str,
    /// How much of the dome is cloud, nought to one.
    ///
    /// **Not a share, not linear, and not capped at one.** One is the storm
    /// that has been here since spec 0019, which comes to 66 per cent of the
    /// dome. Measured in twentieths: everything up to 0.20 is bit-for-bit
    /// clear, the first cloud appears at 0.55, and it is 0.5 per cent at
    /// 0.62, 4 at 0.70 and 16 at 0.80. The useful range is the top half and
    /// the numbers below are chosen off that table rather than off the word.
    ///
    /// Past one the bias clears the noise outright and the deck is solid,
    /// with no break anywhere, which is the only way to get a lid out of a
    /// field that has holes in it.
    pub cover: f32,
    /// The sky itself at the horizon, and the cloud over it. Nought to one,
    /// before `skylit` multiplies them.
    ///
    /// **Two layers now and not two ends of one gradient.** Spec 0099. The
    /// sky is the backdrop's tint and the cloud is the deck's, so the two
    /// are drawn at different distances with the sun and the moon between
    /// them, and both lerp from one weather to the next because a colour
    /// is a number and a baked picture is not.
    ///
    /// At the horizon, because `sky_wash` deepens it toward the apex and
    /// what is written here is the pale end of that.
    ///
    /// **Measured on screen rather than chosen on paper.** What goes in
    /// here is multiplied by `skylit`, which is 1.35, 1.40, 1.52 at noon,
    /// and the result is written to an sRGB target, so a value lands a good
    /// deal paler than it reads here. The first set were picked as colours
    /// and came back as a washed-out overcast and a blue clipped flat at
    /// 255: these were read back off the blessed pictures a pixel at a
    /// time and worked backwards.
    pub sky: [f32; 3],
    pub cloud: [f32; 3],
    /// And whether it thunders. Spec 0019's strikes ran under every sky.
    pub thunders: bool,
}

impl Weather {
    /// How much of the sun's own disc gets through, nought to one.
    ///
    /// **A step and not a fade.** Under broken cloud the sun is out or
    /// behind a cloud, and which one depends on where the breaks are
    /// rather than on how many there are, so fading it by `1 - cover`
    /// would give a fair-weather day a permanently weak sun.
    ///
    /// The step sits above fair's 0.60 and below the storm's 0.88, so the
    /// sun survives a fair day whole and is gone under storm and overcast.
    /// It is a step between two numbers rather than a match on the name
    /// because the name is a label and the cover is the fact.
    pub fn sun_through(&self) -> f32 {
        1.0 - smoothstep(0.68, 0.82, self.cover)
    }
}

/// The skies there are.
///
/// **Four and not a continuum.** Each one is a baked picture, so the set is
/// the set; three point one milliseconds apiece, measured, which is why
/// having four of them costs nothing worth naming at load.
///
/// Clear and fair share a blue, because they are the same day with a
/// different amount of cloud in it. Overcast's two colours sit close
/// together, so there is nothing to read in it, which is what overcast is.
/// Storm is what has always been here, to the byte.
pub const SKIES: [Weather; 4] = [
    Weather {
        name: "clear",
        cover: 0.0,
        sky: [0.17, 0.32, 0.54],
        cloud: [0.94, 0.95, 0.97],
        thunders: false,
    },
    Weather {
        name: "fair",
        // **Down from 0.78 when the alpha ramp got its slope.** Nearly
        // twice as much of the dome arrives as cloud now, so the number
        // that was a fair day became a broken overcast. The table in
        // `cover` above is the old ramp's and reads low against this one.
        cover: 0.60,
        sky: [0.17, 0.32, 0.54],
        cloud: [0.94, 0.95, 0.97],
        thunders: false,
    },
    Weather {
        name: "overcast",
        // **Past one, which is what makes it a lid.** At a cover of one the
        // dome is two thirds cloud and a third break, which is the storm,
        // and overcast drawn that way was the storm in a lighter grey with
        // the same holes in the same places. Here the bias clears the noise
        // outright and there is no break anywhere.
        cover: 1.5,
        // close together on purpose: a deck over a sky of nearly its own
        // colour is a flat lid, which is what overcast is, and a shade
        // under it rather than over so what little shows through reads as
        // a break and not a hole
        sky: [0.40, 0.42, 0.46],
        cloud: [0.35, 0.36, 0.39],
        thunders: false,
    },
    Weather {
        name: "storm",
        // **Down from one, for the same reason fair came down.** With the
        // ramp's new slope a cover of one closed every break and the storm
        // became the lid overcast is. What tells a storm from a lid is
        // that you can see sky through it.
        cover: 0.88,
        // **Dark cloud over a pale break, which it could not be before.**
        // Spec 0019 wrote the opposite down and gave its reason: a storm is
        // dark for a sky and bright for a room, a slate chosen against
        // daylight is the only light this garden has, and those pull
        // opposite ways. They do not pull on each other any more. What
        // fills the shade is `filled`, which reads the hour and not the
        // weather, so the deck can be as dark as a storm wants and the
        // garden under it is lit exactly as it was.
        //
        // Drawn with the old numbers against the new layers it came back a
        // bright white overcast with blue holes in it, which is what a
        // cloud painted pale looks like once the breaks are really breaks.
        sky: [0.50, 0.54, 0.62],
        cloud: [0.26, 0.28, 0.34],
        thunders: true,
    },
];

/// Where in the day the sky is swapped, as an hour.
///
/// **Midnight, because that is where it cannot be seen.** `skylit` takes the
/// picture down to 0.055, 0.062, 0.085 there, so a sky changed on this hour
/// is changed in the dark. The boundary `hour` already has is at dawn, which
/// is the one hour of the night this could not use, so the weather counts its
/// own days from here instead.
pub const MIDNIGHT: f32 = 0.75;

/// Which night-to-night day `since` falls in.
///
/// Signed, because `since` before the building opened is a day before the
/// first one and `floor` on a negative is not a cast to an unsigned.
pub fn nightfall(since: f32) -> i32 {
    (since / day() + OPENS_AT - MIDNIGHT).floor() as i32
}

/// And what the sky is doing in it.
///
/// Rolled per day and not carried over: clear can follow storm, which real
/// weather does not do and nothing here is asking for a model of.
///
/// `--sky` pins one by name, for looking at a particular sky without waiting
/// for it to come round.
/// How much of a day the sky takes to turn, as a share of one. Spec 0066.
///
/// **Because it was a swap and Jake saw it.** The first build changed the
/// picture on the dome at midnight, on the argument that `skylit` is at its
/// floor there and nobody could see it. They can: at a day of twenty seconds
/// you are looking at the sky for a good share of every night, and an
/// instant is an instant whatever the multiplier is.
///
/// **The whole day, since 2026-11-30.** It was an eighth of one, placed so
/// that the whole turn fell between midnight and hour 0.87 and none of it
/// was in the light. That was right while a turn was a dissolve between two
/// baked pictures, which looks like a dissolve and had to be hidden.
///
/// It is not one any more. Spec 0066's one field and a cut made the turn a
/// cover sweep: the same cloud thickening and thinning, which is what
/// weather does and is the thing to be looking at rather than the thing to
/// hide. Jake, with a photograph of a real sky: *in general be more dynamic,
/// it doesn't always have to be stormy, sunny, cloudy, clear blue, randomly
/// transitioning to each on a period that makes sense, maybe twice a day, or
/// once a day.*
///
/// At one the sky is always on its way somewhere and never sits on a named
/// weather for more than the instant it passes through it, which is the
/// whole of what he asked for. The roll is still once a day, so the period
/// is the one he named.
pub const TURNS_OVER: f32 = 1.0;

/// How far through its turn the sky is: nought while a weather holds, one
/// once the next has fully arrived.
///
/// Straight to one under `--sky`, which pins a weather: a pinned sky has
/// nothing to turn from.
pub fn turning(since: f32) -> f32 {
    if held_sky().is_some() {
        return 1.0;
    }

    let at = since / day() + OPENS_AT - MIDNIGHT;

    smoothstep(0.0, TURNS_OVER, at - at.floor())
}

/// What is overhead at this moment: one colour for the sky, one for the
/// cloud, and the one or two decks that cloud is drawn as. Spec 0099.
///
/// **Two decks only while it is turning.** The old sky dissolves into the
/// new one, which is what makes the change smooth, and the share of each is
/// that deck's own alpha. Outside a turn the second share is nought and
/// nothing is drawn for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overhead {
    /// The sky's own colour at the horizon, lerped between the two.
    pub sky: Vec3,
    /// And the cloud's. One tint for both decks, because a tint apiece is
    /// the dissolve tinting itself twice.
    pub cloud: Vec3,
    /// How much cloud there is, on `Weather::cover`'s scale.
    ///
    /// **A number and not a choice of picture, since engine spec 0119.** It
    /// was the one or two baked skies to draw and the share of each, because
    /// the cover was baked in and the only way from one to the next was to
    /// dissolve between them. That does not work and the pictures say so: a
    /// lid at half strength is a grey veil and not a broken sky. Now the
    /// cover is carried here and the engine cuts one field with it, so every
    /// value between two weathers is a sky that can be drawn.
    pub cover: f32,
}

/// The four named skies in order of how much cloud they carry.
///
/// **Because the list is in the order they were written and that is not the
/// order they stand in.** Clear is nought, fair 0.60, storm 0.88 and
/// overcast 1.5, so storm comes between the other two and `SKIES` has it
/// last. A cover now has to be placed between two of them to be given a
/// colour, which is a question about the order and not about the list. —
/// `tests::the_skies_are_in_order_by_cover`
pub const BY_COVER: [usize; SKIES.len()] = [0, 1, 3, 2];

/// The cover a day settles toward.
///
/// **Rolled from the whole range and not from the four names**, which is
/// what Jake asked for: *it doesn't always have to be stormy, sunny,
/// cloudy, clear blue.* Four names is four destinations, and with four of
/// them one day in four rolls the one before it and goes nowhere at all. A
/// cover repeating is a thing that does not happen.
///
/// Rolled per day and not carried over, as this spec has always said: clear
/// can follow storm, which real weather does not do and nothing here is
/// asking for a model of.
fn rolled(night: i32) -> f32 {
    let mut rng = (night as u32).wrapping_mul(0x9E37_79B9) ^ 0x5706_0066 | 1;
    rng ^= rng << 13;
    rng ^= rng >> 17;
    rng ^= rng << 5;

    let share = (rng >> 8) as f32 / (1u32 << 24) as f32;
    let (clearest, stormiest) = (
        SKIES[BY_COVER[0]].cover,
        SKIES[BY_COVER[SKIES.len() - 1]].cover,
    );

    clearest + share * (stormiest - clearest)
}

/// What colour a sky and its cloud are at a given cover.
///
/// Between the two named skies it falls between, so the four of them are
/// still the whole of what the weather looks like and everything in between
/// is on the line from one to the next.
fn tinted(cover: f32) -> (Vec3, Vec3) {
    let last = BY_COVER.len() - 1;
    let mut n = 0;
    while n < last && cover > SKIES[BY_COVER[n + 1]].cover {
        n += 1;
    }

    let (low, high) = (&SKIES[BY_COVER[n]], &SKIES[BY_COVER[n + 1]]);
    let span = high.cover - low.cover;
    let t = if span > f32::EPSILON {
        ((cover - low.cover) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let between = |a: [f32; 3], b: [f32; 3]| Vec3::from(a) + (Vec3::from(b) - Vec3::from(a)) * t;

    (between(low.sky, high.sky), between(low.cloud, high.cloud))
}

pub fn overhead(since: f32) -> Overhead {
    // a held or pinned sky is that sky exactly, with nothing to turn from
    if let Some(one) = held_sky() {
        let sky = &SKIES[one];
        let (tint, cloud) = tinted(sky.cover);

        return Overhead {
            sky: tint,
            cloud,
            cover: sky.cover,
        };
    }

    let night = nightfall(since);
    let (was, now) = (rolled(night - 1), rolled(night));
    let cover = was + (now - was) * turning(since);
    let (sky, cloud) = tinted(cover);

    Overhead { sky, cloud, cover }
}

/// Which weather it mostly is, for the things a blend does not help.
///
/// **A step where `overhead` is a fade.** Whether it thunders and whether
/// the sun is out are yes or no, and the whole of the turn is in the dark
/// anyway: the sun is down for every second of it, and a storm whose first
/// strike lands halfway through its own arrival is a storm starting.
pub fn weather(since: f32) -> &'static Weather {
    &SKIES[which_sky(since)]
}

/// The same as an index into `SKIES`, which is what the game holds its
/// pictures in.
///
/// Its own function so nothing has to find a weather in the list again by
/// its name. The order of `SKIES` is the order of the baked pictures and
/// nothing re-sorts either.
pub fn which_sky(since: f32) -> usize {
    // read once rather than once a frame. This is asked several times a
    // frame, by the backdrop, by the sun and by every strike within two
    // slots, and reading the command line allocates on each of them.
    if let Some(one) = held_sky() {
        return one;
    }

    // **Whichever of the four the cover is nearest**, since the weather is
    // a cover now and not a choice between them. What is left asking this
    // are the yes or no questions a blend does not help: whether it
    // thunders and whether the sun is out.
    let cover = overhead(since).cover;

    (0..SKIES.len())
        .min_by(|a, b| {
            (SKIES[*a].cover - cover)
                .abs()
                .total_cmp(&(SKIES[*b].cover - cover).abs())
        })
        .unwrap_or(0)
}

/// The sky something has asked to look at, from `--sky` or from `holding`.
fn held_sky() -> Option<usize> {
    #[cfg(test)]
    {
        if let Some(held) = HELD.with(|held| held.get()) {
            return Some(held);
        }
    }

    *PINNED.get_or_init(pinned_sky)
}

/// The first hour of the building's life that is both this hour and this
/// sky. Spec 0066.
///
/// **For the pictures.** A blessed picture pins an hour, and with four skies
/// an hour is no longer a frame: whichever sky the first day happens to roll
/// is the one every outdoor reference gets, and the four of them would all
/// be the same weather by accident. Nothing that runs wants this.
///
/// `None` if the sky is not one of `SKIES`, or if the weather never comes
/// nearest it inside the search.
///
/// **Two hundred days and not a fortnight, since the roll became a cover.**
/// A day used to be one of four names, so any of them came up inside a
/// fortnight almost surely. It is now a number rolled across the whole
/// range and the name is whichever of the four it is nearest, so a given
/// name at a given hour is a fifth of the days rather than a quarter, and a
/// fortnight that misses is a four per cent chance rather than a tenth of
/// one. It missed: elysium asks for a clear morning and got a fair one, and
/// since the seed is fixed it would have got one every run.
///
/// This is a search over a hash and not a wait, so the days cost nothing.
///
/// **And for the staged shot of the village**, which is the one picture this
/// building publishes with a sky in it. It was `cfg(test)` on the grounds
/// that nothing which runs wants it, which was true until spec 0071: the
/// first day this building ever has is a storm, so a shot that takes
/// whatever the clock starts on takes that storm.
pub fn under(hour: f32, sky: &str) -> Option<f32> {
    (0..200)
        .map(|n| when(hour) + day() * n as f32)
        .find(|since| weather(*since).name == sky)
}

/// How far off the cloud deck's nearest point stands, as a share of what the
/// camera sees there. Spec 0099.
///
/// **Between the field and the bodies**, which is the whole point of it
/// being its own layer. Everything hung off the eye takes a share of
/// `field::sees`: the horizon at `field::HORIZON_OUT`, 0.35; this; the moon
/// and the sun at `moon::OUT`, 0.80; and the backdrop at `BEHIND_IT_ALL`,
/// 0.9. Shares rather than metres because that number grows with the room,
/// from 420 in the garden to 682 out on the bridge.
///
/// **Four tenths, and the dome's own shape is what pins it.** The mesh
/// reaches 8 at the middle of an edge and 12 at the apex, so whatever its
/// nearest point is, its furthest is half as much again: at 0.40 the deck
/// runs from 0.40 to 0.60 and sits clear of the horizon below it and of the
/// moon's near limb at 0.66 above.
///
/// It was 160 metres, worked out as `160 / DOME`, and `DOME` is 19 where the
/// mesh's own furthest point is 12. The deck came out at 101 metres rather
/// than 160, which is nearer than the horizon: Jake, from the top of the
/// bridge, the clouds look like they cover the floor at Valhalla and
/// Heimdall. They did, and everything else past a hundred metres with them.
pub const DECK_OUT: f32 = 0.40;

/// What the deck's mesh is scaled by, for a view from `at`.
///
/// **Off `vault_rim`, which is the thing that says how far the mesh reaches
/// sideways**, rather than off a constant that happens to be near it. That
/// substitution is the whole of the fault above.
pub fn deck_scale(at: Vec3) -> f32 {
    crate::field::sees(at) * DECK_OUT / vault_rim(0.0)
}

/// How far over the ground the lumpy deck hangs. Spec 0137.
///
/// **It was three hundred metres overhead**, which on a world two
/// kilometres round is a seventh of the way to the far side: from out
/// here that is not an atmosphere, it is a second planet of cloud with
/// the first one rattling about inside it. Sixty put the shell at 1.19
/// times the radius, which from a thousand metres up reads as a skin.
///
/// **Fifty-five since spec 0140**, which put three decks in the sky.
/// Jake, looking up: *the different cloud types appear to be at the same
/// elevation*. They did. What says how high a deck is, standing under it,
/// is how big its own features are and how near the horizon it ends, and
/// both of those go by the height and not by the gap between two heights:
/// a feature of one degree on the shell is 6.3 degrees overhead at sixty
/// and 5.7 at sixty-eight, and those two decks meet the horizon two
/// degrees apart. Three decks within a factor of two of each other are
/// one deck with more in it.
///
/// **And the spread goes up and not down.** The first attempt at it put
/// them at fourteen, thirty-two and sixty-six, which separates them and
/// drops the sheet to three tree-heights over the ground. Jake, flying at
/// sixty: *from here clouds look like snow*. Seen from above, a deck that
/// close to the ground has no parallax against it left to show, so it
/// lies on the landscape rather than over it.
///
/// Thirty, fifty-five and a hundred: 11.6, 6.8 and 4.2 degrees overhead,
/// horizons 24.0, 31.5 and 40.5 degrees off, and the lowest is seven
/// tree-heights up. The top one is at the stratosphere's own top rather
/// than the troposphere's, which is where a nacreous cloud is and is what
/// the range costs: three decks each a factor apart want a threefold
/// spread of height, and `LAYERS` gives the troposphere seventy metres.
pub const DECK_UP: f32 = 55.0;

/// One deck of cloud: where it hangs, what kind of cloud it is, and how
/// it answers the weather. Spec 0140.
///
/// **A kind is a reading of one noise field and not a picture of its
/// own.** [`rolling`] gives a cloud field over the whole ball, continuous
/// and with no pole to drain at; what a kind says is which octaves of it
/// to take, where it cuts from clear to solid, how dark its own thickest
/// part gets and how pale it is drawn.
pub struct Deck {
    /// **For reading the list and not for the program**, which is why
    /// nothing outside a test asks for it. A list of three cloud decks
    /// with no names on it is three sets of numbers.
    #[allow(dead_code)]
    pub name: &'static str,
    /// How far over the ground it hangs.
    pub up: f32,
    /// What its own weather is, mixed into the sky's seed.
    ///
    /// **Because the octaves alone are not a different sky.** The coarse
    /// ones carry seven eighths of the field between them, so a deck made
    /// of three of six is the same weather as one made of all six with a
    /// little less detail on it: measured over the whole ball, the first
    /// build's sheet and lumps differed by one part in eighty-five, which
    /// is two decks of one cloud at two heights. Layers of a real sky are
    /// not the same weather drawn twice, so each gets a field of its own
    /// and the octaves say what kind of cloud is in it.
    pub own: u32,
    /// How many of [`ROLLS`] decide where it is.
    ///
    /// **Where and not what.** A field of the fine octaves alone has no
    /// large shape in it at all, so cutting one gives salt and pepper
    /// from pole to pole however it is scaled: the first build of the
    /// cirrus deck drew a planet speckled white. What the coarse octaves
    /// give is the weather's own shape, which every kind of cloud shares
    /// because they are all in the same weather.
    pub coarse: usize,
    /// And how much the fine octaves break it up, nought for none.
    ///
    /// This is what a wisp is: the same patch of weather, torn.
    pub wisps: f32,
    /// How dark its own thickest part is, against one for white.
    pub deepest: f32,
    /// What it multiplies the sky's own cloud colour by.
    pub pale: f32,
    /// Its share of the sky's own cover. The three sum to one.
    ///
    /// **A share and not a reading of it.** Each deck used to take the
    /// weather's cover with a floor and a scale of its own, so three
    /// decks on a fair day came to more cloud than the sky was ever
    /// asked for: 0.12, 0.60 and 0.34 lying over each other is nine
    /// tenths of the sky covered where the weather said six. From under
    /// it that is a busier sky; from over it, flying at ninety metres
    /// with two of them between you and the ground, it is a white sheet
    /// laid over the field. Jake: *the ground looks like snow*.
    ///
    /// What the weather says is how much of the sky has cloud in it, and
    /// that is one number for the sky and not one a deck.
    pub share: f32,
    /// How fast it goes round, against [`TURNS`]. Nought stands still.
    ///
    /// **A deck tied to the ground cannot turn.** Spec 0142: what the sea
    /// brews sits over the sea, and a shell that goes round carries it off
    /// its own water inside a minute. The decks that carry weather turn;
    /// the one that is the ground's own cloud does not.
    pub turns: f32,
    /// How much of its **standing** half's field the ground decides, nought
    /// to one. Spec 0142, and spec 0143 for which half.
    ///
    /// **Because cloud comes off water.** Jake, from a ring: *there's very
    /// little water so how could there be clouds*. At nought that half is
    /// weather, which is noise with nothing underneath it to answer to; at
    /// one it is what the ground brews, which is an ocean's sky and a
    /// desert's lack of one.
    ///
    /// Not one for any of them. A layer with no weather in it at all is
    /// the coastline printed on the sky and never anything else.
    pub brewed: f32,
    /// How finely its standing half reads the ground. Spec 0144.
    ///
    /// **One for the lowest and broader for each one up.** A deck tied hard
    /// to the ground is the ground's own shape, so three tied hard are the
    /// same shape at three heights. Reading it more broadly the higher the
    /// deck keeps all three strongly tied and still different, and is what
    /// a real sky does: a marine sheet follows a coastline and a band of
    /// cirrus follows a climate.
    pub reads: f32,
    /// And how much of its cover that standing half carries. Spec 0143.
    ///
    /// **Because a deck has to do both and one shell cannot.** What the
    /// sea brews stands over the sea; what the weather brings crosses the
    /// world. Spec 0142 gave the whole of the lowest deck to the first of
    /// those and the two above it to the second, so a desert was clear of
    /// the sheet and as overcast as anywhere in everything above it.
    ///
    /// So each deck is two shells at its own height, and this is how its
    /// cover divides between them. Shares are exponents, per
    /// [`half_cover`], so a share split in two leaves exactly what the one
    /// share left: the sky's total is untouched by where this sits.
    pub stands: f32,
    /// The most of the sky this one ever takes.
    ///
    /// **Because no single layer closes a world.** Jake, from a ring:
    /// *the globe is almost entirely covered with that layer, that would
    /// really only happen on venus or a gas giant*. An overcast sky is
    /// layers of cloud over each other, and each of them still has holes
    /// in it: a sheet that closes from pole to pole is not weather, it is
    /// an atmosphere made of cloud.
    pub most: f32,
    /// How far behind the sky's own turn it is, as a share of a day.
    ///
    /// **Because a weather does not arrive on every deck at once.** Jake:
    /// *clouds don't naturally all form at the same time*. The sky turns
    /// over a whole day, per `TURNS_OVER`, and all three decks were
    /// reading that one curve at the same instant: every cloud in the sky
    /// thickened and cleared together, which is one weather drawn three
    /// times rather than three layers of one.
    ///
    /// A deck reads the sky at its own hour instead. Under nought is
    /// ahead of it, which is what the high thin cloud does: a front shows
    /// itself in the cirrus long before the sheet closes under it.
    pub lags: f32,
}

/// The sky's decks, lowest first. Spec 0140. Jake: *clouds have layers in
/// the sky and types, cumulous, nimbus, etc*.
///
/// **Three heights and not three pictures at one height.** What a layer
/// buys is depth, and what says a deck's height from under it is how big
/// its own features are and how near the horizon it ends. Both go by the
/// height itself, so the heights have to differ by a factor and not by a
/// margin: see [`DECK_UP`] for the first build, which put them at thirty,
/// sixty and sixty-eight and drew one deck with more in it.
///
/// Thirty, fifty-five and a hundred: a feature of one degree on the shell
/// is 11.6, 6.8 and 4.2 degrees overhead, and the three meet the horizon
/// 24.0, 31.5 and 40.5 degrees off.
///
/// **And the lowest of them is not weather**, per spec 0142. The sheet is
/// the marine layer: it is the cloud the sea makes, it stands where the sea
/// is, and it does not turn. Its share of the sky's cover is larger than it
/// was and the two above it are smaller, so a world's total cloud is still
/// what the weather asked for and two fifths of it now has a reason.
pub const DECKS: [Deck; 3] = [
    Deck {
        name: "stratus",
        own: 0x51E7,
        up: 30.0,
        // the coarse octaves alone, which is a sheet rather than a shape
        coarse: 3,
        wisps: 0.0,
        deepest: 0.72,
        pale: 0.86,
        share: 0.30,
        turns: 0.6,
        most: 0.80,
        // last to arrive and last to go, which is what a sheet does
        lags: 0.22,
        brewed: 0.88,
        // the coastline itself, which is what a marine layer sits on
        reads: 1.0,
        // **Most of the sheet is the sea's own.** A marine layer is what
        // the water under it makes, and what crosses at this height is a
        // front's own low cloud rather than the sheet itself.
        stands: 0.85,
    },
    Deck {
        name: "cumulus",
        // nought, so the deck the sky already had is the sky it already
        // had
        own: 0,
        up: DECK_UP,
        coarse: ROLLS.len(),
        wisps: 0.0,
        deepest: 0.68,
        pale: 1.0,
        share: 0.45,
        turns: 1.0,
        most: 0.82,
        // nought, so the sky Jake has stood under turns on the hour it
        // always did
        lags: 0.0,
        brewed: 0.84,
        // a region rather than a coast
        reads: 0.75,
        // half and half: a cumulus day over an ocean is the ocean's, and
        // what comes over a continent with a front is the front's
        stands: 0.65,
    },
    Deck {
        name: "cirrus",
        own: 0xC19B,
        // at the stratosphere's own top, which is where a nacreous cloud
        // is and is as high as this sky can put one
        up: 100.0,
        // a patch torn into streaks, which is what a wisp is. Four and
        // not two, since two octaves at this deck's own scale is a shape
        // a third of the sky across and a wisp is smaller than the
        // weather it is in. Changing it did not move the broad soft field
        // a fair day has, so whatever draws that is not this deck's own
        // shape.
        coarse: 4,
        wisps: 0.85,
        deepest: 0.95,
        pale: 0.92,
        share: 0.25,
        turns: 1.9,
        most: 0.72,
        // ahead of the weather, which is how a front shows itself first
        lags: -0.17,
        brewed: 0.80,
        // and a climate rather than a region
        reads: 0.55,
        // mostly travelling, which is what high thin cloud is: it is the
        // front arriving and not the sea below it
        stands: 0.45,
    },
];

/// Which of a deck's two shells this is. Spec 0143.
///
/// **A deck is a height and two fields, not a height and one.** The cloud a
/// sea brews sits over that sea, so the shell carrying it cannot turn; the
/// cloud a front brings crosses the world, so the shell carrying that one
/// must. Both hang at the deck's own height and the engine orders two sky
/// runs against each other by nothing at all, per spec 0018, so they share
/// a radius and nothing is pretended about which is in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    /// What the ground under it brews. Stands still.
    Stands,
    /// What the weather brings. Crosses the world at the deck's own rate.
    Turns,
}

/// Both of them, in the order a deck is drawn.
pub const HALVES: [Half; 2] = [Half::Stands, Half::Turns];

/// Every shell in the sky, as the deck it belongs to and which half it is.
pub fn shells() -> impl Iterator<Item = (&'static Deck, Half)> {
    DECKS
        .iter()
        .flat_map(|deck| HALVES.iter().map(move |half| (deck, *half)))
}

/// How much of a half's field the ground decides.
pub fn half_brewed(deck: &Deck, half: Half) -> f32 {
    match half {
        Half::Stands => deck.brewed,
        Half::Turns => 0.0,
    }
}

/// Its own seed, so the two halves of a deck are not one field drawn twice.
pub fn half_seed(seed: u32, deck: &Deck, half: Half) -> u32 {
    match half {
        // nought for the turning half, so the deck that was the sky's own
        // weather is still exactly the weather it was
        Half::Turns => seed ^ deck.own,
        Half::Stands => seed ^ deck.own ^ 0x5A14_0C2B,
    }
}

/// And how fast it goes round. The ground's own half does not.
pub fn half_turns(deck: &Deck, half: Half) -> f32 {
    match half {
        Half::Stands => 0.0,
        Half::Turns => deck.turns,
    }
}

/// What share of the sky's cover this half takes. Spec 0143.
///
/// **The deck's share, divided.** Shares are exponents, per [`half_cover`],
/// so `s * t` and `s * (1 - t)` together leave exactly what `s` left: the
/// sky's total cover does not move when a deck is cut in two.
pub fn half_share(deck: &Deck, half: Half) -> f32 {
    match half {
        Half::Stands => deck.share * deck.stands,
        Half::Turns => deck.share * (1.0 - deck.stands),
    }
}

/// Which of them is the sky as it was before it had layers in it.
///
/// **Named once, because three places mean this deck and not the third
/// one.** It is the range every other deck's field is stretched onto, and
/// it is the picture the flat world draws its one dome with. Spec 0142
/// put a share of the sky in the ground's hands and all three were still
/// reading an index into a list that had just changed meaning.
pub const PLAIN: usize = 1;

/// And the deck itself.
pub fn plain() -> &'static Deck {
    &DECKS[PLAIN]
}

/// The height [`ROLLS`] was chosen against. Spec 0140.
///
/// **Because how big a cloud looks is not how big it is.** The noise is
/// asked of a direction, so a feature of a given angle on the shell is
/// `(radius + up) / up` times that angle overhead: 6.3 degrees for one
/// degree at sixty, and 10.9 at thirty-two. The octave sides under
/// [`ROLLS`] were picked by eye against a deck at sixty, so a deck at any
/// other height has its noise scaled to keep that meaning and the sky
/// keeps one size of cloud.
///
/// Moving the lumpy deck down to thirty-two without this made its clouds
/// nearly twice as wide overhead, and at the weather's own fair cover of
/// 0.60 what that draws is not clouds but one soft grey lid.
pub const CLOUDS_READ_AT: f32 = 60.0;

/// How fine a deck's own noise is, against [`ROLLS`].
pub fn deck_cells(deck: &Deck) -> f32 {
    // **Asked of the arcade's own world and not of this one.** Spec 0148
    // makes a deck's height a share of the radius, so a feature of a given
    // angle on the shell is the same angle overhead whatever the world
    // measures: read against this world's radius, both ends of the ratio
    // scale and the answer is the same number reached the long way.
    let home = crate::world::AROUND / std::f32::consts::TAU;
    let overhead = |up: f32| (home + up) / up.max(f32::MIN_POSITIVE);

    overhead(deck.up) / overhead(CLOUDS_READ_AT)
}

/// How much the weather varies from one side of the world to the other.
/// Spec 0140.
///
/// **Because a planet is not Venus.** `Overhead::cover` is one number for
/// the whole sky, which spec 0137 left that way on purpose: from the
/// ground you only ever see your own weather. From a ring you see all of
/// it at once, and one number closed the whole globe at the same moment.
/// Jake: *the globe is almost entirely covered with that layer, that
/// would really only happen on venus or a gas giant*.
///
/// So the cover is a share of what it is here and not everywhere. Nought
/// would be the old sky, one would be a world that is either clear or
/// solid with nothing between.
pub const SYSTEMS: f32 = 1.6;

/// How coarse that variation is: the first two octaves of [`ROLLS`],
/// which is a handful of weather systems over a whole world and not a
/// patchwork.
pub const SYSTEM_ROLLS: (usize, usize) = (1, 3);

/// Where the weather is, as a share of what the sky says it is. Spec
/// 0140.
///
/// **One field for every deck**, off the sky's own seed rather than a
/// deck's, because a front is a thing the whole column does: the layers
/// have to agree about where the weather is and differ about what kind of
/// cloud they put there.
pub fn where_the_weather_is(seed: u32, way: Vec3, span: (f32, f32)) -> f32 {
    let here = rolling_between(seed ^ 0x5157_0066, way, SYSTEM_ROLLS, 1.0);
    let through = ((here - span.0) / (span.1 - span.0).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);

    SYSTEMS * (through - 0.5)
}

/// The range that field spans over the whole world.
///
/// **Stretched, for the reason every kind of cloud is.** Two octaves of
/// value noise cluster hard about a half: unstretched, this field ran
/// 0.4 to 0.6 and multiplied the weather by nine tenths to eleven tenths,
/// which is not a weather system, it is a rounding error.
pub fn weather_spans(seed: u32) -> (f32, f32) {
    const ASKED: usize = 4096;
    const TURN: f32 = 2.399_963_2;

    let mut got: Vec<f32> = (0..ASKED)
        .map(|n| {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / ASKED as f32;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * TURN;

            rolling_between(
                seed ^ 0x5157_0066,
                vec3(round.cos() * out, up, round.sin() * out),
                SYSTEM_ROLLS,
                1.0,
            )
        })
        .collect();

    got.sort_by(f32::total_cmp);

    (got[ASKED / 50], got[ASKED - ASKED / 50 - 1])
}

/// The lowest the cut may fall, which is what keeps a hole in the world.
///
/// **Because under the clearest texel there is no weather left.**
/// `cuts_at` lays its threshold at `(RAMP_FROM / RAMP_OVER + 1 - cover) /
/// FIELD_TOPS`, so a cover past about 1.16 puts it under nought and every
/// texel on the shell is solid however clear its own sky was. The
/// weathers run to 1.5, and what that drew was a planet closed from pole
/// to pole.
pub const KEEPS_A_HOLE: f32 = 0.14;

/// The most cover a deck takes, which is the cover that cut is.
pub fn closes_at() -> f32 {
    1.0 + RAMP_FROM / RAMP_OVER - KEEPS_A_HOLE * FIELD_TOPS
}

/// What the sky is doing at a deck's own hour. Spec 0140.
///
/// **Not at yours.** A deck reads the weather [`Deck::lags`] of a day
/// behind the sky's own turn, so the three do not thicken and clear
/// together. It takes its own cloud colour from that hour too: a deck
/// still carrying yesterday's weather is yesterday's colour.
pub fn deck_overhead(deck: &Deck, since: f32) -> Overhead {
    overhead(since - deck.lags * day())
}

/// What cover a deck takes off the sky's own. Spec 0140.
///
/// **Three decks divide the sky's cover rather than each taking it.**
/// What is left clear through all of them is the product of what each
/// leaves, so a deck's share is an exponent and not a factor: at a share
/// `s` it leaves `(1 - cover)^s` clear, and the three together leave
/// `1 - cover`, which is what the weather asked for.
///
/// Past one the weather is pushing the cut past solid to take the soft
/// edges off an overcast lid, and that is passed to every deck as it is.
pub fn half_cover(deck: &Deck, half: Half, cover: f32) -> f32 {
    let share = half_share(deck, half);
    let clear = (1.0 - cover).max(0.0);
    // **And the push past solid divides with the share.** Spec 0143: it
    // was handed to every deck whole, which was right while a deck was one
    // shell. Handed whole to six it is twice the push the weather asked
    // for. On its own it moved nothing measurable at the sky's worst,
    // where the ceilings below are what bind; it is here because the
    // weather asking for one push and getting two is wrong wherever the
    // ceilings happen not to hide it.
    let mine = share / deck.share.max(f32::MIN_POSITIVE);
    let over = (cover - 1.0).max(0.0) * mine;
    // **And the most a deck ever takes is the most its halves take
    // between them.** Spec 0143: `most` is what one layer may close, and
    // it was a cap on one shell while a deck was one shell. Capping both
    // halves at it lets a deck close twice what it is allowed: measured at
    // the sky's own worst, six shells each at their deck's ceiling left
    // 0.4% of the world open, and sharing the ceiling took it back to
    // 5.7%. An exponent again, for the reason the share is one: what the
    // pair leaves clear is the product of what each leaves.
    let most = 1.0 - (1.0 - deck.most).powf(mine);

    (1.0 - clear.powf(share) + over).min(most).min(closes_at())
}

/// What a deck's own cloud field is at a direction, before it is
/// stretched. Spec 0140.
///
/// The coarse octaves say where the weather is and the fine ones tear it.
pub fn deck_field(seed: u32, way: Vec3, deck: &Deck, brewed: f32) -> f32 {
    let fine = deck_cells(deck);
    let rolled = rolling_between(seed, way, (0, deck.coarse), fine);
    // **And what the ground under it brews**, per spec 0142. Mixed into
    // the field itself rather than added to the cover, so everything
    // downstream reads it without being told: `deck_spans` stretches this
    // deck onto the sky's own range the way it stretches every other, and
    // a field that is two thirds ocean comes out with a middle in it
    // instead of lifting the whole sky.
    let place = rolled + brewed * (crate::land::brews(way, deck.reads) - rolled);

    if deck.wisps <= 0.0 {
        return place;
    }

    let torn = rolling_between(seed ^ 0x51A3, way, (3, ROLLS.len()), fine);

    place * (1.0 - deck.wisps + deck.wisps * torn * 2.0)
}

/// The range a deck's own field spans, as its fiftieth-part tails.
pub fn deck_spans(seed: u32, deck: &Deck, brewed: f32) -> (f32, f32) {
    const ASKED: usize = 4096;
    const TURN: f32 = 2.399_963_2;

    let mut got: Vec<f32> = (0..ASKED)
        .map(|n| {
            // a spiral that spaces points evenly over a ball
            let up = 1.0 - (2.0 * n as f32 + 1.0) / ASKED as f32;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * TURN;

            deck_field(
                seed,
                vec3(round.cos() * out, up, round.sin() * out),
                deck,
                brewed,
            )
        })
        .collect();

    got.sort_by(f32::total_cmp);

    (got[ASKED / 50], got[ASKED - ASKED / 50 - 1])
}

/// How far over the ground a deck hangs on this world. Spec 0148.
///
/// **[`Deck::up`] is metres on the arcade's own world**, which is where
/// every height in this sky was chosen, and this is what it comes to here.
pub fn deck_up(deck: &Deck) -> f32 {
    crate::world::scaled(deck.up)
}

/// Where the air's column stops, which is over the highest deck.
pub fn decks_top_out() -> f32 {
    let mut up = 0.0_f32;
    let mut n = 0;

    while n < DECKS.len() {
        if DECKS[n].up > up {
            up = DECKS[n].up;
        }
        n += 1;
    }

    crate::world::scaled(up)
}

/// How finely the shell is cut, round and from pole to pole.
///
/// It is built once and never again, being a shell on the world rather
/// than a dome scaled to your eye, so this is as fine as the picture
/// wants rather than as coarse as a frame can afford.
pub const SHELL_ROUND: u32 = 128;
pub const SHELL_RINGS: u32 = 64;

/// The clouds as a shell on the world. Spec 0137.
///
/// **Two sided**, since you are under it on the ground and over it from
/// the air, and the engine culls back faces.
///
/// The picture goes on by `shell_at`, about the world's own pole, so the
/// stretched end of it sits over the antipode: from the arcade that is
/// through the planet and from above it is behind the planet. The drain
/// has nowhere to be.
pub fn shell_mesh(up: f32) -> blitzkit::mesh::MeshData {
    let out = crate::world::radius() + up;

    let mut mesh = blitzkit::mesh::MeshData::surface(SHELL_ROUND, SHELL_RINGS, |u, v| {
        let round = u * std::f32::consts::TAU;
        let down = v * std::f32::consts::PI;

        vec3(
            down.sin() * round.cos(),
            down.cos(),
            down.sin() * round.sin(),
        ) * out
    });

    // **Longitude against latitude, since spec 0138.** It was the disc
    // `shell_at` gives, which is equal-area and takes its whole rim to the
    // one point under the arcade's feet: see `rolling` for what that drew.
    // This map has no such point, and the noise behind it is three
    // dimensional, so each pole is a row of one value.
    //
    // **And the map is the one `surface` already laid down.** The position
    // above is `u` round and `v` down, so reading the angles back off the
    // vertex hands back the same two numbers everywhere but the seam, where
    // it hands back the wrong one: `surface` closes a turn with a second
    // column of vertices at `u = 1`, and an angle folded into nought and a
    // turn puts that column at nought instead. One quad wide, running the
    // whole picture backwards, which drew as a band of vertical streaks from
    // pole to pole down every deck. Jake, from a ring: *what's that vertical
    // striping*.
    //
    // What a vertex does need is its normal, which `surface` leaves at
    // nought wherever `u` has collapsed, and that is both poles.
    for vertex in mesh.vertices.iter_mut() {
        let at = vec3(vertex.position[0], vertex.position[1], vertex.position[2]);

        vertex.normal = at.normalize_or(Vec3::Y).to_array();
    }

    mesh.two_sided()
}

/// One layer of air: how far over the ground its top is, and what colour
/// it lends the sky there. Spec 0137.
///
/// **A layer is a colour and a height and not a thickness.** It had one,
/// and four thicknesses meeting at three heights is four rings painted
/// round the planet: each layer began at its full share and ended at
/// nothing, so every boundary was a step. How much air there is at a
/// height is one curve over the whole column, written once in [`fades`],
/// and what a layer says is what colour that air is.
pub struct Layer {
    pub name: &'static str,
    pub top: f32,
    pub tint: [f32; 3],
}

/// The air, in layers, outermost first. Jake: there should be a
/// stratosphere, a lithosphere, all the layers of atmosphere.
///
/// **Outermost first, which is the order a sounding reads coming down and
/// the order [`air_mesh`] builds its shells in.** The engine's spec 0018
/// draws a shape's far side and then its near side, and these are one
/// shape, so the far pass walks them in the order they are built:
/// furthest first, which is what blending wants. The near pass walks the
/// same way, which is the wrong way round for the near side and is a
/// tenth of a tenth of an error at this thinness.
///
/// **The heights are a lie, like the moon's size.** Earth's layers against
/// its radius are 0.002, 0.008, 0.013 and 0.094, which on a world 318
/// metres through would be half a metre, two, four and thirty: an
/// atmosphere you could not see from outside and could not stand in. These
/// are spread so that each reads as its own band at the limb, and the
/// lowest is the one the cloud shell sits in.
///
/// So is the falloff: see [`THINS`].
///
/// **The lithosphere is the ground**, which is drawn already and is the
/// thing all of this is wrapped round.
pub const LAYERS: [Layer; 4] = [
    Layer {
        name: "thermosphere",
        top: 168.0,
        tint: [0.30, 0.26, 0.62],
    },
    Layer {
        name: "mesosphere",
        top: 132.0,
        tint: [0.26, 0.34, 0.76],
    },
    Layer {
        name: "stratosphere",
        top: 100.0,
        tint: [0.42, 0.60, 0.94],
    },
    Layer {
        name: "troposphere",
        top: 70.0,
        tint: [0.74, 0.86, 1.0],
    },
];

/// Where a layer's own top is, as a share of the air's whole height. Spec
/// 0148.
///
/// **A share and not a height, since the air's height is the world's.** The
/// numbers in [`LAYERS`] are metres on the arcade's own world and
/// [`air_up`] is what they come to here, so anything comparing a place in
/// the column against a layer has to be asking in shares or it is comparing
/// this world's metres against the arcade's.
pub fn tops_at(n: usize) -> f32 {
    LAYERS[n].top / LAYERS[0].top
}

/// And where its bottom is, which is the top of the one below it, as the
/// same share.
///
/// **Named off [`tops_at`] and not `stands_on`**, which is what this was
/// while it answered in metres. The unit changed and nothing about the type
/// could say so: the one test reading it went on subtracting a share from a
/// metre and comparing the answer to a colour.
pub fn starts_at(n: usize) -> f32 {
    LAYERS.get(n + 1).map(|_| tops_at(n + 1)).unwrap_or(0.0)
}

/// How much of itself a metre of air at the ground lends.
///
/// **Tuned against the limb and not against the column.** It was 0.0012,
/// which came from a stack of shells whose alpha the engine's spec 0120
/// multiplied by up to eight where a ray caught one edge on: the limb was
/// opaque because of that term rather than because of any depth. Spec 0122
/// took the term out and integrates the real column, and at 0.0012 the
/// brightest part of the limb covered four tenths, so the stars behind the
/// planet's rim shone through the air. Jake: make the limb drown them.
pub const DENSEST: f32 = 0.0069;

/// How fast it thins going up.
///
/// **Two and a half, where the limb and the picture meet.** The limb and
/// the face of the planet are one ray at two slants, so how much thicker
/// one is than the other is geometry and the only lever on it is this: a
/// steeper curve puts the air in a shallow band, which drowns the stars at
/// the rim without hazing the face. The ceiling is the picture. The row is
/// eight bits, and the air halfway up writes `(1/2)^THINS` of its 255: at
/// two and a half that is 45, at four it is 15 and at nine it rounds away
/// to nothing, so the middle of the column would be quantised out.
/// `tests::the_air_is_layers_with_no_step_between_them` holds the floor of
/// that.
///
/// **Not an exponential, because this air has a top and that one does
/// not.** Earth's falls off by a factor of e every eight and a half
/// kilometres and is still there at a hundred; the star box stands just
/// past [`air_up`] and air with anything left in it against that is a hard
/// edge painted round the planet. A power of the height left ends at
/// nothing exactly where the air does.
pub const THINS: f32 = 2.5;

/// How much of itself a metre of air lends at a height, where `up` is the
/// share of [`air_up`] that height is.
///
/// **One curve for the whole column and not one a layer.** Each layer used
/// to begin at its own thickness and fade to nothing at its own top, which
/// put a step at every boundary: what that drew was a target with four
/// rings in it, the outermost a dark band with an edge against space. What
/// a layer says is its colour. How much air there is is this, and it is
/// the same function from the ground to the top.
///
/// **Per metre and not per shell**, since the engine's spec 0122. The air
/// is one surface now and what each pixel asks for is the thickness at a
/// height, which the engine's own integral walks along the ray.
pub fn thick(up: f32) -> f32 {
    // **Per metre, and the column is the world's.** Spec 0148 makes the
    // air's height a share of the radius, so a world 670 times the arcade's
    // has 670 times the column: at the same density per metre its air is
    // opaque, and a frame from six kilometres up over one came back as flat
    // haze with the ground nowhere in it. Divided by the same scale, the
    // whole column comes to what it comes to on the arcade's own world, and
    // the air reads the same from the ground of any of them.
    //
    // Which is also the only reading of it that keeps [`DENSEST`]'s own
    // tuning meaning anything: it was tuned against a limb, and a limb is
    // the whole column seen edge-on.
    let home = crate::world::AROUND / std::f32::consts::TAU;
    let densest = DENSEST * home / crate::world::radius();

    densest * (1.0 - up.clamp(0.0, 1.0)).powf(THINS)
}

/// What [`air_tints`] multiplies its alpha by, and what the instance
/// divides its own by to put back.
///
/// **Because the picture is eight bits and this air is thinner than one
/// of them.** A metre of air lends a thousandth of itself at the ground
/// and a millionth at the top; written straight that is a 1 and a 0 out of
/// 255, so nearly all of the column rounded away to nothing and what was
/// left was a handful of hard steps. Written against the air at the ground
/// the texel halfway up is a 94 and only the top two or three round away,
/// which are the ones that should be nothing anyway.
/// `tests::the_air_is_layers_with_no_step_between_them` holds it.
///
/// Off `thick` rather than a number beside it, so that moving [`DENSEST`]
/// or [`THINS`] cannot leave this behind.
pub fn gain() -> f32 {
    1.0 / thick(0.0).max(f32::MIN_POSITIVE)
}

/// Which layer a height is in, where `up` is the share of [`air_up`].
pub fn layer_of(up: f32) -> usize {
    let over = up.clamp(0.0, 1.0);

    LAYERS
        .iter()
        .enumerate()
        .rev()
        .find(|(which, _)| over <= tops_at(*which))
        .map(|(which, _)| which)
        .unwrap_or(0)
}

/// What colour the air lends at a height, where `up` is the share of
/// [`air_up`].
///
/// **A layer's own tint at its top, and the one under it at its bottom.**
/// A colour that held across a layer and changed at its edge is the same
/// ring the thickness used to paint, in hue rather than in weight. Run
/// this way the two sides of a boundary agree on the colour there, and
/// what the whole column comes to is one gradient whose landmarks are the
/// named colours.
pub fn tints(up: f32) -> [f32; 3] {
    let which = layer_of(up);
    let over = up.clamp(0.0, 1.0);
    let (bottom, top) = (starts_at(which), tops_at(which));
    let through = ((over - bottom) / (top - bottom)).clamp(0.0, 1.0);
    let own = LAYERS[which].tint;
    let under = LAYERS.get(which + 1).map(|low| low.tint).unwrap_or(own);

    [0, 1, 2].map(|channel| under[channel] + (own[channel] - under[channel]) * through)
}

/// How far over the ground the air goes at all, which is its outermost
/// layer's own top.
///
/// **Read off `LAYERS` rather than written again.** The star box is sized
/// to clear the air and the fade out of the day is timed against it, and a
/// second number for the same height is how those come apart.
pub fn air_up() -> f32 {
    crate::world::scaled(LAYERS[0].top)
}

/// How far from `eye` the furthest thing hung in the sky stands.
///
/// **One number, because three things read it.** The star box has to stand
/// past everything so that nothing is outside the stars; the sun has to
/// hang inside the star box for the same reason; and the camera has to see
/// past the box's own corners or they clip and leave black wedges. Three
/// accounts of how far out the sky goes is how the sun came to be hung at
/// eight tenths of `field::sees`, which from orbit is sixteen thousand
/// metres, while the stars stood at seventeen hundred. Jake, after a lap:
/// *i was there for a while and couldn't find the sun*. It was behind
/// them.
///
/// Both terms are named even though the moon's is always the larger, since
/// which of them wins is a fact about two numbers that have nothing to do
/// with each other.
pub fn sky_reaches(eye: Vec3) -> f32 {
    let out = (eye - crate::world::middle()).length();

    (out + crate::world::radius() + air_up()).max(out + crate::moon::orbit() + crate::moon::ball())
}

/// How big the star box is drawn, against [`sky_reaches`].
///
/// Twice over, a cube's own half being half its scale, and a tenth again
/// so that its faces clear the furthest thing rather than cutting through
/// it.
pub const STARS_OUT: f32 = 2.2;

/// How far out the sun hangs on a world with a middle, against the same.
///
/// Inside the box, which is the whole of the number: a cube's nearest face
/// stands at half its scale and every other direction is further, so a
/// twentieth under that is in front of the stars whichever way you look.
pub const SUN_HANGS: f32 = 1.05;

/// How much further the camera sees than the star box reaches. Spec 0156.
///
/// **A far plane exactly on the box's corner takes the whole sky away.**
/// This was `sky_needs` itself until 2026-12-03: the box's corner and the
/// camera's reach were the same expression, so every vertex of the box sat
/// on the plane and rounding decided whether it was inside. Riding the
/// moon's ring at radius 213451, where the eye moves 2,668 m a frame and
/// lands somewhere new each time, the box was dropped whole in most frames
/// and drawn whole in the rest. Counted over twelve frames in a patch of
/// sky away from the planet, the stars came to 78, 132, 146, 0, 0, 0, 0,
/// 0, 0, 0, 321, 337 bright pixels. Jake: *the stars and sun and moon
/// flash*.
///
/// Measured rather than chosen. At a ten-thousandth of clearance the box is
/// there or gone frame by frame with nothing in between, at a thousandth it
/// is nearly always there, and from a twentieth on it never goes. A tenth
/// is the first round number past that, and it is the one `STARS_OUT`
/// already uses for the same job one layer down.
///
/// The box and the camera are two questions that only happen to have
/// similar answers, which is why this is a number of its own rather than a
/// factor folded into either.
pub const SKY_CLEARS: f32 = 1.1;

/// How far the camera has to see for all of that to be drawn.
///
/// The box's own corner, which is its half extent through three, and
/// [`SKY_CLEARS`] past it so that the corner is inside what the camera
/// sees rather than on the edge of it.
pub fn sky_needs(eye: Vec3) -> f32 {
    if !crate::world::round() {
        return 0.0;
    }

    sky_corner(eye) * SKY_CLEARS
}

/// How far the star box's own corner stands from the eye. Spec 0156.
///
/// **Named because two things ask it**: what the camera has to see, above,
/// and the test that the one clears the other.
pub fn sky_corner(eye: Vec3) -> f32 {
    sky_reaches(eye) * STARS_OUT * 0.5 * 3.0f32.sqrt()
}

/// Which layer of the air you are standing in, or what is past the last
/// of them. Spec 0137.
///
/// **So the names are load bearing.** A run of heights with a word beside
/// each is a table nobody checks; a readout that says which one you are in
/// is read every time somebody flies, and `--where` says it.
pub fn air_at(eye: Vec3) -> &'static str {
    if !crate::world::round() {
        return "sky";
    }

    let up = crate::world::over_the_ground(eye);

    LAYERS
        .iter()
        .rev()
        .find(|layer| up <= layer.top)
        .map(|layer| layer.name)
        .unwrap_or("space")
}

/// How many texels the air's own picture has from the ground to its top.
///
/// Sixty-four, read with filtering on, so what the engine's integral sees
/// is a line between two of them rather than a step at each. It was one
/// texel a shell when the air was shells and the shells read one each; now
/// a pixel's ray crosses as much of the row as its own slant gives it.
pub const AIR_ROW: usize = 64;

/// The air's own picture: a row from the ground to the top of the air,
/// carrying what colour that air lends and how much of it there is per
/// metre. Spec 0137 on the engine's spec 0122.
///
/// **A row and not a stack.** The engine draws the air as one surface and
/// walks the column itself, so what it wants is the air at a height rather
/// than a shell's share of it.
pub fn air_tints() -> blitzkit::texture::TextureData {
    let mut pixels = Vec::with_capacity(AIR_ROW * 4);

    for n in 0..AIR_ROW {
        // the middle of this texel's own band, so the row stands for the
        // whole of the air rather than for its two ends
        let up = (n as f32 + 0.5) / AIR_ROW as f32;

        for channel in tints(up) {
            pixels.push((channel.clamp(0.0, 1.0) * 255.0) as u8);
        }

        pixels.push(((thick(up) * gain()).clamp(0.0, 1.0) * 255.0) as u8);
    }

    blitzkit::texture::TextureData::from_pixels(AIR_ROW as u32, 1, pixels)
}

/// How finely the air's own sphere is cut. Coarser than the cloud's, there
/// being no picture laid on it: what it is for is a silhouette.
pub const AIR_ROUND: u32 = 64;
pub const AIR_RINGS: u32 = 32;

/// Where the air's column stops, as a share of [`air_up`]. Spec 0137 on
/// the engine's spec 0122.
///
/// **The cloud deck, because the deck is inside the air and the air is
/// one surface in front of everything.** Run to the ground, the whole
/// column lands on the cloud where only the part above it is actually in
/// front of it: at `DECK_UP` of `air_up` that is 28 per cent of cover
/// laid on a deck that should have 7, and what it draws is a planet with
/// its weather washed out of it. Jake, from a ring: *from orbit, clouds
/// aren't visible*.
///
/// **What is given up is the air under the deck**, which is what you
/// would see through a hole in the cloud from above. It was drawn as a
/// second shell under the deck and it cannot be: the engine orders a
/// translucent surface against its own two sides and not against another
/// mesh, so a shell at the deck's own radius is drawn over it as often as
/// under it. Six per cent of cover on ground seen through a gap is the
/// price of weather you can see at all.
pub fn air_stops_at() -> f32 {
    decks_top_out() / air_up()
}

/// The air itself, as a sphere at `out`. Spec 0137 on the engine's spec
/// 0122.
///
/// **One surface, where this was thirty-six.** A shell contributes nothing
/// outside the radius where a ray grazes it and its whole depth just
/// inside, so each one drew its own arc and you could count them at the
/// limb. The engine works the column out from the ray instead, and what
/// the geometry has to do is say where the air is.
///
/// **And one side of it, where every shell carried both.** What a fragment
/// returns is the whole column on its own ray, so a sphere drawn two sided
/// lays the whole column down twice: the first build of this read as an
/// opaque blue shroud over the planet, and the planet's own face through
/// it. One side is the near hemisphere, which is in front of the ground
/// and covers the whole of the disc.
///
/// The eye is never inside it. [`aloft`] is nothing until the eye is over
/// [`air_up`], which is this sphere's own radius, so the air is only ever
/// drawn from outside and the near face is the one there is.
/// `tests::the_air_is_one_sphere_at_its_own_top` holds both halves.
pub fn air_mesh(out: f32) -> blitzkit::mesh::MeshData {
    let mut shell = blitzkit::mesh::MeshData::surface(AIR_ROUND, AIR_RINGS, |u, v| {
        let round = u * std::f32::consts::TAU;
        let down = v * std::f32::consts::PI;

        vec3(
            down.sin() * round.cos(),
            down.cos(),
            down.sin() * round.sin(),
        ) * out
    });

    for vertex in shell.vertices.iter_mut() {
        let way = vec3(vertex.position[0], vertex.position[1], vertex.position[2]);

        vertex.normal = way.normalize_or(Vec3::Y).to_array();
    }

    shell
}

/// How fast the shell turns and about what. Spec 0137.
///
/// **The weather turns with the world rather than sliding across a
/// picture**, which is what weather does on a planet and what keeps the
/// disc's own stretched end pinned over the antipode.
///
/// The rate is the old drift's: standing at the pole the sky from the
/// zenith to the horizon is 32.7 degrees of shell, and `WEATHER` crossed
/// the whole of it in about a minute, which is this.
///
/// **Tilted off the pole, because the arcade stands on it.** A shell
/// turning about the world's own axis spins the cloud round your zenith
/// where you live and moves it nowhere. Twenty degrees gives the zenith a
/// third of the rate the rest of the sky has, and keeps the stretched cap
/// within forty-six degrees of the antipode, which is further than anybody
/// standing on this side can see.
pub const TURNS: f32 = 0.0095;
pub const TILTS: f32 = 20.0;

pub fn shell_turn(since: f32, rate: f32) -> glam::Quat {
    let axis = glam::Quat::from_rotation_z(TILTS.to_radians()) * Vec3::Y;

    glam::Quat::from_axis_angle(axis, since * TURNS * rate)
}

/// How far out of the air you are, nought on the ground and one past the
/// top of it. Spec 0137.
///
/// **What decides whether the sky is a sky or a space.** The day's own
/// colour is right under the clouds and wrong above them: the planet has a
/// skin of weather and nothing beyond it, so what is behind the globe from
/// out there is black with stars in it. Jake's call.
///
/// It opens at the air's own top and is done where the stars begin, so the
/// day's colour has gone out before one of them is lit. That is what makes
/// the two a crossing rather than a swap: see `starlit`.
pub fn aloft(eye: Vec3) -> f32 {
    if !crate::world::round() {
        return 0.0;
    }

    smoothstep(
        air_up(),
        crate::world::scaled(OUT_AT),
        crate::world::over_the_ground(eye),
    )
}

/// Where the stars come up, and where they are all the way up.
///
/// **They begin where the day's colour has already gone**, which is what
/// `aloft` is done at. Two bands back to back meeting at black, so there is
/// no height at which a blue sky is replaced by a field of stars: it goes
/// dark first and then they are there.
///
/// This is not an elegance. The stars have to be opaque to be drawn before
/// anything see-through is, which is the whole of the restructure below,
/// and an opaque thing cannot cross-fade with what is behind it.
pub const OUT_AT: f32 = 275.0;
pub const OUT_BY: f32 = 450.0;

pub fn starlit(eye: Vec3) -> f32 {
    if !crate::world::round() {
        return 0.0;
    }

    smoothstep(
        crate::world::scaled(OUT_AT),
        crate::world::scaled(OUT_BY),
        crate::world::over_the_ground(eye),
    )
}

/// The sky itself, as a picture: white at the horizon and deepening toward
/// the apex. Spec 0099.
///
/// **A gradient and not a flat colour**, because a flat dome reads as a lid
/// and the one thing everybody knows about a sky is that it is deeper
/// overhead. The weather's own `sky` is the pale end, at the horizon, and
/// this darkens away from it: a multiply can take a channel down and not
/// up, so what is written here has to be the brightest the sky ever is and
/// the lean has to go the other way.
///
/// Laid on as a disc seen from below, like the cloud, so the middle of the
/// picture is the apex. Small, because there is nothing in it to resolve.
pub fn sky_wash() -> blitzkit::texture::TextureData {
    const WIDE: u32 = 128;
    // what the apex comes to against the horizon, per channel. Blue holds
    // and the other two fall, which is what deepens it rather than simply
    // darkening it.
    const APEX: [f32; 3] = [0.62, 0.76, 1.0];

    let mut pixels = Vec::with_capacity((WIDE * WIDE * 4) as usize);
    for y in 0..WIDE {
        for x in 0..WIDE {
            let (u, v) = (x as f32 / WIDE as f32, y as f32 / WIDE as f32);
            let out = ((u - 0.5) * (u - 0.5) + (v - 0.5) * (v - 0.5)).sqrt();
            // **How far down the sky this pixel is, and not how far out the
            // picture it is.** The two were one number while `disc_at`
            // spent its radius evenly. It does not: at level a pixel is
            // under a quarter of the way out now, so read off the radius
            // this band of sky was the whole of the deepening and the sky
            // was one blue from the apex to the ground.
            let from_middle = (down_at(out) / std::f32::consts::PI).min(1.0);
            // eased, so the band at the horizon is wide and the deepening
            // happens over the part of the sky anybody is looking at
            let overhead = 1.0 - smoothstep(0.0, 1.0, from_middle);

            for apex in APEX {
                pixels.push(((1.0 + (apex - 1.0) * overhead) * 255.0) as u8);
            }
            pixels.push(255);
        }
    }

    blitzkit::texture::TextureData::from_pixels(WIDE, WIDE, pixels)
}

/// A cloud deck, as a picture to wrap round the inside of a dome. Spec 0099.
///
/// Value noise over a few octaves, wrapped the way round the dome so the seam
/// does not show, and taken through a hard curve: a soft gradient of grey is
/// haze, and what this wants is cloud with edges and breaks between.
///
/// **White, with the cloud in its alpha.** Where the whole sky was one
/// opaque picture this carried both colours and the breaks were painted in;
/// now the breaks are see-through and what shows through them is the sky
/// itself, one layer back, with the sun and the moon in between. That also
/// puts the cloud's colour on the instance rather than in the texture, so it
/// lerps from one weather to the next instead of popping.
/// How fast the picture spreads with the angle down from straight up.
///
/// The picture goes on as a disc seen from below: straight up is the middle
/// of it and a direction's angle from there is a radius. What is left to
/// choose is how fast that radius grows, and the choice is the whole of
/// whether a cloud comes out round.
///
/// **It was the angle itself, and that stretches.** A ring of sky a degree
/// wide at `down` is `sin(down)` of a circle round, and a ring of picture
/// at `out` is `out` round, so spending the radius evenly gives the two
/// directions different scales: `down / sin(down)`, which is 1.57 at level
/// and 6.13 at the limb from four hundred metres. Read off the dome's own
/// parameter rather than off the angle, as it was, that came to 2.36 and
/// 4.73. Low cloud was drawn taller than it was wide, combed along a line
/// out of the apex, and the weather drifting through that comb is what
/// reads as a turn. Jake: the clouds seem to rotate around an axis.
///
/// **`SPREADS * tan(down / 2)` has no stretch in it at all**, being the
/// stereographic projection. Its price is that the radius grows as
/// `sec(down / 2)` squared, so how far down it can be told the truth is
/// set by how much radius there is, and past `TRUE_TO` it is a straight
/// run to the edge that stretches badly. Told the truth only as far as
/// thirty degrees under level, that run was seven to fifteen times and
/// worse than what it replaced: Jake, from two hundred metres, the clouds
/// have some serious defects.
///
/// So it is told as far as the limb from four hundred metres up, which is
/// as high as anybody flies, and the sixty-four degrees past that are
/// behind the world. An eighth, which is what that costs, and the bill for
/// it is in `SKY` and the octaves under it.
pub const SPREADS: f32 = 0.1149;

/// How far down it is told, as the angle from straight up.
///
/// A hundred and fifty-four degrees, which is the limb from four hundred
/// metres up: `world::dips_by` of that, under level. Everything past it is
/// the far side of the world's own edge from any height anybody flies at.
///
/// **It is what `SPREADS` is for.** The two are one choice and they have
/// to agree: `SPREADS` times `tan` of half of this is `told_out`, which
/// has to land just under the half a radius the picture has. A wider
/// `SPREADS` stops short of here and a narrower one wastes the picture. —
/// `tests::the_picture_has_no_stretch_in_it_where_it_is_told`
const TRUE_TO: f32 = 2.687_807;

/// And how far out the told part reaches, which is where the rest starts.
fn told_out() -> f32 {
    SPREADS * (TRUE_TO * 0.5).tan()
}

pub fn disc_at(down: f32) -> f32 {
    if down <= TRUE_TO {
        return SPREADS * (down * 0.5).tan();
    }

    let told = told_out();

    told + (0.5 - told) * (down - TRUE_TO) / (std::f32::consts::PI - TRUE_TO)
}

/// And backwards, for the picture, which has to know how far up the sky
/// each of its pixels will land to know what weather to paint there.
///
/// **The inverse and not a second opinion.** The two are one question
/// asked from either end: a disc that reached the rim at its edge and a
/// picture whose heaviest cloud sat at its edge agreed only because both
/// said a fifth, and moving one of them is what this file is for. —
/// `tests::the_picture_and_the_dome_read_the_same_sky`
pub fn down_at(out: f32) -> f32 {
    let told = told_out();

    if out <= told {
        return 2.0 * (out / SPREADS).atan();
    }

    TRUE_TO + (out - told) / (0.5 - told) * (std::f32::consts::PI - TRUE_TO)
}

/// Spec 0099's ramp, as the four numbers it is actually made of.
///
/// **Written down because the picture and the cut both run it**, one
/// forwards when the field is baked and one backwards when a cover is turned
/// into where the engine cuts that field. Two places meaning one thing, so
/// it is named once: the ramp lives here and neither of them writes 1.6 or
/// 0.25 again.
const RAMP_OVER: f32 = 1.6;
const RAMP_FROM: f32 = 0.25;
const RAMP_ARRIVES: f32 = 1.9;
const OVERHEAD_LIFT: f32 = 0.18;

/// The most the field can come to: the noise at one, plus the overhead term
/// at its own most.
///
/// The picture's alpha is eight bits between nought and one, so the field is
/// stored divided by this and the cut is scaled to match. Nothing else needs
/// to know.
const FIELD_TOPS: f32 = 1.0 + OVERHEAD_LIFT / RAMP_OVER;

/// Where the engine cuts the field for a given cover, per engine spec 0119.
///
/// **This is the whole of what a weather is now.** It used to be a choice
/// between four baked pictures, and a cover between two of them was a sky
/// that could not be drawn. Here it is a number: the field is one picture
/// and the cover says how far down it the cloud begins.
///
/// Exactly spec 0099's ramp rearranged, which is what lets one picture draw
/// what four used to. `alpha` was
/// `min(clamp(cloud * 1.6 - 0.25 - (1 - cover) * 1.6 + overhead * 0.18, 0, 1) * 1.9, 1)`,
/// and with the field holding `cloud + overhead * 0.18 / 1.6` that is
/// `clamp((field - at) / over, 0, 1)` for the two below. The inner clamp
/// falls out: where it would bite, the outer one is already at one. —
/// `tests::the_cut_draws_what_the_bake_drew`
pub fn cuts_at(cover: f32) -> blitzkit::renderer::scene::Cut {
    blitzkit::renderer::scene::Cut {
        at: (RAMP_FROM / RAMP_OVER + (1.0 - cover)) / FIELD_TOPS,
        over: 1.0 / (RAMP_OVER * RAMP_ARRIVES) / FIELD_TOPS,
    }
}

/// How wide the shell's own picture is, and how tall. Spec 0138.
///
/// **Two across for one down**, which is what a map of longitude against
/// latitude wants: 360 degrees one way and 180 the other.
///
/// Half the dome's width, and it loses nothing by it. The sky anybody
/// stands under is the inner 32.7 degrees of down angle from the arcade,
/// which here is the top eighteen per cent of the rows and every column,
/// and a map like this crowds its texels toward the poles rather than
/// spending them there. The arcade stands on one of those poles.
pub const SHELL_WIDE: u32 = 2048;
pub const SHELL_TALL: u32 = 1024;

/// How many cells a side the cloud's own noise has, coarsest first. Spec
/// 0138.
///
/// **Measured against the sphere and not against a picture.** The finest
/// is a cell every 1/96th of the way across the ball, which is about six
/// tenths of a degree and three texels of [`SHELL_WIDE`].
pub const ROLLS: [f32; 6] = [6.0, 12.0, 24.0, 48.0, 96.0, 192.0];

/// One lattice point of the cloud's noise, hashed rather than stored.
///
/// **No grid, because a grid in three dimensions is 28 megabytes at the
/// finest octave** where the flat one's was two. A hash gives the same
/// value for the same point every time it is asked, which is all a grid
/// was for.
fn jumbled(seed: u32, x: i32, y: i32, z: i32) -> f32 {
    let mut hash = seed
        ^ (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as u32).wrapping_mul(0xC2B2_AE3D);

    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2545_F491);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0x27D4_EB2F);
    hash ^= hash >> 16;

    hash as f32 / u32::MAX as f32
}

/// Value noise in three dimensions, at `at`, on a lattice `cells` across.
fn lumped(seed: u32, at: Vec3, cells: f32) -> f32 {
    let on = at * cells;
    let (fx, fy, fz) = (on.x.floor(), on.y.floor(), on.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy, sz) = (ease(on.x - fx), ease(on.y - fy), ease(on.z - fz));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let corner = |dx, dy, dz| jumbled(seed, ix + dx, iy + dy, iz + dz);
    let along = |dy, dz| mix(corner(0, dy, dz), corner(1, dy, dz), sx);
    let across = |dz| mix(along(0, dz), along(1, dz), sy);

    mix(across(0), across(1), sz)
}

/// How much cloud there is in a given direction. Spec 0138.
///
/// **Asked of the direction and not of a place on a picture**, which is the
/// whole of why it exists. A picture laid on a sphere as a disc takes its
/// entire rim to one point, and every meridian brings a different texel to
/// that point: spec 0137 called it a comb and named it the price of equal
/// area, written when nobody could get far enough out to look at it. Jake,
/// from a ring: *the clouds on the planet look like they're draining at the
/// south pole*.
///
/// Noise in three dimensions has no such point. It is continuous over the
/// whole ball by construction, so a map of it closes at its own seam and
/// its poles are a cap of one value rather than a scar.
/// The same, out of some of the octaves rather than all of them. Spec
/// 0140.
///
/// **This is what a kind of cloud is.** The coarse octaves alone are a
/// sheet, every octave is a lump with detail on it, and the fine ones
/// alone are a wisp. One field read three ways, so no two decks are the
/// same cloud in two places.
///
/// The share each octave carries is its own, counted from the coarsest of
/// all and not from the coarsest taken, so the octaves a kind leaves out
/// are left out rather than renumbered.
pub fn rolling_between(seed: u32, way: Vec3, rolls: (usize, usize), fine: f32) -> f32 {
    let way = way.normalize_or(Vec3::Y);
    let mut cloud = 0.0;
    let mut weight = 0.0;

    for (n, cells) in ROLLS.iter().enumerate().take(rolls.1).skip(rolls.0) {
        let share = 1.0 / (1 << n) as f32;

        cloud += lumped(seed.wrapping_add(n as u32 * 0x9E37), way, cells * fine) * share;
        weight += share;
    }

    cloud / weight.max(f32::MIN_POSITIVE)
}

/// What a kind's field is stretched onto, which is the whole field's own
/// range. Spec 0140.
///
/// **So that one cut serves every deck.** `cuts_at` reads the weather's
/// cover and hands the engine one threshold, and the sky has one weather:
/// a deck that answered it on a range of its own would be a second
/// weather with no name.
fn stretched(raw: f32, mine: (f32, f32), onto: (f32, f32)) -> f32 {
    let through = (raw - mine.0) / (mine.1 - mine.0).max(f32::MIN_POSITIVE);

    onto.0 + through * (onto.1 - onto.0)
}

/// The shell's own cover, as longitude against latitude. Spec 0138.
///
/// **Its own picture and not the dome's**, which is what dropping the disc
/// costs. The dome stands in the middle of its own sky and a disc is the
/// right map for that; the shell is a ball you can get outside of.
///
/// The field and the shade are worked out exactly as [`clouds`] works them
/// out, because what the engine is handed has to mean the same thing: spec
/// 0119's cut reads the alpha and `aim` reads the colour.
/// Which of the sky's shells a deck's half is, in the order [`DECKS`] and
/// [`HALVES`] put them. Spec 0153.
///
/// **One place says the order**, because a game building a list of pictures
/// and a game reading it are two places, and an index is exactly the thing
/// that comes apart between them.
pub fn faced_at(deck: &Deck, half: Half) -> usize {
    let which = DECKS
        .iter()
        .position(|one| one.name == deck.name)
        .unwrap_or(0);
    let side = HALVES.iter().position(|one| *one == half).unwrap_or(0);

    which * HALVES.len() + side
}

/// How steeply a cloud's own field is read as relief. Spec 0153.
///
/// **Because a cut-out has no thickness and a field has a slope.** A deck is
/// one surface with a hole in it, so however deep the field runs under a
/// cloud the cloud is flat: from under it, a ceiling with a pattern. Jake:
/// *clouds should grow and shrink, they should have thickness. cumulous
/// clouds should look fluffy for instance.*
///
/// A stack of slices was the first answer and the wrong one. From above it
/// reads as a mound; from underneath, which is where anybody stands, you see
/// the slices edge-on and it reads as a stack of plates, and five of them
/// took the frame's work from 7.5 ms to 9.46 against a budget of 8.33.
/// Relief costs no geometry and no fill at all: one picture a half, and the
/// sun does the rest.
pub const BUMPS: f32 = 16.0;

/// The relief a deck's own field gives it. Spec 0153.
///
/// **Off the same field the cover is cut from**, through `shell_deep`, or
/// the light falls on a cloud that is not where the cloud is.
///
/// Half the cover's own size, because what this carries is the field's slope
/// and the slope of a thing is smoother than the thing.
pub fn shell_bumps(sky: u32, deck: &Deck, half: Half) -> blitzkit::texture::TextureData {
    let brewed = half_brewed(deck, half);
    let seed = half_seed(sky, deck, half);
    let mine = deck_spans(seed, deck, brewed);
    let onto = deck_spans(
        half_seed(sky, plain(), Half::Turns),
        plain(),
        half_brewed(plain(), Half::Turns),
    );
    let weather = weather_spans(sky);
    let size = (SHELL_WIDE / 2, SHELL_TALL / 2);
    let (wide, tall) = size;
    let mut pixels = Vec::with_capacity((wide * tall * 4) as usize);

    for row in 0..tall as i64 {
        for column in 0..wide as i64 {
            let deep = |along: i64, down: i64| {
                shell_deep(
                    seed,
                    deck,
                    shell_at(size, column + along, row + down),
                    mine,
                    onto,
                    weather,
                    brewed,
                )
            };

            // the slope either way, over two texels, which is the same
            // difference a fragment's own derivative would take
            let along_u = (deep(1, 0) - deep(-1, 0)) * 0.5;
            let along_v = (deep(0, 1) - deep(0, -1)) * 0.5;
            let lean = vec3(-along_u * BUMPS, -along_v * BUMPS, 1.0).normalize_or(Vec3::Z);

            pixels.extend_from_slice(&[
                ((lean.x * 0.5 + 0.5) * 255.0) as u8,
                ((lean.y * 0.5 + 0.5) * 255.0) as u8,
                ((lean.z * 0.5 + 0.5) * 255.0) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, tall, pixels)
}

pub fn shell_clouds(sky: u32, deck: &Deck, half: Half) -> blitzkit::texture::TextureData {
    let brewed = half_brewed(deck, half);
    let seed = half_seed(sky, deck, half);
    // this kind's own range and the whole field's, which it is stretched
    // onto so that one cut serves every deck. **Once and not once a
    // texel**: asked inside the loop it is four thousand noise lookups
    // two million times over, and the game never finished starting.
    let mine = deck_spans(seed, deck, brewed);
    // **The plain deck's turning half**, which is the field every other is
    // stretched onto and is the sky as it was before any of this.
    let onto = deck_spans(
        half_seed(sky, plain(), Half::Turns),
        plain(),
        half_brewed(plain(), Half::Turns),
    );
    let weather = weather_spans(seed);
    // **And the ground's own half is drawn smaller.** Spec 0143: most of
    // that field is `land::brews`, whose finest octave is twelve cells over
    // the whole ball, so a picture four times the area of what it carries
    // is four times the work at startup for nothing.
    let (mut wide, mut tall) = match half {
        Half::Turns => (SHELL_WIDE, SHELL_TALL),
        Half::Stands => (SHELL_WIDE / 2, SHELL_TALL / 2),
    };
    let mut levels = Vec::new();

    // **Every level drawn from the field and not averaged down from the
    // one above it.** A mip of a cut-out is the fault this picture had
    // from a ring: the engine halves a level by averaging four texels,
    // and an average of a field is not the field. The holes in a broken
    // sky average away into the mean, the mean sits near the cut, and at
    // the distance a planet is seen from the whole shell came back as one
    // pale sheet however scattered the cloud on it was. Drawn at each
    // size the field keeps its own spread, so a hole is still a hole
    // three levels down.
    loop {
        levels.push(blitzkit::texture::MipLevel {
            width: wide,
            height: tall,
            pixels: shell_cover(seed, deck, (wide, tall), mine, onto, weather, brewed),
        });

        if wide.max(tall) == 1 {
            break;
        }

        wide = (wide / 2).max(1);
        tall = (tall / 2).max(1);
    }

    blitzkit::texture::TextureData { levels }
}

/// The shell's cover at one size, as rgba. Spec 0138.
/// Which way a texel of a shell's picture looks, for a column and a row of a
/// picture that size.
///
/// **One place, because the cover and the relief read the same field.** Spec
/// 0153 draws a bump map off this field's own gradient, and a second copy of
/// the mapping is a relief that lights a cloud which is not there.
fn shell_at(size: (u32, u32), column: i64, row: i64) -> Vec3 {
    let (wide, tall) = size;
    let down = (row.rem_euclid(tall as i64) as f32 + 0.5) / tall as f32 * std::f32::consts::PI;
    let round = (column.rem_euclid(wide as i64) as f32 + 0.5) / wide as f32 * std::f32::consts::TAU;

    vec3(
        down.sin() * round.cos(),
        down.cos(),
        down.sin() * round.sin(),
    )
}

/// And how deep the field is at a direction, before the cut reads it. Spec
/// 0153 asks this of a texel's neighbours; [`shell_cover`] asks it of the
/// texel itself.
fn shell_deep(
    seed: u32,
    deck: &Deck,
    way: Vec3,
    mine: (f32, f32),
    onto: (f32, f32),
    weather: (f32, f32),
    brewed: f32,
) -> f32 {
    let cloud = stretched(deck_field(seed, way, deck, brewed), mine, onto)
        + where_the_weather_is(seed, way, weather);
    // how far up the sky this is, which here is the latitude itself rather
    // than something read back out of a radius
    let down = way.y.clamp(-1.0, 1.0).acos();
    let overhead = (1.0 - down / std::f32::consts::FRAC_PI_2).max(0.0);

    (cloud + overhead * OVERHEAD_LIFT / RAMP_OVER) / FIELD_TOPS
}

fn shell_cover(
    seed: u32,
    deck: &Deck,
    size: (u32, u32),
    mine: (f32, f32),
    onto: (f32, f32),
    weather: (f32, f32),
    brewed: f32,
) -> Vec<u8> {
    let (wide, tall) = size;
    let mut pixels = Vec::with_capacity((wide * tall * 4) as usize);

    for row in 0..tall {
        let down = (row as f32 + 0.5) / tall as f32 * std::f32::consts::PI;

        for column in 0..wide {
            let round = (column as f32 + 0.5) / wide as f32 * std::f32::consts::TAU;
            let way = vec3(
                down.sin() * round.cos(),
                down.cos(),
                down.sin() * round.sin(),
            );
            // **And where the weather is**, per `where_the_weather_is`:
            // the sky's cover is what it is here and not everywhere.
            let cloud = stretched(deck_field(seed, way, deck, brewed), mine, onto)
                + where_the_weather_is(seed, way, weather);
            // how far up the sky this is, which here is the latitude itself
            // rather than something read back out of a radius
            let overhead = (1.0 - down / std::f32::consts::FRAC_PI_2).max(0.0);
            let field = (cloud + overhead * OVERHEAD_LIFT / RAMP_OVER) / FIELD_TOPS;
            let thick = smoothstep(0.30, 0.72, cloud);
            let deep = ((1.0 + (deck.deepest - 1.0) * thick) * 255.0) as u8;

            pixels.extend_from_slice(&[deep, deep, deep, (field.clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }

    pixels
}

pub fn clouds(seed: u32) -> blitzkit::texture::TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // the grid each octave is smoothed from, wrapping in u so the two edges of
    // the picture meet round the back of the dome
    // **Six octaves and not four**, per spec 0099. A coastline is smooth and
    // a cloud edge is not: the finest octave was 96 cells over the whole sky,
    // so the outline of every break was a curve a few cells long with nothing
    // ragged about it. The two added here are what fur it up, and they carry
    // a sixteenth and a thirty-second of the weight between them, so the
    // shape of the weather is unchanged and only its edges move.
    let octaves: Vec<(usize, Vec<f32>)> = [48usize, 96, 192, 384, 768, 1536]
        .iter()
        .map(|side| {
            let side = *side;
            let cells = (0..side * side)
                .map(|_| (next() % 1024) as f32 / 1024.0)
                .collect::<Vec<_>>();

            (side, cells)
        })
        .collect();

    let at = |cells: &[f32], side: usize, u: f32, v: f32| {
        let (x, y) = (u * side as f32, v * side as f32);
        let (ix, iy) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        // smoothstep, so the grid does not show as diamonds
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let get = |gx: usize, gy: usize| cells[(gy % side) * side + (gx % side)];
        let (a, b) = (get(ix, iy), get(ix + 1, iy));
        let (c, d) = (get(ix, iy + 1), get(ix + 1, iy + 1));

        (a + (b - a) * sx) * (1.0 - sy) + (c + (d - c) * sx) * sy
    };

    let mut pixels = Vec::with_capacity((SKY * SKY * 4) as usize);
    for y in 0..SKY {
        for x in 0..SKY {
            let (u, v) = (x as f32 / SKY as f32, y as f32 / SKY as f32);
            // The picture goes on the dome as a disc seen from below, so the
            // apex is the middle of it and the rim is a circle round it.
            // This is how far out from that middle a pixel sits.
            let out = ((u - 0.5) * (u - 0.5) + (v - 0.5) * (v - 0.5)).sqrt();

            // **Every texel, corners and all.** `disc_at` never goes past a
            // half, so the four corners looked like a fifth of the picture
            // nobody could sample. They are: the weather goes over by
            // sliding the disc across the picture, so within a minute the
            // disc is nowhere near the middle and its edge is out in them.
            // Left out, that was a black wedge the size of the sky.

            let mut cloud = 0.0;
            let mut weight = 0.0;
            for (n, (side, cells)) in octaves.iter().enumerate() {
                let share = 1.0 / (1 << n) as f32;
                cloud += at(cells, *side, u, v) * share;
                weight += share;
            }
            cloud /= weight;

            // How far up the sky this pixel lands, which is not the way up
            // the picture it looks.
            //
            // Taken the other way the heaviest cloud was round the horizon
            // and the darkest slate was directly overhead, which is a storm
            // seen from above.
            let overhead = (1.0 - down_at(out) / std::f32::consts::FRAC_PI_2).max(0.0);

            // **The field, and no weather in it.** Engine spec 0119: what
            // the picture holds is how much cloud there is to be had at this
            // texel, and where the cloud begins in that is the cut the sky
            // is drawn with. Everything that used to be baked four times is
            // baked once.
            let field = (cloud + overhead * OVERHEAD_LIFT / RAMP_OVER) / FIELD_TOPS;
            // **How much cloud, which is the whole of the weather.**
            //
            // Written as the storm's own `- 0.25` with a term that is
            // nothing at a cover of one, rather than as a bias worked out
            // from the cover. The two are the same number in arithmetic and
            // not in f32: `- 1.85 + 1.6` is a hair off `- 0.25`, and that
            // hair moved a few hundred pixels of three blessed pictures
            // under a sky nobody had changed.
            //
            // At nought the term cannot reach the clamp from any value
            // `cloud` takes, since the noise is at most one and `overhead`
            // at most 0.18, so a clear sky is clear everywhere rather than
            // nearly clear.
            // **And the ramp itself is no longer here.** It was
            // `heavy` then `alpha`, two slopes and a bias applied to the
            // noise with the weather's cover in the middle of them, and
            // that is exactly what `cuts_at` hands the engine instead. The
            // reasoning that chose those numbers is still worth having and
            // is kept where they are named.

            // **And how dark the cloud is, off the noise and not off the
            // alpha.** Spec 0099.
            //
            // The picture was flat white with the whole of the weather in
            // its alpha, and a flat tint behind a clean outline against a
            // flat sky is a map: Jake read it as an atlas of continents,
            // and that is what it was. What the old opaque picture had and
            // this had lost is shading inside the cloud, which came for
            // free while the colour ramped from the sky's to the cloud's.
            //
            // Off `cloud` rather than off `alpha`, because `alpha`
            // saturates: under a deck at full cover it is one almost
            // everywhere, so a shade read from it is flat exactly where
            // there is most cloud to shade. The noise underneath has its
            // range back.
            //
            // Thickness doing both jobs is also what it does in the air. A
            // thin edge passes light and reads bright; a deep belly stops
            // it and reads dark from underneath. `DEEPEST` is what the
            // thickest comes to against the thinnest, and it is the number
            // to turn if the cloud reads flat or reads sooty.
            const DEEPEST: f32 = 0.68;
            let thick = smoothstep(0.30, 0.72, cloud);
            let deep = ((1.0 + (DEEPEST - 1.0) * thick) * 255.0) as u8;

            pixels.extend_from_slice(&[deep, deep, deep, (field * 255.0) as u8]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(SKY, SKY, pixels)
}

/// The dome the sky is painted on: a half sphere seen from inside.
///
/// Wound the opposite way round to everything else this building turns, which
/// is what puts its faces towards the middle. `turned` winds for a barrel,
/// seen from outside, and a sky is the one surface here that is only ever seen
/// from within.
///
/// Not two sided. That was the first answer and it is the fault this building
/// has fought four times: two surfaces in one plane, both on show. Every
/// triangle had a twin a hair away facing the other way, the depth test picked
/// between them by rounding, and the sky came out in patches of cloud and
/// patches of unlit dark.
/// How far out the vault's rim is at a given angle round.
///
/// The square the garden is, and not a circle round it: a round dome over a
/// square garden has to overhang the sides to reach the corners.
///
/// Named because the mesh is built from it and the tests measure against it,
/// and a test that works the shape out for itself is a second account of the
/// shape.
pub fn vault_rim(round: f32) -> f32 {
    (DEEP * 0.5 / round.cos().abs().max(1e-3)).min(SPAN * 0.5 / round.sin().abs().max(1e-3))
}

/// How much the sky is scaled by from where you stand.
///
/// **Asked of the engine, because the engine decides it.** The sky is
/// handed over as a backdrop now and the renderer sizes it to sit inside
/// the far plane, per the engine's spec 0086. This file used to choose
/// 22 and the two
/// tests that matter, that the sky never ends inside the ground and that
/// it clears every wall round the garden, measured that 22. Once the
/// renderer took the decision those tests went on passing and neither was
/// about the sky any more.
///
/// Only the tests want it, the same as `when` above: nothing that runs
/// asks how big the sky is, because nothing that runs decides.
#[cfg(test)]
pub fn sky_scale(at: Vec3) -> f32 {
    blitzkit::renderer::backdrop_scale(&dome_mesh(0.0).bounds(), crate::field::sees(at))
}

/// The sky, turned `by` radians.
///
/// The turn is in the picture and not in the transform, which it was until
/// the rim became a square. A circle does not care how far round it is
/// turned; a square swings its corners out, and this one swung them eleven
/// metres into the room behind the wall, where a pale blue panel hung in the
/// middle of the solar system. The test for the rim passed throughout,
/// because it measured the mesh and the rotation was not in the mesh.
///
/// So the mesh stands still and the clouds go round it. Spec 0042 is what
/// makes that cheap: the water next door is written over every frame and this
/// is a thousand vertices against its six thousand.
/// How far below the rim the sky carries on, as a share of the quarter
/// turn from rim to apex.
///
/// **All of it, so the sky is a sphere and not a dome.** It was a fifth,
/// which puts the lip 18 degrees under level: plenty while the ground is
/// flat, because ground fills every direction below you and the lip is
/// never reached.
///
/// A round world has a limb, and you see past it. The angle down to it is
/// `acos(R / (R + h))`, so at 120 metres up it is already 43 degrees and at
/// 400 it is 64, and every direction past it had nothing drawn in it at
/// all: Jake flew over the village and found a black wedge the size of the
/// sky, which was the clear colour showing through the gap between the
/// dome's rim and the world's edge. Spec 0136.
///
/// One is the whole quarter turn, so `v` runs from straight down to the
/// apex and there is no direction left over. A number that merely grew
/// would be wrong again at the next height.
pub const SKIRT: f32 = 1.0;

/// How far up the dome the rim's square has become a circle.
///
/// Low, because the creases are worst overhead and the only thing the
/// square buys is the overhang at the rim.
pub const ROUNDS_BY: f32 = 0.34;

pub fn dome_mesh(by: f32) -> blitzkit::mesh::MeshData {
    // Forty rings rather than twenty four, because `SKIRT` took the span
    // from 1.2 quarter turns to 2.0 and the same count over a longer run is
    // a coarser sky overhead, which is the half anybody looks at.
    let mut mesh = blitzkit::mesh::MeshData::surface(48, 40, |u, v| {
        let round = u * std::f32::consts::TAU;
        // **It carries on under the horizon.** v nought used to be the rim,
        // which is a sky that stops at your eye level: from a doorway with
        // the garden beyond it there was a black strip along the horizon,
        // under the rim and over nothing, because the field's ground is
        // only drawn while you stand out in it. A backdrop that covers
        // half the view is not a backdrop. The engine's spec 0086.
        //
        // v nought is `SKIRT` below the rim now and v one is still the top.
        // Taken the other way round the apex came out at the bottom and the
        // whole sky was a bowl hanging over the garden with black between it
        // and the walls.
        let v = v * (1.0 + SKIRT) - SKIRT;
        let up = (v * std::f32::consts::FRAC_PI_2).sin();
        let out = (v * std::f32::consts::FRAC_PI_2).cos();
        // and the rim traces the garden's own square rather than a circle
        // round it, because a round dome over a square garden has to overhang
        // the sides to reach the corners. Nineteen across against a garden of
        // sixteen, it reached eleven metres east, which was invisible while
        // the room through there had a ceiling at 2.7 and was a sail hanging
        // in the middle of the solar system the day that ceiling went to
        // eight. Spec 0015 did not break this; it uncovered it.
        // **Square at the rim and round overhead.** Carried all the way
        // to the apex, that square puts four creases up the sky, one
        // from each corner, and the shading jumps across every one of
        // them because the surface genuinely folds there. Jake, from out
        // on the bridge at dusk: it has angles, it should be smooth.
        //
        // The square is only needed where the dome has to reach the
        // garden's corners, which is at the rim. It is given up as the
        // dome rises, and by `ROUNDS_BY` the cross section is a circle
        // and there is nothing left to crease.
        //
        // **To the circle inside the square, not the one round it.**
        // The circle through the corners is wider than the square's own
        // sides, so easing to it made the dome broader at head height
        // than at its rim: an overhang, whose underside you could see
        // from the field as a great pale arc cutting across the sky.
        // Jake's two pictures of it. Easing inward instead, the radius
        // only ever falls going up, which is what a dome is.
        // **Spec 0152 rounded this on a ball and spec 0155 took the mesh
        // away from the ball entirely**, so the branch is gone again: the
        // round world's backdrop is a plain sphere now and nothing on a ball
        // reads this.
        let rounds = (v / ROUNDS_BY).clamp(0.0, 1.0);
        let rounds = rounds * rounds * (3.0 - 2.0 * rounds);
        let inside = DEEP.min(SPAN) * 0.5;
        let wide = vault_rim(round) * (1.0 - rounds) + inside * rounds;

        vec3(
            round.cos() * wide * out,
            DOME_UP * up,
            round.sin() * wide * out,
        )
    });

    // The normals off the shape itself rather than averaged off the faces.
    //
    // The forty-nine vertices at the apex are all in one place, so the
    // triangles between them have no area and every normal there came out of
    // a cross product made of rounding. Forty-eight of them pointed down and
    // the one at the seam pointed up, which drew a dark spoke out of the top
    // of the sky.
    //
    // A half ellipsoid of DOME by DOME_UP by DOME has its outward normal at
    // a point along that point over the square of each axis, and this is the
    // one surface here only ever seen from within, so it is the other way
    // about. At the apex that is straight down, with no special case for it
    // and nothing left to round.
    for vertex in mesh.vertices.iter_mut() {
        let [x, y, z] = vertex.position;
        let out = vec3(
            x / (DOME * DOME),
            y / (DOME_UP * DOME_UP),
            z / (DOME * DOME),
        );

        vertex.normal = (-out).normalize_or_zero().to_array();

        // and the picture laid on as a disc seen from below rather than
        // wrapped round like a map of the world.
        //
        // Wrapped, every one of the forty-eight columns ran into the apex and
        // the whole top edge of the picture was wedged into one point: it
        // drew a dark star over the middle of the sky, which is the part of
        // it you lie in the garden and look at. The middle of a disc is a
        // point to begin with, so there is nothing there to pinch, and the
        // seam goes with it: the two sides of the picture that used to meet
        // round the back now fall on the same line of texels.
        //
        // The angle down from the apex gives the radius, so the scale is even
        // from the middle out. Only the circle inside the picture is used and
        // the four corners are not, which is a fifth of it spent on having no
        // pole.
        let round = z.atan2(x);
        // **The angle this ring stands at, and not the direction of this
        // vertex.** `disc_at` is written about the angle down from
        // straight up, which is not how far up a vertex sits in the mesh:
        // the dome is twelve tall and eight wide. So the ellipsoid is
        // undone here.
        //
        // **Round and not square.** Below the rim the cross section is
        // `vault_rim`'s square, so a vertex at a corner is further out and
        // lower in the sky than one on a side at the same ring. Read off
        // the vertex, that puts a different radius on every one of the
        // forty-eight columns and draws a crease up each: Jake, from two
        // hundred metres with an overcast on, *the clouds have some
        // serious defects*. Taken off `y` alone it is one radius a ring,
        // which is what it was before any of this and what the square was
        // always left out of.
        let up = (y / DOME_UP).clamp(-1.0, 1.0);
        let along = (1.0 - up * up).max(0.0).sqrt();
        let out = disc_at((DEEP.min(SPAN) * 0.5 * along).atan2(DOME_UP * up));

        vertex.uv = [0.5 + out * round.cos(), 0.5 + out * round.sin()];
    }

    // and the weather goes over by moving the picture across it, in both
    // directions. `by` is the time, and the two rates are `WEATHER` and
    // `DRIFT`.
    for vertex in mesh.vertices.iter_mut() {
        vertex.uv[0] += by * WEATHER;
        vertex.uv[1] += by * DRIFT;
    }

    mesh
}

// **Where the sky springs from is no longer the garden's to say.** It
// sprang from `springs`, a little under the top of these walls and above
// every ceiling next door, and `dome_at` stood it over this room. Spec
// 0040 gave the field a sky of its own and the building had two, each
// plainly visible from under the other, so there is one now: drawn round
// the eye at `field::SKY_BY` times this size, springing from the ground.
// `vault_at` went with them, since it measured the old vault from the old
// middle.

/// The gravel, as the four strips of it round the pond.
///
/// Four and not one. One quad over the whole garden is laid over the water as
/// well, and the pond came out as an empty stone frame with gravel in the
/// bottom of it: the water is a hair below the ground and the ground was on
/// top of it.
pub fn beds(reaches: f32) -> Vec<(Vec3, Vec2)> {
    let middle = at(reaches);
    let half = half();
    let (water, size, _) = pond(reaches);
    let stone = size * 0.5 + Vec2::splat(KERB);
    let (west, east) = (middle.x - half.x, middle.x + half.x);
    let (south, north) = (middle.z - half.y, middle.z + half.y);
    let (wet_w, wet_e) = (water.x - stone.x, water.x + stone.x);
    let (wet_s, wet_n) = (water.z - stone.y, water.z + stone.y);

    vec![
        // west of the water, the full depth of the garden
        (
            vec3((west + wet_w) * 0.5, 0.0, middle.z),
            vec2(wet_w - west, half.y * 2.0),
        ),
        // east of it, likewise
        (
            vec3((east + wet_e) * 0.5, 0.0, middle.z),
            vec2(east - wet_e, half.y * 2.0),
        ),
        // and the two ends, which only run between those
        (
            vec3((wet_w + wet_e) * 0.5, 0.0, (south + wet_s) * 0.5),
            vec2(wet_e - wet_w, wet_s - south),
        ),
        (
            vec3((wet_w + wet_e) * 0.5, 0.0, (north + wet_n) * 0.5),
            vec2(wet_e - wet_w, north - wet_n),
        ),
    ]
}

/// Flat shading, by giving every triangle its own three corners.
///
/// `compute_normals` averages a face's normal into the corners it shares, which
/// is right for a barrel and wrong for a stone: a boulder of twelve facets
/// shaded smooth is a potato. A rock is the one thing in this garden whose
/// faces you are meant to see.
pub fn faceted(mesh: blitzkit::mesh::MeshData) -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    let mut vertices = Vec::with_capacity(mesh.indices.len());

    for triangle in mesh.indices.as_chunks::<3>().0 {
        let corners = [
            mesh.vertices[triangle[0] as usize],
            mesh.vertices[triangle[1] as usize],
            mesh.vertices[triangle[2] as usize],
        ];
        let (a, b, c) = (
            Vec3::from(corners[0].position),
            Vec3::from(corners[1].position),
            Vec3::from(corners[2].position),
        );
        let normal = (b - a).cross(c - a).normalize_or_zero().to_array();

        for corner in corners.iter() {
            vertices.push(Vertex::new(corner.position, normal, corner.uv));
        }
    }

    let indices = (0..vertices.len() as u32).collect();

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// How many facets a stone is cut into, round and from pole to pole.
///
/// Few. A stone of a hundred faces is a ball with a texture problem; what makes
/// it read as rock is being able to count the planes.
pub const CUT_ROUND: u32 = 11;
pub const CUT_STEPS: u32 = 7;

/// How far a stone wanders off round, as a share of its radius.
pub const WANDER: f32 = 0.30;

/// How far a stone is out of round at a point on it.
///
/// Three waves rather than noise, because a stone wants a shape and not a
/// texture: a boulder is a few big planes meeting at edges, and a sum of
/// octaves gives it a rind of warts instead.
///
/// Every wave is a whole number of turns round and a whole number of halves
/// from pole to pole, so the two seams close: a wander that does not come back
/// to itself leaves a crack up the side of the stone and a tear at the top.
pub fn wander(seed: u32, u: f32, v: f32) -> f32 {
    wandered(seed, u, v, WANDER)
}

/// The same, by a given amount: a stone wanders further than a pad of foliage.
pub fn wandered(seed: u32, u: f32, v: f32, by: f32) -> f32 {
    use std::f32::consts::{PI, TAU};

    let mut state = seed | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        state
    };

    let mut out = 0.0;
    let mut weight = 0.0;

    for n in 0..3 {
        let round = 1.0 + (next() % 3) as f32;
        let up = 1.0 + (next() % 2) as f32;
        let phase = (next() % 360) as f32 / 360.0 * TAU;
        let share = 1.0 / (1.0 + n as f32);

        out += (u * TAU * round + phase).sin() * (v * PI * up).sin() * share;
        weight += share;
    }

    out / weight * by
}

/// How far a stone leans off its own axis, as a share of its height.
pub const ROCK_LEANS: f32 = 0.24;

/// Which way a stone leans a given way up itself, and how far.
///
/// A function of the way up alone, which is the only kind of wandering that can
/// move a pole. Roundness that varies with u has to come back to nothing at the
/// top and the bottom or the stone is torn open there, so on its own it leaves
/// a lump that is still a ball in outline: pinched at two points, the same
/// width every way across. What makes the outline lopsided is leaning the whole
/// of it over, and a lean takes the poles with it.
pub fn tip(seed: u32, v: f32) -> Vec2 {
    use std::f32::consts::{PI, TAU};

    let mut state = seed.wrapping_mul(2_654_435_761) | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        state
    };

    let angle = (next() % 360) as f32 / 360.0 * TAU;
    let belly = 0.4 + (next() % 100) as f32 / 125.0;
    let way = vec2(angle.cos(), angle.sin());

    // a lean, and a belly on one side of it
    way * ((v - 0.5) * ROCK_LEANS + (v * PI).sin() * ROCK_LEANS * belly * 0.5)
}

/// How fine a picture of granite is drawn.
pub const GRAIN: u32 = 256;

/// What its ground is mixed at: the shade, how far that wanders, and the
/// warmth laid over it.
///
/// **Named because the bridge mixes the same stone.** Spec 0054's deck runs
/// out of gravel at its foot and has to match the bank beside it, which is
/// this granite under `aim::RUBBLE`. Written out there as well, the two
/// would drift the first time either was touched.
pub const STONE: f32 = 0.47;
pub const STONE_GRAIN: f32 = 0.04;
pub const STONE_TINT: [f32; 3] = [0.98, 0.97, 0.94];

/// Granite, which is what a runestone is actually cut from.
///
/// **Jake, 2026-11-05: the stone could have a stony texture, whatever kind
/// of rock they were actually made of.** Uppland's are granite and gneiss
/// almost without exception, and granite is the one that reads at arm's
/// length: coarse salt and pepper, pale feldspar and glassy quartz with
/// black mica through it.
///
/// **Grains and not noise.** A per-texel jitter is sand, and sand at this
/// size is television static. What says granite is countable crystals, so
/// these are drawn as a few thousand blobs of one to three texels in four
/// minerals, over a ground that is none of them.
///
/// And the lichen, because a stone that has stood in a field since the
/// eleventh century has some. Two or three soft patches, pale and barely
/// green, which is also what stops the speckle reading as a uniform
/// fabric.
pub fn granite(seed: u32) -> blitzkit::texture::TextureData {
    let n = GRAIN;
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;

    // the ground the crystals sit in
    let mut pixels = vec![0u8; (n * n * 4) as usize];

    for at in 0..(n * n) as usize {
        let shade = STONE + roll(next()) * STONE_GRAIN;

        for (c, of) in STONE_TINT.iter().enumerate() {
            pixels[at * 4 + c] = (shade * of * 255.0) as u8;
        }
        pixels[at * 4 + 3] = 255;
    }

    let mut blob = |x: i32, y: i32, across: i32, colour: [f32; 3]| {
        for dy in -across..=across {
            for dx in -across..=across {
                if dx * dx + dy * dy > across * across {
                    continue;
                }

                let (at_x, at_y) = ((x + dx).rem_euclid(n as i32), (y + dy).rem_euclid(n as i32));
                let at = ((at_y as u32 * n + at_x as u32) * 4) as usize;

                for (c, of) in colour.iter().enumerate() {
                    pixels[at + c] = (of * 255.0).min(255.0) as u8;
                }
            }
        }
    };

    // feldspar, quartz and mica, in that order of how much there is
    // **Closer together than a mineral chart would have them.** At the
    // true spread, mica at 0.17 against feldspar at 0.70, a stone two
    // metres off reads as camouflage and whatever is carved into it is
    // lost in the noise. What granite looks like at the distance you
    // stand from a runestone is mid grey with a fine mottle through it.
    for (how_many, across, colour) in [
        (2600, 2, [0.60, 0.575, 0.535]),
        (1500, 1, [0.52, 0.525, 0.535]),
        (1700, 1, [0.33, 0.32, 0.30]),
        (500, 2, [0.40, 0.385, 0.36]),
    ] {
        for _ in 0..how_many {
            let x = (roll(next()) * n as f32) as i32;
            let y = (roll(next()) * n as f32) as i32;
            let size = if roll(next()) > 0.72 {
                across + 1
            } else {
                across
            };
            let lit = 0.82 + roll(next()) * 0.4;

            blob(
                x,
                y,
                size,
                [colour[0] * lit, colour[1] * lit, colour[2] * lit],
            );
        }
    }

    // and the lichen over it, soft enough that it is weather and not paint
    for _ in 0..3 {
        let (at_x, at_y) = (roll(next()) * n as f32, roll(next()) * n as f32);
        let across = n as f32 * (0.10 + roll(next()) * 0.09);

        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let off = ((x as f32 - at_x).powi(2) + (y as f32 - at_y).powi(2)).sqrt();

                if off > across {
                    continue;
                }

                let share = (1.0 - off / across).powi(2) * 0.5;
                let at = ((y as u32 * n + x as u32) * 4) as usize;

                for (c, of) in [0.62f32, 0.66, 0.52].iter().enumerate() {
                    let was = pixels[at + c] as f32 / 255.0;

                    pixels[at + c] = ((was * (1.0 - share) + of * share) * 255.0) as u8;
                }
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

/// One stone, carved: a lump the size of a unit, a third of it meant to be
/// under the gravel.
pub fn rock_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::{PI, TAU};

    faceted(blitzkit::mesh::MeshData::surface(
        CUT_ROUND,
        CUT_STEPS,
        |u, v| {
            // wound the way `turned` winds, which is for looking at from
            // outside
            let round = -u * TAU;
            let up = v * PI;
            let out = (0.5 + wander(seed, u, v)) * up.sin();
            let lean = tip(seed, v);

            vec3(
                round.cos() * out + lean.x,
                -up.cos() * 0.5,
                round.sin() * out + lean.y,
            )
        },
    ))
}

/// How much of a stone is under the gravel.
///
/// A third. Set on the surface they are pebbles on a tray, and the one thing
/// every account of this says is that a stone has to look like it came up out
/// of the ground rather than having been put down on it.
pub const BURIED: f32 = 0.34;

/// How many cuts there are, and so how many stones are the same stone.
pub const CUTS: [u32; 3] = [0x4E21, 0x91C7, 0x2BD5];

/// A group of stones: where its middle is from the middle of the garden, which
/// way round it is set, how big it is and how many stones it has.
#[derive(Clone, Copy)]
pub struct Group {
    pub about: Vec2,
    pub turn: f32,
    pub size: f32,
    pub stones: usize,
}

/// Where the groups are.
///
/// In the open gravel, which in this garden is the south strip and the east
/// one: the pond takes the middle and the walk round it takes a body's width
/// outside that, and what is left either side of the water is a corridor and
/// not a place to put anything.
///
/// Three groups of three, three and two. Odd numbers, and never the same
/// number twice, which is the one rule every account of these gardens agrees
/// on.
pub const GROUPS: [Group; 3] = [
    Group {
        about: vec2(2.2, -5.4),
        turn: 0.4,
        size: 1.0,
        stones: 3,
    },
    Group {
        about: vec2(-4.2, -5.6),
        turn: 2.3,
        size: 0.82,
        stones: 3,
    },
    Group {
        about: vec2(5.8, -0.5),
        turn: -1.1,
        size: 0.7,
        stones: 2,
    },
];

/// The stones of a group: where each sits from its middle, how big it is and
/// which cut it is.
///
/// One tall, one low and broad, one small, and the small one nearer the tall
/// one than the broad one is. Three of a size evenly spaced is a bus queue, and
/// what this is meant to read as is two things, one of which is two things.
const SET: [(Vec2, Vec3, usize); 3] = [
    (vec2(0.0, 0.0), vec3(0.60, 1.18, 0.52), 0),
    (vec2(0.84, -0.40), vec3(0.98, 0.44, 0.82), 1),
    (vec2(-0.30, 0.46), vec3(0.42, 0.62, 0.38), 2),
];

/// One stone as it stands.
pub struct Stone {
    /// Where it meets the gravel.
    pub at: Vec3,
    /// How wide, how tall and how deep, before any of it is buried.
    pub size: Vec3,
    pub turn: f32,
    /// Which of the cuts it is.
    pub cut: usize,
}

/// Every stone in the garden.
pub fn rocks(reaches: f32) -> Vec<Stone> {
    let middle = at(reaches);

    GROUPS
        .iter()
        .flat_map(|group| {
            let (sin, cos) = group.turn.sin_cos();

            SET.iter()
                .take(group.stones)
                .enumerate()
                .map(move |(n, (off, size, cut))| {
                    // turned about the group's middle, so no two groups are
                    // the same group seen from the same side
                    let off =
                        vec2(off.x * cos - off.y * sin, off.x * sin + off.y * cos) * group.size;

                    Stone {
                        at: vec3(
                            middle.x + group.about.x + off.x,
                            0.0,
                            middle.z + group.about.y + off.y,
                        ),
                        size: *size * group.size,
                        // and each stone turned again, so the same cut used
                        // twice is not the same stone twice
                        turn: group.turn + n as f32 * 1.9,
                        cut: *cut,
                    }
                })
        })
        .collect()
}

/// How far a stone stands out of the ground.
pub fn stands(size: Vec3) -> f32 {
    size.y * (1.0 - BURIED)
}

/// How far across a group is: the furthest any of its stones reaches from its
/// middle, doubled.
///
/// Groups clear the walls and the walk as groups and not as stones. The stones
/// of one are meant to be within touching distance of each other, which is the
/// whole of what makes them a group rather than three stones; a rule that
/// keeps every stone a body's width from every other stone forbids a group.
pub fn group_wide(group: &Group) -> f32 {
    SET.iter()
        .take(group.stones)
        .map(|(off, size, _)| (off.length() + size.x.max(size.z) * 0.5) * group.size)
        .fold(0.0f32, f32::max)
        * 2.0
}

/// Every group: where its middle stands and how far across it is.
pub fn group_at(reaches: f32) -> Vec<(Vec3, f32)> {
    let middle = at(reaches);

    GROUPS
        .iter()
        .map(|group| {
            (
                vec3(middle.x + group.about.x, 0.0, middle.z + group.about.y),
                group_wide(group),
            )
        })
        .collect()
}

/// The middle of each group flat, which is what the raking runs round.
pub fn group_middles(reaches: f32) -> Vec<Vec2> {
    group_at(reaches)
        .into_iter()
        .map(|(where_, _)| vec2(where_.x, where_.z))
        .collect()
}

/// How far the path bows off the straight line between its ends.
///
/// Bowed, and bowed away from the water. A straight line between two points is
/// a kerb, and the whole business of a path of these is that it makes you look
/// down and take one step at a time.
pub const PATH_BOW: f32 = 0.9;

/// How far apart the stones are, middle to middle, and how far each is thrown
/// off the line of the path.
///
/// A stride. Closer and you shuffle, further and you stretch, and the one thing
/// everybody says about these is that the spacing is the pace they want you to
/// go at.
pub const STRIDE: f32 = 0.62;
pub const THROWN: f32 = 0.07;

/// How far a stepping stone stands out of the gravel.
///
/// A knuckle. Flush, it is a pattern on the floor; any higher and it is
/// something to trip on, which is the opposite of what it is for. Low enough
/// that it is not in `solid` either: a thing you step on is not a thing you
/// walk round.
pub const STEP_UP: f32 = 0.055;

/// How wide the stepping stones run.
pub const STEPS_WIDE: (f32, f32) = (0.40, 0.58);

/// Where the path starts: a stride inside the way in, on the middle of it.
///
/// Taken from the opening rather than written down. It was written down, as a
/// place in the garden, and the opening is a fixed distance from the near end
/// of the hall while the garden's middle is not: add two cabinets and the hall
/// gets longer, the garden's middle moves half of that, and the path's first
/// stone ends up a stride and a half outside the door. This is the same fault
/// the tests in here were already built to catch once.
pub fn path_from(reaches: f32) -> Vec2 {
    let (from_z, to_z) = way(reaches);

    vec2(wall_at() - STRIDE * 1.5, (from_z + to_z) * 0.5)
}

/// And where it ends: off the near corner of the pond's stone, by half a step,
/// so the last one is at the water and not on the kerb.
pub fn path_to(reaches: f32) -> Vec2 {
    let (water, size, _) = pond(reaches);
    let stone = size * 0.5 + Vec2::splat(KERB);

    vec2(
        water.x + stone.x + STRIDE * 0.5,
        water.z - stone.y - STRIDE * 0.5,
    )
}

/// A point along the path, from nought at the door to one at the water.
pub fn path_at(reaches: f32, on: f32) -> Vec2 {
    let (from, to) = (path_from(reaches), path_to(reaches));
    let line = to - from;
    // bowed away from the water, which is the side the pond is not on
    let off = vec2(-line.y, line.x).normalize_or_zero() * PATH_BOW * 2.0;
    let bend = (from + to) * 0.5 + off;
    let back = 1.0 - on;

    from * (back * back) + bend * (2.0 * back * on) + to * (on * on)
}

/// One stepping stone: where it sits, how far across, which way round and
/// which cut.
pub struct Step {
    pub at: Vec3,
    pub wide: f32,
    pub turn: f32,
    pub cut: usize,
}

/// The stepping stones, laid a stride apart along the path.
///
/// Walked rather than divided. The path is bowed, so dividing nought to one
/// into equal pieces puts the stones closer together round the bend and further
/// apart on the straights, which is the one thing the spacing is not allowed to
/// do.
pub fn steps(reaches: f32) -> Vec<Step> {
    const SAMPLES: usize = 400;

    let mut walked = Vec::with_capacity(SAMPLES + 1);
    let mut along = 0.0;
    let mut last = path_at(reaches, 0.0);

    walked.push((0.0f32, last));
    for n in 1..=SAMPLES {
        let here = path_at(reaches, n as f32 / SAMPLES as f32);
        along += here.distance(last);
        walked.push((along, here));
        last = here;
    }

    let mut out = Vec::new();
    let mut want = 0.0;
    let mut n = 0usize;

    while want <= along {
        let found = walked
            .windows(2)
            .find(|pair| pair[1].0 >= want)
            .map(|pair| {
                let (from, to) = (pair[0], pair[1]);
                let part = if to.0 > from.0 {
                    (want - from.0) / (to.0 - from.0)
                } else {
                    0.0
                };

                (from.1 + (to.1 - from.1) * part, (to.1 - from.1))
            });

        if let Some((where_, way)) = found {
            // thrown off the line, left and right by turns, so the path is not
            // a dotted line somebody drew
            let side = vec2(-way.y, way.x).normalize_or_zero();
            let jog = if n.is_multiple_of(2) { THROWN } else { -THROWN };
            let on = where_ + side * jog;
            // and each one its own size and its own way round. A path of one
            // stone repeated is a row of tiles.
            let wiggle = ((n as f32 * 2.399).sin() * 0.5 + 0.5).clamp(0.0, 1.0);

            out.push(Step {
                at: vec3(on.x, 0.0, on.y),
                wide: STEPS_WIDE.0 + (STEPS_WIDE.1 - STEPS_WIDE.0) * wiggle,
                turn: n as f32 * 1.37,
                cut: n % CUTS.len(),
            });
        }

        want += STRIDE;
        n += 1;
    }

    out
}

/// How thick a stepping stone is against how wide.
///
/// How deep it sits is not written down beside this. The top stands `STEP_UP`
/// out of the gravel and the rest of it is under, which is one number and not
/// two: a thickness and a sinking, named apart, are two accounts of where the
/// top of the stone is and they come apart the first time either moves.
pub const SLAB_THICK: f32 = 0.34;

/// How far along a slab a given point is and how far out, as a share of the
/// whole: a flat top, a rim that is widest below it, and a flat bottom.
///
/// Not a squashed boulder. A turned lump flattened has a domed top, and the top
/// is the one face of a stepping stone anybody ever sees: it has to be flat
/// enough to stand on and to read as cut.
pub fn slab_at(v: f32) -> (f32, f32) {
    if v < 0.12 {
        (-0.5, v / 0.12 * 0.92)
    } else if v < 0.5 {
        let on = (v - 0.12) / 0.38;

        (-0.5 + on * 0.46, 0.92 + on * 0.08)
    } else if v < 0.88 {
        let on = (v - 0.5) / 0.38;

        (-0.04 + on * 0.54, 1.0 - on * 0.12)
    } else {
        let on = (v - 0.88) / 0.12;

        (0.5, 0.88 * (1.0 - on))
    }
}

/// One stepping stone, cut.
pub fn slab_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::TAU;

    faceted(blitzkit::mesh::MeshData::surface(CUT_ROUND, 12, |u, v| {
        let round = -u * TAU;
        let (up, wide) = slab_at(v);
        // the outline wanders, and like the stones' it comes back to
        // nothing at both ends, which here are the middles of the two
        // flat faces rather than the top and the bottom of a lump
        let out = wide * 0.5 * (1.0 + wander(seed, u, v) * 1.3);

        vec3(round.cos() * out, up, round.sin() * out)
    }))
}

/// How far apart the rake's lines are.
///
/// A hand's width. It was a metre and a half, which is the width of a furrow a
/// tractor leaves: standing next to it you were inside one line, so the gravel
/// read as a wash with a gradient across it and the raking was not visible at
/// any distance at all. What a rake leaves is a corrugation you can see the
/// whole of from where you stand.
pub const RAKE: f32 = 0.22;

/// How many pixels a unit of gravel is painted at, and how far the rings round
/// a group of stones run before the straight raking takes over.
///
/// A bed gets one picture of its own rather than one tile repeated, because the
/// rings have to know where the stones are and a tile cannot.
///
/// Enough pixels for about nine to a line, so a furrow is a furrow and not a
/// stair. The rings are ten lines out, which is a whole number of them on
/// purpose: the handover lands on a line and reads as the outermost ring
/// rather than as a cut edge.
pub const PER_UNIT: f32 = 46.0;
pub const RINGS: f32 = RAKE * 10.0;

/// How far along the furrows a point is, in whole lines.
///
/// Rings where there are stones and straight lines where there are none, with
/// the handover falling on a furrow so the outermost ring reads as a line and
/// not as a cut edge.
pub fn furrow_at(here: Vec2, about: &[Vec2]) -> f32 {
    let near = about
        .iter()
        .map(|group| here.distance(*group))
        .fold(f32::MAX, f32::min);

    let from = if near < RINGS { near } else { here.y };

    from / RAKE
}

/// Raked gravel: one bed of it, painted in the garden's own coordinates.
///
/// Lines rather than a scatter. A gravel texture of pure speckle is sand, and
/// what says somebody keeps this garden is the raking.
///
/// Straight in the open and round where there are stones. Straight everywhere
/// it was wallpaper: lines with nothing to break round are corduroy, and the
/// rings are the whole point of the thing, which is that the stones are
/// islands and the gravel is water.
pub fn raked(
    seed: u32,
    middle: Vec3,
    size: Vec2,
    about: &[Vec2],
) -> blitzkit::texture::TextureData {
    let across = ((size.x * PER_UNIT).round() as u32).max(4);
    let along = ((size.y * PER_UNIT).round() as u32).max(4);
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    let mut pixels = Vec::with_capacity((across * along * 4) as usize);
    for j in 0..along {
        let z = middle.z + (j as f32 / along as f32 - 0.5) * size.y;

        for i in 0..across {
            let x = middle.x + (i as f32 / across as f32 - 0.5) * size.x;
            let here = vec2(x, z);
            let phase = furrow_at(here, about);
            let furrow = (phase * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            // the grit itself, which is what stops the furrows being corduroy
            let grit = (next() % 24) as f32 / 24.0;
            let tone = 142.0 + furrow * 52.0 - grit * 22.0;

            pixels.extend_from_slice(&[
                (tone * 1.02) as u8,
                (tone * 1.0) as u8,
                (tone * 0.93) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(across, along, pixels)
}

/// The faces of the garden's walls, as a box each.
///
/// Laid on the inside of whatever is already there rather than built again:
/// the hall's left wall and the nook's end wall are the garden's east and
/// south, and a second box in the same place is two surfaces in one plane.
/// This building has fought that four times.
///
/// Which also finishes them. The baths borrowed the cellar's wall and had a
/// mahogany wall down one side of a tiled room until somebody looked, and from
/// in here the nook's end wall is the back of a bookcase.
/// How far the plaster stands off the thing it lines.
///
/// Eight millimetres, and the number is not free. The depth buffer stops
/// separating two surfaces once they are closer than it can resolve at the
/// distance they are seen from, which across this building is about three
/// millimetres at the far end. Under that and the lining fights with what it
/// is lining. See spec 0048 of the engine.
pub const PROUD: f32 = 0.008;

/// One face of the garden's walls: where it is, how big the piece is, which
/// way the garden sees it from, and whether its thickness has to be drawn.
///
/// `solid` is true in one place only, over the way in, where there is no wall
/// behind the face to be a skin on. Everywhere else the wall behind is already
/// there and this is a lining on it.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub at: Vec3,
    pub size: Vec3,
    pub looks: Vec3,
    pub solid: bool,
    /// Whether a cope goes along the top of it.
    ///
    /// A cope caps a free standing wall. The garden's east side is not one:
    /// it is the flank of the room behind the wall, which spec 0015 raised to
    /// eight metres, and a garden cope part way up a building is a ledge
    /// nobody built. So that face is plastered to the building's full height
    /// and left uncapped, which is what a courtyard beside a tall hall looks
    /// like anywhere this garden is pretending to be.
    pub caps: bool,
}

impl Face {
    /// The plane to lay on it: where its middle is, how far across and up it
    /// runs, and which way it looks.
    ///
    /// Stood [`PROUD`] off the box rather than in its face. Laid in the face,
    /// the lining over the way in and the box behind it were two surfaces at
    /// one depth over a metre by one and seven tenths, which spec 0048 of the
    /// engine reported the first time it was asked.
    ///
    /// Taken from the box rather than written beside it. The lining used to be
    /// the box, drawn in one flat colour, and a cube wears a texture nought to
    /// one on every face however big the face is, so sixteen metres of wall
    /// got one enormous tile. A quad with its own count is what spec 0011 is
    /// for.
    pub fn plane(&self) -> (Vec3, Vec2, Vec3) {
        let half = self.size * 0.5;
        let out = self.looks * half;
        let across = if self.looks.x.abs() > 0.5 {
            vec2(self.size.z, self.size.y)
        } else if self.looks.y.abs() > 0.5 {
            vec2(self.size.x, self.size.z)
        } else {
            vec2(self.size.x, self.size.y)
        };

        (self.at + out + self.looks * PROUD, across, self.looks)
    }
}

pub fn facing(reaches: f32) -> Vec<Face> {
    let middle = at(reaches);
    let half = half();
    let proud = 0.01;
    let up = HIGH * 0.5;
    let (way_from, way_to) = way(reaches);
    let (out_from, out_to) = crate::field::way(reaches);
    let (low, high) = parapet();

    // the garden looks west at the east wall, north at the south wall, and so
    // on, so each face looks back at the middle of the room
    // how far across the way in's jambs run: from the further out of the two
    // east planes to the nearer, skins included, so that the step between
    // them is inside the jamb rather than beside it
    let (jamb_from, jamb_to) = (wall_at() - THICK - proud, wall_at() - THICK * 0.5 + proud);

    let lining = |at_: Vec3, size: Vec3, looks: Vec3| Face {
        at: at_,
        size,
        looks,
        solid: false,
        caps: true,
    };

    vec![
        // east, in two pieces with the way in between them. In one it ran
        // across the opening, so from the hall you looked through the gap at a
        // panel a hair behind it and the passage read as an alcove.
        lining(
            vec3(
                wall_at() - THICK * 0.5 - proud,
                up,
                (middle.z - half.y + way_from) * 0.5,
            ),
            vec3(proud * 2.0, HIGH, way_from - (middle.z - half.y)),
            -Vec3::X,
        ),
        // and this one a whole wall's thickness further out than the piece
        // below it, which is not symmetry gone wrong.
        //
        // The garden's east side is two different walls end to end. For the
        // first half metre it is the hall's, which straddles `wall_at`. For
        // the rest it is the west wall of the room behind the wall, which
        // hangs entirely on the garden's side of that line and so stands
        // fifteen centimetres further in. Lined up with the hall's, this piece
        // was buried inside the other one and never drawn: from the garden you
        // were looking at the back of spec 0011's hidden room, in its own dark
        // colour, which is the fault the baths had when they borrowed the
        // cellar's wall and left it mahogany down one side of a tiled room.
        //
        // Three times somebody said that wall was the wrong colour and twice I
        // said it was the light.
        lining(
            vec3(
                wall_at() - THICK - proud,
                up,
                (way_to + middle.z + half.y) * 0.5,
            ),
            vec3(proud * 2.0, HIGH, middle.z + half.y - way_to),
            -Vec3::X,
        ),
        // and the band over the way in itself, which the two pieces either
        // side of it leave open. The opening stops at the hall's ceiling and
        // the garden's wall is a metre taller, so without this you look at a
        // notch of sky over the doorway.
        //
        // The whole thickness of the wall and not a skin on the face of it,
        // which every other piece here is. Above the hall's head there is no
        // hall wall to be a skin on: a skin alone left a hand's breadth of
        // open channel behind it, and from the garden, at the angle you look
        // up at a doorway from, you could see sky through the slot. It was
        // four pixels and it was the same fault as the metre.
        Face {
            at: vec3(wall_at(), (low + high) * 0.5, (way_from + way_to) * 0.5),
            size: vec3(THICK + proud * 2.0, high - low, way_to - way_from),
            looks: -Vec3::X,
            solid: true,
            caps: false,
        },
        // south, the nook's end wall and the garden's own beside it
        lining(
            vec3(middle.x, up, middle.z - half.y + proud),
            vec3(DEEP, HIGH, proud * 2.0),
            Vec3::Z,
        ),
        // west, in two pieces with the way out to the field between them,
        // the way the east side is split round the way in from the hall.
        //
        // **This list is not `solid`, and that is how the field first opened
        // a hole you could walk through and not see through.** The colliders
        // were cut and the lining was not, so from the garden the wall was
        // whole and from the wall you were outside. Two lists of one thing,
        // which is the fault under most of the others in this building: the
        // gap is `field::way` in both.
        lining(
            vec3(
                middle.x - half.x + proud,
                up,
                (middle.z - half.y + out_from) * 0.5,
            ),
            vec3(proud * 2.0, HIGH, out_from - (middle.z - half.y)),
            Vec3::X,
        ),
        lining(
            vec3(
                middle.x - half.x + proud,
                up,
                (out_to + middle.z + half.y) * 0.5,
            ),
            vec3(proud * 2.0, HIGH, middle.z + half.y - out_to),
            Vec3::X,
        ),
        // north
        lining(
            vec3(middle.x, up, middle.z + half.y - proud),
            vec3(DEEP, HIGH, proud * 2.0),
            -Vec3::Z,
        ),
        // and the outsides of the three walls the field can see, per spec
        // 0040.
        //
        // **Every surface in this building faced inward until there was
        // somewhere to stand outside it.** A wall here is a collider and a
        // skin on its inner face, with nothing on the back, so from the
        // field the garden had no walls at all: you could see the pond, the
        // stones and the lanterns straight through where its west wall is,
        // and narrowing the way out to twenty centimetres changed not one
        // pixel of it.
        //
        // The west one is not here: it is drawn with `field::wall`'s own
        // plaster and in the same run, because it is the same wall. One
        // picture per face is right for sixteen metres and the field's is
        // tiled over three hundred, so meeting they were two pictures at
        // two phases and the join read as a seam.
        // and the two that run away from it. These have no cap of their
        // own: `coping` takes one face per wall and these are second faces
        // on walls that are capped already.
        //
        // **The south one stops at the nook.** It ran the whole sixteen,
        // and the south side of this garden is the nook's end wall for all
        // but the first eight of that: the outside of a wall whose outside
        // is another room's inside. What it put in the nook was a second
        // skin of garden plaster a hair in front of that wall, with
        // `moss` growing up it and a strip of moss laid out over the
        // floorboards at its foot. Jake walked in and found moss on a wall
        // of a reading room.
        {
            let west = middle.x - half.x - WALL_THICK;
            let east = crate::cellar::back() - THICK;

            Face {
                at: vec3((west + east) * 0.5, up, west_ends(reaches).0 - proud),
                size: vec3(east - west, HIGH, proud * 2.0),
                looks: -Vec3::Z,
                solid: false,
                caps: false,
            }
        },
        Face {
            at: vec3(middle.x, up, west_ends(reaches).1 + proud),
            size: vec3(DEEP + WALL_THICK * 2.0, HIGH, proud * 2.0),
            looks: Vec3::Z,
            solid: false,
            caps: false,
        },
        // and last, the two jambs of the way in, each the whole thickness
        // of the wall rather than a skin on one face of it.
        //
        // **Last because the plaster is seeded by a face's place in this
        // list.** `PLASTER_SEED` is stepped by the index, so a face put in
        // the middle re-stains every wall after it: dropped in beside the
        // two east pieces, these two changed the marks on five walls that
        // had not moved, and `tests::the_garden_is_drawn` was what said so.
        //
        // **Because the two pieces either side of the opening are not in
        // the same plane.** They are half a wall's thickness apart in x,
        // for the reason the second one gives, and nothing closed the step
        // between them at either end of the opening. Standing in the way in
        // and looking along the wall, a sight line eleven degrees off the
        // straight crosses the north piece's plane six centimetres short of
        // where that piece begins, slips past its end into the step, and
        // comes out the far side: Jake, 2026-11-21, with grass and sky
        // through a slot in a wall you cannot walk through.
        //
        // The same fault as the band above the opening, which is solid for
        // the same reason, and the same answer.
        //
        // Across, it runs between the two planes and no further east than
        // the nearer of them. The wall's own thickness about `wall_at`
        // leaves the step open at one end and dresses the inside of the
        // building at the other, which
        // `tests::every_face_of_the_garden_is_out_of_doors` says is not
        // the garden's to dress.
        //
        // **Along, it is as deep as the wall and sits outside the
        // opening**, so the way in keeps its full width and the plug is in
        // the wall behind its edge. A two centimetre plug on the opening's
        // own plane left four pixels of the slot still showing at that
        // angle; the wall's thickness closed it. Why the thin one did not
        // is not something I pinned down, and what answered both times was
        // the picture rather than the arithmetic.
        Face {
            at: vec3((jamb_from + jamb_to) * 0.5, up, way_from - THICK * 0.5),
            size: vec3(jamb_to - jamb_from, HIGH, THICK),
            looks: Vec3::Z,
            solid: true,
            caps: false,
        },
        Face {
            at: vec3((jamb_from + jamb_to) * 0.5, up, way_to + THICK * 0.5),
            size: vec3(jamb_to - jamb_from, HIGH, THICK),
            looks: -Vec3::Z,
            solid: true,
            caps: false,
        },
    ]
}

/// The coping along the top of the walls: how thick the course of tiles is,
/// how far it oversails each face, and the roll along its crown.
///
/// A wall with a cap on it reads as a wall somebody built. Without one it is a
/// box with a flat top, and at the angle you see these from, which is from
/// below and at a distance, the silhouette does more than the surface does.
/// The oversail is what throws the shadow line under it.
pub const COPE_DEEP: f32 = 0.17;
pub const COPE_OUT: f32 = 0.17;
pub const COPE_ROLL: f32 = 0.09;

/// How wide every cope round the garden is, whatever thickness of wall is
/// under it.
///
/// **One number, because what you see is the cope and not the wall.** The
/// garden's own walls are [`WALL_THICK`] and two of its four sides are
/// borrowed from the building at `room::THICK`, which is a hand's breadth
/// thinner. Sized off whatever each one happens to be, the tops stepped at
/// the corner where the two meet. Sized once, the garden has one wall head
/// all the way round and the masonry under it can differ, which it does
/// because one of those walls is holding up a hotel.
///
/// Laid so it oversails the garden's face by [`COPE_OUT`] whatever is behind
/// it, which is the oversail you can actually look at.
pub const COPE_WIDE: f32 = 0.88;

/// The tiled cap along the top of every wall round the garden, as boxes.
///
/// Taken from the same faces the plaster is laid on, so a wall that moves
/// takes its cap with it. Two courses: the tiles, oversailing both ways, and a
/// roll along the crown a little narrower, which is what a ridge of them looks
/// like end on.
pub fn coping(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();

    for face in facing(reaches) {
        if face.solid || !face.caps {
            // the band over the way in is a lintel, not the top of a wall,
            // and the solar system room's flank is not the garden's to cap
            continue;
        }

        let along = face.looks.x.abs() > 0.5;
        let run = if along { face.size.z } else { face.size.x };
        let wide = COPE_WIDE;
        // Hung off the face the garden sees rather than centred on the wall
        // behind it. Centred, it needed to know how thick that wall was, and
        // two of these four sides are the building's and a hand's breadth
        // thinner than the garden's own: the cope stepped at the corner where
        // they meet. Hung off the face, the oversail you stand under is
        // `COPE_OUT` the whole way round and what varies is the overhang on
        // the far side, which is over the field or over the hall's roof.
        let (surface, _, _) = face.plane();
        let middle = surface
            + face.looks * (COPE_OUT - wide * 0.5)
            + Vec3::Y * (HIGH + COPE_DEEP * 0.5 - surface.y);
        let size = if along {
            vec3(wide, COPE_DEEP, run)
        } else {
            vec3(run, COPE_DEEP, wide)
        };

        out.push((middle, size));
        // and the roll along the crown, set in from the tiles so the course
        // under it still shows
        let roll = if along {
            vec3(wide - COPE_OUT * 1.4, COPE_ROLL, run)
        } else {
            vec3(run, COPE_ROLL, wide - COPE_OUT * 1.4)
        };

        out.push((
            vec3(middle.x, HIGH + COPE_DEEP + COPE_ROLL * 0.5, middle.z),
            roll,
        ));
    }

    out
}

/// The moss at the foot of the walls: how far up it creeps and how far out
/// into the gravel it reaches.
///
/// Moss and not ivy. A wall of this kind gets green at the bottom, where the
/// ground keeps it damp and the sun does not reach, and stays bare above. Ivy
/// over the face of it is an English courtyard.
pub const MOSS_UP: f32 = 0.34;
pub const MOSS_OUT: f32 = 0.30;
/// How far the moss stands off the plaster, how high the ground piece is laid,
/// how far up its picture the moss comes on average, and how fine the picture
/// is.
pub const MOSS_PROUD: f32 = 0.006;
pub const MOSS_LAID: f32 = 0.012;
pub const MOSS_REACH: f32 = 0.42;
pub const MOSS_PER_UNIT: f32 = 90.0;
pub const MOSS_SEED: u32 = 0x3A17_9C20;

/// The moss along the foot of each wall: a piece up the wall and a piece out
/// over the gravel, as planes to lay a cut out picture on.
///
/// Planes and not boxes. A box of moss colour is a green skirting board, which
/// is what the first one looked like: the thing that says moss is the edge of
/// it, which is ragged and has islands past it, and an edge like that is a
/// hole in a picture rather than a shape.
pub fn moss(reaches: f32) -> Vec<(Vec3, Vec2, glam::Quat)> {
    let mut out = Vec::new();

    for face in facing(reaches) {
        if face.solid {
            continue;
        }

        let (surface, size, looks) = face.plane();
        let run = size.x;
        let along = surface + looks * MOSS_PROUD;

        // up the wall, with v running up it
        out.push((
            vec3(along.x, MOSS_UP * 0.5, along.z),
            vec2(run, MOSS_UP),
            crate::room::laid_on(looks),
        ));

        // and out over the gravel, turned so v runs away from the wall and
        // the moss is thickest where the two meet
        out.push((
            vec3(
                surface.x + looks.x * MOSS_OUT * 0.5,
                MOSS_LAID,
                surface.z + looks.z * MOSS_OUT * 0.5,
            ),
            vec2(run, MOSS_OUT),
            glam::Quat::from_rotation_y(looks.x.atan2(looks.z)),
        ));
    }

    out
}

/// Moss, as a picture with a ragged edge cut out of it.
///
/// Yellow green rather than blue green: what grows on a wall of this kind is
/// the colour of old brass, and a cool green reads as algae on concrete. It is
/// thickest where the wall meets the ground and gives out upward in clumps,
/// with a few islands past the edge, because an edge that is one wavy line is
/// still a line.
pub fn mossed(seed: u32, size: Vec2) -> blitzkit::texture::TextureData {
    let across = ((size.x * MOSS_PER_UNIT).round() as u32).clamp(8, 2048);
    let up = ((size.y * MOSS_PER_UNIT).round() as u32).clamp(8, 1024);

    let hash = move |x: i32, y: i32| {
        let mut n =
            (x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0xC2B2_AE35) ^ seed;
        n ^= n >> 13;
        n = n.wrapping_mul(0x27D4_EB2D);
        n ^= n >> 16;
        (n >> 8) as f32 / ((1u32 << 24) as f32)
    };
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let noise = move |x: f32, y: f32| {
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy) = (fx as i32, fy as i32);
        let (tx, ty) = (smooth(x - fx), smooth(y - fy));
        let a = hash(ix, iy);
        let b = hash(ix + 1, iy);
        let c = hash(ix, iy + 1);
        let d = hash(ix + 1, iy + 1);
        let low = a + (b - a) * tx;
        let high = c + (d - c) * tx;

        low + (high - low) * ty
    };

    let mut pixels = Vec::with_capacity((across * up * 4) as usize);

    for j in 0..up {
        let v = j as f32 / (up - 1).max(1) as f32;

        for i in 0..across {
            let u = i as f32 / (across - 1).max(1) as f32;
            let wide = u * size.x;

            // how far up this column the moss comes, as a fraction. Two sizes
            // of wobble, so it is neither a straight line nor a sine wave.
            let edge = MOSS_REACH
                + (noise(wide * 1.3, 11.0) - 0.5) * 0.46
                + (noise(wide * 4.7, 23.0) - 0.5) * 0.20;
            // and the islands past it, which is what stops the edge reading as
            // an edge at all
            let island = noise(wide * 6.0, v * 9.0);
            let there = v < edge || (v < edge + 0.30 && island > 0.74);

            if !there {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            // thick and dark at the foot, thin and dry near the edge
            let depth = (1.0 - (v / edge.max(0.05)).min(1.0)).powf(0.7);
            let clump = noise(wide * 3.4, v * 7.0) * 0.6 + noise(wide * 9.0, v * 18.0) * 0.4;
            let tone = 0.52 + clump * 0.55 + depth * 0.18;
            let dry = (1.0 - depth) * 0.45;

            pixels.extend_from_slice(&[
                (tone * (68.0 + dry * 60.0)).min(255.0) as u8,
                (tone * (104.0 + dry * 22.0)).min(255.0) as u8,
                (tone * (44.0 + dry * 14.0)).min(255.0) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(across, up, pixels)
}

/// The bamboo screen: how thick a pole is, how far apart they
/// stand, how tall the screen is, and how far it stands off the plaster.
///
/// **Every wall but the way out**, which it was not until 2026-11-04. The
/// argument for one wall was that a garden walled in bamboo on every side
/// is a stockade and a screen on one wall is a thing somebody put there.
/// Jake overruled it with the picture in front of him: lit at night the
/// screen is the best surface in this garden and the bare plaster beside
/// it is the dullest.
///
/// The west wall stays clear, which is the half of the old argument that
/// still holds. The field is through there and a screen across the way
/// out is a fence across a view.
///
/// **The north wall, from spec 0040.** It was the west one, which is
/// opposite the way in and so was the first surface you looked at. The field
/// is through that wall now and the first thing you look at is a hundred and
/// sixty metres of grass, and a bamboo screen across the way out to it is a
/// fence across a view. The north wall is the long one with nothing else on
/// it, which is what the west wall was before the field.
pub const POLE: f32 = 0.055;
pub const POLE_GAP: f32 = 0.012;
pub const SCREEN_UP: f32 = 2.05;
pub const SCREEN_OFF: f32 = 0.08;
/// Where the two rails cross the poles, as a fraction of the screen's height.
pub const RAILS: [f32; 2] = [0.22, 0.86];
pub const RAIL: f32 = 0.05;

/// A length of bamboo, as the wheel turns it.
///
/// Nearly a cylinder: a pole swells a little at each node and is straight
/// between them, and that swelling is the whole of what tells you it is
/// bamboo rather than dowel.
pub fn pole_mesh() -> blitzkit::mesh::MeshData {
    let nodes = 5.0;

    crate::cellar::turned(10, 48, move |v| {
        let node = (v * nodes * std::f32::consts::PI).sin().abs();

        (v * SCREEN_UP, POLE * (1.0 + node.powf(14.0) * 0.14))
    })
}

/// Where every pole of the screen stands, along the wall it is fixed to.
pub fn screen(reaches: f32) -> Vec<Vec3> {
    let mut out_ = Vec::new();

    // **Where the walls stop, asked of the walls.** A pole may not stand past
    // the end of the one it hangs on: the north face runs a little longer than
    // the wall's own box, so its last five poles stood at -2.374 where the
    // walls end at -2.55, out in the room beyond the corner with nothing
    // behind them. Jake walked into the solar room on 2026-11-20 and found
    // bamboo growing in it.
    for face in screens(reaches) {
        out_.extend(poles_on(reaches, &face));
    }

    out_
}

/// Every pole that stands on one wall of the garden.
///
/// One list, so the rails that hold them cannot disagree with them about
/// where the screen ends.
fn poles_on(reaches: f32, face: &Face) -> Vec<Vec3> {
    let mut out_ = Vec::new();
    let (lo, hi) = walled(reaches);

    {
        let (middle, size, looks) = face.plane();
        let step = POLE + POLE_GAP;
        let many = ((size.x - POLE) / step).floor().max(0.0) as usize;
        // centred on the wall, so the half pole left over is split between
        // the two ends rather than all at one
        let run = many as f32 * step;
        let start = -run * 0.5 + step * 0.5;
        let out = looks * SCREEN_OFF;
        // which way this face runs, off the face rather than guessed: the
        // same question `the_screen_stays_on_its_wall` asks of it.
        let along_z = looks.x.abs() > 0.5;

        out_.extend((0..many).filter_map(|n| {
            let along = start + n as f32 * step;

            let at_ = vec3(
                middle.x + out.x + if along_z { 0.0 } else { along },
                0.0,
                middle.z + out.z + if along_z { along } else { 0.0 },
            );

            // clipped along the run only. A pole stands `SCREEN_OFF` off its
            // wall, so it is outside the wall's box across the run by design,
            // and clipping that way would take the whole screen with it.
            let on_the_wall = if along_z {
                at_.z >= lo.z && at_.z <= hi.z
            } else {
                at_.x >= lo.x && at_.x <= hi.x
            };

            // **And the wall's own end is not far enough.** The box reaches
            // 0.25 past where the garden stops, because it carries the
            // corner's thickness, so two poles still stood in the room beyond
            // after the clip above. What says where a room ends is
            // `noise::room_at`, which is the account the `--where` readout
            // prints, and asking it is cheaper than keeping a second one.
            //
            // Only the room beyond is refused. The nook's share of the run
            // stands on a wall the two rooms share, which is what it is for.
            let beyond = matches!(
                crate::noise::room_at(reaches, at_),
                crate::noise::Room::Behind
            );

            (on_the_wall && !beyond).then_some(at_)
        }));
    }

    out_
}

/// How far the garden's own walls reach, asked of the walls.
///
/// The screen hangs on them and has to stop where they do. Written down a
/// second time it would go stale the first time a wall moved, which is the
/// fault this building has recorded under five other names.
fn walled(reaches: f32) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);

    for box_ in solid(reaches) {
        lo = lo.min(box_.min);
        hi = hi.max(box_.max);
    }

    (lo, hi)
}

/// The two rails that hold the screen together, as boxes.
///
/// **Measured off the poles they hold, not off the wall.** They were taken
/// from the face's own length, which is the same number the poles started
/// from and a second account of it the moment the poles stop short. Clipping
/// the run on 2026-11-20 left the rails reaching past the corner on their
/// own: two bars hanging in the room beyond with nothing under them, which is
/// a worse picture than the bamboo that was there before.
pub fn rails(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let mut out_ = Vec::new();

    for face in screens(reaches) {
        let (middle, _, looks) = face.plane();
        let along = looks.x.abs() > 0.5;
        let out = looks * (SCREEN_OFF + POLE * 0.5);

        let poles = poles_on(reaches, &face);
        let Some((first, last)) = poles.first().zip(poles.last()) else {
            continue;
        };

        // **Centre to centre, not outside to outside.** Carrying the extra
        // half pole at each end put the rail's tip 2.75 cm past the last
        // pole, which at this corner is 2.75 cm into the room beyond. A rail
        // that stops at the last pole's middle is hidden by that pole's own
        // girth, so nothing is lost by it.
        let run = if along {
            (last.z - first.z).abs()
        } else {
            (last.x - first.x).abs()
        };
        let midway = (*first + *last) * 0.5;

        out_.extend(RAILS.iter().copied().map(|up| {
            let at_ = vec3(
                if along { middle.x + out.x } else { midway.x },
                up * SCREEN_UP,
                if along { midway.z } else { middle.z + out.z },
            );
            let size = if along {
                vec3(RAIL, RAIL, run)
            } else {
                vec3(run, RAIL, RAIL)
            };

            (at_, size)
        }));
    }

    out_
}

/// The walls the screen is fixed to, which is the inside of all of them
/// but the way out.
///
/// **The inside, which is the half that was missing.** A wall of this
/// garden carries a lining on each side and `facing` says so plainly:
/// the north wall's outer one is 17.1 long against the inner one's 16,
/// because it wraps the corners' thickness. Both of them read as not
/// solid and not looking east, so the screen was hung on both, and two
/// walls' worth of bamboo stood in the field and south of the garden
/// with the plaster at their backs. From the grass it read as a fence
/// along the bottom half of a wall that has no fence on it.
///
/// A face of the inside looks back at the middle of the room, which is
/// what `facing`'s own comment says all of them do and two of them do
/// not. — [`tests::no_pole_of_the_screen_stands_outside_the_garden`]
fn screens(reaches: f32) -> Vec<Face> {
    let middle = at(reaches);

    facing(reaches)
        .into_iter()
        .filter(|face| {
            !face.solid && face.looks.x < 0.5 && (middle - face.at).dot(face.looks) > 0.0
        })
        .collect()
}

/// How many texels to a metre the plaster gets, and the seed its pictures are
/// counted from.
///
/// One picture per wall rather than one tile repeated. A tile two metres
/// across repeated eight times down a sixteen metre wall is a wall with eight
/// of the same stain on it, and the stains are the whole of what this is.
pub const PLASTER_PER_UNIT: f32 = 40.0;
pub const PLASTER_SEED: u32 = 0x5EED_B4A1;

/// Earthen plaster, oil stained and weathered, for the garden's walls.
///
/// The wall this is after is the one round a temple garden: lime and earth
/// over a core, ochre through brown, darker where a century of rain has run
/// down it and darker again at the foot where the ground splashes it. The
/// stains are low and soft and the grain is high and fine, and it is having
/// both at once that stops it reading as a painted surface.
pub fn plastered(seed: u32, size: Vec2) -> blitzkit::texture::TextureData {
    let across = ((size.x * PLASTER_PER_UNIT).round() as u32).clamp(8, 2048);
    let up = ((size.y * PLASTER_PER_UNIT).round() as u32).clamp(8, 2048);

    // value noise: a hash on the lattice and a smooth step between, which is
    // the cheapest thing that gives blotches rather than static
    let hash = move |x: i32, y: i32| {
        let mut n =
            (x as u32).wrapping_mul(0x27D4_EB2D) ^ (y as u32).wrapping_mul(0x1656_67B1) ^ seed;
        n ^= n >> 15;
        n = n.wrapping_mul(0x2C1B_3C6D);
        n ^= n >> 12;
        (n >> 8) as f32 / ((1u32 << 24) as f32)
    };
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let noise = move |x: f32, y: f32| {
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy) = (fx as i32, fy as i32);
        let (tx, ty) = (smooth(x - fx), smooth(y - fy));
        let a = hash(ix, iy);
        let b = hash(ix + 1, iy);
        let c = hash(ix, iy + 1);
        let d = hash(ix + 1, iy + 1);

        (a + (b - a) * tx) + ((c + (d - c) * tx) - (a + (b - a) * tx)) * ty
    };

    let mut grit = seed | 1;
    let mut next = move || {
        grit ^= grit << 13;
        grit ^= grit >> 17;
        grit ^= grit << 5;
        (grit >> 8) as f32 / ((1u32 << 24) as f32)
    };

    let mut pixels = Vec::with_capacity((across * up * 4) as usize);

    for j in 0..up {
        // nought at the bottom of the wall, one at the top
        let v = j as f32 / (up - 1).max(1) as f32;
        let high = v * size.y;

        for i in 0..across {
            let u = i as f32 / (across - 1).max(1) as f32;
            let wide = u * size.x;

            // the stains, in two sizes
            let blotch =
                noise(wide * 0.5, high * 0.5) * 0.65 + noise(wide * 1.7, high * 1.7) * 0.35;
            // and the run of rain down it: the same noise stretched so it is
            // narrow across and long down, with two things done to it.
            //
            // The columns wander, because a run of water down a wall is not a
            // ruled line, and the first version was ruled lines: sixteen
            // metres of even vertical banding that read as a hanging curtain.
            //
            // And only some columns have one. A wall where every hand's
            // breadth streaks is a wall with a pattern on it rather than a
            // wall things have run down.
            let drift = noise(wide * 0.6, high * 0.08) - 0.5;
            let run = noise(wide * 2.6 + drift * 2.4, high * 0.15);
            // constant up the wall, so a column either streaks or does not
            let streaks = noise(wide * 0.4, 7.0);
            // and they start under the cope and give out before the foot,
            // because that is where the water comes from and where it stops
            let from_top = ((size.y - high) / size.y.max(0.1)).clamp(0.0, 1.0);
            let taper = (1.0 - from_top * 1.25).clamp(0.0, 1.0);
            let streak = (run - 0.5) * streaks.max(0.22) * taper;
            // the ground splashes the bottom of a wall and the top of it dries
            // first, so a wall of this kind is darkest in its lowest half metre
            let foot = (1.0 - (high / 0.55).min(1.0)) * 0.30;
            // and the rain runs off the top, so the course just under the cope
            // keeps its colour
            let under = ((high - (size.y - 0.35)) / 0.35).clamp(0.0, 1.0) * 0.08;

            let tone = 0.80 + (blotch - 0.5) * 0.32 + streak * 0.40 - foot + under - next() * 0.05;
            let tone = tone.clamp(0.08, 1.0);

            // ochre: the red runs ahead of the green and the blue trails both,
            // and the damp at the foot pulls the whole thing green
            let damp = foot * 0.9;

            pixels.extend_from_slice(&[
                (tone * 196.0 * (1.0 - damp * 0.5)).min(255.0) as u8,
                (tone * 178.0 * (1.0 - damp * 0.2)).min(255.0) as u8,
                (tone * 146.0 * (1.0 - damp * 0.1)).min(255.0) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(across, up, pixels)
}

/// How wide a bay of screed is, and the seed its pictures are counted from.
pub const BAY: f32 = 2.0;
pub const SCREED_SEED: u32 = 0x5C_7EED;

/// The same lime laid flat, for a roof, with the joints of its bays in it.
///
/// **Not `plastered` turned on its side.** Every mark in that picture is
/// about a wall standing up: the rain streaks down it, the ground splashes
/// its foot, and the course under the cope dries first. Laid flat, the
/// streaks are stripes along one axis, the foot is a dark band along one
/// edge and the dry course is a pale one along the other. The imaginarium's
/// roof is thirteen metres square and that is three wrong edges on it.
///
/// What a flat lime roof looks like from above is bays with a joint between
/// them, bleached grey by the sun, and dirtiest in the middle of each bay
/// because that is where the water stands.
///
/// **Laid out from where it is in the world rather than from its own
/// corner**, which `from` is. A roof here is not one rectangle: the ground
/// storey's is eight pieces, the widest ten metres and the narrowest eighty
/// centimetres, and bays counted off each piece give that piece its own
/// spacing and its own stains. Eight patches of screed is not a roof. Every
/// mark in this picture is worked out from the world, so the joints line up
/// across the pieces and the imaginarium's roof fifteen metres above is the
/// same lime as the one under it.
pub fn screeded(seed: u32, from: Vec2, size: Vec2, bay: f32) -> blitzkit::texture::TextureData {
    let across = ((size.x * PLASTER_PER_UNIT).round() as u32).clamp(8, 2048);
    let along = ((size.y * PLASTER_PER_UNIT).round() as u32).clamp(8, 2048);

    let hash = move |x: i32, y: i32| {
        let mut n =
            (x as u32).wrapping_mul(0x27D4_EB2D) ^ (y as u32).wrapping_mul(0x1656_67B1) ^ seed;
        n ^= n >> 15;
        n = n.wrapping_mul(0x2C1B_3C6D);
        n ^= n >> 12;
        (n >> 8) as f32 / ((1u32 << 24) as f32)
    };
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let noise = move |x: f32, y: f32| {
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy) = (fx as i32, fy as i32);
        let (tx, ty) = (smooth(x - fx), smooth(y - fy));
        let a = hash(ix, iy);
        let b = hash(ix + 1, iy);
        let c = hash(ix, iy + 1);
        let d = hash(ix + 1, iy + 1);

        (a + (b - a) * tx) + ((c + (d - c) * tx) - (a + (b - a) * tx)) * ty
    };

    let mut grit = seed | 1;
    let mut next = move || {
        grit ^= grit << 13;
        grit ^= grit >> 17;
        grit ^= grit << 5;
        (grit >> 8) as f32 / ((1u32 << 24) as f32)
    };

    let mut pixels = Vec::with_capacity((across * along * 4) as usize);

    for j in 0..along {
        let v = j as f32 / (along - 1).max(1) as f32;
        let down = from.y + v * size.y;

        for i in 0..across {
            let u = i as f32 / (across - 1).max(1) as f32;
            let wide = from.x + u * size.x;

            // the stains, in two sizes and the same both ways, because a
            // roof has no up
            let blotch =
                noise(wide * 0.5, down * 0.5) * 0.62 + noise(wide * 1.7, down * 1.7) * 0.38;

            // how far into its own bay this is, nought at a joint and one in
            // the middle of it, counted off the world's grid
            let into = |at: f32| ((at / bay).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let (from_x, from_z) = (into(wide), into(down));

            // the joint itself, a finger wide
            let joint = (from_x.max(from_z) - 1.0 + 0.04 / bay).max(0.0) * 6.0;
            // and the water that stands in the middle of a bay, in the bays
            // that hold it. Every bay pooling by the same amount is seven by
            // seven dark smudges on a grid, which is a pattern rather than a
            // roof: the same fault `plastered`'s streaks had, where a wall
            // that streaks every hand's breadth is a wall with a pattern on
            // it.
            let lies = hash(
                (wide / bay).floor() as i32,
                (down / bay).floor() as i32 + 977,
            );
            let pooled = (1.0 - from_x.max(from_z)) * (lies * lies) * 0.26;

            let tone = 0.86 + (blotch - 0.5) * 0.22 - joint.min(0.26) - pooled - next() * 0.04;
            let tone = tone.clamp(0.08, 1.0);

            // bleached: the ochre is still under it but the sun has taken
            // most of the red out, so the three channels run much closer
            pixels.extend_from_slice(&[
                (tone * 178.0).min(255.0) as u8,
                (tone * 174.0).min(255.0) as u8,
                (tone * 158.0).min(255.0) as u8,
                255,
            ]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(across, along, pixels)
}

#[cfg(test)]
mod screed_tests {
    use super::*;

    /// How dark a band of rows is, taken off the green channel.
    fn tone(skin: &blitzkit::texture::TextureData, from: u32, rows: u32) -> f32 {
        let level = &skin.levels[0];
        let (wide, mut sum) = (level.width, 0.0f64);

        for j in from..from + rows {
            for i in 0..wide {
                sum += f64::from(level.pixels[((j * wide + i) * 4 + 1) as usize]);
            }
        }

        (sum / f64::from(rows * wide)) as f32
    }

    /// And two pieces of one roof agree where they meet, which is what
    /// laying it out from the world is for. Counted off each piece the two
    /// have different bays and different stains, and a roof made of eight
    /// pieces is eight patches of screed.
    #[test]
    fn two_pieces_of_a_roof_meet() {
        let (near, far) = (
            screeded(SCREED_SEED, vec2(0.0, 0.0), vec2(4.0, 4.0), BAY),
            screeded(SCREED_SEED, vec2(4.0, 0.0), vec2(4.0, 4.0), BAY),
        );
        let (one, two) = (&near.levels[0], &far.levels[0]);

        assert_eq!(one.height, two.height);

        for j in 0..one.height {
            let last = ((j * one.width + one.width - 1) * 4 + 1) as usize;
            let first = ((j * two.width) * 4 + 1) as usize;
            let gap = i32::from(one.pixels[last]) - i32::from(two.pixels[first]);

            assert!(
                gap.abs() <= 8,
                "row {} ends at {} and the next piece opens at {}",
                j,
                one.pixels[last],
                two.pixels[first]
            );
        }
    }

    /// A roof has no dark edge, which is the whole reason it is not
    /// `plastered` laid flat. Every mark in that picture is about a wall
    /// standing up, and the foot of a wall is thirty per cent darker than
    /// the rest of it: laid flat that is a dark band along one edge of a
    /// thirteen metre roof.
    #[test]
    fn a_roof_is_not_darker_at_one_edge() {
        let size = vec2(13.1, 13.1);
        let skin = screeded(SCREED_SEED, vec2(-9.3, -10.05), size, BAY);
        let rows = skin.levels[0].height;
        let band = rows / 12;
        let middle = tone(&skin, rows / 2 - band / 2, band);

        for (name, from) in [("the near edge", 0), ("the far edge", rows - band)] {
            let edge = tone(&skin, from, band);

            assert!(
                (edge - middle).abs() / middle < 0.06,
                "{} is {:.0} against {:.0} in the middle",
                name,
                edge,
                middle
            );
        }
    }
}

/// The pond: how far across, how deep, and where it sits in the garden.
///
/// Off centre and off square. A pond in the middle of a square room is a
/// swimming bath, and the whole of what this kind of garden looks like is
/// things placed so that no two of them line up.
pub const POND: Vec2 = vec2(7.0, 5.4);
pub const POND_DEEP: f32 = 0.85;
pub const POND_AT: Vec2 = vec2(-1.1, 1.4);

/// How high the bank round the water stands out of the gravel, how far below
/// its top the water sits, and how wide the band of stone is.
///
/// The bank is higher than you can step, and that number is not a choice. The
/// garden's ground is one slab under the whole of it, the pond included, so
/// there is no hole to fall into: the water is drawn over ground you can stand
/// on, and anything round it low enough to climb is a lip you walk over to
/// stand on the pond. `walk::STEP` is 0.42, and this has to clear it.
///
/// A raised pond rather than a sunken one with a wall round it, because the
/// second is a trough. The water comes up to a hand's width under the lip,
/// which is where a koi pond's water is: near enough the top to be the thing
/// you see when you look at it, and near enough to lean on.
pub const BANK_UP: f32 = 0.46;
pub const BRIM: f32 = 0.10;
pub const KERB: f32 = 0.45;

/// Where the pond's water sits, how far across it is and how deep.
pub fn pond(reaches: f32) -> (Vec3, Vec2, f32) {
    let middle = at(reaches);

    (
        vec3(middle.x + POND_AT.x, BANK_UP - BRIM, middle.z + POND_AT.y),
        POND,
        POND_DEEP,
    )
}

/// The stone round the pond and the basin under it, as boxes.
///
/// The kerb stands a little proud of the gravel and the basin hangs below it,
/// so the water is held in a stone trough rather than lying on the floor.
pub fn basin(reaches: f32) -> Vec<Aabb> {
    let mut out = bank(reaches);
    out.push(bed(reaches));
    // and the stones set on the bank, which are things to walk round in their
    // own right rather than a pattern on it
    out.extend(edging(reaches).into_iter().map(|edge| {
        let (long, across) = if edge.turn.cos().abs() > 0.5 {
            (edge.size.x, edge.size.z)
        } else {
            (edge.size.z, edge.size.x)
        };

        Aabb::from_center_size(
            edge.at + Vec3::Y * edge.size.y * 0.5,
            vec3(long, edge.size.y, across),
        )
    }));

    out
}

/// The bank: four runs round the lip, meeting at the corners, each one the
/// basin's wall on that side and its rim in the same box.
///
/// Each overlaps the next at a corner, which is hidden rather than fighting: a
/// corner inside a corner.
///
/// The bank is what holds the water and what stops you walking into it. The
/// stones are set on top of it: they vary, and a thing that varies cannot also
/// be the thing that has to be continuous and higher than a step.
pub fn bank(reaches: f32) -> Vec<Aabb> {
    let (water, size, deep) = pond(reaches);
    let half = size * 0.5;
    let out = KERB;
    let foot = water.y - deep;
    let up = (foot + BANK_UP) * 0.5;
    let thick = BANK_UP - foot;

    vec![
        Aabb::from_center_size(
            vec3(water.x, up, water.z - half.y - out * 0.5),
            vec3(size.x + out * 2.0, thick, out),
        ),
        Aabb::from_center_size(
            vec3(water.x, up, water.z + half.y + out * 0.5),
            vec3(size.x + out * 2.0, thick, out),
        ),
        Aabb::from_center_size(
            vec3(water.x - half.x - out * 0.5, up, water.z),
            vec3(out, thick, size.y),
        ),
        Aabb::from_center_size(
            vec3(water.x + half.x + out * 0.5, up, water.z),
            vec3(out, thick, size.y),
        ),
    ]
}

/// How long the stones round the lip run, how high they stand, and how far
/// across the band each is.
///
/// Across more than the band is wide, and set towards the water, so a stone
/// leans out over it. A run of them cut flush with the water's edge is a kerb
/// however irregular it is: what breaks the line is the shadow under an
/// overhang.
pub const EDGE_LONG: (f32, f32) = (0.52, 1.12);
pub const EDGE_UP: (f32, f32) = (0.12, 0.26);
pub const EDGE_ACROSS: (f32, f32) = (0.46, 0.62);
pub const EDGE_OVER: f32 = 0.42;

/// How far a stone is bedded into the top of the bank.
///
/// A little. Sat on it they are a course of blocks, and what wants to be true
/// of a set stone is that it was put where it is and the bank was made to take
/// it.
pub const EDGE_BED: f32 = 0.055;

/// How far apart the stones are set, and how wide the occasional proper gap is.
///
/// Neither is a gap you can get through: a body is nine tenths across, and a
/// hole in the stones that lets you walk into the pond is a hole whichever way
/// it looks.
pub const EDGE_GAP: f32 = 0.055;
pub const EDGE_BREAK: f32 = 0.34;

/// How much taller a rough stone stands than a flat one in the same run.
///
/// A lip of flats alone is crazy paving stood on edge. What an edge like this
/// is, is mostly flats with a boulder every few feet holding them, and the
/// boulder is the taller thing or there is no point to it.
pub const EDGE_ROUGH: f32 = 1.45;

/// One stone set round the lip.
pub struct Edge {
    pub at: Vec3,
    /// Along the side it is on, up, and across the band.
    pub size: Vec3,
    pub turn: f32,
    pub cut: usize,
    /// Whether it is a boulder rather than a flat.
    pub rough: bool,
}

/// The stones round the lip of the pond.
///
/// Laid along each side in turn and a bigger one at each corner, which is how
/// an edge like this is actually built: the corners are set first because they
/// are the two directions at once, and the runs are filled in between them.
pub fn edging(reaches: f32) -> Vec<Edge> {
    let (water, size, _) = pond(reaches);
    let half = size * 0.5;
    let out = KERB;
    // the stones sit towards the water across the band, so their inner halves
    // are inside the bank and their outer edges stand proud of it
    let set = out * EDGE_OVER;

    let mut laid = Vec::new();
    let mut n = 0usize;
    // a wiggle that is the same every run and different every stone
    let mut wiggle = move |step: usize| {
        let on = (n as f32 * 2.3999632 + step as f32 * 0.7).sin() * 0.5 + 0.5;
        n += 1;

        on.clamp(0.0, 1.0)
    };

    for (side, (middle, along, across)) in [
        (
            vec3(water.x, BANK_UP - EDGE_BED, water.z - half.y - set),
            vec2(1.0, 0.0),
            vec2(0.0, -1.0),
        ),
        (
            vec3(water.x, BANK_UP - EDGE_BED, water.z + half.y + set),
            vec2(1.0, 0.0),
            vec2(0.0, 1.0),
        ),
        (
            vec3(water.x - half.x - set, BANK_UP - EDGE_BED, water.z),
            vec2(0.0, 1.0),
            vec2(-1.0, 0.0),
        ),
        (
            vec3(water.x + half.x + set, BANK_UP - EDGE_BED, water.z),
            vec2(0.0, 1.0),
            vec2(1.0, 0.0),
        ),
    ]
    .iter()
    .enumerate()
    {
        let run = if along.x > 0.5 { size.x } else { size.y };
        let turn = if along.x > 0.5 {
            0.0
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let mut on = 0.0;

        while on < run {
            let long = (EDGE_LONG.0 + (EDGE_LONG.1 - EDGE_LONG.0) * wiggle(0)).min(run - on);

            // a stub is not a stone. The leftover at the end of a run goes to
            // the corner rather than being laid as a chip.
            if long < EDGE_LONG.0 * 0.6 {
                break;
            }

            let at = middle
                + Vec3::new(along.x, 0.0, along.y) * (on + long * 0.5 - run * 0.5)
                + Vec3::new(across.x, 0.0, across.y) * (wiggle(1) - 0.5) * 0.06;

            // one in three a boulder, and the long stones stay flat: a
            // boulder as long as a bench is a wall
            let rough = laid.len() % 3 == 1 && long < EDGE_LONG.1 * 0.8;
            let up = (EDGE_UP.0 + (EDGE_UP.1 - EDGE_UP.0) * wiggle(2))
                * if rough { EDGE_ROUGH } else { 1.0 };

            laid.push(Edge {
                at,
                size: vec3(
                    long,
                    up,
                    EDGE_ACROSS.0 + (EDGE_ACROSS.1 - EDGE_ACROSS.0) * wiggle(3),
                ),
                // a few degrees each, so the run is set and not sawn
                turn: turn + (wiggle(4) - 0.5) * 0.17,
                cut: (side + laid.len()) % CUTS.len(),
                rough,
            });

            on += long
                + if laid.len() % 4 == 2 {
                    EDGE_BREAK
                } else {
                    EDGE_GAP
                };
        }
    }

    // and the four corners, which are two directions at once and so the biggest
    // stones in the run
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = vec3(
            water.x + x * (half.x + set),
            BANK_UP - EDGE_BED,
            water.z + z * (half.y + set),
        );

        laid.push(Edge {
            at,
            size: vec3(
                EDGE_LONG.1 * 0.78,
                EDGE_UP.1 * EDGE_ROUGH,
                EDGE_ACROSS.1 * 1.05,
            ),
            turn: (x * z) * 0.6,
            cut: ((x + 1.0) as usize + (z + 1.0) as usize * 2) % CUTS.len(),
            // a boulder at each corner, which is what holds a run of flats
            rough: true,
        });
    }

    laid
}

/// The bed of it, which is what stops you at the bottom and what you see
/// through the water.
pub fn bed(reaches: f32) -> Aabb {
    let (water, size, deep) = pond(reaches);

    Aabb::from_center_size(
        vec3(water.x, water.y - deep - 0.15, water.z),
        vec3(size.x, 0.3, size.y),
    )
}

/// How far a tree leans off upright, as a share of its own height, and how
/// sharply the lean comes on up the trunk.
///
/// Leaning, because a tree in a garden like this is pruned for years to lean,
/// and a straight trunk with discs on it is a lollipop. Which way it leans is
/// not written down: every one of them leans towards the water, which is what
/// they are pruned to do and what puts something over the pond to look through.
///
/// The bend comes on with the square and a bit of the height, so the foot is
/// upright and the lean is in the top half. A straight slope is a mast guyed
/// over; a tree bends.
pub const LEANS: f32 = 0.26;
pub const BENDS: f32 = 1.7;

/// One tree.
pub struct Tree {
    pub at: Vec3,
    pub tall: f32,
    pub wide: f32,
    /// Which way it leans, as a direction on the floor.
    pub leans: Vec2,
    pub kind: Kind,
    pub seed: u32,
}

/// Where the trees stand, how tall each is and how wide its crown.
///
/// Three, in no line and no two the same size. Four would fill it and two
/// would look placed.
///
/// None of them near the door. One stood two paces inside it and square in
/// front of it, which is a tree you walk into on the way in and, from a step
/// further, a tree whose crown is the whole sky.
pub fn trees(reaches: f32) -> Vec<Tree> {
    let middle = at(reaches);
    let (water, _, _) = pond(reaches);

    [
        (vec2(-5.3, -3.6), 4.1f32, 3.6f32, Kind::Pine, 0x3D71u32),
        (vec2(5.0, 4.2), 3.2, 2.8, Kind::Pine, 0x8C44),
        (vec2(-2.7, -4.4), 1.9, 2.2, Kind::Bonsai, 0x16BE),
    ]
    .iter()
    .map(|(off, tall, wide, kind, seed)| {
        let stands = vec3(middle.x + off.x, 0.0, middle.z + off.y);

        Tree {
            at: stands,
            tall: *tall,
            wide: *wide,
            leans: vec2(water.x - stands.x, water.z - stands.z).normalize_or_zero(),
            kind: *kind,
            seed: *seed,
        }
    })
    .collect()
}

/// How far along its lean a trunk is a given way up itself, from nought at the
/// foot to one at the top.
pub fn bend(on: f32) -> f32 {
    on.clamp(0.0, 1.0).powf(BENDS)
}

/// Where a tree's trunk is a given way up itself.
///
/// The one account of the trunk's line. The mesh is built from it, the pads
/// hang off it, the limbs start on it and the collider follows it, and the
/// first version of this had the lean written into the mesh and the pads
/// placed on the straight line the trunk used to be on, so every pad floated
/// off the side of the tree it belonged to.
pub fn trunk_at(tree: &Tree, on: f32) -> Vec3 {
    let out = tree.leans * tree.tall * LEANS * tree.kind.leans() * bend(on);

    tree.at + vec3(out.x, tree.tall * on.clamp(0.0, 1.0), out.y)
}

/// How thick a trunk is a given way up itself.
///
/// Thinner than it was by a fifth. The old number was never measured against
/// anything: the collider round a tree was a box 0.34 across and the trunk it
/// stood for was 0.42 at the foot, so the tree you walked round was narrower
/// than the tree you could see. Taking the collider off the trunk's own
/// thickness made the difference show up as three trees too close to the
/// walls, and the trunk was the thing that was wrong.
pub fn trunk_wide(tree: &Tree, on: f32) -> f32 {
    tree.kind.trunk_wide(on)
}

/// The trunk, bent along its own lean.
///
/// Built per tree rather than once and scaled, because the lean is a share of
/// the height and the thickness is not: one mesh scaled to two heights is a
/// sapling and a log.
pub fn trunk_mesh(tree: &Tree) -> blitzkit::mesh::MeshData {
    turned_trunk(tree, 10, 14)
}

/// And the same trunk for a tree past [`crate::field::DETAILED`]. Spec
/// 0139.
///
/// **Four sides and three steps.** At the distance this is for a trunk is
/// a pixel or two wide, and ten sides and fourteen steps of it is two
/// hundred and eighty triangles: twelve thousand trees from a ring is
/// three million of them, which was what was left of the swing once the
/// crowns went.
///
/// Three steps rather than one, because the lean is the part of a trunk
/// you can still see at that size.
pub fn far_trunk_mesh(tree: &Tree) -> blitzkit::mesh::MeshData {
    turned_trunk(tree, 4, 3)
}

/// One profile for both, so a coarse trunk is the same tree as a fine one.
fn turned_trunk(tree: &Tree, round: u32, up: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::TAU;

    let mut mesh = blitzkit::mesh::MeshData::surface(round, up, |u, v| {
        let round = -u * TAU;
        let wide = trunk_wide(tree, v) * 0.5;
        let on = trunk_at(tree, v) - tree.at;

        vec3(round.cos() * wide + on.x, on.y, round.sin() * wide + on.z)
    });
    mesh.compute_normals();

    mesh
}

/// The box a trunk fills, which is what you walk round.
///
/// Up to head height and no further. A leaning trunk is somewhere else at the
/// top than at the foot, and a box at the foot lets you walk through the part
/// of it that is actually in front of your face; a box round the whole lean is
/// a tree you cannot get near on the side it leans away from.
pub fn trunk_box(tree: &Tree) -> Aabb {
    let head = (1.8f32 / tree.tall).min(1.0);
    let top = trunk_at(tree, head);
    let foot = trunk_wide(tree, 0.0);

    Aabb::from_center_size(
        vec3(
            (tree.at.x + top.x) * 0.5,
            tree.tall * 0.5,
            (tree.at.z + top.z) * 0.5,
        ),
        vec3(
            foot + (top.x - tree.at.x).abs(),
            tree.tall,
            foot + (top.z - tree.at.z).abs(),
        ),
    )
}

/// What kind of tree one is.
///
/// **Five kinds, because one kind was a blob.** Jake, three times on
/// 2026-11-04: the trees look like bulbs, and they should look like bonsais,
/// firs, pines, oaks, aspens. One shape of crown is one tree however many of
/// them you stand, and the thing that tells a fir from an oak at thirty
/// metres is the outline and nothing else.
///
/// The garden takes the two that belong in a garden like this and the field
/// takes the rest, because `garden::Tree` is what the field stands its own
/// trees from as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A pruned garden pine: clouds of needles at the ends of cleared limbs,
    /// going round as they go up, with sky between them. What all three of
    /// these used to be.
    Pine,
    /// The same tree kept small and worked harder: low, leaning, and wide
    /// for its height.
    Bonsai,
    /// A fir: branches the whole way down and no clearing at all, so the
    /// outline is one cone.
    Fir,
    /// An oak: a short heavy trunk under one round mass.
    Oak,
    /// An aspen: a pale pole with a narrow crown at the top of it.
    Aspen,
}

/// Which picture a kind wears.
///
/// Two and not five. The crown's shape is what reads at a distance and the
/// leaf is what reads when you are under it, so five outlines are worth
/// drawing and five leaf pictures are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Needle,
    Broad,
}

/// Where one mass of foliage sits on a tree: how far up the trunk, how far
/// out from it, how far round, and how wide.
pub type Mass = (f32, f32, f32, f32);

impl Kind {
    pub fn leaf(self) -> Leaf {
        match self {
            Kind::Pine | Kind::Bonsai | Kind::Fir => Leaf::Needle,
            Kind::Oak | Kind::Aspen => Leaf::Broad,
        }
    }

    /// The masses of foliage this kind carries.
    ///
    /// A pine's go round the trunk with gaps between them, which is what
    /// pruning one leaves. A fir's step in as they go up and touch, which is
    /// a cone. An oak's are one mass four ways. An aspen's are a narrow
    /// column at the top of a bare pole.
    pub fn crown(self) -> &'static [Mass] {
        match self {
            Kind::Pine => &[
                (0.45, 0.44, 0.00, 0.62),
                (0.58, 0.38, 0.42, 0.50),
                (0.70, 0.33, 0.80, 0.47),
                (0.83, 0.28, 0.24, 0.37),
                (0.98, 0.05, 0.62, 0.29),
            ],
            Kind::Bonsai => &[
                (0.50, 0.54, 0.00, 0.60),
                (0.71, 0.45, 0.46, 0.46),
                (0.94, 0.14, 0.81, 0.36),
            ],
            Kind::Fir => &[
                (0.26, 0.07, 0.00, 0.98),
                (0.39, 0.06, 0.31, 0.87),
                (0.52, 0.06, 0.62, 0.74),
                (0.64, 0.05, 0.93, 0.61),
                (0.76, 0.04, 0.24, 0.46),
                (0.87, 0.03, 0.55, 0.32),
                (0.97, 0.00, 0.86, 0.17),
            ],
            Kind::Oak => &[
                (0.60, 0.31, 0.00, 0.84),
                (0.71, 0.34, 0.34, 0.79),
                (0.80, 0.25, 0.67, 0.70),
                (0.89, 0.12, 0.17, 0.54),
            ],
            Kind::Aspen => &[
                (0.58, 0.13, 0.00, 0.36),
                (0.71, 0.16, 0.37, 0.42),
                (0.83, 0.13, 0.71, 0.37),
                (0.94, 0.07, 0.14, 0.26),
            ],
        }
    }

    /// How many sprigs one of those masses is built from.
    ///
    /// A mass is not a solid and never was. What it is, is a handful of
    /// sprigs clumped at the end of a limb with sky between them, and the
    /// count is how close that clump is to closing up: an oak's does, a
    /// pine's must not.
    pub fn sprigs(self) -> usize {
        match self {
            Kind::Pine => 7,
            Kind::Bonsai => 8,
            Kind::Fir => 6,
            Kind::Oak => 9,
            Kind::Aspen => 7,
        }
    }

    /// How thick its trunk is a given way up itself.
    ///
    /// An oak's is a leg, an aspen's is a pole that hardly tapers, and a
    /// bonsai's is thick for its height because that is what makes one read
    /// as old rather than young.
    pub fn trunk_wide(self, on: f32) -> f32 {
        let (foot, lost, flare) = match self {
            Kind::Pine => (0.26, 0.14, 0.08),
            Kind::Bonsai => (0.34, 0.17, 0.14),
            Kind::Fir => (0.30, 0.22, 0.09),
            Kind::Oak => (0.46, 0.26, 0.18),
            Kind::Aspen => (0.21, 0.07, 0.04),
        };

        foot - on * lost + (1.0 - on).powi(4) * flare
    }

    /// How far it leans, against [`LEANS`], which is the pine's own.
    pub fn leans(self) -> f32 {
        match self {
            Kind::Pine => 1.0,
            Kind::Bonsai => 1.35,
            Kind::Fir => 0.15,
            Kind::Oak => 0.55,
            Kind::Aspen => 0.3,
        }
    }

    /// What its foliage colour is multiplied by.
    ///
    /// A fir is nearly black against an aspen, and that difference is most of
    /// what tells a conifer from a broadleaf in the half light this garden is
    /// usually seen in.
    pub fn tint(self) -> Vec3 {
        match self {
            Kind::Pine => vec3(1.0, 1.0, 1.0),
            Kind::Bonsai => vec3(0.94, 1.02, 0.92),
            Kind::Fir => vec3(0.66, 0.80, 0.74),
            Kind::Oak => vec3(1.06, 1.08, 0.80),
            Kind::Aspen => vec3(1.24, 1.26, 0.78),
        }
    }

    /// And its bark.
    ///
    /// **All of them darker than `aim::BARK` on its own.** That colour was
    /// picked when a crown was a handful of closed blobs and the trunk under
    /// it was a sliver you saw between them. A crown of cutouts has sky
    /// through it, so the whole trunk is on show now, and at this one it came
    /// out paler than the plaster behind it, which no bark does.
    ///
    /// The aspen goes the other way, because a pale trunk is the whole of
    /// what an aspen looks like.
    pub fn bark(self) -> Vec3 {
        match self {
            Kind::Pine => vec3(0.62, 0.56, 0.52),
            Kind::Bonsai => vec3(0.56, 0.50, 0.46),
            Kind::Fir => vec3(0.50, 0.47, 0.45),
            Kind::Oak => vec3(0.58, 0.55, 0.52),
            Kind::Aspen => vec3(1.55, 1.52, 1.34),
        }
    }
}

/// One sprig of foliage: where it hangs, how far across and how tall its
/// picture is drawn, how far round it is turned, and how dark it is.
pub struct Sprig {
    pub at: Vec3,
    pub wide: f32,
    pub tall: f32,
    pub turn: f32,
    /// What its colour is multiplied by, so a crown has depth rather than
    /// reading as one cut-out shape. Around one, never past it.
    pub shade: f32,
}

/// How tall a sprig's picture is against how wide, and how far a sprig sits
/// from the middle of its mass as a share of that mass's width.
pub const SPRIG_TALL: f32 = 0.78;
pub const SPRIG_OUT: f32 = 0.34;
/// And how big one sprig is against the mass it is part of.
///
/// Over a half, so [`Kind::sprigs`] of them round a ring of [`SPRIG_OUT`]
/// close up into one outline with gaps rather than reading as a ring of
/// separate blobs.
pub const SPRIG_BY: f32 = 0.66;

/// The middle of each mass of foliage, and how far across it is.
///
/// **One account of them, because the sprigs and the limbs both ask.** The
/// limb goes to the mass and the sprigs clump round it, and worked out twice
/// those are two clumps a hand's breadth apart with a branch ending in the
/// gap between them.
pub fn masses(tree: &Tree) -> Vec<(Vec3, f32)> {
    let about = (tree.seed % 360) as f32 / 360.0;

    tree.kind
        .crown()
        .iter()
        .map(|(up, out, round, wide)| {
            // turned round by the tree's own amount, so two trees of one kind
            // are not the same tree twice
            let round = (round + about) * std::f32::consts::TAU;
            let along = vec2(round.cos(), round.sin()) * out * tree.wide;
            let on = trunk_at(tree, *up);

            (vec3(on.x + along.x, on.y, on.z + along.y), wide * tree.wide)
        })
        .collect()
}

/// The sprigs of one tree.
pub fn sprigs(tree: &Tree) -> Vec<Sprig> {
    let about = (tree.seed % 360) as f32 / 360.0;
    let each = tree.kind.sprigs();

    masses(tree)
        .into_iter()
        .enumerate()
        .flat_map(move |(n, (middle, across))| {
            let round = (tree.kind.crown()[n].2 + about) * std::f32::consts::TAU;

            // the sprigs of this one mass, round its middle and a little up
            // and down, so the clump has a top and an underside rather than
            // lying in one plane
            (0..each).map(move |t| {
                let turn = round + n as f32 * 0.9;
                let about = turn + t as f32 * std::f32::consts::TAU / each as f32;
                let lean = ((n * each + t) as f32 * 2.399).sin();
                let out = across * SPRIG_OUT * (0.78 + lean.abs() * 0.3);
                let wide = across * SPRIG_BY * (0.86 + lean.abs() * 0.24);

                Sprig {
                    at: vec3(
                        middle.x + about.cos() * out,
                        middle.y + lean * across * 0.11,
                        middle.z + about.sin() * out,
                    ),
                    wide,
                    tall: wide * SPRIG_TALL,
                    turn: about * 1.7,
                    // the ones that sit lower in the clump are the ones the
                    // sky reaches last
                    shade: 0.80 + (lean * 0.5 + 0.5) * 0.28,
                }
            })
        })
        .collect()
}

/// The limb under each mass: where it leaves the trunk and where it ends.
///
/// A mass with no limb is a cloud. The limb leaves the trunk a little below
/// it, because a branch goes out and up rather than straight out.
///
/// **One a mass and not one a sprig.** Per sprig it was thirty-five branches
/// out of one trunk, and what that draws is a bramble: the sprigs are a
/// clump at the end of one limb, so the limb goes to the clump and stops
/// inside it.
pub fn limbs(tree: &Tree) -> Vec<(Vec3, Vec3)> {
    masses(tree)
        .into_iter()
        .map(|(middle, _)| {
            let on = ((middle.y / tree.tall) - LIMB_UNDER).max(0.0);

            (trunk_at(tree, on), middle)
        })
        .collect()
}

/// How far below its sprig a limb leaves the trunk, as a share of the height,
/// and how thick a limb is.
pub const LIMB_UNDER: f32 = 0.12;
pub const LIMB_THICK: f32 = 0.055;

/// How many texels across a sprig's picture is drawn.
pub const SPRIG_PIXELS: u32 = 64;

/// The mesh a sprig is drawn on: three planes through its upright at sixty
/// degrees to each other, each drawn both ways round, centred on itself.
///
/// **The same trick as `field::tuft_mesh` and for the same reason.** A pad
/// was a squashed sphere, and a closed blob has a smooth outline whatever you
/// do to its skin: at ten metres what the eye reads is the outline, so the
/// tufting it was given on the morning of 2026-11-04 bought nothing and Jake
/// said so, twice. Foliage is not a solid of any shape. It is a silhouette
/// with sky through it, so it is drawn as one.
///
/// Centred rather than standing on its foot, which is the one difference from
/// the field's: a tuft of grass grows out of a point on the ground and a
/// sprig hangs in the air off the end of a limb.
///
/// **Every normal points straight up**, like the grass. A leaf's own normal
/// is whichever way that leaf happens to face, and a flat quad standing in a
/// crown has one normal for a hundred leaves: lit by it, a sprig turned away
/// from the sun goes black while the one beside it burns. Taking it from
/// above lights the crown as the one mass it is meant to read as.
/// How many shades a crown is baked in. Spec 0138.
///
/// **Because a sprig was an instance and a tree has thirty-five of them.**
/// From a ring with the field in frame that was 101,000 instances a frame
/// against 2,847 trees, which is 4.7 milliseconds of a budget of 8.3. Every
/// one of them stands at a fixed place in its own tree, so the whole crown
/// is one mesh; the only thing that differed between them was `shade`, and
/// an instance carries one colour.
///
/// Four, so a crown is four pushes instead of thirty-five. `shade` runs
/// from 0.80 to 1.08, so a bucket is seven hundredths of a multiplier: the
/// leaf clusters of one tree step rather than ramp, by about seven per cent
/// between neighbours, which is under what the clusters already vary by.
pub const SHADES: usize = 4;

/// The least and most a sprig's shade comes to, which the buckets divide.
///
/// Read off `sprigs` rather than written again: the two are the same number
/// and `tests::a_crown_is_the_sprigs_it_was` holds them together.
pub const SHADE_LEAST: f32 = 0.80;
pub const SHADE_MOST: f32 = 1.08;

/// Which bucket a shade falls in, and what that bucket is worth.
pub fn shade_bucket(shade: f32) -> usize {
    let through = (shade - SHADE_LEAST) / (SHADE_MOST - SHADE_LEAST);

    ((through * SHADES as f32) as usize).min(SHADES - 1)
}

pub fn shade_of(bucket: usize) -> f32 {
    let through = (bucket as f32 + 0.5) / SHADES as f32;

    SHADE_LEAST + (SHADE_MOST - SHADE_LEAST) * through
}

/// A tree kind's whole crown at one shade, in the tree's own frame. Spec
/// 0138.
///
/// **Baked rather than instanced**, per [`SHADES`]. Every sprig stands at a
/// fixed place, turn and size within its own tree, so what varies between
/// two trees of a kind is the one transform that carries the lot: where it
/// is rooted, which way it is turned, and how big it is.
pub fn crown_mesh(tree: &Tree, bucket: usize) -> blitzkit::mesh::MeshData {
    let one = sprig_mesh();
    let mut out = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());

    for sprig in sprigs(tree) {
        if shade_bucket(sprig.shade) != bucket {
            continue;
        }

        let turn = glam::Quat::from_rotation_y(sprig.turn);
        let scale = vec3(sprig.wide, sprig.tall, sprig.wide);
        let mut quad = one.clone();

        for vertex in quad.vertices.iter_mut() {
            let at = vec3(vertex.position[0], vertex.position[1], vertex.position[2]);
            let way = vec3(vertex.normal[0], vertex.normal[1], vertex.normal[2]);

            vertex.position = (sprig.at + turn * (at * scale)).to_array();
            vertex.normal = (turn * way).to_array();
        }

        out.extend(&quad);
    }

    out
}

/// The shape one blob of a far crown is drawn on: three quads, one in
/// each plane. Spec 0139.
///
/// **Not [`sprig_mesh`], whose three quads all stand upright.** That is
/// right for a sprig, which is seen from the side by somebody walking
/// under the tree and is one of several that hide each other. Seen from
/// above, which is where this is for, three upright quads are three
/// edges: the first build of this drew a wood of brown starfish from a
/// hundred metres up. One quad a plane covers every way of looking at it
/// for the same twelve triangles.
pub fn blob_mesh() -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for plane in 0..3 {
        let at = vertices.len() as u32;

        for (a, b, u, v) in [
            (-0.5, -0.5, 0.0, 1.0),
            (0.5, -0.5, 1.0, 1.0),
            (0.5, 0.5, 1.0, 0.0),
            (-0.5, 0.5, 0.0, 0.0),
        ] {
            let (position, normal) = match plane {
                0 => ([a, b, 0.0], [0.0, 0.0, 1.0]),
                1 => ([0.0, a, b], [1.0, 0.0, 0.0]),
                _ => ([a, 0.0, b], [0.0, 1.0, 0.0]),
            };

            vertices.push(Vertex::new(position, normal, [u, v]));
        }

        // and both ways round, since a face wound away from you is drawn
        // nowhere and a blob is seen from every side
        indices.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
        indices.extend([at, at + 2, at + 1, at, at + 3, at + 2]);
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// A tree kind's crown as it reads from far off: one blob a mass. Spec
/// 0139.
///
/// **The mass is what the tree is made of**, so this is not a cheaper
/// drawing of the crown but the thing the crown was grown from. At the
/// distance this is for, a mass is a few pixels and its thirty-odd sprigs
/// are one of them.
///
/// **Each blob is measured off its own clump and not off a share written
/// here.** How far a sprig stands out from its mass's middle and how wide
/// it is are [`sprigs`]'s business, and both carry a wobble that the
/// constants alone do not give: a blob sized from `SPRIG_OUT` and
/// `SPRIG_BY` came out a third short of what the clump reached, and a
/// crown that shrinks as you walk away from it is the one thing this must
/// not do.
pub fn far_crown_mesh(tree: &Tree) -> blitzkit::mesh::MeshData {
    let one = blob_mesh();
    let mut out = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());
    let each = tree.kind.sprigs().max(1);
    let all = sprigs(tree);

    for ((middle, _), clump) in masses(tree).into_iter().zip(all.chunks(each)) {
        let mut wide = 0.0_f32;
        let mut tall = 0.0_f32;

        for sprig in clump {
            let off = sprig.at - middle;

            wide = wide.max(vec2(off.x, off.z).length() + sprig.wide * 0.5);
            tall = tall.max(off.y.abs() + sprig.tall * 0.5);
        }

        let scale = vec3(wide * 2.0, tall * 2.0, wide * 2.0);
        let mut blob = one.clone();

        for vertex in blob.vertices.iter_mut() {
            let at = vec3(vertex.position[0], vertex.position[1], vertex.position[2]);

            vertex.position = (middle + at * scale).to_array();
        }

        out.extend(&blob);
    }

    out
}

/// How many sprigs one blob of a far crown stands for. Spec 0139.
///
/// **Read off the kinds rather than guessed**, since what a blob replaces
/// is a mass's own ring of sprigs and [`Kind::sprigs`] says how many that
/// is. They run six to nine, and the alpha this feeds is a power, so the
/// middle of that is near enough for all three and one picture a leaf
/// rather than one a kind.
pub const STANDS_FOR: usize = 7;

/// The same leaf picture, grown to stand for `instead_of` of them. Spec
/// 0139.
///
/// **Because one quad's picture does not compound and a clump's does.** A
/// mass is six to nine sprigs whose pictures lie over each other, and what
/// you see is all of them together; the blob that stands for that mass is
/// one quad carrying one picture, so at the picture's own coverage it is a
/// sparse spray where the clump was a solid lump. The first build of spec
/// 0139 drew a wood of half bare poles for exactly this.
///
/// **Grown and not darkened.** These pictures are cutouts, inked a texel
/// at a time: a needle is one texel wide and what is between two of them
/// is nothing at all. So raising the alpha does nothing, since there is no
/// alpha there to raise, which is what the first attempt at this did and
/// why the wood came back unchanged. What makes a thin mask cover more is
/// spreading it, and a line grown by `r` texels covers about `1 + 2r`
/// times what it did.
pub fn thickened(
    picture: &blitzkit::texture::TextureData,
    instead_of: usize,
) -> blitzkit::texture::TextureData {
    let level = &picture.levels[0];
    let (wide, tall) = (level.width as i32, level.height as i32);
    let mut pixels = level.pixels.clone();
    let grows = (instead_of.max(1) as i32 - 1) / 2;

    for _ in 0..grows {
        let was = pixels.clone();

        for y in 0..tall {
            for x in 0..wide {
                let me = ((y * wide + x) * 4) as usize;

                if was[me + 3] > 0 {
                    continue;
                }

                // the inked neighbours, averaged, so a grown edge is the
                // colour of what it grew out of rather than a flat tint
                let (mut sum, mut got) = ([0u32; 4], 0u32);

                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x + dx, y + dy);

                    if nx < 0 || ny < 0 || nx >= wide || ny >= tall {
                        continue;
                    }

                    let it = ((ny * wide + nx) * 4) as usize;

                    if was[it + 3] == 0 {
                        continue;
                    }

                    for channel in 0..4 {
                        sum[channel] += was[it + channel] as u32;
                    }

                    got += 1;
                }

                if got == 0 {
                    continue;
                }

                for channel in 0..4 {
                    pixels[me + channel] = (sum[channel] / got) as u8;
                }
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(level.width, level.height, pixels)
}

/// A tree kind's whole crown as one blob. Spec 0139.
///
/// **For a tree too far off to have parts.** One blob a mass is the shape
/// of a tree at a hundred and twenty metres; at three hundred the masses
/// are a pixel each and what they come to is one lump. The cost of a far
/// wood is its fragments and a mass's blobs overlap each other heavily,
/// so one lump covering the same silhouette is the same picture for a
/// third of the fill.
///
/// Measured off the blobs it stands for, the same way each of those is
/// measured off its own clump.
pub fn lump_mesh(tree: &Tree) -> blitzkit::mesh::MeshData {
    let blobs = far_crown_mesh(tree);
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);

    for one in blobs.vertices.iter() {
        let at = Vec3::from(one.position);

        low = low.min(at);
        high = high.max(at);
    }

    if !low.is_finite() || !high.is_finite() {
        return blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());
    }

    let middle = (low + high) * 0.5;
    let scale = high - low;
    let mut lump = blob_mesh();

    for vertex in lump.vertices.iter_mut() {
        let at = Vec3::from(vertex.position);

        vertex.position = (middle + at * scale).to_array();
    }

    lump
}

/// What shade a far crown is drawn in. Spec 0139.
///
/// **The mean of the [`SHADES`], and not one of them.** A crown is four
/// meshes because its sprigs carry four shades, which is a thing you can
/// see on a tree in front of you and not on a dot. Picking the bucket
/// above the middle drew a wood brighter than the one it stood for, and
/// the bucket below would draw a darker one: what a clump of all four
/// comes to is their average, so that is what this is.
pub fn far_shade() -> f32 {
    (0..SHADES).map(shade_of).sum::<f32>() / SHADES as f32
}

/// And a kind's limbs as one mesh, for the same reason.
///
/// **A limb is a length of trunk and the lengths do not change**, so the
/// fourteen thousand instances a frame they were coming to are three
/// meshes. The taper is the mesh's own, since every limb is the same
/// thickness at a given size.
pub fn limbs_mesh(tree: &Tree, limb: &blitzkit::mesh::MeshData) -> blitzkit::mesh::MeshData {
    let mut out = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());

    for (from, to) in limbs(tree) {
        let along = to - from;
        let long = along.length();

        if long <= 1e-3 {
            continue;
        }

        let turn = glam::Quat::from_rotation_arc(Vec3::Y, along / long);
        let scale = vec3(LIMB_THICK, long, LIMB_THICK);
        let mut one = limb.clone();

        for vertex in one.vertices.iter_mut() {
            let at = vec3(vertex.position[0], vertex.position[1], vertex.position[2]);
            let way = vec3(vertex.normal[0], vertex.normal[1], vertex.normal[2]);

            vertex.position = (from + turn * (at * scale)).to_array();
            vertex.normal = (turn * way).to_array();
        }

        out.extend(&one);
    }

    out
}

pub fn sprig_mesh() -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for face in 0..3 {
        let round = face as f32 / 3.0 * std::f32::consts::PI;
        let (out_x, out_z) = (round.cos() * 0.5, round.sin() * 0.5);
        let at = vertices.len() as u32;

        for (x, y, z, u, v) in [
            (-out_x, -0.5, -out_z, 0.0, 1.0),
            (out_x, -0.5, out_z, 1.0, 1.0),
            (out_x, 0.5, out_z, 1.0, 0.0),
            (-out_x, 0.5, -out_z, 0.0, 0.0),
        ] {
            vertices.push(Vertex::new([x, y, z], [0.0, 1.0, 0.0], [u, v]));
        }

        // and both ways round, because a face wound away from you is drawn
        // nowhere and half a sprig is half the time
        indices.extend([at, at + 1, at + 2, at, at + 2, at + 3]);
        indices.extend([at, at + 2, at + 1, at, at + 3, at + 2]);
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// A spray of needles, as a picture with nothing between them.
///
/// Drawn from a stem up the middle with needles off it either side, which is
/// what a pine's shoot is. The needles shorten toward the tip so the spray
/// comes to a point rather than ending square.
pub fn needles(seed: u32) -> blitzkit::texture::TextureData {
    let n = SPRIG_PIXELS;
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;

    let mut ink = |x: f32, y: f32, lit: f32| {
        let (at_x, at_y) = ((x * n as f32) as i32, ((1.0 - y) * n as f32) as i32);

        if at_x < 0 || at_x >= n as i32 || at_y < 0 || at_y >= n as i32 {
            return;
        }

        let at = ((at_y as u32 * n + at_x as u32) * 4) as usize;

        for (c, under) in [58.0f32, 104.0, 62.0].iter().enumerate() {
            pixels[at + c] = (under * lit).min(255.0) as u8;
        }
        pixels[at + 3] = 255;
    };

    // three shoots, fanned, each a stem with needles off it
    //
    // **Every ninth texel and not every third.** At every third the needles
    // of one shoot overlapped each other end to end, which draws a leaf: the
    // first of these came out as a dense green bush with no sky anywhere in
    // it, which is the fault the squashed spheres had. What says conifer is
    // the gaps.
    for shoot in 0..3 {
        let lean = (shoot as f32 - 1.0) * 0.30 + (roll(next()) - 0.5) * 0.12;
        let long = 0.66 + roll(next()) * 0.26;
        let lit = 0.78 + roll(next()) * 0.5;

        for step in 0..(n * 2) {
            let along = step as f32 / (n * 2) as f32;

            if along > long {
                break;
            }

            let up = 0.06 + along;
            let x = 0.5 + lean * along;

            // the stem, one texel of it
            ink(x, up, lit * 0.7);

            if step % 9 != 0 {
                continue;
            }

            // and a needle each side, shorter toward the tip, each a single
            // texel wide so that what lies between two of them is nothing
            let reach = (0.20 - along * 0.15).max(0.03) * (0.75 + roll(next()) * 0.5);

            for side in [-1.0f32, 1.0] {
                let rise = 0.55 + roll(next()) * 0.35;
                let fine = (reach * n as f32 * 2.2).ceil() as u32;
                let bright = lit * (0.8 + roll(next()) * 0.45);

                for one in 0..=fine {
                    let on = one as f32 / fine.max(1) as f32;

                    ink(
                        x + side * reach * on,
                        up + reach * on * rise,
                        bright * (1.0 - on * 0.28),
                    );
                }
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

/// A clump of broad leaves, as a picture with nothing between them.
///
/// Leaves and not one leaf. What hangs off the end of an oak's limb is a
/// handful of them at every angle, and a single leaf drawn large is a plant
/// in a pot.
/// How bright a broadleaf picture is before anything colours it.
///
/// Near the green it used to bake, so the shading across a sprig lands
/// where it did and only the hue has moved.
const BROAD_UNDER: f32 = 118.0;

pub fn broadleaf(seed: u32) -> blitzkit::texture::TextureData {
    let n = SPRIG_PIXELS;
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;

    let mut ink = |x: f32, y: f32, lit: f32| {
        let (at_x, at_y) = ((x * n as f32) as i32, ((1.0 - y) * n as f32) as i32);

        if at_x < 0 || at_x >= n as i32 || at_y < 0 || at_y >= n as i32 {
            return;
        }

        let at = ((at_y as u32 * n + at_x as u32) * 4) as usize;

        // **Grey, and the colour comes from outside.** This baked a green
        // of its own, which made the colour handed to the draw a tint on
        // a picture that was already green: `aim::leaf_of` turned the
        // field's broadleaves to gold and rust and the trees came out
        // green, four times over, because every one of those was
        // multiplied by this. What a leaf picture knows is the shape of
        // a leaf and how the light falls across it. Which leaf it is, in
        // what season, is the drawing's to say.
        for c in 0..3 {
            pixels[at + c] = (BROAD_UNDER * lit).min(255.0) as u8;
        }
        pixels[at + 3] = 255;
    };

    // a twig up the middle for them to hang off
    for step in 0..n {
        let up = step as f32 / n as f32;

        if up > 0.72 {
            break;
        }

        for off in -1i32..=1 {
            ink(0.5 + off as f32 / n as f32, 0.06 + up, 0.58);
        }
    }

    // and eleven leaves round it, each an ellipse on its own stalk
    for _ in 0..11 {
        let round = roll(next()) * std::f32::consts::TAU;
        let out = 0.1 + roll(next()) * 0.3;
        let (mid_x, mid_y) = (0.5 + round.cos() * out, 0.45 + round.sin() * out * 1.05);
        let long = 0.09 + roll(next()) * 0.07;
        let fat = long * (0.5 + roll(next()) * 0.25);
        let turn = roll(next()) * std::f32::consts::TAU;
        let lit = 0.72 + roll(next()) * 0.55;
        let (c, s) = (turn.cos(), turn.sin());

        let across = (long.max(fat) * n as f32).ceil() as i32 + 1;

        for dy in -across..=across {
            for dx in -across..=across {
                let (x, y) = (dx as f32 / n as f32, dy as f32 / n as f32);
                // in the leaf's own frame, so it can lie at any angle
                let (u, v) = (x * c + y * s, -x * s + y * c);

                if (u / long).powi(2) + (v / fat).powi(2) > 1.0 {
                    continue;
                }

                // darker down its middle, where a leaf folds along its vein
                ink(mid_x + x, mid_y + y, lit * (0.74 + (v / fat).abs() * 0.3));
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

/// Leaves on the ground, as a patch of them laid flat. Spec 0040.
///
/// **The sprig without its twig.** `broadleaf` is a spray of eleven
/// leaves round a stem, which is what hangs on a tree; this is five of
/// the same ellipses lying where they fell, spread over the whole square
/// rather than clustered about a middle, because a patch of litter has
/// no centre.
///
/// Grey, for the reason `broadleaf` is: what a leaf picture knows is the
/// shape and how the light falls across it. Which leaf it is, in what
/// season, is the drawing's to say, and litter takes the same
/// `aim::LEAF_TURNED` the tree above it took.
///
/// Thin on the square and not a carpet. Jake's photograph is litter deep
/// enough to walk through, and a patch dense enough for that is one
/// opaque brown square: what reads as fallen leaves is the gaps, with
/// the ground coming through between them.
pub fn fallen(seed: u32) -> blitzkit::texture::TextureData {
    let n = SPRIG_PIXELS;
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;

    let mut ink = |x: f32, y: f32, lit: f32| {
        let (at_x, at_y) = ((x * n as f32) as i32, ((1.0 - y) * n as f32) as i32);

        if at_x < 0 || at_x >= n as i32 || at_y < 0 || at_y >= n as i32 {
            return;
        }

        let at = ((at_y as u32 * n + at_x as u32) * 4) as usize;

        for c in 0..3 {
            pixels[at + c] = (BROAD_UNDER * lit).min(255.0) as u8;
        }
        pixels[at + 3] = 255;
    };

    for _ in 0..5 {
        // **Anywhere on the square**, and inset only by a leaf's length so
        // one does not hang off an edge: a patch laid beside another patch
        // would show the cut.
        let (mid_x, mid_y) = (0.2 + roll(next()) * 0.6, 0.2 + roll(next()) * 0.6);
        let long = 0.10 + roll(next()) * 0.06;
        let fat = long * (0.5 + roll(next()) * 0.25);
        let turn = roll(next()) * std::f32::consts::TAU;
        // a wider spread of shade than on the tree, because what is on the
        // ground has been there for different lengths of time
        let lit = 0.58 + roll(next()) * 0.62;
        let (c, s) = (turn.cos(), turn.sin());
        let across = (long.max(fat) * n as f32).ceil() as i32 + 1;

        for dy in -across..=across {
            for dx in -across..=across {
                let (x, y) = (dx as f32 / n as f32, dy as f32 / n as f32);
                let (u, v) = (x * c + y * s, -x * s + y * c);

                if (u / long).powi(2) + (v / fat).powi(2) > 1.0 {
                    continue;
                }

                ink(mid_x + x, mid_y + y, lit * (0.74 + (v / fat).abs() * 0.3));
            }
        }
    }

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

/// A limb: a taper from the trunk to the pad, built along y.
pub fn limb_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(7, 4, |v| (v, 1.0 - v * 0.45))
}

/// Where the stone lanterns stand and how tall each is.
///
/// On the pond's edge and among the trees, which is where they are put in a
/// real one: a lantern is there to light a path or a water's edge.
pub fn lanterns(reaches: f32) -> Vec<(Vec3, f32)> {
    let middle = at(reaches);
    let (water, size, _) = pond(reaches);
    let half = size * 0.5;

    let _ = (water, half);

    vec![
        (vec3(middle.x - 1.1, 0.0, middle.z + 6.8), 1.5),
        (vec3(middle.x + 5.6, 0.0, middle.z + 2.0), 1.2),
        (vec3(middle.x - 1.1, 0.0, middle.z - 4.6), 1.75),
    ]
}

/// A stone lantern, turned in one piece: foot, shaft, a wide roof and a cap.
pub fn lantern_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(12, 26, |v| {
        let waist = if v < 0.1 {
            // the foot, spreading
            0.52 - v * 2.0
        } else if v < 0.52 {
            // the shaft
            0.22
        } else if v < 0.62 {
            // the shelf the light sits on
            0.30 + (v - 0.52) * 2.0
        } else if v < 0.78 {
            // the light box
            0.46
        } else if v < 0.86 {
            // the roof, oversailing it
            0.72 - (v - 0.78) * 5.0
        } else {
            // and the cap
            0.26 * (1.0 - (v - 0.86) / 0.14)
        };

        (v, waist.max(0.02))
    })
}

/// The lit panel of a lantern: the light box and nothing else.
///
/// **A second mesh because it is the one part that is not stone.** The
/// lamp sits at `LANTERN_LIT` of the lantern's height, which is inside
/// the turned body, so every outward face of that body points away from
/// it: the lantern is the one thing in this garden its own lamp cannot
/// light. At night the sun is gone and the whole of it falls back to
/// ambient, which is why it read as a flat cutout with the form right and
/// no shading on it at all. Jake, 2026-11-04.
///
/// What a stone lantern looks like lit is dark stone with a bright
/// window, so the window is drawn separately and past one, which in this
/// engine is a thing that glows with no light on it.
///
/// Slightly proud of the body, per the rule this building has learned
/// four times: two faces in one plane fight, and a panel laid exactly on
/// the box would speckle as you walked.
pub const BOX_FROM: f32 = 0.62;
pub const BOX_TO: f32 = 0.78;
pub const BOX_PROUD: f32 = 1.03;

pub fn lantern_light_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(12, 6, |v| {
        let along = BOX_FROM + v * (BOX_TO - BOX_FROM);

        (along, 0.46 * BOX_PROUD)
    })
}

/// How far up a lantern its light sits, as a share of its height.
///
/// The lamps are worked out from the lanterns rather than written down a
/// second time, per what the cellar and the baths both learned: there is no
/// lamp in this garden that is not inside a lantern.
pub const LANTERN_LIT: f32 = 0.7;

/// Where the garden's lamps are, which is inside its lanterns.
pub fn lamps(reaches: f32) -> Vec<Vec3> {
    lanterns(reaches)
        .into_iter()
        .map(|(at, tall)| at + Vec3::Y * tall * LANTERN_LIT)
        .collect()
}

/// How finely the pond's water is cut up, how fast it settles and how fast a
/// wave crosses it.
///
/// Stiller than the baths. That pool is stirred by wading and by a fountain
/// and wants to answer at once; this one is a mirror with fish under it, and
/// what it has to do is hold a ring for long enough to be seen crossing.
pub const POND_CELLS: u32 = 64;
pub const SETTLES: f32 = 0.22;
pub const RUNS: f32 = 2.1;

/// How brightly a lantern burns and how far it carries.
///
/// Weak and short. A stone lantern holds a candle behind paper and lights the
/// few feet round itself; the garden's own light comes from the sky, and a
/// lantern that lit the whole room would be competing with a storm.
pub const LAMP_LIT: f32 = 1.5;
pub const LAMP_RANGE: f32 = 4.5;

/// How fat a koi is at its widest, as a fraction of its length, and how far
/// along it that is.
///
/// Forward of the middle, because a fish's shoulders are behind its head and
/// everything behind them is taper. A spindle fattest in the middle is a
/// lozenge and reads as a bar of soap.
pub const KOI_FAT: f32 = 0.26;
pub const KOI_SHOULDER: f32 = 0.62;

/// How wide a koi is against how deep it is. A fish is a flat thing carried on
/// edge, and a round one is a sausage.
pub const KOI_FLAT: f32 = 0.66;

/// How far behind the body the tail trails, how far across it spreads and how
/// far it swings, and how often it swings a second.
pub const FIN_LONG: f32 = 0.30;
pub const FIN_WIDE: f32 = 0.34;
pub const FIN_DEEP: f32 = 0.30;
pub const WAG: f32 = 0.34;
pub const BEATS: f32 = 0.75;

/// How far a koi rises and falls as it goes round, and how far under the
/// surface the shallowest of them may come.
///
/// They hang at a depth each and drift about it. Held exactly, three fish at
/// three fixed heights are three beads on three wires.
pub const BOB: f32 = 0.03;

/// How fat a koi is a given way along itself, nought at the tail and one at
/// the nose.
pub fn koi_waist(v: f32) -> f32 {
    if v >= KOI_SHOULDER {
        // the head, which is a quarter ellipse from the shoulder to a snout
        // that is blunt rather than pointed. A fish is not an arrow.
        let on = (v - KOI_SHOULDER) / (1.0 - KOI_SHOULDER);

        KOI_FAT * (1.0 - on * on * 0.86).max(0.0).sqrt()
    } else {
        // and the body behind them, down to the stalk the tail hangs off
        let on = v / KOI_SHOULDER;

        KOI_FAT * (0.07 + 0.93 * on.powf(0.75))
    }
}

/// The koi's body, turned like everything else round in this building.
pub fn koi_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(12, 18, |v| (v - 0.5, koi_waist(v)))
}

/// The tail: a fan off the stalk, root at nought and trailing edge at one.
///
/// What you see of a fish in dark water, before you see the fish, is the tail
/// going over. A body alone drifts like a leaf.
pub fn fin_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(8, 6, |v| (v, 0.10 + v * v * 0.90))
}

/// One koi's round: a circle, and nothing else.
///
/// Not simulated, per spec 0010. A fish that knows where another fish is, is a
/// spec of its own. What keeps three fixed circles from reading as three clock
/// hands is that no two share a middle, a speed, a direction or a depth, and
/// the depths are what keep them from swimming through each other.
#[derive(Clone, Copy)]
pub struct Round {
    /// The middle of the circle, from the middle of the water.
    pub about: Vec2,
    /// How far out from that middle it swims.
    pub out: f32,
    /// Turns a second, signed: a negative one goes round the other way.
    pub turns: f32,
    /// How far under the surface it hangs, and how often it rises and falls.
    pub under: f32,
    pub rises: f32,
    /// Nose to the root of the tail.
    pub long: f32,
    /// Where in its own circle it is when the room opens, in turns.
    pub from: f32,
}

/// The three of them.
///
/// Three, like the trees, and for the same reason: two is a pair and four is a
/// shoal. The outer one is the big one and the deep one is the small quick
/// one, which is the order a pond puts them in by itself.
pub const ROUNDS: [Round; 3] = [
    Round {
        about: vec2(-0.9, -0.3),
        out: 1.6,
        turns: 0.042,
        under: 0.17,
        rises: 0.11,
        long: 0.62,
        from: 0.0,
    },
    Round {
        about: vec2(1.2, 0.6),
        out: 1.5,
        turns: -0.055,
        under: 0.45,
        rises: 0.17,
        long: 0.54,
        from: 0.3,
    },
    Round {
        about: vec2(-0.4, 1.1),
        out: 0.8,
        turns: 0.071,
        under: 0.70,
        rises: 0.23,
        long: 0.42,
        from: 0.65,
    },
];

/// A koi as it is this instant.
pub struct Swims {
    pub at: Vec3,
    /// Which way its nose points, as a turn about y from +z.
    pub heading: f32,
    pub long: f32,
    /// How far the tail is over, in radians.
    pub wag: f32,
    /// How far under the surface it is hanging, which is what says how much
    /// of a wake it drags.
    pub under: f32,
}

/// Where the koi are now.
pub fn koi(reaches: f32, since: f32) -> Vec<Swims> {
    use std::f32::consts::TAU;

    let (water, _, _) = pond(reaches);

    ROUNDS
        .iter()
        .map(|round| {
            let round_to = (round.from + since * round.turns) * TAU;
            // the tangent is a quarter turn on from where it stands, and the
            // sign of `turns` is which quarter
            let way = round.turns.signum();
            let (dx, dz) = (-round_to.sin() * way, round_to.cos() * way);

            Swims {
                at: vec3(
                    water.x + round.about.x + round_to.cos() * round.out,
                    water.y - round.under + ((since * round.rises + round.from) * TAU).sin() * BOB,
                    water.z + round.about.y + round_to.sin() * round.out,
                ),
                heading: dx.atan2(dz),
                long: round.long,
                wag: ((since * BEATS + round.from) * TAU).sin() * WAG,
                under: round.under,
            }
        })
        .collect()
}

/// How hard a koi pushes the water over it, and how deep it has to be before
/// that push counts for nothing.
///
/// Per second, not per frame, so the wake is the same wake whatever the room
/// is managing. A koi near the surface drags a dimple after it and the deep
/// one drags nothing, which is the whole of why this pond is not a mirror.
///
/// Gentle. Three fish stirring hard is a chop, every facet of it catches the
/// sun, and a pond under a storm came out glittering like a sea. Most of the
/// time this is meant to be a mirror with something moving under it.
pub const STIRS: f32 = 0.28;
pub const SHOWS: f32 = 0.9;

/// How hard a koi at a given depth pushes, as a share of `STIRS`.
pub fn stirred(under: f32) -> f32 {
    (1.0 - under / SHOWS).clamp(0.0, 1.0).powi(2)
}

/// How many pixels a koi's skin is painted at.
pub const SKIN: u32 = 64;

/// A koi's skin: a pale ground with patches laid over it.
///
/// Painted rather than coloured, because one colour per fish is three fish the
/// colour of plastic. What a koi is, is the patching: a white one with red
/// over its shoulders is a different animal from a red one.
///
/// The patches run in `u`, which goes round the body, so one that falls off the
/// side comes back on the other. Along `v` it just stops, which is right: a
/// patch does not wrap round a nose.
pub fn koi_skin(seed: u32, patch: [f32; 3], patches: usize) -> blitzkit::texture::TextureData {
    let mut state = seed | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        (state >> 8) as f32 / ((1u32 << 24) as f32)
    };

    // each patch as a middle in uv, a size and a softness
    let blots: Vec<(f32, f32, f32, f32)> = (0..patches)
        .map(|_| {
            (
                next(),
                0.12 + next() * 0.76,
                0.10 + next() * 0.16,
                0.3 + next() * 0.5,
            )
        })
        .collect();

    let mut pixels = Vec::with_capacity((SKIN * SKIN * 4) as usize);
    for y in 0..SKIN {
        for x in 0..SKIN {
            let (u, v) = (x as f32 / SKIN as f32, y as f32 / SKIN as f32);
            let mut on: f32 = 0.0;

            for (bu, bv, size, soft) in blots.iter().copied() {
                // round the body the short way, so a patch at u nought is one
                // patch and not two half ones
                let du = (u - bu).abs().min(1.0 - (u - bu).abs());
                let dv = v - bv;
                let far = ((du * du) + (dv * dv)).sqrt() / size;
                let edge = (1.0 - far).clamp(0.0, 1.0);

                on = on.max(edge.powf(soft));
            }

            // hard edges. A koi's patches have a line round them; a soft wash
            // is a fish that has been left in the sun.
            let shaped = (on * 1.8 - 0.4).clamp(0.0, 1.0);
            let ground = [242.0, 240.0, 234.0];
            let paint =
                |n: usize| (ground[n] + (patch[n] * 255.0 - ground[n]) * shaped).round() as u8;

            pixels.extend_from_slice(&[paint(0), paint(1), paint(2), 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(SKIN, SKIN, pixels)
}

/// What each of the three wears: a seed, the colour of its patches and how
/// many it has.
///
/// A red one over white, an orange one carrying more of it, and a dark one
/// with a few patches of near black. Three fish of one colour is three of the
/// same fish.
pub const SKINS: [(u32, [f32; 3], usize); 3] = [
    (0x51C3, [0.84, 0.26, 0.12], 4),
    (0x2E07, [0.90, 0.48, 0.14], 6),
    (0x7A19, [0.14, 0.13, 0.16], 3),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0067: a fire is a hole in the picture at noon and a fire at
    /// night, and the difference is the renderer having no exposure rather
    /// than anything about the fire.
    #[test]
    fn a_fire_stops_clipping_to_white_when_the_sun_is_up() {
        let noon = when(0.25);
        let midnight = when(0.75);
        let wants =
            |since: f32| crate::aim::HEARTH_FIRE * firelight(since, crate::world::standing());

        // **What is asked for is before the sun, not after it.** The first
        // version of this asked the red to stay past one here, which is
        // what makes a glow on screen, and that is the wrong side of the
        // arithmetic: `gives_off` divides out the ambient and the noon sun
        // then multiplies on top, so a want of a third still clips. Held
        // to a third of what it asks for at night instead, which is a
        // flame that is damped rather than out.
        assert!(
            wants(noon).x > wants(midnight).x * 0.08,
            "a flame at noon asks for {:.2} in the red against {:.2} at night, which is out",
            wants(noon).x,
            wants(midnight).x
        );
        // **And well under it in the green, not merely under.**
        // [`gives_off`] divides out the ambient and nothing else, so a
        // surface the noon sun is also on lands several times what it
        // asked for: at 0.58 in the green, which is under one and looked
        // safe, the flame was still white on screen. Measured by rendering
        // the common at noon rather than by arithmetic, because the share
        // of sun on a flame depends on which way it is facing.
        assert!(
            wants(noon).y < 0.2,
            "a flame at noon asks for {:.2} in the green, which the sun on top of it \
             takes past one",
            wants(noon).y
        );
        // and the red stays the brightest by a long way, which is what
        // makes it orange rather than pale
        assert!(wants(noon).x > wants(noon).y * 2.0);
        assert!(
            wants(midnight).y > 1.2,
            "a flame at midnight asks for only {:.2} in the green",
            wants(midnight).y
        );

        // and never brighter as the sun rises, at any hour of the morning
        let mut was = wants(when(0.0)).x;

        for n in 1..100 {
            let now = wants(when(n as f32 * 0.0025)).x;

            assert!(now <= was + 1e-4, "a flame got brighter as the sun rose");
            was = now;
        }
    }

    /// Spec 0016: how far off a strike is sets everything about it, and it all
    /// moves together.
    ///
    /// The whole of the spec in one test. Any one of these alone can be
    /// satisfied by a constant, and the point is not that the thunder is late
    /// but that everything about a strike is one number told five ways.
    #[test]
    fn how_far_off_a_strike_is_sets_everything_about_it() {
        let near = Strike {
            at: 0.0,
            away: NEAR,
            bearing: 0.0,
            high: 0.5,
        };
        let far = Strike { away: FAR, ..near };

        // it is later
        assert!(
            far.late() > near.late() * 10.0,
            "the far strike is {:.2}s late and the near one {:.2}s",
            far.late(),
            near.late()
        );
        // and late by what the air actually costs, which is the exhibit
        assert!(
            (near.late() - NEAR / 343.0).abs() < 1e-4 && (far.late() - FAR / 343.0).abs() < 1e-3,
            "sound went at some speed other than 343 m/s"
        );

        // it lights the cloud less
        assert!(
            flash_lit(far.away) < flash_lit(near.away) * 0.5,
            "the far strike lights the deck to {:.3} against the near one's {:.3}",
            flash_lit(far.away),
            flash_lit(near.away)
        );
        // and it lights the garden far less, which is the difference you read
        // at a glance
        assert!(
            flash_fills(far.away) < flash_fills(near.away) * 0.02,
            "the far strike still fills the garden to {:.4}",
            flash_fills(far.away)
        );

        // and its thunder is a different sound and not the same one quieter.
        // Which recording it is comes from the distance, and so does how loud,
        // and those are the two halves of what a bang tells you.
        assert_ne!(
            crate::noise::rolled(near.away),
            crate::noise::rolled(far.away),
            "a strike at {:.0} m and one at {:.0} m are heard in the same band",
            near.away,
            far.away
        );
        assert!(
            crate::noise::carries(far.away) < crate::noise::carries(near.away) * 0.4,
            "the far bang carries {:.3} against the near one's {:.3}",
            crate::noise::carries(far.away),
            crate::noise::carries(near.away)
        );
    }

    /// Spec 0016: the strikes come in order and keep to their own slots, which
    /// is what lets `struck` and `heard` find one by walking a slot or two
    /// rather than by keeping a list.
    #[test]
    fn no_strike_overtakes_the_one_before_it() {
        let mut last = strike(0);

        for n in 1..400 {
            let next = strike(n);

            assert!(
                next.at > last.at,
                "strike {} is at {:.2} and {} at {:.2}",
                n,
                next.at,
                n - 1,
                last.at
            );
            assert!(
                next.away >= NEAR && next.away <= FAR,
                "strike {} is {:.0} m off",
                n,
                next.away
            );
            // and it is its own strike rather than the last one again. The
            // seeds here are 0, 1, 2, 3 rather than constants chosen to
            // differ, so a mixer weak in its low bits sends neighbours to the
            // same number: this storm struck twice from one place at one
            // distance, then twice from another, and the ordering above was
            // perfectly happy with it.
            //
            // Exactly equal and not merely close. Two strikes a few metres
            // apart in four hundred draws is chance doing what chance does,
            // and three floats agreeing to the bit is a seed that collapsed.
            assert!(
                (next.away, next.bearing, next.high) != (last.away, last.bearing, last.high),
                "strike {} is {:.0} m off at {:.3} and so, exactly, was {}",
                n,
                next.away,
                next.bearing,
                n - 1
            );
            last = next;
        }
    }

    /// Spec 0016: the flash flickers, because a bolt is several strokes down
    /// one channel and a single rise and fall is a light being switched on.
    #[test]
    fn the_flash_comes_back_rather_than_fading_once() {
        let many = 220;
        let read: Vec<f32> = (0..many)
            .map(|n| flashing(n as f32 / many as f32 * FLASHES))
            .collect();

        // it starts at full and ends at nothing
        assert!(read[0] > 0.9, "it opens at {:.3}", read[0]);
        assert!(read[many - 1] < 0.02, "it ends at {:.3}", read[many - 1]);

        // and it goes back up on the way down, more than once
        let returns = read
            .windows(3)
            .filter(|three| three[1] > three[0] && three[1] >= three[2])
            .count();

        assert!(
            returns >= 2,
            "the flash turned back up {} times, so it is one stroke",
            returns
        );
    }

    /// Spec 0016: what you can see and what you can hear are not the same
    /// strike, which is the whole exhibit stated as arithmetic.
    #[test]
    fn the_strike_you_see_is_not_the_strike_you_hear() {
        // a strike far enough off to still be in the air a second later, and
        // one that happens: spec 0066 drops the strikes whose own hour is not
        // a storm, and this is about the delay rather than about the filter
        let n = (0..200)
            .find(|n| strike(*n).late() > 2.0 && lands(*n))
            .expect("no strike in two hundred is both a storm's and two seconds off");
        let hit = strike(n);

        // just after the flash: seen, and not yet heard
        assert_eq!(struck(hit.at + 0.01), Some(n));
        assert_ne!(heard(hit.at + 0.01), Some(n));

        // and after the air has had its time, heard
        assert_eq!(heard(hit.heard() + 0.01), Some(n));
    }

    /// Spec 0010: every koi stays in the water, all the way round.
    ///
    /// Nose and the tip of the tail, not the middle. A fish placed by its
    /// middle inside a pond still has its nose through the kerb for a quarter
    /// of every lap, and the nose is the end you watch.
    #[test]
    fn every_koi_stays_in_the_water() {
        let room = room();
        let (water, size, deep) = pond(room.reaches);
        let half = size * 0.5;
        // the surface, and the top of the slab the basin's floor is
        let (top, bottom) = (water.y, water.y - deep);

        let mut step = 0.0f32;
        while step < 600.0 {
            for (n, fish) in koi(room.reaches, step).iter().enumerate() {
                let along = vec3(fish.heading.sin(), 0.0, fish.heading.cos());
                // nose at half a length; the tail's fan trails past that
                let reach = fish.long * (0.5 + FIN_LONG);
                let thick = fish.long * KOI_FAT * 0.5;

                for end in [fish.at + along * fish.long * 0.5, fish.at - along * reach] {
                    assert!(
                        (end.x - water.x).abs() < half.x && (end.z - water.z).abs() < half.y,
                        "koi {} is through the kerb at {:.1}s: {:?}",
                        n,
                        step,
                        end,
                    );
                }

                assert!(
                    fish.at.y + thick < top,
                    "koi {} breaks the surface at {:.1}s: {} against {}",
                    n,
                    step,
                    fish.at.y + thick,
                    top,
                );
                assert!(
                    fish.at.y - thick > bottom,
                    "koi {} is through the floor of the pond at {:.1}s: {} against {}",
                    n,
                    step,
                    fish.at.y - thick,
                    bottom,
                );
            }

            step += 0.05;
        }
    }

    /// Spec 0010: no two of them ever swim through each other.
    ///
    /// Nothing watches for that at run time and nothing is going to: a fish
    /// that avoids another fish is a spec of its own. The circles are laid out
    /// so it cannot happen, and this is what says they still are.
    #[test]
    fn no_two_koi_swim_through_each_other() {
        let room = room();
        let mut closest = f32::MAX;

        let mut step = 0.0f32;
        while step < 600.0 {
            let fish = koi(room.reaches, step);

            for a in 0..fish.len() {
                for b in (a + 1)..fish.len() {
                    let apart = fish[a].at.distance(fish[b].at);
                    let want = (fish[a].long + fish[b].long) * KOI_FAT * 0.5;

                    closest = closest.min(apart - want);
                    assert!(
                        apart > want,
                        "koi {} and {} are in the same water at {:.1}s: {:.3} apart, {:.3} wanted",
                        a,
                        b,
                        step,
                        apart,
                        want,
                    );
                }
            }

            step += 0.05;
        }

        // and the depths are what do it, so the clearance should be most of a
        // body rather than a hair that happens to have worked out
        assert!(
            closest > 0.05,
            "the koi clear each other by only {:.3}",
            closest,
        );
    }

    /// A koi points the way it is going.
    ///
    /// Taken from the circle rather than from where it was last frame, so this
    /// is the test that the quarter turn is the right quarter. Pointed the
    /// other way they swim the whole pond backwards, which looks like nothing
    /// in particular until you notice the tails are leading.
    #[test]
    fn a_koi_points_the_way_it_swims() {
        let room = room();

        for (n, (now, soon)) in koi(room.reaches, 0.0)
            .iter()
            .zip(koi(room.reaches, 0.25).iter())
            .enumerate()
        {
            let moved = (soon.at - now.at) * vec3(1.0, 0.0, 1.0);
            let along = vec3(now.heading.sin(), 0.0, now.heading.cos());

            assert!(moved.length() > 1e-4, "koi {} is not going anywhere", n);
            assert!(
                moved.normalize().dot(along) > 0.99,
                "koi {} swims {:?} and points {:?}",
                n,
                moved.normalize(),
                along,
            );
        }
    }

    /// The body is a fish shape: fattest forward of the middle, and it comes
    /// to something at both ends rather than being cut off.
    #[test]
    fn the_koi_is_fattest_at_its_shoulders() {
        let fattest = (0..=100)
            .map(|n| n as f32 / 100.0)
            .fold((0.0f32, 0.0f32), |best, v| {
                if koi_waist(v) > best.1 {
                    (v, koi_waist(v))
                } else {
                    best
                }
            });

        assert!(
            (fattest.0 - KOI_SHOULDER).abs() < 0.03,
            "the widest part is at {:.2}, not at the shoulders",
            fattest.0,
        );
        assert!(koi_waist(0.0) < KOI_FAT * 0.2, "the tail stalk is not thin");
        assert!(
            koi_waist(1.0) > 0.0 && koi_waist(1.0) < KOI_FAT * 0.6,
            "the snout is either a point or a cliff: {:.3}",
            koi_waist(1.0),
        );
    }

    /// Spec 0010: the shallow koi is what moves the water and the deep one is
    /// not.
    ///
    /// A pond stirred the same by all three is a pond with a mechanism in it.
    /// The thing you are meant to read off the surface is that something is
    /// down there and how far down.
    #[test]
    fn only_the_koi_near_the_surface_stir_it() {
        let stirs: Vec<f32> = ROUNDS.iter().map(|round| stirred(round.under)).collect();

        assert!(
            stirs[0] > 0.5,
            "the shallow one barely stirs: {:.2}",
            stirs[0]
        );
        assert!(
            stirs[2] < 0.1,
            "the deep one stirs the surface anyway: {:.2}",
            stirs[2]
        );
        assert!(
            stirs[0] > stirs[1] && stirs[1] > stirs[2],
            "deeper should mean less: {:?}",
            stirs
        );
        assert_eq!(stirred(SHOWS * 2.0), 0.0, "below the floor it still pushes");
    }

    /// Spec 0010: a stone is a stone and not a ball.
    ///
    /// The fault this building has hit with every turned thing is a mesh with
    /// no surface on it: too few steps and it draws two points and no skin,
    /// which is how the candles, the clock dial and the fire's coals all came
    /// out invisible at once.
    #[test]
    fn a_stone_is_cut_and_out_of_round() {
        for seed in CUTS.iter().copied() {
            let mesh = rock_mesh(seed);

            assert!(
                mesh.triangle_count() > 50,
                "a stone of {} triangles has no shape to see",
                mesh.triangle_count()
            );

            // measured round its waist rather than off its bounding box. A
            // box says how wide the widest part is and nothing about whether
            // the thing inside it is round, and a lump wandering in and out by
            // the same amount all the way round fills the same box a ball does.
            let waist: Vec<Vec3> = mesh
                .vertices
                .iter()
                .map(|vertex| Vec3::from(vertex.position))
                .filter(|at| at.y.abs() < 0.12)
                .collect();

            assert!(
                waist.len() > 12,
                "stone {:x} has no middle to measure: {} vertices",
                seed,
                waist.len()
            );

            let middle = waist.iter().copied().sum::<Vec3>() / waist.len() as f32;
            let (mut near, mut far) = (f32::MAX, 0.0f32);
            for at in waist.iter() {
                let out = vec2(at.x - middle.x, at.z - middle.z).length();

                near = near.min(out);
                far = far.max(out);
            }

            assert!(
                far > near * 1.3,
                "stone {:x} is as round as a ball: {:.3} to {:.3} across its waist",
                seed,
                near,
                far
            );
        }
    }

    /// The two seams close: round the back, and at both poles.
    ///
    /// A wander that does not come back to itself leaves a crack up the side
    /// of the stone and a tear at the top, and neither shows in a test that
    /// only counts triangles.
    #[test]
    fn a_stone_has_no_crack_up_the_back_of_it() {
        for seed in CUTS.iter().copied() {
            for step in 0..=8 {
                let v = step as f32 / 8.0;

                assert!(
                    (wander(seed, 0.0, v) - wander(seed, 1.0, v)).abs() < 1e-5,
                    "stone {:x} does not meet itself at v {}",
                    seed,
                    v
                );
            }

            for step in 0..=8 {
                let u = step as f32 / 8.0;

                for v in [0.0, 1.0] {
                    assert!(
                        wander(seed, u, v).abs() < 1e-5,
                        "stone {:x} is torn at the pole at u {}",
                        seed,
                        u
                    );
                }
            }
        }
    }

    /// Spec 0010: no group is three of a size evenly spaced.
    ///
    /// Which is the only thing anybody writing about these gardens agrees on,
    /// and the one a list of coordinates gets wrong by default.
    #[test]
    fn a_group_is_not_a_bus_queue() {
        for group in GROUPS.iter() {
            let set: Vec<_> = SET.iter().take(group.stones).collect();

            for (n, (_, size, _)) in set.iter().enumerate() {
                for (_, other, _) in set[n + 1..].iter() {
                    let (tall, short) = (size.y.max(other.y), size.y.min(other.y));

                    assert!(
                        tall > short * 1.3,
                        "two stones of a group are the same height: {} and {}",
                        size.y,
                        other.y
                    );
                }
            }

            if set.len() < 3 {
                continue;
            }

            // and not in a line, which three stones put round a middle fall
            // into the moment two of them are opposite each other
            let (a, b, c) = (set[0].0, set[1].0, set[2].0);
            let bend = (b - a).perp_dot(c - a).abs();

            assert!(
                bend > 0.2,
                "the three stones of a group are in a row: {:.3}",
                bend
            );
        }
    }

    /// Spec 0010: the raking goes round the stones and straight everywhere
    /// else.
    ///
    /// Straight everywhere, it is corduroy with rocks standing on it. The
    /// rings are what say the stones are islands.
    #[test]
    fn the_raking_runs_round_the_stones() {
        let reaches = room().reaches;
        let about = group_middles(reaches);
        let first = about[0];

        // two points the same way out from a group are on the same furrow,
        // whichever side of it they are
        let near = RINGS * 0.5;
        for turn in 0..8 {
            let angle = turn as f32 / 8.0 * std::f32::consts::TAU;
            let on = first + vec2(angle.cos(), angle.sin()) * near;

            assert!(
                (furrow_at(on, &about) - near / RAKE).abs() < 1e-4,
                "the raking does not ring the stones at {:?}",
                on
            );
        }

        // and well away from every group it runs in lines of a steady z
        let far = vec2(first.x, first.y) + vec2(0.0, RINGS * 3.0);
        assert!(
            (furrow_at(far, &about) - furrow_at(far + vec2(2.0, 0.0), &about)).abs() < 1e-4,
            "the raking is not straight away from the stones",
        );
    }

    /// Spec 0010: the path goes from the way in to the water.
    ///
    /// Both ends, because a path that starts in the open is a row of stones and
    /// one that stops short of the water goes nowhere.
    #[test]
    fn the_path_runs_from_the_door_to_the_water() {
        // at several sizes of room, because both ends of this moved with the
        // cabinet count the first time and only one of them was derived
        for count in [6usize, 9, 12, 14, 17] {
            let reaches = crate::room::Room::of(
                (0..count)
                    .map(|n| {
                        crate::cabinet::Cabinet::found(
                            &format!("game{}", n),
                            std::path::Path::new("/nowhere"),
                        )
                    })
                    .collect(),
            )
            .reaches;

            the_path_at(reaches);
        }
    }

    fn the_path_at(reaches: f32) {
        let laid = steps(reaches);
        let (water, size, _) = pond(reaches);
        let (from_z, to_z) = way(reaches);

        assert!(laid.len() > 4, "a path of {} stones", laid.len());

        let first = laid.first().unwrap().at;
        let last = laid.last().unwrap().at;

        // the first one is inside the opening, across its width and a stride
        // or two in from the wall
        assert!(
            first.z > from_z - 0.6 && first.z < to_z + 0.6,
            "the path starts off to one side of the way in: {:?}",
            first
        );
        assert!(
            (first.x - wall_at()).abs() < 2.4,
            "the path starts {:.2} from the wall, which is out in the open",
            (first.x - wall_at()).abs()
        );

        // and the last is at the kerb, not short of it and not in the water
        let off = vec2(last.x - water.x, last.z - water.z).abs();
        let stone = size * 0.5 + Vec2::splat(KERB);

        assert!(
            off.x > stone.x || off.y > stone.y,
            "the path's last stone is in the pond at {:?}",
            last
        );
        assert!(
            (off.x - stone.x).min(off.y - stone.y) < STRIDE * 2.0,
            "the path stops {:.2} short of the water",
            (off.x - stone.x).min(off.y - stone.y)
        );
    }

    /// Spec 0010: every step is a stride, and the path is not a straight line.
    ///
    /// Walked rather than divided, so the gaps have to come out even round the
    /// bend as well as on the straights. Dividing the curve into equal pieces
    /// of its own parameter is the easy way and it bunches the stones up where
    /// it turns.
    #[test]
    fn every_step_on_the_path_is_a_stride() {
        let laid = steps(room().reaches);

        for pair in laid.windows(2) {
            let apart = vec2(pair[1].at.x - pair[0].at.x, pair[1].at.z - pair[0].at.z).length();

            assert!(
                (apart - STRIDE).abs() < THROWN * 2.2 + 0.03,
                "two stones are {:.3} apart and a stride is {:.3}",
                apart,
                STRIDE
            );
        }

        // and the bow is real: the middle of the path is off the line between
        // its ends
        let reaches = room().reaches;
        let middle = path_at(reaches, 0.5);
        let line = (path_from(reaches) + path_to(reaches)) * 0.5;

        assert!(
            middle.distance(line) > PATH_BOW * 0.8,
            "the path is {:.2} off straight, which is straight",
            middle.distance(line)
        );
    }

    /// Spec 0010: nothing of the path lands on anything else.
    ///
    /// The stones are not in `solid`, since a thing you step on is not a thing
    /// you walk round, which means nothing at run time will stop one being laid
    /// through a boulder or over the kerb.
    #[test]
    fn no_stepping_stone_lands_on_anything() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();

        for step in steps(reaches) {
            let here = vec2(step.at.x, step.at.z);

            for stone in rocks(reaches) {
                let apart = here.distance(vec2(stone.at.x, stone.at.z));
                let want = (step.wide + stone.size.x.max(stone.size.z)) * 0.5;

                assert!(
                    apart > want,
                    "a stepping stone is laid against a set stone: {:.2} apart, {:.2} wanted",
                    apart,
                    want
                );
            }

            for (where_, tall) in lanterns(reaches) {
                let apart = here.distance(vec2(where_.x, where_.z));

                assert!(
                    apart > step.wide * 0.5 + 0.25 + tall * 0.0,
                    "a stepping stone is under a lantern at {:?}",
                    where_
                );
            }

            for tree in trees(reaches) {
                let apart = here.distance(vec2(tree.at.x, tree.at.z));

                assert!(
                    apart > step.wide * 0.5 + 0.17,
                    "a stepping stone is under a tree at {:?}",
                    tree.at
                );
            }

            // and on the gravel, not through a wall
            assert!(
                (here.x - middle.x).abs() + step.wide * 0.5 < half.x
                    && (here.y - middle.z).abs() + step.wide * 0.5 < half.y,
                "a stepping stone is through a wall at {:?}",
                here
            );
        }
    }

    /// Spec 0010: you cannot walk into the pond.
    ///
    /// Walked and not measured. The lip used to be one run of coping, and the
    /// moment it became stones with gaps between them the question of whether
    /// you can get through a gap stopped being answerable by looking at the
    /// numbers: a body is round, a gap is a slot between two boxes set at
    /// angles to each other, and sliding is what `move_and_slide` is for.
    #[test]
    fn you_cannot_walk_into_the_pond() {
        let reaches = room().reaches;
        let (water, size, _) = pond(reaches);
        let half = size * 0.5;

        for turn in 0..16 {
            let angle = turn as f32 / 16.0 * std::f32::consts::TAU;
            let out = vec2(angle.cos(), angle.sin());
            // from outside the walk round the pond, aimed at the middle of the
            // water, with long enough to get there twice over
            // out to where the ray leaves the stone, not a fixed amount on
            // each axis. A fixed amount is a fixed amount along x and along z
            // and so a smaller one on the diagonal: at a corner the body
            // started a finger's width outside the bank with its own radius
            // already inside it, and what the walk then measured was how this
            // engine pushes a body out of a box it is spawned in.
            let want = half + Vec2::splat(KERB + crate::RADIUS + 1.2);
            let reach = [
                if out.x.abs() > 1e-3 {
                    want.x / out.x.abs()
                } else {
                    f32::MAX
                },
                if out.y.abs() > 1e-3 {
                    want.y / out.y.abs()
                } else {
                    f32::MAX
                },
            ];
            let gone = reach[0].min(reach[1]);

            // started on the gravel, and not dropped in from above the way
            // the other walks in here are. The drop is there because a point
            // on the floor can be inside the furniture, and it is wrong for
            // this one: `walk` climbs anything within `STEP` of where your
            // feet are, so a body hovering at a third of a unit can step onto
            // a lip it could not reach from the ground. Dropped from above it
            // sailed over the bank and landed on the stones every time, which
            // measures falling and not walking, and nothing in this building
            // puts you in the air.
            let from = vec3(water.x + out.x * gone, 0.0, water.z + out.y * gone);
            let got = walked(from, vec3(water.x, 0.0, water.z), 4.0);
            let off = vec2(got.x - water.x, got.z - water.z).abs();

            assert!(
                off.x > half.x - crate::RADIUS || off.y > half.y - crate::RADIUS,
                "walked into the water from {:.2} radians: ended at {:?}",
                angle,
                got
            );
        }
    }

    /// Spec 0010: the lip is set stones and not a run of coping.
    ///
    /// Which is a thing about sizes rather than about shape. Cut irregular and
    /// all of a height, a kerb is a kerb with a wavy top; what reads as set
    /// stones is that no two are the same and some of them lean out over the
    /// water.
    #[test]
    fn the_lip_is_set_stones_and_not_a_kerb() {
        let reaches = room().reaches;
        let (water, size, _) = pond(reaches);
        let half = size * 0.5;
        let laid = edging(reaches);

        assert!(laid.len() > 18, "a lip of {} stones", laid.len());

        let (mut lowest, mut tallest) = (f32::MAX, 0.0f32);
        let (mut shortest, mut longest) = (f32::MAX, 0.0f32);
        let mut over = 0;

        for edge in laid.iter() {
            lowest = lowest.min(edge.size.y);
            tallest = tallest.max(edge.size.y);
            shortest = shortest.min(edge.size.x);
            longest = longest.max(edge.size.x);

            // how far in it reaches, across the band it is set in
            let off = vec2(edge.at.x - water.x, edge.at.z - water.z).abs();
            let inner = if off.x > off.y {
                off.x - edge.size.z * 0.5 - half.x
            } else {
                off.y - edge.size.z * 0.5 - half.y
            };

            if inner < 0.0 {
                over += 1;
            }
        }

        assert!(
            tallest > lowest * 1.5,
            "every stone is the same height: {:.2} to {:.2}",
            lowest,
            tallest
        );
        assert!(
            longest > shortest * 1.4,
            "every stone is the same length: {:.2} to {:.2}",
            shortest,
            longest
        );
        assert!(
            over > laid.len() / 3,
            "only {} of {} stones lean out over the water",
            over,
            laid.len()
        );
    }

    /// Spec 0010: the garden stands on the roof of the baths, and neither is
    /// inside the other.
    ///
    /// The garden was laid over the baths without either knowing, and it went
    /// wrong in both directions at once. The baths' roof stood a third of a
    /// unit above the garden's gravel, which is a ledge you cannot see, can
    /// walk up, and can then step off into the koi pond. The garden's ground
    /// was two units thick and hung that far down into the far corner of the
    /// baths, where it is a block of nothing at chest height.
    ///
    /// Strictly below and not level with. Two floors whose tops are in one
    /// plane put the lower one's end face in the middle of the upper one's
    /// floor, a body resting on a surface counts as touching it, and the sweep
    /// against that face lets you most of the way through and then jams.
    #[test]
    fn the_garden_sits_on_the_roof_of_the_baths() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let ground = solid(reaches)
            .into_iter()
            .find(|box_| box_.max.y > -1e-4 && box_.max.y < 1e-4 && box_.max.x - box_.min.x > 8.0)
            .expect("the garden has a ground");

        let mut highest = f32::MIN;
        for below in crate::spa::solid(reaches)
            .into_iter()
            .chain(crate::cellar::solid(reaches))
        {
            let apart = (below.min.x > middle.x + half.x)
                || (below.max.x < middle.x - half.x)
                || (below.min.z > middle.z + half.y)
                || (below.max.z < middle.z - half.y);

            if apart {
                continue;
            }

            assert!(
                below.max.y < ground.max.y - 1e-3,
                "something under the garden reaches {:.3}, and the gravel is at {:.3}: \
                 x {:.2}..{:.2} z {:.2}..{:.2}",
                below.max.y,
                ground.max.y,
                below.min.x,
                below.max.x,
                below.min.z,
                below.max.z,
            );

            highest = highest.max(below.max.y);
        }

        assert!(
            highest > f32::MIN,
            "nothing of the building is under the garden at all, which cannot be right",
        );
        assert!(
            ground.min.y >= highest - 1e-3,
            "the garden's ground hangs {:.2} into the room below it",
            highest - ground.min.y,
        );
    }

    /// Spec 0010: every tree leans towards the water, and leans rather than
    /// slopes.
    ///
    /// Which way is not written down anywhere. Written down it is three more
    /// numbers to get wrong, and the one thing these trees are pruned to do is
    /// reach out over the pond.
    #[test]
    fn every_tree_leans_over_the_water() {
        let reaches = room().reaches;
        let (water, _, _) = pond(reaches);

        for tree in trees(reaches) {
            let top = trunk_at(&tree, 1.0);
            let was = vec2(water.x - tree.at.x, water.z - tree.at.z).length();
            let now = vec2(water.x - top.x, water.z - top.z).length();

            assert!(
                now < was - tree.tall * LEANS * 0.5,
                "a tree's top is {:.2} from the water and its foot is {:.2}",
                now,
                was
            );

            // and it bends: the lean is in the top half, so half way up it is
            // nowhere near half way over
            let middle = trunk_at(&tree, 0.5);
            let over = vec2(middle.x - tree.at.x, middle.z - tree.at.z).length();
            let whole = vec2(top.x - tree.at.x, top.z - tree.at.z).length();

            assert!(
                over < whole * 0.4,
                "half way up it is {:.0}% of the way over, which is a mast and not a tree",
                over / whole * 100.0
            );
        }
    }

    /// Spec 0010: the sprigs go round the trunk and are not all of a size.
    ///
    /// A tree whose foliage is all on one side is a hedge that lost an
    /// argument, and one whose masses are a stack of the same disc is the fir
    /// this was.
    #[test]
    fn a_tree_is_sprigs_and_not_a_stack_of_plates() {
        let reaches = room().reaches;

        for tree in trees(reaches) {
            let laid = sprigs(&tree);

            assert!(laid.len() > 3, "a tree of {} sprigs", laid.len());

            let (mut small, mut big) = (f32::MAX, 0.0f32);
            let (mut low, mut high) = (f32::MAX, 0.0f32);
            let mut round = Vec2::ZERO;

            for sprig in laid.iter() {
                small = small.min(sprig.wide);
                big = big.max(sprig.wide);
                low = low.min(sprig.at.y);
                high = high.max(sprig.at.y);
                round += vec2(sprig.at.x - tree.at.x, sprig.at.z - tree.at.z);
            }

            assert!(
                big > small * 1.6,
                "every sprig is the same size: {:.2} to {:.2}",
                small,
                big
            );
            assert!(
                high - low > tree.tall * 0.4,
                "the sprigs are all at one height, over {:.2} of a tree {:.2} tall",
                high - low,
                tree.tall
            );
            // they go round, so what is left of the trunk's own lean when
            // you average them is the lean and not a side.
            //
            // **Averaged and not added.** It was a sum against a fixed
            // tolerance, which says the same thing only while the number
            // of sprigs never changes. A pad became a clump of four on
            // 2026-11-04 and the sum went up fourfold against a bar that
            // did not move, so a tree no more lopsided than before failed.
            // The count moved twice more the same day.
            let round = round / laid.len().max(1) as f32;
            let leaning = round.dot(tree.leans);
            assert!(
                (round - tree.leans * leaning).length() < tree.wide * 0.2,
                "the sprigs are all on one side of the trunk: {:?}",
                round
            );
        }
    }

    /// Spec 0010: no tree's foliage crosses a wall of the garden.
    ///
    /// **Jake, 2026-11-04, looking at the north wall: the trees poke through
    /// them.** Two of the three did, and by a long way. One stood 1.2 metres
    /// off the west wall carrying a crown that reached 3.1 metres from its
    /// trunk, and another was 1.1 off the north wall reaching 2.6. The third
    /// cleared by twenty centimetres, which is how it had gone unnoticed:
    /// nothing anywhere compared where a tree stands with how far it spreads.
    ///
    /// **Measured on the sprigs and not on `tree.wide`.** That number is what
    /// the crown is laid out from, not how far it reaches: a mass sits `out`
    /// from the trunk and is itself `wide` across, and the sprigs of it go
    /// further again. Taken as `tree.wide * 0.5`, every one of these trees
    /// passes and two of them are still growing through masonry.
    ///
    /// Horizontal only. A crown over the top of a wall is a tree you can see
    /// from the field, which is what a tree in a walled garden looks like.
    #[test]
    fn no_tree_grows_through_a_wall() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();

        for tree in trees(reaches) {
            for sprig in sprigs(&tree) {
                let out = sprig.wide * 0.5;

                for (what, got, from, room_) in [
                    ("east", sprig.at.x + out, middle.x, half.x),
                    ("west", sprig.at.x - out, middle.x, half.x),
                    ("north", sprig.at.z + out, middle.z, half.y),
                    ("south", sprig.at.z - out, middle.z, half.y),
                ] {
                    assert!(
                        (got - from).abs() <= room_,
                        "a tree at {:.1} {:.1} reaches {:.2} past the {} wall",
                        tree.at.x - middle.x,
                        tree.at.z - middle.z,
                        (got - from).abs() - room_,
                        what
                    );
                }
            }
        }
    }

    /// Spec 0010: every sprig hangs off a limb that starts on the trunk.
    ///
    /// A sprig with no limb under it is a cloud, and a limb that starts in
    /// thin air is worse than none. Both ends are taken from `trunk_at`, so
    /// this is the test that they are taken from the same `trunk_at`: the
    /// first build of this had the lean inside the trunk's mesh and the
    /// foliage placed on the straight line the trunk used to be on.
    #[test]
    fn every_sprig_hangs_off_the_trunk() {
        let reaches = room().reaches;

        for tree in trees(reaches) {
            let masses = masses(&tree);
            let out = limbs(&tree);

            assert_eq!(masses.len(), out.len(), "a limb short");

            for ((middle, _), (from, to)) in masses.iter().zip(out.iter()) {
                assert!(
                    to.distance(*middle) < 1e-4,
                    "a limb ends {:.3} from its mass",
                    to.distance(*middle)
                );

                // the foot of the limb is on the trunk's line at that height,
                // within the thickness of the trunk there
                let on = (from.y / tree.tall).clamp(0.0, 1.0);
                let line = trunk_at(&tree, on);

                assert!(
                    vec2(from.x - line.x, from.z - line.z).length() < trunk_wide(&tree, on),
                    "a limb starts off the trunk at {:?}",
                    from
                );
                assert!(
                    from.y < middle.y - 1e-3,
                    "a limb goes down to its mass rather than up to it",
                );
            }

            // and every sprig is in one of those clumps, so that the limb
            // which ends in the middle of a mass ends inside its foliage
            // rather than in the gap between two of them
            for sprig in sprigs(&tree) {
                let near = masses
                    .iter()
                    .map(|(middle, across)| sprig.at.distance(*middle) - across * 0.5)
                    .fold(f32::MAX, f32::min);

                assert!(
                    near < 0.0,
                    "a sprig hangs {:.2} outside every mass of its tree",
                    near
                );
            }
        }
    }

    /// Spec 0010: the parapet sits on the wall it tops.
    ///
    /// The nook's end wall is the garden's south side for the width of the
    /// nook, and the garden carries a parapet over it. Sprung from the
    /// garden's own south plane rather than from that wall, the two are a
    /// sixth of a metre apart: it overhung into the garden along two sides
    /// and stopped short on the other two, which from underneath is a ledge
    /// running the width of the nook.
    ///
    /// Found by outlining the colliders and looking at the corner, which is
    /// what spec 0013 is for.
    #[test]
    fn the_parapet_sits_on_the_wall_it_tops() {
        let reaches = room().reaches;
        let (wall, size) = crate::room::nook_end(reaches);
        let (low, high) = parapet();

        let over = solid(reaches)
            .into_iter()
            .find(|box_| {
                (box_.min.y - low).abs() < 1e-3
                    && (box_.max.y - high).abs() < 1e-3
                    && box_.min.x < wall.x
                    && box_.max.x > wall.x
            })
            .expect("a parapet over the nook's end wall");

        assert!(
            (over.min.z - (wall.z - size.z * 0.5)).abs() < 1e-3
                && (over.max.z - (wall.z + size.z * 0.5)).abs() < 1e-3,
            "the parapet stands at z {:.3}..{:.3} over a wall at {:.3}..{:.3}",
            over.min.z,
            over.max.z,
            wall.z - size.z * 0.5,
            wall.z + size.z * 0.5
        );

        assert!(
            (over.min.y - (wall.y + size.y * 0.5)).abs() < 1e-3,
            "the parapet starts at {:.3} and the wall tops out at {:.3}",
            over.min.y,
            wall.y + size.y * 0.5
        );
    }

    /// Spec 0010: the south side is closed at parapet height, all the way.
    ///
    /// The garden's own south wall runs to full height, and east of it the
    /// nook's end wall stops at the nook's ceiling with a parapet over it.
    /// Where those two meet is the place to get wrong, and the sweep in
    /// `the_garden_is_closed_all_the_way_up` steps 13 centimetres and allows
    /// 6, so a gap narrower than that goes through it. This one steps a
    /// centimetre and allows nothing.
    #[test]
    fn the_south_side_is_closed_at_parapet_height() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let solid = solid(reaches);
        let (low, high) = parapet();

        for up in [low + 0.02, (low + high) * 0.5, high - 0.02] {
            for step in 0..=1600 {
                let at_ = vec3(
                    middle.x - half.x + step as f32 * half.x * 2.0 / 1600.0,
                    up,
                    middle.z - half.y,
                );

                // somewhere within a wall's thickness of the boundary there
                // is a wall. Asked of the boundary plane itself it is a
                // knife edge, because a wall whose face is exactly the
                // boundary answers yes or no by rounding.
                let shut = solid.iter().any(|box_| {
                    box_.min.x <= at_.x
                        && box_.max.x >= at_.x
                        && box_.min.y <= at_.y
                        && box_.max.y >= at_.y
                        && box_.min.z <= at_.z + THICK
                        && box_.max.z >= at_.z - THICK
                });

                assert!(shut, "the south side is open at {:?}", at_);
            }
        }
    }

    /// Spec 0010: the head of the way in is drawn through the wall, not skinned.
    ///
    /// Every other face of this garden is a skin a hair proud of a wall that
    /// is already there. Over the way in there is no wall above the hall's
    /// head to be a skin on, so a skin left the wall's own thickness open
    /// behind it: a hand's breadth of channel, and from the garden, at the
    /// angle you look up at a doorway from, a line of sky through the slot.
    ///
    /// It was four pixels. The metre of open wall under it was found the same
    /// way, by somebody standing in the garden and looking at the door.
    #[test]
    fn the_head_of_the_way_in_is_drawn_through_the_wall() {
        let reaches = room().reaches;
        let (from, to) = way(reaches);
        let (low, high) = parapet();
        let faces = facing(reaches);

        for step in 0..=20 {
            let at_ = vec3(
                wall_at() - THICK * 0.5 + THICK * step as f32 / 20.0,
                (low + high) * 0.5,
                (from + to) * 0.5,
            );

            let drawn = faces.iter().any(|face| {
                (face.at.x - at_.x).abs() <= face.size.x * 0.5 + 1e-4
                    && (face.at.y - at_.y).abs() <= face.size.y * 0.5 + 1e-4
                    && (face.at.z - at_.z).abs() <= face.size.z * 0.5 + 1e-4
            });

            assert!(
                drawn,
                "nothing is drawn over the way in at {:?}, so the channel \
                 behind its face is open to the sky",
                at_
            );
        }
    }

    /// Spec 0010: every wall of the garden's own is capped, end to end, and
    /// the cap oversails both faces of the wall it caps.
    ///
    /// Its own, which since spec 0015 is three of the four: the east side is
    /// the flank of the solar system room and belongs to that room.
    ///
    /// A cap short of the end leaves a notch of sky at the corner, and a cap
    /// that oversails one face and not the other is a cap put on the lining
    /// rather than on the wall. Both were true of the first one.
    #[test]
    fn every_wall_is_capped_end_to_end_and_oversails_it() {
        let reaches = room().reaches;
        let cope: Vec<(Vec3, Vec3)> = coping(reaches);

        assert!(!cope.is_empty(), "nothing caps the garden's walls");

        for face in facing(reaches) {
            if face.solid || !face.caps {
                continue;
            }

            let along = face.looks.x.abs() > 0.5;
            let (surface, size, looks) = face.plane();
            let run = size.x;

            let caps = cope.iter().any(|(at_, box_)| {
                let wide = if along { box_.x } else { box_.z };
                let long = if along { box_.z } else { box_.x };
                // how far its near edge stands out over the face you look up
                // at, which is the shadow line and the whole reason for a cope
                let proud = if along {
                    (at_.x - surface.x) * looks.x
                } else {
                    (at_.z - surface.z) * looks.z
                } + wide * 0.5;

                (at_.y - HIGH - COPE_DEEP * 0.5).abs() < 1e-3
                    && long >= run - 1e-3
                    // it oversails the face by something you can see, rather
                    // than by COPE_OUT, which is the number it was built from:
                    // the first version of this compared that constant with
                    // itself and passed with the oversail set to nothing
                    && proud > 0.1
                    // and it reaches over the whole head of the thickest wall
                    // the garden has, so nothing of one is left open to the
                    // weather on the far side
                    && wide >= WALL_THICK + proud - 1e-3
            });

            assert!(
                caps,
                "the wall {:?} runs {:.2} and nothing caps it end to end and \
                 stands proud of it",
                looks, run
            );
        }
    }

    /// Spec 0010: no pole of the screen stands in another room.
    ///
    /// **The test below guards the pole against its wall, and that was not
    /// enough.** A pole can sit correctly off a wall's face and still be past
    /// the end of it, which is what the north run did: it finished at -2.374
    /// where the garden's walls stop at -2.55, and the last five poles stood
    /// in the room beyond the corner. Jake walked into the solar room on
    /// 2026-11-20 and found bamboo in it, with nothing failing.
    ///
    /// Asked of `noise::room_at`, which is the building's own account of
    /// which room a point is in and the one the `--where` readout prints.
    /// The nook's share of the screen is left alone: those poles run along a
    /// wall the two rooms share, and standing on it is what they are for.
    #[test]
    fn no_pole_of_the_screen_stands_in_the_room_beyond() {
        let reaches = room().reaches;
        let strays: Vec<Vec3> = screen(reaches)
            .into_iter()
            .filter(|at_| {
                matches!(
                    crate::noise::room_at(reaches, *at_),
                    crate::noise::Room::Behind
                )
            })
            .collect();

        assert!(
            strays.is_empty(),
            "{} poles of the bamboo screen stand in the room beyond the garden, \
             the first at {:?}",
            strays.len(),
            strays.first()
        );

        // **And the rails with them.** Clipping the poles alone left the rails
        // running their old length: two bars in the room beyond with no bamboo
        // under them. Each end of each rail is asked, since a rail is long and
        // its middle says nothing about where it stops.
        for (at_, size) in rails(reaches) {
            for end in [-0.5f32, 0.5] {
                let tip = at_ + vec3(size.x * end, 0.0, size.z * end);

                assert!(
                    !matches!(
                        crate::noise::room_at(reaches, tip),
                        crate::noise::Room::Behind
                    ),
                    "a rail of the screen reaches into the room beyond, to {:?}",
                    tip
                );
            }
        }
    }

    /// Spec 0010: no pole of the screen stands past the wall it is fixed to.
    ///
    /// A screen wider than its wall is a row of bamboo growing through the
    /// corner of the garden.
    #[test]
    fn the_screen_stays_on_its_wall() {
        let reaches = room().reaches;
        let poles = screen(reaches);

        assert!(
            poles.len() > 20,
            "the screen came back as {} poles",
            poles.len()
        );

        // **Each pole against the wall it belongs to.** It was one wall
        // and one face; it is every wall but the way out since
        // 2026-11-04, so a pole is checked against whichever face it
        // stands off and every pole has to find one.
        for at_ in poles {
            let mut found = false;

            for face in screens(reaches) {
                let (surface, size, looks) = face.plane();
                let half = size.x * 0.5;
                // which way the wall runs and which way it faces, off the
                // face itself. Written for the west wall it measured along
                // z and off along x, which is right for one wall out of
                // four and silently wrong for the rest: spec 0040 moved
                // the screen to the north wall and this said a pole stood
                // nothing off the plaster.
                let faces_x = looks.x.abs() > 0.5;
                let along = if faces_x {
                    at_.z - surface.z
                } else {
                    at_.x - surface.x
                };
                let off = if faces_x {
                    (at_.x - surface.x) * looks.x
                } else {
                    (at_.z - surface.z) * looks.z
                };

                if along.abs() <= half - POLE * 0.5 + 1e-3 && (off - SCREEN_OFF).abs() < 1e-3 {
                    found = true;
                    break;
                }
            }

            assert!(
                found,
                "a pole at {:.2} {:.2} stands off no screened wall",
                at_.x, at_.z
            );
        }
    }

    /// Spec 0010: no pole of the screen stands outside the garden.
    ///
    /// **Because `the_screen_stays_on_its_wall` cannot say so.** That one
    /// asks each pole to find a face in `screens` it stands off, which is
    /// true of a pole hung on the wrong side of a wall as well as of one
    /// hung on the right side. Every wall here has a lining on each face,
    /// and both of them passed the filter: the north wall's outer one
    /// carried 255 poles and the south wall's another hundred, standing
    /// in the field and south of the garden with the plaster behind them.
    ///
    /// This asks the garden instead, which cannot be satisfied by a
    /// screen that has gone outside it.
    #[test]
    fn no_pole_of_the_screen_stands_outside_the_garden() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let poles = screen(reaches);

        assert!(
            poles.len() > 20,
            "the screen came back as {} poles",
            poles.len()
        );

        for at_ in poles {
            assert!(
                (at_.x - middle.x).abs() <= half.x + 1e-3
                    && (at_.z - middle.z).abs() <= half.y + 1e-3,
                "a pole of the screen stands at {:?}, where the garden runs \
                 x {:.2} to {:.2} and z {:.2} to {:.2}",
                at_,
                middle.x - half.x,
                middle.x + half.x,
                middle.z - half.y,
                middle.z + half.y
            );
        }
    }

    /// Spec 0040 still: the way out to the field is not screened.
    #[test]
    fn the_way_out_is_left_clear() {
        let reaches = room().reaches;

        for face in screens(reaches) {
            assert!(
                face.looks.x < 0.5,
                "a screen went on the wall the field is through"
            );
        }

        assert!(
            screens(reaches).len() > 1,
            "and the rest of them are screened"
        );
    }

    /// Spec 0010: the weather goes round and the sky does not move.
    ///
    /// The dome used to turn, which is how the clouds moved, and that was
    /// fine for as long as its rim was a circle. A circle does not care how
    /// far round it is turned. The square rim does: turned forty five
    /// degrees it swings its corners eleven metres past the garden, and one
    /// of them hung in the middle of the solar system next door as a pale
    /// blue panel.
    ///
    /// `the_sky_stays_over_the_garden` passed the whole time, because it
    /// measured the mesh and the turn was in the transform. So the turn is in
    /// the picture now, and this is the test that says so.
    #[test]
    fn the_weather_turns_without_the_sky_moving() {
        let still = dome_mesh(0.0);

        for by in [0.4f32, std::f32::consts::FRAC_PI_4, 2.0, 5.5]
            .iter()
            .copied()
        {
            let turned = dome_mesh(by);

            for (one, two) in still.vertices.iter().zip(turned.vertices.iter()) {
                assert_eq!(
                    one.position, two.position,
                    "the sky moved when the weather turned by {:.2}",
                    by
                );
            }

            // and the control: the picture on it did move, or the weather has
            // simply stopped. Both ways, per spec 0019: one direction alone is
            // the picture sliding past, and the same cloud comes round again
            // as soon as it has gone by.
            for (axis, which) in [(0usize, "over"), (1, "across")] {
                let moved = still
                    .vertices
                    .iter()
                    .zip(turned.vertices.iter())
                    .any(|(one, two)| (one.uv[axis] - two.uv[axis]).abs() > 1e-6);

                assert!(
                    moved,
                    "nothing on the sky went {} when the weather turned by {:.2}",
                    which, by
                );
            }
        }
    }

    /// Spec 0010: and it clears everything standing round the garden.
    ///
    /// A vault curves down to its rim, so the sky is lowest exactly where the
    /// walls are. At the old height it was 6.25 up where the east wall
    /// stands, and spec 0015 made that wall eight: the wall went through the
    /// sky and the sky cut a grey curve across the wall.
    #[test]
    fn the_sky_clears_every_wall_round_the_garden() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let by = sky_scale(vec3(middle.x, 1.55, middle.z));
        // the vault's height at a distance out along a bearing, as it is
        // actually drawn: sprung from the ground at the eye and scaled.
        // `vault_at` is the old one, which stood on `springs` over the
        // garden's own middle and is what this asked about while the sky
        // was a lid on one room.
        let sky = |round: f32, out: f32| {
            let rim = vault_rim(round) * by;

            DOME_UP * by * (1.0 - (out / rim).clamp(0.0, 1.0).powi(2)).sqrt()
        };

        // from the corners as well as the middle, because the sky moves
        // with you now and the wall it has to clear is the far one
        for (x, z) in [
            (0.0f32, 0.0f32),
            (-1.0, -1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (1.0, 1.0),
        ] {
            let eye = vec3(
                middle.x + x * (half.x - 0.5),
                0.0,
                middle.z + z * (half.y - 0.5),
            );

            for face in facing(reaches) {
                let (surface, size, _) = face.plane();
                let (dx, dz) = (surface.x - eye.x, surface.z - eye.z);
                let out = vec2(dx, dz).length();
                let top = face.at.y + size.y * 0.5;

                assert!(
                    sky(dz.atan2(dx), out) > top + 0.3,
                    "the sky is {:.2} up where a wall {:.2} tall stands, {:.2} out",
                    sky(dz.atan2(dx), out),
                    top,
                    out
                );
            }
        }
    }

    /// Spec 0040: the way in is jambed, so the step between the two east
    /// walls is closed at both ends of it.
    ///
    /// **The garden's east side is two walls end to end, half a thickness
    /// apart in x**, for the reason the second lining gives. Nothing closed
    /// the step between them where the opening ends, so from inside the way
    /// in, looking along the wall at a shallow angle, a sight line slipped
    /// past the end of the plaster into the step and came out the far side:
    /// Jake, 2026-11-21, grass and sky through a wall you cannot walk
    /// through.
    ///
    /// What this holds is that something spans the two planes at each end.
    /// How wide a slot that leaves at a grazing angle is not something a
    /// list of boxes can answer, and the picture is what answered it.
    #[test]
    fn the_way_in_is_jambed() {
        let reaches = room().reaches;
        let (from, to) = way(reaches);
        let proud = 0.01;
        let (near, far) = (wall_at() - THICK - proud, wall_at() - THICK * 0.5 + proud);

        for (name, end) in [("south", from), ("north", to)] {
            assert!(
                facing(reaches).iter().any(|face| {
                    let half = face.size * 0.5;

                    face.at.x - half.x <= near + 1e-4
                        && face.at.x + half.x >= far - 1e-4
                        && face.at.z - half.z <= end
                        && face.at.z + half.z >= end
                }),
                "nothing spans the two east planes at the {} end of the way \
                 in, which is z {:.2}",
                name,
                end
            );
        }
    }

    /// Spec 0040: every face this garden is dressed on is out of doors.
    ///
    /// **The inside of it as well as the outside**, because the garden is
    /// outdoors on both counts: what is wrong is a face of it standing in
    /// another room. The south wall's outer skin ran the whole sixteen
    /// metres, and for the last eight of those the far side of that wall is
    /// the nook. It put garden plaster a hair in front of the nook's end
    /// wall, moss up it and a strip of moss laid over the floorboards, and
    /// what Jake saw from the reading room was moss growing on the wall.
    ///
    /// **Asked of `out_of_doors` rather than of a plan**, which is the same
    /// oracle `lids` uses for the faces the sky can see. A list of which
    /// faces are outward is a list that is wrong the day a room moves, and
    /// this one was wrong the day the nook got wider: the strip in the nook
    /// grew with it.
    ///
    /// Swept along each face at a body's width, because the fault is a run
    /// of wall and not a corner, and taken at the height the moss grows at.
    #[test]
    fn every_face_of_the_garden_is_out_of_doors() {
        let room = crate::room::Room::of(crate::games());

        for (n, face) in facing(room.reaches).iter().enumerate() {
            let (surface, size, looks) = face.plane();
            let along = if looks.x.abs() > 0.5 {
                Vec3::Z
            } else {
                Vec3::X
            };
            let steps = (size.x / crate::RADIUS).ceil().max(1.0);

            for step in 0..=steps as u32 {
                // the inner nine tenths of the run: the ends of a face are
                // in the corners of the room, where the walls it returns
                // into stand and nothing is out of doors.
                let at = surface
                    + along * (size.x * (step as f32 / steps - 0.5) * 0.9)
                    + Vec3::Y * (MOSS_UP - surface.y);

                assert!(
                    room.out_of_doors(at),
                    "face {} is dressed at {:?}, which is inside the building",
                    n,
                    at
                );
            }
        }
    }

    /// Spec 0010: the garden is closed all the way up, on every side.
    ///
    /// Two of its walls are borrowed from rooms a metre shorter than it, and
    /// only one of them was topped. Over the nook's end wall there was a strip
    /// of nothing the whole width of the nook: from in there, looking up at
    /// that end, a wedge of the garden's sky came through the ceiling, and from
    /// the garden you were looking down into the nook.
    ///
    /// Swept along each side rather than checked at a corner, because a gap in
    /// the middle of a wall is what this was.
    #[test]
    fn the_garden_is_closed_all_the_way_up() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let solid = solid(reaches);
        let (from_z, to_z) = way(reaches);

        // every side, at the height between the rooms' ceilings and the
        // garden's own, which is the band that was open
        for up in [crate::room::TALL + 0.05, (crate::room::TALL + HIGH) * 0.5] {
            for step in 0..=120 {
                let on = step as f32 / 120.0;

                for (what, at_) in [
                    (
                        "the south wall",
                        vec3(middle.x - half.x + on * half.x * 2.0, up, middle.z - half.y),
                    ),
                    (
                        "the north wall",
                        vec3(middle.x - half.x + on * half.x * 2.0, up, middle.z + half.y),
                    ),
                    (
                        "the west wall",
                        vec3(middle.x - half.x, up, middle.z - half.y + on * half.y * 2.0),
                    ),
                    (
                        "the east wall",
                        vec3(middle.x + half.x, up, middle.z - half.y + on * half.y * 2.0),
                    ),
                ] {
                    // the way in is a hole on purpose, and only below the
                    // hall's own ceiling. Above that it is wall like the rest
                    // of the stretch, and skipping it at every height is why
                    // this test watched the parapet drop a metre and said
                    // nothing.
                    let (out_from, out_to) = crate::field::way(reaches);
                    // and the way out to the field, which is open to the top
                    // of the wall rather than to a doorway's head: spec 0040
                    // is the garden stopping being walled, not a door in a
                    // wall, and a band of masonry across the sky over a field
                    // is the parapet fault on a bigger wall
                    let through = (what == "the east wall"
                        && at_.z > from_z - 0.2
                        && at_.z < to_z + 0.2
                        && up < crate::room::TALL)
                        || (what == "the west wall"
                            && at_.z > out_from - 0.2
                            && at_.z < out_to + 0.2);

                    if through {
                        continue;
                    }

                    // and within a hand of a box rather than within a fifth
                    // of a metre. At 0.2, with the sweep stepping 0.13, every
                    // sample in the hole over the way in was either inside
                    // that reach of the nook's parapet or inside the margin
                    // above, and a metre of open wall passed.
                    let shut = solid
                        .iter()
                        .any(|box_| box_.contains_point(at_) || near(box_, at_) < 0.06);

                    assert!(shut, "{} is open at {:?}", what, at_);
                }
            }
        }
    }

    /// How far a point is from a box, nought if it is inside.
    fn near(box_: &Aabb, at_: Vec3) -> f32 {
        let on = vec3(
            at_.x.clamp(box_.min.x, box_.max.x),
            at_.y.clamp(box_.min.y, box_.max.y),
            at_.z.clamp(box_.min.z, box_.max.z),
        );

        on.distance(at_)
    }

    /// The sky's picture is not wedged into a point anywhere.
    ///
    /// Forty-nine of the dome's vertices stand at the apex in one place. Laid
    /// on like a map of the world, each of them carried a different place in
    /// the picture, so the whole top edge of it was pulled into that one
    /// point and the sky had a dark star over the middle of the garden.
    ///
    /// Asked of any two vertices that share a place, so it holds the seam as
    /// well: the two edges of the picture used to meet round the back of the
    /// dome, and now they fall on the same texels.
    #[test]
    fn the_sky_has_no_point_where_its_picture_is_wedged() {
        let mesh = dome_mesh(0.0);

        for (n, one) in mesh.vertices.iter().enumerate() {
            for other in mesh.vertices.iter().skip(n + 1) {
                let together =
                    (Vec3::from(one.position) - Vec3::from(other.position)).length() < 1e-3;

                if !together {
                    continue;
                }

                // **Except straight down, which is through the planet.**
                // `disc_at` gives the nadir the outside edge of the
                // picture, and an edge is a circle rather than a point, so
                // the forty-eight vertices there really do each take a
                // different texel. That is the apex's old fault at the
                // other pole, and it is never looked at: the sky hangs off
                // the eye, so the direction straight down from it is the
                // ground under your own feet from any height you can get
                // to.
                if Vec3::from(one.position).y < -DOME_UP + 1e-3 {
                    continue;
                }

                let apart = (Vec2::from(one.uv) - Vec2::from(other.uv)).length();
                assert!(
                    apart < 1e-3,
                    "the sky at {:?} is {:?} of its picture and also {:?}, \
                     {:.3} away, so the picture is wedged there",
                    one.position,
                    one.uv,
                    other.uv,
                    apart
                );
            }
        }
    }

    /// The sky is lit the same all the way to its apex.
    ///
    /// Forty-nine of its vertices sit at the apex in one place, so the
    /// triangles between them have no area. Averaged off those faces, every
    /// normal up there came out of rounding, and the one at the seam came out
    /// inverted: a dark spoke running out of the top of the sky, which is
    /// what you look at lying in the garden.
    ///
    /// Checked against the position rather than against the formula the
    /// normals are built from, so this is asking the surface a question and
    /// not reading its answer back.
    #[test]
    fn the_sky_faces_inward_everywhere_including_its_apex() {
        let mesh = dome_mesh(0.0);

        for vertex in mesh.vertices.iter() {
            let at = Vec3::from(vertex.position);
            let normal = Vec3::from(vertex.normal);

            // the dome is convex about its own middle, so anything facing in
            // leans against the way out
            assert!(
                normal.dot(at) < 0.0,
                "the sky at {:?} faces {:?}, which is outwards",
                at,
                normal
            );
        }

        // and the apex is one point, so the sky must not change across it
        let apex: Vec<Vec3> = mesh
            .vertices
            .iter()
            .filter(|vertex| vertex.position[1] > DOME_UP - 1e-3)
            .map(|vertex| Vec3::from(vertex.normal))
            .collect();

        assert!(apex.len() > 2, "no apex to speak of");
        for normal in apex.iter() {
            assert!(
                normal.dot(apex[0]) > 0.999,
                "two of the sky's apex face {:?} and {:?}, so it is lit in \
                 wedges",
                normal,
                apex[0]
            );
        }
    }

    /// Spec 0010: no part of the sky is inside the building.
    ///
    /// The dome is nineteen across and the garden is sixteen, so it reaches
    /// well past the garden and over the hall and the nook. Anything of it
    /// below their ceilings is inside those rooms, and sprung at a little over
    /// half the garden's height its rim sat at 2.31 against ceilings at 3.2:
    /// from the nook it was a pale blade hanging down through the ceiling.
    ///
    /// Measured at the rim, which is the lowest the dome ever gets, and
    /// against the ceiling of every room the dome reaches over.
    #[test]
    fn no_part_of_the_sky_is_inside_the_building() {
        let middle = at(room().reaches);
        let by = sky_scale(vec3(middle.x, 1.55, middle.z));
        // the tallest thing in the building, which the imaginarium was
        // until spec 0063 parked it and is the hall's roof now
        let tallest = crate::room::TALL + crate::room::THICK;
        // as far as anything of this building gets from anywhere you can
        // stand under the sky, which is the far corner of the far room
        let across = 60.0f32;
        let mut nearest_rim = f32::MAX;

        for round in 0..64 {
            let round = round as f32 / 64.0 * std::f32::consts::TAU;
            let rim = vault_rim(round) * by;

            nearest_rim = nearest_rim.min(rim);

            let over = DOME_UP * by * (1.0 - (across / rim).clamp(0.0, 1.0).powi(2)).sqrt();

            assert!(
                over > tallest,
                "at {:.2} radians the sky is {:.1} up {:.0} metres out, and this building \
                 reaches {:.1}",
                round,
                over,
                across,
                tallest
            );
        }

        // and the rim, which is the one part of it at ground level, is
        // further off than anything of the building is from you
        assert!(
            nearest_rim > across,
            "the sky comes down to the ground {:.1} metres out, and the building reaches {:.1}",
            nearest_rim,
            across
        );
    }

    /// Spec 0010: no part of the hall is laid over the garden.
    ///
    /// The hall's floor is two slabs, and the carpet and the ceiling are now
    /// drawn from those two slabs rather than from one rectangle covering both.
    /// The rectangle was bigger than the floor by the corner the hall and the
    /// nook do not share, and that corner is out of doors: it put a patch of
    /// carpet on the gravel and a slab of ceiling in the sky over the garden,
    /// which is what you saw walking in and looking back at the door.
    ///
    /// Testing the floor rather than the drawing, because the drawing reads
    /// the floor. Two accounts of one number is the fault this building keeps
    /// making, and this is the test that there is only one account.
    #[test]
    fn nothing_of_the_hall_is_laid_over_the_garden() {
        let room = room();
        let middle = at(room.reaches);
        let half = half();

        for (n, slab) in room.floors().iter().enumerate() {
            let (at_, size) = (slab.center(), slab.size());
            let overlaps = |a: f32, ah: f32, b: f32, bh: f32| (a - b).abs() < ah + bh - 1e-4;

            assert!(
                !(overlaps(at_.x, size.x * 0.5, middle.x, half.x)
                    && overlaps(at_.z, size.z * 0.5, middle.z, half.y)),
                "floor slab {} covers ground the garden is on: x {} .. {}, z {} .. {}",
                n,
                at_.x - size.x * 0.5,
                at_.x + size.x * 0.5,
                at_.z - size.z * 0.5,
                at_.z + size.z * 0.5,
            );
        }

        // and the negative control, because a test that cannot fail has no
        // teeth. One rectangle round both slabs is what the carpet and the
        // ceiling were, and it is over the garden by six units in x and five
        // in z.
        let slabs = room.floors();
        let (low, high) = (
            slabs[0].min.min(slabs[1].min),
            slabs[0].max.max(slabs[1].max),
        );
        let (one, size) = ((low + high) * 0.5, high - low);
        let overlaps = |a: f32, ah: f32, b: f32, bh: f32| (a - b).abs() < ah + bh - 1e-4;

        assert!(
            overlaps(one.x, size.x * 0.5, middle.x, half.x)
                && overlaps(one.z, size.z * 0.5, middle.z, half.y),
            "the rectangle round both slabs should be the thing that overhangs",
        );
    }

    /// The room these tests walk, and how far it reaches.
    ///
    /// Taken from the room rather than written down. It was written down, as
    /// 9.4, which is the real project's fourteen cabinets; the room built here
    /// has twelve and reaches 8.3, so every target these tests walked towards
    /// was a step and a half outside the garden. Two accounts of one number,
    /// which is the fault this building keeps making.
    fn room() -> crate::room::Room {
        crate::room::Room::of(
            (0..12)
                .map(|n| {
                    crate::cabinet::Cabinet::found(
                        &format!("game{}", n),
                        std::path::Path::new("/nowhere"),
                    )
                })
                .collect(),
        )
    }

    /// Walks a body your size from one place to another and says where it got
    /// to.
    ///
    /// Every box the walk could meet, not just this room's: the hall's left
    /// wall is the garden's east side and the nook's end wall is its south, so
    /// a walk that only knew the garden's own boxes would stroll out through
    /// both of them.
    fn walked(from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let solid = room().solid();
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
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
    }

    /// Spec 0010: you can get into the garden from where you wake up.
    #[test]
    fn you_can_walk_in_from_where_you_wake() {
        let reaches = room().reaches;
        // dropped in from above rather than placed, because a point on the
        // floor can be inside something
        let wake = vec3(0.0, 1.2, reaches - crate::room::INSIDE);
        // a point on the path, and not the middle of the garden. The middle
        // of the garden is inside the pond: this walked into the water, and it
        // only passed because the lip was low enough to climb.
        //
        // Half way along the path and no further. Getting in is what this is
        // about; getting round the water is `the_walkway_goes_right_round_the_pond`,
        // which walks it in legs the way a person does. Aimed across the whole
        // garden instead, what it measures is whether steering straight at a
        // target can round an obstacle, and it cannot: it caught on the corner
        // stone of the lip and sat there for eight seconds.
        let on = path_at(reaches, 0.45);
        let want = vec3(on.x, 0.0, on.y);

        let got = walked(wake, want, 8.0);

        assert!(
            got.x < wall_at() - THICK,
            "it never got through the wall: {:?}",
            got
        );
        assert!(
            vec2(got.x - want.x, got.z - want.z).length() < crate::RADIUS * 2.0,
            "it got through and then lost its way: {:?}",
            got
        );
    }

    /// Spec 0010: nothing stands in the pond, against a wall, or on the walk
    /// round the water.
    ///
    /// Arithmetic, so it belongs here rather than in the window. Two trees
    /// were put in the walkway's own corners and the walk round fetched up
    /// inside them, which is the kind of thing a screenshot shows you only if
    /// you happen to stand in the right place.
    #[test]
    fn nothing_stands_where_you_have_to_walk() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let (water, size, _) = pond(reaches);
        let wet = size * 0.5 + Vec2::splat(KERB);
        let ring = size * 0.5 + Vec2::splat(KERB + crate::RADIUS + 0.55);
        let body = crate::RADIUS * 2.0;

        let standing: Vec<(&str, Vec3, f32)> = trees(reaches)
            .into_iter()
            .map(|tree| {
                // the trunk's own box, which is wider than the trunk because
                // it leans: taken as the trunk's thickness alone, a tree you
                // can walk through at head height passes this
                let box_ = trunk_box(&tree);

                (
                    "a tree",
                    vec3(
                        (box_.min.x + box_.max.x) * 0.5,
                        0.0,
                        (box_.min.z + box_.max.z) * 0.5,
                    ),
                    (box_.max.x - box_.min.x).max(box_.max.z - box_.min.z),
                )
            })
            .chain(
                lanterns(reaches)
                    .into_iter()
                    .map(|(where_, _)| ("a lantern", where_, 0.5)),
            )
            .chain(
                group_at(reaches)
                    .into_iter()
                    .map(|(where_, wide)| ("a set of stones", where_, wide)),
            )
            .collect();

        for (what, where_, across) in &standing {
            let off = vec2(where_.x - water.x, where_.z - water.z).abs();

            assert!(
                off.x > wet.x + across * 0.5 || off.y > wet.y + across * 0.5,
                "{} stands in the pond at {:?}",
                what,
                where_
            );

            for (side, gap) in [
                ("the west wall", where_.x - (middle.x - half.x)),
                ("the east wall", (middle.x + half.x) - where_.x),
                ("the south wall", where_.z - (middle.z - half.y)),
                ("the north wall", (middle.z + half.y) - where_.z),
            ] {
                assert!(
                    gap > across * 0.5 + body,
                    "{} is {:.2} from {}, which nobody can get past",
                    what,
                    gap,
                    side
                );
            }

            // and nothing standing in the way in. A tree two paces inside the
            // door is a tree you meet before you have seen the garden, and
            // from under it the sky is leaves.
            let (from_z, to_z) = way(reaches);
            let in_the_way = where_.x > wall_at() - 2.6
                && where_.z > from_z - across * 0.5 - crate::RADIUS
                && where_.z < to_z + across * 0.5 + crate::RADIUS;

            assert!(!in_the_way, "{} stands in the way in at {:?}", what, where_);

            let clear = across * 0.5 + crate::RADIUS;
            let on_a_side = (off.x - ring.x).abs() < clear && off.y < ring.y + clear;
            let on_an_end = (off.y - ring.y).abs() < clear && off.x < ring.x + clear;

            assert!(
                !(on_a_side || on_an_end),
                "{} stands on the walk round the pond at {:?}",
                what,
                where_
            );
        }

        for (n, (what, where_, across)) in standing.iter().enumerate() {
            for (other, too, wide) in &standing[n + 1..] {
                let apart = vec2(where_.x - too.x, where_.z - too.z).length();

                assert!(
                    apart > (across + wide) * 0.5 + 0.3,
                    "{} and {} are {:.2} apart",
                    what,
                    other,
                    apart
                );
            }
        }
    }

    /// Spec 0010: the walkway round the pond goes all the way round.
    ///
    /// Round it and not across it. The first go at this walked corner to
    /// corner and passed, then stopped passing the moment there was a pond in
    /// the middle, which is the test being naive rather than the room being
    /// wrong: nobody walks through a pond. What has to be true is that the
    /// path round the water joins up, and that is what this walks.
    #[test]
    fn the_walkway_goes_right_round_the_pond() {
        let reaches = room().reaches;
        let (water, size, _) = pond(reaches);
        let out = size * 0.5 + Vec2::splat(KERB + crate::RADIUS + 0.55);

        // the four sides of the walk, taken in order
        let round = [
            vec3(water.x - out.x, 1.2, water.z - out.y),
            vec3(water.x + out.x, 1.2, water.z - out.y),
            vec3(water.x + out.x, 1.2, water.z + out.y),
            vec3(water.x - out.x, 1.2, water.z + out.y),
        ];

        let mut at = round[0];
        for (n, to) in round.iter().enumerate().skip(1).chain([(0, &round[0])]) {
            at = walked(at, *to, 7.0);
            assert!(
                (at.x - to.x).abs() < 1.1 && (at.z - to.z).abs() < 1.1,
                "the walk round stopped at corner {}: {:?} rather than {:?}",
                n,
                at,
                to
            );
        }
    }

    /// Spec 0010: and out again from the far side of the pond, by way of the
    /// door, which is what a person does.
    #[test]
    fn you_can_walk_back_out_from_the_far_side() {
        let reaches = room().reaches;
        let middle = at(reaches);
        let half = half();
        let (from_z, to_z) = way(reaches);
        let door = vec3(wall_at() - 1.0, 1.2, (from_z + to_z) * 0.5);
        let wake = vec3(0.0, 0.0, reaches - crate::room::INSIDE);

        // the far corner, behind the pond from the door
        let far = vec3(
            middle.x - half.x + crate::RADIUS + 1.2,
            1.2,
            middle.z + half.y - crate::RADIUS - 1.2,
        );
        // round the north side of the water, then down to the door
        let north = vec3(middle.x + half.x - crate::RADIUS - 1.2, 1.2, far.z);

        let at_north = walked(far, north, 8.0);
        let at_door = walked(at_north, door, 9.0);
        assert!(
            (at_door.z - door.z).abs() < 1.1 && (at_door.x - door.x).abs() < 1.4,
            "it never reached the door: {:?}",
            at_door
        );

        let got = walked(at_door, wake, 5.0);
        assert!(
            got.x > wall_at(),
            "it reached the door and not through it: {:?}",
            got
        );
    }

    /// Spec 0019: the sky is weather you can watch going over.
    ///
    /// It drifted slowly enough that nothing was seen to move, on the
    /// reasoning that a sky is different when you look up again. Jake's answer
    /// is the one that counts: nobody is in the garden long enough to look up
    /// again.
    #[test]
    fn the_weather_goes_over_while_you_watch() {
        // how much of the picture crosses the sky in ten seconds. The disc the
        // dome uses is half the picture across, so this is the share of the
        // whole sky.
        let went = glam::vec2(WEATHER, DRIFT).length() * 10.0 / 0.5;

        assert!(
            (0.1..0.4).contains(&went),
            "a tenth of a minute moves the sky {:.2} of its width",
            went
        );

        // and the two rates do not divide, so the disc never walks the same
        // path twice and the shapes keep changing rather than repeating
        let ratio = WEATHER / DRIFT;

        for over in 1..=6 {
            for across in 1..=6 {
                assert!(
                    (ratio - over as f32 / across as f32).abs() > 0.02,
                    "the rates are {} to {}, so the sky comes round",
                    over,
                    across
                );
            }
        }
    }

    /// Spec 0019: a day is long against a visit and plain inside a minute.
    ///
    /// **Rewritten on 2026-11-12 when the day went from twenty minutes to
    /// twenty seconds.** This held the old trade, that a day is long against
    /// a visit and still plain within one, and the first half of that is gone
    /// on purpose: `DAY`'s own note says why. What is left is the half that
    /// still has to be true, and every claim about the shape of a day is off
    /// `DAY` now rather than off a count of minutes that only worked at one
    /// length.
    #[test]
    fn the_day_is_short_enough_to_watch_and_plain_while_you_do() {
        assert!(
            (10.0..=5.0 * 60.0).contains(&DAY),
            "a day is {:.0} seconds",
            DAY
        );

        // a tenth of it, taken from where the building opens, which is the
        // measurement that matters: the first visit is the one that has to
        // show the room is alive. Taken at noon instead it is flat, which is
        // what Jake could not see.
        let moved = (sun_up(day() * 0.1) - sun_up(0.0)).abs();

        assert!(
            moved > 0.1,
            "a tenth of a day from opening moves the sun {:.3} of its height, \
             which is nothing to see",
            moved
        );
        // and the lanterns are up by dusk, whatever a day is worth
        assert!(
            lanterns_lit(when(0.55), crate::world::standing()) > 0.5,
            "at dusk the lanterns are {:.2} lit",
            lanterns_lit(when(0.55), crate::world::standing())
        );
        // and dawn and dusk are a different garden. By where the light comes
        // from and not by how high it is: at dusk the sun is back at the
        // height it started at and on the other side of the sky, which is the
        // whole of what you see.
        let turned = sunlight(when(0.5)).dot(sunlight(when(0.0)));

        assert!(
            turned < -0.5,
            "at dusk the light comes from {:.2} of the way it did at dawn",
            turned
        );
    }

    /// Spec 0019: and it comes round, which is the point rather than a flaw.
    ///
    /// Anything that truly never repeats eventually stops changing, which
    /// fails the next person through the door. What separates a day from the
    /// cellar's flicker is the period against the length of a visit.
    #[test]
    fn a_day_comes_round() {
        for at in [0.0f32, 123.0, 600.0] {
            assert!(
                (hour(at) - hour(at + day())).abs() < 1e-3,
                "a day and the same day are {} apart at {}",
                hour(at) - hour(at + day()),
                at
            );
        }

        // and the building opens with the sun up and falling, which is the
        // half of the day you can see move
        assert!(sun_up(0.0) > 0.3, "it opens at {:.2} of noon", sun_up(0.0));
        assert!(
            sun_up(60.0) < sun_up(0.0),
            "it opens with the sun still climbing, where the light is flattest"
        );
    }

    /// Spec 0019: the lanterns come up as the sun goes down, and take their
    /// time over it.
    #[test]
    fn the_lanterns_come_up_as_the_sun_goes_down() {
        assert_eq!(
            lanterns_lit(when(0.25), crate::world::standing()),
            0.0,
            "they are lit at noon"
        );
        assert_eq!(
            lanterns_lit(when(0.75), crate::world::standing()),
            1.0,
            "they are out at midnight"
        );

        // and over more than a stroke. A lamp that snaps on is a switch.
        let mut went = 0.0;
        let step = day() / 2000.0;
        let mut at = when(0.3);
        let until = at + day() * 0.3;

        while at < until {
            let (one, other) = (
                lanterns_lit(at, crate::world::standing()),
                lanterns_lit(at + step, crate::world::standing()),
            );

            if (one - other).abs() > 1e-6 {
                went += step;
            }

            at += step;
        }

        // **Two questions that happen to have had one answer.** How much of
        // a day the fade takes is a property of the sun's shape and does not
        // move when `DAY` does. How long it takes in front of somebody is
        // seconds, and that is what decides whether it reads as a lamp or as
        // a switch. At twenty minutes a day one range of seconds satisfied
        // both, so each says its own now.
        assert!(
            (0.015..0.25).contains(&(went / day())),
            "they take {:.3} of a day to come up",
            went / day()
        );
        // **And the seconds are a floor rather than a range.** This asked for
        // two of them, which was right at a two minute day and false at a
        // twenty second one, where the fade is two thirds of a second and
        // everything else in the sky is quicker still. What survives any
        // length is that a fade has to take more than a frame or two, or it
        // is a cut.
        assert!(
            went > 0.1,
            "they take {:.2} seconds to come up, which is a cut",
            went
        );
    }

    /// Spec 0019: and the sky is never black, because what is overhead at
    /// night still has to read as weather rather than as a lid.
    #[test]
    fn the_sky_is_never_black() {
        for n in 0..64 {
            let at = day() * n as f32 / 64.0;
            let lit = skylit(at, crate::world::standing());

            assert!(
                lit.x > 0.04 && lit.y > 0.04 && lit.z > 0.04,
                "the sky is {:?} at {:.2} of a day",
                lit,
                hour(at)
            );
        }
    }

    /// Spec 0019: and noon is the garden as it was, so the day took nothing
    /// away.
    ///
    /// Spec 0136: the sun's own height and the hour are one number, so the
    /// hour can be asked from a place without moving any of the numbers
    /// written against `sun_up`.
    ///
    /// **This is what `straightened` is for.** `sun_up` is the plain sine
    /// of the hour and the body in the sky is that sine shortened by the
    /// lean, and `sun_up_at` reads the body. A wrong factor there is every
    /// threshold in the building off by two per cent, which is small enough
    /// to be found by a picture test a week later rather than by a person.
    #[test]
    fn the_sun_s_own_height_and_the_hour_are_one_number() {
        for n in 0..256 {
            let since = day() * n as f32 / 256.0;
            let body = sun_at(since).y * straightened();

            assert!(
                (body - sun_up(since)).abs() < 1e-6,
                "at {:.3} of a day the sun's own height reads {:+.5} where \
                 the hour says {:+.5}",
                hour(since),
                body,
                sun_up(since)
            );
        }
    }

    /// Spec 0136: a sun that is up for you lights the world you are
    /// looking at.
    ///
    /// **The one the night of 2026-11-30 got wrong twice.** The hour was
    /// the middle of the world's, so a sun that had cleared your own
    /// skyline came up over a black field. Then it was the ground's where
    /// you stand and not the horizon you have, which fixed the half of it
    /// that is walking round the world and left the half that is flying
    /// over it: same sun, same black field, and both discs blown white
    /// against a blue sky, `gives_off` dividing them by a fill the sky no
    /// longer agreed with.
    ///
    /// So there is one reading. From forty metres up with the sun fourteen
    /// degrees under the middle's own level it is up, and at the middle on
    /// the ground it is not.
    #[test]
    fn a_sun_that_is_up_for_you_lights_what_you_see() {
        let since = when((-0.2419f32).asin() / std::f32::consts::TAU);
        let high = vec3(0.0, 40.0, 0.0);
        let seen = crate::world::over_the_horizon_on_the_ball(high, sun_at(since)) * straightened();
        let middle = sun_at(since).y * straightened();

        assert!(
            seen > 0.2,
            "from forty metres up the sun stands {:+.3} over the horizon, \
             which is not up",
            seen
        );
        assert!(
            middle < -0.2,
            "over the middle of the world it stands {:+.3}, which is not \
             under",
            middle
        );
    }

    /// The garden had one state for its whole life and that state was this
    /// one. Everything the day adds is either side of it.
    #[test]
    fn noon_is_the_garden_as_it_was() {
        let noon = when(0.25);
        let (colour, strength) = sunlit(noon, crate::world::standing());

        assert!(
            (colour - crate::aim::SUN).length() < 0.02,
            "noon is {} where the garden was {}",
            colour,
            crate::aim::SUN
        );
        assert!(
            (strength - crate::aim::SUN_STRENGTH).abs() < 0.01,
            "noon is {} where the garden was {}",
            strength,
            crate::aim::SUN_STRENGTH
        );
        assert!(
            (skylit(noon, crate::world::standing()) - crate::aim::SKY).length() < 0.02,
            "the sky at noon is {:?} where it was {:?}",
            skylit(noon, crate::world::standing()),
            crate::aim::SKY
        );
        assert!(
            (filled(noon, crate::world::standing()) - crate::aim::FILL).length() < 0.02,
            "the fill at noon is {} where it was {}",
            filled(noon, crate::world::standing()),
            crate::aim::FILL
        );
    }

    /// Spec 0016: the flash rides on the sun and never on the ambient.
    ///
    /// "The ambient is added everywhere and a flash riding on it would light
    /// the cellar." That is the whole reason a storm outside can flash at all
    /// without getting indoors, and nothing held it. The other half of the
    /// same sentence, that the sun cannot get indoors, turned out to be false
    /// on 2026-10-14 and cost an afternoon, so this half is worth holding
    /// before it goes the same way.
    ///
    /// Read off `main`'s own source, because what is guarded is an assignment
    /// rather than a value: the block that leans the light toward a strike
    /// may write the direction, the colour and the intensity, and must not
    /// write the ambient. There is no function to call for this, and a guard
    /// that needed one would be a refactor pretending to be a test.
    #[test]
    fn the_flash_never_touches_the_ambient() {
        const SOURCE: &str = include_str!("main.rs");
        const LEANS: &str = "if let Some((strike, fade)) = self.flashing()";

        let from = SOURCE
            .find(LEANS)
            .expect("nothing in main leans the light toward a strike");
        let block = &SOURCE[from..];
        let to = block
            .find(concat!("\n", "        }"))
            .expect("that block does not end");
        let block = &block[..to];

        assert!(
            block.contains("scene.light.direction") && block.contains("scene.light.intensity"),
            "this is no longer the block that leans the light toward a strike"
        );
        assert!(
            !block.contains("ambient"),
            "the flash writes the ambient, which is added everywhere"
        );
    }

    // --- spec 0066: weather that is not always a storm ----------------------

    /// How much of a sky is cloud: the share of its texels past half opaque,
    /// and the mean alpha.
    ///
    /// Alpha and nothing else, because the picture is white now and the
    /// colour lives on the instance. Spec 0099.
    ///
    /// **And the cut is where the weather is, since engine spec 0119.** The
    /// picture is one field with no weather in it, so reading its alpha
    /// straight gives the same answer for all four. What makes it this sky
    /// is `cuts_at`, run here the way the engine runs it, which is what
    /// makes these three the end to end check on the cut rather than on a
    /// bake.
    fn read_deck(sky: &super::Weather) -> (f32, f32) {
        let made = super::clouds(0x5704);
        let mut one = blitzkit::renderer::scene::Instance::new(
            &blitzkit::mesh::Transform::at(Vec3::ZERO),
            glam::Vec4::ONE,
            1.0,
        );
        one.cut = super::cuts_at(sky.cover);

        let pixels = &made.levels[0].pixels;
        let mut clouded = 0usize;
        let mut sum = 0.0f32;

        for texel in pixels.chunks(4) {
            let alpha = one.cuts(texel[3] as f32 / 255.0) * 255.0;

            if alpha > 127.0 {
                clouded += 1;
            }
            sum += alpha;
        }

        let all = (pixels.len() / 4) as f32;

        (clouded as f32 / all, sum / all)
    }

    /// Spec 0066: a clear sky is clear everywhere, not nearly clear.
    ///
    /// **The one claim the arithmetic was chosen for.** The curve is
    /// `cloud * 1.6 - 0.25 - (1 - cover) * 1.6`, and at a cover of nought
    /// no value the noise can take reaches the clamp. A bias that only
    /// mostly cleared it would leave haze round the apex, which is where
    /// `overhead` leans, and that is exactly the pale wedge this building
    /// has chased twice.
    ///
    /// Nothing at all rather than a low share: a deck of nought alpha is
    /// not drawn and a sky with one texel of cloud on it is still a sky
    /// with cloud on it.
    #[test]
    fn a_clear_sky_is_clear_everywhere() {
        let clear = super::SKIES.iter().find(|s| s.name == "clear").unwrap();
        let (clouded, mean) = read_deck(clear);

        assert_eq!(clouded, 0.0, "a clear sky has cloud on it");
        assert_eq!(
            mean, 0.0,
            "a clear sky's deck is {} opaque on average",
            mean
        );
    }

    /// Spec 0066: the four stand in order, and the storm has breaks in it.
    ///
    /// **What is left of `the_storm_is_unchanged`.** That held spec 0019's
    /// picture to the byte, and spec 0099 changed every byte of it: the
    /// colour came off the texture, the alpha went on, the hardening came
    /// off, two octaves went in and the whole thing doubled in size. The
    /// claim went from true to meaningless in one change and keeping it
    /// would have been a blessed number nobody could read.
    ///
    /// What is worth holding instead is the thing a reader would ask: that
    /// the four are four kinds of day and not four tints. Clear has no
    /// cloud, fair has some, the storm has a lot and you can still see sky
    /// through it, and overcast is the only one with no break anywhere.
    /// That last is what tells a storm from a lid.
    #[test]
    fn the_four_skies_stand_in_order() {
        let of = |name: &str| {
            let sky = super::SKIES.iter().find(|s| s.name == name).unwrap();

            read_deck(sky).0
        };
        let (clear, fair, storm, overcast) = (of("clear"), of("fair"), of("storm"), of("overcast"));

        assert_eq!(clear, 0.0, "a clear sky is {:.3} cloud", clear);
        assert!(
            0.0 < fair && fair < storm,
            "fair is {:.3} and the storm {:.3}",
            fair,
            storm
        );
        assert!(
            storm < 0.95,
            "the storm is {:.3} cloud, which is a lid and not a storm",
            storm
        );
        assert_eq!(overcast, 1.0, "overcast is {:.3} cloud", overcast);
    }

    /// Spec 0066: four skies and four pictures.
    ///
    /// **Both halves of a sky**, since spec 0099 split it: the deck's own
    /// picture and the two colours it is drawn in. Fair and clear share a
    /// blue and differ in their cloud; overcast and storm are both full
    /// cover and differ in nothing but colour. Either half on its own
    /// passes on a pair that is really one sky.
    #[test]
    fn no_two_skies_are_the_same() {
        for (n, one) in super::SKIES.iter().enumerate() {
            for two in super::SKIES.iter().skip(n + 1) {
                let (deck, other) = (read_deck(one), read_deck(two));
                let apart = |a: [f32; 3], b: [f32; 3]| (0..3).any(|c| (a[c] - b[c]).abs() > 0.02);

                assert!(
                    (deck.1 - other.1).abs() > 1.0
                        || apart(one.sky, two.sky)
                        || apart(one.cloud, two.cloud),
                    "{} and {} are the same sky",
                    one.name,
                    two.name
                );
            }
        }
    }

    /// Spec 0066: the sky is never still.
    ///
    /// **This replaces `the_sky_turns_in_the_dark`**, which asked that the
    /// weather only ever changed while `skylit` was at its floor. That was
    /// right while a turn was a dissolve between two baked pictures: a
    /// dissolve looks like a dissolve and had to be hidden. Spec 0066's one
    /// field and a cut made it a cover sweep, the same cloud thickening and
    /// thinning, and Jake asked for it to be seen rather than hidden. So the
    /// claim is the opposite one now, and the old test would pass on a sky
    /// that never moved at all.
    ///
    /// Two halves: no step is nothing, and a day goes somewhere. The first
    /// alone would pass on a sky that twitched; the second alone would pass
    /// on a sky that jumped once and sat.
    #[test]
    fn the_sky_is_never_still() {
        let day = super::day();
        let step = day / 400.0;
        let (mut still, mut longest) = (0, 0);

        for n in 1..4_000 {
            let since = step * n as f32;

            if (super::overhead(since).cover - super::overhead(since - step).cover).abs() < 1e-7 {
                still += 1;
                longest = longest.max(still);
            } else {
                still = 0;
            }
        }

        // **The longest stretch and not the count**, because the ease is a
        // smoothstep and is very nearly flat at both ends of a day: the
        // steps either side of a midnight round to nothing in f32 whatever
        // the sky is doing, and counting them says only that smoothstep is
        // smoothstep. What this asks is that the sky never *sits*, so the
        // number is a share of a day and the stretch to beat is the one
        // that straddles a midnight.
        assert!(
            longest < 400 / 6,
            "the sky stood still for {} steps together, which is {:.2} of a \
             day and a weather that holds rather than one that turns",
            longest,
            longest as f32 / 400.0
        );

        // and it goes somewhere: over ten days the cover visits most of the
        // range the four named skies span, which is the claim that it is
        // not four looks any more
        let (mut lowest, mut highest) = (f32::INFINITY, f32::NEG_INFINITY);

        for n in 1..4_000 {
            let cover = super::overhead(step * n as f32).cover;
            lowest = lowest.min(cover);
            highest = highest.max(cover);
        }

        let span = super::SKIES[super::BY_COVER[super::BY_COVER.len() - 1]].cover
            - super::SKIES[super::BY_COVER[0]].cover;

        assert!(
            highest - lowest > span * 0.75,
            "ten days of sky ran from {:.2} to {:.2}, which is {:.0} per cent \
             of the range and a weather with a favourite",
            lowest,
            highest,
            (highest - lowest) / span * 100.0
        );
    }

    /// Spec 0099: the sky stands in layers, and in order, wherever you are.
    ///
    /// **The one claim the four shares exist for.** Everything hung off the
    /// eye takes a share of `field::sees`, and that number grows with the
    /// room: 420 in the garden, 682 out on the bridge. Fixed metres do not
    /// keep their order across that, and did not: the moon sat at 230 while
    /// the horizon out there stands at 239, so the moon was in front of the
    /// hills, and the deck came out at 101 because its scale was worked out
    /// off `DOME`, which is 19 where the mesh's own reach is 12.
    ///
    /// Measured off the deck's own vertices rather than off that reasoning,
    /// which is the lesson of the 19: a number that is near the right one is
    /// not the right one.
    #[test]
    fn the_sky_is_layered_in_order() {
        let mesh = super::dome_mesh(0.0);
        // the nearest point of the rim, which is the deck's distance along
        // the ground and so the one the horizon's own forms meet. Not the
        // skirt below it, which comes back inward and is under the ground.
        // And the furthest point anywhere, which is the apex.
        let (near, far) = mesh.vertices.iter().fold((f32::MAX, 0.0f32), |(a, b), v| {
            let [x, y, z] = v.position;
            let flat = (x * x + z * z).sqrt();
            let whole = (x * x + y * y + z * z).sqrt();
            let rim = if y.abs() < 0.001 { flat } else { f32::MAX };

            (a.min(rim), b.max(whole))
        });

        assert!(near.is_finite(), "the dome has no rim at eye level");

        for at in [
            glam::Vec3::ZERO,
            glam::vec3(-120.0, 26.0, 0.0),
            glam::vec3(60.0, 0.0, -40.0),
        ] {
            let sees = crate::field::sees(at);
            let scale = super::deck_scale(at);
            let horizon = sees * crate::field::HORIZON_OUT;
            let body = crate::moon::off(at);
            let limb = crate::moon::wide(body) * 0.5;
            let backdrop = blitzkit::renderer::scene::backdrop_reach(sees);

            assert!(
                horizon < near * scale,
                "at {:?} the horizon stands at {:.0} and the deck's nearest \
                 point at {:.0}: the cloud is in front of the hills",
                at,
                horizon,
                near * scale
            );
            assert!(
                far * scale < body - limb,
                "at {:?} the deck reaches {:.0} and the moon's near limb is \
                 at {:.0}: the cloud is behind the moon",
                at,
                far * scale,
                body - limb
            );
            // **Its middle inside the backdrop, and the whole of it inside
            // the far plane.** The far half of a body ten degrees of radius
            // reaches past where a backdrop sits, and that is harmless: the
            // backdrop is drawn before anything and writes no depth, so
            // what is behind it is drawn over it rather than lost. What
            // would lose it is the clipper.
            assert!(
                body < backdrop,
                "at {:?} the moon stands at {:.0} and the backdrop at {:.0}",
                at,
                body,
                backdrop
            );
            assert!(
                body + limb < sees,
                "at {:?} the moon's far limb is at {:.0} and the far plane at \
                 {:.0}, so the clipper takes a bite out of it",
                at,
                body + limb,
                sees
            );
        }
    }

    /// Spec 0099: and nothing about it ever jumps.
    ///
    /// **The complaint itself, as arithmetic.** Jake: the sky changes
    /// abruptly, and not smoothly. It did: the picture on the dome was
    /// swapped at midnight on the argument that nobody could see it there,
    /// and at a twenty second day everybody could.
    ///
    /// So this walks a fine step across ten days and asks that no step
    /// moves anything by much: not the sky's colour, not the cloud's, and
    /// not how much of each of the four pictures is being drawn. The last
    /// is the one that caught it, because the two colours were always
    /// going to be continuous and the picture was not.
    #[test]
    fn the_sky_never_jumps() {
        let day = super::day();
        let step = day / 2_000.0;
        // a step is a two thousandth of a day, and a turn takes 0.12 of
        // one, so nothing honest moves more than about a hundredth of its
        // range in a step. Three times that, for the ease at both ends.
        let most = 0.03;
        // **The cover, against the widest turn there is.** It used to be
        // the share of each of four pictures, which ran nought to one; the
        // cover runs over `Weather::cover`'s own range, so it is measured
        // as a fraction of the furthest two weathers are apart and the
        // number above goes on meaning what it meant.
        let span = super::SKIES
            .iter()
            .map(|sky| sky.cover)
            .fold(0.0f32, f32::max)
            - super::SKIES
                .iter()
                .map(|sky| sky.cover)
                .fold(f32::INFINITY, f32::min);

        let mut biggest: (f32, f32, &str) = (0.0, 0.0, "nothing");

        for n in 1..20_000 {
            let (before, after) = (step * (n - 1) as f32, step * n as f32);
            let (was, now) = (super::overhead(before), super::overhead(after));

            for (moved, what) in [
                ((now.sky - was.sky).abs().max_element(), "the sky's colour"),
                (
                    (now.cloud - was.cloud).abs().max_element(),
                    "the cloud's colour",
                ),
                (
                    (now.cover - was.cover).abs() / span,
                    "how much cloud there is",
                ),
            ] {
                // **A NaN is not a small change.** Every comparison against
                // one is false and `f32::max` drops it, so a turn that
                // divided by nothing came back blind: the one step where
                // the swap happened was NaN and every assert below it was
                // quietly skipped. The control found that, not the test.
                assert!(
                    moved.is_finite(),
                    "{} came back {} at hour {:.3}",
                    what,
                    moved,
                    super::hour(after)
                );

                if moved > biggest.0 {
                    biggest = (moved, super::hour(after), what);
                }
            }
        }

        assert!(
            biggest.0 < most,
            "{} jumped by {:.4} at hour {:.3}, which is a swap and not a turn",
            biggest.2,
            biggest.0,
            biggest.1
        );
    }

    /// Spec 0066: all four come up.
    ///
    /// **Because a roll that cannot reach one of them is three skies.**
    /// The index is a hash of the day number modulo four, and a hash with
    /// a bad low bit gives two of the four and looks fine.
    #[test]
    fn every_sky_is_used() {
        let day = super::day();
        let mut seen: Vec<&str> = Vec::new();

        for n in 0..200 {
            let name = super::weather(super::when(0.25) + day * n as f32).name;
            if !seen.contains(&name) {
                seen.push(name);
            }
        }

        assert_eq!(
            seen.len(),
            super::SKIES.len(),
            "only {:?} of the four skies ever come up",
            seen
        );
    }

    /// Spec 0066: thunder belongs to the storm.
    ///
    /// Both ways round, because a filter that drops everything passes the
    /// first half of this on its own.
    #[test]
    fn only_a_storm_thunders() {
        let mut struck_in_a_storm = 0;

        for n in 0..4_000 {
            let since = n as f32 * 0.25;

            for found in [super::struck(since), super::heard(since)]
                .iter()
                .copied()
                .flatten()
            {
                let at = super::strike(found).at;

                assert!(
                    super::weather(at).thunders,
                    "a strike at {} under a {} sky",
                    at,
                    super::weather(at).name
                );

                struck_in_a_storm += 1;
            }
        }

        assert!(
            struck_in_a_storm > 50,
            "the filter dropped every strike there is: {}",
            struck_in_a_storm
        );
    }

    /// Spec 0066: cloud puts the sun out.
    #[test]
    fn cloud_puts_the_sun_out() {
        for sky in super::SKIES.iter() {
            let through = sky.sun_through();

            match sky.name {
                "clear" | "fair" => {
                    assert!(through > 0.99, "{} hides the sun at {}", sky.name, through)
                }
                _ => assert!(
                    through < 0.01,
                    "{} lets the sun through at {}",
                    sky.name,
                    through
                ),
            }
        }
    }

    /// Spec 0066: `BY_COVER` is the four skies in order of how much cloud
    /// they carry, and all four of them.
    ///
    /// **Two lists of one thing drift.** `SKIES` is in the order they were
    /// written and `BY_COVER` is the order they stand in, and a cover is
    /// given its colour by walking the second. A name dropped from it is a
    /// weather no cover can ever be, and a name twice over is a bracket that
    /// never ends.
    #[test]
    fn the_skies_are_in_order_by_cover() {
        let mut seen = super::BY_COVER.to_vec();
        seen.sort_unstable();
        seen.dedup();

        assert_eq!(
            seen.len(),
            super::SKIES.len(),
            "BY_COVER names {:?}, which is not each of the four once",
            super::BY_COVER
        );

        for pair in super::BY_COVER.windows(2) {
            assert!(
                super::SKIES[pair[0]].cover <= super::SKIES[pair[1]].cover,
                "{} at {} comes before {} at {}",
                super::SKIES[pair[0]].name,
                super::SKIES[pair[0]].cover,
                super::SKIES[pair[1]].name,
                super::SKIES[pair[1]].cover
            );
        }
    }

    /// Engine spec 0119: the cut draws what the bake drew.
    ///
    /// **The claim that lets one picture replace four.** Spec 0099's ramp
    /// used to run at bake time with the weather's cover inside it; it now
    /// runs in the engine, as a place to cut a field that has no weather in
    /// it. The two are the same arithmetic rearranged, and this is that
    /// said out loud: for every weather and across the whole of the noise
    /// and the overhead lift, the alpha the old ramp produced is the alpha
    /// the engine's cut produces.
    ///
    /// Written out longhand rather than calling the code under test, since
    /// the old formula is the thing being preserved and it no longer exists
    /// anywhere else.
    #[test]
    fn the_cut_draws_what_the_bake_drew() {
        let instance = |cover: f32| {
            let mut one = blitzkit::renderer::scene::Instance::new(
                &blitzkit::mesh::Transform::at(Vec3::ZERO),
                glam::Vec4::ONE,
                1.0,
            );
            one.cut = super::cuts_at(cover);

            one
        };

        for sky in super::SKIES.iter() {
            let one = instance(sky.cover);

            for a in 0..=40 {
                for b in 0..=8 {
                    let cloud = a as f32 / 40.0;
                    let overhead = b as f32 / 8.0;

                    let heavy = (cloud * 1.6 - 0.25 - (1.0 - sky.cover) * 1.6 + overhead * 0.18)
                        .clamp(0.0, 1.0);
                    let baked = (heavy * 1.9).min(1.0);

                    let field = (cloud + overhead * super::OVERHEAD_LIFT / super::RAMP_OVER)
                        / super::FIELD_TOPS;
                    let cut = one.cuts(field);

                    assert!(
                        (baked - cut).abs() < 1e-5,
                        "{} at cloud {:.3} overhead {:.3} baked {:.4} and cuts to {:.4}",
                        sky.name,
                        cloud,
                        overhead,
                        baked,
                        cut
                    );
                }
            }
        }
    }

    /// And a cover between two weathers is a sky, which is the whole point.
    ///
    /// **The thing four baked pictures could not do.** Half way between
    /// clear and overcast has to be more cloud than clear and less than
    /// overcast, at every texel of the field at once. Dissolving two bakes
    /// gives a lid at half strength instead, which is a grey veil: that is
    /// the fault this answers and it is why the claim is about the cover
    /// and not about an alpha.
    #[test]
    fn a_cover_between_two_weathers_is_a_sky_of_its_own() {
        let alpha = |cover: f32, field: f32| {
            let mut one = blitzkit::renderer::scene::Instance::new(
                &blitzkit::mesh::Transform::at(Vec3::ZERO),
                glam::Vec4::ONE,
                1.0,
            );
            one.cut = super::cuts_at(cover);

            one.cuts(field)
        };

        let (clear, overcast) = (super::SKIES[0].cover, super::SKIES[2].cover);
        let between = (clear + overcast) * 0.5;
        let mut strictly_between = 0;

        for n in 0..=40 {
            let field = n as f32 / 40.0;
            let (low, mid, high) = (
                alpha(clear, field),
                alpha(between, field),
                alpha(overcast, field),
            );

            assert!(
                mid >= low - 1e-6 && mid <= high + 1e-6,
                "a field of {:.3} draws {:.3} half way, outside {:.3} to {:.3}",
                field,
                mid,
                low,
                high
            );

            if mid > low + 1e-3 && mid < high - 1e-3 {
                strictly_between += 1;
            }
        }

        assert!(
            strictly_between > 4,
            "only {} of forty one steps of the field are a sky of their own,              which is a dissolve and not a weather",
            strictly_between
        );
    }

    /// Spec 0136: a round cloud in the picture is a round cloud in the sky,
    /// as far down as the picture is told, and that reaches past the
    /// world's own edge from as high as anybody flies.
    ///
    /// **A disc cannot be a sphere.** A ring of sky a degree wide at
    /// `down` is `sin(down)` of a circle round and a ring of picture at
    /// `out` is `out` round, so the two scales are `out / sin(down)` and
    /// `d out / d down`, and anywhere they disagree a cloud comes out
    /// combed. Spending the radius evenly gives `down / sin(down)`, which
    /// is 1.57 at level and 6.13 at the limb; read off the dome's own
    /// parameter, as it was all day, 2.36 and 4.73.
    ///
    /// The second half is the one that matters and is the one that was
    /// wrong when this was first written: a map can be conformal over any
    /// span you like and the only question is whether the span covers what
    /// you can see.
    #[test]
    fn the_picture_has_no_stretch_in_it_where_it_is_told() {
        // short of the join, where a difference straddling it reads the
        // tail's slope against the told part's circumference
        for step in 1..24 {
            let down = super::TRUE_TO * step as f32 / 24.0;
            let by = 1e-3;
            let along = (super::disc_at(down + by) - super::disc_at(down - by)) / (2.0 * by);
            let round = super::disc_at(down) / down.sin();

            assert!(
                (round / along - 1.0).abs() < 0.01,
                "{:.1} degrees down the picture runs {:.4} across and {:.4} \
                 round, which is {:.2} times stretched",
                down.to_degrees(),
                along,
                round,
                round / along
            );
        }

        // and what it is told reaches past the world's own edge from four
        // hundred metres up, which is the height this was sized for
        let limb = std::f32::consts::FRAC_PI_2 + crate::world::dips_by(400.0);

        assert!(
            limb <= super::TRUE_TO + 1e-4,
            "the limb from four hundred metres up is {:.1} degrees down and \
             the picture is only told to {:.1}",
            limb.to_degrees(),
            super::TRUE_TO.to_degrees()
        );

        // and there is no room to tell it further: the told part already
        // spends all but a fiftieth of the radius there is
        assert!(
            super::told_out() > 0.49 && super::told_out() < 0.5,
            "the told part reaches {:.4} of the half a radius there is",
            super::told_out()
        );
    }

    /// Spec 0138: a baked crown is the sprigs it replaced, and the shades
    /// it is bucketed into cover the ones `sprigs` gives.
    ///
    /// **The second half is the one that bites.** `SHADE_LEAST` and
    /// `SHADE_MOST` are read off `sprigs`'s own line by hand, and a sprig
    /// outside them would be bucketed to an end and drawn at a shade it
    /// never asked for. Change that line and this says so.
    #[test]
    fn a_crown_is_the_sprigs_it_was() {
        let one = super::sprig_mesh();

        for tree in crate::field::kinds().iter() {
            let sprigs = super::sprigs(tree);

            assert!(!sprigs.is_empty(), "a kind with no sprigs on it");

            for sprig in sprigs.iter() {
                assert!(
                    (super::SHADE_LEAST..=super::SHADE_MOST).contains(&sprig.shade),
                    "a sprig is shaded {} where the buckets run {} to {}",
                    sprig.shade,
                    super::SHADE_LEAST,
                    super::SHADE_MOST
                );

                let bucket = super::shade_bucket(sprig.shade);
                let step = (super::SHADE_MOST - super::SHADE_LEAST) / super::SHADES as f32;

                assert!(
                    (super::shade_of(bucket) - sprig.shade).abs() <= step * 0.5 + 1e-5,
                    "a sprig shaded {} is drawn at {}",
                    sprig.shade,
                    super::shade_of(bucket)
                );
            }

            // every sprig is in exactly one bucket and none is left out
            let baked: usize = (0..super::SHADES)
                .map(|shade| super::crown_mesh(tree, shade).vertices.len())
                .sum();

            assert_eq!(
                baked,
                sprigs.len() * one.vertices.len(),
                "a crown of {} sprigs baked to {} vertices where one sprig is {}",
                sprigs.len(),
                baked,
                one.vertices.len()
            );
        }
    }

    /// Spec 0138: the shell's cover closes at a whole turn and each of its
    /// poles is one value, so there is no point for it to drain at.
    ///
    /// **This is what the disc could not be.** `shell_at` spent one texel
    /// on one patch of shell wherever it fell, which is the property it was
    /// chosen for, and it took the picture's whole rim to the one point
    /// under the arcade's feet: every meridian brought a different texel
    /// there. Jake, from a ring: *the clouds on the planet look like
    /// they're draining at the south pole*.
    ///
    /// Asked of the cover and not of the map, because what closes the seam
    /// is the noise being a function of the direction and not any
    /// arithmetic about a picture.
    #[test]
    fn the_shell_s_cover_has_no_point_to_drain_at() {
        let seed = 0x5704;
        let round = std::f32::consts::TAU;
        let way = |down: f32, turn: f32| {
            vec3(down.sin() * turn.cos(), down.cos(), down.sin() * turn.sin())
        };

        // the seam at a whole turn, which the map's two ends meet at
        for step in 0..32 {
            let down = std::f32::consts::PI * (step as f32 + 0.5) / 32.0;
            let before =
                super::rolling_between(seed, way(down, round - 1e-4), (0, super::ROLLS.len()), 1.0);
            let after = super::rolling_between(seed, way(down, 1e-4), (0, super::ROLLS.len()), 1.0);

            assert!(
                (before - after).abs() < 1e-3,
                "the seam steps from {} to {} at {:.0} degrees down",
                before,
                after,
                down.to_degrees()
            );
        }

        // and each pole, where a whole row of the picture is the one
        // direction and so has to hold the one value
        for down in [0.0f32, std::f32::consts::PI] {
            let was = super::rolling_between(seed, way(down, 0.0), (0, super::ROLLS.len()), 1.0);

            for step in 0..32 {
                let turn = round * step as f32 / 32.0;
                let now = super::rolling_between(
                    seed,
                    way(down + 1e-3, turn),
                    (0, super::ROLLS.len()),
                    1.0,
                );

                assert!(
                    (now - was).abs() < 1e-2,
                    "round the pole at {:.0} degrees the cover runs {} against {}",
                    down.to_degrees(),
                    now,
                    was
                );
            }
        }
    }

    /// Spec 0138: the cover is a function of the direction, so two
    /// directions near each other are near in cover.
    ///
    /// **Which is the whole of why there is no comb.** A map has seams
    /// where its own arithmetic has them, and there is no map under this.
    #[test]
    fn the_cover_moves_as_the_direction_does() {
        let seed = 0x5704;
        let mut most = 0.0f32;

        for step in 0..400 {
            let turn = std::f32::consts::TAU * step as f32 * 0.37;
            let way = |d: f32| vec3(d.sin() * turn.cos(), d.cos(), d.sin() * turn.sin());
            let down = std::f32::consts::PI * (step as f32 + 0.5) / 400.0;
            let by = (super::rolling_between(seed, way(down + 1e-3), (0, super::ROLLS.len()), 1.0)
                - super::rolling_between(seed, way(down), (0, super::ROLLS.len()), 1.0))
            .abs();

            most = most.max(by);
        }

        assert!(
            most < 0.02,
            "a thousandth of a radian moves the cover by as much as {}",
            most
        );
    }

    /// Spec 0137: the shell stands over the ground and is two sided.
    ///
    /// **Both halves matter.** It is a deck at a height, so a radius that
    /// drifts from `DECK_UP` is a deck at a different height; and you are
    /// under it on the ground and over it from the air, which with back
    /// faces culled is two copies of every triangle or nothing at all from
    /// one side.
    #[test]
    fn the_shell_stands_over_the_ground_on_both_sides() {
        let mesh = super::shell_mesh(super::DECK_UP);
        let want = crate::world::radius() + super::DECK_UP;

        for one in mesh.vertices.iter() {
            let out = Vec3::from(one.position).length();

            assert!(
                (out - want).abs() < 1e-2,
                "a vertex stands {} out where the shell is {}",
                out,
                want
            );
        }

        let plain =
            blitzkit::mesh::MeshData::surface(super::SHELL_ROUND, super::SHELL_RINGS, |_, _| {
                Vec3::ZERO
            });

        assert_eq!(
            mesh.indices.len(),
            plain.indices.len() * 2,
            "the shell has {} indices where one side of it has {}",
            mesh.indices.len(),
            plain.indices.len()
        );
    }

    /// Spec 0138: and no triangle of it runs the picture backwards.
    ///
    /// **Because `surface` closes a turn with a second column.** It lays the
    /// ring out from `u` nought to `u` one and the two ends stand at the same
    /// place, which is what makes the seam close: the quad between them runs
    /// its texture the last cell's width, like every other quad.
    ///
    /// Reading the longitude back off the vertex instead folds that last
    /// column to nought, so the one quad between them runs the whole picture
    /// backwards. One quad wide and the full height of the shell, which drew
    /// as a band of vertical streaks pole to pole down every deck.
    ///
    /// A cell is a hundred and twenty-eighth of the turn, so two of them is
    /// room for any rounding there is and a twentieth of what a wrapped quad
    /// spans.
    #[test]
    fn no_triangle_of_a_shell_runs_its_picture_backwards() {
        let mesh = super::shell_mesh(60.0);
        let most = 2.0 / super::SHELL_ROUND as f32;

        for (n, corners) in mesh.indices.chunks(3).enumerate() {
            let across: Vec<f32> = corners
                .iter()
                .map(|&one| mesh.vertices[one as usize].uv[0])
                .collect();

            let wide = across.iter().cloned().fold(f32::MIN, f32::max)
                - across.iter().cloned().fold(f32::MAX, f32::min);

            assert!(
                wide <= most,
                "triangle {} spans {} of the turn where a cell is {}, at {:?}",
                n,
                wide,
                1.0 / super::SHELL_ROUND as f32,
                across
            );
        }
    }

    /// Spec 0139: a far crown is one blob a mass, and a small fraction of
    /// the near crown's triangles.
    ///
    /// **The fraction is the whole point.** A far crown that cost what the
    /// near one did would be a second way of drawing the same thing, which
    /// is worse than no second way at all.
    #[test]
    fn a_far_crown_is_one_blob_a_mass() {
        let one = super::blob_mesh();

        for (n, tree) in crate::field::kinds().iter().enumerate() {
            let masses = super::masses(tree).len();
            let far = super::far_crown_mesh(tree);
            let near: usize = (0..super::SHADES)
                .map(|shade| super::crown_mesh(tree, shade).indices.len())
                .sum();

            assert!(masses > 0, "kind {} has no masses", n);
            assert_eq!(
                far.indices.len(),
                one.indices.len() * masses,
                "kind {}'s far crown is {} indices where {} masses are {}",
                n,
                far.indices.len(),
                masses,
                one.indices.len() * masses
            );
            assert!(
                far.indices.len() * 5 < near,
                "kind {}'s far crown is {} of the near one's {}",
                n,
                far.indices.len(),
                near
            );
        }
    }

    /// Spec 0139: a blob is three quads, one in each plane, so there is
    /// no way of looking at it that catches only edges.
    ///
    /// **Which `sprig_mesh` is not.** Its three quads all stand upright,
    /// which is right under a tree and wrong from above: the first build
    /// of this used it and drew a wood of brown starfish from a hundred
    /// metres up.
    #[test]
    fn a_blob_covers_every_way_of_looking_at_it() {
        let blob = super::blob_mesh();
        let mut planes = [false; 3];

        for one in blob.vertices.iter() {
            let way = Vec3::from(one.normal).abs();

            for (which, found) in planes.iter_mut().enumerate() {
                *found |= way[which] > 0.9;
            }
        }

        assert!(
            planes.iter().all(|found| *found),
            "a blob faces {:?} and not all three ways",
            planes
        );
        assert_eq!(
            blob.indices.len(),
            super::sprig_mesh().indices.len(),
            "a blob costs more than the sprig it stands in for"
        );
    }

    /// Spec 0139: a far leaf picture covers more of its quad than the one
    /// it stands in for, since one blob is a clump of sprigs.
    ///
    /// **Grown and not darkened.** These are cutouts: a needle is a texel
    /// wide and what lies between two of them has no alpha to raise. The
    /// first attempt raised it anyway and the wood came back unchanged,
    /// which is the control this test is.
    #[test]
    fn a_far_leaf_covers_more_than_the_one_it_stands_for() {
        let share = |picture: &blitzkit::texture::TextureData| {
            let level = &picture.levels[0];
            let inked = level
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|texel| texel[3] > 0)
                .count();

            inked as f32 / (level.width * level.height) as f32
        };

        for one in [super::needles(0x5A2F), super::broadleaf(0x7B12)] {
            let thin = share(&one);
            let thick = share(&super::thickened(&one, super::STANDS_FOR));

            // half as much again, which is the floor rather than the aim:
            // what the grown picture actually comes to is about three
            // quarters more, and what says it is enough is the wood
            assert!(
                thick > thin * 1.5,
                "a leaf covers {} where the one it stands for covers {}",
                thick,
                thin
            );
            assert!(
                thick < 0.98,
                "a far leaf covers {} of its quad, which is a card",
                thick
            );
        }
    }

    /// Spec 0139: a lump is one blob over the whole crown, and it covers
    /// every blob it stands for.
    ///
    /// **One, which is the whole of what it buys.** A tree's blobs
    /// overlap each other heavily and what a far wood costs is its
    /// fragments, so a lump that drew the same number of them would be a
    /// third way of drawing a tree and nothing else.
    #[test]
    fn a_lump_is_one_blob_over_the_whole_crown() {
        for (n, tree) in crate::field::kinds().iter().enumerate() {
            let lump = super::lump_mesh(tree);
            let blobs = super::far_crown_mesh(tree);

            assert_eq!(
                lump.indices.len(),
                super::blob_mesh().indices.len(),
                "kind {}'s lump is more than one blob",
                n
            );
            assert!(
                blobs.indices.len() > lump.indices.len(),
                "kind {}'s lump costs what its masses did",
                n
            );

            let reach = |mesh: &blitzkit::mesh::MeshData| {
                mesh.vertices.iter().fold(
                    (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                    |(low, high), one| {
                        let at = Vec3::from(one.position);

                        (low.min(at), high.max(at))
                    },
                )
            };
            let (was_low, was_high) = reach(&blobs);
            let (low, high) = reach(&lump);

            for axis in 0..3 {
                assert!(
                    low[axis] <= was_low[axis] + 1e-3 && high[axis] >= was_high[axis] - 1e-3,
                    "kind {} lumps {} to {} on axis {} where its masses reach {} to {}",
                    n,
                    low[axis],
                    high[axis],
                    axis,
                    was_low[axis],
                    was_high[axis]
                );
            }
        }
    }

    /// Spec 0139: and it covers what the clump of sprigs covered.
    ///
    /// **Or it is a tree that shrinks as you walk away from it.** The
    /// blob stands at the mass's own middle where the sprigs stood on a
    /// ring round it, so a blob the width of one sprig would lose the
    /// ring.
    #[test]
    fn a_far_crown_covers_what_the_clump_did() {
        for (n, tree) in crate::field::kinds().iter().enumerate() {
            let each = tree.kind.sprigs().max(1);
            let all = super::sprigs(tree);
            let blobs = super::far_crown_mesh(tree);
            let corners = super::blob_mesh().vertices.len();

            for (which, ((middle, _), clump)) in super::masses(tree)
                .into_iter()
                .zip(all.chunks(each))
                .enumerate()
            {
                // how far out this mass's own sprigs reach, across the
                // ground and up and down
                let (mut wide, mut tall) = (0.0_f32, 0.0_f32);

                for sprig in clump {
                    let off = sprig.at - middle;

                    wide = wide.max(vec2(off.x, off.z).length() + sprig.wide * 0.5);
                    tall = tall.max(off.y.abs() + sprig.tall * 0.5);
                }

                // and how far this mass's own blob reaches, read off the
                // mesh rather than off the number that built it
                let mine = &blobs.vertices[which * corners..(which + 1) * corners];
                let (mut out, mut up) = (0.0_f32, 0.0_f32);

                for one in mine {
                    let at = Vec3::from(one.position) - middle;

                    out = out.max(vec2(at.x, at.z).length());
                    up = up.max(at.y.abs());
                }

                assert!(
                    out >= wide * 0.98,
                    "kind {} mass {} reaches {} across where its clump reaches {}",
                    n,
                    which,
                    out,
                    wide
                );
                assert!(
                    up >= tall * 0.98,
                    "kind {} mass {} reaches {} up where its clump reaches {}",
                    n,
                    which,
                    up,
                    tall
                );
            }
        }
    }

    /// Spec 0140: the decks are named, lowest first, and each one hangs
    /// inside the air it is drawn in.
    #[test]
    fn the_decks_are_layers_of_the_air() {
        let mut under = 0.0_f32;

        for deck in super::DECKS.iter() {
            assert!(!deck.name.is_empty(), "a deck has no name");
            assert!(
                deck.up > under,
                "{} hangs at {} where the one under it is at {}",
                deck.name,
                deck.up,
                under
            );
            assert!(
                deck.up < super::air_up(),
                "{} hangs at {} where the air tops out at {}",
                deck.name,
                deck.up,
                super::air_up()
            );

            under = deck.up;
        }

        // and the air stops at the highest of them, per `air_stops_at`
        assert_eq!(super::decks_top_out(), under);

        // **And they differ by a factor and not by a margin.** What says
        // a deck's height from under it is how big its own features are
        // and how near the horizon it ends, both of which go by the
        // height: the first build put two of them at sixty and sixty-
        // eight, which meet the horizon two degrees apart and read as one
        // deck. See `DECK_UP`.
        for pair in super::DECKS.windows(2) {
            // a factor and a half, which is as much as `LAYERS` leaves
            // room for: three decks each a factor apart want a threefold
            // spread of height and the troposphere is seventy metres
            assert!(
                pair[1].up > pair[0].up * 1.6,
                "{} at {} and {} at {} are within half again",
                pair[0].name,
                pair[0].up,
                pair[1].name,
                pair[1].up
            );
        }

        // the one the sky had is still where it was, so what anybody has
        // stood under is unmoved
        assert!(
            super::DECKS.iter().any(|deck| deck.up == super::DECK_UP),
            "no deck hangs where the sky's only one did"
        );
    }

    /// Spec 0140: and even an overcast sky leaves a hole somewhere on the
    /// world.
    ///
    /// **Because a planet whose every cloud closes at once is Venus.**
    /// `Overhead::cover` is one number for the whole sky, which from the
    /// ground is the only weather there is; from a ring it closed the
    /// whole globe at the same moment.
    ///
    /// **And since spec 0143 it matters where the open sky is.** Six
    /// shells and three of them standing in what the ground brews is a
    /// world whose clear sky is over its dry ground rather than scattered
    /// through its weather. At the sky's own worst that is a sixteenth of
    /// the globe open and nearly all of it over land, where a world with
    /// no tie at all had a sixth of it open anywhere. The share came down
    /// and the claim got stronger: a lid over an ocean with its continents
    /// showing is not a gas giant, and a number alone could not tell the
    /// two apart.
    #[test]
    fn an_overcast_world_is_not_a_closed_one() {
        // every shell in the sky, per spec 0143, and not one a deck
        let shells: Vec<_> = super::shells()
            .map(|(deck, half)| {
                (
                    super::cuts_at(super::half_cover(deck, half, 1.5)),
                    super::shell_clouds(0x5704, deck, half),
                )
            })
            .collect();
        // walked at a size of its own rather than at any picture's, the
        // halves being drawn at two sizes
        let (wide, tall) = (super::SHELL_WIDE / 4, super::SHELL_TALL / 4);
        let all = (wide * tall) as usize;
        let (mut open, mut shut, mut ashore) = (0.0_f32, 0.0_f32, 0.0_f32);

        for row in 0..tall {
            for column in 0..wide {
                // what is left clear through all of them, which is the
                // product of what each leaves
                let mut left = 1.0_f32;

                for (cut, picture) in &shells {
                    let level = &picture.levels[0];
                    let x = (column * level.width / wide).min(level.width - 1);
                    let y = (row * level.height / tall).min(level.height - 1);
                    let at = (y * level.width + x) as usize;
                    let field = level.pixels[at * 4 + 3] as f32 / 255.0;

                    left *= 1.0 - ((field - cut.at) / cut.over.max(1e-6)).clamp(0.0, 1.0);
                }

                if left > 0.85 {
                    open += 1.0;

                    // and where that open sky stands, which is the half
                    // of this a share cannot say
                    let down = (row as f32 + 0.5) / tall as f32 * std::f32::consts::PI;
                    let round = (column as f32 + 0.5) / wide as f32 * std::f32::consts::TAU;
                    let way = vec3(
                        down.sin() * round.cos(),
                        down.cos(),
                        down.sin() * round.sin(),
                    );

                    if crate::land::at(way) != crate::land::Kind::Ocean {
                        ashore += 1.0;
                    }
                }
                if left < 0.05 {
                    shut += 1.0;
                }
            }
        }

        let ashore = ashore / open.max(1.0);
        let (open, shut) = (open / all as f32, shut / all as f32);

        assert!(
            open > 0.04,
            "an overcast world is {} open, which is a gas giant",
            open
        );
        // **And open over its ground.** A third of this world is not
        // ocean, so clear sky falling there two times in three is the tie
        // holding at the one cover where it is hardest to see. Measured:
        // 68% of the open sky stands over land with the tie in, and 49%
        // with every deck's `brewed` set to nought, which is the share
        // that falls there by the area alone.
        assert!(
            ashore > 0.6,
            "{:.0}% of what is open at the worst stands over the sea",
            (1.0 - ashore) * 100.0
        );
        // and it is still an overcast: a good share of the world under
        // cloud it cannot see through
        assert!(
            shut > 0.25,
            "an overcast world is {} shut, which is a fair day",
            shut
        );
    }

    /// Spec 0140: and a weather does not arrive on every deck at once.
    ///
    /// **Or the sky is one weather drawn three times.** The turn takes a
    /// whole day, per `TURNS_OVER`, so three decks reading it at the same
    /// instant thicken and clear together however different their cloud
    /// is. Jake: *clouds don't naturally all form at the same time*.
    #[test]
    fn the_decks_do_not_all_turn_at_once() {
        let mut lags: Vec<f32> = super::DECKS.iter().map(|deck| deck.lags).collect();

        // the one the sky already had turns on the hour it always did
        let one = super::DECKS
            .iter()
            .find(|deck| deck.up == super::DECK_UP)
            .expect("the sky's own deck");

        assert_eq!(one.lags, 0.0);

        // and the high one is ahead of the weather where the low one is
        // behind it, which is the order a front arrives in
        assert!(
            super::DECKS[0].lags > 0.0 && super::DECKS[super::DECKS.len() - 1].lags < 0.0,
            "the sheet lags {} and the wisp {}",
            super::DECKS[0].lags,
            super::DECKS[super::DECKS.len() - 1].lags
        );

        lags.sort_by(f32::total_cmp);
        lags.dedup();
        assert_eq!(lags.len(), super::DECKS.len(), "two decks share an hour");

        // and what that comes to: somewhere in a turn the three are at
        // different places in it
        let apart = (0..40)
            .map(|step| {
                let since = step as f32 / 40.0 * super::day();
                let through: Vec<f32> = super::DECKS
                    .iter()
                    .map(|deck| super::turning(since - deck.lags * super::day()))
                    .collect();

                through.iter().cloned().fold(0.0_f32, f32::max)
                    - through.iter().cloned().fold(1.0_f32, f32::min)
            })
            .fold(0.0_f32, f32::max);

        assert!(
            apart > 0.25,
            "the furthest apart the decks get in a turn is {}",
            apart
        );
    }

    /// Spec 0140: and the three of them divide the sky's cover rather
    /// than each taking it.
    ///
    /// **Or the sky has three weathers in it.** Each deck used to read
    /// the weather with a floor and a scale of its own, which on a fair
    /// day came to nine tenths of the sky covered where the weather said
    /// six: from under that is a busier sky and from over it, with two
    /// decks between you and the ground, it is a sheet of white laid on
    /// the field.
    #[test]
    fn the_decks_divide_the_sky_s_cover() {
        let all: f32 = super::DECKS.iter().map(|deck| deck.share).sum();

        assert!(
            (all - 1.0).abs() < 1e-5,
            "the decks take {} of the sky between them",
            all
        );

        // **Up to where the ceilings bite and no further.** No deck
        // takes more than its own `most`, so the three stop adding up
        // somewhere above 0.99: that is the point of the ceilings and
        // not a hole in the division. See `Deck::most`.
        for step in 0..=19 {
            let cover = step as f32 / 20.0;
            // what each shell leaves clear, multiplied, which is what is
            // clear through all of them. Spec 0143: a deck's share splits
            // between its two halves, and the product is what holds that
            // the split costs the sky nothing.
            let clear: f32 = super::shells()
                .map(|(deck, half)| 1.0 - super::half_cover(deck, half, cover))
                .product();

            assert!(
                (1.0 - clear - cover).abs() < 1e-4,
                "at a cover of {} the decks come to {}",
                cover,
                1.0 - clear
            );
        }

        // and at the worst weather every deck is at its own ceiling,
        // which is what leaves a hole in the world. Measured over a
        // deck's two halves, since `most` is what the deck may close and
        // spec 0143 divides it between them.
        for deck in super::DECKS.iter() {
            let took: f32 = 1.0
                - super::HALVES
                    .iter()
                    .map(|&half| 1.0 - super::half_cover(deck, half, 1.5))
                    .product::<f32>();

            assert!(
                (took - deck.most).abs() < 1e-5,
                "{} takes {} of the sky at an overcast, where its most is {}",
                deck.name,
                took,
                deck.most
            );
            assert!(deck.most < 1.0, "{} may close the whole world", deck.name);
        }
    }

    /// Spec 0140: and no two of them are the same sky.
    ///
    /// **Which is the whole of what a kind is.** Three decks reading one
    /// field the same way are one picture at three heights, which is a
    /// busier sky and not a deeper one.
    #[test]
    fn no_two_kinds_of_cloud_are_one_sky() {
        let seed = 0x5704;
        let ways: Vec<Vec3> = (0..256)
            .map(|n| {
                let up = 1.0 - (2.0 * n as f32 + 1.0) / 256.0;
                let out = (1.0 - up * up).max(0.0).sqrt();
                let round = n as f32 * 2.399_963_2;

                vec3(round.cos() * out, up, round.sin() * out)
            })
            .collect();
        let plain = super::half_seed(seed, super::plain(), super::Half::Turns);
        let onto = super::deck_spans(
            plain,
            super::plain(),
            super::half_brewed(super::plain(), super::Half::Turns),
        );
        let shells: Vec<_> = super::shells().collect();
        let fields: Vec<Vec<f32>> = shells
            .iter()
            .map(|(deck, half)| {
                let own = super::half_seed(seed, deck, *half);
                let brewed = super::half_brewed(deck, *half);
                let mine = super::deck_spans(own, deck, brewed);

                ways.iter()
                    .map(|way| {
                        super::stretched(super::deck_field(own, *way, deck, brewed), mine, onto)
                    })
                    .collect()
            })
            .collect();

        for (n, (deck, half)) in shells.iter().enumerate() {
            for (m, (other, _)) in shells.iter().enumerate().skip(n + 1) {
                let apart = fields[n]
                    .iter()
                    .zip(&fields[m])
                    .map(|(one, two)| (one - two).abs())
                    .sum::<f32>()
                    / ways.len() as f32;

                assert!(
                    apart > 0.05,
                    "{} and {} differ by {} over the whole ball",
                    deck.name,
                    other.name,
                    apart
                );
            }

            // and each is stretched onto the same range, so one cut
            // serves every shell in the sky
            let span = super::deck_spans(
                super::half_seed(seed, deck, *half),
                deck,
                super::half_brewed(deck, *half),
            );
            let low = super::stretched(span.0, span, onto);
            let high = super::stretched(span.1, span, onto);

            assert!(
                (low - onto.0).abs() < 1e-3 && (high - onto.1).abs() < 1e-3,
                "{} spans {} to {} where the field spans {:?}",
                deck.name,
                low,
                high,
                onto
            );
        }
    }

    /// Spec 0142 and spec 0143: the whole sky carries several times the
    /// cloud over water that it carries over desert.
    ///
    /// **This is what Jake asked for**, from a ring: *there's very little
    /// water so how could there be clouds.* Spec 0142 held this of the
    /// lowest deck alone, which left a desert clear of the sheet and as
    /// overcast as anywhere in the two layers above it. Spec 0143 gives
    /// every deck a standing half, so the claim is about the sky.
    ///
    /// Measured through all six shells at the weather's own fair cover,
    /// the way `an_overcast_world_is_not_a_closed_one` measures what is
    /// left clear: the product of what each shell leaves.
    ///
    /// A band and not a number, because what is held is that the sea
    /// decides the sky and the desert mostly clears it. Several times is a
    /// world with a reason in its weather; thirty times is a coastline
    /// printed on the sky.
    #[test]
    fn the_sea_carries_the_cloud_and_the_desert_does_not() {
        let sky = 0x5704;
        let plain = super::half_seed(sky, super::plain(), super::Half::Turns);
        let onto = super::deck_spans(
            plain,
            super::plain(),
            super::half_brewed(super::plain(), super::Half::Turns),
        );
        let weather = super::weather_spans(plain);

        let shells: Vec<_> = super::shells()
            .map(|(deck, half)| {
                let seed = super::half_seed(sky, deck, half);
                let brewed = super::half_brewed(deck, half);

                (
                    deck,
                    seed,
                    brewed,
                    super::deck_spans(seed, deck, brewed),
                    super::cuts_at(super::half_cover(deck, half, 1.5)),
                )
            })
            .collect();

        let (mut sea, mut seas) = (0.0f32, 0.0f32);
        let (mut dry, mut drys) = (0.0f32, 0.0f32);
        // and the sheet on its own, which is the shell that reads the
        // coastline itself
        let (mut sheet_sea, mut sheet_dry) = (0.0f32, 0.0f32);

        for n in 0..6000 {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / 6000.0;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * 2.399_963_2;
            let way = vec3(round.cos() * out, up, round.sin() * out);
            let over = (1.0 - up.clamp(-1.0, 1.0).acos() / std::f32::consts::FRAC_PI_2).max(0.0);

            let mut left = 1.0f32;
            let mut sheet = 0.0f32;

            for (n, (deck, seed, brewed, mine, cut)) in shells.iter().enumerate() {
                let cloud =
                    super::stretched(super::deck_field(*seed, way, deck, *brewed), *mine, onto)
                        + super::where_the_weather_is(plain, way, weather);
                let field =
                    (cloud + over * super::OVERHEAD_LIFT / super::RAMP_OVER) / super::FIELD_TOPS;

                let on = ((field - cut.at) / cut.over.max(1e-6)).clamp(0.0, 1.0);

                left *= 1.0 - on;

                // the first shell of the first deck, which is the sheet
                // standing in what the sea brews
                if n == 0 {
                    sheet = on;
                }
            }

            // **Lidded and not merely clouded.** What hides a continent
            // from a ring is cloud you cannot see through, and thin cloud
            // over a desert is still a desert you can see. Counting any
            // cloud at all puts the sea at 55% against the desert's 34%,
            // which is a real difference reported as nearly none.
            let on = f32::from(left < 0.30);

            match crate::land::at(way) {
                crate::land::Kind::Ocean => {
                    sea += on;
                    sheet_sea += sheet;
                    seas += 1.0;
                }
                crate::land::Kind::Desert => {
                    dry += on;
                    sheet_dry += sheet;
                    drys += 1.0;
                }
                _ => {}
            }
        }

        let sea = sea / seas.max(1.0);
        let dry = dry / drys.max(1.0);
        let sheet_sea = sheet_sea / seas.max(1.0);
        let sheet_dry = sheet_dry / drys.max(1.0);

        // **The sheet's own tie is the strong one.** It reads the coastline
        // itself, so what it carries over the sea against what it carries
        // over a desert is the tie at its tightest: 60% against 22%.
        //
        // **What stops it being tighter is the weather's own swing**, and
        // not the tie. `SYSTEMS` moves a deck's field by four fifths
        // either way where the field itself spans about half that after
        // stretching, so where the weather is thick it carries a desert
        // over the cut whatever the ground says. Measured by taking
        // `SYSTEMS` from 1.6 to 0.5: the whole sky's ratio went 1.50 to
        // 2.7 and the sheet's with it. It is left alone because lowering
        // it thins the sky everywhere rather than redistributing it, and
        // because it is a number Jake set by eye against a complaint of
        // his own.
        assert!(
            sheet_sea / sheet_dry.max(1e-4) > 2.5,
            "the sheet is {:.0}% over the sea and {:.0}% over the desert",
            sheet_sea * 100.0,
            sheet_dry * 100.0
        );

        // **And the whole sky's is the loose one, on purpose.** The decks
        // above the sheet read the ground broadly, so their cloud crosses
        // a coastline rather than stopping at it, which is what a broad
        // reading means and what high cloud does. Measured, that takes the
        // whole sky's ratio from 1.73 down to 1.50 while the sheet's own
        // goes the other way. A planet whose every layer stopped at the
        // shore would be a planet with one layer.
        assert!(
            (1.3..=10.0).contains(&(sea / dry.max(1e-4))),
            "the sea is {:.0}% covered and the desert {:.0}%",
            sea * 100.0,
            dry * 100.0
        );
    }

    /// Spec 0140: and they cross rather than keeping station, faster the
    /// higher they stand.
    ///
    /// **Which is the half a height cannot give.** Three shells turning
    /// as one are one shell with gaps in it however far apart they hang.
    ///
    /// **Except the one the ground decides**, per spec 0142: what the sea
    /// brews stands over the sea or it is not what the sea brews. So the
    /// decks that carry weather cross, and a deck that stands still has to
    /// be a deck that is standing somewhere.
    #[test]
    fn the_decks_cross_rather_than_keeping_station() {
        let mut was = 0.0_f32;

        for deck in super::DECKS.iter() {
            if deck.turns == 0.0 {
                assert!(
                    deck.brewed > 0.5,
                    "{} stands still and is not the ground's own cloud",
                    deck.name
                );

                continue;
            }

            assert!(
                deck.turns > was,
                "{} turns at {} where the one under it turns at {}",
                deck.name,
                deck.turns,
                was
            );

            was = deck.turns;
        }

        // and the rate is the one the sky had, at the deck that was the sky
        let one = super::DECKS
            .iter()
            .find(|deck| deck.up == super::DECK_UP)
            .expect("the sky's own deck");

        assert_eq!(one.turns, 1.0);
        assert_eq!(
            super::shell_turn(10.0, one.turns),
            super::shell_turn(10.0, 1.0)
        );
    }

    /// Spec 0137: the air is layers, named and in order, and what it has
    /// of itself at a height is one curve with no step anywhere in it.
    ///
    /// **The second half is what stops it being a target.** A thickness a
    /// layer painted four rings round the planet, because every boundary
    /// was a step: each layer began at its own share and ended at nothing.
    /// So this walks every shell from the ground up, across every
    /// boundary, and asks that each lends less than the one under it and
    /// not much less.
    ///
    /// **A twelfth of the column, which is a tenth of what a boundary
    /// cost.** The old build stepped by a whole layer's thickness at three
    /// heights, and the largest of those was two thirds of the column. Put
    /// the thickness back on a layer and this fails at the first boundary.
    #[test]
    fn the_air_is_layers_with_no_step_between_them() {
        let mut over = f32::INFINITY;

        for (n, layer) in super::LAYERS.iter().enumerate() {
            assert!(!layer.name.is_empty(), "layer {} has no name", n);
            assert!(
                layer.top < over,
                "{} tops out at {} where the one over it is at {}",
                layer.name,
                layer.top,
                over
            );
            assert!(
                super::tops_at(n) > super::starts_at(n),
                "{} tops out at {} of the column and starts at {}",
                layer.name,
                super::tops_at(n),
                super::starts_at(n)
            );

            over = layer.top;
        }

        // the column, walked the way the engine walks it: straight up, in
        // the same number of steps its own integral takes
        let steps = blitzkit::lighting::AIR_STEPS;
        let step = super::air_up() / steps as f32;
        let column: f32 = (0..steps)
            .map(|n| super::thick((n as f32 + 0.5) / steps as f32) * step)
            .sum();
        let most = column / 12.0;
        // what a colour may move by between two neighbouring texels of the
        // picture: the steepest a layer runs its own tint, over the band
        // between them. A boundary that stepped would move it by a whole
        // layer's span at once, which is what this catches.
        let band = 1.0 / super::AIR_ROW as f32;
        let hue = super::LAYERS
            .iter()
            .enumerate()
            .flat_map(|(n, layer)| {
                let deep = super::tops_at(n) - super::starts_at(n);
                let under = super::LAYERS
                    .get(n + 1)
                    .map(|low| low.tint)
                    .unwrap_or(layer.tint);

                (0..3).map(move |channel| (layer.tint[channel] - under[channel]).abs() / deep)
            })
            .fold(0.0_f32, f32::max)
            * band
            * 1.05;

        for n in 1..super::AIR_ROW {
            let (was, is) = (
                (n as f32 - 0.5) / super::AIR_ROW as f32,
                (n as f32 + 0.5) / super::AIR_ROW as f32,
            );
            let (low, high) = (super::thick(was) * step, super::thick(is) * step);

            assert!(
                high <= low + 1e-9,
                "the air thickens from {} to {} between {} and {} of the way up",
                low,
                high,
                was,
                is
            );
            assert!(
                low - high < most,
                "the air drops by {} at {} of the way up, where a twelfth of the column is {}",
                low - high,
                is,
                most
            );

            let (was, is) = (super::tints(was), super::tints(is));

            for channel in 0..3 {
                assert!(
                    (is[channel] - was[channel]).abs() < hue,
                    "the colour moves by {} at texel {}, where one is worth {}",
                    (is[channel] - was[channel]).abs(),
                    n,
                    hue
                );
            }
        }

        // and the picture it is written into can carry it: eight bits
        // against air this thin is what rounded the first build's column
        // away to a handful of steps
        let wrote = (super::thick(0.5) * super::gain() * 255.0) as u8;

        assert!(
            wrote > 32,
            "the air halfway up writes {} of the picture's 255",
            wrote
        );

        // and there is next to nothing of it left at the top, so that it
        // has no edge against the stars
        let top = super::thick(1.0 - 0.5 / super::AIR_ROW as f32) * step;

        assert!(
            top < column / 1000.0,
            "the air still lends {} at its own top, where the column is {}",
            top,
            column
        );

        // the lowest layer is the one the cloud is in, which is what makes
        // the cloud weather rather than a ring round a planet
        let lowest = super::LAYERS.last().expect("the air has a layer");

        assert!(
            super::DECK_UP < lowest.top,
            "the cloud is at {} and the {} tops out at {}",
            super::DECK_UP,
            lowest.name,
            lowest.top
        );
        // and the air's own top is the outermost's, said once
        assert_eq!(super::air_up(), super::LAYERS[0].top);
    }

    /// Spec 0137 on the engine's spec 0122: the air is one sphere at its
    /// own top, with one side, and the eye is never inside it.
    ///
    /// **One, where this held thirty-six.** The count is the whole of what
    /// the engine's spec 0122 took out, so a test that only said the
    /// shells were inside the air would pass a stack coming back.
    ///
    /// **And one side, where every shell had two.** A fragment returns the
    /// whole column, so two sides lay it down twice.
    #[test]
    fn the_air_is_one_sphere_at_its_own_top() {
        let top = crate::world::radius() + super::air_up();
        let mesh = super::air_mesh(top);

        for one in mesh.vertices.iter() {
            let out = Vec3::from(one.position).length();

            assert!(
                (out - top).abs() < 1e-2,
                "the air's surface stands {} out where its top is {}",
                out,
                top
            );
        }

        let plain =
            blitzkit::mesh::MeshData::surface(super::AIR_ROUND, super::AIR_RINGS, |_, _| {
                Vec3::ZERO
            });

        assert_eq!(
            mesh.indices.len(),
            plain.indices.len(),
            "the air has {} indices where one side of a sphere has {}",
            mesh.indices.len(),
            plain.indices.len()
        );

        // and the near face is the one there is, which holds only because
        // the air is never drawn from inside
        assert_eq!(
            super::aloft(crate::world::placed(vec3(0.0, super::air_up(), 0.0))),
            0.0,
            "the air is drawn from the height of its own surface"
        );

        // **And its column stops at the cloud deck**, so that the share
        // of it laid on the cloud is the share that is in front of the
        // cloud. See `air_stops_at`.
        assert!(
            (super::air_stops_at() - super::decks_top_out() / super::air_up()).abs() < 1e-6,
            "the air stops at {} where the highest deck is at {} of {}",
            super::air_stops_at(),
            super::decks_top_out(),
            super::air_up()
        );
        assert!(
            super::air_stops_at() > 0.0 && super::air_stops_at() < 1.0,
            "the air stops at {}, which is not inside it",
            super::air_stops_at()
        );
    }

    /// Spec 0137: you are in the air on the ground and out of it from the
    /// air, and on a flat world you are always in it.
    #[test]
    fn the_air_runs_out_as_you_climb() {
        let ground = crate::world::placed(vec3(0.0, crate::EYE, 0.0));
        let high = vec3(0.0, super::OUT_AT, 0.0);

        assert_eq!(
            super::aloft(ground),
            0.0,
            "the ground is not out of the air"
        );

        if crate::world::round() {
            assert_eq!(
                super::aloft(high),
                1.0,
                "the height the air runs out at is not out of the air"
            );
        } else {
            assert_eq!(
                super::aloft(high),
                0.0,
                "a flat world has no air to climb out of"
            );
        }
    }

    /// Spec 0136: the dome and the picture on it read the same sky.
    ///
    /// **Two places asking one question from either end.** `dome_mesh`
    /// turns a direction into a radius on the picture and `clouds` turns a
    /// radius back into a direction, to know what weather to paint. A
    /// picture whose heaviest cloud sat at the wrong ring is how that goes
    /// wrong, and it goes wrong quietly.
    #[test]
    fn the_picture_and_the_dome_read_the_same_sky() {
        for step in 0..=40 {
            let down = step as f32 / 40.0 * std::f32::consts::PI;
            let back = super::down_at(super::disc_at(down));

            assert!(
                (back - down).abs() < 1e-4,
                "{:.3} radians down lands at {} and reads back as {:.3}",
                down,
                super::disc_at(down),
                back
            );
        }

        // and the two ends of it are the picture's own edges
        for (down, out, what) in [
            (0.0f32, 0.0f32, "straight up"),
            (std::f32::consts::PI, 0.5, "straight down"),
        ] {
            assert!(
                (super::disc_at(down) - out).abs() < 1e-6,
                "{} is at {} and not at {}",
                what,
                super::disc_at(down),
                out
            );
        }
    }
}

#[cfg(test)]
mod look {
    /// Writes the made pictures out so somebody can look at them.
    ///
    /// Ignored, so it runs only when asked. A cutout texture is the one kind
    /// of thing in this repo whose fault you cannot see in the room: a spray
    /// that came out as nine pixels in a corner draws a tree that is simply
    /// thin, and you go looking at the crown.
    #[test]
    #[ignore]
    fn write_the_made_pictures() {
        for (name, made) in [
            ("granite", super::granite(0x51A7)),
            ("needles", super::needles(0x5A2F)),
            ("needles-2", super::needles(0x11C7)),
            ("broadleaf", super::broadleaf(0x7B12)),
            ("broadleaf-2", super::broadleaf(0x2E95)),
        ] {
            let (wide, tall) = (made.width(), made.height());
            let mut out = format!("P6\n{} {}\n255\n", wide, tall).into_bytes();

            for texel in made.levels[0].pixels.chunks(4) {
                // on a grey ground, so nothing is where the picture is clear
                let (r, g, b, a) = (texel[0], texel[1], texel[2], texel[3] as f32 / 255.0);

                for (c, under) in [r, g, b].iter().zip([90u8, 90, 110]) {
                    out.push((*c as f32 * a + under as f32 * (1.0 - a)) as u8);
                }
            }

            let to = std::env::temp_dir().join(format!("{}.ppm", name));
            std::fs::write(&to, out).unwrap();
            eprintln!("WROTE {}", to.display());
        }
    }
}
