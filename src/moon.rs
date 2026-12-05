//! The moon over the garden: where it stands, how big it is drawn, which way
//! it faces, and what is written on it. Spec 0065.
//!
//! **It is not in a room.** `Room::out_of_doors` is what draws it, so it hangs
//! over the garden, the field, the bridge and Valhalla's doorstep all at once
//! and over nothing with a lid on it. There is no wall to hang it on and
//! nothing in the plan says where it is.
//!
//! **The face is worked out rather than painted**, the way the carpet, the
//! wood grain and the night under Valhalla's ridge are. Highlands with a
//! saturated crater field on them, the near side's real seas flooded over
//! that, then what fell afterwards, then the ray systems. What it costs is
//! one bake at load, and what it buys is a body rather than a disc.
//!
//! Three things here are lies, and each one is here because the truth is
//! worse to look at. They are written up where they are told: `SUN_OFF`,
//! `EARTHSHINE` and `turned`.

use std::f32::consts::{PI, TAU};

use glam::{vec3, Quat, Vec3, Vec4};

use crate::sky::smoothstep;

/// How far off it hangs, as a share of what the camera sees there.
///
/// **A share and not a number, since spec 0099.** It was 230, chosen as
/// further than anything in the field and well inside `field::SEES`. But
/// `field::sees` grows with the room you are standing in: out on the bridge
/// it is 682 rather than 420, and the horizon forms that stand at
/// `field::HORIZON_OUT` of it go to 239, which is past a moon at 230. The
/// moon was in front of the hills out there and nobody had looked.
///
/// Everything hung off the eye now takes a share of the same number, so the
/// order holds wherever you stand: the horizon at 0.35, the cloud deck from
/// `sky::DECK_OUT`, the bodies here, and a backdrop at `BEHIND_IT_ALL`,
/// which is 0.9. `garden::tests::the_sky_is_layered_in_order` holds it,
/// measured off the deck's own vertices.
///
/// Eight tenths: far enough that the deck's furthest corner is well inside
/// it, near enough that the far limb at 0.94 is inside the far plane.
pub const OUT: f32 = 0.80;

/// And where that comes to, for a view from `at`.
pub fn off(at: Vec3) -> f32 {
    crate::field::sees(at) * OUT
}

/// How wide it is drawn, as an angle across the sky.
///
/// **An angle and not a width, since spec 0099**, because `off` moves with
/// where you are standing and a width in metres at one distance is a
/// different moon at another. Measured back off the 80 metres at 230 this
/// had always been, so nothing about the moon changed when the shell did.
///
/// What follows was written of that 80 and is all about the angle anyway:
///
/// **Measured rather than chosen.** A moon 16 wide at 230 is four degrees
/// across, which came to 43 pixels in a 900 by 720 frame, and at 43 pixels not
/// one crater on it reads: the seas are the whole of what is visible. Craters
/// start reading at about 180 pixels and the terminator at about 90. Eighty
/// metres is 20 degrees across and comes to 188, which is the bottom of where
/// craters read, and it is the number to change if the moon is ever the point
/// of a room rather than what is over one.
///
/// Still a lie about the size, as the 16 was. The real one is half a degree.
pub const ACROSS: f32 = 19.74;

/// What that comes to in metres, at a given distance.
pub fn wide(off: f32) -> f32 {
    2.0 * off * (ACROSS.to_radians() * 0.5).tan()
}

/// Which way the near side looks before it is turned.
///
/// `dir` puts `u` of nought on the positive x axis, so that is the middle of
/// the face and everything else here is measured from it.
pub const FACE: Vec3 = Vec3::X;

/// Where it stands: the sun's own place turned half a day, with a lean of its
/// own so the two do not run the same line across the sky.
///
/// Jake: throw a moon in there too.
///
/// **This is the way out of the world's middle, and not the way you see
/// it.** Spec 0175. On the flat world there is no middle and the two are
/// one answer; on the ball they are as far apart as the planet's own
/// angular radius from the ring, which is 24.8 degrees at [`ORBIT`].
/// Anything aiming a camera, or asking how high the moon is from
/// somewhere, wants [`seen_from`]. This is for the ring itself.
pub fn at(since: f32) -> Vec3 {
    crate::orbit::way(&ring(), since)
}

/// How far the ring leans off the plane through the poles, and where on it
/// the moon starts.
///
/// **Both read off the path it already had**, so that giving the moon a
/// place to be moved nothing about where it is in the sky. It was
/// `vec3(cos, sin, -0.34)` turned by `hour * TAU + PI`, which is this.
pub const FLAT_LEAN: f32 = -0.34;
pub const FROM: f32 = 0.5;

/// And how far it leans on a world that has a middle. Spec 0138.
///
/// **Past the planet's own angular radius from the ring**, which is 24.8
/// degrees at [`ORBIT`], so the moon passes over or under the planet's
/// shadow rather than through it. That is the whole of why eclipses are
/// rare on any world and it is the only thing that keeps this moon lit:
/// anti-sun at this distance is the middle of the shadow, and the ring it
/// had cleared it by six degrees, which is to say not at all. Thirteen per
/// cent of every month was an eclipse, and because the moon is anti-sun
/// when it is full, the eclipsed nights were the ones worth standing out
/// in.
///
/// **What it gives up is a full moon**, the roundest this comes to being a
/// thirty degree gibbous. That is a gain: spec 0065 says a full moon is a
/// flat disc at which no crater on it casts a shadow, which is why the
/// real one looks pasted on, and `SUN_OFF` is the lie that bought a
/// terminator back. There is always one now, and it is where the geometry
/// puts it.
///
/// `tests::a_month_takes_it_through_its_phases` holds the clearance.
pub const LEAN: f32 = -0.9;

/// Which of the two the ring uses.
///
/// **A flat world's moon is a direction and a round one's is a body.** Its
/// lean and its lap are the ring's, and a world with no middle has no ring:
/// what it has is the path `at` always drew, which every blessed picture of
/// it was taken against. So the two numbers that moved are the two the
/// planet's shadow moved, and neither reaches the plane.
pub fn lean() -> f32 {
    if crate::world::round() {
        LEAN
    } else {
        FLAT_LEAN
    }
}

/// How many days a whole cycle of the phases takes. Spec 0138.
///
/// **The moon sat exactly opposite the sun and could not do otherwise.** It
/// lapped once a day, which is the sun's own rate, half a lap behind, so
/// the angle between them never changed: a full moon every night for ever.
/// Spec 0065 says so in as many words and `SUN_OFF` is the lie it bought,
/// a sun put sixty degrees off where it is so that the face has a
/// terminator on it at all.
///
/// Given light of its own that arrangement is worse than flat: anti-sun at
/// that distance is the middle of the planet's own shadow, so the moon is
/// eclipsed at every hour of every day. Measured, before anything was
/// built on it.
///
/// **This world does not turn, so the phases come from the lap.** On Earth
/// the moon rises daily because the ground under you turns, and its own
/// orbit takes a month. Here the sun goes round a world that stands still,
/// so the moon's rising is its own lap and nothing else: it has to lap
/// about once a day or it would hang in the sky for days at a time. What
/// makes the phases is the little it laps *slower* than the sun.
///
/// **And a lap a day is the honest number for this moon anyway.** Jake,
/// asked whether the sun should be the middle of it: nothing you can see
/// tells the two apart, the engine's light having a direction and no
/// place, and a body at 2.4 planet radii is a fast one. Kepler puts
/// something that close round in hours rather than a month, so what was
/// wrong was never the rate. It was that the rate was the sun's exactly.
///
/// Twenty-nine and a half, which is the real synodic month, and it is the
/// number a watcher sees rather than the orbit underneath it. At
/// `sky::DAY` that is a cycle every ten minutes, and a moon up tonight
/// rises about fifty minutes later tomorrow.
///
/// **A flat world keeps its full moon**, per [`lean`].
pub const MONTH: f32 = 29.53;

/// And how long one lap takes, in days, which is the thing the ring wants.
///
/// **Worked out from [`MONTH`] rather than written beside it.** The two are
/// one fact asked from either end: the phase cycle is how long the moon
/// takes to lose a whole lap against the sun, so a lap is
/// `MONTH / (MONTH - 1)` and the pair cannot drift apart.
pub fn laps() -> f32 {
    if !crate::world::round() {
        return 1.0;
    }

    MONTH / (MONTH - 1.0)
}

/// How far out it goes, from [`crate::world::middle`].
///
/// **Clear of the air with room to spare.** Spec 0137's atmosphere tops out
/// at `sky::air_up` over the ground, which is 168 on a world 318 through,
/// and a moon skimming that is drawn through every shell of it. This puts
/// its near limb 365 over the ground, which is more than twice the air's own
/// height, and leaves it near enough that one lap is something you watch
/// happen rather than something you infer.
///
/// **It is not a free number**, the ball growing with it: the radius is
/// worked out from [`ACROSS`] at the zenith, so pushing the ring out pushes
/// the limb out by only the five sixths of it that the growing ball does not
/// eat. `tests::the_moon_orbits_outside_the_air` holds the clearance.
///
/// What it costs is the far plane, which has to reach it: see [`needs`].
pub const ORBIT: f32 = 760.0;

/// How far out it actually rides on this world. Spec 0149.
///
/// **[`ORBIT`] is metres on the arcade's own world**, which is where it was
/// chosen, and spec 0148 made every other height in the sky a share of the
/// radius. Left alone, a world 213 kilometres across has its moon 760 metres
/// up, which is inside its own troposphere.
///
/// Scaled, the moon keeps its place relative to the world it goes round, and
/// [`ball`] follows it without being told: what that reads is the angular
/// size [`ACROSS`] at whatever distance this is, so the moon is the same
/// size in the sky of any world.
pub fn orbit() -> f32 {
    crate::world::scaled(ORBIT)
}

/// The ring it rides. Spec 0138.
pub fn ring() -> crate::orbit::Orbit {
    crate::orbit::Orbit {
        high: orbit(),
        lean: lean(),
        laps: laps(),
        from: FROM,
    }
}

/// Where it actually is.
pub fn stands_at(since: f32) -> Vec3 {
    crate::orbit::rides(&ring(), since)
}

/// How big the ball is.
///
/// **Worked out from [`ACROSS`] and not chosen.** The one thing this spec
/// must not change is the moon over the garden, which is the only place
/// anybody has ever looked at it from. So the radius is whatever makes it
/// `ACROSS` wide at the zenith from the arcade, and every other size it
/// takes follows from where it is.
pub fn ball() -> f32 {
    wide(orbit() - (crate::world::radius() + crate::EYE)) * 0.5
}

/// Which way it lies from `eye`.
///
/// **The real direction on the ball**, since the moon is somewhere now and
/// the line to it is not the line from the middle. Off the flat world it is
/// the ring's own direction, which is all a world with no middle can say.
///
/// **And the one to aim anything by.** Spec 0175: the drawing has used this
/// since spec 0138 and the clip's one look at the moon went on using
/// [`at`], so on the ball the camera turned to a point 24.8 degrees over a
/// moon that was sitting on the horizon. The frame showed the building.
pub fn seen_from(since: f32, eye: Vec3) -> Vec3 {
    if !crate::world::round() {
        return at(since);
    }

    (stands_at(since) - eye).normalize_or(at(since))
}

/// How far below the horizon the moon's own light is gone, and over how much
/// of a drop it goes.
///
/// **A moon has to set behind something, not fade in mid-air.** This put it
/// out at a height of 0.14, which is eight degrees up, and the field's
/// horizon stands about five, so it died just short of the hills every night.
/// Jake, 2026-11-12: it sort of melted into the background hills instead of
/// setting behind them.
///
/// It keeps its light now until its middle is just under the horizon, and the
/// hills and the ground do the hiding, which is what they are there for. It
/// is out by the time the whole disc is under: the ground's own far edge sits
/// half a degree below the horizon from eye height, and a moon `WIDE` across
/// at `OFF` is ten degrees of radius, so this is well past where anything
/// could show under the land.
pub const SETS_AT: f32 = -0.05;
pub const SETS_OVER: f32 = 0.20;

/// Where in its own fall the moon's light goes, as its height over the
/// horizon: full while it is above the first and out by the second.
///
/// **The other half of why it melted.** `at` hangs the moon opposite the sun,
/// so the moon is low exactly when the sun is near the horizon and a moonset
/// here is always a twilight. This was a straight ramp across the sun's whole
/// range and squared, which left the moon at a quarter of its light at the
/// moment it reached the hills, against a sky that is still bright. Fixing
/// the height alone would have moved the melt down rather than stopped it.
///
/// It holds its light until the sun is properly climbing and is gone by the
/// time the day is up, which is also what a full moon does at dawn.
///
/// **It was written as the sun's height and is the moon's own, since spec
/// 0136.** Those were one number all along: `at` hangs the moon opposite the
/// sun, so `sun_up` is this height times the lean's own length and negated,
/// exactly, every hour of every day. The pair below is `-0.05` and `0.25` of
/// the sun put through that, and the flat sky does not know the difference.
///
/// Written in the sun's terms it could not survive the horizon moving. Jake,
/// 2026-11-30: the sun goes beneath the horizon but the moon just
/// disappears. It was out at a sun 0.25 up, and flying at forty metres that
/// left it fourteen degrees over the land with a whole descent still to
/// make.
///
/// So the moon has two fades and they ride the same number: this one, which
/// is the sky taking it, and `SETS_AT` above, which is the land. They are
/// near enough to look like one and they are not quite the same ramp, so
/// both stay and the flat pictures are what says they are unmoved.
pub const DAWNS_FROM: f32 = 0.047_338_6;
pub const DAWNS_OUT: f32 = -0.236_693_2;

/// How much of it there is to see: all of it while it is up, and gone by the
/// time it is under the land.
///
/// Read off the moon's own height rather than the sun's, so a change to
/// either one's lean carries.
///
/// **And off the horizon rather than off `y`, since spec 0136.** On the
/// ball those are two different lines and the gap between them is as much
/// as twenty degrees, which is a moon going out in open sky. See
/// [`crate::world::over_the_horizon`]. Both fades read it, so there is
/// nothing left in here that thinks the horizon is level.
pub fn showing(since: f32, eye: Vec3) -> f32 {
    let over = crate::world::over_the_horizon(eye, seen_from(since, eye));
    let land = ((over - SETS_AT) / SETS_OVER + 1.0).clamp(0.0, 1.0);
    let sky = smoothstep(DAWNS_OUT, DAWNS_FROM, over);

    land * sky
}

/// What to hand the engine so the face lands at `crate::aim::MOON` whatever the hour.
///
/// **Through `gives_off`, which the old number was not.** A flat 28 times was
/// what it took to read at midnight, and 28 times a night fill of 0.09 blue is
/// 2.5: measured in the garden, the blue channel sat at 255 across 1407 of the
/// moon's 1483 pixels, so a third of the face's range was gone before anything
/// was drawn on it. Dividing the fill out instead puts the whole range back
/// and says what lands rather than what multiplies.
///
/// **The fade goes on the colour and not on the alpha.** Taking the fourth
/// channel with it put a half transparent moon in the sky with the storm
/// showing through it.
pub fn lit(since: f32, eye: Vec3) -> Vec4 {
    crate::sky::gives_off(crate::aim::MOON * showing(since, eye), since, eye).extend(1.0)
}

/// Which way the near side should look, from where the moon is. Spec 0138.
///
/// **Tidally locked on a world with a middle.** The moon keeps one face to
/// the planet, which is the one thing about the real one that everybody
/// would notice, and it is what `turned`'s own note says the real one does.
/// It could not be true while the face was baked with the light on it for a
/// face that points at the eye: standing on the planet those are the same
/// direction, and flying off it they come apart, so the lock had to wait
/// for the engine to light it.
///
/// **And on a plane it still looks at you**, there being no middle to look
/// at and a face that carries its own sun. Spec 0065's bake is only honest
/// toward the eye.
pub fn facing(since: f32, eye: Vec3) -> Vec3 {
    if !crate::world::round() {
        return -at(since);
    }

    (crate::world::middle() - stands_at(since)).normalize_or(-seen_from(since, eye))
}

/// Which way to turn the ball so the same face keeps to the eye.
///
/// **The moon is tidally locked and this one was not.** It is hung off the eye
/// in the direction `at` gives, with no rotation at all, so the hemisphere
/// pointed at you swung through the night as the moon crossed the sky. With
/// nothing on the face nobody could tell. With the near side's seas on it the
/// whole pattern would turn away, which is the one thing about the moon that
/// everybody would notice.
///
/// The roll is whatever the shortest turn gives, because there is no up out
/// there to hold it to.
pub fn turned(toward: Vec3) -> Quat {
    Quat::from_rotation_arc(FACE, toward.normalize())
}

/// Where a point of the ball is, for a given place on its picture.
///
/// **One account of it**, because the face is baked by asking this and the
/// mesh is built by asking this, and a texture that disagrees with its own
/// mesh about which way is north is a moon with its seas on the back.
pub fn dir(u: f32, v: f32) -> Vec3 {
    let round = -u * TAU;
    let up = v * PI;

    vec3(round.cos() * up.sin(), -up.cos(), round.sin() * up.sin())
}

/// Where a point of the ball falls on its picture, which is `dir` run
/// backwards.
///
/// **Here because `crater` worked it out for itself and got it wrong.** It
/// had `0.5 - lon / TAU` and `0.5 - lat / PI`, which between them name the
/// point opposite the one asked for, so every crater's footprint was laid out
/// over its own antipode and nothing inside it was near enough to draw. Not
/// one crater was ever written to the ground, through four rounds of looking
/// at a face that would not show any relief and twice deciding the picture was
/// too small for them.
pub fn uv(here: Vec3) -> (f32, f32) {
    (
        (-here.z.atan2(here.x) / TAU).rem_euclid(1.0),
        (here.y.clamp(-1.0, 1.0).asin() / PI + 0.5).clamp(0.0, 1.0),
    )
}

/// A point on the ball from the way round and the way up, in radians, with
/// nought and nought the middle of the near side.
pub fn place(lon: f32, lat: f32) -> Vec3 {
    vec3(lon.cos() * lat.cos(), lat.sin(), lon.sin() * lat.cos())
}

/// Which way is east and which way is north at a point, as a pair of unit
/// vectors.
///
/// **One place, because it was written twice and both were wrong.** These came
/// over from the spike, which measured the way round from the positive z axis
/// where `place` measures it from the positive x. Carried across unchanged,
/// east came out pointing straight up out of the ground at the middle of the
/// face and north had its x and z the wrong way about, so every slope on the
/// moon tilted somewhere other than where it should have.
pub fn basis(lon: f32, lat: f32) -> (Vec3, Vec3) {
    (
        vec3(-lon.sin(), 0.0, lon.cos()),
        vec3(-lat.sin() * lon.cos(), lat.cos(), -lat.sin() * lon.sin()),
    )
}

/// The ball.
///
/// Sixty-four round and thirty-two up, where it was forty and twenty-four. The
/// moon is drawn five times wider than it was and a straight edge on the only
/// round thing in the sky is the first thing anybody would see.
pub fn mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(64, 32, |u, v| dir(u, v) * 0.5);
    mesh.compute_normals();

    mesh
}

// --- what is written on it --------------------------------------------------

/// How big the picture of the face is.
///
/// Sized by what a crater needs rather than by the disc it ends up as. At
/// 1024 by 512 the craters come out chunky and sparse, because a thirty
/// kilometre one is a step and a half across there and a ring that thin has
/// nothing left after the renderer has filtered it. Four times that is where
/// the ground stops looking like bubbles.
///
/// It costs 540 milliseconds at load, which is the most expensive thing in
/// this file by a long way and the number to come back to if the browser
/// build starts feeling slow. Halving it is one line.
pub const PICTURE_WIDE: usize = 2048;
pub const PICTURE_TALL: usize = 1024;

/// How far round from the middle of the face is worth drawing at all, in
/// degrees.
///
/// **Because the far side is never seen and it is half the bake.** The moon
/// keeps one face to the eye, and a ball of radius 40 at 230 metres shows the
/// cap within 80 degrees of the middle of that face. A hundred leaves twenty
/// degrees of margin past anything a camera can reach, and takes 44 percent
/// of the picture out of every pass over it.
///
/// What is left outside is written flat. A step on that boundary reads a
/// cliff when the slope is worked out, and the boundary is ten degrees round
/// the back.
pub const DRAWN_OUT: f32 = 100.0;

/// And how far round is worth baking, which is not the same question on a
/// world you can leave. Spec 0138.
///
/// **A hundred is a bet that the far side is never seen**, and on the plane
/// it is a safe one: the moon is a direction hung off your eye and `turned`
/// keeps the near side to you wherever you stand. On the ball it is a body
/// on a ring that keeps its face to the planet, so flying round the outside
/// of that ring shows the back of it, and the back of it was nothing at all.
///
/// The whole sphere, then, and it costs 25 milliseconds at load: 82 to 95
/// against 96 to 101 for each of the two pictures, measured before it was
/// changed.
pub fn drawn_out() -> f32 {
    if crate::world::round() {
        180.0
    } else {
        DRAWN_OUT
    }
}

/// Which columns of the picture that is, as `dir` runs the way round
/// backwards and wraps.
fn drawn_columns() -> (usize, usize) {
    let share = drawn_out() / 360.0;
    let half = (share * PICTURE_WIDE as f32).ceil() as usize;

    (half, PICTURE_WIDE - half)
}

/// Degrees across the picture per step of it, which is the finest thing that
/// can be written on it.
fn step() -> f32 {
    PI / PICTURE_TALL as f32
}

/// The radius of the body in kilometres, which is the only real number in this
/// file and is here so the seas and the craters can be given their real sizes.
pub const RADIUS_KM: f32 = 1737.0;

/// Kilometres across to radians of radius.
fn across(km: f32) -> f32 {
    km / 2.0 / RADIUS_KM
}

/// The near side's seas, in degrees round and up, with a diameter in
/// kilometres.
///
/// **Roughly where they really are**, because the near side's pattern is the
/// one thing about the moon that anybody can already recognise, and a set of
/// blobs in the wrong places is a planet rather than the moon. Procellarum and
/// Frigoris are each several entries, because neither is round and the shore
/// here is drawn round the union of these rather than round each one.
const SEAS: [(f32, f32, f32); 17] = [
    (-57.0, 19.0, 1400.0), // Procellarum, in three
    (-62.0, -2.0, 1120.0),
    (-45.0, 36.0, 840.0),
    (-16.0, 33.0, 1145.0), // Imbrium
    (17.0, 28.0, 674.0),   // Serenitatis
    (31.0, 9.0, 873.0),    // Tranquillitatis
    (54.0, -8.0, 909.0),   // Fecunditatis
    (59.0, 17.0, 418.0),   // Crisium
    (34.0, -15.0, 333.0),  // Nectaris
    (-39.0, -24.0, 389.0), // Humorum
    (-16.0, -21.0, 714.0), // Nubium
    (3.0, 13.0, 245.0),    // Vaporum
    (-23.0, -10.0, 380.0), // Cognitum and Insularum as one
    (-25.0, 56.0, 600.0),  // Frigoris, in three
    (0.0, 58.0, 600.0),
    (25.0, 56.0, 520.0),
    (87.0, -3.0, 460.0), // Smythii, on the limb
];

/// The craters worth putting where they belong: the ones with names you would
/// know, in degrees round and up, with a diameter in kilometres and whether
/// they are young enough to still be bright and throw rays.
const NAMED: [(f32, f32, f32, bool); 12] = [
    (-11.0, -43.0, 86.0, true),   // Tycho
    (-20.0, 10.0, 93.0, true),    // Copernicus
    (-38.0, 8.0, 31.0, true),     // Kepler
    (-47.0, 24.0, 40.0, true),    // Aristarchus
    (-14.0, -58.0, 231.0, false), // Clavius
    (-9.0, 51.0, 101.0, false),   // Plato
    (-68.0, -6.0, 173.0, false),  // Grimaldi
    (-2.0, -9.0, 118.0, true),    // Alphonsus
    (6.0, -16.0, 109.0, false),   // Albategnius
    (-17.0, -32.0, 118.0, false), // Deslandres
    (60.0, -38.0, 222.0, false),  // Janssen
    (-37.0, -43.0, 118.0, false), // Schiller, round here
];

/// How many craters are thrown at it before the seas and after them.
///
/// **A power law, which is what a crater count is.** Twice the size is a
/// quarter as many, so most of these are the smallest there is and the few
/// large ones are what you see.
///
/// **The first four bakes had no craters on them at all** and neither of the
/// two things that looked like the cause was. The face came back smooth, so
/// the picture was doubled and the count raised sevenfold, and it drew the
/// same face; then the sun was moved twice, and that did bring relief out at
/// the terminator, which made the lighting look like the answer. Both were
/// red herrings off one bug: `crater` worked out where on the picture to
/// write and named the antipode, so every footprint was laid over the far
/// side of the moon and not one crater was ever cut. See `uv`.
pub const CRATERS: usize = 45_000;
pub const SMALLEST_KM: f32 = 6.0;
pub const LARGEST_KM: f32 = 320.0;

/// What share of them fell before the seas came up, and so were drowned.
pub const DROWNED: f32 = 0.88;

/// A hash of a place in space.
///
/// Three dimensional rather than the two every other picture in this building
/// uses, because this one is wrapped round a ball: a noise worked out from the
/// picture's own corners has a seam down the back of the moon and a knot at
/// each pole, and one worked out from where the point actually is has neither.
fn hashed(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x2545_F491);
    h ^= h >> 16;

    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Value noise at a point, smoothed between the eight corners around it.
fn noise(p: Vec3) -> f32 {
    let base = p.floor();
    let f = p - base;
    let s = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (xi, yi, zi) = (base.x as i32, base.y as i32, base.z as i32);
    let mut out = 0.0;

    for dx in 0..2 {
        for dy in 0..2 {
            for dz in 0..2 {
                let w = (if dx == 1 { s.x } else { 1.0 - s.x })
                    * (if dy == 1 { s.y } else { 1.0 - s.y })
                    * (if dz == 1 { s.z } else { 1.0 - s.z });

                out += w * hashed(xi + dx, yi + dy, zi + dz);
            }
        }
    }

    out * 2.0 - 1.0
}

/// The same at several sizes at once, which is what makes ground rather than
/// lumps.
fn fractal(p: Vec3, octaves: usize, scale: f32) -> f32 {
    let (mut out, mut amp, mut all, mut at) = (0.0, 1.0, 0.0, scale);

    for _ in 0..octaves {
        out += amp * noise(p * at);
        all += amp;
        amp *= 0.5;
        at *= 2.07;
    }

    out / all
}

/// How deep a crater of this radius is, in radii of the body.
///
/// Depth over diameter runs about a fifth for the small ones and a twelfth for
/// the big, which is why this is not a straight multiple.
fn deep(radius: f32) -> f32 {
    0.25 * radius / (1.0 + 12.0 * radius)
}

/// The seas worked out once, as where each one is and how far it reaches.
///
/// **Because seventeen of them times half a million steps is seventeen
/// million sines.** Reading `SEAS` inside the loop and working the places out
/// there cost 29 milliseconds of a 226 millisecond bake, and all it was doing
/// was the same seventeen points over and over.
pub fn basins() -> Vec<(Vec3, f32)> {
    SEAS.iter()
        .map(|(lon, lat, km)| (place(lon.to_radians(), lat.to_radians()), across(*km)))
        .collect()
}

/// How much sea is at a point: nought on the highlands, one well inside a
/// basin, and the shore in between.
///
/// **Taken off the union of the basins rather than each one in turn.** A shore
/// drawn round every basin separately is a row of circles however much noise is
/// put on it, and the seas that read as the moon's are the ones that run into
/// each other.
pub fn sea_among(basins: &[(Vec3, f32)], here: Vec3) -> f32 {
    let mut most = f32::NEG_INFINITY;

    for (middle, reach) in basins.iter().copied() {
        let angle = here.dot(middle).clamp(-1.0, 1.0).acos();

        most = most.max(1.0 - angle / reach);
    }

    // and then the shore is that contour pushed about, because the thing that
    // gives a painted moon away is a circle
    let wobble = 0.62 * fractal(here, 3, 2.4)
        + 0.26 * fractal(here + vec3(9.0, 0.0, 0.0), 2, 6.5)
        + 0.10 * fractal(here + vec3(0.0, 0.0, 5.0), 2, 18.0);

    smoothstep(-0.03, 0.07, most + wobble)
}

/// The ground, as a picture of what colour it is and a picture of how high it
/// stands.
struct Ground {
    albedo: Vec<f32>,
    height: Vec<f32>,
}

impl Ground {
    fn at(&self, column: usize, row: usize) -> usize {
        row.min(PICTURE_TALL - 1) * PICTURE_WIDE + column % PICTURE_WIDE
    }
}

/// Where a step of the picture is on the ball.
///
/// **Free of the ground, because it never read one.** A band of rows works
/// out the same point for the same step as the whole picture does, and a
/// method would have made that a question. Spec 0081.
fn point(column: usize, row: usize) -> Vec3 {
    dir(
        (column as f32 + 0.5) / PICTURE_WIDE as f32,
        (row as f32 + 0.5) / PICTURE_TALL as f32,
    )
}

/// A run of rows of the ground, which is what one thread builds. Spec 0081.
///
/// **Rows and not craters.** Forty-five thousand craters are laid in the
/// order they fell and each one blends with what is under it, so dealing
/// them out to threads would change the picture. A band owns its rows
/// outright: every thread walks the same craters in the same order and
/// writes only inside its own, so what comes out is what one thread wrote,
/// to the bit.
struct Band<'a> {
    from: usize,
    albedo: &'a mut [f32],
    height: &'a mut [f32],
}

impl Band<'_> {
    fn rows(&self) -> usize {
        self.height.len() / PICTURE_WIDE
    }

    /// The first row past this band.
    fn until(&self) -> usize {
        self.from + self.rows()
    }

    fn at(&self, column: usize, row: usize) -> usize {
        (row - self.from) * PICTURE_WIDE + column % PICTURE_WIDE
    }
}

/// Lays one crater into the ground.
///
/// Everything inside the rim is replaced and everything outside it is added,
/// which is what a later impact does to an earlier one.
///
/// `age` is nought for one that fell this morning and one for one that has
/// been hit a hundred times since. Without it every crater is the same age and
/// the ground reads as a golf ball.
fn crater(ground: &mut Band, lon: f32, lat: f32, radius: f32, young: bool, rays: bool, age: f32) {
    let middle = place(lon, lat);

    // one that cannot reach the drawn part of the picture, which is most of
    // them, since most of the moon is round the back
    if middle.dot(FACE).acos().to_degrees() - radius.to_degrees() * 9.0 > drawn_out() {
        return;
    }

    let (east, north) = basis(lon, lat);
    let worn = 1.0 - age;
    let depth = deep(radius) * (0.22 + 0.78 * worn);
    let rim = depth * 0.35 * worn;
    let wall = 0.78 - 0.26 * age;
    let reach = if rays { 9.0 } else { 2.6 };
    let out = radius * reach;

    // only the part of the picture this one can touch, or twelve thousand
    // craters is twelve thousand passes over the whole of it
    let (u, v) = uv(middle);
    let rows = (out / step()).ceil() as i32 + 2;
    let row0 = (v * PICTURE_TALL as f32) as i32;
    let span = if lat.cos() < 0.08 {
        PI
    } else {
        (out / lat.cos()).min(PI)
    };
    let columns = (span / TAU * PICTURE_WIDE as f32).ceil() as i32 + 2;
    let column0 = (u * PICTURE_WIDE as f32) as i32;

    // **And only the rows this band owns.** Spec 0081: the clip is here
    // rather than on the write, so a crater that misses the band walks none
    // of its own picture.
    let first = (row0 - rows).max(0).max(ground.from as i32);
    let last = (row0 + rows)
        .min(PICTURE_TALL as i32)
        .min(ground.until() as i32);

    for row in first..last {
        for step_over in -columns..=columns {
            let column = (column0 + step_over).rem_euclid(PICTURE_WIDE as i32) as usize;
            let row = row as usize;
            let here = point(column, row);
            let angle = here.dot(middle).clamp(-1.0, 1.0).acos();
            let at = ground.at(column, row);
            // a rim that is not a circle
            let wobble = 1.0 + 0.09 * fractal(here, 3, 60.0 / radius.max(0.004));
            let r = angle / radius / wobble;

            if r > reach {
                continue;
            }

            if r < 1.0 {
                let shape = if r < wall {
                    let mut floor = -depth;

                    if radius > 0.012 && age < 0.55 && r < 0.16 {
                        floor += depth * 0.85 * (1.0 - r / 0.16) * worn;
                    }

                    floor
                } else {
                    -depth + (depth + rim) * smoothstep(wall, 1.0, r)
                };

                ground.height[at] = ground.height[at] * (0.22 + 0.5 * age) + shape;
            } else if r < reach.min(2.6) {
                let t = (r - 1.0) / 1.6;

                ground.height[at] += rim * (1.0 - t).max(0.0).powf(2.2) * worn;
            }

            if young && rays && r > 1.1 {
                ground.albedo[at] += ray_at(here, middle, east, north, r, reach);
            }

            // fresh ground is brighter whatever hit it, which is most of what
            // there is to see on a face with the sun behind the eye
            if r < 1.25 {
                ground.albedo[at] += 0.09 * worn * (1.0 - smoothstep(0.85, 1.25, r));
            }

            if r < wall {
                ground.albedo[at] *= 1.0 - 0.05 * age;
            }
        }
    }
}

/// How much brighter a ray system makes a point outside a young crater.
///
/// **The bearing is taken along the ball and not across the picture.** Off the
/// difference of the two points it comes out as a four pointed star, which
/// reads as a lens flare rather than as rays.
fn ray_at(here: Vec3, middle: Vec3, east: Vec3, north: Vec3, r: f32, reach: f32) -> f32 {
    let tangent = (here - middle * here.dot(middle)).normalize_or_zero();
    let turn = tangent.dot(east).atan2(tangent.dot(north));
    let (c, s) = (turn.cos(), turn.sin());
    let streak = (noise(vec3(c * 13.0, s * 13.0, 2.0)) * 0.6
        + noise(vec3(c * 31.0, s * 31.0, 5.0)) * 0.3
        + noise(vec3(c * 67.0, s * 67.0, 9.0)) * 0.17)
        / 1.07;
    // and broken along their length, so they are rays and not wedges
    let broken = 0.55 + 0.45 * fractal(here, 3, 90.0);
    let along = (1.0 - smoothstep(1.1, reach, r)).powf(1.3);

    0.40 * smoothstep(0.26, 0.78, streak) * broken * along
}

/// The ground, built in the order it happened: highlands, what fell on them,
/// the seas flooding over that, and what has fallen since.
fn ground() -> Ground {
    // **One band a core, in whole rows.** Spec 0081. Fewer and the longest
    // one sets the clock; many more and every band walks all forty-five
    // thousand craters for a handful of rows of its own.
    ground_in(
        std::thread::available_parallelism()
            .map(|many| many.get())
            .unwrap_or(1),
    )
}

/// Every band at the same time, each on its own core.
///
/// **And one after another in a browser, which has no second thread.** A
/// browser's wasm is one thread and `std::thread::scope` panics there the
/// moment it spawns, so the arcade died while it was building the moon:
/// `failed to spawn thread: operation not supported on this platform`,
/// before the first frame. The bands went in on 2026-11-15 and the first
/// browser build carrying them went up on 2026-11-23, so the site handed
/// out a black screen for four days. Nothing caught it: the gate builds the
/// wasm and never loads it, `mandel::worked_out` had already answered the same
/// question for the wall, and this copied the shape of that code without
/// the half that made it run.
///
/// Written as one list of bands handed to one of two runners, rather than
/// the loop written twice, so a change to what a band does cannot reach only
/// the machine it is being read on.
#[cfg(not(target_arch = "wasm32"))]
fn at_once<'a, F: FnOnce() + Send + 'a>(bands: impl Iterator<Item = F>) {
    std::thread::scope(|scope| {
        for band in bands {
            scope.spawn(band);
        }
    });
}

/// The same in a browser, which has one thread.
#[cfg(target_arch = "wasm32")]
fn at_once<F: FnOnce()>(bands: impl Iterator<Item = F>) {
    for band in bands {
        band();
    }
}

/// The same, divided a given number of ways, which is what lets a test ask
/// whether the division shows. Spec 0081.
fn ground_in(bands: usize) -> Ground {
    let mut which = 0u32;
    let mut pull = || {
        which = which.wrapping_add(1);

        hashed(which as i32, 7, 11)
    };
    let mut fell: Vec<(f32, f32, f32, bool, f32)> = Vec::with_capacity(CRATERS);

    for _ in 0..CRATERS {
        let lon = (pull() - 0.5) * TAU;
        let lat = (pull() * 2.0 - 1.0).asin();
        let size = across(SMALLEST_KM / pull().max(1e-4).sqrt()).min(across(LARGEST_KM));
        let young = pull() < 0.05;
        let age = pull().powf(1.6);

        fell.push((lon, lat, size, young, age));
    }

    let drowned = (CRATERS as f32 * DROWNED) as usize;
    let basins = basins();
    let mut albedo = vec![0.0f32; PICTURE_WIDE * PICTURE_TALL];
    let mut height = vec![0.0f32; PICTURE_WIDE * PICTURE_TALL];
    let rows = PICTURE_TALL.div_ceil(bands.clamp(1, PICTURE_TALL));

    at_once(
        albedo
            .chunks_mut(rows * PICTURE_WIDE)
            .zip(height.chunks_mut(rows * PICTURE_WIDE))
            .enumerate()
            .map(|(n, (albedo, height))| {
                let basins = &basins;
                let fell = &fell;

                move || {
                    let mut band = Band {
                        from: n * rows,
                        albedo,
                        height,
                    };

                    laid(&mut band, fell, drowned, basins);
                }
            }),
    );

    Ground { albedo, height }
}

/// Everything that ever happened to one band of the ground, in the order it
/// happened: highlands, what fell on them, the seas flooding over that, and
/// what has fallen since.
///
/// **One account for every band.** Spec 0081. Written out at the call site
/// instead, a band would be four loops that have to stay in step with the
/// other bands' four, and the order is the whole of what makes the picture.
fn laid(
    band: &mut Band,
    fell: &[(f32, f32, f32, bool, f32)],
    drowned: usize,
    basins: &[(Vec3, f32)],
) {
    let (near, far) = drawn_columns();

    for row in band.from..band.until() {
        for column in (0..PICTURE_WIDE).filter(|c| *c < near || *c > far) {
            let here = point(column, row);
            let at = band.at(column, row);

            band.height[at] = 0.004 * fractal(here, 4, 3.0);
            band.albedo[at] = 0.90 + 0.05 * fractal(here, 3, 22.0);
        }
    }

    // the old ground is saturated and worn: everything on it has been hit
    // again since, so little of it still has a rim
    for (lon, lat, size, young, age) in fell[..drowned].iter().copied() {
        crater(band, lon, lat, size, young, false, 0.15 + 0.85 * age);
    }

    flood(band, basins);

    // and what has fallen since, which is thin on the seas because they are
    // the youngest ground there is
    for (lon, lat, size, young, age) in fell[drowned..].iter().copied() {
        let on_a_sea = sea_among(basins, place(lon, lat)) > 0.4;

        if on_a_sea && hashed((lon * 1000.0) as i32, (lat * 1000.0) as i32, 3) < 0.55 {
            continue;
        }

        crater(band, lon, lat, size, young, false, age * 0.55);
    }

    for (lon, lat, km, young) in NAMED.iter().copied() {
        crater(
            band,
            lon.to_radians(),
            lat.to_radians(),
            across(km),
            young,
            young && km > 25.0,
            if young { 0.05 } else { 0.45 },
        );
    }
}

/// The seas coming up over whatever was there.
fn flood(ground: &mut Band, basins: &[(Vec3, f32)]) {
    let (near, far) = drawn_columns();

    for row in ground.from..ground.until() {
        for column in (0..PICTURE_WIDE).filter(|c| *c < near || *c > far) {
            let here = point(column, row);
            let at = ground.at(column, row);
            let flooded = sea_among(basins, here);

            if flooded <= 0.001 {
                continue;
            }

            let level = -0.0028 + 0.0004 * fractal(here, 3, 14.0);
            // a sea is not one grey: the shallows are paler and there are
            // shades in the middle of every one of them
            let shade = 0.485
                + 0.055 * fractal(here, 3, 7.0)
                + 0.030 * fractal(here + vec3(0.0, 4.0, 0.0), 2, 26.0);

            ground.height[at] = ground.height[at] * (1.0 - flooded) + level * flooded;
            ground.albedo[at] = ground.albedo[at] * (1.0 - flooded) + shade * flooded;

            // wrinkle ridges, which are what a sea has instead of craters.
            // Nothing in flat light and the whole character of the thing when
            // the sun is low on it.
            let ridge = 1.0 - fractal(here, 3, 13.0).abs();

            ground.height[at] += flooded * 0.0009 * smoothstep(0.76, 0.99, ridge);
        }
    }
}

// --- the light on it --------------------------------------------------------

/// How far round from the eye the sun is put, in degrees.
///
/// **A lie, and the one this whole file turns on.** `at` hangs the moon
/// opposite the sun, so the moon over this garden is full every night, and a
/// full moon is a flat disc: at no phase angle does any crater on it cast a
/// shadow, which is why the real one looks pasted on. Every crater you can see
/// here is the sun being somewhere it is not.
///
/// Sixty degrees is a fat gibbous: the terminator is on the face rather than
/// at the limb, which is where the relief is, and three quarters of the disc
/// is still lit. Pushed out from 48 while chasing a flat face that had a
/// different cause, and kept on its own merits once the craters arrived.
pub const SUN_OFF: f32 = 60.0;

/// And how far above the eye, so the shadows fall down the face rather than
/// straight across it.
pub const SUN_UP: f32 = 0.18;

/// The least the face is ever drawn at, as a share of full sun.
///
/// The dark side of a real moon is lit by the earth, and this is that: without
/// it the unlit part is a hole cut in the sky at a sharp edge. Under the
/// night sky's own 0.055, so the dark limb reads as a body in front of the sky
/// rather than as a light.
pub const EARTHSHINE: f32 = 0.03;

/// Where the sun is, in the ball's own frame.
pub fn sun() -> Vec3 {
    let off = SUN_OFF.to_radians();

    vec3(off.cos(), SUN_UP, -off.sin()).normalize()
}

/// How bright a point of the ground is, given which way it faces, which way
/// the eye is and what colour it is.
///
/// **Lommel-Seeliger rather than Lambert.** The moon scatters back the way the
/// light came, which is why a full moon is a disc of one brightness instead of
/// a shaded ball, and why Lambert's cosine puts a dark ring round the limb
/// that nobody has ever seen up there. The eighth of Lambert left in is what
/// darkens the limb by the little that it really does.
fn how_lit(normal: Vec3, albedo: f32) -> f32 {
    let towards_sun = normal.dot(sun()).max(0.0);
    let towards_eye = normal.dot(FACE).max(0.02);
    let share = 0.88;
    let lit = share * (2.0 * towards_sun / (towards_sun + towards_eye).max(1e-3)).min(2.0)
        + (1.0 - share) * towards_sun;

    albedo * lit.max(EARTHSHINE) * 0.86
}

/// The face: the ground, with the light already on it.
///
/// **Baked rather than lit by the engine**, because a mesh here carries a
/// colour and a picture and nothing that says which way its surface tilts. The
/// relief is the whole of the detail, so the relief goes in the picture.
///
/// That is only honest because `turned` keeps one face to the eye: a shading
/// worked out for one direction and then turned away from it would be a moon
/// lit from inside.
/// The ground's own colour, with no light on it. Spec 0138.
///
/// **Because the engine lights it now.** [`face`] baked the light in, for a
/// face that points at the eye, which was honest while the moon was a
/// direction hung off your eye and could be turned to keep that true. A
/// body on a ring is somewhere, and from a ring of your own you can look at
/// it from the side, where a shading worked out for one direction is a moon
/// lit from inside. Jake, from orbit: *the moon looks like it's being lit
/// by two light sources*. It was: its own baked terminator, and the
/// engine's sun on top of it.
///
/// What this gives up is `how_lit`, which scatters back the way the light
/// came the way a real moon does, and is why a full one is a disc of one
/// brightness rather than a shaded ball. The engine's is Lambert and puts a
/// dark ring round the limb that nobody has ever seen up there. Jake's
/// call, asked with that cost named.
///
/// The bend belongs here, as it did in `face`: the picture is read back out
/// as it was written.
pub fn albedo() -> blitzkit::texture::TextureData {
    let ground = ground();
    let mut pixels = Vec::with_capacity(PICTURE_WIDE * PICTURE_TALL * 4);

    for at in 0..PICTURE_WIDE * PICTURE_TALL {
        let grey = (ground.albedo[at].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;

        pixels.extend_from_slice(&[grey, grey, grey, 255]);
    }

    blitzkit::texture::TextureData::from_pixels(PICTURE_WIDE as u32, PICTURE_TALL as u32, pixels)
}

/// The ground's shape, as a normal map in register with [`albedo`]. Spec
/// 0138, on the engine's spec 0110.
///
/// **Its own loop rather than `texture::normals_of`.** That takes one
/// distance a texel each way, which a flat street has and a lat and long
/// picture does not: a column step is a whole parallel at the equator and
/// nothing at the pole. The cosine is the only difference, and it is the
/// same one [`tilt`] already carries.
///
/// **Raw bytes and not a colour.** The bump binding reads the upload as
/// numbers. Put the sRGB curve on a direction and it is not that
/// direction, which is why `albedo` bends and this does not.
///
/// The channels follow `texture::normals_of`: minus the slope along `u`,
/// minus the slope along `v`, and the geometric normal. `dir` runs `u` the
/// other way round from the longitude, so plus `u` is west, which is what
/// puts `tilt`'s east slope in the red channel with the sign it has.
pub fn bumps() -> blitzkit::texture::TextureData {
    let ground = ground();
    let mut pixels = Vec::with_capacity(PICTURE_WIDE * PICTURE_TALL * 4);
    let byte = |n: f32| ((n * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
    let read = |c: i32, r: i32| {
        ground.height[ground.at(
            c.rem_euclid(PICTURE_WIDE as i32) as usize,
            r.clamp(0, PICTURE_TALL as i32 - 1) as usize,
        )]
    };

    for row in 0..PICTURE_TALL {
        for column in 0..PICTURE_WIDE {
            let lat = point(column, row).y.clamp(-1.0, 1.0).asin();
            let (c, r) = (column as i32, row as i32);
            let along = (read(c + 1, r) - read(c - 1, r)) / (2.0 * step() * lat.cos().max(0.05));
            let across = (read(c, r + 1) - read(c, r - 1)) / (2.0 * step());
            let out = vec3(-along, -across, 1.0).normalize();

            pixels.extend_from_slice(&[byte(out.x), byte(out.y), byte(out.z), 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(PICTURE_WIDE as u32, PICTURE_TALL as u32, pixels)
}

pub fn face() -> blitzkit::texture::TextureData {
    let ground = ground();
    let mut pixels = Vec::with_capacity(PICTURE_WIDE * PICTURE_TALL * 4);

    let (near, far) = drawn_columns();

    // **Not banded, though the building above it is.** Spec 0081. It was,
    // and it bought five milliseconds of a picture test that takes one and
    // a half seconds, because the slope and the light are a fraction of
    // what laying forty-five thousand craters is. Threading pays where the
    // work is.
    for row in 0..PICTURE_TALL {
        for column in 0..PICTURE_WIDE {
            if column >= near && column <= far {
                pixels.extend_from_slice(&[0, 0, 0, 255]);

                continue;
            }

            let at = row * PICTURE_WIDE + column;
            let here = point(column, row);
            let shade = how_lit(tilt(&ground, column, row, here), ground.albedo[at]);
            // the picture is read back out as it was written, so what is
            // stored is what is shown and the bend belongs here
            let grey = (shade.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;

            pixels.extend_from_slice(&[grey, grey, grey, 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(PICTURE_WIDE as u32, PICTURE_TALL as u32, pixels)
}

/// Which way the ground faces at a step of the picture, off the slope of the
/// height either side of it.
///
/// The height is in radii of the body and the distance across one step is an
/// angle, so the two divide straight into a slope with nothing to convert.
fn tilt(ground: &Ground, column: usize, row: usize, here: Vec3) -> Vec3 {
    let lat = here.y.clamp(-1.0, 1.0).asin();
    let lon = here.z.atan2(here.x);
    let read = |c: i32, r: i32| {
        ground.height[ground.at(
            (c.rem_euclid(PICTURE_WIDE as i32)) as usize,
            (r.clamp(0, PICTURE_TALL as i32 - 1)) as usize,
        )]
    };
    let (c, r) = (column as i32, row as i32);
    // `dir` runs the picture the other way round from `place`, so east is the
    // step before this one rather than after it
    let east = (read(c - 1, r) - read(c + 1, r)) / (2.0 * step() * lat.cos().max(0.05));
    // and row nought is the south pole, so up the picture is south
    let north = (read(c, r + 1) - read(c, r - 1)) / (2.0 * step());
    let (along, up) = basis(lon, lat);

    (here - along * east - up * north).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The face is built once here, because it is a fifth of a second and
    /// every test below wants the same one.
    fn baked() -> blitzkit::texture::TextureData {
        face()
    }

    /// Spec 0081: dividing the picture between threads does not show in it.
    ///
    /// **Seven, because it does not divide 1024.** Every band but the last
    /// is 147 rows and the last is 142, so the ragged end is under test
    /// rather than assumed, and a crater that straddles a seam is laid by
    /// both of the bands it reaches into.
    ///
    /// This is the whole of what the threading has to earn: the moon is
    /// forty-five thousand craters laid in the order they fell, each one
    /// blending with what is under it, and a band that wrote one row too
    /// many or one too few would say so here and nowhere else.
    #[test]
    fn the_moon_is_the_same_however_it_is_divided() {
        let one = ground_in(1);
        let seven = ground_in(7);

        assert_eq!(one.height, seven.height, "the ground is a different shape");
        assert_eq!(one.albedo, seven.albedo, "the ground is a different colour");
    }

    /// How bright the face is at a place on the ball, as the picture holds it.
    fn read(picture: &blitzkit::texture::TextureData, lon: f32, lat: f32) -> f32 {
        let (u, v) = uv(place(lon.to_radians(), lat.to_radians()));
        let column = ((u * PICTURE_WIDE as f32) as usize).min(PICTURE_WIDE - 1);
        let row = ((v * PICTURE_TALL as f32) as usize).min(PICTURE_TALL - 1);

        picture.levels[0].pixels[(row * PICTURE_WIDE + column) * 4] as f32 / 255.0
    }

    /// A place on the picture and a place on the ball are the same place, both
    /// ways round.
    ///
    /// **This is the test that was missing.** `crater` had its own arithmetic
    /// for the way back and it named the antipode, so nothing it drew landed
    /// anywhere near where it was asked for, and nothing said so.
    #[test]
    fn the_picture_and_the_ball_are_the_same_ball() {
        let places: [(f32, f32); 5] = [
            (0.0, 0.0),
            (37.0, 18.0),
            (-80.0, -44.0),
            (150.0, 70.0),
            (-11.0, -43.0),
        ];

        for (lon, lat) in places {
            let want = place(lon.to_radians(), lat.to_radians());
            let (u, v) = uv(want);
            let got = dir(u, v);

            assert!(
                got.distance(want) < 1e-4,
                "{} {} went out to {} {} and came back {} instead of {}",
                lon,
                lat,
                u,
                v,
                got,
                want
            );
        }

        for (u, v) in [(0.0f32, 0.5f32), (0.25, 0.2), (0.6, 0.8), (0.99, 0.5)] {
            let (back_u, back_v) = uv(dir(u, v));

            assert!(
                (back_u - u).abs() < 1e-4 && (back_v - v).abs() < 1e-4,
                "{} {} came back as {} {}",
                u,
                v,
                back_u,
                back_v
            );
        }
    }

    /// And a crater is actually cut into the ground where it was asked for.
    ///
    /// Tycho, which is the one with the rays. Averaged round two rings rather
    /// than read at two points: the first go at this read the middle against a
    /// single point three radii out, and the middle of a crater that size is
    /// its central peak, while one point anywhere on the moon is as likely as
    /// not to be inside something else.
    #[test]
    fn a_crater_leaves_a_hole_where_it_was_put() {
        let ground = ground();
        let height = |here: Vec3| {
            let (u, v) = uv(here);
            let column = ((u * PICTURE_WIDE as f32) as usize).min(PICTURE_WIDE - 1);
            let row = ((v * PICTURE_TALL as f32) as usize).min(PICTURE_TALL - 1);

            ground.height[row * PICTURE_WIDE + column]
        };
        let (lon, lat, km, _) = NAMED[0];
        let (lon, lat) = (lon.to_radians(), lat.to_radians());
        let middle = place(lon, lat);
        let (east, north) = basis(lon, lat);
        let radius = across(km);
        let ring = |out: f32| {
            let mut all = 0.0;

            for step in 0..8 {
                let turn = step as f32 / 8.0 * TAU;
                let away = east * turn.cos() + north * turn.sin();

                all += height((middle + away * (radius * out).tan()).normalize());
            }

            all / 8.0
        };
        // inside the floor and outside the central peak, against well clear of
        // the rim and its ejecta
        let floor = ring(0.45);
        let out = ring(4.0);

        assert!(
            floor < out - deep(radius) * 0.25,
            "Tycho's floor averages {} and the ground four radii out averages {}",
            floor,
            out
        );
    }

    /// East points east and north points north, which is the thing that was
    /// wrong in both places it was written.
    ///
    /// Checked against the ball itself rather than against the formula: a step
    /// east of a point has to be further round and no higher up, and a step
    /// north has to be higher up and no further round.
    #[test]
    fn east_is_east_and_north_is_north() {
        let step = 1e-3;
        let places: [(f32, f32); 5] = [
            (0.0, 0.0),
            (37.0, 18.0),
            (-80.0, -44.0),
            (150.0, 70.0),
            (-120.0, -5.0),
        ];

        for (lon, lat) in places {
            let (lon, lat) = (lon.to_radians(), lat.to_radians());
            let here = place(lon, lat);
            let (east, north) = basis(lon, lat);

            for (name, way, went) in [
                ("east", east, place(lon + step, lat) - here),
                ("north", north, place(lon, lat + step) - here),
            ] {
                let went = went.normalize();

                assert!(
                    way.dot(went) > 0.999,
                    "at {} {} a step {} went {} and {} is called {}",
                    lon.to_degrees(),
                    lat.to_degrees(),
                    name,
                    went,
                    way,
                    name
                );
                assert!(
                    way.dot(here).abs() < 1e-5,
                    "at {} {} {} is not along the ground",
                    lon.to_degrees(),
                    lat.to_degrees(),
                    name
                );
            }

            assert!(
                east.dot(north).abs() < 1e-5,
                "east and north are not square to each other at {} {}",
                lon.to_degrees(),
                lat.to_degrees()
            );
        }
    }

    /// The seas read darker than the ground around them, which is the whole
    /// of what the face says at the size it is drawn.
    ///
    /// **Averaged over the middle of the face rather than read at a point.**
    /// The light is baked into this picture, so a sea in the middle and a
    /// highland near the limb are not comparable: the first reading of this
    /// put Imbrium at 0.66 against a highland at 0.54 and both were right.
    /// The window is the part of the face that is both well inside the limb
    /// and well inside the terminator, which `SUN_OFF` puts at 42 degrees
    /// round: sampling past it put a quarter of the highlands in the dark and
    /// measured the phase instead of the ground.
    #[test]
    fn the_seas_are_darker_than_the_highlands() {
        let picture = baked();
        let (mut sea, mut highland) = (Vec::new(), Vec::new());

        for lat in (-55..=55).step_by(5) {
            for lon in (-75..=20).step_by(5) {
                let (lon, lat) = (lon as f32, lat as f32);
                let how_much = sea_among(&basins(), place(lon.to_radians(), lat.to_radians()));
                let shade = read(&picture, lon, lat);

                if how_much > 0.9 {
                    sea.push(shade);
                } else if how_much < 0.05 {
                    highland.push(shade);
                }
            }
        }

        let mean = |of: &[f32]| of.iter().sum::<f32>() / of.len() as f32;

        assert!(
            sea.len() > 40 && highland.len() > 40,
            "{} sea and {} highland samples, which is not a near side",
            sea.len(),
            highland.len()
        );
        assert!(
            mean(&sea) < mean(&highland) * 0.85,
            "the seas read {} and the highlands {}",
            mean(&sea),
            mean(&highland)
        );
    }

    /// The face is not one shade.
    ///
    /// The one it replaced ran from 0.80 to 0.92 over the whole near side,
    /// which is why it read as a lamp rather than a moon, so this is set well
    /// above what that could pass.
    #[test]
    fn the_face_is_not_one_shade() {
        let picture = baked();
        let (mut low, mut high) = (f32::INFINITY, 0.0f32);

        for lat in (-80..=80).step_by(10) {
            for lon in (-85..=85).step_by(10) {
                let v = read(&picture, lon as f32, lat as f32);

                low = low.min(v);
                high = high.max(v);
            }
        }

        assert!(
            high - low > 0.35,
            "the near side runs {} to {}, which is one shade",
            low,
            high
        );
    }

    /// The side away from the sun is dark and the side towards it is lit,
    /// which is the terminator, which is where every crater that reads is.
    #[test]
    fn the_sun_leaves_a_dark_edge() {
        let picture = baked();
        // `SUN_OFF` is measured towards negative z, so the far limb from it is
        // the positive one
        let dark = read(&picture, 86.0, 0.0);
        let lit = read(&picture, -86.0, 0.0);

        assert!(
            dark < 0.35,
            "the limb away from the sun is {}, which is lit",
            dark
        );
        assert!(
            lit > 0.6,
            "the limb under the sun is {}, which is dark",
            lit
        );
    }

    /// And the dark part is still there, rather than being a hole cut in the
    /// sky.
    #[test]
    fn the_dark_side_is_not_a_hole() {
        let picture = baked();
        let dark = read(&picture, 88.0, 0.0);

        assert!(dark > 0.08, "the unlit limb is {}, which is nothing", dark);
        assert!(
            dark < 0.4,
            "the unlit limb is {}, which is not unlit at all",
            dark
        );
    }

    /// Whichever way it hangs, the same face is the one you see.
    #[test]
    fn one_face_keeps_to_the_eye() {
        // **On the plane, where the eye is the only thing to keep it to.**
        // Spec 0138 locked it to the planet on the ball, which is what a
        // real one does and what this could not be while the light on its
        // face was baked for a face pointing at you.
        if crate::world::round() {
            return;
        }

        for hour in 0..24 {
            let since = crate::sky::when(hour as f32 / 24.0);
            let hung = at(since);
            // the eye is at the origin and the moon is out along `hung`, so
            // the face has to look back down it
            let toward = -hung;
            let looking = turned(toward) * FACE;

            assert!(
                looking.distance(toward.normalize()) < 1e-4,
                "at hour {} the face looks {} and the eye is at {}",
                hour,
                looking,
                toward
            );
        }
    }

    /// Spec 0138: on a world with a middle the moon keeps its face to the
    /// planet, and keeps it there wherever you are standing.
    ///
    /// **The second half is the whole of it.** Turned to the eye it looked
    /// the same from the ground and swung as you flew round it, so the
    /// seas stayed centred on the disc from everywhere, which is the one
    /// thing about a moon that everybody would notice.
    #[test]
    fn one_face_keeps_to_the_planet() {
        if !crate::world::round() {
            return;
        }

        for hour in 0..24 {
            let since = crate::sky::when(hour as f32 / 24.0);
            let stands = stands_at(since);
            let planet = (crate::world::middle() - stands).normalize();

            // from four places to look from, none of which may move it
            for eye in [
                crate::world::standing(),
                crate::world::placed(vec3(0.0, 400.0, 0.0)),
                stands + Vec3::X * 300.0,
                crate::world::middle() + Vec3::Z * 2000.0,
            ] {
                let looking = turned(facing(since, eye)) * FACE;

                assert!(
                    looking.distance(planet) < 1e-4,
                    "at hour {} the face looks {} from {} and the planet is {}",
                    hour,
                    looking,
                    eye,
                    planet
                );
            }
        }
    }

    /// Spec 0138: the far side is baked on a world you can fly round it on.
    ///
    /// **Because tidal lock turns the back of it toward anybody outside its
    /// ring.** Three quarters of the picture was written flat to save the
    /// bake, which was free while nothing could ever see it.
    #[test]
    fn the_far_side_is_there_to_be_seen() {
        if !crate::world::round() {
            assert_eq!(drawn_out(), DRAWN_OUT);

            return;
        }

        assert_eq!(drawn_out(), 180.0);

        // **The far side of the picture, which is the middle of it.** `dir`
        // puts the near side's middle at `u` of nought, so the back of the
        // ball is the columns round the half way mark.
        //
        // Asked of the height and not of the colour: the craters are what
        // `drawn_out` gates, and a ground with none laid on it is a ground
        // at one height all the way across. Put the hundred back and this
        // finds a smooth hemisphere.
        let ground = ground();
        let flat = ground.height[ground.at(PICTURE_WIDE / 2, PICTURE_TALL / 2)];
        let mut cratered = 0;
        let mut looked = 0;

        for row in (PICTURE_TALL / 4)..(PICTURE_TALL * 3 / 4) {
            for column in (PICTURE_WIDE * 3 / 8)..(PICTURE_WIDE * 5 / 8) {
                looked += 1;

                if (ground.height[ground.at(column, row)] - flat).abs() > 1e-6 {
                    cratered += 1;
                }
            }
        }

        assert!(
            cratered > looked / 4,
            "the far side has {} of {} texels with any shape on them",
            cratered,
            looked
        );
    }

    /// What is asked for is what lands, which is the thing the flat twenty
    /// eight could not do.
    #[test]
    fn the_face_lands_at_what_it_is_asked_for() {
        let since = crate::sky::when(0.75);
        let showing = showing(since, crate::world::standing());

        assert!(
            showing > 0.99,
            "the moon is only {} up at midnight",
            showing
        );

        let lands = lit(since, crate::world::standing()).truncate()
            * crate::sky::filled(since, crate::world::standing());

        assert!(
            lands.distance(crate::aim::MOON) < 1e-3,
            "the face lands at {} and was asked for {}",
            lands,
            crate::aim::MOON
        );
        assert!(
            lands.max_element() <= 1.0,
            "the face lands at {}, which clips",
            lands
        );
    }

    /// Spec 0136: the dawn fade is where it has always been, said in the
    /// moon's own terms.
    ///
    /// **Because a pair of numbers turned round is a chance to be wrong.**
    /// They were the sun's height, `-0.05` and `0.25`, and `at` hangs the
    /// moon opposite the sun, so each of those is an hour and each hour is
    /// a height of the moon. This walks that round the other way: it finds
    /// the hour the sun stands at the old number and asks where the moon is
    /// then.
    #[test]
    fn the_dawn_fade_is_where_it_always_was() {
        // **The sun's own terms only hold where the moon is opposite it.**
        // Spec 0138 gave the moon a month, which is the moon lapping a
        // little slower than the sun, so on the ball the angle between them
        // is a thing that changes and these two numbers are no longer one
        // hour each. They are still the moon's own heights, which is what
        // the fade reads, so what is asked on the ball is that a month
        // takes the moon through both of them.
        if crate::world::round() {
            let (mut over, mut under) = (false, false);
            let month = crate::sky::day() * MONTH;

            for n in 0..2000 {
                let high = at(month * n as f32 / 2000.0).y;

                over |= high > DAWNS_FROM;
                under |= high < DAWNS_OUT;
            }

            assert!(
                over && under,
                "a month leaves the moon between {} and {} the whole way",
                DAWNS_OUT,
                DAWNS_FROM
            );

            return;
        }

        // the sun's height is a plain sine of the hour, and this is the
        // branch of it the moon sets on
        for (sun, want) in [(-0.05f32, DAWNS_FROM), (0.25, DAWNS_OUT)] {
            let hour = (sun.asin() / TAU).rem_euclid(1.0);
            let high = at(crate::sky::when(hour)).y;

            assert!(
                (high - want).abs() < 1e-5,
                "a sun {} up is a moon {} up, and the fade was moved to {}",
                sun,
                high,
                want
            );
        }
    }

    /// It is up at night and gone by day.
    #[test]
    fn it_is_a_night_thing() {
        assert!(
            showing(crate::sky::when(0.25), crate::world::standing()) < 0.01,
            "up at noon"
        );
        assert!(
            showing(crate::sky::when(0.75), crate::world::standing()) > 0.9,
            "down at midnight"
        );
    }

    /// And it still has its light while it is on the skyline, so that the
    /// hills are what hide it.
    ///
    /// **The control is the second half.** A moon that keeps its light all
    /// the way down shows under the land, which from eye height starts half a
    /// degree below the horizon. This asks for both: lit while anything of it
    /// is above the hills, and out before the whole disc is under the ground.
    ///
    /// **Heights measured over the horizon and not over `y` nought**, since
    /// spec 0136. On the ball the horizon is 5.7 degrees under level from
    /// eye height, so asking this of `y` would be asking it six degrees too
    /// high and the second half would fail on a moon that was behaving.
    #[test]
    fn it_sets_behind_the_hills_rather_than_fading_over_them() {
        // the field's horizon stands about five degrees up, so this is the
        // last place a hill can hide it
        let on_the_skyline = 6.0f32.to_radians().sin();
        // and half the disc, which is what has to be gone before it goes out
        let all_under = -(crate::moon::ACROSS.to_radians() * 0.5).sin() - 0.1;
        let mut lit_low = false;
        let mut out_under = false;

        for n in 0..4000 {
            let since = crate::sky::when(n as f32 / 4000.0);
            // **The line from the eye and not from the middle**, since
            // spec 0138. The moon is somewhere now, and from the ground
            // of a world 318 through a body 760 out is up to twenty-five
            // degrees off where the middle would put it. `showing` reads
            // the real line, so this has to read the same one or the two
            // are talking about different moons.
            let high = crate::world::over_the_horizon(
                crate::world::standing(),
                seen_from(since, crate::world::standing()),
            );
            let lit = showing(since, crate::world::standing());

            if (high - on_the_skyline).abs() < 0.01 && lit > 0.5 {
                lit_low = true;
            }

            if high < all_under && lit > 0.01 {
                out_under = true;
            }
        }

        assert!(
            lit_low,
            "the moon is never lit while it is down on the skyline"
        );
        assert!(
            !out_under,
            "the moon still has light on it with the whole disc under the ground"
        );
    }
    /// Spec 0138: the moon over the garden is the width across the sky it
    /// always was, now that it has a place to be rather than a direction.
    ///
    /// **Which is the whole of what this must not change.** The garden at
    /// night is the one spot anybody has ever looked at it from, and
    /// `ACROSS` was measured there. So the radius is worked out from it
    /// rather than chosen, and this is that arithmetic run the other way.
    #[test]
    fn the_moon_over_the_garden_is_the_size_it_was() {
        let zenith = super::orbit() - (crate::world::radius() + crate::EYE);
        let seen = 2.0 * (super::ball() / zenith).atan().to_degrees();

        assert!(
            (seen - super::ACROSS).abs() < 1e-2,
            "the moon reads {} degrees across from the garden and asked for {}",
            seen,
            super::ACROSS
        );
    }

    /// Spec 0138: it stands clear of spec 0137's air, so that no shell of
    /// atmosphere is drawn through it.
    ///
    /// **Twice the air's own height and not a hair over it.** A moon
    /// skimming the top of the air crosses every shell there is, and the
    /// shells are two sided, so what that draws is haze over the near limb
    /// and none over the far one.
    #[test]
    fn the_moon_orbits_outside_the_air() {
        let over = super::orbit() - super::ball() - crate::world::radius();

        assert!(
            over > crate::sky::air_up() * 2.0,
            "the moon's near limb stands {} over the ground, where the air tops out at {}",
            over,
            crate::sky::air_up()
        );
    }

    /// Spec 0138: the camera sees past the moon from anywhere it can be
    /// seen from, so that it is never behind the backdrop, and the stars
    /// stand past it so that it is never behind those either.
    ///
    /// **From the ground above all**, where `field::sees` is 420 and the
    /// moon is a thousand off. The backdrop hangs at the engine's own
    /// `BEHIND_IT_ALL` share of the far plane and a moon behind that is a
    /// moon nobody sees.
    #[test]
    fn the_far_plane_reaches_the_moon() {
        if !crate::world::round() {
            assert_eq!(crate::sky::sky_needs(crate::world::standing()), 0.0);

            return;
        }

        for up in [0.0, 60.0, 400.0, 1026.0] {
            let eye = crate::world::placed(vec3(0.0, up + crate::EYE, 0.0));
            let far = crate::field::sees(eye).max(crate::sky::sky_needs(eye));
            let behind = blitzkit::renderer::scene::backdrop_reach(far);
            // the star box's own nearest face, which the moon and the sun
            // both have to be inside
            let stars = crate::sky::sky_reaches(eye) * crate::sky::STARS_OUT * 0.5;

            for step in 0..32 {
                let since = step as f32 / 32.0 * crate::sky::day();
                let out = eye.distance(super::stands_at(since)) + super::ball();

                assert!(
                    out < behind,
                    "from {} up the moon reaches {} where the backdrop stands at {}",
                    up,
                    out,
                    behind
                );
                assert!(
                    out < stars,
                    "from {} up the moon reaches {} where the stars stand at {}",
                    up,
                    out,
                    stars
                );
                // and the sun, hung off the eye rather than placed
                assert!(
                    crate::sky::sky_reaches(eye) * crate::sky::SUN_HANGS < stars,
                    "from {} up the sun hangs at {} where the stars stand at {}",
                    up,
                    crate::sky::sky_reaches(eye) * crate::sky::SUN_HANGS,
                    stars
                );
            }
        }
    }

    /// Spec 0156: the camera sees past the star box's corner and not to it.
    ///
    /// **A plane exactly on a vertex is a plane rounding decides.** The box
    /// is one shape, so what rounding decides is the whole sky: on the
    /// moon's ring at radius 213451 it was dropped in most frames and drawn
    /// in the rest, which is what Jake saw flashing.
    ///
    /// The clearance is asked for as a share rather than as metres, since
    /// the two numbers grow together with the world and a fixed gap would
    /// be nothing at one size and everything at another.
    #[test]
    fn the_camera_sees_past_the_star_box() {
        if !crate::world::round() {
            return;
        }

        // from the ground, from the air, and from the ring itself, which is
        // where it was found
        for eye in [
            crate::world::placed(vec3(0.0, crate::EYE, 0.0)),
            crate::world::placed(vec3(0.0, 1026.0, 0.0)),
            crate::world::middle() + vec3(0.0, super::orbit(), 0.0),
        ] {
            let corner = crate::sky::sky_corner(eye);
            let far = crate::field::sees(eye).max(crate::sky::sky_needs(eye));

            assert!(
                far > corner * 1.05,
                "the camera sees {} where the star box's corner stands at {}",
                far,
                corner
            );
        }
    }

    /// Spec 0138: a month takes the moon through its phases, and the
    /// planet's shadow is something it meets now and then rather than
    /// sits in.
    ///
    /// **Which is the whole of why it has a month.** Lapping at the sun's
    /// own rate, half a lap behind, it stood exactly anti-sun for ever:
    /// at this distance that is the middle of the planet's shadow, so with
    /// light of its own it was eclipsed at every hour of every day.
    #[test]
    fn a_month_takes_it_through_its_phases() {
        if !crate::world::round() {
            // a flat world has no planet to put a shadow anywhere, and its
            // moon is a direction with nowhere to be
            assert_eq!(laps(), 1.0);

            return;
        }

        let mut light = blitzkit::lighting::Light::new();
        light.blocked_by = Some((crate::world::middle(), crate::world::radius()));

        let month = crate::sky::day() * MONTH;
        let steps = 4000;
        let (mut dark, mut lit) = (0, 0);
        // the phase angle is sun to moon to planet, so nought is full and a
        // hundred and eighty is new
        let (mut roundest, mut thinnest) = (180.0f32, 0.0f32);

        for n in 0..steps {
            let since = month * n as f32 / steps as f32;
            light.direction = crate::sky::sunlight(since);
            let at = stands_at(since);
            // the sun to the moon to the middle of the world, which is the
            // phase somebody on the ground sees
            let phase = (-light.direction)
                .angle_between(crate::world::middle() - at)
                .to_degrees();

            roundest = roundest.min(phase);
            thinnest = thinnest.max(phase);

            if light.reaches(at) < 0.5 {
                dark += 1;
            } else {
                lit += 1;
            }
        }

        // **The ring clears the shadow and that is the invariant.** The
        // planet's own angular radius from the ring is what the moon has
        // to miss by, so this is asked of the two numbers rather than of a
        // height somebody wrote down: move `LEAN` or `ORBIT` and it says
        // so.
        //
        // **`orbit()` and not `ORBIT`.** The constant is 760 on the world
        // the moon was written for and the ring stands at
        // `world::scaled(ORBIT)`, so a radius of 3,183 over a bare 760 is
        // 4.19 and `asin` of that is NaN. A NaN loses every comparison, so
        // what it drew was this assert passing on the flat world and
        // failing on the round one with a number nobody could read.
        let planet = (crate::world::radius() / orbit()).asin().to_degrees();

        assert!(
            roundest > planet,
            "the moon comes within {} degrees of anti-sun, where the planet is {} of radius",
            roundest,
            planet
        );
        assert_eq!(
            dark,
            0,
            "the planet's shadow falls on the moon for {} of {} of a month",
            dark,
            dark + lit
        );

        // and the phase still runs, which is what the month is for
        assert!(
            thinnest - roundest > 90.0,
            "a month runs the phase from {} to {} degrees",
            roundest,
            thinnest
        );
    }
}
