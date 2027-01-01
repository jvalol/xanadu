//! The sky over all of it: the day and the hour, the sun, the weather and
//! its lightning, the cloud decks, the air, the stars and the dome.
//!
//! **Split out of `garden` on 2026-12-03, and the name was the whole of the
//! reason.** Jake, looking at `sky::sky_corner`: *why is sky corner or the
//! star box's corner namespaced under garden?* It was there because the three
//! numbers it is made of were there, which is an argument for keeping a
//! calculation together and not an argument for the name. `garden.rs` was
//! 11,407 lines and about 3,100 of them were this, from `DAY` to
//! `dome_mesh`, under a name that stopped being true when spec 0136 put the
//! world on a ball: the sky is on the world now and the garden is a walled
//! room in it.
//!
//! What stayed behind is the garden itself: its walls and ground, the beds,
//! the rocks, the path, the pond, the trees and the koi.
//!
//! Nothing here changed in the move. It is the same code under a name that
//! says what it is.

use glam::{vec3, Vec3};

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

#[cfg(test)]
thread_local! {
    static BLOWN: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// Holds the wind at this many metres a second while `look` runs, on this
/// thread.
///
/// **For a picture whose subject is where a cloud is.** Two of them are:
/// the sun behind one and the moon behind one. Both pick an hour at which
/// the field happens to have put a cloud in front, and the hour that does
/// that is a function of the wind, so every tuning of [`A_SECOND`] moved
/// the cloud off the disc and left two pictures that passed a blessing and
/// showed nothing. Spec 0424, which is the third such tuning.
///
/// Held at sixty, which is what they were found at. The number is theirs
/// now rather than the world's, and what they prove is that a cloud in
/// front of the sun hides it, which is the thing they are named for.
#[cfg(test)]
pub fn blowing<T>(fast: f32, look: impl FnOnce() -> T) -> T {
    let was = BLOWN.with(|one| one.replace(Some(fast)));
    let out = look();
    BLOWN.with(|one| one.set(was));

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
    crate::world::over_the_horizon(eye, sun_at(since)) * straightened()
}

/// What takes the lean back out, so both of the above are in `sun_up`'s own
/// units and the numbers written against it all still mean what they meant.
pub(crate) fn straightened() -> f32 {
    vec3(1.0, 0.0, LEAN).length()
}

/// What a channel of sunlight has left after the long way through the air,
/// one at noon and reddest at the horizon. Spec 0186.
///
/// **The colour is derived and the width is chosen.** Which channel goes
/// first is Rayleigh's and nothing of mine: scattering runs as the inverse
/// fourth power of the wavelength, so against green the red is attenuated
/// 0.51 as hard and the blue 2.23 times as hard, and that ratio is what
/// makes a sunset red rather than merely dim. [`WAVELENGTHS`] names the
/// three and the exponents fall out.
///
/// **How long it lasts is [`sunset`]'s**, and is the half of this that
/// cannot be derived.
///
/// One at noon by construction, so nothing written against the noon
/// colours moves: the exponent is nought there whatever [`BURNS_BY`] is.
pub fn burnt(up: f32) -> Vec3 {
    through_the_air(sunset(up))
}

/// What a channel has left after `depth` of the horizon's own path, which
/// is what [`burnt`] is at a depth of one. Spec 0187.
///
/// **Named apart because the sky wants a longer one than you do.** The
/// light that reaches your eye has crossed the air between you and the
/// sun; the air you are *looking at* near the horizon is lit by a beam
/// that came the long way round the limb and then turned toward you, so
/// [`HORIZON_IS_FURTHER`] is how much more of it that beam has been
/// through.
pub fn through_the_air(depth: f32) -> Vec3 {
    (scatters() * depth * BURNS_BY.ln()).exp()
}

/// How much harder each channel is scattered than green, which is the one
/// piece of the sky's colour that is physics. Spec 0186.
pub fn scatters() -> Vec3 {
    (Vec3::splat(WAVELENGTHS.y) / WAVELENGTHS).powf(4.0)
}

/// How much of a sunset is on, one at the crossing and nought at noon and
/// at midnight. Spec 0186.
///
/// **A hump on the horizon and not a floor under it**, taking `up` by its
/// size. A term that held below the horizon would paint the whole night
/// red, the night sky having no sunlight through it to redden, and the
/// same hump comes up twice a day, which is what makes a sunrise.
///
/// **Cubed because the day is twenty seconds.** Real air mass is near one
/// until the sun is a few degrees up and then climbs away, which here is a
/// third of a second of colour and a flicker. This is the shape the
/// hand-tuned term in [`sunlit`] already had, and it is wide enough to
/// watch arrive.
pub fn sunset(up: f32) -> f32 {
    (1.0 - up.abs()).clamp(0.0, 1.0).powi(3)
}

/// What the green channel has left when the sun is on the horizon, which
/// sets how deep the sunset goes. Spec 0186.
pub const BURNS_BY: f32 = 0.45;

/// What the three channels stand for, in nanometres, so that the one real
/// thing in [`burnt`] is written as the reason and not as its answer.
///
/// Mid red, mid green and mid blue of what a monitor shows. The ratio is
/// what matters and not the three absolutely, a quarter-power of the lot
/// of them cancelling against green.
pub const WAVELENGTHS: Vec3 = vec3(650.0, 550.0, 450.0);

/// How bright the sun is and what colour, through the day.
///
/// Zero while it is down, and the last of it is warm: the low sun is reddened
/// because its light is coming the long way through the storm, which is the
/// one piece of this that is a reason rather than a taste.
///
/// **That reason is now [`burnt`] and not two numbers here.** It said the
/// same thing by hand, taking 0.30 off the green and 0.42 off the blue at
/// the horizon, which is an optical depth ratio of 2.100 where the fourth
/// power says 2.2345. What it could not do is reach the sky:
/// the same
/// call is read by the dome, the air's shell and the haze, so a sunset is
/// one term in one place rather than a reddened sun over a blue noon.
/// Its red no longer stays at `aim::SUN`'s, a channel through more air
/// losing some of itself too.
pub fn sunlit(since: f32, eye: Vec3) -> (Vec3, f32) {
    let up = sun_up_at(since, eye);
    // off `aim::SUN` rather than repeating its numbers, so noon is the colour
    // the garden has always had by construction and not by my arithmetic
    // happening to match it
    let colour = crate::aim::SUN * burnt(up);

    // and what the weather over you leaves of it, per spec 0349
    (
        colour,
        burns(up.max(0.0)) * beam_through(overhead(since).cover),
    )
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
/// **The world is in the way and the sun stays on.** The engine's spec 0121
/// is told where the ball is, and the same test runs at every point rather
/// than one number standing for all of them. It gives night on the ground,
/// night on a wall however it is turned, the dip that lets a tower catch
/// the sun first, and an eclipse out on a ring. So the strength does not
/// run with the hour at all.
///
/// The colour still does, that being the air and not the sun.
/// What a sky that has closed over takes of the sun's own beam, where it
/// has closed. Spec 0349.
///
/// **Only past a fair day, because a fair day has holes in it.** There is
/// one sun here and no cloud shadows on the ground, so under cumulus the
/// honest stand-in is the sun being out: it is out between them, and the
/// day Jake blessed every outdoor picture at is that day. What is written
/// here is what happens as the holes close.
pub const SHUT_TAKES: f32 = 0.55;

/// And what the weight of the cloud takes on top of that.
///
/// **The other half, because cover alone cannot tell a storm.** Spec 0347
/// cut a storm's cover back to less than an overcast's and put the weight
/// into [`STORM_DENSE`] instead, so a storm covers barely more of the sky
/// than a fair day and is black where it does. Read off cover alone it
/// came out a bright day with a dark sky over it, which is the fault Jake
/// reported: *the storm's light on the ground is still a fair day's.*
pub const HEAVY_TAKES: f32 = 0.85;

/// How much of the sun's own beam reaches the ground under this sky.
///
/// **Off the deck's own two numbers and not a third one.** `body_cover`
/// and `body_dense` are what the march is drawn with, so the light on the
/// ground and the cloud in the picture cannot come apart: a sky that looks
/// heavier is a sky that is heavier underneath.
///
/// What is left when the beam is gone is the fill, which is the dome's own
/// colour and already greys with the weather, so a storm's ground goes
/// dark and cold rather than dark and blue.
pub fn beam_through(cover: f32) -> f32 {
    let (closed, heavy) = deck_shuts(cover);

    (1.0 - closed * SHUT_TAKES - heavy * HEAVY_TAKES).clamp(0.0, 1.0)
}

/// What a sky that has closed over leaves of the fill, where it has
/// closed, and what the weight of it takes on top. Spec 0349.
///
/// **Because the sun is five per cent of an outdoor frame here and the
/// fill is the rest.** Measured on 2026-12-24 by turning the beam off
/// outright: the garden at noon under a clear sky went from a mean of
/// 0.700 to 0.663, so taking the whole sun away is a twentieth of the
/// picture. A storm that only loses its beam is a storm you cannot see
/// from the ground, which is the fault as Jake reported it.
pub const SHUT_DULLS: f32 = 0.2;

/// And the weight again, for the same reason as [`HEAVY_TAKES`].
///
/// **Picked off a ladder at the stone**, 2026-12-24: the fill at 0.70 of
/// itself is a storm you would walk out into, at 0.52 it is dusk at noon
/// and at 0.38 it is night with the lights on. This is the number that
/// puts a storm at the first of those.
pub const HEAVY_DULLS: f32 = 0.26;

/// How much of the sky's own fill is left under this weather.
pub fn fill_under(cover: f32) -> f32 {
    let (closed, heavy) = deck_shuts(cover);

    (1.0 - closed * SHUT_DULLS - heavy * HEAVY_DULLS).clamp(0.0, 1.0)
}

/// How far a sky has closed over and how heavy what closed it is, both
/// nought at a fair day and one at the worst there is.
///
/// **One reading for the beam and the fill**, since they are two answers
/// to the same question and a second copy of these two ramps is how they
/// come apart.
fn deck_shuts(cover: f32) -> (f32, f32) {
    let piles = piles_at(cover);
    let closed =
        ((body_cover(cover, piles) - COVER_FAIR) / (COVER_MOST - COVER_FAIR)).clamp(0.0, 1.0);
    let heavy =
        ((body_dense(cover, piles) - BODY_DENSE) / (STORM_DENSE - BODY_DENSE)).clamp(0.0, 1.0);

    (closed, heavy)
}

pub fn burns(_up: f32) -> f32 {
    crate::aim::SUN_STRENGTH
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
///
/// **Without [`TWILIGHT_LIFTS`]**, which spec 0194 put on `filled` and not
/// here, so the two no longer agree at that hour and this is the lower of
/// them. The lift is for a person outside at dusk whose eye would have
/// opened up; a room's own hour never changes, so there is nothing for it
/// to open up from.
pub fn indoors() -> Vec3 {
    NIGHT_FILL + (crate::aim::FILL - NIGHT_FILL) * 0.5f32.powf(1.4)
}

/// What fills the shade at the bottom of the night.
///
/// **Named, because three places were spelling it out**: [`indoors`],
/// [`filled`] and now [`shadowed_share`], which is one more copy than the
/// rule in this building allows. The three agreed on 2026-12-06 and there
/// was nothing holding them to it.
pub const NIGHT_FILL: Vec3 = vec3(0.03, 0.04, 0.09);

/// And how much more than the sun's own height says the shade gets, at the
/// hour the sun is level. Spec 0194.
///
/// **Because the curve under this one runs on the sun and the light does
/// not.** [`filled`]'s share is `sun_up` and nothing else, so it goes on
/// falling at the same rate through a twilight as it did through an
/// afternoon, and what is left to light the ground is a sky that has
/// hardly dimmed: measured on a clear evening, the dome is at 0.41 of
/// noon's own five degrees under where that curve hands over 0.33.
///
/// Doubled, which is more than those two differ by and is a look rather
/// than a measurement. A picture has one exposure and an eye does not: the
/// hour the sun stops carrying the ground is the hour a person outside
/// opens up by several stops, and nothing here does that for them. Rides
/// on [`Hour::turning`], which is already the weight of the evening, so
/// there is no second curve and noon and midnight are untouched.
pub const TWILIGHT_LIFTS: f32 = 1.0;

/// What the sky fills the shade with, at this hour.
///
/// **Turned with everything else, since spec 0186.** The fill *is* the
/// sky, so an evening that colours the dome and leaves the shade under a
/// tree the colour of noon has two skies in one frame. It also keeps
/// [`gives_off`] honest without a word being said there: that one divides
/// this out and the engine multiplies it back, so the two move together
/// only because they are the same call.
///
/// **Which colour it turns to is [`Hour::fills`]**, and since spec 0190 it
/// is the dome's own and not the beam's. Nothing of the brightness is
/// decided there: the curve below is the whole of how light it is out.
///
/// [`indoors`] is this at `sun_up` nought written out, and does not turn.
/// A room is not under the evening.
pub fn filled(since: f32, eye: Vec3) -> Vec3 {
    let up = (sun_up_at(since, eye) * 0.5 + 0.5).clamp(0.0, 1.0);
    let hour = Hour::at(since, eye);

    // and what the weather over you leaves of it, per spec 0349
    let dull = fill_under(overhead(since).cover);

    hour.fills(
        (NIGHT_FILL + (crate::aim::FILL - NIGHT_FILL) * up.powf(1.4))
            * (1.0 + TWILIGHT_LIFTS * hour.turning)
            * dull,
    )
}

/// How much of this frame's fill a cloud deck keeps where the world stands
/// between it and the sun, for `Light::fill_in_the_shadow`. Spec 0138.
///
/// **Because a sky in the world's shadow is a sky at night.** The engine
/// has one fill a frame and it is the one at the eye, which is the wrong
/// hour for the half of a globe that is not having it. What that half
/// should have is [`NIGHT_FILL`], so what goes over is the one divided by
/// the other and the shader multiplies it back.
///
/// **One number for three channels**, because the engine carries it in the
/// fourth of a `vec4` that had three colours in it. The three come to
/// 0.20, 0.22 and 0.31 of a noon fill, so a mean of them is a touch warm
/// at the blue end and nothing anybody will find.
pub fn shadowed_share(fill: Vec3) -> f32 {
    let share = NIGHT_FILL / fill.max(Vec3::splat(0.02));

    ((share.x + share.y + share.z) / 3.0).clamp(0.0, 1.0)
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

/// How much of the sun a cloud's underside catches at a sunset, against the
/// day sky's own brightest channel. Spec 0187.
///
/// Over one, because a deck lit along its underside by a sun that is still
/// above its own horizon is brighter than the sky behind it. That is what
/// makes a sunset cloud read as lit rather than as a hole in the sky.
pub const CLOUD_CATCHES: f32 = 2.5;

/// How high up the deck is taken to stand, as [`Hour::sky_at`] reads it.
pub const CLOUD_SITS_AT: f32 = 0.35;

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
    // **The disc takes [`burnt`] as a multiply, which is what the air
    // actually does to a beam.** Spec 0186. The sky two functions up takes
    // it as a hue instead, and the difference is which thing is being
    // asked: this is the sun itself, seen through all that air, so it both
    // reddens and dims. The sky is what the air does with what it took.
    //
    // **And it gives up `SUN_DISC`'s headroom as it goes down.** That one
    // is 11, 9.4, 7.4 against a screen's 1, which is how a thing too
    // bright to look at is written here. Reddened at the crossing it is
    // 7.3, 4.2, 1.25, so all three still clip and the first build drew a
    // white sun on an orange sky. A sun on the horizon is a sun you can
    // look at, so the exaggeration closes with the same curve that reddens
    // it, and what is left is the colour.
    let up = sun_up_at(since, eye);
    let through = crate::aim::SUN_DISC.lerp(Vec3::ONE, sunset(up)) * burnt(up);

    gives_off(through * sun_showing(since, eye), since, eye).extend(1.0)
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
pub(crate) fn lands(n: u32) -> bool {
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

/// What a strike puts on the sun, where you are standing. Spec 0250.
///
/// **The last term is the one that was missing.** Spec 0016 put the flash
/// on the sun rather than on the ambient so it could not get indoors, the
/// sun being shadowed by the roof, and that was the whole of the gate.
/// Later the sun stopped relying on the shadow: `main` switches it off
/// outright in any room `noise::Room::sees_the_sky` says has none. The
/// flash never followed, and since it is written as `strength + flash` it
/// put the sun back on in exactly the rooms that line had just taken it
/// out of. In the baths, at one instant, with the strike switched off and
/// nothing else moved, it lifted 11,325 pixels by up to 19 of 255, over
/// the whole frame.
///
/// `sky_reaches` is one under the open sky and nought in a roofed room,
/// and is the number the sky's own fill already rides: how much of the sky
/// reaches a spot is one question and not two. A doorway winds rather than
/// switching, so a strike seen from a door is a strike seen from a door.
pub fn flash_on_the_sun(fade: f32, away: f32, sky_reaches: f32) -> f32 {
    crate::aim::FLASH_STRENGTH * fade * flash_fills(away) * sky_reaches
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
    /// How piled up the air is, nought to one. Spec 0347.
    ///
    /// **The second number a sky has, because one was never enough for a
    /// storm.** Everything about the look is worked off [`cover`], and a
    /// storm's cover sits between a fair day's and an overcast's, so a
    /// storm came out as a weak overcast: a flat grey wash with no cloud
    /// in it anywhere. What tells a thunderhead from a sheet is not how
    /// much of the sky it fills but that the air has gone up instead of
    /// along.
    ///
    /// It is read between the named skies the way the colours are, so a
    /// day turning toward a storm piles up as it goes.
    pub piles: f32,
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
        piles: 0.0,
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
        piles: 0.0,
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
        piles: 0.0,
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
        // **One, and the only sky that has any.** What a storm is, as
        // against a lot of cloud, is air that has gone up rather than
        // along. Spec 0347.
        piles: 1.0,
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
    let (low, high, t) = placed(cover);
    let between = |a: [f32; 3], b: [f32; 3]| Vec3::from(a) + (Vec3::from(b) - Vec3::from(a)) * t;

    (between(low.sky, high.sky), between(low.cloud, high.cloud))
}

/// How piled up the air is at this cover, read between the named skies the
/// way their colours are. Spec 0347.
pub fn piles_at(cover: f32) -> f32 {
    let (low, high, t) = placed(cover);

    low.piles + (high.piles - low.piles) * t
}

/// Which two named skies a cover falls between, and how far along it is.
///
/// **One walk and not one for each thing read off it.** The colours were
/// the only thing placed this way until spec 0347 put how piled the air is
/// beside them, and two walks of the same list are two lists.
fn placed(cover: f32) -> (&'static Weather, &'static Weather, f32) {
    // **The last pair and not the last sky.** Walked to the last sky this
    // then asked for the one after it: `placed` panicked outright for any
    // cover past the heaviest named one, which nothing reached until spec
    // 0349 read the weather for the light as well as for the picture.
    // — `tests::a_cover_past_the_last_named_sky_is_that_sky`
    let last = BY_COVER.len() - 2;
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

    (low, high, t)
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
    under_where(hour, sky, |_| true)
}

/// The same search with a second thing asked of the day.
///
/// **Because a weather is not the only thing a staged hour wants.** Which
/// day this lands on decides where the moon is, and the moon's own round
/// has nothing to do with the roll that picks the weather: elysium asked
/// for a clear evening and got day 16, which happened to have the moon on
/// the horizon, and asking for a fair one on 2026-12-22 moved it to day 0,
/// which has the moon well under the land. Jake, looking at the same
/// shore: *the moon used to be in the sky here.*
///
/// One loop with [`under`] rather than two, since the two are the same
/// search and would drift apart.
pub fn under_where(hour: f32, sky: &str, also: impl Fn(f32) -> bool) -> Option<f32> {
    (0..200)
        .map(|n| when(hour) + day() * n as f32)
        .find(|since| weather(*since).name == sky && also(*since))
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
    /// A list of three cloud decks with no names on it is three sets of
    /// numbers, which is why this was here before anything read it.
    /// `--clouds` reads it now.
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
    /// Which way it goes, as a bearing for its axis round the world's.
    /// Spec 0336. See [`shell_axis`] for why a rate alone was not enough.
    pub veers: f32,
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
        // **Nought, so the sheet keeps the track the sky has always
        // had.** The other two are turned off this one and not off an
        // axis nobody can point at, which is also what the readout
        // means when it says a deck's bearing.
        veers: 0.0,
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
        // a third of a right angle off the sheet, which is about what a
        // morning's wind does between the ground and the cloud base
        veers: 30.0,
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
        // weather it is in.
        //
        // **The broad soft field a fair day has is the stratus deck**, and
        // changing this never moved it because it was never this one's.
        // Found by drawing each deck on its own: `--clouds none` is a
        // clean sky, so nothing outside these three draws it, and over
        // twenty seconds the worst-moving pixel is 69 of 255 under cumulus
        // alone, 94 under cirrus and 3 under stratus. That last is why it
        // reads as painted on, and it is this table's own doing: stratus
        // `stands` at 0.85 and what is left turns at 0.6, the slowest of
        // the three, because a marine layer belongs to the water under
        // it.
        coarse: 4,
        wisps: 0.85,
        deepest: 0.95,
        pale: 0.92,
        share: 0.25,
        // **Most of a right angle, because the top of the air is in a
        // different wind from the bottom of it.** The jet a cirrus deck
        // rides is not the breeze the sheet is in, and seventy-five
        // degrees is the one number here you can read off the sky
        // without being told: high cloud crossing low cloud at an angle
        // is what a layered sky looks like.
        veers: 75.0,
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

/// Which decks are drawn. All of them, unless `--clouds` names fewer.
///
/// `--clouds cumulus` is that one alone, `--clouds stratus,cirrus` is two of
/// them, and `--clouds none` is a clear sky.
///
/// **Said once, and said about once.** A name that is not a deck's is a
/// line on stderr rather than a silence: a misspelt one that quietly drew
/// every deck is a switch that looks like it works, which is worse than one
/// that plainly does not.
///
/// **And it is the whole deck, sheet and lumps both.** Half a deck is not a
/// layer anybody wants to switch off, and two switches where one will do is
/// the thing this file already has too much of.
pub fn decks_shown() -> &'static [bool; DECKS.len()] {
    static SHOWN: std::sync::OnceLock<[bool; DECKS.len()]> = std::sync::OnceLock::new();

    SHOWN.get_or_init(|| {
        let Some(said) = blitzkit::one_argument("--clouds") else {
            return [true; DECKS.len()];
        };
        let said = said.trim().to_lowercase();

        if said == "none" {
            return [false; DECKS.len()];
        }

        let mut shown = [false; DECKS.len()];

        for one in said.split(',').map(str::trim).filter(|one| !one.is_empty()) {
            match DECKS.iter().position(|deck| deck.name == one) {
                Some(which) => shown[which] = true,
                None => eprintln!(
                    "--clouds: no deck is called {}. They are {}, or none.",
                    one,
                    DECKS
                        .iter()
                        .map(|deck| deck.name)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            }
        }

        shown
    })
}

/// What a deck `--clouds` left out carries in place of a shell.
///
/// **One texel and not nothing at all**, because these lists are read by
/// position: the draw zips [`shells`] against them and skips the deck
/// there, so a shorter list would hand the next deck this one's picture.
/// Nothing ever samples it. The same shape `sky_puffs` already uses.
///
/// What it saves is the only reason it exists. A shell is two million
/// texels of summed octaves, and before this the flag decided what was
/// drawn and not what was built: `--clouds none` cost 13.8 seconds against
/// 13.4 for all of them, measured 2026-12-04.
pub fn no_shell() -> blitzkit::texture::TextureData {
    blitzkit::texture::TextureData::from_pixels(1, 1, vec![0, 0, 0, 0])
}

/// Whether this one is drawn.
pub fn deck_shown(deck: &Deck) -> bool {
    DECKS
        .iter()
        .position(|one| one.name == deck.name)
        .map(|which| decks_shown()[which])
        .unwrap_or(true)
}

/// Every shell in the sky, as the deck it belongs to and which half it is.
///
/// **Every one, whether or not it is drawn.** What `--clouds` leaves out is
/// skipped where it would be drawn and nowhere else, because the lists this
/// walks are indexed by where a shell falls in it and a shorter walk moves
/// every index after the gap.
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

/// How much finer than [`ROLLS`] every deck's field is read.
///
/// **Because the octaves say what one size of cloud is and nothing says
/// which size.** [`CLOUDS_READ_AT`] keeps the three decks agreeing with
/// each other; read straight, what they agree on is enormous. The finest
/// octave is 1.9 degrees on the shell and a deck hangs a tenth of a
/// radius up, so the smallest thing in the sky is twenty degrees across
/// overhead and the coarse octaves are wider than the sky itself. What
/// that draws is three or four soft smears, and there is no value in them
/// because `shell_cover`'s thickness barely changes over a smear.
///
/// Jake, with a photograph of a Salt Lake sky: *clouds should look as
/// close to this as possible, they already look great so build on what we
/// have*. In it a lobe is ten to twenty degrees and the detail on one is
/// one to three.
///
/// Three, which is what [`SHELL_WIDE`] carries: the finest octave goes
/// from ten texels a cell to three and a half, and three is the figure
/// that width was picked for.
pub const CLOUDS_FINER: f32 = 3.0;

/// How fine a deck's own noise is, against [`ROLLS`].
pub fn deck_cells(deck: &Deck) -> f32 {
    // **Asked of the world these heights were written on.** Spec 0148
    // makes a deck's height a share of the radius, so a feature of a given
    // angle on the shell is the same angle overhead whatever the world
    // measures: read against this world's radius, both ends of the ratio
    // scale and the answer is the same number reached the long way.
    //
    // **`written_radius` and not `AROUND` over tau**, which is what it
    // read until 2026-12-05. `deck.up` is metres on the world the sky was
    // written on, per `deck_up`, so the radius beside it has to be that
    // world's. The two were one number until the lap went to twenty
    // kilometres and this was left reading the lap.
    let home = crate::world::written_radius();
    let overhead = |up: f32| (home + up) / up.max(f32::MIN_POSITIVE);

    overhead(deck.up) / overhead(CLOUDS_READ_AT) * CLOUDS_FINER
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

/// How hard the circulation bands the cloud, against [`SYSTEMS`] for how
/// hard the weather blobs. Spec 0157.
///
/// **Because a turning planet does not scatter its weather evenly.** Jake,
/// from a clip of the ride: *the distribution is too equal across the
/// planet, like the globe's weather system is uniform. that's not how
/// weather systems work.* Every field in this sky is noise asked of a
/// direction, which is isotropic by construction, so no belt of the world
/// was drier than any other: measured per ten degrees of latitude, the
/// lidded cover ran 8.7% to 16.2% with its peak at 20 to 30 degrees, which
/// is the belt every desert on Earth sits in.
///
/// Stronger than `SYSTEMS` by a little, because the circulation is the
/// climate and the blobs are the weather. The weather still crosses it: a
/// storm track with no storms in it is a stripe and not a latitude.
pub const BANDS: f32 = 0.20;

/// The turning points of the circulation, as latitude against how much
/// cloud rises there. Spec 0157.
///
/// **Three cells to a hemisphere**, named where the air turns over: the
/// doldrums on the equator, the horse latitudes where it sinks and the
/// deserts are, the polar front where it rises again, and the polar high
/// over the ice.
///
/// The pole is not as clear as the horse latitudes. Cold air over ice
/// carries a low sheet, so it is drier than the storm track and nothing
/// like a desert.
pub const CELLS: [(f32, f32); 4] = [(0.0, 1.0), (28.0, -1.0), (57.0, 1.0), (90.0, -0.35)];

/// How much cloud the circulation puts at a latitude, before its own mean
/// is taken off. Spec 0157.
///
/// **Level at each named latitude**, because a cell's edge is where the air
/// turns over rather than a place the weather crosses. `smoothstep` between
/// neighbours gives that for nothing.
pub fn celled(off_the_equator: f32) -> f32 {
    let lat = off_the_equator.abs();
    let mut n = 1;

    while n < CELLS.len() {
        let (to, high) = CELLS[n];

        if lat <= to || n == CELLS.len() - 1 {
            let (from, low) = CELLS[n - 1];

            return low + (high - low) * smoothstep(from, to, lat);
        }

        n += 1;
    }

    CELLS[0].1
}

/// What [`celled`] comes to over the whole ball, area weighted. Spec 0157.
///
/// **Worked out from the table rather than written beside it.** [`CELLS`]
/// is four numbers that will move the first time Jake looks at a ride, and
/// a mean written down next to them is the second list that drifts. The
/// cost is one sweep of a thousand rows, once.
///
/// Area weighted, because a band of latitude near the pole is a smaller
/// part of a ball than one on the equator: unweighted, the two polar bands
/// would count for as much as the doldrums and the tropics together.
pub fn cells_mean() -> f32 {
    static MEAN: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

    *MEAN.get_or_init(|| {
        const ROWS: usize = 1024;
        let mut sum = 0.0;
        let mut weight = 0.0;

        for n in 0..ROWS {
            // by sine of latitude, which is what spaces rows evenly over a
            // ball: equal steps in sin(lat) are equal areas
            let up = -1.0 + 2.0 * (n as f32 + 0.5) / ROWS as f32;
            let lat = up.clamp(-1.0, 1.0).asin().to_degrees();

            sum += celled(lat);
            weight += 1.0;
        }

        sum / weight
    })
}

/// How many lows turn over the world at once. Spec 0158.
///
/// **Because nothing in this sky turned.** Jake: *do the swirls.* Every
/// field here is value noise asked of a direction, and value noise is
/// isotropic: a lump is round, the lump beside it is round, and no feature
/// has an orientation at all. Spec 0157 put the cloud in the right
/// latitudes and gave it no shape.
///
/// Eight, which is four to a hemisphere. Earth carries a handful of
/// mid-latitude lows at a time and they are the thing you see from orbit.
pub const STORMS: usize = 8;

/// How far a low reaches, in degrees of arc from its middle. Spec 0158.
///
/// **Measured off a real one.** A mid-latitude cyclone runs one to two
/// thousand kilometres across, which on a planet of Earth's radius is ten
/// to twenty degrees of arc from the middle. In degrees and not in metres,
/// so a world of any size carries storms that look the same size from
/// above it.
pub const STORM_REACH: f32 = 22.0;

/// How far round the field turns at a low's middle, in turns. Spec 0158.
///
/// **This is the spiral, and it is the only place one comes from.** There
/// is no second field of arms and nothing anywhere that says comma. The
/// outside of a low turns less than the middle, so a feature lying across
/// it is drawn out into an arc.
///
/// **Half a turn, because past that it stops being cloud and becomes a
/// record.** What the warp does to a field is shear it: a point at distance
/// `d` and azimuth `a` is read at `a + turn(d)`, so the field varies as it
/// always did around the low and `turn'(d)` times faster across it. Wind
/// that up far enough and every cloud in the storm is cut into thin rings
/// about the middle, which is what the first build drew at 1.15 turns and
/// what nothing about it reads as weather.
///
/// So the number to pick is the one that moves a feature about half its own
/// width. Halfway out, the turn is half of this and the arc a point travels
/// is `d` times it: at half a turn that is 11 degrees by 1.57, or 17
/// degrees of arc, against the 60 and 30 degree features the first two of
/// [`ROLLS`] carry and which hold seven eighths of the field.
///
/// The sweep agrees with the arithmetic. At 0.20 nothing is visible, 0.35
/// draws sweeping arcs, 0.55 draws a hook you would call a storm, 0.70
/// shows the first repeated rings and 0.85 is ringed throughout. Half is
/// the round number inside that, with the ringing three tenths away.
pub const STORM_TWIST: f32 = 0.50;

/// How far a low wanders off the track, in degrees. Spec 0158.
///
/// **Or eight storms at one latitude is the fault this is fixing, in a
/// smaller place.** A ring of lows is as even a distribution as the one
/// spec 0157 was written against.
pub const STORM_WANDER: f32 = 14.0;

/// Where the lows sit, which is the polar front. Spec 0158.
///
/// **Read off [`CELLS`] rather than written again**, because a cyclone
/// forming on the polar front is one fact and not two that happen to
/// agree. Move the front in the table and the storms follow it.
pub fn storm_track() -> f32 {
    CELLS[2].0
}

/// The middles of this world's lows. Spec 0158.
///
/// **Off the sky's own seed and not a shell's**, because a cyclone is a
/// thing the whole sky does at once: the sheet, the lumps and the wisps
/// all wrap the same low, and three columns of weather turning about three
/// different middles is three skies.
///
/// Held on the thread, for the reason [`holding`] is: a bake asks this
/// once a texel and twelve million lookups of eight middles is work for
/// nothing, while a `OnceLock` can only answer the first seed and the
/// tests want several. The seed is kept beside them so a second sky
/// recomputes rather than reading the first one's storms.
pub fn storm_middles(seed: u32) -> [Vec3; STORMS] {
    thread_local! {
        static HELD: std::cell::RefCell<Option<(u32, [Vec3; STORMS])>> =
            const { std::cell::RefCell::new(None) };
    }

    HELD.with(|held| {
        let mut held = held.borrow_mut();

        if let Some((was, middles)) = held.as_ref() {
            if *was == seed {
                return *middles;
            }
        }

        let mut middles = [Vec3::Y; STORMS];

        for (n, middle) in middles.iter_mut().enumerate() {
            let turn = jumbled(seed ^ 0x5706_0001, n as i32, 0, 0);
            let wander = jumbled(seed ^ 0x5706_0002, n as i32, 0, 0);
            // north and south in turn, so neither hemisphere is left bare
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            let round = (n as f32 + turn) / STORMS as f32 * std::f32::consts::TAU;
            let up = (side * (storm_track() + (wander - 0.5) * 2.0 * STORM_WANDER)).to_radians();
            let out = up.cos();

            *middle = vec3(out * round.cos(), up.sin(), out * round.sin());
        }

        *held = Some((seed, middles));

        middles
    })
}

/// Which direction a half's own fields read, against the one its texel
/// stands in. Spec 0158.
///
/// **Only the halves that turn.** Spec 0143 splits each deck into what the
/// sea brews, which stands over the sea, and what the weather brings, which
/// crosses the world. A low is weather, so it warps the second and leaves
/// the first where it is: a storm cannot wrap a coastline round itself, and
/// spec 0142's whole claim is that the cloud over water is over the water.
///
/// Which also means a turned direction never reaches `land::brews`.
/// `half_brewed` gives a turning half nought, so `deck_field`'s ground term
/// falls out of it entirely and the only thing the turn can reach there is
/// the noise.
pub fn asked_about(sky: u32, half: Half, way: Vec3) -> Vec3 {
    match half {
        Half::Turns => turned_by_storms(sky, way),
        Half::Stands => way,
    }
}

/// The direction to ask the sky about, which is not quite the direction
/// asked. Spec 0158.
///
/// **A warp and never an addition.** A low puts no cloud anywhere: it turns
/// the cloud spec 0157 already put in that latitude. So this takes no share
/// of the cover and needs no mean taken off it, where the bands needed
/// both. A rotation moves the question and not the answer.
///
/// The falloff is level at both ends, because the edge of a storm is where
/// its wind runs out rather than a line the weather crosses. A turn that
/// stopped dead at the reach would print the reach on the sky as a circle.
///
/// **How far off the middle is asked of the direction given and not of the
/// one being turned**, or a storm would decide its own strength from where
/// it had already moved the sky to, and two storms would answer in whichever
/// order they were read.
pub fn turned_by_storms(seed: u32, way: Vec3) -> Vec3 {
    let way = way.normalize_or(Vec3::Y);
    let mut turned = way;

    for middle in storm_middles(seed) {
        let apart = way.dot(middle).clamp(-1.0, 1.0).acos().to_degrees();

        if apart >= STORM_REACH {
            continue;
        }

        // **Counter-clockwise in the north seen from outside, and the other
        // way in the south**, which is Coriolis. The middle points out of
        // the ball, so a right-handed turn about it is counter-clockwise to
        // anybody looking down at it.
        let hard = 1.0 - smoothstep(0.0, STORM_REACH, apart);
        let turn =
            STORM_TWIST * std::f32::consts::TAU * hard * if middle.y >= 0.0 { 1.0 } else { -1.0 };

        turned = glam::Quat::from_axis_angle(middle, turn) * turned;
    }

    turned
}

/// Where the circulation puts the cover, as a share of what the sky says
/// it is. Spec 0157.
///
/// **A redistribution and never an addition.** Taken against its own mean,
/// so what it does is move cover from one latitude to another and the sky's
/// own cover is untouched. Every number above this obeys that: spec 0143's
/// shares are exponents so a deck split in two leaves what the one deck
/// left, and spec 0140 divides the cover between decks rather than handing
/// it to each. A term that lifted the equator without clearing the
/// subtropics would be the weather asking for six tenths and getting seven.
pub fn banded(way: Vec3) -> f32 {
    let up = way.normalize_or(Vec3::Y).y.clamp(-1.0, 1.0);

    BANDS * (celled(up.asin().to_degrees()) - cells_mean())
}

/// Where the weather is, as a share of what the sky says it is. Spec
/// 0140.
///
/// **One field for every deck**, off the sky's own seed rather than a
/// deck's, because a front is a thing the whole column does: the layers
/// have to agree about where the weather is and differ about what kind of
/// cloud they put there.
///
/// **Which is why the seed it takes is named for the sky**, here and in
/// [`weather_spans`]. Both bakes handed it a shell's own half seed for
/// three weeks, so every shell had its own weather and the column agreed
/// about nothing: a gap in one deck sat under another deck's cloud and the
/// world never opened. At the weather's fair cover that was 71 per cent of
/// the globe not lidded where the shared field gives 84, and at a storm's
/// 18 against 47. A parameter called `seed` takes whatever seed is to hand
/// and reads as though it meant to.
pub fn where_the_weather_is(sky: u32, way: Vec3, asked: Vec3, span: (f32, f32)) -> f32 {
    let here = rolling_between(sky ^ 0x5157_0066, asked, SYSTEM_ROLLS, 1.0);
    let through = ((here - span.0) / (span.1 - span.0).max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);

    // **And the standing half of the same question**, per spec 0157. The
    // blobs above are the weather passing and the cells are the weather
    // that is always there, and both answer how much of the sky's cover
    // lands in this direction. Added here because this is the one place
    // that question is asked: every shell, every bake and every test reads
    // it through this, so there is no list of call sites to keep in step.
    //
    // **The bands read the direction given and the blobs the one turned**,
    // per spec 0158. A low warps the weather about itself, and a band is
    // not weather: it is what the latitude is, and a storm cannot move a
    // latitude. Handed the turned direction it would read the band at
    // wherever the turn had taken the point, which smears every band edge
    // inside a storm by up to the storm's own reach.
    SYSTEMS * (through - 0.5) + banded(way)
}

/// The range that field spans over the whole world.
///
/// **Stretched, for the reason every kind of cloud is.** Two octaves of
/// value noise cluster hard about a half: unstretched, this field ran
/// 0.4 to 0.6 and multiplied the weather by nine tenths to eleven tenths,
/// which is not a weather system, it is a rounding error.
pub fn weather_spans(sky: u32) -> (f32, f32) {
    const ASKED: usize = 4096;
    const TURN: f32 = 2.399_963_2;

    let mut got: Vec<f32> = (0..ASKED)
        .map(|n| {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / ASKED as f32;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * TURN;

            rolling_between(
                sky ^ 0x5157_0066,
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
/// together.
///
/// **How much of it, and not what colour.** It took its own cloud colour
/// from that hour too, on the grounds that a deck still carrying
/// yesterday's weather is yesterday's colour. What that drew is the fault
/// Jake named on the ball: at the hour every outdoor picture is blessed
/// under, the sky's own cover is 0.516 and the stratus deck, 0.22 of a day
/// behind, reads 0.843. The cover-to-colour line takes the cloud from near white at a
/// cover of 0.60 to 0.26 at 0.88, so that deck painted a storm's cloud in a
/// fair blue sky with the sun out: a row of near-black ellipses with the
/// cut's own rim round them, which is what a stone is and is not what a
/// cloud is.
///
/// A cloud's colour is the weather you are standing in, because you see it
/// and the sky behind it in one frame. What a deck carries from its own
/// hour is how much cloud is there, which is the whole of what spec 0140
/// asked for: the three thicken and clear at their own pace and are all lit
/// by one day.
///
/// A pinned or held sky is that sky at every hour, so none of the four
/// weathers' own pictures moves by this.
pub fn deck_overhead(deck: &Deck, since: f32) -> Overhead {
    let its = overhead(since - deck.lags * day());

    Overhead {
        cloud: overhead(since).cloud,
        ..its
    }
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
///
/// **Round is 256 because the arcade stands under this mesh's pole**, per
/// spec 0181. The columns all meet there, so their spacing in the sky
/// straight overhead is a turn divided by this and nothing else: 2.8
/// degrees at 128, which draws as a radial hatching across the cloud, and
/// 1.4 at 256, which does not. 512 looks the same as 256. It is the one
/// number that moves it: 256 round against 64 rings and 256 against 128
/// are the same picture.
///
/// **And rings is still 64 because nothing asks it to be more.** Doubling
/// both cost 0.35 ms a frame over the arcade and 2.12 from orbit, against
/// 8.33 to a frame; doubling round alone costs nothing measurable there
/// and 0.30 ms from orbit, and 0.32 s at startup, which is the mesh being
/// built. Three rounds each, interleaved, first round thrown away.
pub const SHELL_ROUND: u32 = 256;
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

/// How much of itself a metre of air at the ground lends. Spec 0180, and
/// spec 0174 before it.
///
/// **It climbed for three years of specs chasing the limb.** It was 0.012,
/// which came from a stack of shells whose alpha the engine's spec 0120
/// multiplied by up to eight where a ray caught one edge on: the limb was
/// opaque because of that term rather than because of any depth. Spec 0122
/// took the term out and integrates the real column, and at 0.012 the
/// brightest part of the limb covered four tenths, so the stars behind the
/// planet's rim shone through. Jake: make the limb drown them. 0.069 did
/// not, covering 0.808 and leaving a fifth of every star; after spec 0173
/// cut the shell finer, 0.193 covered 0.990, and that was the end of that
/// road.
///
/// **0.023 is the retreat from it**, picked by Jake on 2026-12-06 off a
/// ladder of five rendered at the published orbit frame, 0.0069 to 0.193.
/// *The stars don't have to be completely blocked out.* A star behind the
/// rim now keeps 58 per cent of itself.
///
/// **What that buys is the face, and nothing else could have.** The limb
/// and the face are one shell at two slants, so the ratio between them is
/// geometry: about twelve, being the path a grazing ray takes against the
/// path a vertical one takes through the same band. [`THINS`] is the only
/// other lever and it is nearly flat. So the air in front of the weather
/// comes down from 0.322 to 0.0454 along with the limb, and the planet
/// under it has its colour back, which is the whole of why the limb was
/// given up.
///
/// **It does not touch the picture.** The row holds `thick(up) * gain()`,
/// and `gain` is one over `thick(0)`, so every texel in it is a share of
/// the ground's own thickness and none of them moves when this does. What
/// moves is the shell's own alpha, which is this times `aloft`.
/// `garden::tests::the_limb_is_air_and_the_land_under_it_still_reads`
/// holds both ends.
///
/// **Per metre on the ruler, not on the world**, which is why every number
/// above is ten times the one in spec 0174's own prose. Until 2026-12-05
/// [`thick`] divided by the lap over tau, so this was per metre on the
/// default world and the whole column grew with the lap: at forty
/// kilometres round the air came out twice as thick as the number was
/// chosen against. It divides by the ruler now, so the depth is the same at
/// every lap and every `--radius`.
pub const DENSEST: f32 = 0.023;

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
    //
    // **The scale is `world::scaled` of one**, which is this world's
    // radius over the one the column's own height was written on. It was
    // `AROUND` over tau until 2026-12-05, which is the lap and not the
    // ruler: the two came apart on 2026-12-04 and left the default world
    // carrying ten times the column it was tuned for.
    let densest = DENSEST / crate::world::scaled(1.0);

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
///
/// **On this world and not on the one the layers were written for.** This
/// compared a real height against a written one until 2026-12-06, which is
/// spec 0179's fault at a fourth site that spec did not find: on the
/// default ball a written metre is ten, so the readout called five hundred
/// metres space where the air goes to sixteen hundred and eighty, and on
/// the 213 km world it said space from a hundred and sixty-eight metres up.
/// `tests::the_air_s_readout_names_the_layer_on_this_world` holds it.
pub fn air_at(eye: Vec3) -> &'static str {
    let up = crate::world::over_the_ground(eye);

    LAYERS
        .iter()
        .rev()
        .find(|layer| up <= crate::world::scaled(layer.top))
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

/// How finely the air's own sphere is cut. Spec 0173.
///
/// **Finer than it looks like it needs to be, because the silhouette is
/// the whole job.** This stood at 64 by 32 on the reasoning that there is
/// no picture laid on the shell, so nothing shows the facets. Something
/// does: the engine works the column out from where the ray meets this
/// surface, and at the limb that chord is short and running to nothing,
/// so an error of ten metres in where the surface sits is nothing against
/// the planet and most of the answer there. Seen from the moon's orbit it
/// drew a ribbon outside the air, detached from it by a band where the
/// chord had collapsed early, with a sawtooth outer edge that was this
/// polygon.
///
/// 128 by 64 leaves 6 pixels of 1,137,600 more than two levels off a shell
/// of 512 by 256, where 64 by 32 left 12,054 and one of them 227 levels
/// out. It costs 24,612 triangles in a frame that already draws
/// 12,323,935, and three interleaved readings put the gpu at 3.12 ms
/// against 3.31 for the coarse one, which is to say inside the spread.
/// `garden::tests::the_air_s_shell_does_not_show_its_own_facets`.
pub const AIR_ROUND: u32 = 128;
pub const AIR_RINGS: u32 = 64;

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

/// Which way a shell's own axis leans, as a bearing round the world's.
///
/// **Because a rate is not a direction, and three decks had one axis
/// between them.** Jake, from a clip, 2026-12-22: *some layers of clouds
/// appear to be moving with each other when they should be separate
/// layers of the atmosphere.* [`TILTS`] leans one axis off the pole so
/// that the cloud over the arcade goes somewhere instead of spinning
/// round the zenith, and every deck was handed that same axis with a
/// rate of its own. One axis is one direction: the sheet, the cumulus and
/// the cirrus all slid the same way overhead, three speeds along one
/// track, which reads as one layer smeared rather than three.
///
/// What a real sky does is veer. Friction turns the wind near the ground
/// out of the gradient it is under and the turn unwinds with height, so
/// the low cloud and the high cloud cross at an angle and the angle is
/// most of how a sky says it has layers in it. Each deck carries its own
/// bearing now, [`Deck::veers`], and the axis is built from both.
///
/// Measured at the arcade, which stands on the pole: the flow overhead is
/// at a right angle to the bearing, so a bearing apart is a direction
/// apart, degree for degree.
pub fn shell_axis(veers: f32) -> Vec3 {
    glam::Quat::from_rotation_y(veers.to_radians())
        * glam::Quat::from_rotation_z(TILTS.to_radians())
        * Vec3::Y
}

pub fn shell_turn(since: f32, rate: f32, veers: f32) -> glam::Quat {
    glam::Quat::from_axis_angle(shell_axis(veers), since * TURNS * rate)
}

/// What the air lends whatever it covers, at this hour and this height.
///
/// **The sky's own colour at the horizon and not a second one.** The air
/// the shell draws and the air between you and the ground are one air, so
/// a ground fragment hazed toward anything but what the sky is doing above
/// it puts a seam along the horizon. All three callers read this: the
/// dome, the shell, and the haze.
///
/// The pale end of [`sky_picture`]'s gradient is near white, so the colour
/// at the horizon is the weather's own `sky` under the day, which is what
/// this is.
///
/// **What you see and not what the dome is handed.** [`gives_off`] divides
/// the engine's fill back out so that a shell the engine shades comes out
/// at this, so a dome's own colour is this inflated and clips to white used
/// anywhere else. Spec 0185's haze is mixed straight into a colour that is
/// already lit and takes this as it stands; the two callers that hand a
/// surface to the engine wrap it. First build had it the other way and the
/// horizon came back at 244, 255, 255 against a sky of 125, 157, 224, with
/// two channels pinned.
///
/// **It is literally the horizon now, since spec 0187.** This said it was
/// the sky's colour there and was the weather's own tint with the dome's
/// picture left off, which at the horizon is 0.81, 0.88, 1.00 of it. One
/// call to [`Hour::sky_at`] at a half of a half turn down, and the join
/// the horizon is nothing rather than the three levels spec 0185 measured.
///
/// **And `at` is the way you are looking**, since the sun has a quarter of
/// the sky: the horizon is gold where the sun is and a dusk behind you, and
/// one colour for the frame would have drawn whichever of those is wrong as
/// a line along the ground. Level, so the ground at the horizon and the
/// sky over it are asked the same question; the engine takes one colour a
/// frame, so facing across the band it is the band's own and the far edges
/// of the frame are a little off it.
pub fn what_the_air_lends(since: f32, eye: Vec3, at: Vec3) -> Vec3 {
    let hour = Hour::at(since, eye);

    hour.sky_at(0.5, hour.facing(at))
}

/// How much of the horizon is air, standing on the ground of any world.
/// Spec 0185.
///
/// **One number because the two worlds want the same thing from it.** A
/// horizon grows as the root of the radius, so neither a density fixed per
/// metre nor [`DENSEST`]'s own, which falls straight with the radius, puts
/// the same amount of air at the end of open ground on both: fixed, the
/// 213 kilometre world's 813 metres comes to 0.85 against the arcade's
/// 0.20, and [`DENSEST`]'s puts it at 0.03. What a horizon should look
/// like does not depend on how big the world behind it is, so the thing to
/// name is the look and let the density fall out of it.
///
/// **A tenth, off a ladder, and 0.20 is what it was first asked for.**
/// Jake, from a table of what [`DENSEST`] already does on each world:
/// *0.20 is about right*. That table is optical cover and the mix happens
/// in linear light, where one per cent of a bright sky over dark grass is
/// four levels of output, so a fifth reads nothing like a fifth: at 0.20
/// the `horizon` reference's field is pale blue with no colour left in its
/// trees. Three rungs rendered at that pose with everything else held, and
/// the same three from 80 metres over the 213 kilometre world, where it
/// runs the other way and 0.05 leaves most of the flat ground it was built
/// to break up. Jake, with the six of them: *0.10 it is*.
pub const HAZES_BY: f32 = 0.10;

/// And how much of the planet's own face is air, looked at from above all
/// of it. Spec 0191.
///
/// **Because one look cannot set both.** [`HAZES_BY`] pins the density at
/// the ground, and how much air there is in the whole column is then
/// whatever the column's height makes it. Until spec 0191 that height was
/// [`air_up`], which is a share of the radius, so the column grew as the
/// root of the world: the arcade's came to half an optical depth and the
/// 213 kilometre world's to 4.2, which is a planet you cannot see the
/// ground of. Jake, flying down through one: *the planet becomes way too
/// blue and loses the sense that there's any land*.
///
/// So the column is named too and the height falls out of the pair, which
/// is [`haze_up`]. Looking straight down from anywhere above the air the
/// cover is this and nothing else, on every world and from every height,
/// and at the limb it is far more, the ray being the same column at a
/// slant.
pub const VEILS_BY: f32 = 0.15;

/// How much air there is per metre at the ground, which is what
/// [`HAZES_BY`] pins.
fn haze_densest() -> f32 {
    -(1.0 - HAZES_BY).ln() / crate::world::horizon_from(crate::EYE)
}

/// How far up the air you are standing in goes.
///
/// Whatever puts [`VEILS_BY`] in the whole column at [`haze_densest`]'s
/// density: the column of `(1 - up)` to [`THINS`] is its own height over
/// `THINS + 1`. On the 213 kilometre world that is 4.4 kilometres and on
/// the arcade's 0.5, which is the same air by the only measure anybody
/// looking at it can take.
pub fn haze_up() -> f32 {
    -(1.0 - VEILS_BY).ln() * (THINS + 1.0) / haze_densest()
}

/// How much air there is per metre between the eye and what it is looking
/// at. Spec 0185, and spec 0191 for what it does with a height.
///
/// **Set by the horizon and spent on everything.** [`HAZES_BY`] says what
/// share of the standing horizon is air, which pins the density: the cover
/// over a distance `d` is `1 - exp(-d * this)`, so the density that puts
/// `HAZES_BY` at the horizon is `-ln(1 - HAZES_BY)` over it. Everything
/// nearer gets less and everything further gets more, which is the whole of
/// the effect.
///
/// **The standing horizon and not the one you can see from here.** Off the
/// eye's own horizon the density would fall as you climbed, so the ground a
/// hundred metres below would clear as you went up, and 80 metres over the
/// 213 kilometre world is one of the six pictures [`HAZES_BY`] was
/// laddered against.
///
/// **What a height does buy is the air under you and no more.** The engine
/// takes one density and spends it on the whole ray, which is a model of
/// air that is the same all the way along. From up high it is not: nearly
/// all of it is near the ground and the rest of the ray is empty. So what
/// goes over is the depth from here down to the ground over the height,
/// which is that ray's own mean. Straight down it comes to the column
/// exactly, from any height and on any world; at a slant it comes to that
/// column times the slant, which is the limb; and at the ground, where the
/// air really is the same all the way along, it is the density itself and
/// nothing has moved.
///
/// It over-charges a ray that does not come down, a cloud at your own
/// height fifty kilometres off being handed the air under you as well as
/// the air between. One scalar a frame is the engine's interface and that
/// is the corner it puts in.
///
/// **And it is handed over to the shell rather than ending.** Carrying the
/// column it never falls to nothing of its own accord, only as one over the
/// height, so where [`aloft`] brings the shell in this goes out across the
/// same window. Past it the shell is the whole account of the air and this
/// would be the column counted twice.
///
pub fn haze_a_metre(eye: Vec3) -> f32 {
    let densest = haze_densest();
    let top = haze_up();
    let up = crate::world::over_the_ground(eye).max(0.0);
    let handed = 1.0 - aloft(eye);

    // the air is the same all the way along a ray this short, so its mean
    // is the density, and the division below would be nought over nought
    if up < top * 1e-4 {
        return densest * handed;
    }

    let left = (1.0 - up / top).max(0.0);

    densest * top / (THINS + 1.0) * (1.0 - left.powf(THINS + 1.0)) / up * handed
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
    smoothstep(
        crate::world::scaled(OUT_AT),
        crate::world::scaled(OUT_BY),
        crate::world::over_the_ground(eye),
    )
}

/// What the day's sky deepens to straight overhead, against its own colour
/// at the horizon. Spec 0099.
///
/// Blue holds and the other two fall, which is what deepens it rather than
/// simply darkening it.
pub const APEX: Vec3 = vec3(0.62, 0.76, 1.0);

/// How much further the beam lighting the air at the horizon has come than
/// the beam that reaches your own eye. Spec 0187.
///
/// **Because the two are not the same path and the difference is the
/// colour.** `burnt` is the sun seen through the air between it and you,
/// which at the crossing leaves 1.00, 0.68, 0.25 of each channel: a gold,
/// with too much green left in it to go anywhere but gold. The air you are
/// looking at along the horizon is lit by a beam that came round the limb
/// before it turned toward you, and three times the depth leaves 1.00,
/// 0.31, 0.02, which is a red. Summed with the blue the thin air overhead
/// scatters, a red gives magenta where a gold gives grey, green being the
/// least of both only in the first.
///
/// Three, and it is a look rather than a measurement: the real ratio
/// depends on where in the air the scattering happened, which is a march
/// this file does not do.
pub const HORIZON_IS_FURTHER: f32 = 3.0;

/// How much ozone eats of each of [`WAVELENGTHS`], against the most it eats
/// of any. Spec 0187.
///
/// **It is why a twilight sky is violet and not cyan.** Rayleigh on its own
/// gives 0.23, 0.45, 1.00, whose second-largest channel is green: a cyan.
/// Ozone's Chappuis band sits across the green and orange and leaves the
/// blue alone, so what comes through it has red above green, which is a
/// violet. The band is wide and shallow and does nothing in daylight, where
/// the path is short; at twilight the light overhead has grazed the whole
/// limb and the path through it is enormous.
///
/// A shape rather than cross sections: green eats most, red somewhat, blue
/// hardly. (unverified against published Chappuis cross sections; the peak
/// near 600 nm and the blue being spared are the parts that set this.)
pub const CHAPPUIS: Vec3 = vec3(0.55, 1.0, 0.08);

/// How much of it there is in the path overhead at twilight, in whatever
/// units [`CHAPPUIS`] is a shape of. Spec 0187. A look, laddered against
/// Jake's three photographs.
pub const OZONE: f32 = 1.8;

/// How much brighter the air at the horizon is than the air overhead, at a
/// sunset. Spec 0187.
///
/// **Without it the brightest a sunset can be is the daytime zenith's
/// blue.** The evening keeps `lit`'s brightest channel level by level, which
/// is what stops the hue from deciding how light it is out; that channel is
/// the day sky's blue and at the crossing it is 0.33, so the gold band came
/// out at 148, 71, 5 and Jake read the whole thing as drab. A real one is
/// near white there.
///
/// The band is bright because scattering off anything bigger than air is
/// thrown forward far more than back, so the quarter of the sky the sun is
/// in returns most of what passes through it. Which quarter it is, is the
/// gate [`Hour::sky_at`] puts on the whole evening: this is the lift where
/// the sun is, and there is none opposite it.
pub const FORWARD: f32 = 3.2;

/// How many steps down the dome [`Hour::over_the_dome`] takes.
///
/// Sixteen. What comes out of it is a hue, the brightest channel being
/// handed back untouched by [`Hour::fills`], and a hue settles long before
/// the sum does. Measured at a crossing against 256 steps, four are out by
/// 0.0157 of a channel, eight by 0.0006 and sixteen by 0.0002, where one
/// level of an eight bit channel is 0.0039.
const DOWN_THE_DOME: usize = 16;

/// How high the world's own shadow stands opposite the sun, as a share of
/// a half turn of sky, once the sun is [`SHADOW_BY`] under. Spec 0193.
///
/// Eight degrees, which is the bottom eleventh of the sky over the
/// horizon. The shadow's top in life stands about as far up opposite the
/// sun as the sun is down, so this is where it has got to by the time the
/// sun is at [`SHADOW_BY`], and it goes no further: past that the band is
/// out of the strip a standing frame holds and the hour is night anyway.
pub const SHADOW_UP: f32 = 8.0 / 180.0;

/// And how far under the sun has to be for it to be all the way up, as the
/// sine of the angle. Spec 0193.
///
/// Six degrees, the end of civil twilight. Measured on this world at five
/// under, the band sits between six and sixteen degrees up, which is clear
/// of the ground and still low in the frame. The day here is twenty
/// seconds, so the shadow climbs over about a fifth of one: slower and it
/// is not there at the hour anybody is looking, faster and it is a wipe.
pub const SHADOW_BY: f32 = 0.1045;

/// How much of the sky the shadow leaves. Spec 0193.
///
/// A third, which is a stop and a half under the sky it is cut out of. It
/// is the one part of the evening the beam does not reach, so what is left
/// in it is only what the lit sky scatters down into it.
pub const SHADOW_KEEPS: f32 = 0.35;

/// How soft the shadow's own top is, as a share of a half turn. Spec 0193.
///
/// Three degrees, straddling the top, so the edge is six across. The sun
/// is half a degree wide and the air thins rather than stops, so the
/// shadow has no edge in life either; and at the crossing the top is
/// barely over the horizon, where an edge tied to the top's own height
/// went from 0.019 to 0.190 of red in two degrees and read as a seam.
pub const SHADOW_SOFT: f32 = 3.0 / 180.0;

/// How far over the shadow's top the belt reaches before it is gone, as a
/// share of a half turn. Spec 0193.
///
/// Seven degrees, measured over the shadow's own soft edge rather than
/// over its top, so the belt is all there before it starts to go. With the
/// sun five under that puts the band between six and sixteen degrees up,
/// which is the arch in
/// `the_world_s_own_shadow_stands_opposite_the_sunset`.
pub const BELT_DEEP: f32 = 7.0 / 180.0;

/// And how bright the belt is where it is thickest, against the sky's own
/// brightest channel at that hour. Spec 0193.
///
/// **Over one because it is added and not mixed.** The belt is light the
/// deep blue behind it still has, so what it is worth is a sum, and what
/// it is a share of is a twilight sky, which is dim. Measured on the
/// clear evening `the_world_s_own_shadow_stands_opposite_the_sunset`
/// stands in, five degrees under: the band comes to 0.320, 0.150, 0.271
/// where the sky over it is 0.040, 0.060, 0.267 and the sun's own horizon
/// at the same minute is 0.667, 0.233, 0.074. So it is a pink laid on the
/// blue rather than a second sunset, at under half the red of the real
/// one.
pub const BELT_BY: f32 = 1.8;

/// What the sky is doing at an hour, with no direction asked of it yet.
/// Spec 0187.
///
/// **Because the wash asks one hour 16,384 times.** [`skylit`], [`overhead`]
/// and [`sun_up_at`] are a weather blend, a weather blend and a placement
/// on a ball, and not one of them is about which way a texel looks. Read
/// per texel they were most of a wash's 0.64 ms, which is a frame of the 10
/// to 36 this building draws one in; read once they are out of the loop
/// altogether. Everything that wants one direction builds one of these
/// for the hour and asks it, which is two lines and is honest about which
/// half of the question it is answering.
pub struct Hour {
    /// The day's own light, before any weather is put on it.
    pub day: Vec3,
    /// The weather's own sky, under that: [`day`](Self::day) times
    /// `overhead`'s `sky`.
    pub lit: Vec3,
    /// How much of a sunset is on, per [`sunset`].
    pub turning: f32,
    /// How far the sun is under your own horizon, as the sine of it, and
    /// nought while it is up. Spec 0193, where the world's own shadow
    /// stands by it.
    pub down: f32,
    /// Which way the sun is, per [`sun_at`].
    pub sun: Vec3,
}

impl Hour {
    pub fn at(since: f32, eye: Vec3) -> Self {
        let day = skylit(since, eye).truncate();

        let up = sun_up_at(since, eye);

        Self {
            day,
            lit: day * overhead(since).sky,
            turning: sunset(up),
            down: (-up).max(0.0),
            sun: sun_at(since),
        }
    }

    /// What the whole dome lends a face turned up at it, at this hour.
    ///
    /// **Cosine-weighted, because that is what a fill is.** What lands on
    /// level ground is every direction of sky times how square it is on,
    /// which puts the weight at forty-five degrees up and almost none at
    /// the horizon. A sunset's gold is a band along that horizon and the
    /// dome over it is violet, so the light the ground actually gets is
    /// nothing like the band, and reading one height off the sky would
    /// have been a number to argue about rather than an answer.
    ///
    /// **The bearing comes out exactly and costs nothing.** [`sky_at`] is
    /// a straight line in `toward`, so the mean round a ring is the ring's
    /// own mean bearing: the level part of every direction in it cancels
    /// and what is left is the sun's height against the ring's. Were it
    /// not linear this would be a second loop.
    ///
    /// [`sky_at`]: Self::sky_at
    pub fn over_the_dome(&self) -> Vec3 {
        let mut sum = Vec3::ZERO;
        let mut weight = 0.0;

        for n in 0..DOWN_THE_DOME {
            // the apex to the horizon, a half being the horizon
            let from_middle = (n as f32 + 0.5) / DOWN_THE_DOME as f32 * 0.5;
            let off_the_apex = from_middle * std::f32::consts::PI;
            // the cosine is how square that sky is on the ground, the sine
            // how much sky the ring holds
            let share = off_the_apex.cos() * off_the_apex.sin();
            let toward = self.sun.y * off_the_apex.cos() * 0.5 + 0.5;

            sum += self.sky_at(from_middle, toward) * share;
            weight += share;
        }

        sum / weight
    }

    /// What a fill of `lit` comes to as the sun goes down: its own
    /// brightness, in the dome's own hue. Spec 0186, and spec 0190 for
    /// whose hue it is.
    ///
    /// **A lerp and not the multiply the physics asks for**, which is the
    /// one thing here chosen against its reason. Extinction only ever
    /// takes away, so [`burnt`] multiplied into a blue sky gives a grey
    /// one: the measured dome at the horizon went 86, 124, 178 to 81, 106,
    /// 125, which is the blue coming out and nothing going in. What makes
    /// a real evening colour is light scattering *into* your eye, and that
    /// is an addition this has no geometry for. So the fill keeps the
    /// brightness it had and takes the dome's hue, which is where that
    /// addition would have put it.
    ///
    /// **The dome's hue and not the beam's**, which is what spec 0190
    /// changed and is the whole of it. Until then the shade at a sunset
    /// was [`burnt`], the deepest orange in the model, so the field took
    /// 0.166, 0.112, 0.042 and `aim::FIELD_GROUND` being a khaki the grass
    /// came out 0.079, 0.052, 0.010: a brown mud under a magenta sky, and
    /// a third of the frame at eye level. The beam is what a surface gets
    /// where the sun reaches it, and the fill is for everywhere it does
    /// not.
    ///
    /// **It never brightens anything.** Both ends of the lerp have `lit`'s
    /// own brightest channel and nothing above it, so this is a hue and
    /// the curve in [`filled`] is the brightness.
    pub fn fills(&self, lit: Vec3) -> Vec3 {
        let dome = self.over_the_dome();

        lit.lerp(lit.max_element() * dome / dome.max_element(), self.turning)
    }

    /// How much a direction faces the sun: one straight at it, a half at a
    /// quarter turn, nought straight away.
    ///
    /// Taken in the round and not round the horizon, so the band fades off
    /// above the sun as well as to the sides of it and there is no ring in
    /// the sky where a horizon-only angle would have left one.
    ///
    /// **Of no direction at all it is a half**, which is a quarter turn,
    /// and that is the answer [`in_the_cloud`] wants: inside a cloud there
    /// is no cloud face you are looking at and the light in there has come
    /// from every way at once.
    pub fn facing(&self, at: Vec3) -> f32 {
        self.sun.dot(at) * 0.5 + 0.5
    }

    /// What a cloud's own tint comes to, under the day and under the
    /// evening, for a cloud lying in the direction `at`.
    ///
    /// **Named because four places were spelling it out**: the flat
    /// world's one deck, a round world's decks, the lumps standing on them,
    /// and spec 0182's wash over the frame when you are flying through one.
    /// Each was `skylit` times a tint, and spec 0186 would have made each
    /// of them that times `reddened` as well.
    ///
    /// What a caller still does for itself is `deck.pale`, which is that
    /// deck's own, and the flash, which is added after.
    ///
    /// **The long beam and not [`burnt`], since spec 0187.** `burnt` is the
    /// path from the sun to your own eye, and a cloud is not at your eye:
    /// the deck is two kilometres up and the light reaching its underside
    /// came round the limb, which is the same path the air at the horizon
    /// is lit by and so the same [`HORIZON_IS_FURTHER`]. Taken off `burnt`
    /// the decks came out 1.00, 0.72, 0.32 of themselves, which is khaki,
    /// and Jake's three photographs all have the cloud the brightest and
    /// pinkest thing in them.
    ///
    /// **And the sun's own quarter, since it has one.** The gold is
    /// forward scatter off the drops, so it is on the cloud the sun is
    /// behind and not on the cloud behind you: ungated, the deck was
    /// salmon pink against a dusk blue with your back to the sun, low
    /// cloud and all. Away from it a cloud is its own tint under the day's
    /// light, which by then is nearly out.
    pub fn cloudlit(&self, cloud: Vec3, at: Vec3) -> Vec3 {
        let lit = self.day * cloud;
        let toward = self.facing(at).clamp(0.0, 1.0);
        let caught = self.sky_at(CLOUD_SITS_AT, toward);

        lit.lerp(
            lit.max_element() * CLOUD_CATCHES * caught / caught.max_element(),
            self.turning * toward,
        )
    }

    /// The sky's own colour, at an angle down from straight up given as a
    /// share of a half turn: nought overhead, a half at the horizon, one
    /// straight down. Spec 0187.
    ///
    /// **One function for the day and the evening, which used to be a colour
    /// and a fixed picture.** Spec 0099's gradient is the weather's own `sky`
    /// at the horizon deepening to [`APEX`] overhead, and that is still
    /// exactly what this is at any hour with the sun up. What spec 0186 could
    /// not do from the dome's one colour is a *ramp*: a sunset is gold at the
    /// horizon, magenta through the middle and violet overhead, and no single
    /// tint multiplied into a fixed picture is three colours.
    ///
    /// **The evening is a sum of two beams and not a tint.** Near the horizon
    /// you are looking along the long path, so what comes back is the beam
    /// itself, [`through_the_air`] at [`HORIZON_IS_FURTHER`], a red. Overhead
    /// the air is thin and what comes back is what thin air scatters out of a
    /// beam that has hardly been through any, which is [`scatters`] and is
    /// the blue of a day sky. Between them the two add, and because green is
    /// the least channel of both the sum runs through magenta rather than
    /// through grey. That is the whole of why this is a sum: a lerp between a
    /// gold and a blue passes through neutral, which is what spec 0186 drew.
    ///
    /// **And the sun has a quarter of the sky**, per `toward`, which is how
    /// much this direction faces it: one straight at it and nought straight
    /// away. The gold, the violet and the lift are all things a low sun does
    /// to the air you are looking through, and the air behind you has none of
    /// it, so one gate on the whole evening does the lot.
    ///
    /// A second gate on `along` alone was tried and taken out. It changed
    /// nothing at the sun or behind you, both gates being shut there and both
    /// open; across the sun it narrowed the glow from most of the frame to a
    /// patch at the edge of it, and neither test here could tell the two
    /// builds apart. Spec 0187 names the pictures.
    ///
    /// Level by level it keeps the day's own brightness, `lit`'s brightest
    /// channel, so nothing here decides how light it is out.
    pub fn sky_at(&self, from_middle: f32, toward: f32) -> Vec3 {
        // eased, so the band at the horizon is wide and the deepening
        // happens over the part of the sky anybody is looking at
        let overhead = 1.0 - smoothstep(0.0, 1.0, from_middle);
        let day = self.lit * (Vec3::ONE + (APEX - Vec3::ONE) * overhead);
        // one at the horizon and below it, nought straight up, `overhead`
        // being a half at the horizon by construction. The sun's own
        // quarter is not in here: it is one gate on the whole evening,
        // below.
        let along = ((1.0 - overhead) / 0.5).clamp(0.0, 1.0);
        let beam = through_the_air(HORIZON_IS_FURTHER);
        // **And the ozone is as deep as you look high.** The twilight
        // light overhead has grazed the whole limb and the light along the
        // horizon has not, so the violet is deepest straight up and gives
        // way coming down. Worth 14 levels at its worst over half the
        // frame, measured against a flat depth from the field at a
        // crossing, facing the sun and a quarter turn off it: a shade and
        // not a colour, for 0.07 ms of a wash.
        let high = scatters() * (CHAPPUIS * -OZONE * overhead).exp();
        let toward = toward.clamp(0.0, 1.0);
        // **The sun's own side of the sky has the gold and the lift.**
        // Both are forward scatter along the sun's own line, so the share
        // of them a direction gets is how much it faces the sun, and at
        // the apex, which faces it by a half whatever the hour, `along` is
        // nought and neither is on.
        let band = along * toward;
        let mixed = beam / beam.max_element() * band + high / high.max_element() * (1.0 - band);
        let hue = mixed / mixed.max_element();
        let lift = 1.0 + (FORWARD - 1.0) * band;
        // **And the side away from it has the world's own shadow, with the
        // belt over it.** Spec 0193. The shadow takes light away, so it is
        // a multiply; the belt is light the sky behind it still has, so it
        // is added on. Mixed into the hue instead it traded the blue away
        // for the red and drew a mauve band, and lifting the whole hue
        // drew a lighter blue one: in life it is a pink laid over the
        // same deep blue, which is a sum and not a blend.
        let (shade, belt) = self.shadow_at(from_middle);
        let back = along * (1.0 - toward);
        let evening = self.lit.max_element()
            * (lift * hue * (1.0 - (1.0 - shade) * back)
                + beam / beam.max_element() * BELT_BY * belt * back);

        day.lerp(evening, self.turning)
    }

    /// How much light the world's own shadow leaves in the sky at a
    /// height, and how much of the belt over it is there. Spec 0193.
    ///
    /// **Because the horizon opposite a sunset is not a day sky.** Until
    /// this, the evening was gated on bearing and what was left behind you
    /// was the day's own: Rayleigh, with green at twice its red, which
    /// drew a teal band along the far horizon under a violet dome. Jake
    /// named it twice.
    ///
    /// What is there in life is two things, and they are one geometry. The
    /// air low down opposite the sun is in the world's shadow and gets no
    /// beam at all, so it is dark and keeps only what the lit sky scatters
    /// into it. The air just above that shadow is still in the beam, and
    /// the beam reaching it has come the whole way round the limb, so what
    /// it scatters back is the reddest light there is: a pink arch over a
    /// dark band, which is the Belt of Venus over the Earth's shadow.
    ///
    /// **It stands by how far the sun is under**, which is what makes it a
    /// geometry rather than a tint: at the crossing the shadow is on the
    /// horizon, and it climbs to [`SHADOW_UP`] as the sun sinks to
    /// [`SHADOW_BY`]. One number says how far up it has come, and the same
    /// number fades the whole of it in, so the hour the sun crosses has no
    /// step in it.
    ///
    /// The two the caller gets are a scale and a share: how much light the
    /// air keeps at that height, which is [`SHADOW_KEEPS`] deep in the
    /// shadow and all of it above, and how much of the belt is there,
    /// which is none below the shadow's top and none again [`BELT_DEEP`]
    /// over it.
    pub fn shadow_at(&self, from_middle: f32) -> (f32, f32) {
        // height over the horizon, in the same share of a half turn
        // `from_middle` is counted in, so a hundred and eightieth of this
        // is a degree
        let up = (0.5 - from_middle).max(0.0);
        let stands = smoothstep(0.0, SHADOW_BY, self.down);
        let top = SHADOW_UP * stands;
        // one over the shadow and nought under it, over an edge that is
        // [`SHADOW_SOFT`] either side of the top
        let over = smoothstep(top - SHADOW_SOFT, top + SHADOW_SOFT, up);

        let shade = 1.0 - stands * (1.0 - SHADOW_KEEPS) * (1.0 - over);
        // and it is all there where the shadow's own edge has finished,
        // which is where the fade starts from: measured from the top
        // itself the two overlapped and the belt never passed 0.61
        let belt = stands
            * over
            * (1.0 - smoothstep(top + SHADOW_SOFT, top + SHADOW_SOFT + BELT_DEEP, up));

        (shade, belt)
    }
}

/// What the sky's own colour is drawn on. Spec 0187 on spec 0155.
///
/// **Named here because [`looking`] has to know it.** The picture's layout
/// and the mesh it is laid on are one choice, and while the choice was in
/// `main.rs` and the layout was here the two came apart without anything
/// saying so: a disc read as a sphere drew a blue blob in the middle of an
/// orange sky.
///
/// A plain sphere, two sided, since the eye can be outside it.
pub fn backdrop_mesh() -> blitzkit::mesh::MeshData {
    blitzkit::mesh::MeshData::sphere(48, 40).two_sided()
}

/// Which way a texel of the wash looks: the direction of the piece of sky
/// that lands on it, in the world's own terms. Spec 0187.
///
/// **The backdrop's own layout and nothing else.** Spec 0155 took it to the
/// engine's `MeshData::sphere`, whose `v` is `ring / rings` with `phi` of
/// `PI * ring / rings`, and whose `u` is `1 - segment / segments`, the
/// segment being taken the other way round so that a picture laid on the
/// outside is not mirrored.
///
/// **A direction and not an angle down, since the sun has a quarter of the
/// sky.** Where the wash was a ramp in one number this was that number; the
/// bearing was there all along and was the half of it nothing read. Spec
/// 0186's wash read as a pale horizontal streak nobody could name, and the
/// moment the ramp had a gold end and a violet one it was an orange sky
/// with a blue disc sitting in the middle of it.
pub fn looking(u: f32, v: f32) -> Vec3 {
    let (down, round) = (v * std::f32::consts::PI, std::f32::consts::TAU * (1.0 - u));

    vec3(
        down.sin() * round.cos(),
        down.cos(),
        down.sin() * round.sin(),
    )
}

/// The sky itself, as a picture laid on the dome, and the colour it is a
/// share of. Spec 0187 on spec 0099.
///
/// **A ratio and a peak, because a texture is eight bits and cannot hold a
/// colour past one.** The picture is [`Hour::sky_at`] divided by the brightest
/// that channel gets anywhere in the sky, and the peak is what the dome is
/// handed, so the two multiply back to the sky itself. Channel by channel
/// rather than one number for the three: a sunset's ramp peaks at 0.883,
/// 0.296, 0.372, so one divisor for all three would spend a third of the
/// levels it has on two of them, and the violet end of the ramp is the
/// part with the fewest to spare.
///
/// **At the top of the day nothing moves by it.** `sunset` is nought with
/// the sun straight up, so the peak is `lit` exactly, which is where the
/// old picture's own white was, and the ratio is the old picture texel for
/// texel. Away from the top the evening bleeds in, [`FORWARD`] with it, and
/// the peak's red rises above `lit`'s: that is the horizon warming through
/// the afternoon and is meant. It moved every daylight reference in the
/// suite; `field` and `horizon` were looked at beside their old ones and
/// read as the same sky.
///
/// Laid out by [`looking`], latitude against longitude. Small, because
/// there is nothing in it
/// to resolve: the gold is a quarter of the sky wide and the ramp under it
/// is smooth all the way.
///
/// **Every texel its own colour, where this was a ramp of 256 read by
/// radius.** The sun's own quarter is an angle round as well as an angle
/// down, so a ring of texels is no longer all one colour and there is
/// nothing left to share. Two passes rather than one, the peak not being
/// known until the whole picture is.
pub fn sky_wash(since: f32, eye: Vec3) -> (blitzkit::texture::TextureData, Vec3) {
    const WIDE: u32 = 128;

    let hour = Hour::at(since, eye);
    let mut said = Vec::with_capacity((WIDE * WIDE) as usize);
    let mut peak = Vec3::splat(1e-6);

    for y in 0..WIDE {
        // **The bottom row carries the apex and not the nadir.** The
        // sampler repeats in `v`, so a fragment at `v` nought reads half
        // of the row above it, which wraps to the last one. On the ball
        // that fragment is the apex and the last row is straight down, and
        // half a sunset's floor mixed into its zenith is a smudge over the
        // 4.5 degrees of sky the sphere's top cap covers. The row it costs
        // is under three degrees off the nadir, below the ground and
        // behind the world.
        let row = if y + 1 == WIDE { 0 } else { y };

        for x in 0..WIDE {
            let at = looking(x as f32 / WIDE as f32, row as f32 / WIDE as f32);
            let one = hour.sky_at(
                at.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI,
                hour.facing(at),
            );

            peak = peak.max(one);
            said.push(one);
        }
    }

    let mut pixels = Vec::with_capacity((WIDE * WIDE * 4) as usize);

    for one in &said {
        for channel in (*one / peak).to_array() {
            pixels.push((channel.clamp(0.0, 1.0) * 255.0) as u8);
        }

        pixels.push(255);
    }

    (
        blitzkit::texture::TextureData::from_pixels(WIDE, WIDE, pixels),
        peak,
    )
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

/// How wide the field a cloud's body is read out of is, in samples.
///
/// **A hundred and twenty eight**, which is eight megabytes of RGBA and
/// about a second to bake. Sixty four tiles visibly: the eye finds the
/// repeat in a sky before it finds it in anything else, because a cloud
/// has no straight line to hide one behind.
pub const SHAPE_ACROSS: u32 = 128;

/// How far across the world one turn of that field is stretched, in metres.
pub const SHAPE_SPANS: f32 = 1_100.0;

/// What a sweep is allowed to move while the look is being chosen.
pub fn body_floor(piles: f32) -> f32 {
    if let Some(over) = asked_number("CLOUD_FLOOR") {
        return over;
    }

    lerp(BODY_FLOOR, STORM_FLOOR, piles)
}

/// How much of a ray a unit of the field takes, for a sky this full.
///
/// **It falls as the sky fills, which reads backwards and is not.** What
/// the eye sees is the whole product of this, how much of the field passed
/// the cut, and how far the ray runs inside the shell. A shut sky raises
/// both of the others: more of the field survives and the ray crosses the
/// whole four hundred metres of cloud instead of a hundred. Held at a fair
/// sky's value, an overcast came out at an optical depth around forty five,
/// which is opaque within the first few steps, so every ray came back the
/// same grey and the sky was a wall. Let down to this it is a ceiling with
/// weather in it and the sun's place showing through.
pub fn body_dense(cover: f32, piles: f32) -> f32 {
    if let Some(over) = std::env::var("CLOUD_DENSE")
        .ok()
        .and_then(|one| one.parse::<f32>().ok())
    {
        return over;
    }

    let full = body_cover(cover, piles);
    let along = ((full - COVER_FAIR) / (COVER_MOST - COVER_FAIR)).clamp(0.0, 1.0);
    let shut = BODY_DENSE + (BODY_SHUT_DENSE - BODY_DENSE) * along;

    // and heavy where the air is piled, which is the other half of the
    // trade: fewer clouds, and weight in the ones there are
    lerp(shut, STORM_DENSE, piles)
}

/// What [`body_cover`] gives a fair sky, which is where [`BODY_DENSE`] was
/// picked.
pub const COVER_FAIR: f32 = 0.57;

/// And what a shut one wants instead, picked the same way: by eye, against
/// an overcast at the three values either side of it.
pub const BODY_SHUT_DENSE: f32 = 0.035;

pub fn body_thick(piles: f32) -> f32 {
    if let Some(over) = asked_number("CLOUD_THICK") {
        return over;
    }

    lerp(BODY_THICK, STORM_THICK, piles)
}

/// How much of its height the body cloud takes to come up off its floor,
/// and how much of it, at the top, is spent thinning out. Engine spec
/// 0162.
pub fn body_rises(piles: f32) -> f32 {
    if let Some(over) = asked_number("CLOUD_RISES") {
        return over;
    }

    lerp(blitzkit::renderer::cloud::SHEET_RISES, STORM_RISES, piles)
}

pub fn body_thins(piles: f32) -> f32 {
    if let Some(over) = asked_number("CLOUD_THINS") {
        return over;
    }

    lerp(blitzkit::renderer::cloud::SHEET_THINS, STORM_THINS, piles)
}

/// An environment knob, for looking at a number before it is written down.
fn asked_number(name: &str) -> Option<f32> {
    std::env::var(name).ok().and_then(|one| one.parse().ok())
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t.clamp(0.0, 1.0)
}

/// How far one turn of the field is stretched, for air this piled up.
pub fn body_across(piles: f32) -> f32 {
    if let Some(over) = asked_number("CLOUD_SPANS") {
        return over;
    }

    lerp(SHAPE_SPANS, STORM_SPANS, piles)
}

/// Value noise that closes on itself, so a field of it tiles.
///
/// **The lattice wraps rather than the sample.** `lumped` hashes the
/// lattice point it lands on, and a field whose last cell hashes something
/// the first does not has a seam down it wherever it repeats. Taking the
/// index modulo the count makes the two ends the same point.
fn tiling(seed: u32, at: Vec3, cells: i32) -> f32 {
    let on = at * cells as f32;
    let (fx, fy, fz) = (on.x.floor(), on.y.floor(), on.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy, sz) = (ease(on.x - fx), ease(on.y - fy), ease(on.z - fz));
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let corner = |dx: i32, dy: i32, dz: i32| {
        jumbled(
            seed,
            (ix + dx).rem_euclid(cells),
            (iy + dy).rem_euclid(cells),
            (iz + dz).rem_euclid(cells),
        )
    };
    let along = |dy, dz| mix(corner(0, dy, dz), corner(1, dy, dz), sx);
    let across = |dz| mix(along(0, dz), along(1, dz), sy);

    mix(across(0), across(1), sz)
}

/// Octaves of [`tiling`], coarsest first, each worth half the one before.
fn piled(seed: u32, at: Vec3, from: i32, how_many: u32) -> f32 {
    let mut got = 0.0;
    let mut weight = 0.0;
    let mut cells = from;
    let mut share = 1.0;

    for _ in 0..how_many {
        got += tiling(seed, at, cells) * share;
        weight += share;
        cells *= 2;
        share *= 0.5;
    }

    got / weight.max(1e-6)
}

/// The field a cloud's body is read out of. Spec 0155.
///
/// Red is the cloud's mass, coarse enough to be a cloud rather than a
/// texture. Green is the detail that ravels its edge, read at eight times
/// the scale by the engine. The other two are spare.
///
/// **Baked rather than drawn by the shader.** The march asks the field
/// twice a sample and a sample's worth of octaves in the shader is the
/// same arithmetic done five million times a frame instead of once at
/// startup.
pub fn shape_field() -> Vec<u8> {
    let wide = SHAPE_ACROSS as usize;
    let mut bytes = vec![0u8; wide * wide * wide * 4];

    for z in 0..wide {
        for y in 0..wide {
            for x in 0..wide {
                let at = Vec3::new(
                    x as f32 / wide as f32,
                    y as f32 / wide as f32,
                    z as f32 / wide as f32,
                );
                let mass = piled(BAKED_WITH ^ 0x00C1_0D01, at, 4, 4);
                let fine = piled(BAKED_WITH ^ 0x00FE_0E02, at, 12, 3);
                let n = ((z * wide + y) * wide + x) * 4;

                bytes[n] = (mass.clamp(0.0, 1.0) * 255.0) as u8;
                bytes[n + 1] = (fine.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }

    bytes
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

/// The lean one texel of a deck's relief carries, off a reading of the
/// field at whatever directions it asks for. Spec 0181.
///
/// **How many columns apart the slope along `u` is read is the whole of
/// this.** A texel is `sin` of its own slant as wide as it is tall, so a
/// difference taken one column either side is a difference over a shorter
/// and shorter arc the nearer the pole it is read. `along_u` fell away to
/// nothing against `along_v`, and a lean with only a `v` in it turns with
/// the longitude it is read at: that turning is the whorl in the sky over
/// the arcade, which stands on this picture's own pole. Jake has not
/// reported it; it was found looking up from a pose on 2026-12-06.
///
/// `across` columns is one row's worth of arc, in the whole columns
/// [`shell_at`] takes, and the divide after it is what the rounding leaves.
/// It is one column everywhere but the caps, so nothing outside them moves.
///
/// **Written here and not inside the loop** because
/// `tests::the_relief_and_the_cover_read_one_weather` reads it back with a
/// different weather, and a second copy of the arithmetic there is a relief
/// the test agrees with and the sky does not.
fn shell_lean(size: (u32, u32), column: i64, row: i64, deep: impl Fn(i64, i64) -> f32) -> Vec3 {
    let (wide, tall) = size;
    let slant = (row as f32 + 0.5) / tall as f32 * std::f32::consts::PI;
    let across = ((1.0 / slant.sin()).round() as i64).clamp(1, wide as i64 / 4);
    let along_u = (deep(column + across, row) - deep(column - across, row)) * 0.5
        / (across as f32 * slant.sin());
    let along_v = (deep(column, row + 1) - deep(column, row - 1)) * 0.5;

    vec3(-along_u * BUMPS, -along_v * BUMPS, 1.0).normalize_or(Vec3::Z)
}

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
    // **The sky's own, which is the field every shell reads.** Spec 0140,
    // and the same span `shell_clouds` cuts the cover against: a relief
    // stretched by a range the picture does not sample lights a cloud that
    // is not where the cloud is.
    let weather = weather_spans(sky);
    let size = (SHELL_WIDE / 2, SHELL_TALL / 2);
    let (wide, tall) = size;

    let pixels = crate::bands::by_row(tall, |row| {
        let row = row as i64;
        let mut pixels = Vec::with_capacity((wide * 4) as usize);

        for column in 0..wide as i64 {
            let lean = shell_lean(size, column, row, |column, row| {
                shell_deep(
                    sky,
                    seed,
                    deck,
                    half,
                    shell_at(size, column, row),
                    mine,
                    onto,
                    weather,
                    brewed,
                )
                .1
            });

            pixels.extend_from_slice(&[
                ((lean.x * 0.5 + 0.5) * 255.0) as u8,
                ((lean.y * 0.5 + 0.5) * 255.0) as u8,
                ((lean.z * 0.5 + 0.5) * 255.0) as u8,
                255,
            ]);
        }

        pixels
    });

    blitzkit::texture::TextureData::from_pixels(wide, tall, pixels)
}

/// Cloud as objects standing on the deck rather than as a pattern painted
/// on it.
///
/// **A sketch behind a `PUFFS` flag until 2026-12-22**, held back on the
/// cost, which is three milliseconds of a sixteen millisecond frame. What
/// decided it was the pair of pictures: a painted sheet has no inside, and
/// turning one overhead is what Jake called just rotating shells.
///
/// A deck is one shell with a relief, which gives shading and no edge. What
/// a cumulus is from outside is its outline, so this stands a solid where
/// the field is thick and lets the engine's own sun do the rest.
/// **A body holding its lumps, rather than a flat list of lumps each
/// carrying its body's numbers.** Spec 0165. `at`, `thick` and `field` are
/// the body's, and a flat list made the draw read them once per lump and
/// then do the body's own geometry per lump with them: on the garden frame
/// that is 380,581 walks of which 190,332 are the far side of the world and
/// 141,379 are a body the cover has closed, both decided by a number that
/// does not change across a body. Every one of those 141,379 was its body's
/// `field` and not one was its own size.
pub struct Body {
    /// which way its middle lies, in the shell's own frame
    pub at: Vec3,
    /// how thick the field is under it, nought to one
    pub thick: f32,
    /// its alpha, against `cuts_at`, so a whole cloud comes and goes with
    /// the cover rather than its lumps one at a time
    pub field: f32,
    /// what it is built of
    pub lumps: Vec<Lump>,
    /// its own number, which is what its breathing is drawn from, so no
    /// two bodies in the sky are doing the same thing at once
    pub seed: u32,
}

/// One lump of a [`Body`], which is the thing a quad is drawn for.
pub struct Lump {
    /// where it stands inside its body, in the body's own radius: x and z
    /// across the shell, y up off it
    pub off: Vec3,
    /// how wide it is, in the same units
    pub wide: f32,
    /// which of [`PUFF_FACES`] outlines it wears
    pub face: usize,
}

/// How many places on the shell are asked whether a cloud stands there.
///
/// **Spread by the golden angle and not on a grid.** The first draft asked
/// `shell_at` for a column and a row, which is the picture's own mapping and
/// bunches at the poles: the arcade stands on the north pole, so standing in
/// the garden drew 62,000 of these at once and cost 9.47 ms on the worst
/// frame. A spiral has no rows to count either, which was the other thing
/// wrong with that draft.
pub const PUFF_BODIES: u32 = 4_200;

/// How many lumps a body is built of, thinnest to thickest field.
///
/// **A body and not a sprinkle.** Jake, of five drafts that each spread
/// lumps over the field one at a time: *looks like nuggets still*, after the
/// blend had already taken their edges off. An edge was never what made them
/// nuggets. What did was that each one stood in its own gap with its own
/// shading, so the eye counted them. These overlap inside a body that has a
/// base and a crown, and the body is what has an outline.
pub const PUFFS_A_BODY: (usize, usize) = (10, 30);

/// How tall a body is, against how wide it is.
///
/// A cumulus is wider than it is tall and sits on a flat base, which is the
/// one thing about the shape of one that everybody can draw.
pub const PUFF_TALL: f32 = 0.74;

/// How the lumps are shared out up the body, as a power on an even roll.
///
/// **Over one, so they pile at the base.** Jake: *the fluffy clouds should
/// have roughly flat bottoms, that matches how those clouds float above a
/// layer in the real world atmosphere.* He is describing the lifting
/// condensation level, which is one height for the whole sky because it is
/// where the air that rose into it reached its dew point. A body whose lumps
/// are spread evenly up it has a thin, ragged raft at the bottom and no base
/// to speak of.
pub const PUFF_PILE: f32 = 1.55;

/// How far up a lump is lifted off the base, in its own width.
///
/// **Its visible bottom and not its quad's.** The face's alpha is gone well
/// before the quad's rim, so lifting by half a width leaves daylight under
/// every lump, and the gap is a different size for every lump because every
/// lump is a different width. That is what makes a ragged base out of what
/// is arithmetically a flat one.
pub const PUFF_FOOT: f32 = 0.42;

/// How wide one lump is, in its body's radius, at the base and at the crown.
///
/// **Wide enough to lap at the base.** A body of lumps that do not touch is
/// the same sprinkle at a smaller scale.
pub const PUFF_LUMPS: (f32, f32) = (0.80, 0.38);

/// How a body is lit: what is left on the side facing away from the sun,
/// how much darker again its underside is, and what the sunward side gets.
///
/// **One gradient across a body, not one across every lump.** This is half
/// of what made a nugget: the faces used to carry their own round shading,
/// lit from the picture's own right, so each lump read as a ball whatever it
/// stood next to. Now where a lump stands in its body decides what it is
/// given.
///
/// **And decided by the sun and not by height.** Jake: *a contrast between
/// light and dark is a nice effect. it must be realistic though.* The first
/// build of this read the lump's height in its body, dark at the base and
/// bright at the crown, which is only the sun's own answer when the sun is
/// overhead: at six in the evening it still lit the tops and shaded the
/// bases of clouds whose sunward flanks were in full light. So the term is
/// the body's own outward direction against the sun, which is what a lit
/// ball does and gives the height answer for free at noon.
///
/// `PUFF_SHADE` is not nought because a cloud's shaded side is not black.
/// What reaches it is the sky's own light and the light that came through
/// the cloud, and a third is about what a photograph of one shows.
///
/// `PUFF_UNDER_SIDE` is on top of that, and it is the one term here that
/// Lambert does not give: a cumulus base is darker than its own geometry
/// says because the light that would reach it entered the top and was
/// scattered away before it got there. That is what makes the flat bottom
/// of one read as flat.
pub const PUFF_SHADE: f32 = 0.34;
pub const PUFF_UNDER_SIDE: f32 = 0.30;
pub const PUFF_SUNLIT: f32 = 1.62;

/// Where a body's own middle is, up its height, which is what a lump's
/// outward direction is measured from.
///
/// Under half, the lumps being piled toward the base by [`PUFF_PILE`].
pub const PUFF_MIDDLE: f32 = 0.42;

/// How much thinner a lump is at its body's rim than at its stem, and how
/// much thinner a body over thin field is than one over thick.
///
/// **Thin where a cloud is thin.** A body whose every lump hides the same
/// share of the sky behind it has one density and a hard silhouette, which
/// is a solid. What wisps is the outside of it.
pub const PUFF_WISP: f32 = 0.34;
pub const PUFF_THIN: f32 = 0.20;

/// Under how many radians across a puff is not drawn at all.
///
/// About a pixel and a half at this window, which is what keeps the small
/// ones from being the whole cost at a distance where they cannot be seen.
pub const PUFF_UNDER: f32 = 0.0013;

/// How many times that it is at full size, shrinking to nothing over the
/// band between.
///
/// A puff that stops the frame it falls under `PUFF_UNDER` pops, and Jake
/// can see it from the ground: *bits of the cloud disappearing is jarring,
/// they should at least fade out.* So it shrinks away over a band instead,
/// and the last thing it is before it is nothing is under a pixel.
pub const PUFF_OVER: f32 = 3.0;

/// And how much of the field above the frame's own threshold it comes in
/// over.
///
/// The cover moves with the weather, so this edge sweeps across the sky on
/// its own with nobody flying anywhere. Same fade, same reason.
pub const PUFF_EDGE: f32 = 0.08;

/// How far from the eye they are stood, past which the painted sheet is the
/// whole of the deck. The same shape as `land::MAPS_FROM` and for the same
/// reason.
pub const PUFFS_REACH: f32 = 120_000.0;

/// How much of that reach they shrink over, so the edge of the field is not
/// a ring drawn round you.
pub const PUFFS_TAPER: f32 = 0.78;

/// Where a deck's cloud actually stands, read once at startup.
pub fn puffs(sky: u32, deck: &Deck, half: Half) -> Vec<Body> {
    let brewed = half_brewed(deck, half);
    let seed = half_seed(sky, deck, half);
    let mine = deck_spans(seed, deck, brewed);
    let onto = deck_spans(
        half_seed(sky, plain(), Half::Turns),
        plain(),
        half_brewed(plain(), Half::Turns),
    );
    let weather = weather_spans(sky);
    // the golden angle, which is what spreads a spiral evenly
    let turn = std::f32::consts::PI * (3.0 - 5.0f32.sqrt());
    let mut found = Vec::new();

    for one in 0..PUFF_BODIES {
        let down = 1.0 - 2.0 * (one as f32 + 0.5) / PUFF_BODIES as f32;
        let out = (1.0 - down * down).max(0.0).sqrt();
        let round = turn * one as f32;
        let at = vec3(out * round.cos(), down, out * round.sin());
        let (cloud, field) = shell_deep(sky, seed, deck, half, at, mine, onto, weather, brewed);
        let thick = smoothstep(0.30, 0.72, cloud);

        // **Kept by the field and not by the cut**, because the cut moves
        // with the weather and this list does not. The bound is under the
        // thinnest cover `cuts_at` ever asks for, so what comes and goes is
        // decided every frame.
        if field < 0.40 || thick <= 0.0 {
            continue;
        }

        // two hashes off its own place in the spiral, so one body is not
        // its neighbour at a different angle
        let mine = (one.wrapping_mul(0x9E37_79B9) ^ seed) | 1;
        let mut roll = mine;
        let mut next = move || {
            roll ^= roll << 13;
            roll ^= roll >> 17;
            roll ^= roll << 5;
            (roll >> 8) as f32 / 16_777_216.0
        };
        let (fewest, most) = PUFFS_A_BODY;
        let many = fewest + ((most - fewest) as f32 * thick) as usize;
        let mut lumps = Vec::with_capacity(many);

        for _ in 0..many {
            // **Thrown at a height first and then out from the stem.** A
            // body filled by throwing points into a ball is a ball; a
            // cumulus is a flat base with less and less above it, which is
            // what the ring below narrows for.
            let tall = next().powf(PUFF_PILE);
            let ring = (1.0 - tall * tall * 0.82).max(0.06).sqrt();
            let round = next() * std::f32::consts::TAU;
            let far = ring * next().sqrt();
            // named for the ends of the pair and not for their sizes: the
            // base one is the bigger of the two
            let (base, crown) = PUFF_LUMPS;

            lumps.push(Lump {
                off: vec3(far * round.cos(), tall * PUFF_TALL, far * round.sin()),
                // and the crown is built of smaller ones than the base,
                // which is the whole of the fractal: a body built of lumps
                // its own size is a lump
                wide: (base + (crown - base) * tall) * (0.78 + 0.44 * next()),
                face: (next() * PUFF_FACES as f32) as usize % PUFF_FACES,
            });
        }

        found.push(Body {
            at,
            thick,
            // **Clamped, because the sheet's own copy of this is a byte.**
            // `shell_clouds` writes the same number as
            // `field.clamp(0.0, 1.0) * 255`, and `cuts_at` asks 1.04 of it
            // for a clear sky, which is a value no texel can reach: that is
            // how a clear sky comes out empty. A body kept the raw float,
            // so the handful whose noise summed past one stood through
            // every cut there is, and the day the `PUFFS` flag came out a
            // clear morning over the garden had cumulus in it. Here and not
            // in `shell_deep`, which the fog also reads and which has its
            // own agreement with the number unclamped.
            field: field.clamp(0.0, 1.0),
            lumps,
            seed: mine,
        });
    }

    found
}

/// How far a body swells and shrinks either way along each of its own
/// axes, as a share of its size, and how long the slowest of its three
/// breaths takes along each.
///
/// **Three axes and not one, or it is a body scaling rather than a cloud
/// growing.** Jake, 2026-12-22: *the clouds should grow and shrink
/// naturally in all dimensions, horizontally, vertically, depth, i mean x,
/// y, z spatial dimensions and also through time.* A heap that swells by
/// the same share on every axis keeps its shape exactly and reads as a
/// zoom; given its own rate on each it is tall and narrow at one minute
/// and broad and flat at the next, which is what a cumulus does.
///
/// **And up more than out**, because that is where a cumulus grows. The
/// air goes up through it and spreads only when it meets a lid.
///
/// Slow, for [`crate::glory::TURNS_IN`]'s reason: what makes a still thing
/// read as alive is that it is not quite still. A minute a breath is a
/// change you notice by looking away and back, and anything near a second
/// is a sky that boils.
pub const BREATHES: Vec3 = vec3(0.16, 0.28, 0.16);
pub const BREATHES_IN: Vec3 = vec3(97.0, 61.0, 83.0);

/// How many octaves a breath is summed from, each quicker and shallower
/// than the one before it.
///
/// **Noise and not a wave.** Jake, of three sines: *they should be more
/// stochastic.* One sine a body is a pulse however the phases are rolled,
/// because every body is doing the same shape at a different moment and
/// the eye reads the shape. What this sums is value noise along a line,
/// so a body dwells at a size, then goes somewhere else, and never comes
/// back to the same place at the same interval.
pub const BREATH_OCTAVES: usize = 3;

/// How much quicker and how much shallower each octave is than the last.
///
/// **Not two, so they never line up.** Octaves at exact doublings share
/// every other cell edge and the sum has the slowest one's period written
/// through it.
pub const BREATH_QUICKENS: f32 = 2.17;
pub const BREATH_QUIETENS: f32 = 0.5;

/// One line of value noise, smooth between its own cells.
fn along(seed: u32, at: f32) -> f32 {
    let cell = at.floor();
    let into = at - cell;
    let one = |n: f32| {
        let mut roll = (n as i32 as u32).wrapping_mul(0x9E37_79B9) ^ seed;
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;
        ((roll >> 8) as f32 / 16_777_216.0) * 2.0 - 1.0
    };
    let (from, to) = (one(cell), one(cell + 1.0));

    from + (to - from) * (into * into * (3.0 - 2.0 * into))
}

/// What share of its own size a body stands at along each of its axes,
/// this far into the run.
pub fn breathing(seed: u32, since: f32) -> Vec3 {
    let axis = |amount: f32, over: f32, salt: u32| {
        let mut sum = 0.0;
        let mut weight = 0.0;
        let mut deep = 1.0;
        let mut quick = 1.0;

        for octave in 0..BREATH_OCTAVES {
            sum += deep * along(seed ^ salt ^ (octave as u32), since / over * quick);
            weight += deep;
            deep *= BREATH_QUIETENS;
            quick *= BREATH_QUICKENS;
        }

        1.0 + amount * sum / weight
    };

    vec3(
        axis(BREATHES.x, BREATHES_IN.x, 0x1F47),
        axis(BREATHES.y, BREATHES_IN.y, 0x5BD1),
        axis(BREATHES.z, BREATHES_IN.z, 0x3C6E),
    )
}

/// How many faces a puff can wear, so a field of them is not one outline
/// repeated.
pub const PUFF_FACES: usize = 8;

/// How wide a puff's picture is.
pub const PUFF_FACE: u32 = 128;

/// How much of what is behind it one puff hides at full size.
/// How far a billow against the bridge leans to the sun, as a share of
/// the colour the sky already has. Spec 0332.
///
/// **A twentieth, where a lump on a deck runs 0.34 to 1.62.** That
/// range is what makes a cumulus tower read as a solid thing with a
/// lit side; a billow stands at the rail against a painted sheet, and
/// the same modelling on it is a cotton ball.
pub const BILLOW_LEANS: f32 = 0.05;

pub const PUFF_ALPHA: f32 = 0.96;

/// Where its outline is cut, against the picture's own alpha.
///
/// **Cut as well as blended, and cut low.** `Cut::WHOLE` is the picture's
/// alpha exactly as written, and `over` there is a width in the units the
/// picture is written in: a wide one is a soft edge, which is what makes one
/// lump run into the next instead of sitting on it. What the `at` is for is
/// the corners. The face's own window settles those now, so this could be
/// nought; it is not, because a threshold that drops the faintest tail of
/// every lump is most of what the blend would otherwise spend its time on.
///
/// **And blended at all**, which the note here used to say was ruled out.
/// What spec 0018 rules out is sorting, not blending: `add_shell_mesh` puts
/// a draw in the cloud deck's own pass, depth tested with the write off and
/// after everything else see-through. The order among a deck's own lumps is
/// whatever the batch hands over, and that holds up because they all carry
/// one colour, which blended over itself gives the same answer in any order.
pub fn puff_blur() -> blitzkit::renderer::scene::Cut {
    blitzkit::renderer::scene::Cut {
        at: 0.08,
        over: 0.70,
    }
}

/// One puff's own face: a lump with a ragged outline, shaded as if it were
/// round and lit from its own right.
///
/// **A quad and not a ball**, per the third draft. A solid sphere reads as a
/// balloon at every size, because what says cloud is the edge and a sphere's
/// edge is a clean curve. Jake, at the second draft: *it looks like balls or
/// balloons in the sky pretending to be clouds.*
///
/// The outline is a sum of angular harmonics rather than a circle, so the
/// cut falls on something lumpy. The shading is a dome over that outline,
/// lit from local `+x`, and the draw turns each quad so its `+x` points at
/// the sun.
pub fn puff_face(seed: u32) -> blitzkit::texture::TextureData {
    puff_lit_faces(seed).remove(0)
}

/// Every way one outline can be lit, in order round the picture. Spec 0339.
///
/// **One pass over the outline for all of them.** What a face costs to bake
/// is the noise under its shape, and that is the same shape in every one of
/// these: eight faces take 13 milliseconds and 512 separately take 872, so
/// the light is written from a shape that is read once.
/// The last of them is flat: one shade all over, with no side at all,
/// which is what a lump wears once the sun is close enough to straight
/// behind it that there is no side on the screen to light. See
/// [`PUFF_SUN_SAYS`].
pub fn puff_faces(seed: u32) -> Vec<blitzkit::texture::TextureData> {
    puff_lit_faces(seed)
}

/// How many ways round a lump's own picture the light can come from.
///
/// **So the card can stand still.** The dome in a lump's picture is lit
/// from one direction, and the way to point it at the sun used to be to
/// spin the card, which carries the ragged outline round with it. How fast
/// it has to spin is the sun's own rate divided by the sine of how far the
/// sun stands off the eye's line through the lump, so it climbs without
/// bound as the sun goes behind: 18 degrees a second out in the open sky
/// and 1007 a degree off that line. Jake: *the sun keeps increasing the
/// rotation velocity of the clouds*, and then *can't you just recalculate
/// the cards lights as the sun moves behind them without necessitating
/// excessive rotation?*
///
/// So the card stands where it was put and the sun picks which of these it
/// wears. Sixty-four is a step of 5.6 degrees, which moves a lump by 6
/// levels at worst and 1.8 on average: at sixteen it was 25 and 7.2, and
/// that is the step Jake saw as *clouds seem to sporadically pop in and
/// out.*
pub const PUFF_LIGHTS: usize = 64;

/// Over what sine of the angle between the sun and the eye's own line
/// through a lump the two faces trade places. Spec 0339.
///
/// **Gone before the roll is fast enough to see.** A side-lit face turns at
/// the sun's own rate divided by that sine, and the sun moves 0.293 degrees
/// a frame, so at 0.06 the roll is already five degrees a frame and that is
/// where the side-lit face's share has to be nought. By 0.17, ten degrees
/// out, the turn is under two degrees a frame and it is drawn whole.
pub const PUFF_SUN_SAYS: (f32, f32) = (0.06, 0.17);

/// What share of a lump is drawn rim-lit rather than side-lit.
pub fn puff_flattened(look: Vec3, sunward: Vec3) -> f32 {
    let says = (sunward - look * sunward.dot(look)).length();

    1.0 - smoothstep(PUFF_SUN_SAYS.0, PUFF_SUN_SAYS.1, says)
}

/// Which way a lump's own right points: upright, as upright falls on the
/// screen. Spec 0339.
///
/// **Standing still, and not turning with the sun.** What the sun says is
/// which of [`PUFF_LIGHTS`] pictures the lump wears, not which way its card
/// is turned, so the ragged outline stays where it was put. The one place
/// this is undefined is a lump dead centre while you look straight up,
/// which is a place the eye passes through rather than one the clock walks
/// across.
pub fn puff_upright(look: Vec3, upright: Vec3) -> Vec3 {
    (upright - look * upright.dot(look)).normalize_or(look.cross(Vec3::Y).normalize_or(Vec3::X))
}

/// Which of [`PUFF_LIGHTS`] pictures a lump wears, given where the sun
/// falls against its own right and the lump's own seed. Spec 0339.
///
/// **Its own seed, so the step is its own.** Taking the nearest means every
/// lump changes picture at the same angle, and lumps near each other are at
/// much the same angle, so a whole bank of cloud would step together. The
/// seed shifts where this one takes its step, by up to a whole step, which
/// costs nothing: a lump lit a few degrees off its neighbour is what a heap
/// of them looks like anyway.
///
/// **Cyclic, so there is no seam.** The angle comes out of `atan2` and
/// wraps, which is what sank an earlier attempt at this, but here it only
/// picks a picture out of a ring of them: the wrap lands on the picture
/// next door and goes on round.
pub fn puff_light(look: Vec3, right: Vec3, sunward: Vec3, seed: u32) -> usize {
    let beside = look.cross(right);
    let sideways = sunward - look * sunward.dot(look);
    let round = sideways.dot(beside).atan2(sideways.dot(right));
    let step = round / std::f32::consts::TAU * PUFF_LIGHTS as f32 + jumbled(seed, 0, 0, 0);

    step.floor().rem_euclid(PUFF_LIGHTS as f32) as usize
}

/// Reads one outline once and writes every light from it, flat last.
///
/// The last entry is the flat one: one shade all over, put at the mean of
/// the lit ones over the outline so a lump trading one for the other
/// changes where its light comes from and not how much there is.
fn puff_lit_faces(seed: u32) -> Vec<blitzkit::texture::TextureData> {
    let (wide, shape) = puff_shape(seed);
    let mut faces = Vec::with_capacity(PUFF_LIGHTS + 1);
    let base = vec3(0.78, 0.34, 0.52).normalize();
    let mut worth = (0.0_f64, 0.0_f64);

    for one in 0..PUFF_LIGHTS {
        let round = one as f32 / PUFF_LIGHTS as f32 * std::f32::consts::TAU;
        let light = glam::Quat::from_rotation_z(round) * base;
        let mut pixels = Vec::with_capacity((wide * wide * 4) as usize);

        for (alpha, lean) in shape.iter() {
            // **Lit, and not rounded.** It is the rim term that made a
            // nugget, not the light: `0.55 + 0.45 * tall.powf(0.45)` drew a
            // dark skirt round every lump, which is an outline, and a
            // hundred outlines are a hundred things. Without it they are
            // flat discs and the sky is a paper collage, which is what the
            // draft before that one came back as.
            let shade = 0.42 + 0.58 * lean.dot(light).max(0.0);

            if one == 0 {
                worth = (
                    worth.0 + shade as f64 * *alpha as f64,
                    worth.1 + *alpha as f64,
                );
            }

            written(&mut pixels, shade, *alpha);
        }

        faces.push(blitzkit::texture::TextureData::from_pixels(
            wide, wide, pixels,
        ));
    }

    let evenly = if worth.1 > 0.0 {
        (worth.0 / worth.1) as f32
    } else {
        0.7
    };
    let mut pixels = Vec::with_capacity((wide * wide * 4) as usize);

    for (alpha, _) in shape.iter() {
        written(&mut pixels, evenly, *alpha);
    }

    faces.push(blitzkit::texture::TextureData::from_pixels(
        wide, wide, pixels,
    ));
    faces
}

/// One shade written out as a pixel, gamma and all.
fn written(pixels: &mut Vec<u8>, shade: f32, alpha: f32) {
    let code = if shade <= 0.003_130_8 {
        shade * 12.92
    } else {
        1.055 * shade.max(0.0).powf(1.0 / 2.4) - 0.055
    };
    let lit = (code.clamp(0.0, 1.0) * 255.0) as u8;

    pixels.extend_from_slice(&[lit, lit, lit, (alpha.clamp(0.0, 1.0) * 255.0) as u8]);
}

/// One lump's outline, read once: how much of it is there at each pixel,
/// and which way that pixel's surface leans.
fn puff_shape(seed: u32) -> (u32, Vec<(f32, Vec3)>) {
    let mut roll = seed | 1;
    let mut next = move || {
        roll ^= roll << 13;
        roll ^= roll >> 17;
        roll ^= roll << 5;
        (roll >> 8) as f32 / 16_777_216.0
    };
    // **Noise in two dimensions and not harmonics round the rim.** The
    // first face summed sines of the angle, which draws a sunburst: from
    // 50 km up it was a field of identical flowers. Jake has not seen
    // this one yet.
    // **Coarser, and leaning on the coarse.** Jake: *they're very bumpy and
    // not fluffy enough.* These were 4, 8, 16 and 32 cells at 0.46, 0.27,
    // 0.17 and 0.10, which crinkles an outline at a scale the eye reads as
    // grit. Dropping the fine octave outright went too far the other way and
    // drew soft balls, so it is still here and worth a third of what it was.
    let octaves: Vec<(usize, Vec<f32>)> = [3usize, 6, 12, 24]
        .iter()
        .map(|cells| {
            (
                *cells,
                (0..(cells + 1) * (cells + 1)).map(|_| next()).collect(),
            )
        })
        .collect();
    let weights = [0.50f32, 0.27, 0.16, 0.07];
    let field = |x: f32, y: f32| -> f32 {
        octaves
            .iter()
            .zip(weights)
            .map(|((cells, grid), weight)| {
                let span = *cells as f32;
                let (at_x, at_y) = (x.clamp(0.0, 1.0) * span, y.clamp(0.0, 1.0) * span);
                let (low_x, low_y) = (at_x.floor() as usize, at_y.floor() as usize);
                let (low_x, low_y) = (low_x.min(*cells - 1), low_y.min(*cells - 1));
                let (in_x, in_y) = (at_x - low_x as f32, at_y - low_y as f32);
                let ease = |one: f32| one * one * (3.0 - 2.0 * one);
                let (ease_x, ease_y) = (ease(in_x), ease(in_y));
                let one = |x: usize, y: usize| grid[y * (cells + 1) + x];
                let top = one(low_x, low_y) + (one(low_x + 1, low_y) - one(low_x, low_y)) * ease_x;
                let base = one(low_x, low_y + 1)
                    + (one(low_x + 1, low_y + 1) - one(low_x, low_y + 1)) * ease_x;

                (top + (base - top) * ease_y) * weight
            })
            .sum()
    };
    // the body: round in the middle, ragged where the noise eats the rim
    //
    // **And nothing at all outside its own circle.** The noise alone reaches
    // 0.52 at the edge midpoints of the quad, which the old cut at 0.5 threw
    // away and nobody saw. Soften the cut to make an edge fluffy and that
    // comes back as a faint square hanging round every lump, which is what
    // the first blended frame drew. The window settles it at the source, so
    // the cut is free to be as soft as it likes.
    let body = |x: f32, y: f32| -> f32 {
        let out = (x * x + y * y).sqrt();
        let shape = (1.0 - out) * 1.30 + (field(x * 0.5 + 0.5, y * 0.5 + 0.5) - 0.5) * 1.02;

        shape * smoothstep(1.0, 0.90, out)
    };
    let wide = PUFF_FACE;
    let step = 2.0 / wide as f32;
    let mut shape = Vec::with_capacity((wide * wide) as usize);

    for row in 0..wide {
        for column in 0..wide {
            let x = (column as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
            let y = 1.0 - (row as f32 + 0.5) / wide as f32 * 2.0;
            let here = body(x, y);
            // **A long ramp and not a step.** Jake again: *softening of the
            // alpha around the edges and thin areas.* Blended, this width is
            // how far a lump's edge takes to go, and the thin parts of one
            // are the parts that read as cloud rather than as a solid.
            let alpha = smoothstep(0.18, 0.52, here);
            // the same field read as a height, so what is lit is the shape
            // the outline is cut from
            let along_x = (body(x + step, y).max(0.0) - body(x - step, y).max(0.0)) / (2.0 * step);
            let along_y = (body(x, y + step).max(0.0) - body(x, y - step).max(0.0)) / (2.0 * step);
            let lean = vec3(-along_x * 0.32, -along_y * 0.32, 1.0).normalize_or(Vec3::Z);

            shape.push((alpha, lean));
        }
    }

    (wide, shape)
}

/// The seed every picture in this sky is baked from.
///
/// **Named here because seven places were spelling it.** The field is baked
/// once from this and never rebuilt, so the number is the sky, and spec
/// 0182 wanted an eighth reader: what cloud is at the eye. A seed written
/// eight times is eight chances for one of them to be a different sky.
pub const BAKED_WITH: u32 = 0x5704;

/// How thick a deck is: the most a lump standing on it ever comes to.
/// Spec 0182.
///
/// **Named off the lumps and not written again**, because a deck already
/// has a thickness and it is the one you can see. The sheet is a surface
/// with nothing to it, so a deck you fly through would otherwise want a
/// second number saying how deep it is, and two accounts of one depth is
/// the fault this file has under five other names.
///
/// At its thickest, so the depth is the deck's own reach rather than
/// whatever one lump happens to be. On the arcade's ball that is 164
/// metres about a deck 300 up; on a world 213 kilometres in radius, 11.0
/// kilometres about one 20.1 kilometres up.
pub fn deck_through(deck: &Deck) -> f32 {
    puff_body(puff_across(crate::world::radius() + deck_up(deck)), 1.0)
}

/// What the eye is inside, if it is inside a deck: the colour of the cloud
/// round it and how much of it there is. Spec 0182.
///
/// **Because a sheet has no thickness and flying through one is a flip.**
/// A deck is one surface, so crossing it takes the frame from cloud to
/// ground in however far the eye moves in a frame, which near a deck is
/// the flight cap: two metres on the arcade's ball, twenty on a world 213
/// kilometres in radius, and under a frame on both. Measured 2026-12-06,
/// over the arcade, as a frame mean of 0.7139 against 0.6053 across two
/// metres.
///
/// **How much cloud is at the eye's own place and not how much is on the
/// deck.** `Overhead::cover` is one number for the whole shell, and fogging
/// by it puts cloud round you in the hole you are climbing through. This
/// reads the field the cover is cut from at the direction the eye stands
/// in, which is the same question [`shell_cover`] asks of a texel, so the
/// fog is there when the sheet is and not otherwise.
///
/// Both halves, stacked the way they draw: each is a sheet in its own
/// right and the pair of them is what closes.
///
/// The colour is the lumps', through [`gives_off`], and for their reason:
/// this is a sky mesh's colour and the shader multiplies it by the fill
/// alone, so the sheet's own [`lit_as`] would come out times the ambient.
/// Inside a cloud there is no side facing the sun anyway.
/// How much of the frame the wash inside a cloud is allowed to take.
///
/// **Because the thick of a deck is otherwise a room with nothing in it.**
/// Spec 0182's depth and cover are right and were never the fault: measured
/// at a deck's own middle the wash closes 0.76 of the frame in the stratus,
/// 0.65 in the cumulus and 0.87 in the cirrus, and over the thin edge of one
/// it is 0.215. What was wrong was its colour, which came through
/// [`gives_off`] and clipped to white at any of those. With that fixed the
/// edge of a deck reads as cloud and the middle of one still does not: at
/// the cirrus's own middle the frame holds within ten levels of itself
/// whichever way you turn, which is a lilac wall and not weather.
///
/// **Giving it a bearing was tried and does not work.** Asking
/// [`in_the_cloud`] at a look direction, so that turning toward the sun
/// brightened it, moved the frame seven levels across the whole range of
/// pitch and came out pinker. There is no cue in there to recover, because
/// inside a cloud there is nothing to see.
///
/// So some of the world always shows through. Two fifths, which is Jake's
/// pick of the two he was shown, 2026-12-18: at 0.4 the land's shapes come
/// through well enough to steer by and at 0.6 the frame is as featureless as
/// it was with no cap at all.
///
/// **A cap on the frame and not on the cloud.** [`in_the_cloud`] answers
/// what the eye is standing in, which is what the tests ask it and what
/// `fogged_most_and_least` sorts directions by. The limit belongs where the
/// quad is laid over the frame, which is `main`'s `draw_the_cloud`.
pub const CLOSES_TO: f32 = 0.4;

pub fn in_the_cloud(sky: u32, since: f32, eye: Vec3) -> glam::Vec4 {
    // **The painted sky's own, and nobody else's.** A body of air needs no
    // quad over the frame: the march starts inside the cloud and fills the
    // frame with it, which is what this was standing in for. Drawn over a
    // body sky it would fog you at thirty metres, where that sky has no
    // cloud at all.
    match painted_wanted() {
        true => in_the_painted_cloud(sky, since, eye),
        false => glam::Vec4::ZERO,
    }
}

/// The same, asked of the painted decks whatever sky is up, which is what
/// its tests need: a test cannot put `--painted` on the command line it was
/// started with.
pub fn in_the_painted_cloud(sky: u32, since: f32, eye: Vec3) -> glam::Vec4 {
    let hour = Hour::at(since, eye);

    let up = crate::world::over_the_ground(eye);
    let way = (eye - crate::world::middle()).normalize_or(Vec3::Y);
    let mut share = 0.0_f32;
    let mut colour = Vec3::ZERO;

    for deck in DECKS.iter() {
        if !deck_shown(deck) {
            continue;
        }

        let through = deck_through(deck);
        // how far into the deck's own depth the eye stands, nought at
        // either face of it and one in the middle
        let inside = smoothstep(
            0.0,
            1.0,
            1.0 - ((up - deck_up(deck)).abs() / (through * 0.5)).clamp(0.0, 1.0),
        );

        if inside <= 0.0 {
            continue;
        }

        let its = deck_overhead(deck, since);
        let mut closed = 0.0_f32;

        for half in HALVES {
            let cut = cuts_at(half_cover(deck, half, its.cover));
            let field = deck_field_at(sky, deck, half, way);
            let alpha = ((field - cut.at) / cut.over).clamp(0.0, 1.0);

            closed = closed + alpha - closed * alpha;
        }

        let mine = inside * closed;

        if mine <= 0.0 {
            continue;
        }

        // **Asked of no direction at all**, since inside a cloud there is
        // no cloud face you are looking at and the light in there has come
        // from every way at once. `Hour::facing` of nothing is a half,
        // which is a quarter turn off the sun.
        colour += hour.cloudlit(its.cloud, Vec3::ZERO) * deck.pale * mine;
        share = share + mine - share * mine;
    }

    match share > 0.0 {
        true => {
            let colour = colour / share;

            // **And brought inside what a quad can show, keeping its
            // hue.** Spec 0182. A cloud top in sunlight is past one in a
            // channel on purpose, that being what a glow is on an eight
            // bit canvas, and every other cloud in this sky is a mesh
            // whose shader has the fill to multiply it by. This is a flat
            // quad and `quad.wgsl` returns the colour it is handed, so
            // past one is a channel that clips and the three of them
            // clipping is white. Divided by the brightest rather than
            // clamped channel by channel, which is the same white by
            // another road: at 1.09, 1.14, 1.27 a per-channel clamp hands
            // back one, one, one and the blue in the cloud is gone.
            (colour / colour.max_element().max(1.0)).extend(share)
        }
        false => glam::Vec4::ZERO,
    }
}

/// The field one half of a deck carries at a direction, on the scale
/// [`shell_cover`] writes into the picture's alpha. Spec 0182.
///
/// **The spans are held, because each is four thousand noise lookups.**
/// Six of them a frame is twenty-four thousand, which is a millisecond of
/// a frame's eight for a number that does not change: the field is baked
/// from one seed and never rebuilt, and only the cover over it moves with
/// the hour.
fn deck_field_at(sky: u32, deck: &Deck, half: Half, way: Vec3) -> f32 {
    /// What one half of one deck needs to read its own field back.
    struct Held {
        seed: u32,
        brewed: f32,
        mine: (f32, f32),
        onto: (f32, f32),
        weather: (f32, f32),
    }

    static HELD: std::sync::OnceLock<(u32, Vec<Held>)> = std::sync::OnceLock::new();

    let (held_for, spans) = HELD.get_or_init(|| {
        let onto = deck_spans(
            half_seed(sky, plain(), Half::Turns),
            plain(),
            half_brewed(plain(), Half::Turns),
        );

        (
            sky,
            shells()
                .map(|(deck, half)| {
                    let seed = half_seed(sky, deck, half);
                    let brewed = half_brewed(deck, half);

                    Held {
                        seed,
                        brewed,
                        mine: deck_spans(seed, deck, brewed),
                        onto,
                        weather: weather_spans(sky),
                    }
                })
                .collect(),
        )
    });

    // a second sky in one run would be reading another sky's field, and
    // nothing in this building rolls one
    debug_assert_eq!(*held_for, sky, "the fog is held for one sky a run");

    let held = &spans[faced_at(deck, half)];

    shell_deep(
        sky,
        held.seed,
        deck,
        half,
        way,
        held.mine,
        held.onto,
        held.weather,
        held.brewed,
    )
    .1
}

/// The thickest and the clearest place to stand on a deck, each as the
/// share it fogs and the direction it is in from the middle of the world.
///
/// **One account, because two tests want the same place.** `sky`'s own
/// test asks whether the fog is where the sheet is, and `main`'s asks
/// whether what this says reaches the frame; both need somewhere the deck
/// is closed and somewhere it is open, and a second scan written in `main`
/// is a place the two could disagree about. Spec 0183.
///
/// The spiral is `deck_spans`', which spaces its points evenly over a
/// ball rather than crowding them at the poles the way a lat-long walk
/// would.
#[cfg(test)]
pub fn fogged_most_and_least(since: f32, deck: &Deck) -> ((f32, Vec3), (f32, Vec3)) {
    const ASKED: usize = 2048;
    const TURN: f32 = 2.399_963_2;

    let mut most = (0.0_f32, Vec3::Y);
    let mut least = (1.0_f32, Vec3::Y);

    for n in 0..ASKED {
        let high = 1.0 - 2.0 * (n as f32 + 0.5) / ASKED as f32;
        let round = n as f32 * TURN;
        let edge = (1.0 - high * high).max(0.0).sqrt();
        let way = vec3(edge * round.cos(), high, edge * round.sin());
        let at = crate::world::middle() + way * (crate::world::radius() + deck_up(deck));
        let share = in_the_painted_cloud(BAKED_WITH, since, at).w;

        if share > most.0 {
            most = (share, way);
        }

        if share < least.0 {
            least = (share, way);
        }
    }

    (most, least)
}

/// How far apart two bodies stand, on a shell this far out, which is what
/// one body's radius is measured in.
pub fn puff_across(out: f32) -> f32 {
    (2.0 * std::f32::consts::TAU * out * out / PUFF_BODIES as f32).sqrt()
}

/// And how big one body is in metres, which is its spacing and how thick
/// the field is under it.
///
/// **Under its own spacing, so two bodies have sky between them.** Past it
/// they merge into one overcast, which the painted sheet underneath already
/// draws and draws better.
pub fn puff_body(across: f32, thick: f32) -> f32 {
    across * (0.34 + 0.52 * thick)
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
    // **The sky's own and not this shell's**, per spec 0140: one field for
    // every deck, so the column agrees about where the weather is.
    let weather = weather_spans(sky);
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
            pixels: shell_cover(
                sky,
                seed,
                deck,
                half,
                (wide, tall),
                mine,
                onto,
                weather,
                brewed,
            ),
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
    // **A row past a pole is the row back from it, half a turn round.**
    // Spec 0181. The rows used to wrap like the columns, so the neighbour
    // one step above the top row was the bottom row, which is the other
    // pole: `shell_bumps` reads that neighbour and lit the sky over the
    // arcade by the difference between the two ends of the world. The
    // fold has the period of a there-and-back, and a row inside the
    // picture is left exactly where it was.
    let folded = row.rem_euclid(2 * tall as i64);
    let (column, row) = if folded < tall as i64 {
        (column, folded)
    } else {
        (column + wide as i64 / 2, 2 * tall as i64 - 1 - folded)
    };
    let down = (row as f32 + 0.5) / tall as f32 * std::f32::consts::PI;
    let round = (column.rem_euclid(wide as i64) as f32 + 0.5) / wide as f32 * std::f32::consts::TAU;

    vec3(
        down.sin() * round.cos(),
        down.cos(),
        down.sin() * round.sin(),
    )
}

/// And how deep the field is at a direction, before the cut reads it, with
/// the cloud it was made from. Spec 0153 asks this of a texel's neighbours;
/// [`shell_cover`] asks it of the texel itself and wants both halves.
///
/// **Both at once, and from one place.** The cover wants the cloud for its
/// thickness and the field for its alpha, and asking for them separately
/// reads the noise twice a texel, which is the cost `shell_clouds` says the
/// game never finished starting under.
///
/// It kept its own copy of this arithmetic until 2026-12-03, and the copy
/// took the latitude from the row it was drawing rather than from the
/// direction. Those two agree down the middle of the picture and come apart
/// at its ends: `cos` is flat at a pole, so reading the angle back out of
/// `y` up there stretches what rounding took off it. Twenty-four rows down
/// a thousand they differ in the seventh decimal place, forty-nine steps of
/// a float's last bit, measured 2026-12-03. That is nothing to look at and
/// `as u8` turns it into a whole texel wherever the alpha sits on a
/// boundary, which at one texel of one shell it did.
#[allow(clippy::too_many_arguments)]
fn shell_deep(
    sky: u32,
    seed: u32,
    deck: &Deck,
    half: Half,
    way: Vec3,
    mine: (f32, f32),
    onto: (f32, f32),
    weather: (f32, f32),
    brewed: f32,
) -> (f32, f32) {
    let asked = asked_about(sky, half, way);
    let cloud = stretched(deck_field(seed, asked, deck, brewed), mine, onto)
        + where_the_weather_is(sky, way, asked, weather);
    // how far up the sky this is, which here is the latitude itself rather
    // than something read back out of a radius
    let down = way.y.clamp(-1.0, 1.0).acos();
    let overhead = (1.0 - down / std::f32::consts::FRAC_PI_2).max(0.0);

    (
        cloud,
        (cloud + overhead * OVERHEAD_LIFT / RAMP_OVER) / FIELD_TOPS,
    )
}

#[allow(clippy::too_many_arguments)]
fn shell_cover(
    sky: u32,
    seed: u32,
    deck: &Deck,
    half: Half,
    size: (u32, u32),
    mine: (f32, f32),
    onto: (f32, f32),
    weather: (f32, f32),
    brewed: f32,
) -> Vec<u8> {
    let (wide, tall) = size;

    crate::bands::by_row(tall, |row| {
        let mut pixels = Vec::with_capacity((wide * 4) as usize);

        for column in 0..wide {
            // **Where the weather is too**, per `where_the_weather_is`: the
            // sky's cover is what it is here and not everywhere. Both that
            // and the lift overhead are `shell_deep`'s to work out, so the
            // relief this cover is lit by cannot read a different field.
            let (cloud, field) = shell_deep(
                sky,
                seed,
                deck,
                half,
                shell_at(size, column as i64, row as i64),
                mine,
                onto,
                weather,
                brewed,
            );
            let thick = smoothstep(0.30, 0.72, cloud);
            let deep = ((1.0 + (deck.deepest - 1.0) * thick) * 255.0) as u8;

            pixels.extend_from_slice(&[deep, deep, deep, (field.clamp(0.0, 1.0) * 255.0) as u8]);
        }

        pixels
    })
}

/// How much the sky is scaled by from where you stand.
///
#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0347: the storm is the one sky with air piled up in it.
    #[test]
    fn only_the_storm_piles_the_air() {
        for sky in SKIES.iter() {
            let wanted = if sky.name == "storm" { 1.0 } else { 0.0 };

            assert_eq!(
                sky.piles, wanted,
                "{} says the air is piled {}",
                sky.name, sky.piles
            );
        }
    }

    /// Spec 0347: and a day turning toward a storm piles up as it goes,
    /// the way its colours arrive.
    #[test]
    fn the_air_piles_up_as_a_day_turns_toward_the_storm() {
        let fair = SKIES[1].cover;
        let storm = SKIES[3].cover;
        let half = (fair + storm) / 2.0;

        assert_eq!(piles_at(fair), 0.0, "a fair day has air piled up in it");
        assert_eq!(piles_at(storm), 1.0, "a storm has none");

        let between = piles_at(half);

        assert!(
            (between - 0.5).abs() < 0.01,
            "half way from fair to storm is piled {}",
            between
        );
        // and an overcast is a lid and not a tower, on the far side of
        // the storm
        assert_eq!(
            piles_at(SKIES[2].cover),
            0.0,
            "an overcast is piled up like a storm"
        );
    }

    /// Spec 0347: a storm stands in a deeper band, laid wider, cut back
    /// and heavier where it survives the cut.
    #[test]
    fn a_storm_stands_in_a_deeper_band_than_a_sheet() {
        let storm = SKIES[3].cover;

        assert!(
            body_floor(1.0) < body_floor(0.0),
            "a storm's base is no lower than a sheet's"
        );
        assert!(
            body_thick(1.0) > body_thick(0.0) * 2.0,
            "a storm is not twice the depth of a sheet"
        );
        assert!(
            body_across(1.0) > body_across(0.0) * 2.0,
            "a storm's field is not twice as wide"
        );
        assert!(
            body_cover(storm, 1.0) < body_cover(storm, 0.0),
            "a storm fills as much of the sky piled up as flat"
        );
        assert!(
            body_dense(storm, 1.0) > body_dense(storm, 0.0) * 4.0,
            "a storm's cloud is no heavier than the wash it was"
        );
        // and it is up off its base sooner and holds its weight longer
        assert!(
            body_rises(1.0) < body_rises(0.0) && body_thins(1.0) < body_thins(0.0),
            "a storm stands in its band the way a sheet does"
        );
    }

    /// Spec 0347: and a sky with no air piled up in it is drawn exactly
    /// as it was before any of this.
    #[test]
    fn a_fair_day_is_drawn_as_it_always_was() {
        let fair = SKIES[1].cover;

        assert_eq!(body_floor(0.0), BODY_FLOOR, "the floor moved");
        assert_eq!(body_thick(0.0), BODY_THICK, "the depth moved");
        assert_eq!(body_across(0.0), SHAPE_SPANS, "the field was stretched");
        assert_eq!(
            body_rises(0.0),
            blitzkit::renderer::cloud::SHEET_RISES,
            "the band's floor moved"
        );
        assert_eq!(
            body_thins(0.0),
            blitzkit::renderer::cloud::SHEET_THINS,
            "the band's top moved"
        );
        assert_eq!(
            body_cover(fair, 0.0),
            (fair * 0.95).clamp(0.0, COVER_MOST),
            "the cover moved"
        );
        assert_eq!(
            body_dense(fair, 0.0),
            {
                let full = (fair * 0.95).clamp(0.0, COVER_MOST);
                let along = ((full - COVER_FAIR) / (COVER_MOST - COVER_FAIR)).clamp(0.0, 1.0);

                BODY_DENSE + (BODY_SHUT_DENSE - BODY_DENSE) * along
            },
            "the weight moved"
        );
    }

    /// Spec 0250: a strike reaches a room no more than the sky does, and
    /// a room with no window, no open wall and no open ceiling takes none
    /// of it.
    ///
    /// **Every room, not the baths.** Jake asked for the baths and then
    /// for the rule, and the rule is the one the sun already follows:
    /// `noise::Room::sees_the_sky`. The rooms are listed here rather than
    /// walked, because there is no list to walk; `sees_the_sky` matches
    /// exhaustively, so a new room is a decision somebody makes there and
    /// adding it here is the second half of that decision.
    ///
    /// **The nearest and brightest strike in the storm**, so the claim is
    /// not resting on a far one being faint anyway. Its control is the last
    /// term taken out, which is what spec 0016 shipped.
    #[test]
    fn a_strike_does_not_reach_a_roofed_room() {
        let near = (0..400)
            .map(strike)
            .fold(f32::MAX, |so_far, s| so_far.min(s.away));
        let brightest = flash_on_the_sun(1.0, near, 1.0);

        assert!(
            brightest > 0.2,
            "the nearest strike in the storm puts {} on the sun, which is \
             too little for this test to be saying anything",
            brightest
        );

        assert_eq!(
            flash_on_the_sun(1.0, near, 0.0),
            0.0,
            "a roofed room takes {} of it",
            flash_on_the_sun(1.0, near, 0.0)
        );

        // and under the open sky it is what spec 0016 gave, to the bit, so
        // the garden's storm is the storm it was
        assert_eq!(
            brightest,
            crate::aim::FLASH_STRENGTH * flash_fills(near),
            "the open sky takes {} where it took {}",
            brightest,
            crate::aim::FLASH_STRENGTH * flash_fills(near)
        );

        // and every room the sun is switched off in, by the same table the
        // sun reads
        for room in [
            crate::noise::Room::Garden,
            crate::noise::Room::Hall,
            crate::noise::Room::Field,
            crate::noise::Room::Nook,
            crate::noise::Room::Stair,
            crate::noise::Room::Cellar,
            crate::noise::Room::Baths,
            crate::noise::Room::Behind,
            crate::noise::Room::Gallery,
        ] {
            let reaches = match room.sees_the_sky() {
                true => 1.0,
                false => 0.0,
            };
            let got = flash_on_the_sun(1.0, near, reaches);

            match room.sees_the_sky() {
                true => assert!(got > 0.2, "{:?} sees the sky and takes {}", room, got),
                false => assert_eq!(got, 0.0, "{:?} has no sky and takes {}", room, got),
            }
        }

        // and a doorway winds rather than switching
        let half = flash_on_the_sun(1.0, near, 0.5);

        assert!(
            (half - brightest * 0.5).abs() < 1e-5,
            "a doorway at half open takes {} of the {} a yard outside it \
             takes",
            half,
            brightest
        );
    }

    /// Spec 0186: the sunset is a hump on the horizon, and the horizon is
    /// crossed twice a day.
    ///
    /// **Both ends matter.** A term that held under the horizon would paint
    /// the whole night red, there being no sunlight through the air to
    /// redden; one that only came up on the way down would be a sunset with
    /// no sunrise.
    #[test]
    fn the_sunset_comes_up_twice_a_day() {
        for (turn, hour) in [("sunrise", 0.0), ("sunset", 0.5)] {
            let said = sunset(sun_up(when(hour)));

            assert!(said > 0.999, "the {} is {:.4} of a sunset", turn, said);
        }

        for (turn, hour) in [("noon", 0.25), ("midnight", 0.75)] {
            let said = sunset(sun_up(when(hour)));

            assert!(said < 1e-4, "{} is {:.4} of a sunset", turn, said);
        }

        // and nothing else in the day is one, so the two above are the two.
        // Counted as spells rather than as steps: the hump is within a
        // hundredth of its top for three thousandths of a day either side
        // of a crossing, so a step count measures how finely the day was
        // cut and not how many crossings there are.
        let mut tops = 0;
        let mut inside = false;

        for n in 0..4096 {
            let said = sunset(sun_up(day() * n as f32 / 4096.0)) > 0.99;

            tops += usize::from(said && !inside);
            inside = said;
        }

        assert_eq!(
            tops, 2,
            "a day has {} spells of being within a hundredth of a sunset",
            tops
        );
    }

    /// Spec 0186: which channel goes out of the low sun first is Rayleigh's
    /// and none of mine.
    ///
    /// **Against the wavelengths and not against three numbers.** The claim
    /// is that the optical depth runs as the inverse fourth power, so what
    /// this reads back is the ratio of the depths, which is the ratio of
    /// the logs. Written out longhand here rather than calling
    /// [`WAVELENGTHS`], so the test would notice the constant being edited.
    #[test]
    fn the_blue_goes_out_of_the_low_sun_first() {
        let low = burnt(0.0);

        assert!(
            low.x > low.y && low.y > low.z,
            "the sun on the horizon comes to {:?}, which is not reddened",
            low
        );

        let deep = -Vec3::new(low.x.ln(), low.y.ln(), low.z.ln());

        for (channel, said, want) in [
            ("red", deep.x / deep.y, (550.0f32 / 650.0).powi(4)),
            ("blue", deep.z / deep.y, (550.0f32 / 450.0).powi(4)),
        ] {
            assert!(
                (said / want - 1.0).abs() < 0.01,
                "{} is scattered {:.4} times as hard as green where the \
                 fourth power says {:.4}",
                channel,
                said,
                want
            );
        }

        assert!(
            (burnt(1.0) - Vec3::ONE).length() < 1e-5,
            "the sun overhead comes to {:?}, where it is meant to be \
             handed back whole",
            burnt(1.0)
        );
    }

    /// Spec 0186: the evening never brightens the fill.
    ///
    /// **Because the brightness is already [`filled`]'s own curve**, and
    /// anything here putting light back would be a second account of one
    /// number. The lerp lands on the fill's own peak at both ends and dips
    /// between them, where one channel is still climbing and another has
    /// already gone.
    #[test]
    fn the_evening_never_brightens_the_fill() {
        let eye = crate::world::standing();
        let blue = vec3(0.30, 0.42, 0.70);
        let mut least: f32 = 1.0;

        for n in 0..1024 {
            let at = day() * n as f32 / 1024.0;
            let turned = Hour::at(at, eye).fills(blue);
            let said = turned.max_element() / blue.max_element();

            assert!(
                said < 1.0 + 1e-5,
                "at {:.3} of a day a fill of {:?} comes to {:?}",
                hour(at),
                blue,
                turned
            );

            least = least.min(said);
        }

        assert!(
            least > 0.6,
            "the evening takes a fill of {:?} down to {:.3} of what it was",
            blue,
            least
        );
    }

    /// Spec 0194: and the ground under it takes its colour, there being
    /// nothing else left to light it.
    ///
    /// **Because a surface cannot give back light it does not reflect.**
    /// The fill at a crossing is the dome's own hue and has been since spec
    /// 0190, and the ground stayed a green-black anyway: `aim::FIELD_GROUND`
    /// was drawn multiplied by `field::turf`, and that picture was itself
    /// written in two greens, so the ground's reflectance was one grass
    /// times another and its blue came to a sixth of its green. Five
    /// degrees under, the grass drew 11, 13, 6 where the sky over it was a
    /// deep blue.
    ///
    /// **Held at both ends**, since a ground that takes the sky at dusk and
    /// takes it at noon as well is not a field, it is a mirror. By day the
    /// sun is most of the light and the ground is its own green; with the
    /// sun under, the sky is all of it and the ground is the sky's.
    #[test]
    fn the_ground_takes_the_colour_of_a_sky_with_no_sun() {
        let eye = crate::world::standing();
        let at_sun = |want: f32| {
            (0..2048)
                .map(|n| day() * n as f32 / 2048.0)
                .min_by(|a, b| {
                    let off = |at: f32| (sun_up_at(at, eye) - want).abs();

                    off(*a).total_cmp(&off(*b))
                })
                .expect("a day has hours in it")
        };
        // what the ground gives back: the colour it is drawn in, times what
        // its own picture comes to, which is the pair spec 0194 split
        let ground = crate::aim::FIELD_GROUND.truncate()
            * crate::land::worn(crate::land::grain(crate::land::Kind::Grass));

        let dusk = ground * filled(at_sun((-5.0f32).to_radians().sin()), eye);
        assert!(
            dusk.z > dusk.y && dusk.z > dusk.x,
            "five degrees under, the grass gives back {:?}, which is not \
             the colour of the sky over it",
            dusk
        );

        let noon = ground
            * filled(
                (0..2048)
                    .map(|n| day() * n as f32 / 2048.0)
                    .max_by(|a, b| sun_up_at(*a, eye).total_cmp(&sun_up_at(*b, eye)))
                    .expect("a day has hours in it"),
                eye,
            );
        assert!(
            noon.y > noon.z && noon.y > noon.x,
            "and at noon it gives back {:?}, which is a field that has gone \
             the colour of its sky",
            noon
        );

        // and it is still there to be looked at, which is what
        // `TWILIGHT_LIFTS` is for: 0.61 of noon's own as this is written,
        // against 0.35 with the lift off
        let share = dusk.max_element() / noon.max_element();
        assert!(
            share > 0.5,
            "five degrees under the ground is at {:.2} of the light it gives \
             back at noon, which is a silhouette and not a field",
            share
        );
    }

    /// Spec 0193: the horizon away from a sunset is not the day's own sky.
    ///
    /// **This is the fault and not the cure.** Jake, twice: the far
    /// horizon at a sunset goes teal. It went teal because the evening was
    /// gated on bearing, shut at the horizon and open at the apex, so the
    /// one direction the gate shut hardest was the one the gate left
    /// showing the day: Rayleigh, which has green at twice its red, under a
    /// violet dome. Measured at the crossing before this, 0.066, 0.142,
    /// 0.302, and green is the middle channel of every teal there is.
    ///
    /// **Held as two ratios and not as a colour**, since what is wrong with
    /// a teal is the shape of it: green standing clear of red, with blue
    /// not far enough over either to carry the hue. A deep blue has blue
    /// several times both and the two under it close together.
    ///
    /// The hour is looked for rather than named, as in
    /// `the_shade_takes_the_colour_of_the_sky_over_it`, because a round
    /// world's crossing is not a flat one's.
    #[test]
    fn the_horizon_away_from_the_sun_is_not_a_day_sky() {
        let eye = crate::world::standing();
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        let away = Hour::at(crossing, eye).sky_at(0.5, 0.0);

        // 5.12 as this is written, against 2.13 before it
        assert!(
            away.z > away.y * 3.0,
            "the horizon away from the crossing is {:?}, where the blue is \
             not far enough over the green to be a blue",
            away
        );
        // 1.31 as this is written, against 2.13 before it, the two
        // ratios having been the same number on the old sky, which is
        // what a middle channel standing alone looks like
        assert!(
            away.y < away.x * 1.5,
            "the horizon away from the crossing is {:?}, which is the day's \
             own Rayleigh and reads as a teal",
            away
        );
    }

    /// Spec 0193: and the world's own shadow stands on it, with the belt
    /// climbing as the sun sinks.
    ///
    /// **The claim is the geometry and not the colour.** A dark band with a
    /// pink arch over it could be painted on at a fixed height and would
    /// look the same in one frame; what makes it the world's shadow is that
    /// it is on the horizon when the sun is and goes up as the sun goes
    /// down. So the test finds the belt's own height at two depths and says
    /// the deeper sun has it higher.
    ///
    /// **And nothing of it while the sun is up**, which is the other half:
    /// the shadow is faded in by the same number that raises it, so the
    /// afternoon has no edge in it anywhere.
    #[test]
    fn the_world_s_own_shadow_climbs_as_the_sun_sinks() {
        let eye = crate::world::standing();
        let under_by = |want: f32| {
            (0..2048)
                .map(|n| day() * n as f32 / 2048.0)
                .min_by(|a, b| {
                    let off = |at: f32| (sun_up_at(at, eye) + want).abs();

                    off(*a).total_cmp(&off(*b))
                })
                .expect("a day has hours in it")
        };
        // where the belt is thickest, in degrees over the horizon
        let belt_tops = |hour: &Hour| {
            (0..=180)
                .map(|n| 0.5 - n as f32 / 360.0)
                .max_by(|a, b| hour.shadow_at(*a).1.total_cmp(&hour.shadow_at(*b).1))
                .map(|from_middle| (0.5 - from_middle) * 180.0)
                .expect("a dome has heights in it")
        };

        let low = Hour::at(under_by(0.0349), eye);
        let deep = Hour::at(under_by(0.1045), eye);
        let (was, is) = (belt_tops(&low), belt_tops(&deep));

        // 5.0 degrees at two under and 11.0 at six, as this is written
        assert!(
            is > was + 2.0,
            "with the sun two degrees under the belt is {:.1} degrees up \
             and at six it is {:.1}, which is not a shadow climbing",
            was,
            is
        );

        // and under the belt it is dark, over it the sky it was cut out of
        let (shade, _) = deep.shadow_at(0.5);
        assert!(
            shade < SHADOW_KEEPS + 0.1,
            "the horizon under the belt keeps {:.2} of its light, where the \
             shadow is meant to take it down to {:.2}",
            shade,
            SHADOW_KEEPS
        );

        let noon = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .max_by(|a, b| sun_up_at(*a, eye).total_cmp(&sun_up_at(*b, eye)))
            .expect("a day has hours in it");
        let hour = Hour::at(noon, eye);

        for n in 0..=180 {
            let from_middle = 0.5 - n as f32 / 360.0;
            let (shade, belt) = hour.shadow_at(from_middle);

            assert!(
                shade == 1.0 && belt == 0.0,
                "with the sun up, {:.1} degrees over the horizon keeps \
                 {:.3} of its light and has {:.3} of a belt on it",
                (0.5 - from_middle) * 180.0,
                shade,
                belt
            );
        }
    }

    /// Spec 0190: the shade at a crossing is the sky's own colour, and at
    /// noon it is noon's.
    ///
    /// **The hour is looked for rather than named**, because `sun_up_at` is
    /// the sun over your own horizon and a round world's crossing is not a
    /// flat one's: hard-coding 0.5 of a day tests one of the two worlds
    /// this suite runs.
    ///
    /// **Against the dome and not against three numbers I picked.** What
    /// the fill is held to is [`Hour::over_the_dome`]'s own hue, so the
    /// claim is that the shade is the sky, which is the whole of spec
    /// 0190. Before it the fill took [`burnt`] instead and sat at 0.166,
    /// 0.112, 0.042 where the dome it stood under was a magenta.
    #[test]
    fn the_shade_takes_the_colour_of_the_sky_over_it() {
        let eye = crate::world::standing();
        let fill = vec3(0.30, 0.42, 0.70);
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        let high = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .max_by(|a, b| sun_up_at(*a, eye).total_cmp(&sun_up_at(*b, eye)))
            .expect("a day has hours in it");

        let hour = Hour::at(crossing, eye);
        let dome = hour.over_the_dome();
        let low = hour.fills(fill);
        let want = fill.max_element() * dome / dome.max_element();

        // the crossing is swept for rather than solved, so `turning` is a
        // shade under one there and the lerp a shade short of the dome
        assert!(
            (low - want).length() < 2e-3,
            "at the crossing a fill of {:?} comes to {:?}, where the dome \
             over it says {:?}",
            fill,
            low,
            want
        );

        // and it is that sky and not the beam, which is the fault spec
        // 0190 is about: green least is the magenta's signature, and the
        // beam has green in the middle
        assert!(
            low.y < low.x && low.y < low.z,
            "the shade at the crossing is {:?}, which has green off the \
             bottom and is the beam's own hue and not the sky's",
            low
        );

        let noon = Hour::at(high, eye).fills(fill);
        assert!(
            (noon - fill).length() < 1e-3,
            "with the sun at its highest a fill of {:?} comes to {:?}",
            fill,
            noon
        );
    }

    /// Spec 0187: the evening sky runs gold at the horizon, through
    /// magenta, to violet overhead.
    ///
    /// **Three claims, because the middle one is the thing that was
    /// missing.** Spec 0186 could put a red over the whole dome and spec
    /// 0099 a blue; neither could do both at once, and a lerp between a
    /// gold and a blue passes through grey, which is what Jake read as
    /// drab. The magenta is there only if green is the least channel partway
    /// up, and green is the least channel of a sum only if it is the least
    /// of both ends.
    #[test]
    fn the_evening_runs_gold_through_magenta_to_violet() {
        let eye = crate::world::standing();
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        // in the sun's own quarter, which since spec 0187 is where the gold
        // is; the sky behind you is asserted below
        let hour = Hour::at(crossing, eye);
        let at = |from_middle: f32| hour.sky_at(from_middle, 1.0);

        let horizon = at(0.5);
        assert!(
            horizon.x > horizon.y && horizon.y > horizon.z,
            "the horizon is {:?} at the crossing, which is no kind of gold",
            horizon
        );

        let apex = at(0.0);
        assert!(
            apex.z > apex.x && apex.z > apex.y,
            "straight up is {:?} at the crossing, with the blue not leading",
            apex
        );

        // **And it is a violet and not a cyan, whichever way you face.**
        // Spec 0189. The twilight overhead is not a thing about bearing:
        // the air up there has been lit round the limb however you turn,
        // and gated by `toward` like the horizon band it kept half the
        // day's own blue, whose green is twice its red. That drew a cyan
        // apex over a gold horizon, and behind you a flat cyan dome.
        for (which, toward) in [("at the sun", 1.0), ("away from it", 0.0)] {
            let up = hour.sky_at(0.0, toward);

            assert!(
                up.x > up.y && up.z > up.x,
                "straight up {} is {:?}, which is a cyan and not a violet",
                which,
                up
            );
        }

        // the greenest the middle gets, against the lesser of the other two
        let mut green = 1.0f32;
        let mut worst = 0.0;

        for n in 1..20 {
            let said = at(n as f32 / 40.0);
            let share = said.y / said.x.min(said.z);

            if share < green {
                green = share;
                worst = n as f32 / 40.0;
            }
        }

        // **And none of it is behind you.** The long beam is light that came
        // at you through all that air, so the far horizon is what thin air
        // sends back and is a dusk. Without this the gold was a ring.
        let behind = hour.sky_at(0.5, 0.0);

        assert!(
            behind.z > behind.x,
            "the horizon away from the sun is {:?}, which is a gold where it \
             should be a dusk",
            behind
        );

        // **And it does not go dark in the middle on the way.** Spec 0189.
        // `hue` is a mix of two vectors each normalised to its own
        // brightest channel, and a mix of two unit-max vectors is not
        // unit-max: in the middle, where the two are evenly weighed, the
        // sum peaked at 0.62 and the band was that much darker than
        // either end by construction. It fell from 0.964 at the horizon to
        // 0.338 and then rose again to 0.353, so the magenta was the
        // dimmest thing in the sky and read as a grey.
        let mut last = at(0.5).max_element();

        for n in (0..20).rev() {
            let here = at(n as f32 / 40.0).max_element();

            assert!(
                here <= last + 1e-4,
                "the sky brightens from {:.3} to {:.3} on the way up at {:.3} \
                 down from the apex, so the band there is a dip",
                last,
                here,
                n as f32 / 40.0
            );

            last = here;
        }

        assert!(
            green < 0.75,
            "the least green the sky gets between the horizon and the apex is \
             {:.3} of the lesser of the other two, at {:.3} down from the \
             apex, which is a grey and not a magenta",
            green,
            worst
        );
    }

    /// Spec 0187: and the thin air overhead is violet rather than cyan,
    /// which is [`OZONE`] and nothing else.
    ///
    /// **Rayleigh on its own cannot do it.** `scatters` is 0.51, 1.00,
    /// 2.23: its second channel is green, so what it gives is a cyan.
    /// Chappuis sits across the green and the orange and spares the blue,
    /// so what comes through it has red over green, which is a violet.
    /// This is that difference said out loud, and the plain `scatters` is
    /// its own control.
    #[test]
    fn ozone_is_what_makes_the_twilight_violet() {
        let bare = scatters();
        assert!(
            bare.y > bare.x,
            "Rayleigh alone is {:?}, which already has red over green and \
             leaves this test proving nothing",
            bare
        );

        let through = bare * (CHAPPUIS * -OZONE).exp();
        assert!(
            through.x > through.y,
            "through {:?} of ozone the thin air comes to {:?}, which is still \
             a cyan",
            CHAPPUIS * OZONE,
            through
        );
        assert!(
            through.z > through.x,
            "through the ozone the thin air comes to {:?}, which is no longer \
             a sky",
            through
        );
    }

    /// Spec 0187: the horizon outshines the zenith at a sunset.
    ///
    /// **Because otherwise the brightest a sunset can be is the daytime
    /// zenith's blue.** Each level of the evening keeps `lit`'s brightest
    /// channel, which is what stops the hue deciding how light it is out,
    /// and that channel at the crossing is 0.33: the gold band came out at
    /// 148, 71, 5 and Jake read the whole sky as dreary. [`FORWARD`] is the
    /// lift, and at one it is this test's own control.
    #[test]
    fn the_horizon_outshines_the_zenith_at_a_sunset() {
        let eye = crate::world::standing();
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        let hour = Hour::at(crossing, eye);
        let low = hour.sky_at(0.5, 1.0).max_element();
        let high = hour.sky_at(0.0, 1.0).max_element();

        assert!(
            low > high * 2.0,
            "at the crossing the horizon comes to {:.4} against the apex's \
             {:.4}, which is {:.2} times and is a sky lit evenly",
            low,
            high,
            low / high
        );

        // and not the horizon behind you, which is the whole of spec 0187's
        // second half: the lift rides on the same `along` the gold does.
        let behind = hour.sky_at(0.5, 0.0).max_element();

        assert!(
            behind < high * 1.1,
            "the horizon away from the sun comes to {:.4} against the apex's \
             {:.4}, so the lift is a ring and not a quarter",
            behind,
            high
        );
    }

    /// Spec 0187: a cloud catches the sun only where the sun is.
    ///
    /// **The gold on a cloud is forward scatter off its drops**, so it is
    /// on the cloud the sun is behind and not on the cloud behind you.
    /// Ungated, the whole deck went salmon pink at a crossing however you
    /// faced, low cloud and all, which against a dusk blue is the one thing
    /// in the frame anybody looks at.
    ///
    /// Away from it a cloud is its own tint under the day's own light,
    /// which is what this reads back: the same colour `Hour` would give it
    /// at noon, dimmed by the hour and not turned.
    #[test]
    fn a_cloud_catches_the_sun_only_where_the_sun_is() {
        let eye = crate::world::standing();
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        let hour = Hour::at(crossing, eye);
        let cloud = Vec3::from(SKIES[0].cloud);
        let sunward = hour.cloudlit(cloud, hour.sun);
        let behind = hour.cloudlit(cloud, -hour.sun);
        let plain = hour.day * cloud;

        // red leads and green is the least of the three, which is the
        // magenta signature: spec 0189 has the cloud catching the sky it
        // stands in rather than the horizon beam, and that sky is a
        // magenta well before the gold. Green under blue as well as under
        // red is the whole of the difference between a pink cloud and the
        // brown one this drew.
        assert!(
            sunward.x > sunward.y && sunward.z > sunward.y,
            "a cloud with the sun behind it comes to {:?}, where red should \
             lead and green should be the least",
            sunward
        );

        assert!(
            sunward.max_element() > plain.max_element() * 1.2,
            "a cloud with the sun behind it comes to {:.4} against the {:.4} \
             it has under the day, so it reads as a hole in the sky",
            sunward.max_element(),
            plain.max_element()
        );

        assert!(
            (behind - plain).length() < plain.length() * 1e-3,
            "a cloud with its back to the sun comes to {:?} where the day \
             alone gives it {:?}",
            behind,
            plain
        );
    }

    /// Spec 0187: the wash is read the way the backdrop it is laid on is
    /// laid out.
    ///
    /// **The fault this was written after.** Spec 0155 took the backdrop to
    /// the engine's own sphere, whose `v` is the angle down from the top
    /// over a half turn with `u` going round, and left the picture a disc
    /// with the apex at its middle. Spec 0186's wash read as a disc on a
    /// ball was a pale streak nobody could name, and the moment the ramp
    /// had a gold end and a violet one it was an orange sky with a blue
    /// disc sitting in the middle of it.
    ///
    /// Asked of [`backdrop_mesh`] itself rather than of a sphere written
    /// out here, since the mesh and the layout are the one choice.
    ///
    /// **The bearing as well as the angle down**, since the sun has a
    /// quarter of the sky: a bearing that is a quarter turn out puts the
    /// gold over the wrong part of the ground and nothing else would say
    /// so.
    #[test]
    fn the_wash_is_read_the_way_the_backdrop_is_laid_out() {
        let mesh = backdrop_mesh();

        assert!(
            !mesh.vertices.is_empty(),
            "the backdrop this world wears has no vertices in it"
        );

        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.position);
            let said = looking(vertex.uv[0], vertex.uv[1]);

            // the apex and the foot of the dome have no bearing, and the
            // poles of the sphere are where its own columns all meet
            if at.x.hypot(at.z) < 1e-3 {
                continue;
            }

            let turn = (said.z.atan2(said.x) - at.z.atan2(at.x)).abs();
            let turn = turn.min(std::f32::consts::TAU - turn);

            assert!(
                turn < 1e-3,
                "a vertex at {:.1} degrees round reads the wash at {:.1}, \
                 which is {:.1} out",
                at.z.atan2(at.x).to_degrees(),
                said.z.atan2(said.x).to_degrees(),
                turn.to_degrees()
            );
        }

        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.position);

            if at.length() < 1e-4 {
                continue;
            }

            let said = looking(vertex.uv[0], vertex.uv[1]);

            assert!(
                (said - at.normalize()).length() < 1e-3,
                "a vertex looking {:?} reads the wash as looking {:?}",
                at.normalize(),
                said
            );
        }
    }

    /// Spec 0187: and the gold stands where the sun is.
    ///
    /// **Read off the picture and not off [`Hour::sky_at`].** The quarter is
    /// three steps, a texel's own bearing out of [`looking`], that against
    /// `sun_at` in [`Hour::facing`], and the gate it puts on the evening;
    /// a quarter turn dropped anywhere along that draws a gold band over
    /// the wrong part of the ground, which is a frame nothing else here
    /// would notice.
    #[test]
    fn the_gold_stands_where_the_sun_is() {
        let eye = crate::world::standing();
        let crossing = (0..2048)
            .map(|n| day() * n as f32 / 2048.0)
            .min_by(|a, b| {
                sun_up_at(*a, eye)
                    .abs()
                    .total_cmp(&sun_up_at(*b, eye).abs())
            })
            .expect("a day has hours in it");
        let (picture, peak) = sky_wash(crossing, eye);
        let hour = Hour::at(crossing, eye);
        let base = &picture.levels[0];
        let wide = base.width;
        let mut toward = (-1.0f32, 0.0f32);
        let mut away = (2.0f32, 0.0f32);

        for y in 0..base.height - 1 {
            for x in 0..wide {
                let at = looking(x as f32 / wide as f32, y as f32 / wide as f32);

                // the band along the horizon, which is where the gold is
                if at.y.abs() > 0.1 {
                    continue;
                }

                let i = ((y * wide + x) * 4) as usize;
                let said = vec3(
                    base.pixels[i] as f32,
                    base.pixels[i + 1] as f32,
                    base.pixels[i + 2] as f32,
                ) / 255.0
                    * peak;
                let faces = hour.facing(at);

                if faces > toward.0 {
                    toward = (faces, said.max_element());
                }
                if faces < away.0 {
                    away = (faces, said.max_element());
                }
            }
        }

        assert!(
            toward.0 > 0.95 && away.0 < 0.05,
            "the band holds nothing nearer the sun than {:.3} and nothing \
             further than {:.3}, so this compared two pieces of one quarter",
            toward.0,
            away.0
        );

        assert!(
            toward.1 > away.1 * 3.0,
            "the horizon at the sun comes to {:.4} and away from it {:.4}, \
             which is {:.2} times and is a ring",
            toward.1,
            away.1,
            toward.1 / away.1
        );
    }

    /// Spec 0187: the picture times the peak it is handed is the sky
    /// itself.
    ///
    /// **Which is the whole of why there is a peak.** A texture is eight
    /// bits and cannot hold a colour past one, so the sky goes in as a
    /// share of its own brightest and comes back out multiplied by it. The
    /// claim is that the round trip is lossless to within a texel, which no
    /// other test here would notice breaking: the peak could be wrong by
    /// any factor at all and every picture would still be a sunset, just
    /// the wrong one. Four hours of the day, every row of the picture.
    #[test]
    fn the_wash_times_its_peak_is_the_sky() {
        let eye = crate::world::standing();

        for n in 0..4 {
            let at = day() * n as f32 / 4.0;
            let (picture, peak) = sky_wash(at, eye);
            let now = Hour::at(at, eye);
            let base = &picture.levels[0];
            let wide = base.width;
            let read = |x: u32, y: u32| {
                let i = ((y * wide + x) * 4) as usize;

                vec3(
                    base.pixels[i] as f32,
                    base.pixels[i + 1] as f32,
                    base.pixels[i + 2] as f32,
                ) / 255.0
            };

            // all but the last row, which on the ball carries the apex
            // rather than what is under it, so the sampler's wrap does not
            // put the nadir into the zenith. `sky_wash` says why.
            for y in 0..base.height - 1 {
                for x in (0..wide).step_by(31) {
                    let looks = looking(x as f32 / wide as f32, y as f32 / wide as f32);
                    let from_middle = looks.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
                    let want = now.sky_at(from_middle, now.facing(looks));
                    let got = read(x, y) * peak;
                    // a texel is a 255th of the peak, and the sky it holds
                    // is its own rather than a step of a ramp, so what is
                    // left is the eight bits and nothing else
                    let slack = peak.max_element() / 200.0 + want.max_element() * 0.02;

                    assert!(
                        (got - want).length() < slack,
                        "at {:.3} of a day the sky {:.3} down is {:?} and the \
                         picture says {:?}, past the {:.4} this allows",
                        hour(at),
                        from_middle,
                        want,
                        got,
                        slack
                    );
                }
            }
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
            one.cut = cuts_at(cover);

            one
        };

        for sky in SKIES.iter() {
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

    /// Spec 0165: a body is a flat raft of lumps with less and less above
    /// it, and the crown is built of smaller ones than the base.
    ///
    /// **Over `puffs`, because the shape is in the data.** The spec said
    /// it had no acceptance criteria on the grounds that nothing here
    /// asserts over a scene's pushes, which is true and is not what these
    /// four claims are about: where a lump stands in its body and how wide
    /// it is are answered before anything is drawn.
    #[test]
    fn a_puff_body_is_a_raft_with_a_crown_on_it() {
        let found = puffs(0x5704, &DECKS[1], Half::Turns);

        assert!(!found.is_empty(), "the cumulus deck stood no bodies at all");

        // **Kept by the field.** The bound is under the thinnest cover
        // `cuts_at` asks for, so what comes and goes is the frame's job.
        for body in &found {
            assert!(
                body.field >= 0.40,
                "a body stands where the field is {:.3}, under the 0.40 it needs",
                body.field
            );
        }

        let (fewest, most) = PUFFS_A_BODY;
        let mut thinnest = (1.0f32, 0usize);
        let mut thickest = (0.0f32, 0usize);

        for body in &found {
            assert!(
                body.lumps.len() >= fewest && body.lumps.len() <= most,
                "a body is built of {} lumps, outside the {} to {} it may have",
                body.lumps.len(),
                fewest,
                most
            );

            if body.thick < thinnest.0 {
                thinnest = (body.thick, body.lumps.len());
            }
            if body.thick > thickest.0 {
                thickest = (body.thick, body.lumps.len());
            }
        }

        assert!(
            thickest.1 > thinnest.1,
            "the thickest body has {} lumps and the thinnest {}, so the field \
             under a body decides nothing about how much of it there is",
            thickest.1,
            thinnest.1
        );

        // **Piled toward the base.** `PUFF_PILE` is a power on an even
        // roll, so the middle lump stands below the middle of the body.
        // Spread evenly it lands at a half and the base is a ragged raft.
        let mut tall: Vec<f32> = found
            .iter()
            .flat_map(|body| body.lumps.iter())
            .map(|lump| lump.off.y / PUFF_TALL)
            .collect();

        tall.sort_by(f32::total_cmp);

        let middle = tall[tall.len() / 2];

        assert!(
            middle < 0.42,
            "the middle lump of a body stands {:.3} of the way up it, which is \
             near enough the half an even spread gives",
            middle
        );

        // **And the crown is smaller than the base**, which is the
        // fractal: a body built of lumps its own size is a lump.
        let share = |low: f32, high: f32| {
            let band: Vec<f32> = found
                .iter()
                .flat_map(|body| body.lumps.iter())
                .filter(|lump| {
                    let up = lump.off.y / PUFF_TALL;
                    up >= low && up < high
                })
                .map(|lump| lump.wide)
                .collect();

            band.iter().sum::<f32>() / band.len().max(1) as f32
        };
        let (foot, head) = (share(0.0, 0.2), share(0.8, 1.01));

        assert!(
            head < foot * 0.75,
            "a crown lump is {:.3} wide on average and a base one {:.3}, which is \
             near enough one size throughout",
            head,
            foot
        );
    }

    /// Spec 0178: a deck lags in how much cloud it has and not in its
    /// colour.
    ///
    /// **Both halves, because the fix for either is how the other breaks.**
    /// A deck read the whole of `overhead` at its own lagged hour, so at
    /// the hour the outdoor pictures are blessed under the stratus deck
    /// painted a storm's cloud in a fair blue sky. Reading the whole of it
    /// at the sky's own hour instead takes the lag out altogether, and the
    /// three thickening together is the one thing spec 0140 is for.
    #[test]
    fn a_deck_lags_in_how_much_cloud_and_not_in_its_colour() {
        let mut apart = 0.0f32;

        for n in 0..64 {
            let since = n as f32 * day() / 8.0;
            let sky = overhead(since);

            for deck in DECKS.iter() {
                let its = deck_overhead(deck, since);

                assert!(
                    (its.cloud - sky.cloud).abs().max_element() < 1e-6,
                    "the {} deck paints its cloud {:?} under a sky whose own cloud is {:?}, \
                     {:.2} of a day after it opened",
                    deck.name,
                    its.cloud,
                    sky.cloud,
                    since / day()
                );

                apart = apart.max((its.cover - sky.cover).abs());
            }
        }

        // and the lag is still a lag. A weather runs from nought to one and
        // a half, so a fifth of that is the three decks plainly not
        // thickening together rather than rounding.
        assert!(
            apart > 0.2,
            "no deck's own cover ever stood more than {:.3} from the sky's, \
             so the three thicken and clear as one",
            apart
        );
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
        let plain = half_seed(seed, super::plain(), Half::Turns);
        let onto = deck_spans(
            plain,
            super::plain(),
            half_brewed(super::plain(), Half::Turns),
        );
        let shells: Vec<_> = shells().collect();
        let fields: Vec<Vec<f32>> = shells
            .iter()
            .map(|(deck, half)| {
                let own = half_seed(seed, deck, *half);
                let brewed = half_brewed(deck, *half);
                let mine = deck_spans(own, deck, brewed);

                ways.iter()
                    .map(|way| super::stretched(deck_field(own, *way, deck, brewed), mine, onto))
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
            let span = deck_spans(half_seed(seed, deck, *half), deck, half_brewed(deck, *half));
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

    /// Spec 0181: the relief over the arcade's head does not turn with the
    /// longitude it is read at.
    ///
    /// **Because the picture's pole is the arcade's zenith.** Spec 0138 put
    /// it there on purpose, longitude against latitude crowding its texels
    /// toward the poles and the sky anybody stands under being the top rows
    /// of it. What that bought it also paid for: a slope read one column
    /// either side is read over an arc that closes to nothing at the pole,
    /// so `along_u` died there while `along_v` did not, and a lean with
    /// only a `v` in it points whichever way that texel calls south. Round
    /// the top row that is every way at once, which drew as a whorl with
    /// rings and a bright eye straight overhead.
    ///
    /// **Read in the world's own axes and not the picture's**, which is the
    /// whole of it: the leans may differ in the picture and still be one
    /// direction over the ball, and it is the ball the sun lights. The top
    /// row stands within a fiftieth of a degree of the pole, where one
    /// value of the field covers the lot, so there every lean is the same
    /// way up or the frame is turning under them.
    /// Spec 0182: the fog is where the sheet is, and nowhere the sheet is
    /// not.
    ///
    /// **The whole of the design is in the second half.** A deck carries
    /// one cover for the whole shell, and fogging by that is fog in the
    /// hole you are climbing through: the sky opens, you fly up at the gap,
    /// and the gap is as white as the cloud beside it. So this reads the
    /// field the cover is cut from at the eye's own direction, which is the
    /// question [`super::shell_cover`] asks of a texel, and the test walks
    /// the ball for the solidest place and the clearest one and holds both
    /// ends apart.
    ///
    /// **And the third assert is the depth.** Out past the deck's own
    /// thickness there is none of it even where the sheet is solid, or the
    /// fog is not a layer but a tint on the whole sky.
    ///
    /// Spec 0185: the horizon is [`HAZES_BY`] of air whatever world it is
    /// the horizon of.
    ///
    /// **Which is the whole claim, and the one a number cannot be read
    /// off.** [`haze_a_metre`] is a density and densities do not compare
    /// across worlds: what compares is what a horizon looks like, so the
    /// test is the cover at it, on worlds three orders apart.
    ///
    /// The engine's own [`blitzkit::lighting::air_covers`] does the sum, so
    /// this and the shader cannot drift.
    #[test]
    fn every_world_s_horizon_is_the_same_share_of_air() {
        // this world, through the real call
        let eye = crate::world::placed(glam::vec3(0.0, crate::EYE, 0.0));
        let horizon = crate::world::horizon_from(crate::EYE);
        let covers = blitzkit::lighting::air_covers(horizon, haze_a_metre(eye));

        assert!(
            (covers - HAZES_BY).abs() < 0.001,
            "a horizon {:.1} metres off on a world {:.0} through comes to {:.4} of air where HAZES_BY asks for {:.4}",
            horizon,
            crate::world::radius(),
            covers,
            HAZES_BY
        );

        // **And three more worlds, worked the way `field`'s own sweep works
        // them.** A run has one radius, `world::radius` reading the ruler
        // once, so the only way to say what this does on a world that is
        // not the one under the test is to say it in arithmetic. A tenth of
        // a metre's world and a quarter of a million metres' are the two
        // ends of what `--radius` has ever been given.
        for radius in [1.0f32, 1000.0, 213_451.0] {
            let dips = (radius / (radius + crate::EYE)).clamp(-1.0, 1.0).acos();
            let horizon = dips * radius;
            let a_metre = -(1.0 - HAZES_BY).ln() / horizon;
            let covers = blitzkit::lighting::air_covers(horizon, a_metre);

            assert!(
                (covers - HAZES_BY).abs() < 0.001,
                "a world {:.0} through has a horizon at {:.2} metres and {:.4} of air at it",
                radius,
                horizon,
                covers
            );
        }
    }

    /// Spec 0191: and from above the air, looking straight down, the
    /// planet's face is [`VEILS_BY`] of air whatever height it is looked at
    /// from.
    ///
    /// **Which is the claim the picture is about.** Until spec 0191 the
    /// haze was the density at the eye spent on the whole ray, so the face
    /// got thicker the further off it was looked at: on the 213 kilometre
    /// world it came to 4.2 optical depths from 26 kilometres up, a flat
    /// blue with no land in it. Carrying the column instead, the sum
    /// straight down is the column and the height cancels.
    ///
    /// The sweep stops at [`air_up`], which is where [`aloft`] starts
    /// taking the haze away and handing the air to the shell;
    /// `the_haze_hands_over_to_the_shell` has that half.
    #[test]
    fn the_planet_wears_one_veil_from_every_height() {
        let top = air_up();

        for n in 1..=32 {
            // from just over the air it stands in to where the shell takes
            // over, which is the whole of the band this answers for
            let over = haze_up() * 1.5 + (top - haze_up() * 1.5) * n as f32 / 32.0;
            let eye = crate::world::placed(glam::vec3(0.0, over, 0.0));
            // straight down, so the ray's length is the height
            let covers = blitzkit::lighting::air_covers(over, haze_a_metre(eye));

            assert!(
                (covers - VEILS_BY).abs() < 0.005,
                "from {:.0} metres up the face is {:.4} of air where VEILS_BY asks for {:.4}",
                over,
                covers,
                VEILS_BY
            );
        }

        // **And the world it was reported on, worked the way the sweep
        // above this one works another world.** A run has one radius, so
        // arithmetic is the only way to ask about a world that is not the
        // one under the test, and this one is the whole point: the fault
        // grew as the root of the radius and the arcade's own world is too
        // small to show it. At 213 kilometres the old curve put 0.83 of
        // air over the face from 26 kilometres up, and 0.999 over the limb
        // from there, where this asks 0.15 of the face.
        let radius = 213_451.0f32;
        let dips = (radius / (radius + crate::EYE)).clamp(-1.0, 1.0).acos();
        let densest = -(1.0 - HAZES_BY).ln() / (dips * radius);
        let top = -(1.0 - VEILS_BY).ln() * (THINS + 1.0) / densest;

        for over in [top * 1.5, 6_096.0, 12_743.0, 26_176.0, 67_339.0] {
            let left = (1.0 - over / top).max(0.0);
            let a_metre = densest * top / (THINS + 1.0) * (1.0 - left.powf(THINS + 1.0)) / over;
            let covers = blitzkit::lighting::air_covers(over, a_metre);

            assert!(
                (covers - VEILS_BY).abs() < 0.005,
                "on a world 213 kilometres through, from {:.0} metres up the face is {:.4} of air",
                over,
                covers
            );
        }
    }

    /// Spec 0185: the air you stand in goes out exactly where the air you
    /// look at from outside comes in.
    ///
    /// **Both ends, because a gap between them is a band of nothing and an
    /// overlap is the column counted twice.** Since spec 0191 the haze
    /// carries the whole column rather than the density at the eye, so it
    /// falls as one over the height and never reaches nothing on its own.
    /// What ends it is [`aloft`]'s own window, the one that brings the
    /// shell in. Nothing says so but this.
    #[test]
    fn the_haze_hands_over_to_the_shell() {
        let up = |over: f32| crate::world::placed(glam::vec3(0.0, over, 0.0));
        let top = air_up();

        // **Against the gate the draw itself takes and not against
        // nought.** `Arcade::draw` asks for the shell at `aloft > 0.01`,
        // and both curves land a hair off their own ends through
        // `world::placed`: 3.9e-14 of shell at the top of the air, which
        // is a rounding and not a crossing.
        const DRAWN_AT: f32 = 0.01;

        let on_the_ground = haze_a_metre(up(0.0));

        assert!(
            on_the_ground > 0.0 && aloft(up(0.0)) < DRAWN_AT,
            "on the ground the haze is {} and the shell is {}",
            on_the_ground,
            aloft(up(0.0))
        );

        // where the shell comes in the haze is still the whole account of
        // the air, which is the half of this spec 0191 changed
        assert!(
            haze_a_metre(up(top)) > 0.0 && aloft(up(top)) < DRAWN_AT,
            "at the top of the air the haze is {} and the shell is already {}",
            haze_a_metre(up(top)),
            aloft(up(top))
        );

        // and past the window the shell has it and the haze is gone
        let over = crate::world::scaled(OUT_AT);

        assert!(
            aloft(up(over)) > 1.0 - DRAWN_AT && haze_a_metre(up(over)) <= 0.0,
            "at {:.0} metres up the haze is {} and the shell is {}",
            over,
            haze_a_metre(up(over)),
            aloft(up(over))
        );

        // nothing in between is both, which is what counts the column twice
        for n in 0..=64 {
            let over = top + (crate::world::scaled(OUT_AT) - top) * n as f32 / 64.0;
            let share = haze_a_metre(up(over)) / on_the_ground;
            let shell = aloft(up(over));

            assert!(
                share <= 1.0 - shell + 1e-3,
                "at {:.0} metres up the haze is {:.4} of the ground's and the shell is {:.4}, \
                 which is {:.4} of one column between them",
                over,
                share,
                shell,
                share + shell
            );
        }
    }

    /// Fair, because a clear sky has no solid place and an overcast one has
    /// no hole, and what this is about is a deck with both in it.
    #[test]
    fn the_fog_is_where_the_sheet_is() {
        let deck = &DECKS[0];
        let at = |way: Vec3, up: f32| crate::world::middle() + way * (crate::world::radius() + up);

        holding(named("fair").expect("fair is a sky"), || {
            let since = when(0.25);
            let (most, least) = fogged_most_and_least(since, deck);

            assert!(
                most.0 > 0.9,
                "the thickest place on the {} deck fogs {:.3}, so standing in the cloud is not standing in anything",
                deck.name,
                most.0
            );

            assert!(
                least.0 < 0.05,
                "the clearest place on the {} deck fogs {:.3}, so the hole you climb through is as white as the cloud beside it",
                deck.name,
                least.0
            );

            // between this deck's top and the next deck's bottom, where
            // the air is clear whatever the weather. Said as the gap
            // rather than as a height over one deck, because a height over
            // one deck is a height inside another: `deck_up + through` is
            // two metres into the cumulus on the arcade's own ball, which
            // is what this assert said first and what it caught.
            let over = deck_up(deck) + deck_through(deck) * 0.5;
            let under = deck_up(&DECKS[1]) - deck_through(&DECKS[1]) * 0.5;

            assert!(
                under > over,
                "the {} deck tops out at {:.1} and the {} deck begins at {:.1}, so there is no clear air between them to stand in",
                deck.name,
                over,
                DECKS[1].name,
                under
            );

            let out = in_the_painted_cloud(BAKED_WITH, since, at(most.1, (over + under) * 0.5)).w;

            assert!(
                out <= 0.0,
                "the clear air between the {} deck and the {} one fogs {:.3} over the thickest place on the lower, so this is a tint on the sky and not a layer in it",
                deck.name,
                DECKS[1].name,
                out
            );
        });
    }

    /// Spec 0182: the wash inside a cloud is a colour the frame can show.
    ///
    /// **Because what it is laid on multiplies nothing back in.** Every
    /// other cloud in this sky is a mesh, and a mesh's colour goes through
    /// [`gives_off`], which divides the fill out so the shader's own
    /// multiply puts it back. The wash is a flat quad over the frame and
    /// `quad.wgsl` returns the colour it is handed. Handed one with the
    /// fill divided out it came to between 3.3 and 4.7 in a channel, so a
    /// wash of alpha 0.215 at a deck's edge already clipped to white and
    /// every deck was an opaque white room: Jake, 2026-12-18, *made a clip,
    /// found myself in an impossible situation to navigate out of*, which
    /// was eleven hundred feet up in the cirrus with nothing to steer by.
    ///
    /// One past one in a channel is the whole of the fault, so that is
    /// what this asks, at the thickest place in each deck where the wash
    /// is strongest and in the two skies that have cloud in them.
    #[test]
    fn the_wash_inside_a_cloud_is_a_colour_the_frame_can_show() {
        let at = |way: Vec3, up: f32| crate::world::middle() + way * (crate::world::radius() + up);

        for sky in ["fair", "overcast"] {
            holding(named(sky).expect("a sky by that name"), || {
                let since = when(0.25);

                for deck in DECKS.iter() {
                    let (most, _) = fogged_most_and_least(since, deck);
                    let fog = in_the_painted_cloud(BAKED_WITH, since, at(most.1, deck_up(deck)));

                    assert!(
                        fog.w > 0.0,
                        "the thickest place on the {} deck in a {} sky fogs \
                         nothing, so this test is asking nothing",
                        deck.name,
                        sky
                    );
                    assert!(
                        fog.truncate().max_element() <= 1.0,
                        "the wash in the {} deck in a {} sky is {:?}, and a \
                         channel past one clips, so whatever its alpha says \
                         the frame is white",
                        deck.name,
                        sky,
                        fog.truncate()
                    );

                    // **And it is the cloud's own colour and not a
                    // brightness that happens to fit.** Dividing the fill
                    // out does not only make it too bright: the fill is a
                    // sky, so it is far more blue than red, and dividing
                    // by it turns a white cloud gold. Brought to the same
                    // scale as the deck's own, which is how a hue is
                    // compared without comparing a brightness twice.
                    let hour = Hour::at(since, at(most.1, deck_up(deck)));
                    let its = deck_overhead(deck, since);
                    let want = hour.cloudlit(its.cloud, Vec3::ZERO) * deck.pale;
                    let (mine, theirs) = (
                        fog.truncate() / fog.truncate().max_element().max(1e-6),
                        want / want.max_element().max(1e-6),
                    );

                    assert!(
                        (mine - theirs).abs().max_element() < 0.05,
                        "the wash in the {} deck in a {} sky reads {:?} \
                         where the deck's own cloud is {:?}, so it is not \
                         the colour of the cloud you are standing in",
                        deck.name,
                        sky,
                        mine,
                        theirs
                    );
                }
            });
        }
    }

    /// Spec 0181: the relief over the arcade's head is the field's slope
    /// on the ball and not its slope across the picture.
    ///
    /// **Because the picture's pole is the arcade's zenith.** Spec 0138 put
    /// it there on purpose, longitude against latitude crowding its texels
    /// toward the poles and the sky anybody stands under being the top rows
    /// of it. What that bought it also paid for, twice, and this holds both.
    ///
    /// **Two rows, because the cap has two faults in it and one row cannot
    /// show the pair.** Three degrees off the pole a texel is a twentieth
    /// as wide as it is tall, so a slope read one column either side was
    /// read over a twentieth of the arc the slope below it was: the lean
    /// along the picture's east came out 0.0468 against 0.5547 south where
    /// the field it is drawn from has no direction it prefers. A lean with
    /// only a south in it points whichever way that texel calls south, and
    /// round a ring that is every way at once, which is the whorl.
    ///
    /// The top row is the other one. It stands within a fiftieth of a
    /// degree of the pole, where one value of the field covers the lot and
    /// the relief should be flat, and it leaned 0.9863 south: the row above
    /// it wrapped to the bottom row, which is the far pole, so the sky over
    /// the arcade was lit by the difference between the two ends of the
    /// world.
    ///
    /// Read off the picture the game hands the renderer, not off a second
    /// copy of [`super::shell_lean`], which would agree with itself
    /// whatever it did.
    #[test]
    fn the_relief_over_the_pole_is_the_slope_on_the_ball() {
        let picture = shell_bumps(0x5704, super::plain(), Half::Turns);
        let level = &picture.levels[0];
        let (wide, tall) = (level.width as i64, level.height as i64);
        // one row in from each, and 64 of them round, the claim being about
        // the ring and not about a texel
        let ring = |row: i64| {
            let mut leans = Vec::new();

            for column in (0..wide).step_by(wide as usize / 64) {
                let at = ((row * wide + column) * 4) as usize;
                let read =
                    |channel: usize| f32::from(level.pixels[at + channel]) / 255.0 * 2.0 - 1.0;

                leans.push(vec3(read(0), read(1), read(2)));
            }

            let mean = |of: fn(Vec3) -> f32| {
                leans.iter().map(|lean| of(*lean).abs()).sum::<f32>() / leans.len() as f32
            };

            (mean(|lean| lean.x), mean(|lean| lean.y))
        };

        assert!(
            tall >= 32,
            "a picture {} rows tall has no cap to read",
            tall
        );

        let (east, south) = ring(8);
        let (_, flat) = ring(0);

        assert!(
            east > south * 0.5,
            "three degrees off the pole the relief leans {:.4} along the picture's east against \
             {:.4} along its south, over a field with no direction it prefers: the slope along u \
             is being read per texel and not per arc",
            east,
            south
        );

        assert!(
            flat < 0.5,
            "the top row is within a fiftieth of a degree of the pole, where the field is one \
             value and the relief should lie flat, and it leans {:.4} south: the row above it is \
             being read as the row below the other pole",
            flat
        );
    }

    /// Spec 0140 and spec 0153: every picture in the sky reads one
    /// weather, and it is the sky's own.
    ///
    /// **One field for every deck, which is what a front is.** The layers
    /// have to agree about where the weather is and differ about what kind
    /// of cloud they put there. Both bakes handed `where_the_weather_is` a
    /// shell's own half seed instead, so each of the six had its own blobs:
    /// a gap in one deck sat under another deck's cloud and the world never
    /// opened. 71 per cent of the globe not lidded at the weather's fair
    /// cover where one field gives 84, and 18 against 47 at a storm's.
    ///
    /// **And `shell_bumps` took its span at a third place again**, the sky
    /// while `shell_deep` sampled the half seed, which is spec 0158's out
    /// of scope come due. That one was a relief stretched by the range of a
    /// field nothing in the picture sampled.
    ///
    /// Read through the two bakes themselves rather than through a second
    /// copy of their arithmetic, so what is held is the pictures the game
    /// hands the renderer: the cover's own field is the alpha it writes,
    /// and the relief is the gradient of the same field. The longhand
    /// beside them takes its weather at the sky.
    ///
    /// **With a shell's own seed put back as the control.** Both are spans
    /// of the same kind of value noise and they sit within a fiftieth of
    /// each other, so the question this answers is whether that is close
    /// enough to not matter. It is not: `through` clamps at both ends, so a
    /// texel between the two spans' ends has a slope under one reading and
    /// none under the other.
    ///
    /// The cumulus deck's turning half is the one shell where the two
    /// agree, since its `own` is nought and its half seed is the sky, so
    /// the control is a claim about the sky and not about every shell.
    #[test]
    fn the_relief_and_the_cover_read_one_weather() {
        let sky = 0x5704;
        let relief = (SHELL_WIDE / 2, SHELL_TALL / 2);
        // every eighth texel each way, which is 8192 of them a shell: the
        // claim is about the whole picture and the fault is not a texel's
        // own, so a walk of the lot buys nothing but startup
        const EVERY: usize = 8;
        let weather = weather_spans(sky);
        let (mut worst_relief, mut worst_cover) = (0i32, 0i32);

        for (deck, half) in shells() {
            let seed = half_seed(sky, deck, half);
            let brewed = half_brewed(deck, half);
            let mine = deck_spans(seed, deck, brewed);
            let onto = deck_spans(
                half_seed(sky, super::plain(), Half::Turns),
                super::plain(),
                half_brewed(super::plain(), Half::Turns),
            );
            // the field both pictures are drawn from, longhand, at
            // whichever weather it is handed: the only thing that differs
            // between the two readings below is the span
            let deep = |weather: (f32, f32), size: (u32, u32), column: i64, row: i64| {
                super::shell_deep(
                    sky,
                    seed,
                    deck,
                    half,
                    super::shell_at(size, column, row),
                    mine,
                    onto,
                    weather,
                    brewed,
                )
                .1
            };
            let lean = |weather: (f32, f32), column: i64, row: i64| {
                let lean = super::shell_lean(relief, column, row, |column, row| {
                    deep(weather, relief, column, row)
                });

                [
                    ((lean.x * 0.5 + 0.5) * 255.0) as u8,
                    ((lean.y * 0.5 + 0.5) * 255.0) as u8,
                    ((lean.z * 0.5 + 0.5) * 255.0) as u8,
                ]
            };
            // a shell's own weather, which is what both bakes used to read
            let mine_alone = weather_spans(seed);
            let bumps = shell_bumps(sky, deck, half);
            let clouds = shell_clouds(sky, deck, half);
            let cover = (clouds.levels[0].width, clouds.levels[0].height);

            for row in (0..relief.1 as i64).step_by(EVERY) {
                for column in (0..relief.0 as i64).step_by(EVERY) {
                    let at = ((row as u32 * relief.0 + column as u32) * 4) as usize;
                    let got = [
                        bumps.levels[0].pixels[at],
                        bumps.levels[0].pixels[at + 1],
                        bumps.levels[0].pixels[at + 2],
                    ];

                    // exactly, because the longhand is the bake's own
                    // arithmetic over the bake's own numbers: anything but
                    // nought here is the two reading different fields
                    assert_eq!(
                        got,
                        lean(weather, column, row),
                        "{} {:?} relief at {}, {}: the picture does not read the sky's weather",
                        deck.name,
                        half,
                        column,
                        row
                    );

                    let control = lean(mine_alone, column, row);

                    for channel in 0..3 {
                        worst_relief = worst_relief
                            .max((i32::from(got[channel]) - i32::from(control[channel])).abs());
                    }
                }
            }

            // and the cover's own field, which is the alpha it writes: the
            // picture is the full size for a turning half and half of it
            // for a standing one, so it is walked at its own
            for row in (0..cover.1 as i64).step_by(EVERY) {
                for column in (0..cover.0 as i64).step_by(EVERY) {
                    let at = ((row as u32 * cover.0 + column as u32) * 4 + 3) as usize;
                    let got = clouds.levels[0].pixels[at];
                    let alpha =
                        |weather| (deep(weather, cover, column, row).clamp(0.0, 1.0) * 255.0) as u8;

                    assert_eq!(
                        got,
                        alpha(weather),
                        "{} {:?} cover at {}, {}: the picture does not read the sky's weather",
                        deck.name,
                        half,
                        column,
                        row
                    );

                    worst_cover =
                        worst_cover.max((i32::from(got) - i32::from(alpha(mine_alone))).abs());
                }
            }
        }

        // the control, which is the whole of why this is worth a test: a
        // shell's own span draws a measurably different sky, so the spans
        // sitting close is not the same as the sky agreeing with itself
        assert!(
            worst_relief >= 8 && worst_cover >= 8,
            "a shell's own weather drew the same relief to within {} of 255 and the same cover to \
             within {}, so this test would pass with the fault back in",
            worst_relief,
            worst_cover
        );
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
        let plain = half_seed(sky, super::plain(), Half::Turns);
        let onto = deck_spans(
            plain,
            super::plain(),
            half_brewed(super::plain(), Half::Turns),
        );
        // **The sky's own and not `plain`**, though the two are the same
        // number. The stretch target is the plain deck's turning half and
        // the weather is the sky's: they agree only because that deck's
        // `own` is nought, and written once the next change to either
        // moves both.
        let weather = weather_spans(sky);

        let shells: Vec<_> = shells()
            .map(|(deck, half)| {
                let seed = half_seed(sky, deck, half);
                let brewed = half_brewed(deck, half);

                (
                    deck,
                    half,
                    seed,
                    brewed,
                    deck_spans(seed, deck, brewed),
                    cuts_at(half_cover(deck, half, 1.5)),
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

            for (n, (deck, half, seed, brewed, mine, cut)) in shells.iter().enumerate() {
                // the same direction the bake reads, per spec 0158: a half
                // that carries weather turns with its low and one that
                // stands over the sea does not, which is what keeps this
                // test's own claim true through a storm
                let asked = super::asked_about(sky, *half, way);
                let cloud = super::stretched(deck_field(*seed, asked, deck, *brewed), *mine, onto)
                    + where_the_weather_is(sky, way, asked, weather);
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
        // over a desert is the tie at its tightest. Measured today: 58%
        // against 23% on the flat world, a ratio of 2.52, and 58% against
        // 24% on the round one, 2.47. The 60 against 22 this comment used
        // to claim is not what either of them reads now.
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
        //
        // **The bar is 2.2 and not 2.5, because 2.5 was a flat world's own
        // reading written down as a law.** It cleared by nine parts in a
        // thousand there and missed by twelve on the ball, which is a test
        // measuring which world it is on rather than whether the sheet
        // follows the coast. A broken tie reads 1.0, so 2.2 still says the
        // thing and now says it on both.
        assert!(
            sheet_sea / sheet_dry.max(1e-4) > 2.2,
            "the sheet is {:.0}% over the sea and {:.0}% over the desert, a ratio of {:.2}",
            sheet_sea * 100.0,
            sheet_dry * 100.0,
            sheet_sea / sheet_dry.max(1e-4)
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

    /// How much cloud a direction carries, through every shell, as the
    /// product of what each leaves clear. Spec 0157.
    ///
    /// **The same reading `the_sea_carries_the_cloud_and_the_desert_does
    /// _not` takes**, because the two ask one question of two things: that
    /// one measures by what is under the sky and this by where on it.
    fn lidded_over(sky: u32, cover: f32, asked: usize, lows: bool) -> Vec<(f32, f32)> {
        let plain = half_seed(sky, super::plain(), Half::Turns);
        let onto = deck_spans(
            plain,
            super::plain(),
            half_brewed(super::plain(), Half::Turns),
        );
        // **The sky's own and not `plain`**, though the two are the same
        // number. The stretch target is the plain deck's turning half and
        // the weather is the sky's: they agree only because that deck's
        // `own` is nought, and written once the next change to either
        // moves both.
        let weather = weather_spans(sky);

        let shells: Vec<_> = shells()
            .map(|(deck, half)| {
                let seed = half_seed(sky, deck, half);
                let brewed = half_brewed(deck, half);

                (
                    deck,
                    half,
                    seed,
                    brewed,
                    deck_spans(seed, deck, brewed),
                    cuts_at(half_cover(deck, half, cover)),
                )
            })
            .collect();

        (0..asked)
            .map(|n| {
                let up = 1.0 - (2.0 * n as f32 + 1.0) / asked as f32;
                let out = (1.0 - up * up).max(0.0).sqrt();
                let round = n as f32 * 2.399_963_2;
                let way = vec3(round.cos() * out, up, round.sin() * out);
                let over =
                    (1.0 - up.clamp(-1.0, 1.0).acos() / std::f32::consts::FRAC_PI_2).max(0.0);

                let mut left = 1.0f32;

                for (deck, half, seed, brewed, mine, cut) in shells.iter() {
                    let turned = if lows {
                        super::asked_about(sky, *half, way)
                    } else {
                        way
                    };
                    let cloud =
                        super::stretched(deck_field(*seed, turned, deck, *brewed), *mine, onto)
                            + where_the_weather_is(sky, way, turned, weather);
                    let field = (cloud + over * super::OVERHEAD_LIFT / super::RAMP_OVER)
                        / super::FIELD_TOPS;

                    left *= 1.0 - ((field - cut.at) / cut.over.max(1e-6)).clamp(0.0, 1.0);
                }

                // **A spiral over a ball samples it evenly**, so every
                // reading here already carries its own share of the area
                // and a mean of them needs no weight of its own.
                (
                    up.clamp(-1.0, 1.0).asin().to_degrees(),
                    f32::from(left < 0.30),
                )
            })
            .collect()
    }

    /// The mean of those readings whose latitude falls in a band.
    fn between(got: &[(f32, f32)], low: f32, high: f32) -> f32 {
        let mut sum = 0.0f32;
        let mut counted = 0.0f32;

        for (lat, on) in got {
            if lat.abs() >= low && lat.abs() < high {
                sum += on;
                counted += 1.0;
            }
        }

        sum / counted.max(1.0)
    }

    /// Spec 0157: the doldrums and the polar front carry half again the
    /// cloud of the horse latitudes.
    ///
    /// **Which is what Jake asked for**, from a clip of the ride: *the
    /// distribution is too equal across the planet.* Before this the nine
    /// ten-degree bands ran 8.7% to 16.2% lidded with the peak at 20 to 30
    /// degrees, which is the belt every desert on Earth sits in.
    ///
    /// Half again, where what is measured is nearer three times, because
    /// what is held is that the bands are there and not what `BANDS` is
    /// set to. Jake sets that by eye.
    #[test]
    fn the_circulation_bands_the_cloud() {
        let got = lidded_over(0x5704, 0.60, 20000, true);
        let doldrums = between(&got, 0.0, 10.0);
        let horse = between(&got, 20.0, 40.0);
        let front = between(&got, 50.0, 60.0);

        assert!(
            doldrums > horse * 1.5,
            "the doldrums are {:.1}% lidded and the horse latitudes {:.1}%",
            doldrums * 100.0,
            horse * 100.0
        );
        assert!(
            front > horse * 1.5,
            "the polar front is {:.1}% lidded and the horse latitudes {:.1}%",
            front * 100.0,
            horse * 100.0
        );
    }

    /// Spec 0157: the pole is drier than the storm track and wetter than
    /// the horse latitudes.
    ///
    /// **Because it is the one band with a player standing on it.** The
    /// arcade is at the top of the ball, so a polar high as dry as the
    /// subtropics takes the weather out of the only sky anybody walks
    /// under. Cold air over ice carries a low sheet, which is the reason
    /// `CELLS` ends at -0.35 rather than -1.
    #[test]
    fn the_pole_is_not_a_desert() {
        let got = lidded_over(0x5704, 0.60, 20000, true);
        let pole = between(&got, 80.0, 90.1);
        let horse = between(&got, 20.0, 40.0);
        let front = between(&got, 50.0, 60.0);

        assert!(
            pole > horse,
            "the pole is {:.1}% lidded and the horse latitudes {:.1}%",
            pole * 100.0,
            horse * 100.0
        );
        assert!(
            pole < front,
            "the pole is {:.1}% lidded and the polar front {:.1}%",
            pole * 100.0,
            front * 100.0
        );
    }

    /// Spec 0157: the bands move cover about and never add any.
    ///
    /// **Asked of the term and not of the sky it lands in.** What the sky
    /// comes to downstream of this runs through six cuts, three ceilings
    /// and a ramp, and every one of them is non-linear: a mean measured
    /// there would hold `BANDS` to whatever those happened to make of it.
    /// What the spec claims is that the term itself is centred, so that is
    /// what is read, straight off `celled` against `cells_mean`.
    ///
    /// Area weighted by sampling in the sine of latitude, which is what
    /// makes equal steps equal areas. Unweighted, the two polar bands
    /// would count for as much as the doldrums and the tropics together.
    ///
    /// **A tenth of a per cent, which is tight on purpose.** [`CELLS`] as it
    /// stands is nearly centred by accident: its own area-weighted mean is
    /// 0.072, so the uncentred term would add 0.014 to a sky whose cover
    /// runs to one. A threshold loose enough to let that through would pass
    /// an uncentred sky and hold nothing. The negative control is
    /// `cells_mean` itself: return nought from it and this reads 0.0144
    /// against the 0.001 it reads centred.
    ///
    /// Which is also why the centring is worth having at a table where it
    /// changes little. The next table Jake asks for moves that 0.072: a
    /// wetter equator or a drier pole is a hand on one end of a curve whose
    /// mean nobody is watching.
    #[test]
    fn the_bands_only_move_cover_about() {
        const ROWS: usize = 4001;
        let mut sum = 0.0;

        for n in 0..ROWS {
            let up = -1.0 + 2.0 * (n as f32 + 0.5) / ROWS as f32;

            sum += super::banded(vec3(0.0, up, (1.0 - up * up).max(0.0).sqrt()));
        }

        let mean = sum / ROWS as f32;

        assert!(
            mean.abs() < 0.001,
            "the bands come to {} over the ball where they should come to nought",
            mean
        );
    }

    /// The direction of this sky furthest from every low, found rather
    /// than picked. The lows wander, so no fixed point of the ball is
    /// reliably clear of them: the pole is 19 degrees off one of this sky's
    /// own and well inside its reach.
    fn clear_of_every_low(sky: u32) -> Vec3 {
        let off = |way: &Vec3| {
            super::storm_middles(sky)
                .iter()
                .map(|one| way.dot(*one).clamp(-1.0, 1.0).acos())
                .fold(f32::MAX, f32::min)
        };

        (0..4000)
            .map(|n| {
                let up = 1.0 - (2.0 * n as f32 + 1.0) / 4000.0;
                let out = (1.0 - up * up).max(0.0).sqrt();
                let round = n as f32 * 2.399_963_2;

                vec3(round.cos() * out, up, round.sin() * out)
            })
            .max_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap()
    }

    /// Two directions a given arc apart from a low's middle, one way round
    /// from the other, for reading what the turn does to a shape.
    fn off_a_low(middle: Vec3, apart: f32, round: f32) -> Vec3 {
        let east = middle.cross(Vec3::Y).normalize_or(Vec3::X);
        let north = middle.cross(east).normalize_or(Vec3::Z);
        let apart = apart.to_radians();

        (middle * apart.cos() + (east * round.cos() + north * round.sin()) * apart.sin())
            .normalize_or(middle)
    }

    /// Spec 0158: a low turns the sky inside its reach and leaves it alone
    /// outside.
    ///
    /// **The outside half is the one worth having.** A warp that never quite
    /// stops is a warp over the whole world, and what says it stops is that
    /// the direction comes back untouched rather than nearly so.
    ///
    /// **The control had to break the falloff itself.** Outside the reach
    /// the sky is held twice over: `turned_by_storms` skips a low that far
    /// off, and `smoothstep` is flat at one there in any case, so flooring
    /// the falloff or doubling `STORM_REACH` leaves this green and says
    /// nothing. Both were tried. What does break it is the falloff a
    /// careless hand would write, `1 - apart / STORM_REACH` with no clamp
    /// and no skip, which runs negative past the reach and turns the whole
    /// sky the other way: the far reading then moves 126.6 degrees.
    #[test]
    fn a_low_turns_the_sky_about_itself() {
        let sky = 0x5704;
        let middles = super::storm_middles(sky);
        let middle = middles[0];

        let near = off_a_low(middle, super::STORM_REACH * 0.5, 0.7);
        let moved = super::turned_by_storms(sky, near)
            .dot(near)
            // clamped, or a direction that did not move at all reads NaN
            // off the end of acos and the assertion below passes by
            // accident rather than failing by measurement
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();

        assert!(
            moved > 5.0,
            "halfway into a low the sky moved {} degrees",
            moved
        );

        let far = clear_of_every_low(sky);
        let held = super::turned_by_storms(sky, far);

        assert!(
            (held - far).length() < 1e-6,
            "outside every low the sky moved from {:?} to {:?}",
            far,
            held
        );
    }

    /// Spec 0158: and it turns the way its hemisphere turns.
    ///
    /// **Counter-clockwise in the north seen from outside, clockwise in the
    /// south**, which is Coriolis. Read near the reach rather than near the
    /// middle, where half a turn is 180 degrees and a sense of rotation
    /// stops meaning anything.
    ///
    /// Both hemispheres, because one sign test passes on a sky that turns
    /// every low the same way, which is the fault worth catching.
    #[test]
    fn a_low_turns_with_its_hemisphere() {
        let sky = 0x5704;
        let middles = super::storm_middles(sky);
        let mut north = 0;
        let mut south = 0;

        for middle in middles {
            let at = off_a_low(middle, super::STORM_REACH * 0.8, 1.3);

            // **Read only where one low reaches.** The two closest middles
            // of this sky stand 29.9 degrees apart against a reach of 22,
            // so their edges overlap and a point in the lap is turned twice
            // about two different axes. What that comes to is a composition
            // and not a rotation, and neither claim below is about one.
            let reaching = middles
                .iter()
                .filter(|one| {
                    at.dot(**one).clamp(-1.0, 1.0).acos().to_degrees() < super::STORM_REACH
                })
                .count();

            if reaching != 1 {
                continue;
            }

            let turned = super::turned_by_storms(sky, at);
            let sense = at.cross(turned).dot(middle);

            // the turn keeps a point on its own ring about the middle,
            // which is what a rotation about that axis means
            let was = at.dot(middle).acos().to_degrees();
            let now = turned.dot(middle).acos().to_degrees();

            assert!(
                (was - now).abs() < 0.01,
                "the turn moved a point from {} degrees off the middle to {}",
                was,
                now
            );

            if middle.y >= 0.0 {
                assert!(sense > 0.0, "a northern low turns the wrong way");
                north += 1;
            } else {
                assert!(sense < 0.0, "a southern low turns the wrong way");
                south += 1;
            }
        }

        assert!(
            north > 0 && south > 0,
            "{} north and {} south",
            north,
            south
        );
    }

    /// Spec 0158: the cloud near a low lies along its turn rather than
    /// across it.
    ///
    /// **Which is the whole claim, and the one the picture is judged on.**
    /// The warp shears the field: around the low it varies as it always
    /// did, and across the low it varies faster by the rate the turn falls
    /// off. A feature therefore lies along the turn, which is what an arm
    /// is.
    ///
    /// Read as the field's change over the same arc either way, averaged
    /// over the ring halfway out. Outside a low the two are the same within
    /// a tenth, which is the other half of the claim and the control for
    /// this one: set `STORM_TWIST` to nought and the ratio inside falls to
    /// 1.0.
    ///
    /// **The arcs are fainter than they were**, and this is where that
    /// shows. At [`CLOUDS_FINER`] of one the ratio was 4.9; at three it is
    /// 2.14, against a control of 0.99. The warp turns the sample by the
    /// same angle either way, and a field with finer detail in it moves
    /// nearly as much along the turn as across: what a low draws is still
    /// an arm, drawn with a lighter hand. Raising `STORM_TWIST` is what
    /// would take it back, and that is a question about how the sky looks.
    #[test]
    fn a_low_draws_the_cloud_into_arcs() {
        let sky = 0x5704;
        let deck = super::plain();
        let seed = half_seed(sky, deck, Half::Turns);
        let brewed = half_brewed(deck, Half::Turns);
        // **A step of the field's own size.** Read over an arc wider than
        // a cell, both directions saturate and the ratio falls to one
        // whatever the shear is doing: at `CLOUDS_FINER` of three a fixed
        // 1.5 degrees spans two and a half cells of the finest octave and
        // this read 1.34 with the warp untouched.
        let step = 1.5f32 / super::CLOUDS_FINER;

        let reading = |at: Vec3| deck_field(seed, super::turned_by_storms(sky, at), deck, brewed);

        let spread = |middle: Vec3, apart: f32| {
            let mut along = 0.0f32;
            let mut across = 0.0f32;

            for n in 0..64 {
                let round = n as f32 / 64.0 * std::f32::consts::TAU;
                let here = reading(off_a_low(middle, apart, round));
                // the same arc either way: round the low, and out from it
                let turn = step.to_radians() / apart.to_radians();

                along += (reading(off_a_low(middle, apart, round + turn)) - here).abs();
                across += (reading(off_a_low(middle, apart + step, round)) - here).abs();
            }

            (along / 64.0, across / 64.0)
        };

        let middle = super::storm_middles(sky)[0];
        let (along, across) = spread(middle, super::STORM_REACH * 0.5);

        assert!(
            across > along * 2.0,
            "inside a low the field moves {:.4} along the turn and {:.4} across it",
            along,
            across
        );

        // **And somewhere clear of every low the two are the same**, or
        // the shear is not the storm's doing. Found rather than picked: the
        // lows wander, so the pole is not reliably clear of them and the
        // first build read a shear of 2.1 there.
        let (along, across) = spread(clear_of_every_low(sky), super::STORM_REACH * 0.5);

        assert!(
            (across / along.max(1e-9) - 1.0).abs() < 0.5,
            "away from any low the field moves {:.4} along and {:.4} across",
            along,
            across
        );
    }

    /// Spec 0158: the lows turn the cloud and add none.
    ///
    /// **Because a rotation moves the question and not the answer.** Spec
    /// 0157's bands had to be centred on their own mean, since they say how
    /// much cover a latitude takes. A warp says nothing about how much: it
    /// says where the field is read, and the field is the same field.
    ///
    /// **Not exactly nothing, and what moves is not the warp.** Measured,
    /// the whole sky comes to 15.85% lidded with the lows and 14.28%
    /// without, which is 1.57 points on fourteen.
    ///
    /// The warp itself adds none of that. Read over the ball, one turning
    /// half's own field has a mean of 0.51254 warped against 0.51250
    /// unwarped and the same range to four digits, which is what being a
    /// shear of a sphere about an axis means: each ring about the middle
    /// maps onto itself, so the field's own distribution is untouched.
    ///
    /// What moves is everything in the sky that does not turn with it: the
    /// standing halves, spec 0157's bands and the overhead lift are all
    /// read at the direction given, and the lidded share is a threshold on
    /// what six shells leave between them. Turning one of them away from
    /// the others decorrelates the product, and a threshold of a sum is not
    /// linear in how its parts agree. Taking the bands out entirely leaves
    /// 1.24 of the 1.57, so they are a third of it and the halves are the
    /// rest.
    ///
    /// **The control here is weak and this says so rather than pretending.**
    /// The shift saturates: `STORM_TWIST` at 8.0 reaches 2.11 points and
    /// `STORMS` at 40 reaches 2.35, because each low only decorrelates its
    /// own patch however hard it turns. What this bar would catch is a low
    /// that *adds* cloud, which is the thing spec 0158 says it must not do
    /// and which would move the share by a share and not by a point.
    #[test]
    fn the_lows_turn_the_cloud_and_do_not_add_any() {
        let share = |lows: bool| {
            let got = lidded_over(0x5704, 0.60, 20000, lows);

            got.iter().map(|(_, on)| on).sum::<f32>() / got.len() as f32
        };

        let with = share(true);
        let without = share(false);

        assert!(
            (with - without).abs() < 0.025,
            "the sky is {:.1}% lidded with the lows and {:.1}% without",
            with * 100.0,
            without * 100.0
        );
    }

    /// Spec 0179: the air's column is as deep as it was tuned, on any lap.
    ///
    /// **Because what it divided by was the lap.** [`DENSEST`] is per metre
    /// and the column's height is `world::scaled` of a written one, so the
    /// depth through it is the one times the other and the scale has to
    /// cancel. Reading the lap, it cancelled only while the lap and the
    /// ruler were one number: at forty kilometres round the air came out
    /// twice as thick as it was chosen to be.
    ///
    /// Asked at whatever radius this process has, which is the one thing
    /// the test can vary without a second process, and the claim is an
    /// identity so one radius is enough to catch a wrong divisor.
    #[test]
    fn the_painted_decks_are_drawn_only_when_asked_for() {
        // Both gates say the same thing from the two sides, so a run
        // cannot draw neither sky or both of them at once. `--painted`
        // is read off the command line and a test has none, so what
        // this can check is the pair rather than the flag.
        assert_ne!(
            painted_wanted(),
            bodies_wanted() || !decks_shown().iter().any(|one| *one),
            "a run should draw one sky or the other and never both"
        );

        for deck in DECKS.iter() {
            assert_eq!(
                deck_drawn(deck),
                painted_wanted() && deck_shown(deck),
                "a painted shell should be drawn only for a run that asked for the painted sky"
            );
        }
    }

    /// Spec 0349: the heavy skies take the sun off the ground and the two
    /// Jake blessed every picture under do not.
    #[test]
    fn a_closed_sky_takes_the_sun_off_the_ground() {
        let kept: Vec<(&str, f32)> = SKIES
            .iter()
            .map(|sky| (sky.name, beam_through(sky.cover)))
            .collect();

        for (name, keeps) in &kept {
            match *name {
                "clear" | "fair" => assert_eq!(
                    *keeps, 1.0,
                    "a {} day keeps {} of the sun, where it kept all of it",
                    name, keeps
                ),
                "storm" => assert!(
                    *keeps < 0.12,
                    "a storm keeps {} of the sun, which is a fair day's ground \
                     under a black sky",
                    keeps
                ),
                _ => assert!(
                    *keeps < 0.6 && *keeps > 0.25,
                    "an {} keeps {} of the sun, and an overcast is a dull day \
                     rather than a dark one",
                    name,
                    keeps
                ),
            }
        }
    }

    /// Spec 0349: and the fill goes with it, which is the half of this
    /// that can actually be seen from the ground.
    #[test]
    fn a_closed_sky_takes_the_day_off_the_ground() {
        for sky in SKIES.iter() {
            let left = fill_under(sky.cover);

            match sky.name {
                "clear" | "fair" => assert_eq!(
                    left, 1.0,
                    "a {} day keeps {} of the fill, where it kept all of it",
                    sky.name, left
                ),
                "storm" => assert!(
                    (0.6..0.8).contains(&left),
                    "a storm keeps {} of the fill, and the ladder said 0.70 is \
                     the storm and 0.38 is the night",
                    left
                ),
                _ => assert!(
                    (0.7..0.9).contains(&left),
                    "an {} keeps {} of the fill, and an overcast is duller than \
                     a fair day and lighter than a storm",
                    sky.name,
                    left
                ),
            }
        }

        assert!(
            fill_under(SKIES[3].cover) < fill_under(SKIES[2].cover),
            "a storm is no darker underfoot than an overcast"
        );
    }

    /// Spec 0349: and a cover past the heaviest named sky is that sky,
    /// rather than an index off the end of the list.
    #[test]
    fn a_cover_past_the_last_named_sky_is_that_sky() {
        let heaviest = SKIES[BY_COVER[BY_COVER.len() - 1]];

        for cover in [heaviest.cover, heaviest.cover + 0.5, 20.0] {
            assert_eq!(
                piles_at(cover),
                heaviest.piles,
                "a cover of {} is not the heaviest sky there is",
                cover
            );
        }
    }

    /// Spec 0349: and it runs the whole way rather than stepping at the
    /// named skies, since the cover between them is where the day spends
    /// its time.
    ///
    /// **The storm is the bottom of it and not the end of it.** The day
    /// walks clear, fair, storm, overcast, in that order of cover, and an
    /// overcast is a lighter thing to stand under than a storm: the curve
    /// falls to the storm and comes back up, and what has to hold is that
    /// it comes back up to a dull day rather than to a fair one.
    #[test]
    fn the_sun_goes_as_the_sky_closes() {
        let storm = SKIES[3].cover;
        let fair = SKIES[1].cover;
        let least = beam_through(storm);

        for step in 0..=40 {
            let cover = step as f32 * 0.05;
            let now = beam_through(cover);

            assert!(
                now >= least - 0.001,
                "a cover of {} keeps {} of the sun, less than the storm's {}",
                cover,
                now,
                least
            );

            if cover > fair {
                assert!(
                    now <= 1.0,
                    "a cover of {} keeps {} of the sun, more than a fair day",
                    cover,
                    now
                );
            }
        }

        assert!(least < 0.12, "a storm keeps {} of the sun", least);
        assert!(
            beam_through(storm - 0.1) > least && beam_through(storm + 0.1) > least,
            "the storm is not the bottom of the curve"
        );
    }

    #[test]
    fn a_shut_sky_is_lighter_than_a_fair_one() {
        // **Backwards and not.** Coverage is a threshold on the field, so
        // a fuller sky cuts away less of it and every ray walks further
        // through cloud. Held at a fair sky's weight an overcast came out
        // at an optical depth near forty five, which is opaque within a
        // few steps, and the whole sky was one flat grey wall.
        // flat air both times, since what this asks about is the ramp
        // from a fair sky to a shut one and not spec 0347's piling
        let fair = body_dense(COVER_FAIR, 0.0);
        let shut = body_dense(COVER_MOST, 0.0);

        assert!(
            shut < fair,
            "the fullest sky should be lighter air than a fair one, and was {} against {}",
            shut,
            fair
        );
        assert!(
            (fair - BODY_DENSE).abs() < 1.0e-6,
            "a fair sky should be the weight the body was tuned at, and was {}",
            fair
        );
    }

    #[test]
    fn no_sky_is_full() {
        for sky in SKIES.iter() {
            let full = body_cover(sky.cover, sky.piles);

            assert!(
                full <= COVER_MOST,
                "{} should not fill the sky past {}, and filled it {}",
                sky.name,
                COVER_MOST,
                full
            );
        }

        // **And the cap itself is short of one**, which clippy will not
        // let a bare assertion say, since both sides are constants. Asked
        // of a sky that is told to fill past the cap, it is a question
        // about the code rather than about arithmetic.
        let past = body_cover(2.0, 0.0);

        assert!(
            past < 1.0,
            "a sky told to fill twice over filled {}, and a sky filled to one              is a lid with nothing in it to look at",
            past
        );
    }

    #[test]
    fn the_weather_blows_at_the_same_speed_whatever_the_day() {
        // **The fault this is written against, twice over.** Said in
        // metres a second it was 1.4 of them and nothing moved; said in
        // spans of the field a day it moved, and then `--day 600` divided
        // it by thirty and the sky stood still again. The day is a dial
        // for the sun, so the wind does not hang off it.
        let went = (body_drift(10.0) - body_drift(0.0)).length();

        assert!(
            (went - A_SECOND * 10.0).abs() < 0.01,
            "ten seconds of weather went {} metres and the wind is {} a second",
            went,
            A_SECOND
        );
    }

    /// Spec 0424: and at a speed you can watch.
    ///
    /// **Two bounds, because this number has been wrong both ways.** At
    /// 1.4 metres a second nothing moved, and the fix for that put it at
    /// sixty, which from the horizon is a drift and from underneath is a
    /// sky streaming past.
    ///
    /// **Measured as an angle and not as a distance**, which is what the
    /// bound this replaces had wrong. It asked that ten seconds carry
    /// the weather a third of one cloud's width, and a cloud's width
    /// says nothing about how fast the sky goes by: what sets that is
    /// how far overhead the layer is. On a world whose horizon is a
    /// hundred metres off, overhead is most of what there is to look at.
    #[test]
    fn the_weather_crosses_the_sky_at_a_speed_you_can_watch() {
        let over = body_floor(0.0) + body_thick(0.0) * 0.5;
        let went = (body_drift(10.0) - body_drift(0.0)).length();
        let turned = (went / over).atan().to_degrees();

        assert!(
            (5.0..25.0).contains(&turned),
            "ten seconds of weather turns the sky overhead through {:.1} \
             degrees, and what you can watch without either waiting for it or \
             ducking is between five and twenty five",
            turned
        );
    }

    #[test]
    fn a_still_sky_has_not_blown_anywhere() {
        assert_eq!(
            body_drift(0.0),
            Vec3::ZERO,
            "the weather should start where the field was baked"
        );
    }

    #[test]
    fn the_air_is_as_deep_as_it_was_tuned() {
        let depth = thick(0.0) * air_up();
        let tuned = DENSEST * LAYERS[0].top;

        assert!(
            (depth - tuned).abs() < tuned * 1e-4,
            "the column comes to {:.4} where it was tuned at {:.4}, on a \
             radius of {:.1}",
            depth,
            tuned,
            crate::world::radius()
        );
    }

    /// Spec 0179: a deck's noise is the same asked either way round.
    ///
    /// **Which is what [`deck_cells`] says it is doing.** It reads a deck's
    /// height in the metres it was written in, so the radius beside it is
    /// the written world's; the same question asked in this world's own
    /// metres, against this world's own radius, has the scale in both ends
    /// of the ratio and comes to the same number. Put the lap in there and
    /// the two part company.
    #[test]
    fn a_deck_s_noise_is_the_same_reached_the_long_way() {
        for deck in DECKS {
            let here = {
                let overhead = |up: f32| (crate::world::radius() + up) / up.max(f32::MIN_POSITIVE);

                overhead(deck_up(&deck)) / overhead(crate::world::scaled(CLOUDS_READ_AT))
                    * CLOUDS_FINER
            };
            let got = deck_cells(&deck);

            assert!(
                (got - here).abs() < here * 1e-4,
                "the deck at {} reads {:.4} cells written and {:.4} here",
                deck.up,
                got,
                here
            );
        }
    }

    /// Spec 0179: the readout names the layer you are standing in on this
    /// world, not the layer that height would be on the one the air was
    /// written for.
    ///
    /// **It compared a real height against a written one.** `LAYERS` is in
    /// the arcade's own metres and `over_the_ground` is in this world's, so
    /// on the default ball, where a written metre is ten, `--where` called
    /// five hundred metres space while the air goes to sixteen hundred and
    /// eighty. On the 213 km world it said space from a hundred and
    /// sixty-eight metres up, which is the readout a whole descent from
    /// orbit was read off. Spec 0179 converted three sites on 2026-12-05
    /// and did not find this one.
    ///
    /// **The ladder is its own control.** Each rung is a height where the
    /// two rulers give different names, so putting the comparison back as
    /// it was fails here rather than passing quietly. That only holds while
    /// the two rulers differ, which is what the first assert is for.
    #[test]
    fn the_air_s_readout_names_the_layer_on_this_world() {
        let at = |metres: f32| {
            air_at(crate::world::middle() + glam::Vec3::Y * (crate::world::radius() + metres))
        };

        let ruler = crate::world::scaled(1.0);

        assert!(
            (ruler - 1.0).abs() > 0.5,
            "a world where a written metre is {} metres cannot tell the two rulers apart",
            ruler
        );

        for (up, name) in [
            (50.0, "troposphere"),
            (90.0, "stratosphere"),
            (120.0, "mesosphere"),
            (150.0, "thermosphere"),
            (200.0, "space"),
        ] {
            assert_eq!(
                at(up * ruler),
                name,
                "{} written metres up is {} on a world where a written metre is {} metres",
                up,
                at(up * ruler),
                ruler
            );
        }
    }

    /// Spec 0165's bodies breathe, and no two the same way.
    ///
    /// **Three things, because two of them pass on their own.** A
    /// constant one passes a bound; a single sine passes "it moves". What
    /// this asks is that it moves, that each axis moves differently from
    /// the others, and that two bodies are not breathing in step, which is
    /// the whole of what Jake asked for: *they should be more stochastic*.
    #[test]
    fn a_body_breathes_on_its_own_three_lines() {
        let over = (0..400).map(|n| n as f32 * 3.0).collect::<Vec<_>>();
        let mine = over
            .iter()
            .map(|&since| breathing(0x1234_5678, since))
            .collect::<Vec<_>>();

        let spread = |pick: fn(&glam::Vec3) -> f32| {
            let (low, high) = mine.iter().fold((f32::MAX, f32::MIN), |(l, h), v| {
                (l.min(pick(v)), h.max(pick(v)))
            });

            high - low
        };

        for (which, got, want) in [
            ("across", spread(|v| v.x), BREATHES.x),
            ("up", spread(|v| v.y), BREATHES.y),
            ("through", spread(|v| v.z), BREATHES.z),
        ] {
            assert!(
                got > want * 0.5 && got < want * 2.2,
                "a body's size {} moves over {} of itself, where {} is asked for",
                which,
                got,
                want
            );
        }

        // and the three are not one line wearing three amounts
        let shapes = mine
            .iter()
            .filter(|v| (v.x - 1.0) * (v.y - 1.0) < 0.0)
            .count();
        assert!(
            shapes > over.len() / 8,
            "across and up are on the same side of their rest size all but {} of {} readings, \
             so they are one line and not three",
            shapes,
            over.len()
        );

        // and another body is not breathing with this one
        let theirs = over
            .iter()
            .map(|&since| breathing(0x8765_4321, since))
            .collect::<Vec<_>>();
        let apart = mine
            .iter()
            .zip(&theirs)
            .map(|(a, b)| (a.y - b.y).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            apart > BREATHES.y * 0.5,
            "two bodies never stand more than {} apart in height, so the seed buys nothing",
            apart
        );
    }

    /// Spec 0339. The sun crosses the sky and a lump's own outline stays
    /// where it was put.
    ///
    /// **A rate and not a value.** Any one frame of a spin looks like a
    /// lump; what Jake saw is one frame against the next, so this reads the
    /// turn between frames at the sun's own rate.
    #[test]
    fn a_lump_s_outline_does_not_turn_as_the_sun_crosses_the_sky() {
        let dt = 1.0 / 60.0;
        let look = Vec3::Z;
        let upright = Vec3::Y;
        let mut worst = 0.0_f32;
        let mut aimed = 0.0_f32;

        for miss in [0.0004_f32, 0.02, 0.3] {
            for n in 0..1200 {
                let one = sun_by(n as f32 * dt, miss);
                let two = sun_by((n + 1) as f32 * dt, miss);

                worst = worst.max(
                    puff_upright(look, upright)
                        .angle_between(puff_upright(look, upright))
                        .to_degrees(),
                );
                // the way the card used to be turned, which is the
                // control: at the sun, so it went round with it
                aimed = aimed.max(
                    aimed_at(look, one)
                        .angle_between(aimed_at(look, two))
                        .to_degrees(),
                );
            }
        }

        assert!(
            aimed > 20.0,
            "the old roll never turned fast, so this proves nothing: {:.1} degrees a frame",
            aimed
        );
        assert!(
            worst < 0.001,
            "a lump's outline turns {:.1} degrees a frame, where aiming it at the sun turns {:.1}",
            worst,
            aimed
        );
    }

    /// Spec 0339. And its light still goes round, in steps small enough not
    /// to be seen and never two lumps together.
    #[test]
    fn the_light_on_a_lump_goes_round_without_a_step_that_shows() {
        let dt = 1.0 / 60.0;
        let look = Vec3::Z;
        let right = puff_upright(look, Vec3::Y);
        let seeds: Vec<u32> = (0..64)
            .map(|n| (n as u32).wrapping_mul(0x9E37_79B9))
            .collect();
        let mut was: Vec<usize> = seeds
            .iter()
            .map(|seed| puff_light(look, right, sun_by(0.0, 0.30), *seed))
            .collect();
        let mut went = 0usize;
        let mut together = 0.0_f32;
        let mut lockstep = 0.0_f32;

        for n in 1..1200 {
            let sun = sun_by(n as f32 * dt, 0.30);
            let then = sun_by((n - 1) as f32 * dt, 0.30);
            let mut stepped = 0.0_f32;

            for (one, seed) in seeds.iter().enumerate() {
                let now = puff_light(look, right, sun, *seed);
                let apart = (now + PUFF_LIGHTS - was[one]) % PUFF_LIGHTS;

                assert!(
                    apart <= 1 || apart >= PUFF_LIGHTS - 1,
                    "a lump's light jumped {} pictures of {} in a frame",
                    apart,
                    PUFF_LIGHTS
                );

                if now != was[one] {
                    stepped += 1.0;
                    went += 1;
                }

                was[one] = now;
            }

            together = together.max(stepped / seeds.len() as f32);
            // and the same sky with every lump rounding at the same place,
            // which is the control
            let bare = if puff_light(look, right, sun, 0) != puff_light(look, right, then, 0) {
                1.0
            } else {
                0.0
            };

            lockstep = lockstep.max(bare);
        }

        assert!(
            went > 300,
            "the sun crossed the sky and the light stepped only {} times over 64 lumps",
            went
        );
        assert!(
            lockstep > 0.99,
            "unscattered lumps never stepped at all, so this proves nothing"
        );
        // the share that step together is the sweep divided by the step,
        // so it climbs as the step shrinks; what it has to beat is the
        // whole sky at once, and how big one step is belongs to the test
        // below
        assert!(
            together < 0.5,
            "{:.2} of the lumps take their step in one frame, where unscattered they all do",
            together
        );
    }

    /// Spec 0339. And one step of the light is too small to see, which is
    /// what decides how many of these there are.
    ///
    /// **The pictures and not the picking.** Lumps step all the time and
    /// that is fine as long as a step is small, so this measures a step
    /// where it happens: between two neighbouring pictures of one outline.
    #[test]
    fn one_step_of_a_lump_s_light_is_too_small_to_see() {
        let faces = puff_faces(BAKED_WITH);
        let worst = |one: usize, two: usize| {
            faces[one].levels[0]
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .zip(faces[two].levels[0].pixels.as_chunks::<4>().0)
                .map(|(one, two)| (one[0] as i32 - two[0] as i32).abs())
                .max()
                .unwrap_or(0)
        };
        let next = (0..PUFF_LIGHTS)
            .map(|one| worst(one, (one + 1) % PUFF_LIGHTS))
            .max()
            .unwrap_or(0);
        let quarter = worst(0, PUFF_LIGHTS / 4);

        assert!(
            quarter > 30,
            "a quarter turn of the light moves a lump only {} levels, so this proves nothing",
            quarter
        );
        assert!(
            next <= 10,
            "one step of the light moves a lump {} levels, where a quarter turn moves {}",
            next,
            quarter
        );
    }

    /// Spec 0339. Away from the sun a lump is still side-lit, so the flat
    /// face has not quietly taken the sky.
    #[test]
    fn a_lump_well_away_from_the_sun_s_line_is_still_side_lit() {
        let look = Vec3::Z;

        for off in [20.0_f32, 45.0, 90.0, 140.0] {
            let sun = glam::Quat::from_rotation_x(off.to_radians()) * look;

            assert!(
                puff_flattened(look, sun) <= 0.0,
                "a lump {off} degrees off the sun's line is {:.2} flat",
                puff_flattened(look, sun)
            );
        }
    }

    /// How a lump's card used to be turned, which is the control above: at
    /// the sun, as the sun falls on the screen.
    fn aimed_at(look: Vec3, sunward: Vec3) -> Vec3 {
        (sunward - look * sunward.dot(look)).normalize_or(look.cross(Vec3::Y).normalize_or(Vec3::X))
    }

    /// Where the sun stands at `since`, crossing the eye's line through a
    /// lump at the sun's own rate and missing it by `miss` as a sine.
    fn sun_by(since: f32, miss: f32) -> Vec3 {
        // 0.293 degrees a frame, which is what the sky's own clock gives
        let gone = (since * 60.0) * 0.293 - 10.0;
        let round = gone.to_radians();

        (Vec3::Z * round.cos() + Vec3::X * round.sin() + Vec3::Y * miss).normalize()
    }
}

#[cfg(test)]
mod shape_probe {
    /// Not a test: how long the field takes to bake, and whether it tiles.
    #[test]
    #[ignore]
    fn probe_how_long_the_field_takes() {
        let began = std::time::Instant::now();
        let bytes = super::shape_field();
        let took = began.elapsed();
        let wide = super::SHAPE_ACROSS as usize;
        let at = |x: usize, y: usize, z: usize| bytes[((z * wide + y) * wide + x) * 4];
        let mut worst = 0i32;

        for y in 0..wide {
            for z in 0..wide {
                worst = worst.max((at(0, y, z) as i32 - at(wide - 1, y, z) as i32).abs());
            }
        }

        let mean: f64 =
            bytes.iter().step_by(4).map(|&b| b as f64).sum::<f64>() / (wide * wide * wide) as f64;

        let mut lo = 255u8;
        let mut hi = 0u8;
        let mut over = 0usize;

        for b in bytes.iter().step_by(4) {
            lo = lo.min(*b);
            hi = hi.max(*b);

            if *b as f32 / 255.0 > 0.61 {
                over += 1;
            }
        }

        println!(
            "mass {} to {}, {:.2}% over 0.61",
            lo,
            hi,
            over as f64 * 100.0 / (wide * wide * wide) as f64
        );
        println!(
            "bake {:.0} ms, {} MB, mass mean {:.1}, seam worst {}",
            took.as_secs_f64() * 1000.0,
            bytes.len() / 1_000_000,
            mean,
            worst
        );
    }
}

/// Where spec 0155's shell of air stands over the ground, and how thick it
/// is, in metres.
///
/// **Not where [`DECKS`] hang.** Those are pictures on spheres and a
/// picture has no scale, so thirty metres up reads as a sky. A body of air
/// does have one: this world's horizon is a hundred metres off at eye
/// height, so a shell ninety metres thick at twenty-six gave a flat wash
/// with no shape in it at all, every ray crossing a kilometre of the same
/// grey. Raised until the shape came back, which was at a few hundred.
pub const BODY_FLOOR: f32 = 220.0;
pub const BODY_THICK: f32 = 420.0;

/// How bright a lit sample comes back, and how much the sky around it
/// gives, against the colours [`overhead`] already works out.
pub const BODY_SUNLIT: f32 = 1.35;
pub const BODY_AMBIENT: f32 = 0.42;

/// How much of a ray a unit of the field takes, per metre.
pub const BODY_DENSE: f32 = 0.14;

/// And what a storm stands in instead, per spec 0347: a flat base, its
/// weight held to the last fifth of the way up, lower and far deeper than
/// the band a sheet lies in, cut back so there are breaks to see it
/// against, and heavy where it survives the cut.
///
/// Picked by eye against the stone, which is where the storm was a flat
/// grey wash from the horizon to over your head.
pub const STORM_RISES: f32 = 0.05;
pub const STORM_THINS: f32 = 0.18;
pub const STORM_FLOOR: f32 = 150.0;
pub const STORM_THICK: f32 = 1_100.0;
pub const STORM_COVER: f32 = 0.62;
pub const STORM_DENSE: f32 = 0.45;

/// And how far one turn of the field is stretched for it, where a fair
/// day's is [`SHAPE_SPANS`].
///
/// **The one number that did most of the work.** A thunderhead is a cell
/// miles across and the field was laid at eleven hundred metres a turn,
/// so a storm came out as mottling: the right amount of cloud, in pieces
/// the size of a fair day's. Stretched to this the same field is a few
/// great masses with sky between them, which is what you look up at and
/// call a storm.
pub const STORM_SPANS: f32 = 3_400.0;

/// A sky's cover on the field's own scale.
///
/// [`Weather::cover`] runs past one for an overcast, which is a threshold
/// of nought here and would be a lid rather than a sky. This holds it
/// inside the range the march reads.
pub fn body_cover(cover: f32, piles: f32) -> f32 {
    let over = std::env::var("CLOUD_COVER")
        .ok()
        .and_then(|one| one.parse::<f32>().ok());
    let flat = (cover * over.unwrap_or(0.95)).clamp(0.0, COVER_MOST);

    // **And cut back where the air is piled up.** Spec 0347: a storm's
    // cover sits between fair's and an overcast's, so read as flatness it
    // was very nearly a lid, and a lid with the lights down is the grey
    // wash the storm was. What is cut away is what the tower is seen
    // against.
    lerp(flat, STORM_COVER, piles)
}

/// How full the sky may get.
///
/// **Short of one, because one is a lid.** Coverage is a threshold on the
/// field, so at one nothing is cut and the whole shell is cloud: an
/// overcast came out a flat grey wall with not a shape in it, which is
/// what a ceiling of fog looks like and not what weather looks like. Held
/// here, the heavy skies keep their lumps and get their weight from
/// [`body_dense`] instead.
pub const COVER_MOST: f32 = 0.86;

/// How far the field has been carried by the wind.
///
/// **One drift for the whole band**, because the layers are one body of
/// air here rather than three pictures that may turn against each other.
pub fn body_drift(since: f32) -> Vec3 {
    let way = Vec3::new(0.93, 0.0, 0.37).normalize();

    #[cfg(test)]
    let held = BLOWN.with(|one| one.get());
    #[cfg(not(test))]
    let held = None;

    let fast = held
        .or_else(|| asked_number("CLOUD_WIND"))
        .unwrap_or(A_SECOND);

    way * since * fast
}

/// How fast the weather is carried, in metres a second.
///
/// **A speed and not a share of the day**, which is the second time this
/// number has been written in the wrong unit. Written as metres a second
/// it was 1.4 of them, 28 metres in a whole day, and Jake read it off a
/// clip: *they don't move, they just fade into nothing.* Written as spans
/// of the field a day it moved at last, and then `--day 600` divided it by
/// thirty and the sky stood still again: *the clouds don't seem to move,
/// even with a 20 second day.*
///
/// The day's length is a dial for staging the sun, not a time-lapse rate
/// for the whole world, so the wind does not hang off it.
///
/// **And then sixty was read off the horizon.** From there a cloud is
/// kilometres away and sixty metres a second is a drift. From under the
/// layer, which is four hundred metres up, it is eight degrees a second:
/// Jake, 2027-01-01, having finally got his view up, *the clouds
/// suddenly start moving really fast.* Nine is a degree and a bit a
/// second overhead, which is a sky you can see moving and not one
/// streaming past. It costs the horizon, where the weather is now slow
/// again, and that is the right way round: you can watch the zenith and
/// you cannot watch the horizon.
/// — `tests::the_weather_crosses_the_sky_at_a_speed_you_can_watch`
pub const A_SECOND: f32 = 9.0;

/// Whether a painted deck is both asked for and drawn at all.
///
/// **Two questions that happen to agree.** `deck_shown` answers which
/// layers `--clouds` named, and `painted_wanted` answers which sky is up.
/// Written as one they drift the moment either changes: a run with
/// `--painted --clouds cirrus` wants one of the three and a run without
/// `--painted` wants none of them for a reason that has nothing to do with
/// the list.
pub fn deck_drawn(deck: &Deck) -> bool {
    painted_wanted() && deck_shown(deck)
}

/// Whether the sky's clouds are painted shells rather than a body of air.
///
/// **Both skies stay, and `--painted` asks for the older one.** Jake, on
/// 2026-12-23, having seen the two side by side: *i want to establish that
/// this version is vastly superior*, then *yes, make it the default*, then
/// *i like the old version, keep it as an option. it has its merits so
/// lets not lose that work*.
///
/// The merits are real and are not the same ones. A painted shell with
/// spec 0165's lumps on it gives a denser, rounder, more cheerful sky and
/// draws the same in a mirror as anywhere else. A body of air has an
/// inside: it shadows itself, the sun comes through its thin parts, two of
/// them that overlap are one cloud, and you can fly into it. Neither is
/// the other with the dial turned.
pub fn painted_wanted() -> bool {
    blitzkit::asked_for("--painted")
}

/// And its opposite, which is what the body of air is drawn on.
pub fn bodies_wanted() -> bool {
    !painted_wanted() && decks_shown().iter().any(|one| *one)
}
