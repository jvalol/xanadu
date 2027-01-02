//! The bridge at the end of the trail: a rainbow out of the field, going up.
//! Spec 0054.
//!
//! **Nothing here exists until the building has been done.** Every room that
//! asks you something has to have given up its answer, which is what
//! `trail::Asked` lists and what [`shows`] reads. Until then this draws
//! nothing and stands nothing up, and spec 0036's rule holds: somebody who
//! never finds the trail cannot tell it is there.
//!
//! **A crossing and not a room.** Spec 0036 warns that inventing a fourth
//! room as the prize is how you get a room nobody wanted, and the warning is
//! why there is nothing at the top of this. What the climb gives you is
//! height and the only sight of the building from outside it: eleven rooms
//! walked and nobody has ever seen the arcade whole.

use blitzkit::collision::Aabb;
use glam::{vec3, Vec3, Vec4};

use crate::trail::{Asked, Trail};

/// How far west of the garden's ground the foot of it stands.
///
/// Far enough to see the whole arc from the gap you come out of, near
/// enough to walk to without the building going behind you.
pub const OUT: f32 = 18.0;

/// How far west it runs from there, and how high it climbs over that run.
///
/// **The two are a pair and not two numbers.** The rise over the run is the
/// shape, and the shape is the whole of what this is for. Jake, 2026-12-15,
/// looking up from the foot: *it should arc like a rainbow bridge not a wall
/// to climb*. At fifteen hundred over a hundred the middle of it stood at
/// eighty-eight degrees, which is a line leaving the frame rather than an
/// arc crossing it. [`high`] is a raised cosine and is steepest in the
/// middle at `RISE * PI / (2 * RUN * LEVELS_AT)`, so the run wants about
/// twice the rise for that middle to come out at one in one. At these it is
/// 44.9 degrees, and both ends still ease flat.
///
/// **The field's reach is not a bound on the run.** It was: a hundred and
/// sixty metres was the slab the field drew round the gate, so the run, the
/// standing-off and Valhalla's own depth all had to fit inside it, and
/// length was the one thing there was none of. The ground follows whoever
/// looks at it now, per [`crate::field::ground`], and what is drawn out
/// there is the ball itself, so the run is as long as the arc wants.
///
/// **Fifteen hundred, which is as long as it can be and still read
/// from the village.** Spec 0427.
///
/// **It was twenty-four hundred for an evening, and that was the wrong
/// test.** Whether the shaft is still *visible* from the village is a
/// much weaker question than whether it still reads as the promise you
/// see from the first minute, and the two part company well before the
/// haze does. Rendered finished from the village at 1200, 1500, 1800
/// and 2400: a bright shaft that flares at the foot and ends inside
/// the gold; a thinner one that still ends in it; thinner again; and a
/// pale thread with four degrees of bridge standing over the top of
/// the cloud. `glory::tests::it_stands_over_the_top_of_the_arc` draws
/// the line in the same place: inside the gold to 1500, out by 0.6
/// degrees at 1800, 2.5 at 2100 and 4.3 at 2400.
///
/// The cloud cannot be raised to meet it. Piling the gold two and a
/// half times higher moved its apparent top from 22.3 degrees to 24.2
/// and broke a second test, because the bank stands round Valhalla and
/// what crests is eight hundred metres nearer than that.
/// Jake, 2027-01-01, riding to the
/// head of a four span bridge: *it's a ledge i don't know what i'm
/// walking towards. i should land on it, not climb onto it.* A head is
/// somewhere you arrive or it is a cliff with a shelf on top, and which
/// of those it is comes off this number, because spec 0425 cuts the
/// deck where the finished curve has reached. At twelve hundred that
/// cut stood at 78 degrees three and four spans in.
///
/// The paragraph above has said since it was written that the run wants
/// about twice the rise, and it was right at the rise it was written
/// for: 650 over 1200, middle at 44.9 degrees. Valhalla went to 2600 on
/// 2026-12-17 and the run did not follow, so the middle stood at 78.7
/// and the line about 44.9 degrees stayed in the file being wrong.
/// Measured through `CLIMBS`, which that formula does not carry, one in
/// one wants 6006.
///
/// **Six thousand cannot be had.** Rendered from the village at 1800,
/// 2400, 3600 and 6000: a bright shaft, a thinner shaft, a faint line,
/// and nothing at all. It is not the haze, which was ruled out by
/// drawing the deck and its kerbs airless and changing no pixel of it.
/// It is `camera.far`, which out of doors is `field::sees(at)` against
/// what the sky needs, and the head of a six kilometre run stands 7.75
/// km from the village camera. So the rise over the run is pinned at
/// both ends: the rise by where Valhalla is and the run by how far the
/// field is drawn. At this value the middle is 68 degrees and the heads
/// three and four spans in are 66 and 67.
pub const RUN: f32 = 1500.0;
pub const RISE: f32 = 2600.0;

/// How wide the deck is.
///
/// **Six metres, which is deliberately more than it needs.** A body is 0.9
/// across and every walkway in this building has been built too narrow
/// first: the nook went 3.0 to 6.4, the baths 9 to 11 and then wide enough
/// for walkways. A bridge you edge along is not a prize.
pub const WIDE: f32 = 6.0;

/// How many colours lie along it, and how thick the deck is.
pub const BANDS: usize = 7;
pub const DEEP: f32 = 0.35;

/// How long one tread of the collider is.
///
/// **Coarse, because nothing walks on them.** Spec 0296: the deck is
/// ridden by [`ride`], which puts you on [`high`] directly, so these are
/// not a staircase anybody climbs. What they still have to be is a body:
/// something that stops you coming at the deck from the side and holds
/// you if you land on it. Half a metre is 2200 boxes over the run, which
/// is 2200 of the 7711 a body at the foot is walked against: it was 200 of
/// 5711 while the run was a hundred metres. Coarsening it is the obvious
/// saving and it is not free, because [`on_the_deck`] reads this number as
/// well, as how far over the deck the ride still catches you, and those
/// two are the same number only by accident.
///
/// **And each one reaches down to the deck at its own near end**, so the
/// run of them is a solid wall rather than a ladder of shelves. At this
/// pitch a riser is thirteen metres and a box a third of a metre deep
/// left thirteen metres of air under every one of them.
///
/// It was 0.6, then 0.12, then 0.045, each time to keep a riser under
/// something a body could step over. That whole line of fixes was for a
/// deck you walked up, and the last of them was Jake's: *the walk up is
/// jittery*, which was a dozen twenty-eight centimetre hops a second.
pub const TREAD: f32 = 0.5;

/// Where the last of the climb is done, as a share of the run.
///
/// **It ends level.** Arriving somewhere is standing on it, and a deck
/// still climbing at its last piece is a thing you walk off the end of.
pub const LEVELS_AT: f32 = 0.86;

/// The seven, in order from the foot.
///
/// Past one on purpose. Colour is an unclamped multiplier in this engine
/// and anything over one glows with no light on it, which is what a rainbow
/// is: light rather than paint. Neon in the cellar is 3.2 and this is
/// quieter than that, because the field has a sky behind it and a sun on it.
///
/// **Saturated, because the seven have to read as the seven.** Jake,
/// 2026-11-28: the colours need read truly rainbow. They did not. Every
/// one of them carried about four tenths in the two channels it is not
/// about, against a peak of two: a fifth of white stirred into each, which
/// is a pastel. Measured off the crest, what the three warm bands actually
/// differed by was how much green was in them, and red read as rust.
///
/// Taken off the spectrum instead, at roughly 650, 605, 580, 530, 470, 445
/// and 420 nanometres, and scaled so the band's own channel is the two it
/// always was. The floor is a tenth rather than nought, because a flat
/// primary is a paint chip and this is light.
pub const COLOURS: [Vec3; BANDS] = [
    vec3(2.00, 0.12, 0.10),
    vec3(2.00, 0.86, 0.08),
    vec3(1.92, 1.80, 0.12),
    vec3(0.16, 1.88, 0.26),
    vec3(0.10, 0.62, 2.00),
    vec3(0.44, 0.20, 1.96),
    vec3(1.10, 0.18, 1.86),
];

/// What every piece of the deck is multiplied by, and so what the colours
/// in [`rainbow`] are divided by to get there.
///
/// **Because a picture cannot hold a colour past one and this needs to.**
/// Colour is an unclamped multiplier in this engine and anything over one
/// glows with no light on it, which is what a rainbow is. A texture is
/// eight bits a channel and stops at one. So the picture carries the hue
/// and this carries the glow, and `COLOURS` is still the one place the
/// seven are written.
pub const GLOW: f32 = 2.0;

/// How many texels across the rainbow's picture is drawn.
///
/// **Enough that the blend is a blend.** Seven flat bands is what this was
/// and Jake said the colours should run together the way a real one's do.
/// At 192 across six metres a texel is three centimetres, which is finer
/// than the eye resolves at the distance you stand from it, and the step
/// between two neighbouring texels is about a fortieth of the step between
/// two of the seven.
pub const RAINBOW_WIDE: u32 = 192;

/// How many texels along the run the rainbow's picture is drawn.
///
/// **Because a rainbow that sits still reads as painted plastic.** Spec
/// 0289. The picture was one row: the colours ran across the deck and
/// nothing at all changed along it, which is the right picture for a
/// surface and the wrong one for light. This is the axis the flows live
/// on. At 1024 over eleven hundred metres a texel is a metre, and what is
/// drawn on it is `FLOWS` sines rather than an edge, so what has to be
/// enough is the 64 texels a flow gets. It was 256 while there were four
/// flows, which is the same 64.
pub const RAINBOW_TALL: u32 = 1024;

/// How many flows of light are on the bridge at once.
///
/// **A whole number, and it has to be.** The picture repeats, so a flow
/// that did not come out even at the ends would put a seam on the bridge
/// and send it up the deck once a lap.
///
/// **Sixteen, because four was one swell over everything you could
/// see.** Four put a swell every twenty five metres while the run was a
/// hundred, and over eleven hundred it is every two hundred and seventy
/// five: longer than the stretch of deck in front of you from anywhere in
/// the field, so the whole of what you can see lifted and dropped
/// together. That is a bridge throbbing and not light going somewhere,
/// which is the one thing this is for. At sixteen a swell is sixty nine
/// metres: two stills half a flow apart, from the field beside the foot,
/// show the crest move off the ballast and up the deck.
pub const FLOWS: u32 = 16;

/// How far a flow lifts the rainbow over its own brightness, and drops it
/// under, as a share of it.
///
/// **A third, which is light moving rather than a light switch.** The
/// mean over a flow is the rainbow exactly as it was: nothing about this
/// makes the bridge brighter or dimmer, it only stops it being the same
/// everywhere at once.
pub const FLOWS_BY: f32 = 0.33;

/// How fast a flow travels up the deck, in metres a second.
///
/// **Up and not down**, which is the whole of what this is for: the bridge
/// goes somewhere, and the light in it goes the same way. At twelve a
/// flow takes a minute and a half to run the deck, which is about three
/// times walking pace, and `FLOWS` of them over this run means one passes
/// you every six seconds.
pub const FLOWS_RUN: f32 = 12.0;

/// What the glow is multiplied by to leave a flow somewhere to go.
///
/// **Because the brightest texel is already the brightest texel.** The
/// reddest band is 2.00 against a `GLOW` of 2.00, so the picture holds it
/// at exactly one and there is no headroom in it at all. The picture is
/// baked divided by this and the deck is multiplied by it, which puts the
/// crest of a swell where the flat rainbow used to be and everything else
/// under it.
pub const CRESTS: f32 = 1.0 + FLOWS_BY;

/// How much of the deck's width one kerb stands on, as a share of it.
///
/// **Named here because the rainbow has to know where the road it crosses
/// actually is.** The deck is six metres and the kerbs take half a metre
/// of it down either side, so what anybody ever sees of the picture is the
/// five between them.
pub const KERB_COVERS: f32 = KERB_THICK / WIDE;

/// Where stop `n` of the seven sits across the deck.
///
/// **Inside the kerbs, and it used to be under them.** The stops sat at
/// the middles of seven equal bands, which put the first at 0.0714 of the
/// width and the last at 0.9286, and the kerbs' inner faces are at 0.0833
/// and 0.9167. Seven centimetres out: red and violet were drawn on the
/// strip of deck each kerb stands on, so the two ends of the rainbow were
/// the two parts of it nobody could see. Jake, 2026-11-28: the rainbow
/// looks like the colours stop a little short of the extremes. They did,
/// by a band's eighth at each end.
///
/// Spread across the road instead, the seven are the seven and the first
/// and last of them are the first and last thing you see of it.
pub fn stop_at(n: usize) -> f32 {
    KERB_COVERS + (1.0 - KERB_COVERS * 2.0) * n as f32 / (BANDS - 1) as f32
}

/// The colour a share of the way along the spectrum, nought being red and
/// one violet.
///
/// **One spectrum in this building and two things made of it.** The deck
/// lays it across the road and the kerb hands a stop of it to each room,
/// and those are the same rainbow rather than two that happen to agree:
/// change `COLOURS` and both move. Past the ends it holds the end colour,
/// because a rainbow's edge is where it stops being a rainbow and not
/// where it stops being bright.
pub fn spectrum(share: f32) -> Vec3 {
    let across = (share * (BANDS - 1) as f32).clamp(0.0, (BANDS - 1) as f32);
    let below = across.floor() as usize;
    let above = (below + 1).min(BANDS - 1);
    let between = (across - below as f32).clamp(0.0, 1.0);

    COLOURS[below] + (COLOURS[above] - COLOURS[below]) * between
}

/// The rainbow across the deck, as a picture that blends.
///
/// **The seven are stops and no longer bands.** Each sits where `stop_at`
/// puts it and the picture runs between them, so the colours at those
/// seven places are exactly what they always were and everything between
/// them is new.
///
/// **And outside them it is the rail's own stone.** It used to hold the
/// end colour, on the reasoning that a rainbow's edges are where it
/// stops being a rainbow and not where it stops being bright, which was
/// safe while the strip outside the stops was the strip the kerbs stand
/// on and nobody could see it. Spec 0292 made the kerbs see-through, and
/// what shows through a rail is whatever is under it: the flattest, most
/// saturated half metre on the whole bridge, at the full `GLOW`. Jake,
/// 2026-12-15, from the foot: *the guardrails leading to it seem off.
/// the rainbow bleeds over them.*
///
/// **So it ran out to nothing, and nothing is a colour.** That change
/// said it cost nothing anywhere else, every part of this that is on
/// show lying between the first stop and the last and the deck's own
/// side faces being hidden under the skirt. Both halves are wrong where
/// the rail is low. Jake, 2026-12-19, a hundred and forty-five metres up
/// the deck: *the rails are colored until they shrink and become black
/// still guardrailing the bridge.* Rendered with this run-out painted
/// magenta, the two black bars down the edges of his frame came back
/// magenta, which is the whole of the fault.
///
/// `aim::KERB` lifted by [`KERB_GLOWS`] is what the rail itself wears
/// where no room has paid for it, so the strip the kerb stands on is now
/// the same stone as the kerb. What comes through a rail is still the
/// rail, and what shows beside a low one is the kerb's own footing
/// rather than a hole in the deck.
pub fn rainbow() -> blitzkit::texture::TextureData {
    let mut pixels = vec![0u8; (RAINBOW_WIDE * RAINBOW_TALL * 4) as usize];
    let (first, last) = (stop_at(0), stop_at(BANDS - 1));

    for down in 0..RAINBOW_TALL {
        let lift = flows((down as f32 + 0.5) / RAINBOW_TALL as f32);

        for across in 0..RAINBOW_WIDE {
            let u = (across as f32 + 0.5) / RAINBOW_WIDE as f32;
            // where this texel falls between the first stop and the last
            let share = (u - first) / (last - first);
            // and whether it is on the road at all: one between the stops,
            // down to nought at either edge of the picture. Half a texel
            // of margin, because the stop itself falls in the middle of a
            // texel and that texel is on the road, not in the run-out.
            let edge = 0.5 / RAINBOW_WIDE as f32;
            let on_show = ((u + edge) / first)
                .min((1.0 - u + edge) / (1.0 - last))
                .clamp(0.0, 1.0);
            // **And the run-out is the rail's own stone, not nothing.**
            // See the note on this function: it used to hold the end
            // colour, spec 0292 ran it out to black, and black is what
            // Jake found on 2026-12-19. The strip outside the stops is
            // the strip the kerb stands on, so what belongs on it is
            // what the kerb is made of.
            let colour = spectrum(share) * lift / CRESTS * on_show
                + crate::aim::KERB.truncate() * KERB_GLOWS * (1.0 - on_show);
            let at = ((down * RAINBOW_WIDE + across) * 4) as usize;

            for (n, one) in [colour.x, colour.y, colour.z].iter().enumerate() {
                pixels[at + n] = ((one / GLOW).clamp(0.0, 1.0) * 255.0).round() as u8;
            }

            pixels[at + 3] = 255;
        }
    }

    blitzkit::texture::TextureData::from_pixels(RAINBOW_WIDE, RAINBOW_TALL, pixels)
}

/// What a flow does to the rainbow's brightness, a share of the way along
/// the run. Spec 0289.
///
/// **A sine and not a pulse.** A rainbow has no edges in it anywhere else
/// and a bright band with a front on it would be the one thing on the
/// bridge that does. One at the middle of its travel, so the mean over a
/// whole flow is the rainbow as it was.
pub fn flows(along: f32) -> f32 {
    1.0 + FLOWS_BY * (along * FLOWS as f32 * std::f32::consts::TAU).sin()
}

/// How far the rainbow's picture has slid up the deck by now, as the
/// engine's spec 0150 wants it. Spec 0289.
///
/// **Negative, which is what sends it up.** A texel is found at
/// `v + drift`, so a feature of the picture sits where `v` is the feature
/// less the drift: the picture walks toward the foot as the drift grows.
/// The deck's own `v` is nought at the foot and one at the top.
///
/// **Wrapped, because nothing here cares which lap it is on.** The picture
/// repeats, so a drift of seven and a quarter draws what a quarter draws,
/// and an hour in the building would otherwise hand the vertex stage a
/// number with no fraction left in it.
pub fn drift(since: f32) -> glam::Vec2 {
    glam::vec2(0.0, -(since * FLOWS_RUN / RUN).rem_euclid(1.0))
}

/// Whether the building has given up everything it asks.
///
/// **Every variant rather than a count.** A number here would go stale the
/// first time a room grows a question, and spec 0036 is plain that this
/// must never become "3 of 8 found". `Asked::every` is the one list.
///
/// This is the destination's gate and no longer the bridge's. The gate at
/// the top and what is through it are a finished bridge's, per spec 0117;
/// how far the bridge itself has got is [`reach`].
pub fn whole(trail: &Trail) -> bool {
    Asked::every().iter().all(|one| trail.given().contains(one))
}

/// How far along its run the bridge has got, as a share of it. Spec 0117.
///
/// **One fraction where there were six predicates.** Everything that makes
/// up the bridge asked `whole` separately and returned nothing, which is
/// six accounts of the same question and the reason a growing bridge could
/// not be written. There is one now and the deck, what holds you up, and
/// what carries you all read it.
///
/// **The foot is there before anything is answered**, which is why this is
/// one more than the questions over one more than their number rather than
/// given over every. A bridge that is nothing until the first question is
/// answered is not a promise; it is the same surprise moved one step
/// earlier. At nothing given that is a sixth of the run.
///
/// Counted off `Asked::every` for the reason `whole` gives: a sixth
/// question added anywhere makes this a seventh of the run with nothing
/// here touched.
pub fn reach(trail: &Trail) -> f32 {
    let every = Asked::every();
    // **What the crane has laid and not what the rooms have given.** Spec
    // 0314. Answering a room earns a span; the span stands when you have
    // gone up to the head of the work and laid it. Everything that reads
    // this reads the deck that is there, which is what it always meant,
    // so the change is in what fills it and nowhere else.
    let laid = every
        .iter()
        .filter(|one| trail.laid().contains(one))
        .count();

    (laid + 1) as f32 / (every.len() + 1) as f32
}

/// How long one span takes to arrive. Spec 0119.
///
/// **Because spec 0117 said it took a few seconds and it took one frame.**
/// That spec's own words are that a span which popped would be a
/// notification, and `stations`' doc reasons about rounding "while a span
/// winds in", written as though the winding were there. It was not: `reach`
/// is a step function of the trail and the deck, soffit, bank and kerbs
/// were rebuilt in the single frame the count changed.
///
/// Six seconds, which is long enough to catch from the garden's opening if
/// you happen to be looking and short enough to be over before you could
/// walk out to it.
pub const WINDS: f32 = 6.0;

/// How much of that is getting up to pace and coming off it again, in
/// seconds. Spec 0352.
///
/// **A second, which is sixty frames at either end.** Short enough that
/// the ride still reads as a thing set going by a press rather than a lift
/// doors closing, and long enough that no frame of it is a jump: the first
/// frame of a press moves the head 2.8 centimetres where it used to move
/// 1.4 metres.
///
/// Half of it is spent at each end, so a span still takes `WINDS`: the
/// pace in the middle is a span over `WINDS` less this, and what the ramp
/// does not travel the quicker middle makes back.
pub const RAMPS: f32 = 1.0;

/// The deck's reach a moment later, walking toward what the trail owes it.
///
/// **It gets up to pace and comes off it again**, per [`RAMPS`] and spec
/// 0352. This used to run at one flat pace, written down as a decision:
/// a thing being laid goes at the speed it goes at, and an eased span
/// would slide into place. That was the right reading of a span arriving
/// while you watched from the garden, and spec 0315 made it the wrong one
/// by putting you on the landing: what winds out now carries you with it.
/// Measured off Jake's own run, a press took him from a standstill to 84
/// metres a second between one frame and the next, ran him up to 154 as
/// the bridge steepened, and stopped him dead. *Using the gantry could be
/// smoother.*
///
/// **One span's worth over `WINDS`**, counted off `Asked::every` the way
/// [`reach`] is, so a sixth question makes the run longer rather than each
/// span faster. Still exactly `WINDS`: the pace it holds in the middle is
/// a span over `WINDS` less the ramp, and the ramp gives that second back
/// at the two ends.
///
/// **The pace is carried rather than worked out from where the deck has
/// got to**, since a press while a span is already going out is a journey
/// that got longer rather than a new one: the brake lets go and the ride
/// does not notice the join.
///
/// It lands exactly on what is owed rather than near it, so a finished
/// bridge reads 1.0 and the landing, which asks for that, is not kept out
/// by a millionth. The brake eases the pace down as a square root of what
/// is left, which is what a steady deceleration is, so the last frames are
/// a few millimetres each and the stop is the ride running out rather than
/// being cut off.
pub fn winding(drawn: f32, owed: f32, pace: f32, dt: f32) -> (f32, f32) {
    if drawn >= owed {
        return (owed, 0.0);
    }

    let span = 1.0 / (Asked::every().len() + 1) as f32;
    let cruise = span / (WINDS - RAMPS);
    let rising = cruise / RAMPS;
    let dt = dt.max(0.0);
    let pace = (pace + rising * dt)
        .min(cruise)
        .min((2.0 * rising * (owed - drawn)).sqrt());

    ((drawn + pace * dt).min(owed), pace)
}

/// The name under the runes, which lives in [`crate::says`] with the
/// rest of the drafted copy so that signing it off is one command.
pub use crate::says::BIFROST as SAYS;

/// How hard the carving is burning, which breathes rather than holding
/// still.
///
/// **A steady glow is a lamp and a slow one is a thing that is alive.**
/// Jake asked for mystical, and what reads as that is not the brightness
/// but that it will not sit still: the garden's lanterns already come up
/// and go out over a long minute rather than switching, for the same
/// reason.
///
/// Two breaths crossed at lengths that do not divide, so it never repeats
/// on a count anybody could feel. Never down to nothing, because a rune
/// that goes out is a rune that was turned off.
pub fn burning(since: f32) -> f32 {
    let slow = (since * 0.41).sin();
    let under = (since * 0.17 + 1.3).sin();

    1.0 + slow * 0.16 + under * 0.07
}

/// How hard it burns while the sun is up, as a share of the night's.
///
/// Jake: the glyphs should especially glow at night. Which is also the
/// only time it can be seen to: a thing that glows is a thing brighter
/// than what is round it, and at noon nothing on a field is. Never
/// nought, because a rune that goes out is a rune that was turned off.
pub const BY_DAY: f32 = 0.30;

/// What it is giving off now: the hour and the flicker together.
pub fn glows(since: f32, eye: Vec3) -> f32 {
    burning(since) * (BY_DAY + (1.0 - BY_DAY) * nightly(since, eye))
}

/// How much of the night it is: nought while the sun is up, one at the
/// bottom of it, and squared so the two twilights are the day's side of
/// halfway rather than the night's.
pub fn nightly(since: f32, eye: Vec3) -> f32 {
    let dark = 1.0 - (crate::sky::sun_up_at(since, eye) * 0.5 + 0.5).clamp(0.0, 1.0);

    dark * dark
}

/// The colour the carved face is drawn in, glow and all.
///
/// **Divided by the light, because the engine multiplies by it.** A
/// colour past one is a thing lit with nothing lighting it, which is
/// true of the arithmetic and not of this one: what the shader works out
/// is the colour times the ambient plus the sun, so a multiplier on a
/// dark ambient is a dark mark. The fill over this field at the bottom
/// of the night is three hundredths, and the carving was four point two
/// red against that, which comes to a third of white. Jake, 2026-11-06:
/// it reads like a gentle orange, not burning bright like from myth.
///
/// Worse than gentle, it was backwards. Every number above says the
/// carving burns hardest at night, and the fill it was multiplied by
/// falls faster than they rise, so the one hour it was built for was the
/// one hour it was dimmest.
///
/// So `aim::RUNE_CUT` is now what the carving comes to on screen rather
/// than what it is multiplied by, and `sky::gives_off` divides it by
/// the fill the engine is about to multiply it back by. That is the same
/// function `main` hands the scene, so the two cannot drift, and it is
/// shared with the painted night under Valhalla's ridge.
/// The sun is on top of the fill and not divided out, which is why
/// `BY_DAY` is a third: by day this is an ember in daylight and nothing
/// is asked to read as burning.
///
/// **Alpha held under one on purpose**, per `aim::RUNE_GLAZE`: at one
/// the face goes through the engine opaque and is not drawn at all.
pub fn alight(since: f32, eye: Vec3) -> glam::Vec4 {
    let lit = crate::sky::gives_off(
        crate::aim::RUNE_CUT.truncate() * glows(since, eye),
        since,
        eye,
    );

    glam::vec4(lit.x, lit.y, lit.z, crate::aim::RUNE_GLAZE)
}

/// How far the carving's own light stands off the face, how far it
/// carries, and how hard it burns at the bottom of the night.
///
/// **Because bright is not the same as glowing.** Jake, 2026-11-06: it
/// looks more neon than glowing; glowing means it is shining brightly
/// from within what holds it, like the stone. A line that is past white
/// and throws nothing is a neon tube, which is a thing that is its own
/// light and lights nothing. What makes a glow read is the surface
/// round it, so the carving puts a lamp in front of its own face and
/// the rock takes it.
///
/// **This was tried once and taken out again**, and it is worth saying
/// why it comes back rather than pretending it is new. It washed the
/// face pale and took the contrast the glyphs were living on, because
/// the glyphs then were a multiplier on a dark ambient and a lamp on
/// the same stone could out-shine them. They are four times past white
/// now, per `alight`, so nothing a lamp does to the rock can reach
/// them.
///
/// Short and weak against the room lamps: this is a groove, not a
/// lantern, and the thing to light is the stone it is cut in and a
/// little of the rubble at its foot.
pub const LAMP_OUT: f32 = 0.26;
/// **Shortened from five, because five lit the heap.** Jake, with a
/// recording: there is banding from the lights. The face is 0.26 off the
/// lamp and the rubble is one to three metres out, and at a range of five
/// those stones took enough of it to matter: `garden::rock_mesh` is
/// faceted on purpose, so a facet turned toward a near point light flares
/// while the one beside it stays dark, and the heap came out in hard
/// orange patches that moved as the lamp pulsed.
///
/// A range that falls off inside the heap keeps what the note above asks
/// for, which is the stone it is cut in and a little of the rubble, and
/// not the heap picked out stone by stone.
pub const LAMP_RANGE: f32 = 1.8;
pub const LAMP_LIT: f32 = 0.42;

/// Where that light stands, what colour it is, how hard and how far,
/// for a stone standing at `at` and scaled by `size`.
///
/// **Off the face's own middle rather than a guess at it.** The dressed
/// panel is the stone's own skin at `u` of a half, lifted by
/// `FACE_PROUD`, so the one place the light can stand and be in front of
/// every part of it is on that normal. Taken off `stone_point` and the
/// same lean the stone is drawn with, so a knobblier seed moves the
/// lamp with the rock instead of burying it.
pub fn carving_lamp(at: Vec3, size: Vec3, since: f32, eye: Vec3) -> (Vec3, Vec3, f32, f32) {
    let middle = (FACE_FROM + FACE_TO) * 0.5;
    let local = stone_point(STONE_SEED, 0.5, middle) + Vec3::X * (FACE_PROUD + LAMP_OUT);
    let stood = at + glam::Quat::from_rotation_z(RUNE_LEANS) * (local * size);

    (
        stood,
        crate::aim::RUNE_EMBER.normalize_or(Vec3::X),
        LAMP_LIT * glows(since, eye),
        LAMP_RANGE,
    )
}

/// How fine the carved face is drawn.
pub const CARVED: u32 = 1024;

/// The runes of the name, in younger futhark, as the strokes each is made
/// of in its own square.
///
/// **Because Latin capitals on a grey slab are a gravestone.** Jake,
/// 2026-11-05: it looks like a random grey slab, it does not land as a
/// nordic runestone. The lettering was the arcade's own pixel font, which
/// says arcade and not Norse however it is coloured.
///
/// Runes are strokes and nothing else, which is why they were cut into
/// stone and why they can be drawn here without a font: a stave down the
/// middle and branches off it. These are b, i, f, r, o, s, t, the name
/// spelled the way the sound goes rather than the way the Latin does.
///
/// Each is a list of lines in its own square, nought to one, y up.
const RUNES: [&[(f32, f32, f32, f32)]; 7] = [
    // bjarkan, b
    &[
        (0.3, 0.0, 0.3, 1.0),
        (0.3, 1.0, 0.72, 0.78),
        (0.72, 0.78, 0.3, 0.55),
        (0.3, 0.55, 0.72, 0.33),
        (0.72, 0.33, 0.3, 0.1),
    ],
    // iss, i
    &[(0.5, 0.0, 0.5, 1.0)],
    // fe, f. **Its branches rise and oss's fall, which is the whole of
    // what tells the two apart.** Both were drawn falling: a stave with
    // two branches angling down to the right, a few hundredths of a
    // square apart, so the name read b i f r f s t. Jake, 2026-11-18, of
    // the fifth rune: it looks like an f. It was one.
    &[
        (0.3, 0.0, 0.3, 1.0),
        (0.3, 0.62, 0.74, 0.86),
        (0.3, 0.34, 0.74, 0.58),
    ],
    // reid, r
    &[
        (0.3, 0.0, 0.3, 1.0),
        (0.3, 1.0, 0.72, 0.8),
        (0.72, 0.8, 0.3, 0.56),
        (0.34, 0.52, 0.74, 0.05),
    ],
    // oss, o, which is fe turned over
    &[
        (0.3, 0.0, 0.3, 1.0),
        (0.3, 0.9, 0.72, 0.68),
        (0.3, 0.66, 0.72, 0.44),
    ],
    // sol, s
    &[
        (0.68, 1.0, 0.32, 0.72),
        (0.32, 0.72, 0.68, 0.44),
        (0.68, 0.44, 0.32, 0.14),
    ],
    // tyr, t
    &[
        (0.5, 0.0, 0.5, 1.0),
        (0.5, 1.0, 0.22, 0.68),
        (0.5, 1.0, 0.78, 0.68),
    ],
];

/// How wide a cut stroke is, as a share of the carved face: the ribbon
/// round the inscription, and the runes inside it.
///
/// **Thin, and fattening it was the wrong fix.** At 0.026 a stroke was
/// half the width of the rune it belonged to, so every branch ran into
/// its own stave and consecutive runes touched: the chisel was wider than
/// the gaps. What the writing needed was to be bigger, not bolder.
///
/// **And the two are not one chisel.** They were, at `STROKE` for both,
/// and Jake read it on the stone: the band is right and the lettering is
/// heavy. That is what a real stone looks like anyway. The ribbon is the
/// outline somebody cut first and deepest, and the writing inside it is
/// finer work.
///
/// **A chisel is a whole number of texels wide.** `carving` walks a disc
/// of `ceil(thick * CARVED / 2)` along each stroke, so every width
/// between two of those rounds to the same line. The first thinner rune
/// was 0.0085 against the band's 0.0115, which is 1.09 against 1.47 and
/// both ceil to 2: the carving came out byte for byte what it was and
/// was reported as thinner off two renders at different scales. Jake
/// read the stone and said the glyphs were still too thick, which they
/// were, because nothing had moved.
///
/// So the steps are what there is to choose from, not the numbers. At
/// 256 across, the band is five texels and the writing is three.
pub const STROKE: f32 = 0.0115;
pub const RUNE_STROKE: f32 = 0.0070;

/// How finely the stone itself is cut, and how far its skin wanders at
/// each scale.
///
/// **Jake, 2026-11-05: it needs to be impressive, and the kind of
/// texturing that would take would be worth the vertices.** This is the
/// start of the last part of the trail. The lump the garden's set stones
/// are cut from is eleven round by seven up, which is right for something
/// the size of a loaf lying in gravel and is a smooth egg at two metres
/// tall: the granite picture gave it the look of rock and none of the
/// shape of one.
///
/// Twelve thousand quads for one object, which this building would not
/// spend anywhere else and spends here.
pub const STONE_ROUND: u32 = 176;
pub const STONE_STEPS: u32 = 224;
pub const KNOBBLE: f32 = 0.235;

/// How far the stone wanders from a ball at `u`, `v`.
///
/// **Five scales, each a whole number of waves.** Whole, because a wave
/// that does not come back to itself leaves a crack up the seam and a
/// tear at the poles, which is the rule `garden::wandered` already works
/// to; this one just goes finer, and the fine scales are what rock is.
pub fn knobble(seed: u32, u: f32, v: f32) -> f32 {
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

    // **Wave counts that are not multiples of each other.** Doubling
    // them, 1 2 4 8 16, lines every scale's crests up on the same
    // meridians and the stone comes out fluted. These share no factors,
    // so the scales never agree twice round.
    //
    // And not past about a quarter of the steps there are, or the finest
    // scale has two samples a wave and draws a shimmer rather than a
    // bump.
    for (waves, share) in [
        (1.0, 1.0),
        (3.0, 0.62),
        (7.0, 0.40),
        (13.0, 0.30),
        (23.0, 0.24),
        (41.0, 0.19),
        (67.0, 0.14),
    ] {
        let round = waves + (next() % 2) as f32;
        let up = waves + (next() % 3) as f32;
        let phase = (next() % 360) as f32 / 360.0 * TAU;

        out += (u * TAU * round + phase).sin() * (v * PI * up).sin() * share;
        weight += share;
    }

    // **The fine scales keep most of their weight.** Halving each one
    // against the last is how a landscape is made, and it draws a boulder
    // with gentle angles, which is what Jake called this. Real stone is
    // mostly small bumps with a shape somewhere under them.
    //
    // And the written part is taken back down to smooth, because a thin
    // line over that surface breaks up and stops being readable, which it
    // did. A runestone's face is dressed before it is cut.
    out / weight * KNOBBLE * (1.0 - 0.74 * dressed_by(u, v))
}

/// How far the face has been dressed flat at `u`, `v`: one in the middle
/// of the written part and nothing outside it.
///
/// **A rough stone and legible writing are one question.** Jake asked for
/// both in the same breath, and they pull against each other everywhere
/// except here: the shape of the stone carries on under the face and only
/// the small stuff comes off it.
pub fn dressed_by(u: f32, v: f32) -> f32 {
    // **Flat across the whole panel, and falling off outside it.** This
    // measured out from the middle of the face, so the dressing was
    // strongest at the centre and half gone at the edges. That was
    // survivable while the panel was a thin strip. Widened to a proper
    // dressed face, its sides sat where the stone is still half as
    // bumpy as it is anywhere, the bumps came through the carving, and
    // the ribbon vanished at every hour of the day: Jake's night
    // picture of a blank stone is this and not the glow.
    let across = over(1.0, (u - 0.5).abs() / face_wide(v));
    let middle = (FACE_FROM + FACE_TO) * 0.5;
    let along = over(0.5, (v - middle).abs() / (FACE_TO - FACE_FROM));
    let off = across.max(along);

    (1.0 - off * off).max(0.0)
}

/// Nought up to `edge`, one by half again past it: how far outside a
/// thing you are, for something that has to be wholly flat inside it.
fn over(edge: f32, at: f32) -> f32 {
    ((at - edge) / (edge * 0.6)).clamp(0.0, 1.0)
}

/// Where the stone's skin is at `u` round and `v` up, in its own unit.
///
/// **One account of the surface, which is the whole point.** The carving
/// is built from this too, so it lies on the rock instead of over it: it
/// was a flat slab standing proud of a lump, and you could see the plate.
/// How broad the stone is a given way up itself.
///
/// **A slab and not a column.** An egg is as narrow at the top as it is
/// at the foot, and a tall narrow lump with two round stones either side
/// of it looks like exactly what Jake said it looked like. A runestone is
/// a broad flat slab that holds its width nearly to the top and is
/// shouldered off above that.
///
/// Full width from the grass to better than two thirds up, then an arc
/// over. The foot closes to a point under the ground, where nobody sees
/// it.
pub fn girth(v: f32) -> f32 {
    // **Blunt at the crown, not pointed.** Smoothstepped off over the
    // top third it came out a cone, and a cone on a field is a haystack.
    // A stone that has stood a thousand years has a weathered top, so
    // this holds full width to near the head and then rounds over fast.
    let crown = ((0.995 - v) / 0.17).clamp(0.0, 1.0).powf(0.38);
    // and loses a little going up, the way a split block does
    let waist = 1.0 - 0.18 * (v - 0.25).max(0.0);
    let foot = (v / 0.04).clamp(0.0, 1.0).sqrt();

    crown * waist * foot
}

/// How much wider than its body the stone is at a height `v`: the
/// swelling at its foot.
///
/// **Jake: it needs to be a lot thicker at the bottom.** The first go at
/// that multiplied the whole profile by a term falling off over the
/// stone's entire height, which is the shape of a cone and read as one
/// from thirty metres. Weight low down is not a taper from top to
/// bottom; it is a body of roughly one width with a plinth swelling out
/// of the ground under it. This is the swelling, and it is gone by
/// `SWELLS_TO`.
pub const SWELLS: f32 = 1.05;
pub const SWELLS_TO: f32 = 0.62;

pub fn flare(v: f32) -> f32 {
    let low = ((SWELLS_TO - v) / SWELLS_TO).clamp(0.0, 1.0);

    1.0 + SWELLS * low * low
}

/// How much of the swelling the broad face gets.
///
/// **Less than the thin one.** The stone is a slab: 0.92 through and 1.6
/// across, and a swelling applied evenly to both keeps that ratio, so
/// the foot is a bigger slab rather than a heavier stone. Given mostly
/// to the thickness, the base reads as a block and the head still reads
/// as a face to carve.
pub const BROADENS: f32 = 0.45;

/// The stone's half-extents in metres at a height `v`, through the face
/// and across it. The shape as the eye reads it, which is the body, the
/// swelling and the two scales together and not any one of them.
pub fn half_at(v: f32) -> (f32, f32) {
    let body = girth(v) * 0.5;
    let swell = flare(v);

    (
        RUNE_THICK * body * swell,
        RUNE_WIDE * body * (1.0 + (swell - 1.0) * BROADENS),
    )
}

/// And where it meets the grass, which is what the heaped footing banks
/// against.
pub fn foot_half() -> (f32, f32) {
    half_at(RUNE_SUNK / RUNE_TALL)
}

/// Which stone this is.
///
/// **Named once because three things are the same lump.** The stone's
/// own mesh, the dressed face laid on it and the granite it is
/// textured with all take it, and a fourth now reads it to work out
/// where the carving's light stands. Four copies of a magic number is
/// three chances to carve one rock and light another.
pub const STONE_SEED: u32 = 0x51A7;

pub fn stone_point(seed: u32, u: f32, v: f32) -> Vec3 {
    use std::f32::consts::TAU;

    // the face looks along +x at `u` of a half, which keeps the seam round
    // the back where nothing is written
    let round = -(u - 0.5) * TAU;
    let out = (0.5 + knobble(seed, u, v)) * girth(v);
    let lean = crate::garden::tip(seed, v);
    let swell = flare(v);

    vec3(
        round.cos() * out * swell + lean.x,
        v - 0.5,
        round.sin() * out * (1.0 + (swell - 1.0) * BROADENS) + lean.y,
    )
}

/// The stone.
pub fn stone_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    crate::garden::faceted(blitzkit::mesh::MeshData::surface(
        STONE_ROUND,
        STONE_STEPS,
        |u, v| stone_point(seed, u, v),
    ))
}

/// How much of the stone the carved face takes: half its width in `u`,
/// and the two `v` it runs between.
/// **A dressed face, with the ribbon a narrow thing down the middle of
/// it.** The band used to be drawn at the edges of this, which made the
/// frame three times wider than the seven runes it framed: a chain hung
/// on a hoarding. Seven runes stacked down a metre and a fifth cannot be
/// made much bigger than a hand, so what had to change was the frame,
/// not the lettering. The panel is wider than it was and the ribbon
/// hugs the text, leaving plain dressed stone either side of it, which
/// is what the carved stones actually look like.
pub const FACE_WIDE: f32 = 0.105;
pub const FACE_FROM: f32 = 0.52;
pub const FACE_TO: f32 = 0.86;
/// And how far the carving stands off the skin it is laid on.
/// **Proud enough to clear what is left of the stone's grain.** A
/// hundredth was the number while the panel sat in the flattest part of
/// the face. It is a dressed panel standing off a rough stone, and a
/// real one stands off it by more than a millimetre.
pub const FACE_PROUD: f32 = 0.03;

/// How much of the way round the stone the dressed face takes, at a
/// height `v`.
///
/// **Widening as the stone narrows, so the panel does not keystone.**
/// `FACE_WIDE` is a share of the way round, and a share of the way round
/// a tapering stone is a narrowing strip: once the foot was flared the
/// band's bottom row was twice the width of its top, and the name read
/// as if seen from below. Held to a constant arc instead, by giving back
/// exactly what the taper takes, the panel is a straight-sided board
/// with the stone falling away behind it.
pub fn face_wide(v: f32) -> f32 {
    let middle = (FACE_FROM + FACE_TO) * 0.5;

    FACE_WIDE * girth(middle) / girth(v).max(0.05)
}

/// The carved face: the stone's own surface over the written part of it,
/// lifted off itself by a hair.
///
/// **Built from `stone_point`, so every bump under it is the bump the
/// stone has.** A quad laid across a rock is a plate stuck on a rock, and
/// that is what Jake saw: the panel's own edge was visible against the
/// lump. This one is the rock.
pub fn carved_mesh(seed: u32) -> blitzkit::mesh::MeshData {
    use std::f32::consts::TAU;

    let mut mesh = blitzkit::mesh::MeshData::surface(56, 72, |s, t| {
        // down the stone as the picture goes down, because the picture's
        // row nought is its top and `v` nought is this lump's foot.
        // Taken the other way the band stood on its head and the name
        // read along the crown.
        let v = FACE_TO - t * (FACE_TO - FACE_FROM);
        let u = 0.5 + (s - 0.5) * face_wide(v) * 2.0;
        let round = -(u - 0.5) * TAU;
        let at = stone_point(seed, u, v);

        at + vec3(round.cos(), 0.0, round.sin()) * FACE_PROUD
    });
    mesh.compute_normals();

    mesh
}

/// One stroke of the carving: where it runs in the face's own square,
/// nought to one, and how wide the chisel was.
///
/// **The chisel travels with the stroke.** The band and the runes are cut
/// at different widths, and the only thing that says which a stroke is
/// is what it is. Read off the front of the list instead, the first four
/// being the band is a fact in two places.
pub type Cut = ((f32, f32), (f32, f32), f32);

/// Every stroke of the carving, in the face's own square, nought to one.
///
/// **One account, because the stone is cut and not printed.** Jake,
/// 2026-11-05: there could be geometrical texture on which the glyphs are
/// laid, so they do not look so flat. A picture on a rock is a decal
/// however it is lit: what makes a carving read is that its edges take the
/// light differently from the face round them, and that wants geometry.
///
/// So this is the lines, once, and both the picture and the cut bars are
/// stood along them.
/// `room` is how much of the face to clear at the foot, which the whole
/// column rises by.
///
/// **Nought everywhere, and kept because it was earned.** Spec 0118 cut
/// what the building is still holding into this face and the serpent
/// pulled its tail up to make room: the whole column and not the tail
/// alone, the uprights running to 0.065 with the lowest rune's foot at
/// 0.085, so a tail lifted on its own leaves runes hanging outside the
/// ribbon they are written in. The line moved off this panel onto its own
/// band of stone below, that panel being 0.6 metres wide and a sentence
/// needing more, so nothing asks for room now. The parameter stays
/// because the next thing to want room will want it the same way.
pub fn strokes(room: f32) -> Vec<Cut> {
    // **The ribbon's own numbers, not the runes'.** Its top used to be
    // `far`, which was also its width, and the two agreed only because
    // the band happened to be as wide as it was tall. Narrowed to the
    // lettering, `far` fell to 0.615 and took the top down with it: the
    // column ran out of the bottom of the picture and three of the
    // seven runes were drawn off the stone.
    let (near, far) = (0.385, 0.615);
    let (foot, shoulder, apex) = (0.065 + room, 0.885 + room, 0.945 + room);
    // **Each stroke carries its own chisel.** The band and the runes are
    // cut at different widths and the only thing that says which is which
    // is what it is, so it is said here rather than counted off the front
    // of the list by whoever draws it.
    let mut out = vec![
        // the band, round the face and open at the foot the way a
        // serpent's body leaves its own tail
        ((near, foot), (near, shoulder), STROKE),
        ((near, shoulder), (0.5, apex), STROKE),
        ((0.5, apex), (far, shoulder), STROKE),
        ((far, shoulder), (far, foot), STROKE),
    ];

    // and the runes down the middle of it, reading from the top. Taller
    // than wide, and the strokes run from 0.22 to 0.78 inside their own
    // square, so the width factor is near one to get a rune half as wide
    // as it is high.
    // **Drawn squat, because the face they land on is not square.** The
    // picture is a square and the patch it is laid on is about twice as
    // tall as it is wide, so anything drawn square comes out stretched
    // into a smear: the column of runes merged into one wiggling line and
    // Jake could not read a letter of it.
    //
    // So a rune is written about twice as wide as it is high here, to
    // arrive about twice as high as it is wide out there. The strokes run
    // from 0.22 to 0.78 inside their own square, which is in the factor.
    //
    // **And filling the ribbon.** At 2.05 against the old wide band the
    // column used a fifth of it. The ribbon moved rather than the
    // runes; this is the width that fills the ribbon and still arrives
    // about twice as high as it is wide out on the stone.
    let tall = 0.0778;
    let wide = tall * 1.3;
    let gap = 0.035;
    let top = 0.875 + room;

    for (n, lines) in RUNES.iter().enumerate() {
        let foot = top - (n as f32 + 1.0) * (tall + gap);

        for (x0, y0, x1, y1) in lines.iter() {
            out.push((
                (0.5 + (x0 - 0.5) * wide, foot + y0 * tall),
                (0.5 + (x1 - 0.5) * wide, foot + y1 * tall),
                RUNE_STROKE,
            ));
        }
    }

    out
}

/// The carved face of the stone: a band round the edge with the runes of
/// the name standing in it.
///
/// **The band is what says runestone more than the runes do.** An Uppland
/// stone is an inscription inside a looping ribbon that runs round the
/// face, and the eye reads that outline before it reads a single
/// character. Without it this is strokes on a rock.
///
/// Cut away rather than painted on: the alpha is nought everywhere the
/// chisel did not go, so the stone shows between the strokes and the
/// engine's cutout throws the rest away.
/// Cuts a line of letters into a face that is already being carved: what
/// it says, how tall its capitals are as a share of the face, and how far
/// its foot is up from the bottom.
///
/// **One account of compositing text, because there are two lines now.**
/// Spec 0118 put what the building is still holding under the name, and
/// the name's own block was written inline: a second copy of it would be
/// two ways of laying type on one stone, which is the fault this project
/// keeps finding in a new costume.
fn cut_in(pixels: &mut [u8], wide: u32, high: u32, says: &str, tall: f32, foot: f32, stretch: f32) {
    let said = blitzkit::text::stencilled(says, RUNE_TEXELS);
    let (was_wide, was_tall) = (said.width() as f32, said.height() as f32);
    // **Sized by its height, not its width.** It was laid out to a
    // fixed share of the picture across, with the height following from
    // the aspect, which means the fewer letters there are the taller
    // they get. The marker came off when Jake signed the copy, the
    // string went from twenty one characters to seven, and the block
    // trebled in height and ran up into the rune ribbon. A cap height
    // is the thing that should not move when the words change.
    // **Drawn wider than it should be, to arrive the right shape.** The
    // patch this is laid on is about twice as tall as it is wide, so a
    // square picture is squeezed by two across and every letter with it:
    // the O in the name lost its bowl until its two uprights merged and
    // Jake read it as an F. The runes have compensated for this since they
    // went in, their own note saying a rune is written twice as wide here
    // to arrive twice as high as it is wide out there; the Latin never did.
    let want = (
        high as f32 * tall * stretch * was_wide / was_tall,
        high as f32 * tall,
    );
    // **And taken down when it is too wide for the face.** A cap height
    // that does not move is right for a name of one word and wrong for a
    // sentence: spec 0118's lines run to sixty characters, and a long one
    // set at the name's own height would run off both edges of the stone.
    let room = wide as f32 * CUT_WIDE;
    let shrink = (room / want.0).min(1.0);
    let want = (want.0 * shrink, want.1 * shrink);
    let (at_x, at_y) = ((wide as f32 - want.0) * 0.5, high as f32 * foot);

    for down in 0..want.1 as u32 {
        for across in 0..want.0 as u32 {
            let from = (
                (across as f32 / want.0 * was_wide) as u32,
                (down as f32 / want.1 * was_tall) as u32,
            );
            let took = ((from.1.min(said.height() - 1) * said.width()
                + from.0.min(said.width() - 1))
                * 4) as usize;

            // **How much of a letter, not whether there is one.** This
            // took anything over a half and wrote it solid, which throws
            // away the font's own antialiasing and leaves the name as
            // blocky as the strokes were.
            let cover = said.levels[0].pixels[took + 3];

            if cover == 0 {
                continue;
            }

            // the picture's row nought is its top and so is the text's,
            // so the block is placed by its top row and read forwards.
            // Walking the destination upwards instead turned every
            // letter over.
            let (to_x, to_y) = (
                at_x as u32 + across,
                high.saturating_sub(at_y as u32 + want.1 as u32) + down,
            );
            let at = ((to_y.min(high - 1) * wide + to_x.min(wide - 1)) * 4) as usize;

            for c in 0..3 {
                pixels[at + c] = 255;
            }
            pixels[at + 3] = pixels[at + 3].max(cover);
        }
    }
}

/// How much of the face across a cut line may use.
pub const CUT_WIDE: f32 = 0.92;

/// How much taller than wide the dressed panel is, which is how much a
/// square picture laid on it squeezes what is drawn.
///
/// Two, which is the same observation `strokes` records about the runes:
/// the patch is about twice as tall as it is wide. Named here because two
/// things now have to undo it.
pub const FACE_SQUEEZE: f32 = 2.0;

/// Where the held line's own band of stone runs, and how far round the
/// stone it takes.
///
/// **Its own patch of rock, under the dressed panel rather than on it.**
/// The line was cut into the panel with the name, which is 1.22 metres
/// tall and 0.6 wide: a square picture squeezed onto that halves every
/// letter across, so forty five characters came out 3.7 centimetres tall
/// and 1.1 wide and Jake could not read them from more than a few paces.
/// Width is what binds, not height, and the panel had none to give.
///
/// This band is wider than the panel and short, and its picture is cut to
/// the same shape, so the letters arrive the shape they were drawn. It is
/// built from `stone_point` like the panel above it, so it is the rock
/// rather than a plate on the rock, which is what spec 0054 spent a whole
/// change learning.
///
/// Below the panel and clear of it, reading as something added to the
/// stone rather than part of its making.
/// The ledger stone at the runestone's foot: how far out from its middle
/// it lies, how wide it is across the approach, how far it runs away from
/// you, and how far it is tipped up to face somebody standing at it.
///
/// **Flat, because the stone is not.** Spec 0118 cut the held line into
/// the lump itself and then into a band round it, and both failed the same
/// way: to be big enough for a sentence the line has to run a fifth of the
/// way round, and that far round the rock is turning away, so the line
/// bends at both ends and the letters skew with the surface. Narrow it
/// until it stays on the flat front and it is back to the panel's width.
/// Jake, 2026-11-18, looking at the band: impossible to read. Then, asked
/// where it should go: somewhere other than the stone, but still part of
/// it.
///
/// A ledger laid in the footing is that. It is a real thing to find at the
/// foot of a raised stone, it is as wide as the heap will take with no
/// curve anywhere on it, and the line gets half as many characters per
/// metre again as the band could give it.
///
/// Tipped up rather than laid flat, because a slab read from standing
/// height at a pace away is seen at forty degrees and a tilt buys most of
/// that back.
pub const SLAB_OUT: f32 = 1.45;
/// **Widened to 2.1 for spec 0119 and put straight back, then widened
/// again with the bank under it.** Width is what decides how much a row
/// can say, so every try at making this readable has come back to it.
/// The first one moved this number alone: the arithmetic said the
/// footing would take 2.1, since at `SLAB_OUT` out from the middle a
/// heap of `RUBBLE_OUT` ran 1.8 either way, and the picture said
/// otherwise at once. A mound falls away from its middle, so what the
/// rim can hold is not what the slope can carry, and the slab stood out
/// past the rubble on both sides and read as a black board laid on the
/// grass, which is the exact thing `slab_at` was written to avoid.
///
/// So the bank went with it this time. Jake, 2026-12-23: *the stone
/// slab could be bigger, it's a little small to read.* Spec 0342. The
/// corners of this one sit a hand inside the bank's narrowest rim and
/// `tests::the_ledger_lies_within_the_bank` is what says so, which is
/// the check the first try did not leave behind.
pub const SLAB_WIDE: f32 = 2.2;
/// And how far it runs away from you, which is how many rows of writing
/// the face has room for. Spec 0342 broke the long lines over two rows
/// each, so this is no longer a face with a quarter of its length used.
pub const SLAB_LONG: f32 = 1.15;
/// **Propped rather than laid.** At a quarter turn it was near enough
/// flat, and a face turned up at a noon sun takes the full of it: at an
/// albedo of 0.25 it still came out paler than the heap beside it at
/// 0.70, because the heap's slopes are turned away from the light. Stood
/// up it takes less sun and faces the reader at once, and a slab propped
/// against the foot of a raised stone is a thing that happens.
pub const SLAB_TIPS: f32 = 0.78;

/// How far the inscription stands off the slab it is cut into.
///
/// **Two faces in one plane is the fault this building has found eight
/// times**, and a flat slab with a flat inscription on it is the easiest
/// way yet to make a ninth. The same answer `FACE_PROUD` gives on the
/// lump above: the words stand off the stone.
pub const SLAB_PROUD: f32 = 0.004;

/// How thick the ledger is.
///
/// **Because a slab with no sides is a smooth patch.** Laid as one face
/// it was the same granite as the heap with no edge anywhere on it, so
/// what you saw was words lying on the ground rather than words on a
/// stone. A hand's thickness gives it four sides and a shadow under its
/// lower edge, which is the whole of what says there is a stone there.
pub const SLAB_THICK: f32 = 0.11;

/// The ledger as a box: where its middle sits, how far it is tipped, and
/// how big it is.
///
/// **A box and not a mesh of its own.** It is a cuboid, the building has
/// a cube, and a sixth mesh of six quads would be six quads nobody needs.
/// What it cannot be is the inscription as well, a cube's texture running
/// nought to one on every face it has.
pub fn slab_box() -> (Vec3, f32, Vec3) {
    let (top, lean) = slab_at();
    let up = vec3(-lean.sin(), lean.cos(), 0.0);

    (
        top - up * SLAB_THICK * 0.5,
        lean,
        vec3(SLAB_LONG, SLAB_THICK, SLAB_WIDE),
    )
}

/// How wide its picture is, and how tall, which is that slab's own shape.
///
/// **Its own shape and not near it.** `said_mesh` lays this on the slab
/// corner to corner, so a picture of another aspect stretches every
/// letter: that is what `cut_in`'s `stretch` undoes for the panel above,
/// and what this avoids by matching. Held by
/// `tests::the_ledgers_picture_is_the_slabs_own_shape`.
///
/// **Eight hundred pixels a metre**, which puts a row of letters at
/// about twenty nine and costs 6.5 megabytes rewritten five times in a
/// run. It was 1024 on a stone a third the size: the same picture
/// across a slab this wide would be 2.2 by 1.2 thousand and ten
/// megabytes, for letters nobody can see the steps on at either count.
/// Thirteen pixels is where the steps start to show, which spec 0119
/// measured.
pub const SAID_ACROSS: u32 = 1760;
pub const SAID_DOWN: u32 = 920;

/// The ledger stone, as the face you read.
///
/// Built flat and then tipped, and set into the heap rather than resting
/// on it: a slab lying on a mound is a slab lying on a mound, which is
/// what `rubble`'s own note says about pebbles on grass.
/// **In metres about the stone's foot, like `mound_mesh`.** The panel and
/// the band were both built in the stone's own unit space and drawn
/// scaled by `size`; this is not, so it takes the transform the mound
/// takes rather than the one the carving takes.
pub fn said_mesh(proud: f32) -> blitzkit::mesh::MeshData {
    let (at, lean) = slab_at();
    let up = vec3(-lean.sin(), lean.cos(), 0.0) * proud;
    let mut mesh = blitzkit::mesh::MeshData::surface(2, 2, |s, t| {
        // **Both the way round they are, and neither by guess.** You read
        // this standing east of the stone looking west, so screen right is
        // `-z` and the picture's own row nought is its top, which has to
        // land at the far edge. Written the other way the line came out
        // turned through half a circle, which is the one thing a flat slab
        // can get wrong.
        let across = (0.5 - s) * SLAB_WIDE;
        let along = (t - 0.5) * SLAB_LONG;

        at + up + vec3(along * lean.cos(), along * lean.sin(), across)
    });
    mesh.compute_normals();

    mesh
}

/// Where the middle of the ledger sits, in the runestone's own terms, and
/// how far it is tipped.
///
/// **Measured off the heap and not guessed.** `mound_high` says how high
/// the footing stands a share of the way out, so the slab lies on the heap
/// wherever the heap happens to be rather than at a number that goes stale
/// the first time `RUBBLE_UP` moves.
pub fn slab_at() -> (Vec3, f32) {
    let share = SLAB_OUT / RUBBLE_OUT;
    // its near edge rather than its middle, the heap falling away as it
    // goes out: a slab set by its middle digs its far edge in
    let on = mound_high(share - SLAB_LONG * 0.5 / RUBBLE_OUT);

    (vec3(SLAB_OUT, on, 0.0), -SLAB_TIPS)
}

/// And what is cut into it, or nothing once every room has answered.
pub fn said_cut(lines: &[&str]) -> blitzkit::texture::TextureData {
    let mut pixels = vec![0u8; (SAID_ACROSS * SAID_DOWN * 4) as usize];
    let tall = ledger_tall();

    for (entry, line) in lines.iter().take(entries()).enumerate() {
        let rows = wrapped(line, tall);
        // a line that takes one row sits halfway down its slot, so what
        // is over it and what is under it match
        let from = (SLOT_ROWS as f32 - rows.len() as f32) * 0.5;

        for (row, says) in rows.iter().enumerate() {
            // **No stretch here**, the picture already being cut to the
            // slab's own shape rather than square.
            cut_in(
                &mut pixels,
                SAID_ACROSS,
                SAID_DOWN,
                says,
                tall,
                ledger_foot(entry, from + row as f32, tall),
                1.0,
            );
        }
    }

    blitzkit::texture::TextureData::from_pixels(SAID_ACROSS, SAID_DOWN, pixels)
}

/// How many entries the ledger has, which is how many it can ever show.
///
/// **Five, and it cannot be six.** An entry is filled by a question
/// answered and the last one by the question still held, so a trail with
/// four given has four done and one held, and a finished trail has five
/// done and nothing held. The count never passes the number of
/// questions. Held by `tests::the_ledger_never_wants_more_rows_than_it_has`.
///
/// **A function, `Asked::every` not being one you can call in a
/// constant.** Which is the right way round anyway: a sixth question
/// gives the stone a sixth entry with nothing here touched.
pub fn entries() -> usize {
    Asked::every().len()
}

/// How many rows of writing one entry may take.
///
/// **Because a sentence is longer than a stone is wide.** Every line
/// here is a whole sentence and the shortest of them runs forty
/// characters, so a ledger of one row an entry is a ledger whose letters
/// are set by the longest sentence anybody ever writes into it: spec
/// 0119 did that, and when the copy for the sun grew from 85 characters
/// to 126 every row on the stone came down with it, to thirteen
/// millimetres. Jake, 2026-12-23, standing at it: *the stone slab could
/// be bigger, it's a little small to read.*
///
/// Two rows an entry buys back most of what one row gave away, the
/// binding line being half as long. Three would buy more and cost more
/// than it buys: fifteen rows of writing do not fit the face at any size
/// worth reading, the stone running out downwards before the sentence
/// runs out sideways.
///
/// **A slot and not a count of what is there.** Every entry is given the
/// room for two whether it takes two or one, so an entry already written
/// stays where it was when the one above it filled in. A line that takes
/// one row sits in the middle of its slot.
pub const SLOT_ROWS: usize = 2;

/// How far apart two entries sit, and how far apart the two rows of one
/// entry, both baseline to baseline and as shares of a cap height.
///
/// Set by eye against a ledger rather than a page: wider between entries
/// than a paragraph's leading, because these are entries and not prose,
/// and tight within one, because the two rows are one sentence and have
/// to read as one.
pub const LEDGER_PITCH: f32 = 2.2;
pub const LEDGER_LEADS: f32 = 1.35;

/// How tall a row of letters stands on the ledger, in metres, from
/// the top of its capitals to the foot of its descenders.
///
/// **A size the stone keeps, with the lines broken to fit it.** The
/// other way round is what spec 0119 built: a cap height worked out from
/// the longest line the stone could ever say, so that editing one
/// sentence resized all five. That is a silent change to something
/// nobody was editing, and it happened: the writing was 2.25 centimetres
/// in November and 1.33 by December, with nothing between the two but
/// copy Jake signed.
///
/// Now the number is here and a line that will not fit at it is broken
/// over the entry's second row. A line that will not fit in two rows
/// fails the gate, which is a sentence somebody has to shorten or a
/// stone somebody has to widen, said out loud rather than paid for in
/// letter size. Held by `tests::no_entry_wants_more_rows_than_its_slot`
/// and `tests::a_capital_on_the_ledger_is_the_size_it_says`.
pub const LEDGER_TYPE: f32 = 0.036;

/// The cap height every row of the ledger is cut at, as a share of the
/// picture's height, which is the unit `cut_in` wants.
fn ledger_tall() -> f32 {
    LEDGER_TYPE / SLAB_LONG
}

/// Whether a line fits across the face at `tall` without `cut_in` having
/// to take it down.
fn fits_whole(says: &str, tall: f32) -> bool {
    fits_in(SAID_ACROSS, SAID_DOWN, says, tall, 1.0) >= tall * 0.999
}

/// A line broken into the rows it takes to fit the face at `tall`.
///
/// **As few rows as it takes and then as evenly as they will go.** Words
/// packed in until the next one will not fit is the fewest rows, and it
/// is also a long row and a short one, which on a block of centred type
/// reads as a mistake. So the row count comes from packing and the break
/// comes from splitting the line about evenly into that many, with the
/// packed version kept if an even split will not fit.
fn wrapped(line: &str, tall: f32) -> Vec<String> {
    let packed = packed_into(line, tall);
    let even = evenly_into(line, packed.len());

    if even.iter().all(|row| fits_whole(row, tall)) {
        even
    } else {
        packed
    }
}

/// The fewest rows `line` takes at `tall`: words in until one will not
/// go. A word too long for a row of its own is left to `cut_in`, which
/// takes anything it is handed down to fit.
fn packed_into(line: &str, tall: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut row = String::new();

    for word in line.split_whitespace() {
        let longer = if row.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", row, word)
        };

        if row.is_empty() || fits_whole(&longer, tall) {
            row = longer;
        } else {
            out.push(std::mem::replace(&mut row, word.to_string()));
        }
    }

    out.push(row);

    out
}

/// `line` split into `rows` rows of about the same length, on the word
/// boundaries nearest the even places.
fn evenly_into(line: &str, rows: usize) -> Vec<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let whole: usize = words.iter().map(|word| word.len() + 1).sum();
    let want = whole as f32 / rows.max(1) as f32;
    let mut out: Vec<String> = Vec::new();
    let mut row = String::new();

    for word in words {
        let left = rows - out.len();

        if !row.is_empty() && left > 1 && (row.len() + word.len() / 2) as f32 >= want {
            out.push(std::mem::take(&mut row));
        }

        if row.is_empty() {
            row = word.to_string();
        } else {
            row = format!("{} {}", row, word);
        }
    }

    out.push(row);

    out
}

/// Where the foot of row `row` of entry `entry` sits, counting both from
/// the top. The row is a float so that a one-row entry can sit halfway
/// down its slot.
///
/// **Laid out for all five however many are on it.** A block that was
/// centred on what it holds would move every entry down the stone each
/// time one was added, and an entry already written is the one thing on
/// a ledger that does not move.
fn ledger_foot(entry: usize, row: f32, tall: f32) -> f32 {
    let entries = entries();
    let inside = (SLOT_ROWS - 1) as f32 * LEDGER_LEADS * tall;
    let step = inside + LEDGER_PITCH * tall;
    let block = (entries - 1) as f32 * step + inside + tall;
    let shows = ledger_shows();
    let bottom = (1.0 - shows) + (shows - block) * 0.5;

    bottom
        + (entries - 1 - entry.min(entries - 1)) as f32 * step
        + ((SLOT_ROWS - 1) as f32 - row) * LEDGER_LEADS * tall
}

/// How much of the ledger's face you can actually read, as a share of its
/// length counted from the far edge.
///
/// **Because the slab is set into the heap and the near end of it is
/// inside.** The picture is laid corner to corner, so a block centred on
/// the picture is not centred on what shows: Jake, 2026-12-17, *lots of
/// space above the text and very little below it*. The bottom row of five
/// sat in the rubble and the whole block rode low, which on a fresh trail
/// put the last line on the edge of the stone.
///
/// Read off `mound_high`, which is what the heap is drawn to, rather than
/// guessed at: the slab lies where the heap puts it and this moves with
/// it.
fn ledger_shows() -> f32 {
    let (at, lean) = slab_at();
    let up = vec3(-lean.sin(), lean.cos(), 0.0) * SLAB_PROUD;
    let face = |t: f32| {
        let along = (t - 0.5) * SLAB_LONG;

        (at.x + along * lean.cos(), at.y + up.y + along * lean.sin())
    };

    // where the face goes under the heap, walked in from the far edge
    const STEPS: u32 = 200;
    let mut under = 1.0;

    for step in 0..=STEPS {
        let t = step as f32 / STEPS as f32;
        let (x, high) = face(t);

        if mound_high(x / RUBBLE_OUT) > high {
            under = t;
            break;
        }
    }

    (under - LEDGER_CLEARS).clamp(0.2, 1.0)
}

/// How far clear of the heap the last line stays, as a share of the
/// ledger's length.
///
/// **A lump is not the mound it sits on.** `mound_high` is the heap's
/// surface and the rubble on it stands proud of that by as much again, so
/// a row set right at the crossing is read through gravel. Set by eye off
/// a render from the stone, which is where the game opens.
const LEDGER_CLEARS: f32 = 0.16;

/// What a line would have to come down to, to fit `CUT_WIDE` of the face
/// at `tall`.
///
/// **The same arithmetic `cut_in` does to shrink one**, asked ahead of
/// time so that a block of lines can all be cut at the smallest of them.
/// Written here rather than taken out of `cut_in`, because that one has to
/// shrink whatever it is handed whether or not anybody asked first: the
/// name on the panel above has nothing to be sized against.
fn fits_in(wide: u32, high: u32, says: &str, tall: f32, stretch: f32) -> f32 {
    let said = blitzkit::text::stencilled(says, RUNE_TEXELS);
    let want = high as f32 * tall * stretch * said.width() as f32 / said.height() as f32;
    let room = wide as f32 * CUT_WIDE;

    tall * (room / want).min(1.0)
}

/// Every line the ledger shows: what has been answered, in the order it
/// was, and then the one still held. Spec 0119.
///
/// **Done first and held last, which is a ledger and not a list.** Spec
/// 0036 forbids a list of what is left and spec 0118 answered that with
/// one held line at a time; that rule is untouched here, there still being
/// exactly one. What is added is the other half, which is not a list of
/// what is left but a record of what happened, and spec 0020's worn lane
/// in the carpet is the same thing one room along.
///
/// Nothing held once every question has been given, per spec 0118, and
/// then the stone is five entries and no question.
pub fn ledger(trail: &Trail) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = trail
        .given()
        .iter()
        .map(|one| crate::says::given(*one))
        .collect();

    out.extend(held_line(trail));

    out
}

pub fn carving() -> blitzkit::texture::TextureData {
    let n = CARVED;
    let mut pixels = vec![0u8; (n * n * 4) as usize];

    // **How much of a texel the chisel covered, not whether it touched
    // it.** The alpha was nought or 255, so every edge was a pixel step
    // and a stroke running at any angle but a right one came out as a
    // staircase. Jake read the stone and said the blockiness was
    // distracting. The carved face is drawn in the blended pass, per
    // `aim::RUNE_GLAZE`, so a texel can be part covered and say so.
    //
    // The most of what is already there, because strokes meet: two
    // overlapping at a corner must take the deeper cut rather than
    // adding up to a bright spot at the joint.
    let mut ink = |at_x: i32, at_y: i32, cover: f32| {
        if at_x < 0 || at_x >= n as i32 || at_y < 0 || at_y >= n as i32 {
            return;
        }

        let at = ((at_y as u32 * n + at_x as u32) * 4) as usize;
        let now = (cover.clamp(0.0, 1.0) * 255.0).round() as u8;

        if now <= pixels[at + 3] {
            return;
        }

        for c in 0..3 {
            pixels[at + c] = 255;
        }
        pixels[at + 3] = now;
    };

    // **Measured from the line rather than stamped along it.** This
    // walked a disc of `ceil(thick * n / 2)` texels along the stroke,
    // which quantised every width to a whole number: 0.0085 and 0.0115
    // were the same line, so splitting the chisel in two changed nothing
    // and was reported as done. A width is a distance now and any value
    // of it means something.
    let mut line = |from: (f32, f32), to: (f32, f32), thick: f32| {
        let across = n as f32;
        let (ax, ay) = (from.0 * across, (1.0 - from.1) * across);
        let (bx, by) = (to.0 * across, (1.0 - to.1) * across);
        let half = thick * across * 0.5;
        let pad = half + 1.5;
        let (dx, dy) = (bx - ax, by - ay);
        let along = (dx * dx + dy * dy).max(1e-6);

        for at_y in (ay.min(by) - pad).floor() as i32..=(ay.max(by) + pad).ceil() as i32 {
            for at_x in (ax.min(bx) - pad).floor() as i32..=(ax.max(bx) + pad).ceil() as i32 {
                // the middle of the texel, against the nearest point of
                // the segment: a stroke has ends and a distance to an
                // endless line rounds its corners off into the stone
                let (mid_x, mid_y) = (at_x as f32 + 0.5, at_y as f32 + 0.5);
                let on = (((mid_x - ax) * dx + (mid_y - ay) * dy) / along).clamp(0.0, 1.0);
                let off = (mid_x - (ax + dx * on)).hypot(mid_y - (ay + dy * on));

                ink(at_x, at_y, half + 0.5 - off);
            }
        }
    };

    // the band, round the face and open at the foot the way a serpent's
    // body leaves its own tail
    for (from, to, thick) in strokes(0.0) {
        line(from, to, thick);
    }

    // and the name in letters along the foot, composited into the same
    // picture rather than hung on a second quad. **One carved face.** A
    // separate plate for the Latin is the plate this whole change is
    // getting rid of.
    // **The ribbon is haloed and the name is not, and the order here is
    // the whole of how.** `HALO_OUT` throws twenty four texels of glow
    // round every cut, which is what the runes want: nothing their
    // strokes enclose is small. The name's capitals are `LATIN_TALL` of
    // the picture, so the hole inside an O is about six texels with
    // strokes haloing inward from all four sides, and twenty four beats
    // six: the counter floods and the O reads as an F. Jake saw that and
    // I twice told him it was fixed.
    //
    // Cut after the halo rather than before it, so the name keeps its
    // holes. What it gives up is a glow skirt of its own, which it can
    // afford: it is the one thing on this face that is letters, and
    // letters are read rather than looked at.
    halo(&mut pixels, n);

    cut_in(
        &mut pixels,
        n,
        n,
        SAYS,
        LATIN_TALL,
        LATIN_FOOT,
        FACE_SQUEEZE,
    );

    blitzkit::texture::TextureData::from_pixels(n, n, pixels)
}

/// How far the halo reaches round a cut, in texels, and how strongly.
pub const HALO_OUT: i32 = 24;
pub const HALO: f32 = 0.50;

/// Spreads a soft skirt of the same colour round everything already cut,
/// in the picture's own alpha.
///
/// **Because this engine has no bloom.** A colour past one is a thing
/// lit with nothing lighting it, and that is all it is: it does not
/// bleed into the pixels round it. So turning the carving up for the
/// night only made a brighter mark, and adding white to it only made a
/// paler one. Jake's two night pictures are those two answers.
///
/// What a glow actually is on screen is the thing plus light around the
/// thing, and here the cheapest place to put the light around it is in
/// the same picture: the glyph at full alpha, and a soft skirt at part
/// alpha spreading off it in the ember's own colour. One texture, one
/// draw, and it is the glyph's own shape rather than a disc behind it.
///
/// The skirt goes under the cut and never over it: a glyph whose own
/// edge has been softened is a blurry glyph, and legibility is the one
/// thing this carving has cost the most rounds.
fn halo(pixels: &mut [u8], n: u32) {
    // **How far the nearest cut is, rather than a search round every
    // texel.** This read a disc of `HALO_OUT` either way at every one of
    // them, which is n squared times the kernel: fine at 256 across with
    // a reach of 4, and eleven hundred million operations at 1024 with a
    // reach of 16. The skirt only ever depended on the distance to the
    // nearest cut, so that is what is worked out, in two passes over the
    // picture and no kernel at all.
    //
    // Chamfered rather than exact: a step to a neighbour counts one and a
    // step to a corner counts the diagonal, which is within a few per
    // cent of the true distance and is a soft glow.
    let far = (n * n) as f32;
    let mut off: Vec<f32> = (0..(n * n) as usize)
        .map(|i| if pixels[i * 4 + 3] > 0 { 0.0 } else { far })
        .collect();
    let corner = std::f32::consts::SQRT_2;

    // down and to the right, then back up and to the left
    for down in 0..n as i32 {
        for across in 0..n as i32 {
            let at = (down * n as i32 + across) as usize;

            for (dx, dy, step) in [
                (-1, 0, 1.0),
                (0, -1, 1.0),
                (-1, -1, corner),
                (1, -1, corner),
            ] {
                let (sx, sy) = (across + dx, down + dy);

                if sx < 0 || sy < 0 || sx >= n as i32 || sy >= n as i32 {
                    continue;
                }

                off[at] = off[at].min(off[(sy * n as i32 + sx) as usize] + step);
            }
        }
    }

    for down in (0..n as i32).rev() {
        for across in (0..n as i32).rev() {
            let at = (down * n as i32 + across) as usize;

            for (dx, dy, step) in [(1, 0, 1.0), (0, 1, 1.0), (1, 1, corner), (-1, 1, corner)] {
                let (sx, sy) = (across + dx, down + dy);

                if sx < 0 || sy < 0 || sx >= n as i32 || sy >= n as i32 {
                    continue;
                }

                off[at] = off[at].min(off[(sy * n as i32 + sx) as usize] + step);
            }
        }
    }

    let reach = HALO_OUT as f32;
    let ember = crate::aim::RUNE_EMBER;

    for i in 0..(n * n) as usize {
        let near = 1.0 - (off[i] * off[i]) / (reach * reach);

        if near <= 0.0 {
            continue;
        }

        // **Laid under what is already cut rather than beside it.** The
        // skirt used to skip any texel that had alpha at all, and a cut
        // with a soft edge has alpha at all: the outermost texel of every
        // stroke sat at a fifth of a chisel with no skirt beneath it, so
        // between each glyph and its glow ran a ring of nearly nothing,
        // one texel wide and following every jag of the rasteriser.
        // Composited instead, the cut over the skirt, which is the
        // arithmetic the engine would do if they were two draws.
        //
        // One of the two things wrong with the edge, not the whole of
        // it. The other was the engine throwing away every alpha under
        // its cutout, which is spec 0047 amended the same day, and
        // which of the two Jake's picture was showing has not been
        // taken apart.
        let cut = pixels[i * 4 + 3] as f32 / 255.0;
        let skirt = near * near * HALO * (1.0 - cut);
        let both = cut + skirt;

        for (c, tint) in ember.to_array().iter().copied().enumerate() {
            // white where the chisel went and the ember's own colour
            // where the glow spreads, per `aim::RUNE_EMBER`: the canvas
            // clips at one, so a glow that is hot in the middle and
            // amber at the edge has to say so in the picture.
            pixels[i * 4 + c] = (255.0 * (cut + tint * skirt) / both).round() as u8;
        }

        pixels[i * 4 + 3] = (255.0 * both).round() as u8;
    }
}

/// How tall the lettering is asked of the font.
///
/// **The size it is going to be drawn at.** It was a flat sixty four
/// texels, laid into a block of forty seven, so the name was point
/// sampled down by a third before anything else happened to it and
/// came out of that as blocky as the strokes were. A font that is
/// asked for the right size antialiases it there.
pub const RUNE_TEXELS: f32 = CARVED as f32 * LATIN_TALL;

/// How tall the Latin name at the foot is, as a share of the carved
/// picture, and how far it sits off the bottom of it. Held rather than
/// derived, so signing the copy cannot move it.
pub const LATIN_TALL: f32 = 0.046;
pub const LATIN_FOOT: f32 = 0.012;
/// The whole length of the stone, foot and all, and how much of that is
/// under the grass.
///
/// **Jake: it has no reason to be standing that way.** A lump the shape
/// of an egg with its bottom pole exactly at ground level is an egg
/// balanced on its tip, and nothing says whether there is more of it
/// down there. The garden's set stones are the same shape and get away
/// with it because a third of each is under the gravel.
///
/// Better than a quarter of this one is, which is what a standing stone
/// needs to stay standing and is why the ones still up are still up. The
/// width at the grass line is what says so.
pub const RUNE_TALL: f32 = 3.6;
pub const RUNE_SUNK: f32 = 1.0;
pub const RUNE_WIDE: f32 = 1.6;
/// And how deep, which is the one that decides whether it looks like it
/// is about to fall over.
///
/// **Jake: it is still a really thin slab, and rocks around the base do
/// not make it look like it is not about to fall over.** Both true. At
/// 0.34 against two and a half metres standing it is a blade seen edge
/// on, and no amount of spoil round the foot buys what mass buys. The
/// stones that are still up after a thousand years are the thick ones.
pub const RUNE_THICK: f32 = 0.92;
/// How far from the stone's middle the heaped footing reaches, how high
/// it banks where it meets the stone, how many pieces it is broken into,
/// and how much grass there is between its rim and the bridge.
///
/// **Grown with the ledger, which is what it carries.** It was 2.15,
/// against a slab 1.5 across. Spec 0342 widened the slab to 2.2 so the
/// writing on it could be read, and a slab whose corners stand past the
/// bank reads as a board dropped on the grass rather than a stone set
/// into a footing. The pieces go up with the area, a bank nearly twice
/// as wide holding the same 160 lumps being a bank you can see the
/// grass through.
///
/// It moves the stone, `RUNE_ASIDE` being this plus the clearance, and
/// that is the right way round: the footing is the thing that has to
/// miss the bridge.
pub const RUBBLE_OUT: f32 = 2.9;
pub const RUBBLE_UP: f32 = 0.68;
pub const RUBBLE: usize = 290;
pub const RUBBLE_CLEARS: f32 = 0.5;

pub const RUNE_LEANS: f32 = 0.06;
/// How far the stone stands off the deck, measured from the deck's edge
/// on one side and from the deck's foot on the other.
///
/// **Which is the footing's reach and not the stone's.** It was 1.4,
/// back when the footing was a handful of stones that could be put
/// wherever there was room. A heaped bank has a footprint of its own,
/// and at 1.4 its edge came within two centimetres of the ramp's
/// corner. None of it is solid, so touching the ramp is rubble you walk
/// through. The clearance the stone needs is the clearance the footing
/// needs, and it is written here once and used for both directions.
///
/// Conservative, because the sum is measured along one axis while the
/// thing it has to miss is a half strip: the shortest line to the ramp
/// is a diagonal, so this leaves about 1.7 metres of grass where
/// `RUBBLE_CLEARS` only asks for half of one. Half a metre is the
/// requirement and `the_bank_keeps_off_the_bridge` is what holds it;
/// this is one way of satisfying it and not the tightest.
pub const RUNE_ASIDE: f32 = RUBBLE_OUT + RUBBLE_CLEARS;

/// How high the heaped footing stands a share `share` of the way from
/// the stone's foot to its rim, and how ragged its edge is at `round`.
///
/// One function because the bank and the loose pieces lying on it have
/// to agree: a stone floating a hand over the gravel is the fault that
/// comes of working them out twice.
pub fn mound_high(share: f32) -> f32 {
    RUBBLE_UP * (1.0 - share.clamp(0.0, 1.0)).powf(1.6)
}

pub fn mound_rim(round: f32) -> f32 {
    // **No one wave allowed to carry it.** At 0.11 the three-wave did,
    // and three big lobes round a low bank is the outline of a spill
    // rather than a heap. Spread over more waves, none of them large,
    // the edge wanders without taking a shape.
    //
    // The shares add to one, so the whole wander is `RUBBLE_RAGGED` and
    // the furthest the bank can reach is a number rather than a guess.
    // It has to be: the clearance from the bridge is worked out from it.
    let wobble = (round * 3.0).sin() * 0.26
        + (round * 7.0 + 1.9).sin() * 0.33
        + (round * 13.0 + 0.4).sin() * 0.24
        + (round * 23.0 + 2.6).sin() * 0.17;

    1.0 + wobble * RUBBLE_RAGGED
}

/// How far past `RUBBLE_OUT` the bank's edge can wander.
pub const RUBBLE_RAGGED: f32 = 0.21;

/// And so the furthest anything in the footing can be from the stone.
pub fn rubble_reaches() -> f32 {
    RUBBLE_OUT * (1.0 + RUBBLE_RAGGED)
}

/// The bank of spoil the stone is set into, as one skin.
///
/// **Because a scatter of pebbles on flat grass is a scatter of pebbles
/// on flat grass.** The first go at this was ninety loose stones in a
/// ring, and from thirty metres it read as a ring: you could see the
/// grass between them and the ground under them was dead level. What
/// says a stone was dug in and packed is that the ground itself is
/// raised round it. So the ground is raised, as a surface, and the loose
/// pieces lie on that rather than standing in for it.
///
/// Built in metres about the stone's middle, with its rim wandering, and
/// faceted, because a smooth dome of earth is a smooth dome of earth.
pub fn mound_mesh() -> blitzkit::mesh::MeshData {
    use std::f32::consts::TAU;

    let (hug_x, hug_z) = foot_half();

    crate::garden::faceted(blitzkit::mesh::MeshData::surface(
        MOUND_ROUND,
        MOUND_STEPS,
        |u, v| {
            let round = -u * TAU;
            let (cos, sin) = (round.cos(), round.sin());
            // from under the stone's own foot, so there is no seam of
            // grass showing between the bank and what it banks against
            let inner = (hug_x * cos).hypot(hug_z * sin) * 0.86;
            let rim = RUBBLE_OUT * mound_rim(round);
            let out = inner + v * (rim - inner).max(0.0);
            // and it thins to nothing at the rim rather than ending in a
            // step, with the surface itself broken up on the way down
            let rough = ((u * TAU * 9.0).sin() * (v * 11.0).sin()) * 0.035 * (1.0 - v);

            vec3(cos * out, mound_high(v) + rough, sin * out)
        },
    ))
}

pub const MOUND_ROUND: u32 = 112;
pub const MOUND_STEPS: u32 = 14;

/// The loose pieces lying on that bank: where each sits, how big it is,
/// and which way round.
///
/// Finest in close where it was packed and trodden, coarsest at the rim
/// where it was thrown clear, and every one of them sitting down into
/// the bank rather than resting on top of it.
///
/// A hundred and sixty pieces, which is cheap: these are the garden's
/// own eleven by seven lump, not the hundred and seventy six by two
/// hundred and twenty four the standing stone is. Seven of *those* put
/// more geometry in the footing than in the monument.
pub fn rubble(reaches: f32, _trail: &Trail) -> Vec<(Vec3, Vec3, f32)> {
    // **And it is there from the first minute, like the stone it packs.**
    // Spec 0118. The footing appearing the moment somebody finishes the
    // building is the fault `shades` already names one object along: a
    // clearing that arrives when you finish is trees vanishing.

    let (at, _) = runestone_at(reaches);
    let (hug_x, hug_z) = foot_half();

    let mut state = 0x5EED_u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        state
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;
    let mut out = Vec::with_capacity(RUBBLE);

    let (slab, _) = slab_at();

    // **Drawn again rather than dropped.** A piece that lands on the
    // ledger is not thrown away: the heap is `RUBBLE` pieces and
    // `the_rubble_banks_against_the_stone_and_thins_outward` says so,
    // which is what catches a generator quietly making fewer. The bound
    // is there because a roll that can never land clear would otherwise
    // spin for ever, and it cannot happen: the ledger is a tenth of the
    // heap's area.
    let mut tries = 0;

    while out.len() < RUBBLE && tries < RUBBLE * 20 {
        tries += 1;

        let round = roll(next()) * std::f32::consts::TAU;
        let (cos, sin) = (round.cos(), round.sin());

        let inner = (hug_x * cos).hypot(hug_z * sin) * 0.86;
        // **At its own direction, not the opposite one.** Written
        // `-round` the pieces read a mirrored rim, so round half the
        // heap they lay out past the bank's edge and round the other
        // half they stopped short of it.
        let rim = RUBBLE_OUT * mound_rim(round);
        let share = roll(next()).powf(1.2);
        let off = inner + share * (rim - inner).max(0.0);

        // **Coarse at the collar and fine at the rim, which is the
        // way round it was not.** Thrown-clear spoil at the edge and
        // gravel in close is one real thing, but the thing that ties a
        // raised stone to the ground is the packing: the wedges driven
        // in round the collar to hold it plumb. Those are the biggest
        // pieces on the site and they are the ones against the stone.
        let across = (0.30 - share * 0.20) * (0.7 + roll(next()) * 0.8);
        // sitting into the bank at that radius, by about a third of
        // itself, which is what stops them reading as dropped
        let up = mound_high(share) - across * 0.34;

        // **And not on the ledger.** Spec 0118 laid a slab in this heap
        // and the heap did not know: a piece came to rest on it and sat
        // across the middle of a word. The same fault as grass through
        // the bank's gravel, which `field::cover` learned the same day.
        let (from_x, from_z) = (cos * off - slab.x, sin * off);

        if from_x.abs() < SLAB_LONG * 0.5 + across && from_z.abs() < SLAB_WIDE * 0.5 + across {
            continue;
        }

        out.push((
            vec3(at.x + cos * off, up, at.z + sin * off),
            vec3(
                across,
                across * (0.45 + roll(next()) * 0.4),
                across * (0.8 + roll(next()) * 0.6),
            ),
            roll(next()) * std::f32::consts::TAU,
        ));
    }

    out
}

/// Gjallarhorn, in the watchman's hand. Spec 0055.
///
/// **The horn that has not been blown.** It is the one thing in the
/// myth that is only ever about to be used: Heimdall holds it through
/// the whole of the world's history and sounds it once, at the end. So
/// it hangs at his side with the bell forward and down rather than
/// being raised to his lips. A horn at the mouth is a warning already
/// given, and nothing about the walk up here should say the end has
/// come.
///
/// Built as a circle swept along an arc, widening from the mouthpiece
/// to the bell. Flat shaded with the rest of him, so it reads as a
/// carved horn rather than a brass instrument.
/// **Short and heavy, not long and thin.** At three quarters of a
/// metre of spine with an eighth of that at the bell it came out a
/// blade: from the side it read as a scythe hanging off his hand. A
/// horn is a stubby thing. Shorter, fatter at the mouth and curled
/// harder, it is a horn from any angle.
pub const HORN_LONG: f32 = 0.52;
pub const HORN_CURLS: f32 = 1.5;
pub const HORN_TIP: f32 = 0.028;
pub const HORN_BELL: f32 = 0.125;
/// How big it is in his hand. **Bigger than life**, because an ox horn
/// at true size on a figure at the top of a hundred metre bridge is a
/// stick, and this is the object the last of the trail is named for.
pub const HORN_HELD: f32 = 1.35;
pub const HORN_ROUND: u32 = 11;
pub const HORN_STEPS: u32 = 20;

/// Where the horn's spine is a share `along` of the way to the bell,
/// which way it is pointing there, and how thick it is.
pub fn horn_at(along: f32) -> (Vec3, Vec3, f32) {
    let turn = along * HORN_CURLS;
    let spine = vec3(
        HORN_LONG * turn.sin() / HORN_CURLS,
        HORN_LONG * (turn.cos() - 1.0) / HORN_CURLS,
        0.0,
    );
    let ahead = vec3(turn.cos(), -turn.sin(), 0.0);
    // **Cubed rather than tapered straight.** An ox horn is nearly a
    // point for its first third and nearly all bell in its last
    // quarter, and a straight cone between the two ends is a traffic
    // cone whichever way round you put it.
    let thick = HORN_TIP + (HORN_BELL - HORN_TIP) * along.powf(2.3);

    (spine, ahead, thick)
}

pub fn horn_mesh() -> blitzkit::mesh::MeshData {
    use std::f32::consts::TAU;

    crate::garden::faceted(blitzkit::mesh::MeshData::surface(
        HORN_ROUND,
        HORN_STEPS,
        |u, v| {
            let (spine, ahead, thick) = horn_at(v);
            let round = -u * TAU;
            // the circle standing across the spine. `ahead` turns in
            // the x y plane, so across it is that turned a quarter,
            // and z is the one axis the arc never leaves.
            let side = vec3(-ahead.y, ahead.x, 0.0);

            spine + (side * round.cos() + Vec3::Z * round.sin()) * thick
        },
    ))
}

/// The stone at the foot of the bridge: where it stands and how big.
///
/// **Always, and the `Option` is what is left of when it was not.** The
/// comment here said "empty until the bridge is there" and "a stone
/// naming a bridge that does not exist is a grave marker", which spec
/// 0118 overturned in as many words: the stone stands from the first
/// minute, like the deck's foot, because a stone appearing the moment
/// somebody finishes the building is worse to watch than one that was
/// always there. The code has returned `Some` unconditionally since, and
/// the reason given for the opposite sat above it for two days.
///
/// The trail goes unread for the same reason. Kept rather than taken out
/// because `tests::the_stone_stands_before_the_first_answer` is spec
/// 0118's own acceptance criterion and asks this with two different
/// trails: dropping the argument would make that test true by its own
/// shape and prove nothing.
pub fn runestone(reaches: f32, _trail: &Trail) -> Option<(Vec3, Vec3)> {
    Some(runestone_at(reaches))
}

/// What the building is still holding, which is the first question in
/// `Asked::every` order that has not been given. Spec 0118.
///
/// **One, never a list.** Spec 0036 forbids a panel of ticks and forbids
/// "3 of 8 found", and a list of what is left is the same thing written
/// out in words. The order is the one `trail::Asked` is written in, which
/// as of 2026-11-18 is a curve rather than an accident: see the note on
/// that enum, and `trail::tests::nothing_is_asked_for_before_its_room_can_be_reached`
/// for the two orderings the building fixes rather than taste.
///
/// Nothing once every one has been given, and then the stone is the stone
/// it always was.
pub fn still_held(trail: &Trail) -> Option<crate::trail::Asked> {
    crate::trail::Asked::every()
        .iter()
        .find(|one| !trail.given().contains(one))
        .copied()
}

/// And the line it cuts into the stone's face for that.
pub fn held_line(trail: &Trail) -> Option<&'static str> {
    still_held(trail).map(crate::says::still_held)
}

/// Whether a spot in the field is one the bridge keeps clear of trees.
///
/// **Because the field's scatter has never known the bridge is there.**
/// `field::open` keeps trees out of the building and out of nothing else,
/// so one grew through the runestone, and the low stretch of the deck runs
/// through the canopy of anything sown under it.
///
/// **Always, and not only once the bridge is up.** A clearing that appears
/// the moment somebody finishes the building is trees vanishing, which is
/// worse to watch than trees in a rainbow.
///
/// **And only the low stretch.** Past the point where the deck clears a
/// tree's head there is nothing to grow through, and a six metre avenue
/// running the whole hundred is a lane pointing at the one thing spec 0036
/// says nobody should be able to tell is there. This reaches as far as the
/// deck is lower than a tree and no further, which is about a fifth of it.
pub fn shades(reaches: f32, at: Vec3, far: f32) -> bool {
    let foot = foot(reaches);
    let (stone, size) = runestone_at(reaches);

    // round the stone. **Its own test and not an else.** Written as the
    // far branch of how far off the deck's line a spot is, the stone fell
    // on the near side of that and so was never asked about: it sits four
    // and a half metres off a line whose own clearance is five.
    // measured off the heap and not the stone, which is the smaller
    // of the two now that the stone is set in a bank
    let footing = rubble_reaches();

    if (at.x - stone.x).abs() < (size.x * 0.5).max(footing) + CLEARS
        && (at.z - stone.z).abs() < (size.z * 0.5).max(footing) + CLEARS
    {
        return true;
    }

    // or under the low stretch of the deck
    if (at.z - foot.z).abs() > WIDE * 0.5 + CLEARS {
        return false;
    }

    let (run, _) = grown(far);
    let along = (foot.x - at.x) / run.max(1e-3);

    (0.0..=1.0).contains(&along) && high(along, far) < crate::field::TREE_TALL
}

/// How long the ride up the deck takes flat out, in seconds.
///
/// **Flat out, which is no longer the whole trip.** [`eases`] winds the
/// pace on over the first `EASES_OVER` of the run and off again into the
/// head, so the measured climb from the foot to the top is 12.4 seconds
/// at this value and not ten. The two numbers are kept apart rather than
/// folded together because this one is what sets the pace and the other
/// is what the ramps cost: writing the trip's own length here would be a
/// number that silently changes whenever either ramp moves.
///
/// Six until 2026-12-19, which is five hundred and twenty metres a
/// second. Jake, having ridden it: *too fast in general*. Ten is three
/// hundred and twelve.
///
/// **The deck is ridden and not walked.** Jake, after three goes at the
/// height: *i want valhalla to be extremely high [...] it should be so
/// high up it's among the stars*, and *the bridge shouldn't be a chore,
/// once you get to it and the trail is complete it should feel like an
/// accomplishment*. At the height that asks for, the deck stands at
/// eighty-eight degrees, and nothing walks up that. A staircase fine
/// enough to ride at that pitch is thirty thousand boxes, and a body
/// moving fast enough to make the climb short outruns whatever it is
/// standing on and lands anywhere. Those are one mistake twice, which is
/// treating a ride as a walk with the numbers turned up.
///
/// **Timed rather than geared**, which is why this is seconds. The carry
/// before it was a multiple of walking pace, and a multiple is a number
/// that means something different at every height: eight was three
/// seconds while the deck was a hundred metres long and is thirty nine
/// at this one.
///
/// Bifröst is the road the gods ride to the well every day, and a road
/// that carries its traffic is the most ordinary thing a mythic road
/// could do.
///
/// **Ten until the heads were flattened.** This is the middle of the
/// ride and the two eased ends are on top of it, and the ends are
/// where [`landings`] took time out: the deck is nearly level at the
/// head now, so the winding down at the top covers its share of the
/// run in fewer metres. The whole climb fell from 14.73 seconds to
/// 13.38 with nothing about the ride itself changed, which still
/// passes and sits on the band's own edge. Eleven puts it back at
/// 14.67. — `tests::the_ride_takes_the_time_it_says`
pub const RIDE_TAKES: f32 = 11.0;

/// How long the deck's own surface is, foot to top.
///
/// Walked in pieces off [`high`], because the curve is a raised cosine
/// and its arc length has no closed form worth writing.
pub fn deck_long(far: f32) -> f32 {
    let pieces = 100;
    let mut long = 0.0;
    let mut was = 0.0;

    for piece in 1..=pieces {
        let now = high(piece as f32 / pieces as f32, far);
        long += ((grown(far).0 / pieces as f32).powi(2) + (now - was).powi(2)).sqrt();
        was = now;
    }

    long
}

/// How fast it carries you, in metres of its own surface a second.
pub fn ride_pace(far: f32) -> f32 {
    deck_long(far) / RIDE_TAKES
}

/// How fast it carries you here: the pace you came on at, wound up to
/// the deck's own and back down again.
///
/// **It takes you at the pace you arrive with.** Jake, 2026-12-19,
/// walking at the finished bridge: *walking to the bridge speeds up
/// quite a bit before it is even really reached.* At the foot the deck
/// is at the height of the grass and looks like nothing, and this handed
/// you 37 metres a second on the frame your foot crossed it: the ends
/// were a share of the deck's pace rather than a share of the journey
/// from yours to it, and a twelfth of 312 is still four times a run.
///
/// Said as a blend, the ends are whatever you were doing and nothing
/// happens at either of them. It replaces two guards at once. The floor
/// at `walk::FASTEST` was there so a short deck could not take the legs
/// off you, and `SLOWEST` was there so the winding down at the head
/// still reached the handover; a blend that starts and ends at your own
/// pace does both without a number, because your own pace is never
/// nought while you are pushing.
pub fn pace_at(along: f32, far: f32, own: f32) -> f32 {
    own + (ride_pace(far) - own).max(0.0) * eases(along)
}

/// Being carried along the deck, in place of walking it.
///
/// While you are on it the deck owns where you are. Pushing forward moves
/// you along its own curve, pushing back brings you down it, and standing
/// still stands still. There is nothing here for a collider to get wrong,
/// because nothing here is resolved against one. See `village::on_a_ladder`,
/// which is the same move for the same reason.
///
/// **And down as well as up.** Spec 0117 carried you one way, on the
/// argument that coming down you have gravity and a view. Gravity down
/// seventeen hundred metres of rainbow is four minutes of holding nothing,
/// which is the chore Jake asked not to have.
/// How fast the deck brings you back to its own middle, as a share of
/// what is left over a second.
///
/// **Fast enough that a run never reaches a rail and slow enough to
/// see.** Six takes the kerb's two and a half metres down to a hand's
/// width in half a second, which is one stride at `walk::FASTEST`.
pub const HOLDS_THE_LANE: f32 = 6.0;

/// How much of the run the ride covers from `along` in `dt`, as a share.
///
/// **Along the surface and not along the run.** At this pitch a metre of
/// run is twenty-seven of rise, so a pace spent on the run would throw
/// you into orbit at the middle and crawl at either end.
///
/// Public because the view asks it as well: `main`'s `deck_runs` reads
/// the deck a fixed time ahead of you rather than a fixed length, the
/// top of the deck being covered four times as fast as the middle.
pub fn steps_along(along: f32, dt: f32, far: f32, own: f32) -> f32 {
    let leaning = (1.0 + pitch(along, far).powi(2)).sqrt();

    pace_at(along, far, own) * dt / (grown(far).0.max(1e-3) * leaning)
}

/// How far into the run the ride winds up to its pace, and how far out
/// from the head it winds back down. A share of the run, so 0.12 is a
/// hundred and forty four metres at either end.
pub const EASES_OVER: f32 = 0.12;

/// How much of the way from your own pace to the ride's you are given
/// here, as a share of it: nought at both ends and one in the middle.
///
/// **Wound on and off at both ends of what is laid.** Jake, 2026-12-19,
/// having ridden it: *the velocity up the bridge starts a lot sooner than
/// i expected, and is too fast in general, a more gentle slope in to the
/// velocity increase as well as out would make sense.* The ride had no
/// shape at all before this: `steps_along` is a flat rate, so stepping on
/// put you at five hundred and twenty metres a second on the frame your
/// foot touched the first tread, and the handover at the head took it
/// back to nothing just as abruptly.
///
/// **Measured from the head of the work and not from the top**, so a deck
/// that is two spans long is a short gentle ride rather than the first
/// fifth of a long fast one. At the reaches where the two ramps overlap
/// the lower of them wins and the ride never reaches full pace, which is
/// the right answer for a deck with no middle to it.
///
/// **Straight, where it was a smoothstep.** The flat start was there to
/// keep the jolt out when the ends were a share of the deck's own pace:
/// something had to bend, because the pace itself stepped. Now that
/// `pace_at` blends from the pace you arrived with, the ends are
/// continuous whatever shape this is, and the flat start only bought a
/// long slow crawl. It spent the first few metres of the ramp near
/// walking pace and added six and a half seconds to a twelve second
/// climb, all of it at the two places you can already see the ground.
/// Straight, the pickup is a steady push from the foot and the climb is
/// back inside the time `RIDE_TAKES` names.
pub fn eases(along: f32) -> f32 {
    let ramp = |x: f32| (x / EASES_OVER).clamp(0.0, 1.0);

    // **Wound off approaching one, and not approaching the reach.** The
    // same units fault as the handover below: spec 0316 makes `along` a
    // share of the arc that stands, so the head is at one however far the
    // bridge has got. Written against `far`, everything past the reach
    // gave a negative to the ramp and the ride spent five sixths of a
    // one-span deck pinned at its slowest. Jake, 2026-12-19: *the
    // velocity drops dramatically from normal when approaching going up.*
    ramp(along).min(ramp(1.0 - along))
}

pub fn ride(reaches: f32, at: Vec3, going: Vec3, dt: f32, far: f32) -> Option<Vec3> {
    let along = on_the_deck(reaches, at, far)?;
    let foot = foot(reaches);

    // the deck runs west, so pushing west is going up it. `going` carries
    // a direction and a walking pace, and the pace here is the deck's, so
    // only the direction is read off it.
    //
    // **Faded rather than switched.** `going` is where the camera looks
    // and not where the feet go, so a hard test crosses zero with the
    // mouse: glancing aside while climbing snapped the old carry on and
    // off. Faded, the worst a glance does is slow you.
    let push = match going.length() > 1e-6 {
        true => (-going.normalize().x).clamp(-1.0, 1.0),
        false => 0.0,
    };

    // **At the pace you came on at**, which is what makes the ends of
    // the ride quiet: `going` carries a walking pace as well as a
    // direction, and the blend in `pace_at` starts there.
    let next = along + push * steps_along(along, dt, far, going.length());

    // **It hands you over at both ends rather than holding you at them.**
    // A clamp at the foot keeps you on a bridge you are walking away
    // from, and a clamp at the head stands you on the last tread with the
    // landing one step west and no way to take it. What takes you at the
    // foot is the ground, and at the head the landing, which stands at
    // every reach and not only at the last. Spec 0117 as amended
    // 2026-12-19: while there was no landing under a cut end this held
    // you a body's radius short of it instead, because letting go there
    // was a fall of nine hundred and seventy six metres that nobody chose.
    if next <= 0.0 {
        return None;
    }

    // **And it sets you down on the head rather than short of it.** A
    // frame of this carries you `ride_pace` over a sixtieth, which at
    // twenty-six hundred metres is nine metres of deck, and the handover
    // used to happen on the frame that would have passed the head: you
    // were put off the deck up to nine metres short of it and walked the
    // rest at four and a bit, which is a second and a half tacked onto a
    // six second ride and grows with the deck's own length.
    // — `tests::the_bridge_is_climbed_at_the_pace_it_was_given`
    // **One, and not the reach.** Spec 0316 makes `along` a share of the
    // arc that stands rather than of the finished run, so the head is at
    // one at every stage. This still read `far`, which on a bridge of one
    // span of six put the head at a sixth of the way along: every frame
    // past that answered `Some(head)` and stood you back on the landing.
    // Climbing, that is the ride racing you to the top the moment you step
    // on; coming down, it is the deck refusing to let you off the landing
    // at all. — Jake, 2026-12-19, and
    // `tests::the_ride_carries_you_down_a_bridge_that_is_still_growing`
    if next >= 1.0 {
        let head = head(reaches, far);

        // **Whether you are standing on the head, and not whether you are
        // nearly there.** This asked `along >= far - 1e-4`, which was four
        // hundredths of a step while a step was 0.0043 of the run, and is
        // half a step now that spec 0310 winds the pace down to your own
        // coming in. So the last creep landed inside the epsilon and the
        // ride let go nine centimetres under the head instead of putting
        // you on it. The distance is the question the epsilon was standing
        // in for, and it does not care what a step is worth.
        if at.distance(head) < 1e-3 {
            return None;
        }

        return Some(head);
    }

    let along = next;

    // **And down the middle of it.** You used to steer across the deck,
    // clamped a body's radius short of the kerbs, and what that is at a
    // run is bouncing off one rail and then the other. Jake, 2026-12-16:
    // *when on the bridge, the player should always be in the middle. it
    // can be jarring to bounce between the guardrails at high speed.*
    //
    // Eased and not snapped, and the ease is what makes stepping on at an
    // angle read as the lane taking you rather than as the lane moving
    // you: at `HOLDS_THE_LANE` the kerb's own two and a half metres are
    // gone inside a stride. — `tests::the_deck_walks_you_down_its_middle`
    //
    // **And wound on with the pace, not held from the foot.** Jake,
    // 2026-12-19, off his own clip: *the motion towards the end seems to
    // think i'm already on the bridge when it's still meters away.* It
    // did, and the measurement is in the clip: the deck took him 0.15 of
    // a metre west of the foot, 2.99 metres off its middle, where the
    // deck stands 0.00 metres above the grass. Forward he was already
    // fine, because `pace_at` starts him at the pace he arrived with, so
    // the whole of what he felt was sideways: a body at the lane's very
    // edge dragged two and three quarter metres to the middle in a
    // stride, over ground it could not tell from the field.
    //
    // The deck is flush with the grass for its first twenty to thirty
    // metres at every stage, which is not a thing to fix in the lane:
    // it is where the shape of the arc puts it. What the lane can do is
    // take hold at the rate the ride itself comes on, so the apron is
    // walked and the bridge gathers you as it rises.
    let across = (at.z - foot.z) * (1.0 - (dt * HOLDS_THE_LANE * eases(along)).min(1.0));

    Some(vec3(
        foot.x - along * grown(far).0,
        high(along, far),
        foot.z + across,
    ))
}

/// Whether you are on the deck, and how far along it if you are.
///
/// **Between the ends of the tread you are standing on, and not near one
/// height.** This asked for 0.4 up, back when the deck was a staircase you
/// walked onto. At fifteen hundred metres the first riser is 13.7 tall, so
/// there is no walking onto anything: the ground 0.4 up is a wall, and a
/// body that had to reach it before being carried stood at the foot for
/// ever. Jake held W for ten seconds and went nowhere.
///
/// Nor is it one height with a step either side of it, which was the next
/// go. A collider is a box that cannot tilt, so a tread tops out at the
/// deck's height at its *far* end, a whole riser over the height at the
/// near one. A body standing on the first tread is 0.52 above the surface
/// under its feet, and at the middle it would be 13.7. So the window is
/// the tread's own two ends, with a step of slack on each, which is the
/// same thing said in the terms the thing is actually built in.
///
/// **Only over deck that is there.** Spec 0117: past the cut end there is
/// nothing to stand on, and an answer that reached further would hold you
/// walking on air.
pub fn on_the_deck(reaches: f32, at: Vec3, far: f32) -> Option<f32> {
    let foot = foot(reaches);

    if (at.z - foot.z).abs() > WIDE * 0.5 {
        return None;
    }

    let (run, _) = grown(far);
    let along = (foot.x - at.x) / run.max(1e-3);

    if !(0.0..=1.0).contains(&along) {
        return None;
    }

    let step = crate::walk::STEP;
    let under = high(along, far) - step;
    let over = high((along + TREAD / run.max(1e-3)).min(1.0), far) + step;

    (under..=over).contains(&at.y).then_some(along)
}

/// How far from either a tree has to be sown.
///
/// **A canopy and not a trunk.** The field's trees are `TREE_TALL` high
/// and their crowns are about half that across, so a metre and a half of
/// clearance is a tree whose trunk misses the stone and whose branches sit
/// over it, which is what the first go at this drew.
pub const CLEARS: f32 = 3.0;

/// Where the stone stands, whether or not the bridge is up.
///
/// The clearing round it has to hold either way, so the place it stands is
/// its own question and [`runestone`] is that place plus the bridge.
///
/// **Public since 2026-12-17**, because the game now opens in front of it
/// and `landmark` works out where to stand from where it is.
pub fn runestone_at(reaches: f32) -> (Vec3, Vec3) {
    let foot = foot(reaches);

    (
        vec3(
            // behind the deck's foot by the same clearance it stands
            // aside by, because in both directions what has to miss the
            // bridge is the rubble's rim and not the stone. This was
            // `RUNE_WIDE`, which only ever agreed with the right answer
            // by accident.
            foot.x + RUNE_ASIDE,
            RUNE_TALL * 0.5 - RUNE_SUNK,
            foot.z + WIDE * 0.5 + RUNE_ASIDE,
        ),
        vec3(RUNE_THICK, RUNE_TALL, RUNE_WIDE),
    )
}

/// Where the foot of it stands, in the field.
pub fn foot(reaches: f32) -> Vec3 {
    let out = crate::field::starts(reaches) - OUT;
    let (from, to) = crate::field::way(reaches);

    vec3(out, 0.0, (from + to) * 0.5)
}

/// How high the deck is a share `along` of the way out.
///
/// **It eases out of the ground and eases into the top**, so the steepest
/// part is the middle and both ends are nearly flat. The first shape tried
/// here was a quarter circle, which rises fastest where it leaves the
/// ground: at the numbers above it went up 1.29 in its first 1.46, which is
/// a wall to walk at. A test held that against it for a year, and spec
/// 0296 struck it: at fifteen hundred metres every part of this is a wall
/// to walk at and the deck is ridden rather than walked. The easing is
/// kept because it is what makes the foot and the top places to stand.
///
/// **A share of the laid deck is a share of the finished run**, and the
/// shape is read there. Spec 0425. It was `grown(far).1 * unit(along)`,
/// a whole arc scaled to whatever the bridge had reached, and that is an
/// arc whose every metre moves when the next span goes out: growing from
/// four spans to five, the deck over a fixed point four hundred metres
/// out fell two hundred and eighteen.
pub fn high(along: f32, far: f32) -> f32 {
    RISE * unit(along.clamp(0.0, 1.0) * far.clamp(0.0, 1.0))
}

/// The shape on its own, from nought at the foot to one at the head.
///
/// **One curve, scaled.** [`grown`] says how big the arc is and this says
/// what shape it is, so the bridge at one span and the bridge at six are
/// the same drawing at two sizes rather than two curves that have to be
/// kept in step.
pub fn unit(along: f32) -> f32 {
    let along = along.clamp(0.0, 1.0);
    let climbing = (landings(along) / LEVELS_AT).min(1.0).powf(CLIMBS);

    (1.0 - (climbing * std::f32::consts::PI).cos()) * 0.5
}

/// How much of the climb is taken out of the curve at each span's head.
///
/// **Because the head of the work is where you stand, and it was not a
/// place to stand.** Spec 0425 made the laid deck the first `far` of
/// the finished arc, which is what keeps every metre of it still as
/// the next span goes out. What it does not do is leave anything to
/// arrive at: the curve levels at [`LEVELS_AT`], which is five spans
/// and a fifth, so the head came in at 23 degrees at one span, 61 at
/// two, 74 at three and 75 at four. A level slab on the top of that is
/// a ledge with the deck out of sight below its own lip. Jake,
/// 2027-01-02, standing on it at four spans: *from here i don't see a
/// bridge, just a ledge. i expected an s-curve, so that from my last
/// screenshot i can see i'm about to walk on to something from the
/// top.*
///
/// A brow was built first: the last two hundred metres of the laid
/// deck ran its slope off to nothing. It reads well and it is wrong,
/// because the brow travels. A point under it stands lower than the
/// curve, and the span after that puts it back on the curve, which is
/// the deck moving under you that 0425 exists to stop.
/// `tests::a_span_you_have_laid_never_moves_again` caught it at 0.2 m
/// and it is hundreds further out.
///
/// **Not quite a half, and nearly one was tried.** The warp costs the
/// arc its line: a curve flattened at six heads is steeper between
/// them, and seen from the field that reads as a scalloped cable
/// rather than one arch. Four amounts were rendered side by side, from
/// the field and from the landing at four spans, at Jake's own camera.
/// At nought the landing shows grey slab and the world two kilometres
/// under it, which is the picture he sent. At 0.97 the deck stands so
/// close it is a wall of colour you cannot read as a road, and the arc
/// from the field is a visible staircase. At 0.75 both faults are
/// milder and both are there. At 0.45 the deck runs away from the
/// landing's lip with its kerbs either side, and the arc from the
/// field is still one line. It is the only one of the four that is
/// right in both pictures.
///
/// The head comes in at 13, 45, 63, 64, 23 and 0 degrees by span,
/// against 23, 61, 74, 75, 37 and 0. The difference between 64 and 75
/// sounds small and is not: at 75 the deck drops behind the landing's
/// own edge and the slab hides it, and at 64 it clears the edge. The
/// arc leaves its old line by at most 71 metres in 2600 of rise, and
/// the steepest part mid-span goes from 79 degrees to 80.
pub const LEVELS_EACH: f32 = 0.45;

/// The run warped so the one fixed curve is nearly level at every
/// span's head.
///
/// **It passes through each head untouched.** The warp is a sine with
/// a whole number of turns in the run, so at a head it is nought and
/// the curve is read at exactly the share it was read at before: every
/// head stands at the height it always did, and the finished bridge
/// arrives at Valhalla where it always did. What changes is how fast
/// that share runs, which at a head is a thirtieth of what it was and
/// between two heads is nearly twice.
///
/// So the deck never moves, because there is still only one curve and
/// nothing about it depends on how far the work has got. The price is
/// paid in the middle of each span, where the steepest part goes from
/// 79 degrees to 83 on a deck that is ridden rather than walked, and
/// in a ripple that leaves the plain arc by at most 152 metres in 2600
/// of rise.
fn landings(along: f32) -> f32 {
    let turns = std::f32::consts::TAU * SPANS as f32;
    // **Held off the foot**, because the warp runs the share slowest
    // where it flattens and the first place it would flatten is nought.
    // Let loose there it leaves the field at a thirtieth of the rate it
    // used to and the bridge lies along the ground: the bank, the kerb
    // and the rail all measure themselves against where the deck clears
    // your head, and all three fell over. Ramped in over the first span
    // it is nought at the foot and whole by the first head, and since a
    // head is where the sine is nought anyway, scaling the warp cannot
    // move one.
    let held = (along * SPANS as f32).min(1.0);

    along - LEVELS_EACH * held * (turns * along).sin() / turns
}

/// How far the arc reaches out and how high it gets, as it stands.
///
/// **The bridge is a whole arc at every size.** Spec 0316. Jake,
/// 2026-12-19, standing on the head of the work: *the top of the curve
/// reads like the edge of a black diamond ski slope, you can't even tell
/// it's there till you look down off the edge.* It was a cut face at
/// sixty-five degrees with a level slab on top, so the deck under him was
/// out of sight from standing height and the first of it he could see was
/// fifteen metres below his feet. *I'm picturing a gently slope down, like
/// there is a gentle slope up.*
///
/// So the deck is not the finished curve stopped early. It is its own
/// complete arc, easing out of the ground at the foot and easing to level
/// at the head, and it grows into the finished one as the spans go in.
/// Every head is a place to stand because every head is a top.
///
/// **The run scales with how far it has come and the rise follows the
/// finished curve.** So the head always sits exactly where the finished
/// bridge will pass through that place, and the arc that gets it there is
/// a whole arc rather than a stump. One span in that is a 21 degree
/// slope, a line barely off the field; by four it is reaching nineteen
/// hundred metres over eight hundred of run. Jake picked it over scaling
/// both together: *as the bridge extends it goes from a bare whisper of a
/// bridge to something dramatic, instead of linearly growing it.*
///
/// **It costs the middle of the build.** Reaching the finished height
/// over a short run is steeper than reaching it over the whole one, so
/// four and five spans in the steepest part is 80 degrees against the
/// finished bridge's 78.7, and then it eases back. The climb is hardest
/// two thirds of the way through the work rather than at the end of it.
/// That is the price of the whisper, and it is paid on a deck that is
/// ridden rather than walked.
pub fn grown(far: f32) -> (f32, f32) {
    let far = far.clamp(0.0, 1.0);

    (RUN * far, RISE * unit(far))
}

/// How far the climb is held back into the second half of the run.
///
/// **Because an arc arches over what it arrives at.** Spec 0297 found it
/// from the field: the deck's highest point in the sky is not its top but
/// its middle, which is nearer, and the gold has to stand over that or the
/// bridge is seen going over the heavens rather than into them. A symmetric
/// easing, which is what this was, puts the crest halfway along. At six
/// hundred metres up the gap was ten degrees and a hundred and ten metres
/// of cloud covered it; at twenty-six hundred, which is where Valhalla
/// went on 2026-12-17, the same easing opens it to nineteen and no cloud
/// anybody would call a cloud covers that.
///
/// Squared holds the first half of the run down and spends the climb in
/// the second, which brings the crest back to ten degrees over the top:
/// the same arch as before at four times the height. It costs the steepest
/// part of the deck, which goes from sixty-seven degrees to seventy-four,
/// and that part is ridden rather than walked.
///
/// One is the symmetric easing this was until then, and the whole of
/// `high` and `pitch` still reads as it did at that value.
pub const CLIMBS: f32 = 1.6;

/// How steeply it climbs there, as a rise over the run.
///
/// The slope of [`high`], which is what a drawn piece is tilted by.
pub fn pitch(along: f32, far: f32) -> f32 {
    // **The slope at a place in the world, and not at a place in the
    // list.** Spec 0425: `high` reads the finished shape at
    // `along * far`, so its slope is read there too, and `far` cancels
    // out of the answer. The deck at a given point of the field has one
    // pitch for ever, whatever the bridge has reached.
    let out = along.clamp(0.0, 1.0) * far.clamp(0.0, 1.0);
    // **And through the landings, which is the third link of the same
    // chain.** [`high`] reads the curve at `landings(out)` rather than
    // at `out`, so the slope is the curve's slope there times the rate
    // the landings run at. Left out, this returned the unwarped slope:
    // at eleven metres short of the third head it said seventy-four
    // degrees where the deck the mesh draws is at ten, and
    // `tests::the_kerb_is_a_solid_bar_and_not_a_shell` read a kerb face
    // as pointing nowhere because the face was right and this was not.
    let landed = landings(out);

    if landed >= LEVELS_AT {
        return 0.0;
    }

    let climbing = landed / LEVELS_AT;
    let held = climbing.powf(CLIMBS);

    // the chain rule through `CLIMBS`: the easing's own slope times the
    // slope of the holding back, so the two stay one shape
    RISE * std::f32::consts::PI
        * CLIMBS
        * climbing.powf(CLIMBS - 1.0)
        * (held * std::f32::consts::PI).sin()
        * landings_rate(out)
        / (2.0 * RUN * LEVELS_AT)
}

/// How fast [`landings`] runs the share, which is its own slope.
///
/// **A thirtieth at every head and nearly twice between them.** That is
/// the whole of the flattening: the curve is the one it always was and
/// this is how quickly it is read.
fn landings_rate(along: f32) -> f32 {
    let turns = std::f32::consts::TAU * SPANS as f32;
    let held = (along * SPANS as f32).min(1.0);
    // and the ramp's own slope, which is the spans while it is coming
    // on and nought after
    let holding = match along * SPANS as f32 >= 1.0 {
        true => 0.0,
        false => SPANS as f32,
    };

    1.0 - LEVELS_EACH * (holding * (turns * along).sin() / turns + held * (turns * along).cos())
}

/// The kerb down either side of the ramp: how high it stands, how
/// thick it is, and how long each piece is.
///
/// **Because the deck had no edge at all.** Six metres across, a
/// hundred long, and nothing to either side of it. At four metres a
/// second that was survivable; carried at eleven it is not, because
/// three degrees off the straight is half a metre a second sideways
/// and the whole climb is five seconds of it. Jake went over the side
/// near the top and his recording catches him down in the field
/// looking back up at the bridge.
///
/// So the road gets a verge, which is the other thing that makes a
/// road a road. Higher than `walk::STEP`, so it stops you rather than
/// being walked up, and the two of them leave the deck's middle five
/// metres clear, which is wider than anything else you walk along in
/// this building.
///
/// **Half a metre each way, which is what it always said, and for the
/// first time what it is.** Jake, 2026-11-28, looking along it from the
/// field: the railings or sides can vanish to nothing from a perspective
/// like this, they should have width, or depth, or whatever you want to
/// call it so they aren't too thin to appear. He was right that it had
/// none, and wrong about why, as was I: both of my goes at it moved these
/// two numbers, first the width and then the height, and neither touched
/// the thing that was wrong. The kerb had no top face and no inner face
/// at all, and then, once it had them, no normal that belonged to any of
/// them. Both faults are written up on the section in `kerb_mesh`. Left
/// alone, these two numbers are a bar at half a metre, and the deck keeps
/// its five metres clear.
///
/// Its pieces are ten treads long. Nothing stands on a kerb, so it
/// does not need the fine tread the deck needs to be smooth, and at
/// `TREAD` it would have been seventeen hundred boxes for a thing
/// whose whole job is to be in the way sideways.
pub const KERB_UP: f32 = 0.52;
pub const KERB_THICK: f32 = 0.5;

/// Where the kerb starts growing and where it is full height, read as how
/// far the deck itself has left the ground.
///
/// **A rail is for a drop, and at the foot there is no drop.** Jake,
/// 2026-12-15, standing beside the first few metres of it: *the ramps
/// leading to the rainbow don't quite land yet [...] they make it hard to
/// get on the bridge.* They did. The arc leaves the ground so gently that
/// the deck is two centimetres up at a metre along and a quarter of a
/// metre up at twelve, and the kerb stood half a metre over it the whole
/// way, hanging a further `kerb_skirt` below. So the first stretch of the
/// bridge was a road at your feet with a knee-high wall down each side of
/// it, and the wall is a collider: to get on from the grass you climbed
/// it.
///
/// Said as the deck's own height and not as a distance along, because
/// what a rail is for is the fall off the side of it: all of it by three
/// metres of drop, which is the first height worth a rail, and on this
/// arc that is forty-three metres along.
///
/// **And measured from nothing, amended 2026-12-19.** It used to begin
/// at a metre of drop and be nothing below that, which read as a road
/// widening out into the field. Jake, at the foot looking back: *the
/// rails still seem to end, the bridge goes on. if the bridge
/// continues, why aren't there rails guiding it to the end?* A rail is
/// for a fall and it is also the line of the road, and the second of
/// those does not stop where the first does.
///
/// **A floor under it was the wrong answer**, tried the same evening.
/// A rail that never goes below a third of a metre is a rail where the
/// deck itself is flush with the grass, which it is for the first
/// twenty to thirty metres at every stage, so two stone lines ran out
/// across what looks like lawn with no road between them and the turf
/// chopped them into pieces. Jake, from the field: *they should just
/// melt into the ground like the bridge, not cut off randomly and
/// start again.*
///
/// So the taper is measured from nothing to this and the rail is as
/// high as the deck has earned. Where the road is a road there is a
/// rail; where the road is in the ground so is the rail, which is the
/// one place it is not guarding anything.
pub const KERB_BY: f32 = 3.0;

/// Ten of them.
pub const KERB_LONG: f32 = TREAD * 10.0;
/// How far the drawn kerb stands outside the deck's edge, which is
/// only so that no face of it lies in a plane the deck already has.
pub const KERB_PROUD: f32 = 0.04;

/// How far below the deck's top the kerb's skirt runs.
///
/// **Past the deck's underside, because the deck leaked out below it.**
/// Jake, 2026-11-28: the floor leaks under the rails. The skirt stopped at
/// 0.55 of `DEEP`, which left sixteen centimetres of the deck's own side
/// face standing in the open under each kerb, and that face is mapped at
/// nought or one across the rainbow: since the seven were spread between
/// the kerbs it holds the end colour there, so what showed was a strip of
/// pure violet down one side of the bridge and pure red down the other.
/// Both were in the picture he sent, one each side.
///
/// **And it is not one number, because the thing it has to cover is not
/// one number.** The deck's cross-section stands square to its own slope,
/// so a slab `DEEP` along its normal is `DEEP / cos` thick straight down,
/// and the two are the same only where the deck is level. This was
/// `DEEP * 1.2`, a fifth over, said to clear every pitch the climb has.
/// It did not: spec 0296 arced the bridge at six hundred over eleven
/// hundred, which is 44.9 degrees at the steepest, and 44.9 degrees wants
/// 1.41 of `DEEP` before the clearance starts. Measured at the crown of
/// the arc the deck fell 0.494 and the skirt reached 0.420, so seven
/// centimetres of the deck's side face stood in the open under each bar,
/// which is the leak above come back.
///
/// **The test did not catch it because the test had the same number
/// upside down.** `the_kerb_is_a_solid_bar_and_not_a_shell` put the deck's
/// underside at `DEEP / sec` where it is `DEEP * sec`, so what it asked
/// for was slacker than the truth at every pitch but nought, and it went
/// green through all of it.
///
/// Said as the deck's own thickness plus [`KERB_CLEARS`], the two cannot
/// come apart again: the bar hangs by whatever the deck is thick where it
/// stands, which is 0.42 at both flat ends, exactly what the constant was,
/// and 0.56 at the crown.
/// How far the kerb stands over the deck at a given share of the run:
/// nothing at the foot, [`KERB_UP`] once the deck is [`KERB_BY`] up.
///
/// **One account, because three things ask it.** The drawn bar, the
/// collider that stops you and the test that says you can get on all read
/// the height of the rail where they are standing, and written out at any
/// one of them the other two would be edging a different bridge.
///
/// Rounded at both ends, so the rail grows out of the road rather than
/// starting at a corner.
pub fn kerb_up(along: f32, far: f32) -> f32 {
    let drop = (high(along, far) / KERB_BY).clamp(0.0, 1.0);

    KERB_UP * drop * drop * (3.0 - 2.0 * drop)
}

pub fn kerb_skirt(along: f32, far: f32) -> f32 {
    let slope = pitch(along, far);

    DEEP * (1.0 + slope * slope).sqrt() + KERB_CLEARS
}

/// How far under the deck's own underside the kerb's skirt hangs.
///
/// **Seven centimetres, which is what `DEEP * 1.2` came to where the deck
/// is flat.** A fascia, and it reads as one. Kept as its own number
/// because what it is for is that the bar closes under the deck rather
/// than meeting it, and that is a different question from how thick the
/// deck is.
pub const KERB_CLEARS: f32 = 0.07;

/// How wide the dark break between one span's colour and the next is.
///
/// **Because five bands with nothing between them are one colour that
/// wobbles.** Jake, 2026-11-28, looking up the finished bridge: switching
/// from orange to blue and back as you go up seems arbitrary. Spec 0118
/// wanted the spans countable, one band for each thing you answered and a
/// dark one at the foot for the span that was there before you answered
/// anything, and a count wants edges. Walked mid-trail they had edges for
/// free, the end of the colour being the end of the bridge; finished, five
/// mid-tones abut and there is nothing to count.
///
/// A metre, on a bar half a metre thick, which reads as a slab joint from
/// the deck and as a tick from the field.
pub const JOINT: f32 = 1.0;

/// Where in the colour strip slot `n` is read.
fn slot_at(n: usize) -> f32 {
    (n as f32 + 0.5) / SPANS as f32
}

/// The runs the kerb is swept in: a span, the joint after it, the next
/// span, to the head of the deck.
///
/// **The joints wear slot nought**, which is the colour the kerb is
/// anyway, so a joint and the span at the foot are the same thing and the
/// bar reads as one bar with colours laid along it.
///
/// **Over the deck there is, and not the deck there will be.** Jake,
/// 2026-12-19, off a clip at the foot: *what are the disconnected
/// guardrails about.* `along` is a fraction of the grown deck everywhere
/// else in this file: [`high`] passes it to [`unit`], which clamps it at
/// one, and the sweep multiplies it by `grown(reach).0`. This cut the
/// runs off at `reach` as though it were a fraction of the full run, so
/// the two counted `reach` twice and the drawn rail covered `reach` of
/// it. At one span that is thirty-three metres of a two hundred metre
/// deck, at three it is three hundred of six hundred, and only at six
/// does it reach the head. The colliders never had the fault:
/// [`kerbs`] walks nought to one, so the rail you could not see was
/// still the rail that stopped you.
///
/// So the spans divide the deck that is standing. A span is the deck's
/// length over however many are built, which is what [`unit`] already
/// says the bridge is: one drawing at the size it has reached, rather
/// than the first sixth of the drawing it will be.
fn kerb_runs(reach: f32) -> Vec<(f32, f32, usize)> {
    let built = ((reach * SPANS as f32).round() as usize).clamp(1, SPANS);
    let step = 1.0 / built as f32;
    // a metre of joint in metres of deck, so a joint is a joint whatever
    // the bridge has reached rather than a metre scaled by it
    let half = JOINT * 0.5 / grown(reach).0.max(JOINT);
    let mut runs = Vec::with_capacity(built * 2 - 1);

    for span in 0..built {
        let from = span as f32 * step;
        let to = from + step;

        runs.push((
            if span == 0 { 0.0 } else { from + half },
            if span + 1 == built { 1.0 } else { to - half },
            span,
        ));

        if span + 1 < built {
            runs.push((to - half, to + half, 0));
        }
    }

    runs.into_iter().filter(|(from, to, _)| to > from).collect()
}

/// Where the bar begins and ends, as a share of the climb.
///
/// **Because the far cap said `reach` and meant the end of the bar.**
/// Those were the same number while spec 0117 cut the kerb out of a
/// longer curve. Spec 0316 made `reach` how big the arc is rather than
/// where to stop it, and [`kerb_runs`] moved with it; the cap did not. At
/// three spans that put the head's cap halfway down the bar, so the bar
/// itself ended in an open mouth you looked straight into: Jake,
/// 2026-12-20, from off the west side, *they look hollow*. They were, at
/// one end, and the two inner walls showing through that mouth are the
/// pair of downward spikes in the same frame.
///
/// Taken off [`kerb_runs`] so the ends and the sweep cannot come apart
/// again.
pub fn kerb_ends(reach: f32) -> (f32, f32) {
    let runs = kerb_runs(reach);

    match (runs.first(), runs.last()) {
        (Some(first), Some(last)) => (first.0, last.1),
        _ => (0.0, 0.0),
    }
}

/// Puts one of the bridge's see-through surfaces over the sky's own cloud
/// decks, and hands the mesh back.
///
/// **Because over the world is the wrong answer for a thing that leaves
/// it.** Jake, 2026-12-20, at the head of the climb with the rail a metre
/// from his eye: *clouds appear over it*. It was. A cloud deck is drawn
/// at `OVER_THE_WORLD` by the engine's spec 0099, which is right for
/// everything this world has in it, and `sky::DECKS` hangs them at three
/// hundred, five hundred and fifty and a thousand metres. Bifröst reaches
/// 2,600 and you walk it, so from most of its length the sky's cloud is
/// below you and was painting over the road.
///
/// **A rung and not a sort**, which is what the engine's spec 0146 says
/// this lever is for: a mesh's place among the see-through things is
/// written once, and the deck runs from the grass to the top of the sky,
/// so no one answer is right along the whole of it. What this costs is
/// the other way round and is written into spec 0324: standing in the
/// field, a cloud between you and the far end of the arc no longer covers
/// it. That is a kilometre off and through a surface that is see-through
/// anyway, against a rail at arm's length.
pub fn drawn_over_the_sky(
    renderer: &mut blitzkit::renderer::Renderer,
    mesh: blitzkit::renderer::scene::MeshId,
) -> blitzkit::renderer::scene::MeshId {
    renderer.draw_over(mesh, blitzkit::renderer::OVER_ALL);

    mesh
}

/// The kerb as one swept ribbon per side, for looking at.
///
/// **Drawn as a sweep and collided as boxes.** `kerbs` is a row of
/// axis aligned blocks because that is the only thing the walk
/// understands, and drawing those blocks is a flight of stairs running
/// up either side of a rainbow: each piece a foot and a half longer
/// than the last is level on top, so the kerb went up in steps of half
/// a metre. Swept along the same curve the deck is swept along, it is
/// a line.
pub fn kerb_mesh(reaches: f32, side: f32, reach: f32) -> blitzkit::mesh::MeshData {
    let foot = foot(reaches);
    let middle = foot.z + side * (WIDE * 0.5 - KERB_THICK * 0.5);
    // **Proud on the side it stands on.** The half thickness and
    // `KERB_PROUD` were both added to `middle` whichever kerb this was, so
    // only the right one was pushed outward: the left one's faces came out
    // the wrong way round, its outer face landing exactly in the plane of
    // the deck's own edge, which is the coplanar fault this building has
    // found eight times before. Signed, each kerb leans away from the road.
    let outer = middle + side * (KERB_THICK * 0.5 + KERB_PROUD);
    let inner = middle - side * KERB_THICK * 0.5;
    // **The verge stops where the deck does.** Spec 0117. It did not, and
    // the two kerbs ran the whole hundred metres out over a deck a sixth of
    // that: two thin arcs climbing out of the field and over, with nothing
    // under them, which is what a picture of an empty trail showed.
    let reach = reach.clamp(0.0, 1.0);

    // The bar's section, outer foot round the top to inner foot, as a
    // height above the deck and a distance across it.
    //
    // **A strip a face, rather than one sheet folded three times.** Jake,
    // 2026-11-28: the railings look hollow. They were. A `surface` shares
    // the vertices either side of a fold, so every one of this bar's four
    // corners was shared between two faces, and `compute_normals` handed
    // each of them the average: not one vertex on the thing carried the
    // normal of a face it was part of. The top's two corners came out
    // pointing a little under the horizon, so the lit top of the bar was
    // shaded as if it faced the ground, and the sides were wound inward, so
    // what you saw from the field was the far wall of the bar through where
    // the near one should have been. A shell lit from inside, which is what
    // hollow looks like.
    //
    // Swept one face at a time there is no shared corner to average, every
    // normal is the one `surface` works out for that face alone, and the
    // winding follows the order of the section: reversed for the right-hand
    // kerb, because `u` runs the same way down both and the cross product
    // does not care which side of the road it is on.
    // **A corner says which edge of the bar it is and not how high it
    // stands**, because neither edge is a height until it knows where
    // along the run it is standing: the skirt's foot is [`kerb_skirt`]
    // below the deck and the top is [`kerb_up`] above it, and both of
    // those move with the climb.
    let mut section: [(f32, bool); 4] =
        [(outer, false), (outer, true), (inner, true), (inner, false)];

    if side > 0.0 {
        section.reverse();
    }

    // **And the loop closes under the bar.** Three faces were an open
    // channel sitting on the deck, which was out of sight while the skirt
    // stopped short of the deck's underside. Hung past it, the open side
    // is the side you see from under the bridge.
    let round: [(f32, bool); 5] = [section[0], section[1], section[2], section[3], section[0]];
    // what a corner stands over the deck where it is: the top of the bar,
    // or the hanging skirt
    let over = |top: bool, along: f32| match top {
        true => kerb_up(along, reach),
        false => -kerb_skirt(along, reach),
    };

    // **Swept a run at a time, a run being a span or a joint between two.**
    // Spec 0118 asked for whole slots and never a gradient, and one sweep
    // with the slot written into each vertex is not that: two neighbouring
    // vertices in different spans put a quad between them whose `u` walks
    // the whole strip, so every boundary was a two metre fade through
    // whatever colours lay between. Swept a run at a time nothing is
    // shared across a boundary, so the change is where the change is.
    // **From the foot.** This used to begin where the rail first lifted
    // off the deck, on the grounds that a bar of zero height is still
    // three swept faces and an end cap. It is, and they are all below
    // the deck: the bar runs from [`kerb_skirt`] under it to
    // [`kerb_up`] over it, so where the top is nothing the whole thing
    // hangs underneath and there is nothing lying on the road to see.
    // What that filter actually did was stop the rail a metre of drop
    // early.
    let runs: Vec<_> = kerb_runs(reach).into_iter().collect();
    // **The deck's own stations, and not a count of the bar's.** Jake:
    // *can't the mesh of the rails match the mesh of the bridge itself
    // so its triangles match up perfectly?* See [`stations_along`]. A
    // run's own two ends go in as well, since a run is a span or a
    // joint and those fall wherever the trail puts them.
    let all = stations_along(reaches, reach);
    let mut mesh = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());

    for (from, to, slot) in &runs {
        let (from, to, slot) = (*from, *to, *slot);
        let marks = cut_between(&all, from, to);
        let steps = (marks.len() - 1) as u32;
        // **Piecewise straight in `u`, rather than a lookup.**
        // `surface` works its normals out by sampling either side of a
        // point, so the closure has to answer between the stations as
        // well as at them or every normal on the bar is the difference
        // of two equal numbers.
        let along_at = |u: f32| {
            let place = (u * steps as f32).clamp(0.0, steps as f32);
            let piece = (place.floor() as usize).min(marks.len() - 2);

            marks[piece] + (marks[piece + 1] - marks[piece]) * (place - piece as f32)
        };
        let mut run = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());

        for pair in round.windows(2) {
            let ((from_z, from_up), (to_z, to_up)) = (pair[0], pair[1]);

            run.extend(&blitzkit::mesh::MeshData::surface(steps, 1, |u, v| {
                let along = along_at(u);

                // carried onto the ground, per spec 0136. `surface` works
                // its normals out of this closure by sampling round each
                // point, so a kerb mapped here shades as the kerb it is
                // rather than needing its normals turned after the fact.
                let (from_up, to_up) = (over(from_up, along), over(to_up, along));

                crate::world::placed(vec3(
                    foot.x - along * grown(reach).0,
                    high(along, reach) + from_up + (to_up - from_up) * v,
                    from_z + (to_z - from_z) * v,
                ))
            }));
        }

        for vertex in &mut run.vertices {
            vertex.uv = [slot_at(slot), 0.5];
        }

        mesh.extend(&run);
    }

    // **And an end on each end.** Jake, 2026-11-28: the railings don't have
    // ends. They did not. Three swept faces are an open channel, so the bar
    // stopped at a mouth you could see into at either end, and at the foot
    // that mouth stands in the gravel at eye height. The section is a
    // rectangle, so each end is one quad, and the order the section is
    // listed in gives the near one its winding: away down the road at the
    // top of the climb, back at the field at the foot.
    //
    // A cap wears its run's slot, written straight in: a cap's `u` runs
    // across the bar rather than along it, so nothing can be read off it.
    let (begins, ends) = kerb_ends(reach);

    for (at, from_z, to_z, slot) in [
        (begins, section[3].0, section[0].0, 0),
        (
            ends,
            section[0].0,
            section[3].0,
            runs.last().map(|one| one.2).unwrap_or(0),
        ),
    ] {
        let on = high(at, reach);
        let x = foot.x - at * grown(reach).0;
        let under = -kerb_skirt(at, reach);
        let top = kerb_up(at, reach);
        let mut cap = blitzkit::mesh::MeshData::surface(1, 1, |u, v| {
            crate::world::placed(vec3(
                x,
                on + under + (top - under) * v,
                from_z + (to_z - from_z) * u,
            ))
        });
        for vertex in &mut cap.vertices {
            vertex.uv = [slot_at(slot), 0.5];
        }

        mesh.extend(&cap);
    }

    mesh
}

/// How many spans the deck grows in, which is one more than the building
/// asks.
///
/// **One more**, because the foot is there before anything is answered:
/// spec 0117's promise at the beginning is a span nobody paid for.
///
/// **A number and not `Asked::every().len() + 1`**, because a texture's
/// width and a mesh's `u` both want it and neither can call a function at
/// compile time. What keeps it honest is
/// `tests::there_is_a_slot_for_every_span`, the same device
/// `trail::tests::every_one_of_them_is_in_every` uses on the list itself.
pub const SPANS: usize = 6;

/// The strip of colours the kerbs are drawn through: one slot a span, in
/// the order the rooms answered. Spec 0118.
///
/// **The kerbs and not the deck.** Bifröst is a rainbow and a span of it
/// in mahogany is not a rainbow bridge, so the deck is the one surface
/// here that cannot carry this. The kerb is already a ribbon down either
/// side in one flat colour and is what you look along for the whole climb.
///
/// **One picture and one draw**, rather than a mesh a span. The kerb is
/// two meshes and stays two meshes; what changed is that its `u` points at
/// a slot in this strip instead of running down its length.
///
/// The first slot is nobody's, per `spans`, and keeps `aim::KERB`. A slot
/// past what has been answered keeps it too, so the unbuilt end of the
/// ribbon is the colour the whole thing used to be.
pub fn span_colours(trail: &Trail) -> blitzkit::texture::TextureData {
    let mut pixels = Vec::with_capacity(SPANS * 4);

    for slot in 0..SPANS {
        // slot nought is the span that was there before anything was
        // asked, and after that each slot is the room that answered
        let paid = slot
            .checked_sub(1)
            .and_then(|nth| trail.given().get(nth))
            .map(|one| room_colour(*one))
            .unwrap_or(crate::aim::KERB);

        for c in 0..3 {
            pixels.push((paid[c].clamp(0.0, 1.0) * 255.0).round() as u8);
        }

        pixels.push(255);
    }

    blitzkit::texture::TextureData::from_pixels(SPANS as u32, 1, pixels)
}

/// The colour the rail is wearing where it reaches the landing: the last
/// span laid, which is the one you walked in on.
///
/// **So the platform's edge can carry it round.** Spec 0326. Jake,
/// 2026-12-20, looking at the head: *they swing out to the sides, I'm not
/// familiar with that style of architecture.* The kerb was bright and the
/// parapet it ran into was threshold stone two shades off black, so the
/// rail appeared to stop in mid air and whatever carried it there read as
/// a member of its own. Painted alike, the deck's kerb and the landing's
/// parapet are one rail that turns a corner, and nothing has to bridge
/// the gap between them because there is no gap.
///
/// **Off the trail and not off `span_colours`.** The strip is a picture
/// the shader samples and this is a colour the CPU hands over; the two
/// read the same slot of the same list, which is the one in [`Trail`].
pub fn rail_at_the_head(trail: &Trail) -> Vec4 {
    trail
        .given()
        .last()
        .map(|one| room_colour(*one))
        .unwrap_or(crate::aim::KERB)
}

/// What colour a room wears on the bridge: its own stop on the spectrum.
///
/// **Not the room's own material, which is what this was.** Each station
/// took the colour of the thing you did it to, the cellar its bookcase,
/// the nook its benches, the gallery its plinths, the baths their water,
/// the field its leaves, so that nothing here was a second opinion about
/// what a room looks like. What that rule produces is four warm browns and
/// a teal, because four of these five rooms are furnished in wood, stone
/// and sunlight: lifted to one brightness they came out (0.78, 0.46,
/// 0.27), (0.78, 0.56, 0.41), (0.78, 0.77, 0.72) and (0.78, 0.69, 0.56),
/// which is one pale warm said four ways. Jake, 2026-11-28, looking up the
/// finished climb: they can be independent of the room, just colours of
/// the rainbow, the extremes of the visible spectrum and everything
/// between.
///
/// So the five are five stops of [`spectrum`], spread end to end, and what
/// a span says is which room rather than what that room is made of. The
/// record spec 0118 is about survives whole, because which colour stands
/// where up the bridge is still the order you answered in.
///
/// **A match and not a table**, so a station added to `trail::Asked` stops
/// this compiling rather than quietly wearing the kerb's own grey.
///
/// **Lifted to one brightness**, because `COLOURS` is past one on purpose
/// and a kerb does not glow. Taken straight, the kerb ran from (10, 10,
/// 25) to (26, 31, 42) out of 255 down its whole length: the hues were
/// right and nothing was legible.
pub fn room_colour(what: crate::trail::Asked) -> glam::Vec4 {
    let own = spectrum(stands_at(what) as f32 / (STATIONS - 1) as f32);
    let most = own.x.max(own.y).max(own.z).max(1e-4);
    let lift = KERB_LIT / most;

    glam::vec4(own.x * lift, own.y * lift, own.z * lift, 1.0)
}

/// How bright a room's colour is painted on the kerb, whatever it is
/// indoors.
pub const KERB_LIT: f32 = 0.70;

/// How many stations the trail has, which is how many stops of the
/// spectrum the kerb hands out.
///
/// **A number and not `Asked::every().len()`** for the reason [`SPANS`]
/// is one, and held honest the same way, by
/// `tests::there_is_a_slot_for_every_span`.
pub const STATIONS: usize = SPANS - 1;

/// Which stop of the spectrum a station takes, red first and violet last.
///
/// **Its place in `Asked::every()` and not the order you answered in.** A
/// station's colour is the station's; where that colour falls up the
/// bridge is your own walk.
fn stands_at(what: crate::trail::Asked) -> usize {
    use crate::trail::Asked;

    match what {
        Asked::DivedIntoTheSet => 0,
        Asked::SteppedIntoTheTesseract => 1,
        Asked::WalkedTheMirrors => 2,
        Asked::CrossedTheGlass => 3,
        Asked::ReachedTheSun => 4,
    }
}

/// Where each piece of kerb sits: its box, in the same terms as
/// [`treads`].
/// The same, stopping where the deck does. Spec 0117.
pub fn kerbs(reaches: f32, reach: f32) -> Vec<Aabb> {
    let foot = foot(reaches);
    let reach = reach.clamp(0.0, 1.0);
    let run = grown(reach).0.max(1e-3);
    let pieces = (run / KERB_LONG).ceil() as usize;
    let mut out = Vec::with_capacity(pieces * 2);

    for piece in 0..pieces {
        let from = piece as f32 * KERB_LONG / run;

        if from >= 1.0 {
            break;
        }

        let to = ((piece + 1) as f32 * KERB_LONG / run).min(1.0);

        // **The rail's own height where this piece stands**, per
        // [`kerb_up`], so the piece that stops you is the piece you can
        // see. Taken at the higher end of the piece, as its top is, since
        // a collider short of the drawn bar is a rail you walk through.
        let up = kerb_up(to, reach).max(kerb_up(from, reach));
        let top = high(to, reach).max(high(from, reach)) + up;

        for side in [-1.0f32, 1.0] {
            let middle = foot.z + side * (WIDE * 0.5 - KERB_THICK * 0.5);

            out.push(Aabb::new(
                vec3(
                    foot.x - to * run,
                    top - up - DEEP,
                    middle - KERB_THICK * 0.5,
                ),
                vec3(foot.x - from * run, top, middle + KERB_THICK * 0.5),
            ));
        }
    }

    out
}

/// What holds you up: one box the full width, every [`TREAD`] along.
///
/// **A different list from the drawn deck, and the reason is the engine.**
/// A collider is an axis-aligned box and cannot tilt, so a slope has to be
/// a staircase to walk on, and a staircase fine enough to walk is far too
/// fine to draw as boxes. Both come out of `high`, which is the one place
/// the shape is written.
/// The same, over the whole of the arc that stands. Spec 0117, as spec
/// 0316 left it.
///
/// **What holds you up ends where what is drawn ends**, or an unfinished
/// bridge has invisible deck past its own cut end and you walk out into the
/// air on nothing. The two come off the same reach for that reason, the way
/// they already come off the same `high`. Since 0316 that end is the arc's
/// own head rather than a cut through a longer curve, so both run the whole
/// of `along` and the reach says how big the arc is instead of where to
/// stop it.
pub fn treads(reaches: f32, reach: f32) -> Vec<Aabb> {
    let foot = foot(reaches);
    let reach = reach.clamp(0.0, 1.0);
    let tread = TREAD;
    let run = grown(reach).0.max(1e-3);
    let steps = (run / tread).ceil() as usize;
    let mut out = Vec::with_capacity(steps);

    for step in 0..steps {
        let from = step as f32 * tread / run;

        if from >= 1.0 {
            break;
        }

        let to = ((step + 1) as f32 * tread / run).min(1.0);
        let top = high(to, reach).max(high(from, reach));
        // **Down to the deck at its own near end, not a slab's depth
        // below its top.** A box is a step up as well as a step along, and
        // while the deck topped out at twenty six that step was six
        // centimetres and a box a third of a metre deep swallowed it. At
        // fifteen hundred the step is four metres at the foot and
        // thirteen at the middle, so a run of them was a ladder of
        // shelves with air between the rungs: the ground query at a share
        // the deck had reached looked down and found nothing at all.
        // Taken to the near end they stack into the one solid thing the
        // deck is at this pitch.
        let under = high(from, reach).min(high(to, reach)) - DEEP;

        out.push(Aabb::new(
            vec3(foot.x - to * run, under, foot.z - WIDE * 0.5),
            vec3(foot.x - from * run, top, foot.z + WIDE * 0.5),
        ));
    }

    out
}

/// The middle of the deck's top surface a share `along` of the way out.
///
/// **One point of the curve [`stations`] samples.** They are the same
/// reading of [`high`] and this is here on its own because a camera asks
/// about the piece it is standing on: `stations` answers in pieces, and
/// two of these are a tangent.
pub fn deck_at(reaches: f32, along: f32, far: f32) -> Vec3 {
    let foot = foot(reaches);
    let (run, _) = grown(far);

    vec3(
        foot.x - along.clamp(0.0, 1.0) * run,
        high(along, far),
        foot.z,
    )
}

/// The middle of the deck's top surface, every piece of the way along.
///
/// **The one account of where the deck is**, which the mesh is built from
/// and the tests read. It is the same curve [`treads`] steps, so what you
/// see and what holds you up are two readings of [`high`] and not two
/// shapes.
/// The same, stopping where the bridge has got to. Spec 0117.
///
/// **The cut end is put exactly at the reach**, rather than at the last
/// whole piece it passed: [`stations_along`] walks nought to one of
/// whatever the bridge has reached, so the end is the end. It was a
/// list of 48 even pieces over eleven hundred metres, and rounding the
/// end to one of those would jump it twenty three metres at a time
/// while a span winds in, which is a thing lurching rather than
/// growing.
pub fn stations(reaches: f32, reach: f32) -> Vec<Vec3> {
    stations_along(reaches, reach)
        .into_iter()
        .map(|along| deck_at(reaches, along, reach))
        .collect()
}

/// How far the drawn bridge may leave the curve it is swept along, in
/// metres.
///
/// **A tenth of the rail's own thickness.** Jake, off a clip riding up:
/// *the guardrails should be perfectly curved with the bridge, they
/// look like clear segments with angled joints.* A chord that stays
/// well inside the bar can have no facet standing proud of it, however
/// many of them there are, and the bar is the thinnest thing swept
/// along this curve, so what hides inside the bar hides inside the deck
/// too.
pub const DRAWN_WITHIN: f32 = KERB_THICK / 10.0;

/// How finely the curve is read while the stations are chosen.
///
/// Stations land on this grid, so it is also the shortest piece the
/// drawing can have. At the reach of the finished bridge it is a metre
/// and a half, against the three and a half metres the crest asks for.
pub const STATION_GRID: usize = 2048;

/// Where the drawn stations fall along the run, as shares of it.
///
/// **One list, and the deck and the rail both walk it.** Jake: *can't
/// the mesh of the rails match the mesh of the bridge itself so its
/// triangles match up perfectly?* They can and now they do: [`stations`]
/// is this mapped onto the deck and [`kerb_mesh`] sweeps the same
/// shares, so the two cannot fall out of step. They were two lists of
/// one thing, which is the fault this building keeps finding.
///
/// **Placed where the bend asks for one, not every so far along.** This
/// was `PIECES` evenly spaced, 48 of them over twelve hundred metres,
/// and the curve does not want them evenly: between [`LEVELS_AT`] and
/// the head the climb lets go of its slope and closes to a radius of 32
/// metres, while nine tenths of the deck is nearly straight. Evenly
/// spread, the rail left its curve by 2.25 metres on a bar half a metre
/// thick and a joint turned through as much as 18.6 degrees. Evenly
/// spread finely enough to fix that took 320 of them, six times the
/// work for a curve that only bends in one place.
///
/// So there is no count. A piece runs on until the curve would leave
/// its chord by more than [`DRAWN_WITHIN`], and then a station goes in.
/// Close together at the crest, far apart along the straight, and the
/// number of them is an answer rather than a setting.
///
/// **Read on the globe and not in the flat frame**, per spec 0136,
/// which is what makes the straight parts come out at forty-odd metres
/// rather than unbounded: a deck that is straight in the flat frame is
/// still bent round the ball, and that bend is the one that decides the
/// spacing where the bridge's own has run out.
pub fn stations_along(reaches: f32, reach: f32) -> Vec<f32> {
    // **Worked out once and handed out four times.** The deck, the
    // soffit and both kerbs are rebuilt in the same frame off the same
    // two numbers, and the walk below is the dearest part of any of
    // them: asked four times it was 0.59 of the 0.79 milliseconds the
    // rebuild took. Keyed on the bits of both arguments, which is the
    // whole of what the answer depends on.
    /// The two arguments as the bits they are, and the answer.
    type Worked = ((u32, u32), Vec<f32>);

    thread_local! {
        static LAST: std::cell::RefCell<Option<Worked>> = const { std::cell::RefCell::new(None) };
    }

    let key = (reaches.to_bits(), reach.to_bits());

    if let Some(had) = LAST.with_borrow(|last| match last {
        Some((was, out)) if *was == key => Some(out.clone()),
        _ => None,
    }) {
        return had;
    }

    let at = |along: f32| crate::world::placed(deck_at(reaches, along, reach));
    let fine: Vec<Vec3> = (0..=STATION_GRID)
        .map(|n| at(n as f32 / STATION_GRID as f32))
        .collect();
    let mut out = vec![0.0f32];
    let mut from = 0usize;

    while from < STATION_GRID {
        let mut to = from + 1;

        while to < STATION_GRID && leaves(&fine[from..=to + 1]) <= DRAWN_WITHIN {
            to += 1;
        }

        out.push(to as f32 / STATION_GRID as f32);
        from = to;
    }

    LAST.with_borrow_mut(|last| *last = Some((key, out.clone())));

    out
}

/// The stations between two points along the run, with both ends in.
///
/// **Said once**, because the test that holds the rail to its curve has
/// to walk the stations the sweep actually uses.
pub fn cut_between(all: &[f32], from: f32, to: f32) -> Vec<f32> {
    let mut marks = vec![from];

    marks.extend(
        all.iter()
            .copied()
            .filter(|along| *along > from && *along < to),
    );
    marks.push(to);
    marks
}

/// How far a stretch of the curve leaves the chord drawn across it.
fn leaves(run: &[Vec3]) -> f32 {
    let (begins, ends) = (run[0], run[run.len() - 1]);
    let line = ends - begins;
    let long = line.length();

    if long <= 1e-6 {
        return 0.0;
    }

    let way = line / long;

    run.iter()
        .map(|one| (*one - begins).cross(way).length())
        .fold(0.0, f32::max)
}

/// What every bit of the deck is multiplied by.
///
/// The rainbow's own colours live in [`rainbow`], which is a picture and so
/// cannot hold anything past one. This carries the glow that the picture
/// cannot.
pub fn glow() -> Vec4 {
    let lit = GLOW * CRESTS;

    Vec4::new(lit, lit, lit, 1.0)
}

/// How solid the part nobody has built yet is drawn.
///
/// **Three tenths, and it is the alpha rather than the colour.** Spec
/// 0426. Dimming the colour is no lever here: `GLOW * CRESTS` is far
/// past one, so a quarter of it, a twelfth of it and a thirtieth of it
/// all still clip to a full rainbow, and the first value that changed
/// anything was nought, which draws a black slab across the sky.
/// Thinning it is the lever, and what it gives is the thing itself seen
/// through: the same colours in the same place, with the weather behind
/// them. At a tenth it is a smear you would not name; at one it is a
/// road you would walk onto.
///
/// Jake's eye and not a test's, as `PUFF_DENSE` is: what a test can
/// hold is that it is drawn and where, which is what spec 0426's
/// criteria ask.
pub const TO_COME: f32 = 0.3;

/// And the light it is drawn with, which is the deck's own seen through.
pub fn to_come_glow() -> Vec4 {
    let lit = glow();

    Vec4::new(lit.x, lit.y, lit.z, TO_COME)
}

/// The whole deck as one ribbon, swept along the arc.
///
/// **One mesh and not forty-eight boxes.** It was boxes, each tilted to the
/// pitch where it lay and lapping the next, and that worked for exactly as
/// long as every face of one was a single flat colour: a join you cannot
/// see is a join nobody minds. The moment the rainbow became a picture laid
/// across the width, every one of those joins turned into a bright chevron
/// and every end cap into a stripe, because an end cap wears the picture
/// too. Shrinking the lap only swapped chevrons for seams.
///
/// A ribbon has no joins to show. It is also one instance rather than
/// forty-eight, and its top surface passes through [`high`] at every
/// station rather than near it.
///
/// **Built for a given building rather than scaled to one.** The pitch
/// changes along the arc, so a unit mesh stretched to length is a straight
/// plank. `garden::trunk_mesh` is built per tree for the same reason.
///
/// **Its own faces, each with its own normal.** Four strips run the length
/// of it and the corners between them are sharp, so the vertices are not
/// shared across a corner: averaged round one, the top of a rainbow catches
/// the same light as its edge and the whole thing reads as a hose.
pub fn deck_mesh(reaches: f32, reach: f32) -> blitzkit::mesh::MeshData {
    ribbon(reaches, false, 0.0, reach)
}

/// The rest of the arc, from the head of the work to Valhalla.
///
/// **So that the player can see what they are walking towards.** Spec
/// 0426. Jake, standing at the gantry at four spans and looking the way
/// the bridge goes: *this clip doesn't work, the user has no idea what
/// they're walking towards.* There was nothing there: the gantry, a
/// cloud floor and blue sky. Valhalla has stood at the top since spec
/// 0305 and is two and a half kilometres off behind the weather, and
/// the deck stops dead at the head.
///
/// It is the same sweep as the deck, over the share of the run nobody
/// has paid for yet, and it joins the head exactly because spec 0425
/// put the laid deck on the finished curve. Under the arc this replaced
/// it could not have: the two would have crossed.
///
/// Empty once the bridge is whole, which is the one case where there is
/// nothing left to promise.
pub fn to_come_mesh(reaches: f32, far: f32) -> blitzkit::mesh::MeshData {
    ribbon(reaches, false, to_come_from(far), 1.0)
}

/// And its underside, which is the half of it you see from the head.
pub fn to_come_soffit_mesh(reaches: f32, far: f32) -> blitzkit::mesh::MeshData {
    ribbon(reaches, true, to_come_from(far), 1.0)
}

/// Where the ghost starts: past the landing, not at the head.
///
/// **Because the landing is the part of the work that sticks out in
/// front of the head.** Spec 0426 started this at `far` so that it
/// joined the laid deck exactly, and the head is not where the laid
/// deck ends: the landing runs `LANDING_OUT` further along the arc,
/// and the waystation stands on it. Begun at the head, the ghost's
/// first stretch is drawn through the landing, through the shelter and
/// through the eye of anyone standing there, and spec 0428's pictures
/// of the waystation came back washed red from two spans to five.
///
/// Jake, 2027-01-01, sent the frame: the shelter barely readable
/// behind a translucent slab filling the window.
///
/// It still joins what is built, which is the claim spec 0426 made. It
/// joins the lip the next span is laid from rather than the head,
/// which is where the gantry stands and where the work actually
/// carries on from. — `tests::the_ghost_starts_past_the_landing`
pub fn to_come_from(far: f32) -> f32 {
    (far + LANDING_OUT / RUN).clamp(0.0, 1.0)
}

/// How high the deck has to be before the earth beside it stops.
///
/// **2.2 is over your head**, which is the whole point: the bank runs
/// exactly as far as the stretch you cannot pass, and stops where you can
/// walk under the deck instead.
pub const BANK_CLEAR: f32 = 2.2;

/// How far the bank spreads to either side for every metre it stands.
///
/// **0.7, and it was 1.5.** Earth left to itself lies at about thirty-five
/// degrees, which is a spread of one and a half, and that is what this was
/// built at. The bank stands 1.22 at its tallest, so one and a half put
/// 1.83 metres of gravel down either side of a six metre deck: nine and a
/// half metres across in all, better than half of it gravel, which Jake
/// read off the picture as a gravel road. Earth packed against a structure
/// and held by it stands steeper than earth tipped out of a barrow, so
/// this is steeper: 0.86 a side, and the bridge is the wider thing again.
pub const BANK_SLOPE: f32 = 0.7;

/// How far in from that spread the bank's edge wanders, as a share of it.
///
/// **A straight taper is a kerb.** Narrowing it left the outline a pair of
/// dead straight lines converging on the foot, which is a civil engineering
/// drawing and not a heap of spoil. The edge wanders instead, the way
/// `mound_rim` wanders round the runestone's footing.
///
/// Inward only, so the drawn toe is never outside the boxes that stop you:
/// the bank's whole claim is that what stops you is something you can see.
pub const BANK_RAGGED: f32 = 0.34;

/// How far under the field it is sunk, so no edge of it stands proud of
/// ground that is not quite level.
pub const BANK_UNDER: f32 = 0.6;

/// And how far clear of the deck's underside its top stops.
///
/// **Two faces in one plane is this building's oldest fault.** It has been
/// stripes round the pool, a chequerboard down a wall, a border sunk into a
/// floor, a sign on panelling, the sky in patches, a floor over a garden,
/// the underside of a neon can, and now a bank whose top was the soffit's
/// own plane to the millimetre, drawing as grey bars across the rainbow
/// that slid about as you walked.
///
/// A hand's breadth. The gap is under the deck and in its shadow, so
/// nothing is seen through it, and it is far more than any depth buffer
/// needs to tell the two apart.
pub const BANK_SHY: f32 = 0.08;

/// How deep the gravel lies where it is only a bed and not a bank.
///
/// A hand's depth, and under `crate::walk::RIDES`, so the edge of the
/// apron is walked over rather than stepped up: a threshold you cross
/// without noticing you crossed it, which is what a threshold is.
pub const BANK_LEAST: f32 = 0.07;

/// How far past the deck's edge the gravel lies wherever it lies at all.
///
/// **So the bed does not pinch to nothing at the foot.** Spread by height
/// alone the apron would be five centimetres wide where the bank is a
/// hand deep, which is a kerb and not a bed of gravel. This is the width
/// it has before any of the slope's own spread is added.
///
/// **Three and a quarter, and it was six tenths.** Jake, 2026-11-28, after
/// three goes at fading the rainbow into the stone: make the rock bed much
/// wider so it's more obvious the rainbow starts on a pile of stone. At six
/// tenths the bed was a verge, so the deck read as a rainbow laid on grass
/// with a line of chippings either side; at this it is half as wide again
/// as the deck and the thing the road comes out of is plainly a heap of
/// stone somebody put there.
pub const BANK_APRON: f32 = 3.25;

/// And how far in front of the foot it runs, so the ramp comes out of
/// gravel rather than beginning in the middle of a field.
pub const BANK_AHEAD: f32 = 3.0;

/// And how much of that it spends coming up out of the field, so its
/// front edge is a bed thinning away rather than a cut across the grass.
pub const BANK_EDGE: f32 = 1.4;

/// How far the deck's underside has to stand over the field before the
/// bed of gravel goes under it rather than lying on the ground.
pub const BANK_ONTO: f32 = 0.25;

/// What share of the bank's height is spent easing it back into the field.
pub const BANK_DIES: f32 = 0.34;

/// How many steps across the bank's section, which wants enough to break
/// its slope into facets rather than one flat cheek a side.
pub const BANK_ACROSS: u32 = 16;

/// And how many along, over the bank's own stretch and not the whole run.
///
/// **Because the first build was stretched over the hundred metres.** The
/// surface ran the deck's own steps from the foot to the far end of the
/// bridge while everything it drew was in the first ten, so the bank
/// itself got five of them: a ten metre heap in five facets, which is
/// why it read as poured rather than piled. Its own stretch, its own
/// steps.
///
/// **And enough of them to resolve its own edge.** At forty they were
/// 0.48 metres apart and [`bank_rim`] wobbles at up to 9.1 radians a
/// metre, which is a wavelength of 0.69: the edge was sampled barely once
/// a cycle, so neighbouring steps took their spread from opposite sides of
/// the wave and the surface zigzagged in plan. Faceted normals off a
/// zigzag swing hard, and with the bank laid against the deck's side,
/// facing a low sun, every other one of them blew out. Jake saw it as
/// pale plates laid up the slope. A hundred and twenty is 0.16 metres a
/// step, four samples to the shortest wave in the rim, and it costs
/// nothing: this is one mesh built twice a run.
pub const BANK_ALONG: u32 = 120;

/// How long a collider box is along the climb, and how many bands wide the
/// wedge is to either side.
///
/// **A metre of terrace is a terrace.** `walk` takes a rise under
/// [`crate::walk::RIDES`] as ground rather than a step, which is a tenth of
/// a metre, so a box may only be as long as it takes the bank to climb
/// that much.
///
/// **Worked out and not written down**, per spec 0296. Three tenths was
/// right against a bank climbing a quarter of a metre for every metre
/// along, which is what it climbed while the deck topped out at
/// twenty-six. At a hundred the bank meets the same `BANK_CLEAR` over
/// half the run and leaves it at 0.535, and three tenths of that is a
/// riser of 0.16: outside `RIDES`, so the wedge became a terrace of
/// steps with a box's top a riser under the drawn surface at each one.
/// The length is the question and the slope is the answer, and the
/// slope moved.
pub fn bank_long(far: f32) -> f32 {
    let (_, ends) = bank_runs(far);

    (crate::walk::RIDES * BANK_SAFE / pitch(ends, far).max(0.05)).min(0.3)
}

/// How much of `walk::RIDES` a bank box's own riser may be.
pub const BANK_SAFE: f32 = 0.8;
pub const BANK_BANDS: usize = 3;

/// Where the bank begins and ends, as shares along the run.
///
/// It starts where the deck's underside leaves the ground and stops where
/// the deck clears your head, which are the two heights the bank is for.
/// **Said once**, because the drawing and the boxes that stop you both want
/// it and two lists of one thing drift.
pub fn bank_runs(far: f32) -> (f32, f32) {
    (
        -BANK_AHEAD / grown(far).0.max(1e-3),
        along_at(BANK_CLEAR, far),
    )
}

/// How far along the run the deck stands `y` high: the inverse of [`high`].
pub fn along_at(y: f32, far: f32) -> f32 {
    let far = far.clamp(0.0, 1.0);

    if far <= 0.0 {
        return 0.0;
    }

    let cos = (1.0 - 2.0 * y / RISE).clamp(-1.0, 1.0);
    // **Through `CLIMBS` as well, or this is not the inverse.** It was the
    // easing's inverse alone, and holding the climb back on 2026-12-17 made
    // the two disagree at once: the bank, which begins and ends at two
    // heights read through here, came back empty, and three of its own
    // tests said so. A curve and its inverse are one thing written twice
    // and the only way to keep them one is to change them together.
    let along = (cos.acos() / std::f32::consts::PI).powf(1.0 / CLIMBS);
    // **And back through the landings, which is the other half of the
    // same lesson.** The comment above was written when holding the
    // climb back made the curve and its inverse disagree. Flattening
    // every head did it again: the bank came back the wrong length, the
    // rail ran out where the deck was still on the ground, a kerb
    // vertex faced nowhere, and the billows stood three hundred metres
    // under their own cloud. A curve and its inverse are one thing
    // written twice.
    let out = unlanded(LEVELS_AT * along);
    // **And back out of the finished run into this one.** Spec 0425:
    // `high` reads the finished shape a share `along * far` of the way
    // out, so its inverse gives a share of the finished run and has to
    // be divided by the reach to say where that is on the deck that
    // stands.
    (out / far).clamp(0.0, 1.0)
}

/// The warp [`landings`] puts on the run, undone.
///
/// **Walked rather than solved.** A share less a sine of that share
/// has no inverse in closed form. It rises strictly, so thirty
/// halvings of nought to one land inside a billionth of the run, which
/// out there is a thousandth of a millimetre.
pub(crate) fn unlanded(warped: f32) -> f32 {
    let warped = warped.clamp(0.0, 1.0);
    let (mut under, mut over) = (0.0_f32, 1.0_f32);

    for _ in 0..30 {
        let between = (under + over) * 0.5;

        match landings(between) < warped {
            true => under = between,
            false => over = between,
        }
    }

    (under + over) * 0.5
}

/// The earth the bridge comes out of. Spec 0117.
///
/// **Because a ramp rising out of a field has a stretch that is a wall.**
/// Jake walked at the deck from the side on 2026-11-18 and stopped dead:
/// where the deck is between knee and head height its edge is a floating
/// slab, too high to step over and too low to duck under, and there is
/// nothing to say so. The curve cannot fix it, since `high` eases out of
/// the ground on purpose. That stretch is five metres long now rather
/// than nineteen, since the deck clears your head almost at once, but a
/// five metre wall is still a wall and the answer to it has not changed.
///
/// So the stretch stays and is given a reason. The earth is banked against
/// both sides and fills the gap under the deck, so the bridge grows out of
/// the ground rather than hovering over it, and the thing stopping you is
/// a bank you can see.
///
/// **It ends where the deck clears your head.** Past that you walk under
/// the bridge, which is worth being able to do, so the bank has no reason
/// to go further.
///
/// **A wedge and not a block.** The first build pushed one box a step,
/// full height out to the toe, which is a two metre wall standing where
/// the drawing is an inch of gravel: the invisible face this building has
/// been caught by three times. Each step is bands across instead, and
/// every band is as high as the drawn surface at its outer edge and so
/// never higher than what you can see.
pub fn abutment(reaches: f32, reach: f32) -> Vec<Aabb> {
    let foot = foot(reaches);
    let reach = reach.clamp(0.0, 1.0);
    let (begins, ends) = bank_runs(reach);
    let ends = ends.min(1.0);

    if ends <= begins {
        return Vec::new();
    }

    let half = WIDE * 0.5;
    let long = bank_long(reach);
    let steps = ((ends - begins) * RUN / long).ceil() as usize;
    let mut out = Vec::new();

    for step in 0..steps {
        let from = begins + step as f32 * long / RUN;
        let to = (begins + (step + 1) as f32 * long / RUN).min(ends);
        // **The lower end of the two, and that way round on purpose.** The
        // deck's underside rises along the box, so a box as high as the
        // bank's taller end stands through the deck at its shorter one,
        // which `the_bank_stops_under_the_deck` catches. The other way
        // round leaves the box a riser under the drawn surface, and at
        // `BANK_LONG` along a slope of a quarter that riser is 0.08:
        // inside `walk::RIDES`, so it is walked rather than stepped.
        let top = bank_high(to, reach).min(bank_high(from, reach));

        // **The apron is walked over and not stopped at.** A bed of
        // gravel a hand deep is under `crate::walk::RIDES`, so boxes for
        // it would be boxes nothing can touch, and there are a hundred
        // and fifty of them. Only the stretch that actually stands in
        // your way gets a collider.
        if top <= BANK_LEAST + 1e-3 {
            continue;
        }

        // **Out to the narrowest the edge ever wanders, and no further.**
        // The drawing's own spread is `bank_spread`, which the rim pulls in
        // by up to `BANK_RAGGED`: tile the boxes out to the widest of those
        // and the bands past the wander stand in grass. So they stop at the
        // narrowest, and what nothing stops you walking into is the last
        // hand's breadth of the toe, which is ankle height and gravel.
        let spread = top * BANK_SLOPE * (1.0 - BANK_RAGGED);
        let (near, far) = (foot.x - to * RUN, foot.x - from * RUN);

        for band in 0..=BANK_BANDS {
            let step = spread / BANK_BANDS as f32;
            let (inner, outer) = if band == 0 {
                (0.0, half)
            } else {
                let from = half + step * (band - 1) as f32;

                (from, from + step)
            };
            // as high as the drawn surface at the band's outer edge, so a
            // band is never higher than what you can see of it
            let stands = if band == 0 {
                top
            } else {
                bank_profile(top, top, spread, outer)
            };

            if stands <= 0.0 {
                continue;
            }

            // **Band nought is one box across the whole deck, not a half.**
            // Written as `inner = 0.0` and mirrored only for the bands
            // outside it, the box under the deck ran from the middle to
            // the near edge and the other three metres had no collider at
            // all: a lane down the whole length of the bank that you drop
            // into. Jake, 2026-11-18, stuck coming up from under.
            let (south, north) = if band == 0 {
                (-outer, outer)
            } else {
                (inner, outer)
            };

            // up to the deck's own underside, never into it: two faces in
            // one plane is the fault this building has found seven times
            out.push(Aabb::new(
                vec3(near, foot.y - BANK_UNDER, foot.z + south),
                vec3(far, foot.y + stands, foot.z + north),
            ));

            if band > 0 {
                out.push(Aabb::new(
                    vec3(near, foot.y - BANK_UNDER, foot.z - outer),
                    vec3(far, foot.y + stands, foot.z - inner),
                ));
            }
        }
    }

    out
}

/// How high the earth stands a share `along` out, which is under the deck
/// and falling away as the deck lifts clear of your head.
///
/// **It dies back rather than ending in a cliff.** The bank is there for
/// the stretch you cannot pass, and at `BANK_CLEAR` you can walk under
/// instead, so it has no business standing two metres tall and stopping
/// dead. Over the last of its run it comes back down to the field.
///
/// **And it stops short of the soffit by [`BANK_SHY`].** Written as
/// `high(along) - DEEP` the bank's flat top is the deck's underside, the
/// same plane exactly, which is the fault this building has found seven
/// times and found again here: Jake, 2026-11-18, standing at the foot with
/// grey bars lying across the rainbow. The bars move when you move, which
/// is the tell. The bank has no reason to touch the deck; it has to fill
/// the gap, and a hand's breadth of air does that just as well.
pub fn bank_high(along: f32, far: f32) -> f32 {
    let (begins, ends) = bank_runs(far);

    if !(begins..=ends).contains(&along) {
        return 0.0;
    }

    let under = bank_under(along, far);
    let stands = BANK_CLEAR - DEEP - BANK_SHY;

    if under >= stands {
        return 0.0;
    }

    // **Never less than a bed of it.** Before the deck's underside leaves
    // the ground there is nothing to fill, and the bank used to start
    // there: six and a half metres of ramp lying on bare grass with
    // nothing to say where the bridge began. Jake, 2026-11-18, asked at
    // the foot: the ramp doesn't make sense. So the gravel runs the whole
    // way and a little past the foot, and the shallowest it ever lies is
    // a hand's depth, which is a threshold you walk onto rather than a
    // step you climb: `crate::walk::RIDES` is deeper than this.
    let top = under.max(BANK_LEAST);
    // full under the low stretch, then eased down over the last third of it
    let dying = ((stands - under) / (stands * BANK_DIES)).min(1.0);
    // **And come up out of nothing at the front, not start in a cut.**
    // The far end dies back; the near end stopped dead, so the bed ended
    // in a straight line of gravel across the grass a few paces in front
    // of the foot.
    let coming = ((along - begins) * RUN / BANK_EDGE).clamp(0.0, 1.0);

    top * dying * coming
}

/// How high the bank lies under the deck, which is the deck's own
/// underside less [`BANK_SHY`] and is below the field over the first
/// stretch, where the deck has not left the ground yet.
///
/// **Its own function, because the apron made the two different.** Out
/// past the deck's edge the gravel never lies thinner than
/// [`BANK_LEAST`]; under the deck it follows the soffit down and is
/// buried, which is right: raising it to the apron's depth there would
/// put gravel over the first three metres of the rainbow.
pub fn bank_under(along: f32, far: f32) -> f32 {
    high(along, far) - DEEP - BANK_SHY
}

/// How high the bank stands `out` metres from the middle of the deck, where
/// it is `top` high under the deck and spreads `spread` past the deck's own
/// edge. Zero at its toe, flat under the deck, and eased between.
pub fn bank_profile(under: f32, top: f32, spread: f32, out: f32) -> f32 {
    let half = WIDE * 0.5;

    if out <= half {
        return under;
    }

    if spread <= 0.0 {
        return 0.0;
    }

    let down = ((out - half) / spread).clamp(0.0, 1.0);

    top * (1.0 - down * down)
}

/// How far out the bank's edge wanders a share `along` into the run, as a
/// share of its spread.
///
/// **No one wave allowed to carry it**, which is `mound_rim`'s lesson one
/// object along: three big lobes down a bank is a shape, and what is wanted
/// is an edge with no shape at all. Four small waves, none of them large,
/// and their shares add to one so the narrowest it ever runs is a number
/// rather than a guess.
pub fn bank_rim(along: f32, far: f32) -> f32 {
    // **In turns of the bank's own length, not in metres of the deck's
    // run.** The four waves were picked against a bank nineteen metres
    // long, which is what it was while the deck topped out at twenty six:
    // the slowest of them turned two and a half times over it. The bank
    // runs from the foot to where the deck clears your head, and at
    // fifteen hundred metres the deck clears your head in five, so that
    // wave no longer fitted inside the bank at all and the edge became
    // one big lobe, which is the thing this was written to keep out. Said
    // in turns, the edge is the same edge at any height.
    let (begins, ends) = bank_runs(far);
    let turns = ((along - begins) / (ends - begins)).clamp(0.0, 1.0) * std::f32::consts::TAU;
    let wobble = (turns * 2.7).sin() * 0.27
        + (turns * 7.0 + 1.7).sin() * 0.31
        + (turns * 14.0 + 0.5).sin() * 0.25
        + (turns * 27.5 + 2.4).sin() * 0.17;

    1.0 - BANK_RAGGED * (0.5 + wobble * 0.5)
}

/// How far past the deck's edge the bank reaches a share `along` into the
/// run, and how high its surface stands `across` metres from the middle.
///
/// **The one account of its shape.** The surface is drawn from these and
/// the boxes that stop you are checked against them, which is the only way
/// `nothing_stops_you_higher_than_the_bank_is_drawn` tests anything: a test
/// against a second copy of the arithmetic passes whatever the copy says.
pub fn bank_spread(along: f32, far: f32) -> f32 {
    let (begins, ends) = bank_runs(far);

    if !(begins..=ends).contains(&along) {
        return 0.0;
    }

    (BANK_APRON + bank_high(along, far) * BANK_SLOPE) * bank_rim(along, far)
}

pub fn bank_at(along: f32, across: f32, far: f32) -> f32 {
    let top = bank_high(along, far);
    // **In front of the foot the bed runs right across.** Past that it
    // keeps to the soffit and is buried, which is what stops gravel lying
    // over the first stretch of the rainbow; but there is no deck in front
    // of the foot to lie under, and keeping it down there left a six metre
    // lane of bare grass with the tufts already taken out of it, which
    // `the_field_is_drawn` caught because that picture is taken standing
    // on this exact spot.
    // **Onto the soffit only once there is a deck overhead to hide it.**
    // The bed's middle follows the deck's underside, and the underside is
    // below the field for the first six metres: taken there from the foot
    // it put the middle of the bed under the ground, and what you saw was
    // the field's own grass in a six metre lane with a strip of gravel
    // down either side of it. Jake, 2026-11-18, standing in it: it's not
    // consistent.
    //
    // So the blend is keyed on how far the soffit stands over the field
    // rather than on how far along you are. Until it stands clear the bed
    // lies on the ground across its whole width, which buries the ramp's
    // first three metres, and that is the thing wanted: the ramp comes
    // out of the gravel rather than starting on top of it.
    let sunk = (high(along, far) - DEEP).max(0.0);
    let onto = (sunk / BANK_ONTO).clamp(0.0, 1.0);
    let inner = top * (1.0 - onto) + bank_under(along, far).min(top) * onto;

    bank_profile(inner, top, bank_spread(along, far), across)
}

/// The bank as one surface, the way `mound_mesh` is one surface.
///
/// **Faceted, and thinning to nothing at its rim.** The first build of this
/// was a smooth surface with a flat top and a slope each side, and
/// `MeshData::surface` works its normals out by sampling around each point:
/// at the kink where the slope meets the top the sampling straddles the
/// kink and the normal comes out wrong, which drew as dark bars lying
/// across the deck. `mound_mesh` had already solved this one object along,
/// with `garden::faceted` for the normals and a rim that thins rather than
/// steps. This is that, run along a line instead of around a stone.
///
/// **Stone and gravel, not turf.** Jake, 2026-11-18: sand and gravel and
/// rocks are what make sense as an abutment. The first build was the
/// field's own grass raised, which read as neither ground nor structure.
pub fn bank_mesh(reaches: f32, reach: f32) -> blitzkit::mesh::MeshData {
    let foot = foot(reaches);
    let reach = reach.clamp(0.0, 1.0);
    let half = WIDE * 0.5;
    let (begins, ends) = bank_runs(reach);
    let ends = ends.min(1.0);
    let stretch = (ends - begins).max(0.0);

    let mut mesh = crate::garden::faceted(blitzkit::mesh::MeshData::surface(
        BANK_ALONG,
        BANK_ACROSS,
        |u, v| {
            let along = begins + u * stretch;
            let spread = bank_spread(along, reach);
            let out = half + spread;
            let z = (v * 2.0 - 1.0) * out;
            let y = bank_at(along, z.abs(), reach);
            // and broken up on the way down, the way the mound is
            let down = if spread > 0.0 {
                ((z.abs() - half) / spread).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let rough = ((along * 90.0).sin() * (v * 17.0).sin()) * 0.05 * down;

            // carried onto the ground, per spec 0136. The bank is earth
            // banked against the foot, so it follows the ground it is
            // heaped on.
            crate::world::placed(vec3(foot.x - along * RUN, foot.y + y + rough, foot.z + z))
        },
    ));

    // **And the stone laid at a size, not stretched over the whole bank.**
    // `MeshData::surface` runs its uv nought to one whichever way, so one
    // granite picture covered ten metres by seven and drew as smears a
    // metre long. This is the cube's fault with a different shape: a
    // surface's texture is its own size however big the surface is.
    let along = stretch * RUN / BANK_STONE;
    let across = (WIDE + bank_reaches() * 2.0) / BANK_STONE;

    for vertex in &mut mesh.vertices {
        vertex.uv[0] *= along;
        vertex.uv[1] *= across;
    }

    mesh
}

/// The stone the bank is made of: how many texels across one tile of it,
/// how many stones are sown into that tile, how big the smallest and the
/// biggest are across their own middle, and how far the biggest stands
/// proud. Metres, all three of the last.
///
/// **Ballast and not road grit.** The village's path is chippings trodden
/// into earth, 8 to 34 millimetres across and 9 proud; this is what a
/// bridge is founded on, so the stones are the size of a fist and sit on
/// each other rather than in anything. Across a tile of
/// [`BANK_STONE`] metres, 1024 texels is a texel every 2.4 millimetres, so
/// a seven centimetre stone is thirty texels and carries a shape.
///
/// **And enough of them to cover it.** The path wants the earth between
/// its chips to show, because that is what makes it a track; a bed of
/// ballast is stone on stone with no ground left between, so this sows
/// until the gaps are the size of the stones and no bigger.
pub const BANK_TEXELS: u32 = 1024;
pub const BANK_STONES_SOWN: usize = 2600;
pub const STONE_SMALL: f32 = 0.035;
pub const STONE_BIG: f32 = 0.105;
pub const STONE_PROUD: f32 = 0.028;

/// A tile of ballast, as a field of heights and which stone owns each
/// texel.
///
/// **Sown rather than asked of every texel**, which is `village::grit_field`
/// one object along: the work is the area of the stones and not the area of
/// the tile times their number. Sown across the border too, by taking the
/// remainder, so a stone that runs off one edge arrives at the other and
/// the tile repeats without a seam.
fn stone_field() -> (Vec<f32>, Vec<f32>) {
    let many = BANK_TEXELS as usize;
    let per_metre = BANK_TEXELS as f32 / BANK_STONE;
    let mut high = vec![0.0f32; many * many];
    let mut whose = vec![0.0f32; many * many];
    // the same cheap hash the village sows its chips with, kept small for
    // the same reason: it is a sine of its arguments, and a float run out
    // to twenty thousand has no decimals left to tell one stone from the
    // next
    let speckle = |a: f32, b: f32| {
        let x = (a * 12.9898 + b * 78.233).sin() * 43758.547;

        x - x.floor()
    };

    for stone in 0..BANK_STONES_SOWN {
        let seed = stone as f32 * 0.097;
        let dice = speckle(seed, 4.1);
        // squared, so there are many small stones and few big ones: spread
        // evenly, every stone is nearly the biggest and a bed of them reads
        // as peas
        let wide = STONE_SMALL + (STONE_BIG - STONE_SMALL) * dice * dice;
        let proud = STONE_PROUD * (0.4 + 0.6 * wide / STONE_BIG);
        let (at_x, at_y) = (speckle(seed, 2.3), speckle(seed, 8.7));
        let own = speckle(seed, 6.9);
        // **And not round.** A stone that is as long as it is wide reads as
        // a pebble, and broken rock is nothing of the sort: each is given a
        // length and a lie of its own, so the bed is a jumble of angles
        // rather than a tray of eggs.
        let long = 0.7 + speckle(seed, 3.3) * 0.9;
        let turn = speckle(seed, 5.1) * std::f32::consts::TAU;
        let (c, sn) = (turn.cos(), turn.sin());

        let middle = |share: f32| (share * BANK_TEXELS as f32) as isize;
        let (mid_x, mid_y) = (middle(at_x), middle(at_y));
        let reach = (wide * long.max(1.0) * per_metre).ceil() as isize;

        for down in -reach..=reach {
            for along in -reach..=reach {
                // turned into the stone's own frame, so `long` stretches it
                // one way and not along the texture's axes
                let (u, v) = (along as f32, down as f32);
                let (a, b) = (u * c + v * sn, -u * sn + v * c);
                let far = ((a / long).hypot(b)) / (wide * per_metre);

                if far >= 1.0 {
                    continue;
                }

                // **A dome flattened at the top, not a hemisphere.** A
                // hemisphere's edge is a cliff, which the mips turn into a
                // ring, and its middle is a highlight that slides about.
                // This is `1 - far^2` the village found, shallower still
                // because ballast is broken faces rather than rolled pebbles.
                let stands = proud * (1.0 - far * far).powf(0.65);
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

    (high, whose)
}

/// The bank's stone, as a picture: granite, with each stone in the bed its
/// own shade of it.
///
/// **Off the same field as [`ballast_bumps`].** The colour and the shape
/// are two readings of one sowing, so a stone that is lit as proud is the
/// stone that is coloured, and `garden::granite`'s mottle stands in for
/// the grain inside each one.
pub fn ballast() -> blitzkit::texture::TextureData {
    let (high, whose) = stone_field();
    let many = BANK_TEXELS as usize;
    let mut pixels = Vec::with_capacity(many * many * 4);
    let [r, g, b] = crate::garden::STONE_TINT;

    for n in 0..many * many {
        // how high this texel stands in its own stone, which is what the
        // light would do to it if the shape were cut rather than painted:
        // a little of it in the colour as well stops a bed of one grey
        // reading as a photograph of gravel laid flat
        let up = (high[n] / STONE_PROUD).clamp(0.0, 1.0);
        // each stone its own shade, the way a tipped load is never one
        // colour, and the grain inside it on top of that
        let own = 0.78 + whose[n] * 0.44;
        let grain = (n as f32 * 0.6180339).fract() * crate::garden::STONE_GRAIN;
        // the shadowed crack between two stones, which is where a bed of
        // ballast gets its depth from
        let deep = 0.55 + 0.45 * up;
        let shade = (crate::garden::STONE * own + grain) * deep;

        for one in [shade * r, shade * g, shade * b] {
            pixels.push((one.clamp(0.0, 1.0) * 255.0).round() as u8);
        }

        pixels.push(255);
    }

    blitzkit::texture::TextureData::from_pixels(BANK_TEXELS, BANK_TEXELS, pixels)
}

/// And its shape, as a normal map in register with [`ballast`]. Spec 0110.
///
/// Wrapped, because this is a tile repeated down a bank rather than a face
/// laid on it once.
pub fn ballast_bumps() -> blitzkit::texture::TextureData {
    let (high, _) = stone_field();
    let many = BANK_TEXELS as usize;
    let per = BANK_STONE / BANK_TEXELS as f32;

    blitzkit::texture::TextureData::from_pixels(
        BANK_TEXELS,
        BANK_TEXELS,
        blitzkit::texture::normals_of(many, many, &high, per, per, true),
    )
}

/// How many metres of bank one granite picture covers.
///
/// Two and a half, which is near enough what the runestone's footing does
/// with the same picture: that mound is four metres across and takes one.
pub const BANK_STONE: f32 = 2.5;

/// The furthest the bank's edge can stand from the deck's own.
pub fn bank_reaches() -> f32 {
    (BANK_CLEAR - DEEP) * BANK_SLOPE
}

/// Whether a spot in the field is under the bank, and so is ground the
/// field has no business sowing anything on.
///
/// **Because the field does not know the bank is there.** `field::cover`
/// scatters its tufts, flowers and litter wherever the ground is open and
/// asks the village but never the bridge, so grass came up through the
/// gravel: the same fault as a flower through a cart's bed, which is the
/// case that note was written about. Jake saw it on 2026-11-18.
///
/// Read off `bank_spread`, which is also what the surface is drawn to, so
/// the keep-out is the bank's own footprint rather than a second guess at
/// where the bank is.
/// Whether a spot is on spec 0118's ledger, which is dressed stone and so
/// is not ground anything grows out of.
///
/// **The same fault a third time in one day.** Grass came up through the
/// bank's gravel and a piece of rubble came to rest on this slab, both
/// because the thing scattering did not know the thing was there.
pub fn on_the_ledger(reaches: f32, at: Vec3) -> bool {
    let (stone, _) = runestone_at(reaches);
    let (slab, _) = slab_at();

    (at.x - stone.x - slab.x).abs() < SLAB_LONG * 0.5 && (at.z - stone.z).abs() < SLAB_WIDE * 0.5
}

pub fn banked(reaches: f32, at: Vec3) -> bool {
    let foot = foot(reaches);
    let (begins, ends) = bank_runs(1.0);
    let along = (foot.x - at.x) / RUN;

    if !(begins..=ends).contains(&along) {
        return false;
    }

    (at.z - foot.z).abs() <= WIDE * 0.5 + bank_spread(along, 1.0)
}

/// The loose stone lying on the bank: where each piece sits, how big it is
/// and which way round.
///
/// **Because a smooth grey surface is a smooth grey surface.** The bank
/// came back from Jake on 2026-11-18 as stone that did not quite land, and
/// this is the lesson `rubble` already wrote one object along: what makes
/// ground read as gravel is pieces of it, and a raised surface with a
/// stone picture on it is a raised surface with a stone picture on it.
///
/// Coarsest at the toe and finest up against the deck, which is the way
/// round `rubble` is not, and for the opposite reason: there is no collar
/// here to pack. This is spoil tipped against an abutment, so what rolls
/// is what reaches the bottom.
/// Which way the bank's surface faces at a point on it.
///
/// **Worked off [`bank_at`] rather than written out**, which is the only
/// way it stays the same shape as the thing it is a normal to: the surface
/// is drawn from that function and the boxes that stop you are checked
/// against it.
pub fn bank_up(along: f32, across: f32) -> Vec3 {
    // a hand's breadth either way, which is coarse enough to read the
    // bank's shape and not its mottling
    let step = 0.25;
    let run = step / RUN;
    let fall = bank_at(along + run, across, 1.0) - bank_at(along - run, across, 1.0);
    let tilt = bank_at(along, across + step, 1.0) - bank_at(along, across - step, 1.0);

    // the run goes west, so a rise with `along` is a fall in x
    vec3(fall, 2.0 * step, -tilt).normalize_or_zero()
}

pub fn bank_stones(reaches: f32, reach: f32) -> Vec<(Vec3, Vec3, glam::Quat)> {
    let foot = foot(reaches);
    let reach = reach.clamp(0.0, 1.0);
    let (begins, ends) = bank_runs(reach);
    let ends = ends.min(1.0);

    if ends <= begins {
        return Vec::new();
    }

    let half = WIDE * 0.5;
    let mut state = 0xB0FF_u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;

        state
    };
    let roll = |v: u32| (v % 10_000) as f32 / 10_000.0;
    let mut out = Vec::with_capacity(BANK_STONES);

    for _ in 0..BANK_STONES {
        let along = begins + roll(next()) * (ends - begins);
        let spread = bank_spread(along, reach);
        // **Out past the deck's edge, which is all of it you can see.**
        // Under the deck the bank is a flat top in shadow and anything
        // lying on it is hidden by the deck itself.
        let share = roll(next());
        // **From the deck's own edge outward.** Spread from the middle
        // instead, nine pieces in ten lay under the deck, where the deck
        // itself hides them: the gravel reads as gravel only where it is
        // out in the open beside the kerb.
        let out_by = half * 0.94 + share * (half * 0.06 + spread);
        let side = if roll(next()) < 0.5 { -1.0 } else { 1.0 };
        let across = (0.09 + share * 0.17) * (0.7 + roll(next()) * 0.8);
        let z = foot.z + side * out_by;
        // sitting into the bank by about a third of itself, which is what
        // stops them reading as dropped
        let up = foot.y + bank_at(along, out_by, reach) - across * 0.34;

        out.push((
            vec3(foot.x - along * RUN, up, z),
            vec3(
                across,
                across * (0.45 + roll(next()) * 0.4),
                across * (0.8 + roll(next()) * 0.6),
            ),
            // **Laid on the bank and not on the world.** Turned about its
            // own up alone, a flat stone keeps a level top however steep
            // the ground under it: once the bank was banked against the
            // deck's side rather than stopped under it, two hundred of
            // them read as pale plates laid up a slope, because a level
            // face is the one that catches a low sun. So each is tipped
            // onto the bank it sits in first, and spun on that.
            glam::Quat::from_rotation_arc(Vec3::Y, bank_up(along, out_by * side))
                * glam::Quat::from_rotation_y(roll(next()) * std::f32::consts::TAU),
        ));
    }

    out
}

/// How many pieces lie on it.
///
/// **Two hundred and forty over ten metres of bank each side.** The
/// runestone's footing is a hundred and sixty over four metres across, and
/// this has to read as gravel from the same distance.
pub const BANK_STONES: usize = 240;

/// How bright the underside is against the top, and how much of what is
/// behind it comes through.
///
/// **You ride this looking at its belly.** Your eye is `EYE` over a deck
/// standing at eighty-six degrees, so half a metre ahead the deck is above
/// you and stays above you the rest of the way: from the foot on, almost
/// the whole view is the underside, with a band of the top at the crest.
/// Drawn at the same `glow` as the top, which is what it was until
/// 2026-11-11, the two read as two ribbons lying on each other and the band
/// at the crest reads as a ledge. Jake, with a picture: the bridge has a
/// slight ledge, looks like a glitch.
///
/// **Dimmer and seen through, rather than either alone.** Dark alone makes
/// the climb a black hump with a rainbow sliver on it, which throws away
/// the thing worth walking up. Clear alone is an invisible bridge. Together
/// the belly stays a rainbow, the top is plainly brighter, and the landing
/// and its lit outbuildings come up through the deck while you are still
/// climbing, which turns the arrival into something you watch rather than
/// something that appears over a crest.
///
/// **Picked twice, both times off pictures side by side.** The first pair
/// was 0.34 and 0.52, chosen when the bridge was twenty-six metres tall
/// and seen against the field. Spec 0296 made it fifteen hundred, which
/// puts the whole of it against sky, and against sky that pair was a
/// washed thread. Jake, from the foot: *the bridge is too dim. It should
/// be transparent but not so thin.* Four more, and this is between the
/// third and the fourth.
///
/// **It is not the haze.** That was the first guess and it was wrong:
/// drawn as an airless mesh, which is the engine's own way of leaving the
/// air out, the frame moved by half a per cent. Either of these moves it
/// by three.
/// **A ladder and not a pair**, per Jake, 2026-12-14: *make it adjustable,
/// like the stones we did earlier so i can play with it without your
/// screenshots.* Spec 0124's street is the shape of it: rungs in the
/// source, a key that walks them, and the plate saying which one you are
/// standing on, so the answer comes back as a number he read rather than a
/// picture I chose.
///
/// **The top rung is the rule's own ceiling and not a guess that ran out.**
/// `the_belly_is_dimmer_than_the_top_and_still_a_rainbow` holds the belly
/// under three quarters of the top's brightness and under four fifths
/// through, because a belly as bright as the top reads as a ledge at the
/// crest, which was Jake's own complaint in November. The sixth rung sits
/// just inside both. Past it the two strips stop being two.
pub struct Look {
    pub lit: f32,
    pub see: f32,
    /// How much of what is behind a kerb comes through it.
    ///
    /// **Because the deck is light and its rails were masonry.** Spec
    /// 0292. Jake, looking up at the bridge from the field: *the ramps
    /// could be roughly as transparent as the bridge itself.* What you see
    /// from under the arc is the underside, which is [`Look::see`]
    /// through, with two solid rails flaring down to the ground either
    /// side of it; and the lowest spans wear the first rooms' colours,
    /// which are the dark ones, so those rails read as two black ramps
    /// with a rainbow washed between them.
    ///
    /// **Not [`Look::see`] itself.** They are the same question asked of
    /// two surfaces and the answers only happen to be near each other: the
    /// belly is a rainbow seen from the wrong side and a kerb is a strip
    /// of one room's colour. A kerb a shade more solid than the deck still
    /// reads as the edge of something, which is what a kerb is for. Which
    /// is why it rides on the rung rather than being a dial of its own:
    /// two independent answers that must nonetheless stay in that order
    /// are two ways to walk the dial into a setting that is wrong, and
    /// `the_rails_are_seen_through_and_still_read_as_rails` reads every
    /// rung rather than the one it starts on.
    pub kerb: f32,
}

pub const LOOKS: [Look; 6] = [
    Look {
        lit: 0.34,
        see: 0.52,
        kerb: 0.62,
    },
    Look {
        lit: 0.44,
        see: 0.58,
        kerb: 0.68,
    },
    Look {
        lit: 0.53,
        see: 0.63,
        kerb: 0.73,
    },
    Look {
        lit: 0.61,
        see: 0.68,
        kerb: 0.78,
    },
    Look {
        lit: 0.68,
        see: 0.73,
        kerb: 0.82,
    },
    Look {
        lit: 0.74,
        see: 0.78,
        kerb: 0.86,
    },
];

/// **Which rung the bridge is drawn at** when nothing has touched it. The
/// sixth, which is both where Jake pointed and as far as the rule above
/// allows, and those two agreeing is luck rather than a reason.
pub const LOOK_RUNG: usize = 5;

/// What the underside is multiplied by, which is [`glow`] dimmed and let
/// through.
///
/// **Not `glow() * look.lit` alone.** That scales the alpha with the colour, so
/// one number would be setting both and they are not the same question. The
/// first build of this did exactly that and came out at 0.18 clear by
/// accident, which is how the idea turned up at all.
pub fn soffit_glow(look: &Look) -> Vec4 {
    let lit = glow() * look.lit;

    Vec4::new(lit.x, lit.y, lit.z, look.see)
}

/// What a painted kerb is multiplied by: the tint that tints nothing, let
/// through.
///
/// **The colour stays white**, per `aim::AS_PAINTED`. The picture is the
/// cellar's own colour and anything but white here would be the building
/// having a second opinion about it. White times [`KERB_GLOWS`], which is
/// a brightness and not a tint, so nothing about the hue moves.
pub fn kerb_paint(look: &Look) -> Vec4 {
    let painted = crate::aim::AS_PAINTED * KERB_GLOWS;

    Vec4::new(painted.x, painted.y, painted.z, look.kerb)
}

/// How far over one the rail is lifted as a whole.
///
/// **Here and not in the picture, because a texel stops at one.** Each
/// span's colour is a byte in `span_colours`, so anything written there
/// over one is clamped: raised in the strip, every span came out white and
/// spec 0118's record of which room paid for which span was gone. The hue
/// is the picture's and the brightness is this.
///
/// **And over one, so a rail reads against the road rather than beside
/// it.** It was over one for a different and wrong reason, written here
/// on 2026-12-15 after Jake said *they're black*: that colour past one
/// in this engine glows with no light on it, so the rail at a little
/// over one would hold its own at dusk. It does not. A multiplier is a
/// multiplier, self-illumination in this engine is the explicit `glow`
/// of spec 0105, and this is drawn through a path that had none. Jake,
/// 2026-12-19, standing on the deck at night: *why purple barriers and
/// then black?* Measured on his own frame, the rail went 48 at night
/// against 116 by day; at 2.66 it went 61 against 142, still tracking
/// the hour. See [`KERB_GIVES_OFF`], which is the part that was
/// missing.
///
/// One other thing this must not be: a span's colour is a byte in
/// [`span_colours`], so anything written there over one is clamped.
/// Raised in the strip, every span came out white and spec 0118's
/// record of which room paid for which was gone. The hue is the
/// picture's and the brightness is this.
pub const KERB_GLOWS: f32 = 1.7;

/// How much of its own colour the rail gives off before anything shines
/// on it, per spec 0105.
///
/// **Because the road makes its own light and the rail did not.** That
/// is the whole of what Jake saw: two stretches of the same violet, one
/// at (24, 0, 77) where the sky still reached it and one at (11, 1, 34)
/// where it did not, which on his screen is a purple rail and then a
/// black one.
///
/// Picked by eye off his frame, which is the only way a brightness gets
/// picked. At 0.35 the night rail came to 139 against a road at 36 to
/// 44 and was the brightest thing on the bridge, which is the opposite
/// fault and the one spec 0292 is careful about. At this it comes to 93
/// and keeps its hue after dark without taking the road's place.
pub const KERB_GIVES_OFF: f32 = 0.12;

/// Said as a call so the test that holds it is a test. `clippy` folds an
/// assertion on a constant and refuses it, which is right: what it is
/// pointing at is that the number cannot be wrong, only the choice can.
pub fn kerb_glow() -> f32 {
    KERB_GIVES_OFF
}

/// The underside of that ribbon, which is drawn by itself so it can be
/// dimmer than the top. See [`Look::lit`].
pub fn soffit_mesh(reaches: f32, reach: f32) -> blitzkit::mesh::MeshData {
    ribbon(reaches, true, 0.0, reach)
}

/// The deck's strips: the underside when `soffit`, and the top and the two
/// edges when not.
fn ribbon(reaches: f32, soffit: bool, from: f32, to: f32) -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    // **From a share of the way out, so the part nobody has built yet
    // is the same sweep as the part they have.** Spec 0426. `from` is
    // nought for the bridge itself and the reach for the ghost of what
    // is coming, and the two meet exactly because spec 0425 put the
    // laid deck on the finished curve.
    let along: Vec<Vec3> = if from <= 0.0 {
        stations(reaches, to)
    } else {
        let mut shares = vec![from];

        shares.extend(
            stations_along(reaches, to)
                .into_iter()
                .filter(|one| *one > from),
        );
        shares
            .into_iter()
            .map(|one| deck_at(reaches, one, to))
            .collect()
    };
    let half = WIDE * 0.5;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // the four strips, as which corner of the cross-section each runs
    // between and which way it looks. The corners are numbered round it:
    // 0 top south, 1 top north, 2 under north, 3 under south.
    let strips: [(usize, usize, i32); 4] = [(0, 1, 0), (1, 2, 1), (2, 3, 2), (3, 0, 3)];
    // **Split by which way the strip looks and not by its place in the
    // list.** `2` is the one whose normal is `-over`, which is the whole of
    // what makes it the underside, and a strip reordered here would carry
    // its own answer with it.
    let want: Vec<(usize, usize, i32)> = strips
        .iter()
        .copied()
        .filter(|(_, _, looks)| (*looks == 2) == soffit)
        .collect();

    for (near, far, looks) in want {
        let first = vertices.len() as u32;

        for middle in along.iter() {
            // how the deck lies here, which is the slope of the curve: the
            // cross-section stands square to it rather than square to the
            // world, or the deck is thicker where it is steeper
            // **Where this station actually is along the run**, and not
            // its place in the list over the count there used to be.
            // Spec 0117 cuts the deck at the reach, so the last station
            // is wherever that falls and the two stopped agreeing: the
            // cross-section at the cut end stood at the wrong pitch and
            // the rainbow's mapping ran short. Spec 0420 took the count
            // away entirely, so a station's place in the list says even
            // less about where it is than it used to.
            let run = grown(to).0.max(1e-3);
            let along_run = (foot(reaches).x - middle.x) / run;
            let slope = pitch(along_run, to);
            let over = vec3(slope, 1.0, 0.0).normalize();
            let under = *middle - over * DEEP;

            let corner = |which: usize| match which {
                0 => *middle - Vec3::Z * half,
                1 => *middle + Vec3::Z * half,
                2 => under + Vec3::Z * half,
                _ => under - Vec3::Z * half,
            };
            // across the width, so the picture lies the same way on the
            // top, the underside and both edges
            let across = |which: usize| if which == 1 || which == 2 { 1.0 } else { 0.0 };
            let normal = match looks {
                0 => over,
                1 => Vec3::Z,
                2 => -over,
                _ => -Vec3::Z,
            };
            let down = along_run;

            for which in [near, far] {
                // **Carried onto the ground, which under a hundred
                // metres of bridge is not flat.** Spec 0136, and Jake's
                // own decision that the bridge leans with the ground
                // rather than standing level on a curve. The deck runs
                // very nearly along a radius of the map's own chart, and
                // that chart keeps distance along a radius exactly, so a
                // station `along` metres out is `along` metres of ground.
                //
                // The normal is turned with it. Left in the world's
                // frame, the deck would shade as though it lay flat and
                // the far half of it would be lit from under.
                let put = crate::world::placed(corner(which));
                let normal = crate::world::stands_at(put) * normal;

                vertices.push(Vertex::new(
                    [put.x, put.y, put.z],
                    [normal.x, normal.y, normal.z],
                    [across(which), down],
                ));
            }
        }

        // **One quad between each pair of stations, and not a counted
        // number of them.** This counted pieces while the loop above
        // walked the stations, and a truncated deck has fewer: it
        // indexed two vertices past the end of its own list and the
        // engine panicked building the tree over it.
        for at in 0..along.len().saturating_sub(1) as u32 {
            let one = first + at * 2;

            indices.extend([one, one + 1, one + 3, one, one + 3, one + 2]);
        }
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

/// The landing at the top: how far it runs on past the deck, how wide it is
/// across, and how thick its slab is.
///
/// **Twenty-two across against the deck's six, and fourteen deep.** Spec
/// 0428. It was ten by seven, on the grounds that two metres either side
/// of the road is the difference you feel underfoot and three strides is
/// room to turn round and look back. That was the right argument for a
/// platform and the wrong one for a place: a 7.2 metre gantry straddles
/// it, so ten across left 1.4 either side of the crane and seven deep
/// was the crane and nothing else. Jake, arriving there: *can you see how
/// this is a confusing place to land as a user on the bridge?*
///
/// At this size the crane has the middle, the waystation has the north
/// side with two metres between them, and the way west to Valhalla is
/// still clear down the line you arrive on.
pub const LANDING_OUT: f32 = 9.0;
pub const LANDING_WIDE: f32 = 22.0;
pub const LANDING_DEEP: f32 = 0.5;

/// The parapet round it: how high it stands over the landing and how thick.
///
/// **Low, because it is a kerb and not a wall.** What it is for is that a
/// slab twenty-six metres up with nothing round it is a diving board, and
/// that a platform with an edge reads as somewhere to stand. Head height
/// would take away the view, which is the prize.
pub const RAIL_UP: f32 = 0.62;
pub const RAIL_THICK: f32 = 0.34;

/// How wide the way through the far parapet is.
///
/// **Because spec 0056 is through there.** The parapet was built on three
/// sides to stop somebody walking off a twenty-six metre drop, which it
/// does, and that included the side Valhalla is on: the walk test for
/// getting across fetched up eight tenths of a metre short of the edge,
/// against the rail. A gate with no gap in it is a wall.
///
/// On the line you walk in on, so the deck, the gap and the hall's door
/// are one straight way through.
pub const WAY_WIDE: f32 = 3.0;

/// Where the head of the work is: the far end of what has been laid.
///
/// **One place, because four things ask it.** The landing stands here, the
/// ride hands you over here, the map that carries the landing onto the
/// globe turns about here, and the collider for all of it is anchored
/// here. Written out at any one of them, a span winding in would move some
/// of those and not the others.
///
/// At `far` of one this is [`top`], which is what it was before spec 0117
/// gave the head a landing of its own.
pub fn head(reaches: f32, far: f32) -> Vec3 {
    deck_at(reaches, 1.0, far)
}

/// Where the top of the deck is: the far end of the run, at full height.
pub fn top(reaches: f32) -> Vec3 {
    head(reaches, 1.0)
}

/// The landing, as its slab and the three sides of parapet round it.
///
/// **At the head of the work, and not only at the top.** Spec 0117 as
/// amended 2026-12-19. The deck is laid a span at a time and for five of
/// its six lengths it ended in a cut face at sixty-six degrees with
/// nothing on it: Jake rode to it twice, stood turning on the spot, and
/// both times went looking from the air for what he was standing on.
/// `LEVELS_AT` already says why the finished deck flattens before its
/// top, that arriving somewhere is standing on it, and the head of the
/// work is somewhere you arrive at five times before you arrive at the
/// last one.
///
/// **The same pieces either way**, because it is the same thing: a slab
/// you stand on with a kerb round the sides you did not come in over. It
/// is the building's own account of an arrival and not a sign saying one.
///
/// **Closed where the way through will be, until there is somewhere to go
/// through it to.** The finished landing's west parapet is in two pieces
/// with `WAY_WIDE` between them, which is spec 0056's way to Valhalla.
/// Until the last span is in there is nothing past the west edge but air,
/// so that run is one piece. The gap opening is what says the work is
/// done, which is a better end to the climb than a landing appearing.
///
/// **It laps the deck rather than meeting it.** Two faces at the walking
/// surface stop a walk dead and `walk` reports nothing whatever, which this
/// building has been caught by three times in one day before now. The slab
/// runs back under the last stretch of deck by a tread's length. That lap
/// works at every reach and not only at the level top, because a tread is
/// a box that tops out at the deck's height at its *far* end: the last one
/// is flat at `high(far)` for its whole half metre however steeply the
/// deck is climbing through it.
/// The landing's own slab, which is the floor of it.
///
/// **Said apart from the rest of [`landing`] since spec 0319**, because
/// something outside wanted the floor and not the parapet: `noise` asks
/// it to tell the stone at the top of the bridge from the grass of the
/// steading it stands in.
pub fn slab(reaches: f32, far: f32) -> Aabb {
    let head = head(reaches, far);

    Aabb::new(
        vec3(
            head.x - LANDING_OUT,
            head.y - LANDING_DEEP,
            head.z - LANDING_WIDE * 0.5,
        ),
        vec3(head.x + TREAD, head.y, head.z + LANDING_WIDE * 0.5),
    )
}

/// What the picture of it and `--go` both call it.
pub const SLUG: &str = "bridge";

/// How far back from the foot you stand to look at the whole of it, and
/// how far along the deck you aim.
///
/// Sixteen metres because the way out of the garden is only eighteen
/// long: past that is the garden's wall framing the bridge through a
/// gap. A third of the way along because from the ground the whole
/// bridge subtends about twelve degrees, so where the camera points
/// decides whether it sits in the frame or under it, and aimed at the
/// landing it sat on the bottom edge under an empty sky.
pub const SEEN_FROM: f32 = 16.0;
pub const SEEN_AT: f32 = 0.30;

/// Where to stand to see the bridge, and where to look: the pose behind
/// both `media/rooms/bridge.png` and `--go bridge`.
///
/// **Taken off the arc that stands and not the finished one.** Jake,
/// 2026-12-19, having been stood there at one span: the aim was written
/// against `RUN` and `high(.., 1.0)`, 360 metres out and 433 up, so at
/// every stage but the last you faced empty sky with the work on the
/// bottom edge of the frame. The picture is taken at the end and asks
/// for `1.0`, which is the same answer it always gave; the landmark asks
/// with whatever stands.
pub fn seen_from(reaches: f32, far: f32) -> (Vec3, Vec3) {
    let foot = foot(reaches);

    (
        foot + vec3(SEEN_FROM, 0.0, 0.0),
        vec3(foot.x - SEEN_AT * grown(far).0, high(SEEN_AT, far), foot.z),
    )
}

/// How far along the deck the head is photographed from, how far over
/// it the eye stands, and how far over the head it looks.
///
/// **Because the site has no picture of the top.**
/// [`seen_from`] stands in the village 1,300 metres off, where Bifröst
/// is a spire a few pixels across and everything at its head is one
/// pixel: the landing, its ironwork, the parapet, the way through and
/// the cloud the deck cuts are none of them in it. That picture is the
/// right picture of the whole and Jake keeps it; this is the other one.
///
/// Taken from the deck rather than from the air beside it, because the
/// deck is where anybody arrives and the road running away under you
/// is half of what the place is.
/// The hour Bifröst is photographed at, where the garden and the pond
/// take `rooms::OUTSIDE_AT`.
///
/// **Its own, because the subject is light.** Jake, 2026-12-21: *give
/// the bridge its own hour, in fact each probably has a best version
/// depending on the time.* At 0.28, which is early afternoon, the
/// deck is a pale line against a pale sky and the thing you are meant
/// to be looking at is the faintest part of the picture. At 0.48 the
/// sun is on the horizon behind the village, the sky goes orange under
/// purple, and the rainbow is the brightest thing in the frame.
///
/// Rendered at 0.12, 0.28, 0.44 and 0.48 and looked at. The pond is the
/// control: it is best at 0.28 and goes purple and murky by 0.44, so
/// this is a number per shot and not a new number for all of them.
pub const SHOT_AT: f32 = 0.48;

pub const HEAD_SEEN_BACK: f32 = 0.955;
pub const HEAD_SEEN_UP: f32 = 1.6;
pub const HEAD_SEEN_AT: f32 = 3.0;

/// Where to stand to see the head of the work, and where to look.
pub fn head_seen_from(reaches: f32, far: f32) -> (Vec3, Vec3) {
    (
        deck_at(reaches, HEAD_SEEN_BACK, far) + vec3(0.0, HEAD_SEEN_UP, 0.0),
        head(reaches, far) + vec3(0.0, HEAD_SEEN_AT, 0.0),
    )
}

/// Whether you are standing on Bifröst: its deck, or the landing at its
/// head.
///
/// **One question because it is one surface.** Spec 0313: a block is
/// stone with its top painted, and the landing is the same stone. What
/// asks is `noise::room_at`, which had the whole of it answering field
/// and so put grass two and a half thousand metres up.
pub fn on_the_bridge(reaches: f32, at: Vec3, far: f32) -> bool {
    if on_the_deck(reaches, at, far).is_some() {
        return true;
    }

    let slab = slab(reaches, far);
    let step = crate::walk::STEP;

    at.x >= slab.min.x
        && at.x <= slab.max.x
        && at.z >= slab.min.z
        && at.z <= slab.max.z
        && (slab.max.y - step..=slab.max.y + step).contains(&at.y)
}

/// How far out from the structure's own flank a billow's middle stands.
///
/// Spec 0332. Clear of the kerb rather than against it, so the pile
/// reads as cloud the bridge is in and not as a fringe nailed to it.
pub const BILLOW_OUT: f32 = 1.8;

/// How wide one is: the first number, give or take the second.
///
/// **Not the deck's own scale, and not a ball either.** A lump on a
/// cloud deck is about 190 metres across, which is right at a
/// kilometre off and is a white wall at the rail. Seven was the first
/// build and Jake, off his own clip: *it reads more like floating
/// cotton balls.* A bank you cannot count the lumps of is what reads
/// as cloud, so they are wide enough to dwarf a road six across and
/// they overlap by two thirds.
pub const BILLOW_WIDE: (f32, f32) = (42.0, 15.0);

/// How tall one is against its width. Cloud banks lie down.
pub const BILLOW_TALL: f32 = 0.52;

/// How far apart along the run they stand, which is well under
/// [`BILLOW_WIDE`] so one runs into the next.
pub const BILLOW_APART: f32 = 9.0;

/// How far out from its own line a billow may wander, outward only.
///
/// **So a flank is a bank and not a fence.** Every one of them stood
/// at `WIDE * 0.5 + BILLOW_OUT` give or take a metre, which is a line
/// one lump deep: Jake, off two frames, *it looks better when you're
/// in it than outside it.* From inside you are in a mass; from along
/// the road you are looking down the line, and a line you can count is
/// what you see. Outward only, because inward is the road and the
/// clearance is what keeps it.
pub const BILLOW_SPREAD: f32 = 14.0;

/// The faintest one, as a share of [`BILLOW_ALPHA`].
///
/// A bank whose every lump stops the same light has every lump's edge
/// on show, which is the other half of the fence.
pub const BILLOW_THINNEST: f32 = 0.40;

/// How much of what is behind it one billow stops.
///
/// **Thin, where the deck's own lumps are all but opaque.** Spec 0165
/// hands a lump `PUFF_ALPHA`, which is 0.96, and at a kilometre through
/// a hundred of them that is a cloud. At the rail it is a cut-out.
/// What the sky over this bridge actually shows is a painted sheet,
/// soft and low in contrast, and a solid white lump beside it is the
/// cotton ball Jake saw. Three or four of these overlap in the thick of
/// a bank and nothing is solid at its edge.
pub const BILLOW_ALPHA: f32 = 0.16;

/// How far a billow is sunk below the road it stands beside, as a share
/// of its own width.
///
/// **Mostly under, so the pile spills up past the parapet rather than
/// floating at eye level.** Nothing has to keep it off the road: spec
/// 0324 draws the road at `OVER_ALL`, over anything the sky hangs.
pub const BILLOW_UNDER: f32 = 0.30;

/// One lump of cloud piled against the bridge. Spec 0332.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Billow {
    /// Where its middle stands, in the flat plan.
    pub at: Vec3,
    /// How wide the billboard is.
    pub wide: f32,
    /// What it carries of [`BILLOW_ALPHA`].
    pub thin: f32,
    /// Which of `sky::PUFF_FACES` it wears.
    pub face: usize,
}

/// The cloud piled against Bifröst where it stands inside a deck.
///
/// **The other half of spec 0331.** That one is a hole in the weather
/// and says nothing about how high you are. Jake: *the bridge and
/// platforms should have billowing types of cloud and atmosphere
/// surrounding them on the sides, possibly above and below, as though
/// they are plowing through.*
///
/// `at` is the deck's height over the ground and `through` its depth,
/// both in this world's metres, and what comes back is the part of the
/// climb inside that band. Empty where the bridge is not in the deck,
/// which is most of it.
/// Which way one of them is turned: facing the eye, and upright.
///
/// **Upright, where a lump on a cloud deck is rolled to the sun.**
/// Spec 0165 points a lump's own right at the sun, because the sun's
/// side of its mottling is baked into the picture and the roll is what
/// keeps that side lit. A whole day here is `sky::DAY`, twenty
/// seconds, so that roll turns three times a minute, and fastest of
/// all as the sun passes near the line from the eye to the lump, where
/// the projection it is taken from is shortest. Out on a deck it is a
/// featureless thing a kilometre off and nobody sees it turn; at the
/// rail it is the only thing moving, and Jake saw it in a clip of his
/// own inside half an hour. `sky::BILLOW_LEANS` had already flattened
/// the lighting the roll was buying to a twentieth of the colour.
///
/// The columns are right, facing, up, which is what the quad's plane
/// wants: `x` and `z` lie in it and `y` is its normal.
///
/// **And `facing` crossed into up, not the other way round.** The two
/// differ by the sign of the third column, so taking it the wrong way
/// round hands `from_mat3` a left-handed basis and the quad its own
/// top at the bottom. `a_billow_is_held_upright` caught that on its
/// first run; on a cloud nothing about it would have shown.
pub fn billow_turn(eye: Vec3, at: Vec3) -> glam::Quat {
    let facing = (eye - at).normalize_or(Vec3::Y);
    let right = facing
        .cross(crate::world::up_at(at))
        .normalize_or(facing.cross(Vec3::Y).normalize_or(Vec3::X));

    glam::Quat::from_mat3(&glam::Mat3::from_cols(right, facing, right.cross(facing)))
}

pub fn billows(reaches: f32, far: f32, at: f32, through: f32) -> Vec<Billow> {
    let (under, over) = (at - through * 0.5, at + through * 0.5);
    let mut out = Vec::new();

    if over <= 0.0 || far <= 0.0 {
        return out;
    }

    // where the road enters the band and where it leaves it, as the
    // deck's own parameter. `along_at` is the one account of which
    // height is where on the arc.
    let (from, to) = (
        along_at(under.max(0.0), far),
        along_at(over.min(grown(far).1), far),
    );

    if to <= from {
        return out;
    }

    let mut last: Option<Vec3> = None;
    let mut n = 0_u32;
    // finely, and emitted on distance, since a step in the parameter is
    // not a step in metres anywhere on this arc
    let steps = 2000;

    // **And none of them over the landing, whichever run laid it.**
    // The flanks below are placed off the deck's own middle at
    // `WIDE * 0.5 + BILLOW_OUT`, which is clear of a road six across
    // and was clear of a landing ten wide as well. Spec 0428 took the
    // landing to twenty-two, so the last few paces of the deck's flank
    // now fall over the slab: `tests::no_billow_stands_over_the_road`
    // found one 2.9 inside the north edge at two spans. `one_billow`
    // jitters each off its pace so a row is not a fence, so this is
    // asked of where it ends up and not of where its pace fell.
    let slab = slab(reaches, far);
    let on_the_slab = |one: &Billow| {
        (slab.min.x..=slab.max.x).contains(&one.at.x)
            && (slab.min.z..=slab.max.z).contains(&one.at.z)
    };

    for step in 0..=steps {
        let along = from + (to - from) * step as f32 / steps as f32;
        let on = deck_at(reaches, along, far);

        if last.is_some_and(|was| (on - was).length() < BILLOW_APART) {
            continue;
        }

        last = Some(on);

        for side in [-1.0_f32, 1.0] {
            let one = one_billow(
                on + vec3(0.0, 0.0, side * (WIDE * 0.5 + BILLOW_OUT)),
                Vec3::X,
                vec3(0.0, 0.0, side),
                &mut n,
            );

            if on_the_slab(&one) {
                continue;
            }

            out.push(one);
        }
    }

    // and round all four sides of the landing, when that is in the band
    let head = head(reaches, far);

    if (under..=over).contains(&head.y) {
        let (west, east) = (slab.min.x - BILLOW_OUT, slab.max.x + BILLOW_OUT);
        let (south, north) = (slab.min.z - BILLOW_OUT, slab.max.z + BILLOW_OUT);
        let paces = |from: f32, to: f32| ((to - from) / BILLOW_APART).ceil().max(1.0) as u32;

        // **And a jitter that carries one onto the slab drops it**, the
        // way the road's mouth below does. The runs are laid
        // `BILLOW_OUT` clear of the landing's edge and `one_billow`
        // moves each one off its pace so a row of them is not a fence,
        // and that jitter is the larger of the two: spec 0428 took the
        // landing to twenty-two by fourteen, which is more billows and
        // so more throws of it, and
        // `tests::no_billow_stands_over_the_road` found one standing
        // 2.9 inside the north edge.
        for step in 0..paces(west, east) {
            let x = west + step as f32 * BILLOW_APART;

            for (z, out_z) in [(south, -1.0), (north, 1.0)] {
                let one = one_billow(vec3(x, head.y, z), Vec3::X, vec3(0.0, 0.0, out_z), &mut n);

                if on_the_slab(&one) {
                    continue;
                }

                out.push(one);
            }
        }

        for step in 0..paces(south, north) {
            let z = south + step as f32 * BILLOW_APART;

            for (x, out_x) in [(west, -1.0), (east, 1.0)] {
                let one = one_billow(vec3(x, head.y, z), Vec3::Z, vec3(out_x, 0.0, 0.0), &mut n);

                // **And the road's mouth stays open.** The east run
                // crosses the way you arrive, which is where the deck
                // comes in, so a billow there stands in the doorway.
                // The same open side spec 0327 leaves in the parapet.
                //
                // Asked of where it ends up and not of where its pace
                // fell, because the jitter along this run is sideways
                // to the mouth and can carry a billow into it: at a
                // pace of 5 that put one 2.31 off the middle of a road
                // 6 across, and at 9 it would have been 0.3.
                if on_the_slab(&one)
                    || (one.at.x > head.x && (one.at.z - head.z).abs() < WIDE * 0.5 + BILLOW_OUT)
                {
                    continue;
                }

                out.push(one);
            }
        }
    }

    out
}

/// One of them, jittered off its place so a run of them is not a fence.
///
/// **`along` is the way the run goes and `out` is away from the
/// bridge.** The jitter is a whole pace along the run and up to
/// [`BILLOW_SPREAD`] outward, and nothing at all inward: the clearance
/// is the one thing here that has to hold, and a jitter that can spend
/// it is a jitter that will. One number for both directions put a
/// billow 0.3 inside the landing the moment `BILLOW_APART` went from
/// 3.4 to 5.0, which is a pile standing on the floor you walk on.
///
/// The hash is `carpet::from`, which is the one in this repo and wanted
/// no second.
fn one_billow(at: Vec3, along: Vec3, out: Vec3, n: &mut u32) -> Billow {
    let roll = |salt: u32| (crate::carpet::from(*n * 7 + salt) % 4096) as f32 / 4096.0;
    let wide = BILLOW_WIDE.0 + (roll(1) - 0.5) * 2.0 * BILLOW_WIDE.1;
    let billow = Billow {
        at: at
            + along * (roll(2) - 0.5) * BILLOW_APART
            + out * roll(4) * BILLOW_SPREAD
            + Vec3::Y * ((roll(3) - 0.5) * BILLOW_APART - wide * BILLOW_UNDER),
        wide,
        thin: BILLOW_THINNEST + roll(6) * (1.0 - BILLOW_THINNEST),
        face: (crate::carpet::from(*n * 7 + 5) % crate::sky::PUFF_FACES as u32) as usize,
    };

    *n += 1;

    billow
}

/// Whether Bifröst keeps the weather off you where you are standing.
///
/// **Because the landing parks inside a cloud.** Jake, 2026-12-20, at
/// the head at three spans: *this is incredibly grey and muddy.* It was,
/// and none of the three things anybody would reach for was doing it.
/// Measured: spec 0140's haze between the eye and a surface is 0.000167
/// a metre up there, which is two parts in a thousand over ten metres;
/// taking the air shell out changed no pixel; taking the cloud sheet and
/// its lumps out changed no pixel. What did it was spec 0182's
/// `sky::in_the_cloud`, a flat quad of cloud colour laid over the whole
/// frame when the eye is inside a deck. The cirrus deck reaches 901.6 to
/// 1098.4 and the landing at three spans stands at 976.3. He was in the
/// cloud, and the wash is 40 per cent of the frame mixed to white.
///
/// **Two of the six landings, not one.** They stand at 33.5, 297.0,
/// 976.3, 1945.4, 2584.5 and 2600.0, and the one at two spans is at
/// 297.0 against a stratus deck centred on 300.0.
///
/// **Nothing is over you up there and nothing should be.** Jake, when
/// the first build of this hung the bridge off a list called roofs:
/// *not sure i agree with conceptual roofs being involved. there are
/// none on the bridge, or the platforms, nor should there be.* A roof
/// is a thing the arcade has, drawn in `roof.rs`. Bifröst is in the
/// open the whole way up and simply stands clear of the weather, which
/// is what this says and all it says.
///
/// **Clear of it everywhere on the bridge, and not only at the head.**
/// Three decks come to 590 metres of a climb 2,600 long, so about a
/// quarter of it is inside one: moving a height moves the fault to
/// another span count rather than ending it.
/// And spec 0324 already draws the deck, its soffit and its kerbs over
/// the cloud, so standing in a fog whose own sheet is painted behind you
/// is the two halves of one thing disagreeing. *Bifröst standing clear
/// of the weather is also the right story for it*, which is that spec's
/// own line.
///
/// What it costs is walking up into a cloud, which this never had: the
/// sheet was already drawn under the road.
pub fn stands_clear_of_the_weather(reaches: f32, at: Vec3, far: f32) -> bool {
    on_the_bridge(reaches, crate::world::flattened(at), far)
}

pub fn landing(reaches: f32, far: f32) -> Vec<Aabb> {
    let head = head(reaches, far);
    let whole = far >= 1.0;
    let west = head.x - LANDING_OUT;
    let (south, north) = (head.z - LANDING_WIDE * 0.5, head.z + LANDING_WIDE * 0.5);

    // the slab, its top flush with the deck's
    let mut out = vec![slab(reaches, far)];

    // and the parapet on the three sides you do not arrive over. Each
    // one runs the full corner so that two of them meet rather than
    // leaving a notch you could step through.
    //
    // The far one is in two pieces with the way through between them,
    // the way the garden's west wall is split round the way out to the
    // field, and in one piece while there is nowhere to go.
    match whole {
        true => {
            out.push(Aabb::new(
                vec3(west, head.y, south),
                vec3(west + RAIL_THICK, head.y + RAIL_UP, head.z - WAY_WIDE * 0.5),
            ));
            out.push(Aabb::new(
                vec3(west, head.y, head.z + WAY_WIDE * 0.5),
                vec3(west + RAIL_THICK, head.y + RAIL_UP, north),
            ));
        }
        false => out.push(Aabb::new(
            vec3(west, head.y, south),
            vec3(west + RAIL_THICK, head.y + RAIL_UP, north),
        )),
    }

    out.extend(landing_rail(reaches, far));

    out
}

/// The part of the landing's parapet that wears the rail's colour: the
/// two runs down the sides, and the two returns across the head that
/// join them to the deck's own kerb.
///
/// **A return and not a reach.** Spec 0327. Jake, standing at the head:
/// *the ramp to the platform is disconnected from it.* It was. The deck's
/// kerb stops at `head.x` on the line `KERB_BY` out, the landing's
/// parapet runs on past it on the line `LANDING_WIDE * 0.5` out, and
/// between the two was 1.66 m of open slab with nothing crossing it.
/// Spec 0326 painted them alike, which was needed and was not enough: two
/// bars of one colour that never touch are still two bars.
///
/// So the parapet turns the corner. A piece 0.34 deep across the head,
/// from the side run's inner face out to the kerb's own outer face, which
/// is what a bridge abutment does and is the one shape here nobody has to
/// be told to read. Spec 0323's flare was the same join attempted as a
/// three metre sweep.
///
/// **It stops at the side run rather than lapping it**, or the two tops
/// would be one plane twice over, which is the fault this building has
/// hit eight times. They meet face to face instead: one of any two faces
/// in a plane facing opposite ways is wound away and never drawn.
pub fn landing_rail(reaches: f32, far: f32) -> Vec<Aabb> {
    let mut out = landing_sides(reaches, far).to_vec();

    out.extend(landing_returns(reaches, far));

    out
}

/// The two long runs of it, down the sides of the landing.
pub fn landing_sides(reaches: f32, far: f32) -> [Aabb; 2] {
    let head = head(reaches, far);
    // east is where you arrive from, so the run starts back under the deck
    let east = head.x + TREAD;
    let west = head.x - LANDING_OUT;
    let (south, north) = (head.z - LANDING_WIDE * 0.5, head.z + LANDING_WIDE * 0.5);

    [
        Aabb::new(
            vec3(west, head.y, south),
            vec3(east, head.y + RAIL_UP, south + RAIL_THICK),
        ),
        Aabb::new(
            vec3(west, head.y, north - RAIL_THICK),
            vec3(east, head.y + RAIL_UP, north),
        ),
    ]
}

/// The two short pieces across the head of the landing, each joining a
/// side run to the deck's own kerb. Spec 0327.
///
/// **They carry no ironwork.** [`parapet_runs`] is the sides and the far
/// wall, and the balustrade on a side run ends at the pier on its east
/// end, which is the corner these start from. A solid return taking the
/// rail round from a pier is what the iron is stopping at.
pub fn landing_returns(reaches: f32, far: f32) -> [Aabb; 2] {
    let head = head(reaches, far);
    let (south, north) = (head.z - LANDING_WIDE * 0.5, head.z + LANDING_WIDE * 0.5);
    // the kerb's inner face, which is where the return has to reach to.
    // `KERB_BY` is the outer one and the bar is `KERB_THICK` across;
    // stopping anywhere short of the inner face leaves a notch in the
    // plan at the inside corner, and running past it puts a stub out
    // over the road.
    let by = KERB_BY - KERB_THICK;

    [
        Aabb::new(
            vec3(head.x - RAIL_THICK, head.y, south + RAIL_THICK),
            vec3(head.x, head.y + RAIL_UP, head.z - by),
        ),
        Aabb::new(
            vec3(head.x - RAIL_THICK, head.y, head.z + by),
            vec3(head.x, head.y + RAIL_UP, north - RAIL_THICK),
        ),
    ]
}

/// The landing's stone: the slab, and the parapet on the far side that is
/// the way through rather than an edge. Everything in [`landing`] that
/// [`landing_rail`] is not.
pub fn landing_stone(reaches: f32, far: f32) -> Vec<Aabb> {
    let rail = landing_rail(reaches, far);

    landing(reaches, far)
        .into_iter()
        .filter(|box_| !rail.contains(box_))
        .collect()
}

/// How tall the gantry over the head of the work stands, off the landing.
///
/// **Five and a half, against a parapet of 0.62.** It has to read as the
/// tallest thing up here from the foot of the climb, where the whole
/// landing is a few pixels: a crane is the one silhouette that says work
/// rather than ruin, and a short one is a gatepost.
pub const GANTRY_TALL: f32 = 5.5;

/// How far apart its posts stand across the landing.
///
/// **Wider than the deck's own six is wrong**, because the thing it lifts
/// has to pass between them and land on the deck. The deck is `WIDE`, so
/// this clears that and no more.
pub const GANTRY_STRADDLE: f32 = 7.2;

/// How thick a gantry timber is.
pub const GANTRY_THICK: f32 = 0.5;

/// How far in from the west parapet its posts stand.
pub const GANTRY_IN: f32 = 1.5;

/// How far west of the posts the jib reaches, past the parapet and out
/// over the drop.
///
/// **Out over nothing, which is the whole of the point.** A jib that stops
/// at the parapet is a gate; one that reaches past it is holding a stone
/// over the place the next stone goes.
pub const GANTRY_JIB: f32 = 3.4;

/// How far a knee brace reaches down its post and along the beam.
///
/// **The one member that says the thing carries a load.** Spec 0353.
/// Four square posts and a beam are a gatepost and a lintel; the braces
/// are what a crane has and a gate does not, and they are read as a
/// triangle from further off than any of the ironwork is.
pub const BRACE_REACH: f32 = 1.4;

/// How thick a brace, a stay or a crank is.
pub const BRACE_THICK: f32 = 0.26;

/// How far the pad under a post oversails it, each way.
///
/// **Because a post does not stand on a slab, it stands on a pad.** The
/// posts went into the landing's grey with nothing between, which from
/// underneath is a timber growing out of stone.
pub const GANTRY_PAD: f32 = 0.3;

/// How high the mast over the jib's root stands off the beam.
///
/// **It was there by accident before it was there on purpose.** The jib
/// crosses the beam and ran a half-thickness proud of it, which from the
/// landing is a cube balanced on the beam for no reason. A mast with a
/// stay down to the jib's tip is what that cube wanted to be.
pub const MAST_UP: f32 = 1.3;

/// How fat the winch drum is, and how far along the straddle it runs.
///
/// **Across the posts rather than along the landing.** West of the posts
/// is a metre and a half of slab and then the parapet, so a drum hung
/// between them is behind everything anybody walks to.
pub const DRUM_ACROSS: f32 = 0.56;

/// How high the drum's axle sits off the landing.
///
/// **Where a hand goes.** A windlass is wound standing up, and the crank
/// has to come round without catching the slab.
pub const DRUM_UP: f32 = 1.05;

/// How far clear of the lane the windlass stands.
///
/// **Twenty centimetres, which is a drum you do not catch a sleeve on.**
/// The lane is `WAY_WIDE` and the test that guards it only looks at what
/// is low enough to trip over, so a bar at waist height that cleared it
/// by a hair would pass the test and still be in your way.
pub const DRUM_CLEAR: f32 = 0.2;

/// The block at the fall's end: how wide across and how deep down.
pub const BLOCK_WIDE: f32 = 0.34;

/// How deep the block is.
pub const BLOCK_TALL: f32 = 0.26;

/// The gap between a block's two cheeks, which the wheel turns in.
///
/// Spec 0422. A third of the block's width, so the cheeks are a third
/// each: thinner and they are lines rather than plates at the distance
/// anybody sees this from, which is directly below it.
pub const BLOCK_GAP: f32 = BLOCK_WIDE / 3.0;

/// How much of the block's width the wheel in it takes.
///
/// Under one, so the cheeks stand proud of the wheel the way a real
/// block's do and the wheel sits in them rather than on them.
pub const BLOCK_WHEEL: f32 = 0.74;

/// How thick the plate either side of the jib's sheave is. Spec 0422.
pub const STRAP_THICK: f32 = 0.05;

/// How big the sheave that leads the fall onto the beam is, against the
/// one at the jib's tip. Spec 0422: smaller, because it turns the rope
/// through a right angle at the frame's own corner rather than carrying
/// the load out at the end of the jib.
pub const LEAD_SHEAVE: f32 = 0.62;

/// How far the strap stands past the sheave it holds.
///
/// Under one, since the plates carry the pin at the middle and a strap
/// as wide as its wheel would hide the wheel.
pub const STRAP_OVER: f32 = 0.72;

/// How thick the hook's iron is, how far it hangs below the block, and
/// how far its bend reaches out.
pub const HOOK_THICK: f32 = 0.08;

/// How far below the block the hook's bend begins.
pub const HOOK_DROP: f32 = 0.2;

/// How far out the bend carries before the point turns back up.
pub const HOOK_OUT: f32 = 0.16;

/// How far clear of the stone the strop's legs pass.
///
/// **A finger's width, so the rope is beside the stone and not in it.**
/// Two surfaces in one plane fight, and a rope laid on a face is the
/// cheapest way there is to get a line of speckle that moves with you.
pub const STROP_CLEAR: f32 = 0.04;

/// How wide the sheave at the jib's tip is, and how thick.
///
/// **The one part that explains the rope.** A fall that starts at a
/// timber is a line drawn on the picture; a fall that comes over a wheel
/// is a rope.
pub const SHEAVE_WIDE: f32 = 0.84;

/// How thick the fall hanging off the jib is.
pub const FALL_THICK: f32 = 0.1;

/// How far below the jib the slung stone hangs.
/// How long the crane takes to fetch the next piece up, in seconds.
///
/// **Because it used to arrive all at once.** Jake, 2027-01-01: *the
/// gantry reloading with a pop is the most noticeable thing.* The
/// stone's height came straight off `laying`, so the frame a span
/// landed on, the stone stopped being two metres above the deck and
/// started being under the jib, with nothing in between. Measured at
/// the gantry, that one frame moved nine times what the frames either
/// side of it did.
///
/// It goes up the way it came down and out of the same place: at the
/// bottom of its travel the stone is behind the parapet, which is what
/// takes the laid one out of sight, so the next one rises out from
/// behind the same stone rather than appearing in open air. Nothing on
/// this crane arrives or leaves where you can see it happen.
///
/// Slower than the eye wants to wait and faster than the six seconds a
/// lay takes, so it is plainly the machine resetting rather than part
/// of the work.
pub const GANTRY_HAULS: f32 = 1.4;

/// How far down the stone hangs while the crane is fetching it up, from
/// one at the deck to nought under the jib.
///
/// **The lay's own number run backwards**, so the stone goes up the
/// line it came down and there is only ever one path for it to be on.
/// Smoothstepped, so it neither starts nor stops with a jerk.
pub fn hauling(since: f32) -> Option<f32> {
    if !(0.0..GANTRY_HAULS).contains(&since) {
        return None;
    }

    let up = since / GANTRY_HAULS;

    Some(1.0 - up * up * (3.0 - 2.0 * up))
}

pub const SLUNG_DROP: f32 = 2.3;

/// How much of that drop is rigging rather than fall: the block the rope
/// ends in, the hook under it, and the rise of the strop off the stone.
///
/// **Because a rope that ends at a stone is a line touching a box.**
/// Spec 0355. Everything else up here now says what it is and this was
/// the last part that did not: nothing held the stone, nothing turned,
/// and the rope stopped where the stone started.
pub const RIGGED: f32 = 0.78;

/// The slung stone itself: a deck block, laid flat and across the way,
/// which is how a block of road is set.
pub const SLUNG: Vec3 = vec3(1.4, 0.5, 2.6);

/// How bright the colour on an unlaid block's top is allowed to get.
///
/// **A ceiling and not a multiplier.** `spectrum` answers above one so
/// the deck glows with no light on it, which is right for a rainbow and
/// makes a stone block into a slab of light. Scaling the whole spectrum
/// by a fifth was the first fix and it took the colour out with the
/// glow: Jake, 2026-12-19, at dawn on the landing, *these colored blocks
/// don't convey meaning.* They did not. Held just under one instead,
/// each block keeps its own hue at full strength and none of them
/// lights itself.
pub const UNLAID_PAINT: f32 = 0.92;

/// How big a block is against the span it becomes.
///
/// **One number, because a block is a span at a smaller size.** Its kerb
/// is [`KERB_THICK`] and [`KERB_UP`] taken down by this, so the two
/// cannot come apart: widen the road and the blocks waiting for it stay
/// the same shape.
pub const UNLAID_SCALE: f32 = SLUNG.z / WIDE;

/// How far the strip of road floats over the stone it lies on.
///
/// **Because two faces in one plane fight**, which this building has hit
/// seven times. Laid flat on the stone's top the two speckle against each
/// other as you move; a hundredth of the block's height clear of it and
/// nothing does.
pub const UNLAID_PROUD: f32 = 0.02;

/// How far apart two blocks in the stack sit.
///
/// **Enough to see daylight between them.** Five of them shoulder to
/// shoulder is a wall with stripes on it.
pub const UNLAID_APART: f32 = 0.34;

/// What a member of the crane is cut from, which is both the shape it
/// is drawn as and the colour it wears.
///
/// **Four kinds and not a colour each.** Spec 0353. The thing was one
/// brown for every part of it, which up close is not a machine but a
/// shape the colour of a machine: the timber, the ironwork, the turned
/// parts and the rope each want their own, and a part knows which it is
/// by what it is cut from rather than by a paint handed to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MadeOf {
    /// Sawn timber: a box.
    Timber,
    /// Flat iron: a box, darker, for a stay or a crank.
    Iron,
    /// Turned iron: a drum, a sheave, an axle. Drawn round.
    Round,
    /// Rope. Drawn round, in hemp.
    Rope,
}

/// One member of the crane, in the bridge's own frame.
pub struct Member {
    /// Its middle.
    pub at: Vec3,
    /// How big it is before it is leaned: the full extent of a box, and
    /// the diameter and length of anything round, whose length runs up.
    pub size: Vec3,
    /// The lean it is set at, about its own middle.
    pub lean: glam::Quat,
    /// What it is cut from.
    pub made: MadeOf,
}

impl Member {
    /// Square to the bridge, which is what you walk into and point at.
    ///
    /// **The leaned members are boxed rather than cut to.** A brace at
    /// forty-five degrees fills a corner nobody can reach and the box
    /// round it is four metres up, so what it costs is nothing and what
    /// it buys is one list: the frame you point at, the frame you bump
    /// into and the frame that is drawn are the same frame.
    pub fn whole(&self) -> Aabb {
        let turn = glam::Mat3::from_quat(self.lean);
        let half = self.size * 0.5;
        let reach = vec3(
            turn.x_axis.x.abs() * half.x
                + turn.y_axis.x.abs() * half.y
                + turn.z_axis.x.abs() * half.z,
            turn.x_axis.y.abs() * half.x
                + turn.y_axis.y.abs() * half.y
                + turn.z_axis.y.abs() * half.z,
            turn.x_axis.z.abs() * half.x
                + turn.y_axis.z.abs() * half.y
                + turn.z_axis.z.abs() * half.z,
        );

        Aabb::new(self.at - reach, self.at + reach)
    }
}

/// A timber or iron box, square to the bridge.
fn member(at: Vec3, size: Vec3, made: MadeOf) -> Member {
    Member {
        at,
        size,
        lean: glam::Quat::IDENTITY,
        made,
    }
}

/// A round member running from one point to another: a rope, a stay, an
/// axle. Its length and its lean both come off the two ends, so neither
/// can be given wrongly.
fn run(from: Vec3, to: Vec3, thick: f32, made: MadeOf) -> Member {
    let along = to - from;
    let long = along.length();

    Member {
        at: (from + to) * 0.5,
        size: vec3(thick, long, thick),
        lean: glam::Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y)),
        made,
    }
}

/// The crane at the head of the work. Spec 0314, rebuilt by spec 0353.
///
/// **The finished bridge has none of it**, the way it has no scaffolding
/// and no spoil. The working end is where the work has got to, and a crane
/// left standing on a finished span is a crane nobody came back for.
///
/// **It was four boxes until 2026-12-25**, defended in writing on the
/// grounds that a gantry reads as a crane from a thousand metres, which
/// *"is the only distance most players will ever see it from"*. That
/// stopped being true the day spec 0314 made you go up and work it, and
/// Jake said so from under it: *the gantry needs a lot of styling
/// improvements.* It is still a gantry rather than shear legs, and the
/// silhouette from the village is still a frame against the sky. What it
/// has now is the parts that explain it: braces at the corners, a
/// windlass between the posts, a stay from a mast to the jib's tip, and
/// the rope running from the drum over a sheave to whatever is slung.
///
/// **One list and not a frame plus a set of fittings.** `gantry` is this
/// boxed, so what you point at, what you walk into and what is drawn
/// cannot come apart.
pub fn crane(reaches: f32, far: f32) -> Vec<Member> {
    if far >= 1.0 {
        return Vec::new();
    }

    let head = head(reaches, far);
    let half = GANTRY_THICK * 0.5;
    let posts = head.x - LANDING_OUT + GANTRY_IN;
    let top = head.y + GANTRY_TALL;
    let straddle = GANTRY_STRADDLE * 0.5;
    let jib = posts - GANTRY_JIB + GANTRY_THICK;
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        let z = head.z + side * straddle;

        // the post, on a pad, because a timber does not grow out of stone
        out.push(member(
            vec3(posts, (head.y + top) * 0.5, z),
            vec3(GANTRY_THICK, GANTRY_TALL, GANTRY_THICK),
            MadeOf::Timber,
        ));
        out.push(member(
            vec3(posts, head.y + GANTRY_PAD * 0.5, z),
            vec3(
                GANTRY_THICK + GANTRY_PAD * 2.0,
                GANTRY_PAD,
                GANTRY_THICK + GANTRY_PAD * 2.0,
            ),
            MadeOf::Timber,
        ));

        // and the knee brace into the beam over it, set at forty-five so
        // the two reaches are the one number
        out.push(run(
            vec3(posts, top - GANTRY_THICK - BRACE_REACH, z - side * half),
            vec3(posts, top - GANTRY_THICK, z - side * (half + BRACE_REACH)),
            BRACE_THICK,
            MadeOf::Timber,
        ));
    }

    // the beam across their heads, running the full straddle and a little
    // past, so the posts carry it rather than butting into it
    //
    // **Laid as a run and not as a box**, per spec 0354, which is a
    // question about its grain rather than about its shape: every long
    // timber here has its length on its own `y` and takes the figure the
    // same way up, so one cut board does for all of them.
    out.push(run(
        vec3(
            posts,
            top - GANTRY_THICK * 0.5,
            head.z - straddle - GANTRY_THICK,
        ),
        vec3(
            posts,
            top - GANTRY_THICK * 0.5,
            head.z + straddle + GANTRY_THICK,
        ),
        GANTRY_THICK,
        MadeOf::Timber,
    ));

    // and the jib, west along the deck's own line, out past the parapet
    out.push(run(
        vec3(jib - half, top - GANTRY_THICK * 0.5, head.z),
        vec3(posts + half, top - GANTRY_THICK * 0.5, head.z),
        GANTRY_THICK,
        MadeOf::Timber,
    ));

    // the mast over the jib's root, and the stay from its head down to
    // the tip, which is what holds a jib up and what the jib's end was
    // missing
    out.push(member(
        vec3(posts, top + MAST_UP * 0.5, head.z),
        vec3(GANTRY_THICK, MAST_UP, GANTRY_THICK),
        MadeOf::Timber,
    ));
    out.push(run(
        vec3(posts, top + MAST_UP - BRACE_THICK, head.z),
        vec3(jib, top - GANTRY_THICK, head.z),
        BRACE_THICK * 0.6,
        MadeOf::Iron,
    ));

    // the windlass, and the crank out past the post where a hand goes.
    //
    // **Beside the lane and not across it.** Spec 0313 keeps the way up
    // the landing clear between the posts, since that is how you arrive;
    // a drum on the centre line is a bar at waist height across the one
    // path up here, and `the_way_up_the_landing_is_clear_of_the_work`
    // said so the moment it was written.
    let drum = head.y + DRUM_UP;
    let barrel = head.z - WAY_WIDE * 0.5 - DRUM_CLEAR;
    let axle = head.z - straddle - half - BRACE_REACH * 0.3;

    out.push(run(
        vec3(posts, drum, barrel),
        vec3(posts, drum, axle),
        DRUM_ACROSS,
        MadeOf::Round,
    ));

    // the standard its inboard end turns in, since the post carries the
    // other end and a drum held at one end is a drum on the floor
    out.push(member(
        vec3(posts, (head.y + drum) * 0.5, barrel),
        vec3(BRACE_THICK, DRUM_UP, BRACE_THICK),
        MadeOf::Timber,
    ));

    // and the crank: an arm off the axle and a grip across its end
    out.push(run(
        vec3(posts, drum, axle),
        vec3(posts, drum + BRACE_REACH * 0.5, axle),
        BRACE_THICK,
        MadeOf::Iron,
    ));
    out.push(run(
        vec3(posts, drum + BRACE_REACH * 0.5, axle),
        vec3(posts, drum + BRACE_REACH * 0.5, axle - BRACE_REACH * 0.4),
        BRACE_THICK * 0.8,
        MadeOf::Iron,
    ));

    // the sheave at the tip, where the fall turns, in the strap that
    // holds it. **The strap, because a wheel on its own is a disc.**
    // Spec 0422, the same sentence as the travelling block below it: a
    // sheave is a wheel between two plates on a pin, and what says so
    // from underneath is the plates.
    let turn = vec3(jib, top - GANTRY_THICK, head.z);

    out.push(Member {
        at: turn,
        size: vec3(SHEAVE_WIDE, BRACE_THICK, SHEAVE_WIDE),
        lean: glam::Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        made: MadeOf::Round,
    });

    for side in [-1.0f32, 1.0] {
        out.push(member(
            vec3(
                turn.x,
                turn.y,
                turn.z + side * (BRACE_THICK + STRAP_THICK) * 0.5,
            ),
            vec3(
                SHEAVE_WIDE * STRAP_OVER,
                SHEAVE_WIDE * STRAP_OVER,
                STRAP_THICK,
            ),
            MadeOf::Iron,
        ));
    }

    // and the fall: up off the drum, over a lead sheave on the beam,
    // along the beam and out under the jib to the one at its tip.
    //
    // **On the timber and not across the air.** Jake, 2027-01-01: *the
    // rope runs off to the right and disappears.* It did. It was one
    // straight line from the drum at waist height to the sheave five
    // metres up and four along, which from under the jib is a cable
    // crossing the sky towards nothing you can see, and no crane is
    // reeved that way: a rope leaves a drum vertically and turns where
    // there is a wheel to turn it on. Now it does, and every leg of it
    // after the lift off the drum lies on a member, so from any angle
    // the eye can follow it back.
    let path = fall_path(reaches, far);

    // the lead sheave, where it turns onto the beam
    out.push(Member {
        at: path[1],
        size: vec3(
            SHEAVE_WIDE * LEAD_SHEAVE,
            BRACE_THICK,
            SHEAVE_WIDE * LEAD_SHEAVE,
        ),
        lean: glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        made: MadeOf::Round,
    });

    for pair in path.windows(2) {
        out.push(run(pair[0], pair[1], FALL_THICK, MadeOf::Rope));
    }

    out
}

/// The corners the fall turns through, drum first and sheave last.
///
/// **Said once**, because the test that holds the rope to the frame has
/// to walk the same corners the crane is built from. Spec 0422.
pub fn fall_path(reaches: f32, far: f32) -> Vec<Vec3> {
    let head = head(reaches, far);
    let posts = head.x - LANDING_OUT + GANTRY_IN;
    let top = head.y + GANTRY_TALL;
    let jib = posts - GANTRY_JIB + GANTRY_THICK;
    let barrel = head.z - WAY_WIDE * 0.5 - DRUM_CLEAR;
    // under the beam and the jib both, which carry their length on the
    // same line: `top - GANTRY_THICK * 0.5` is the middle of either
    let under = top - GANTRY_THICK - FALL_THICK * 0.5;

    vec![
        // the drum's own axis, not the top of it: a rope comes off a
        // drum wound on it, and an end cut flat against the barrel's
        // skin is an end you can see
        vec3(posts, head.y + DRUM_UP, barrel),
        vec3(posts, under, barrel),
        vec3(posts, under, head.z),
        vec3(jib, top - GANTRY_THICK, head.z),
    ]
}

/// The crane boxed: what you walk into, point at and photograph.
///
/// **Every member but the rope.** A rope is not a thing you bump into,
/// and a leaned one is the one member whose box is nothing like itself:
/// the fall runs from the drum at waist height to the sheave five metres
/// up and four along, so the box round it is a room-sized solid lying
/// across the lane with nothing visible in it.
pub fn gantry(reaches: f32, far: f32) -> Vec<Aabb> {
    crane(reaches, far)
        .iter()
        .filter(|one| one.made != MadeOf::Rope)
        .map(Member::whole)
        .collect()
}

/// The waystation on the landing: how far it runs along the bridge and
/// how far across, how high it is clear inside, and how far the ridge
/// stands over that.
///
/// **Six by four and three quarters, in a landing twenty-two wide.**
/// Spec 0428. A body is 0.9 across and wants 1.05 clear to pass, and
/// what has to pass here is the gap between the shelter's open side and
/// the gantry's north post.
///
/// **The eaves are what set the depth and not the wall.** Five across
/// left 1.36 metres at the wall and 0.88 at the eaves, which oversail
/// the open side by `STATION_EAVES`, and the gap a body walks through
/// is the narrowest thing over it. The north side is pinned to the
/// landing's own edge, so the only way to widen that gap is to take it
/// off the depth. — `tests::the_waystation_is_clear_of_the_crane`
pub const STATION_LONG: f32 = 6.0;
pub const STATION_DEEP: f32 = 4.75;
pub const STATION_CLEAR: f32 = 2.4;
pub const STATION_RIDGE: f32 = 1.5;

/// The timber it is built of: how thick a wall is, how thick a corner
/// post, and how proud of the slab its floor boards lie.
///
/// **A lip and not a step.** `walk::RIDES` is 0.1, so seven centimetres
/// is a threshold you walk over without thinking about it and still a
/// line that says the floor inside is not the slab outside.
pub const STATION_WALL: f32 = 0.22;
pub const STATION_POST: f32 = 0.26;
pub const STATION_BOARD: f32 = 0.07;

/// How far the eaves oversail, and how thick the roof is.
pub const STATION_EAVES: f32 = 0.45;
pub const STATION_SLATE: f32 = 0.12;

/// How far west of the deck's head its east gable stands.
///
/// **Four metres, which is where you see it from.** You arrive over the
/// head on the bridge's own line, and a building whose end wall is flush
/// with the place you arrive is a wall you are already past. Set back,
/// the gable end is the thing in front of you for the last of the climb.
pub const STATION_EAST: f32 = 2.0;

/// Where the waystation stands, as (east face, west face, south face,
/// north face) in the bridge's own frame.
///
/// **Said once**, because the walls, the roof, the floor, the bench and
/// every test of where it is all want the same four numbers, and four
/// numbers written out five times is the drift this building keeps
/// finding.
pub fn station_at(reaches: f32, far: f32) -> (f32, f32, f32, f32) {
    let head = head(reaches, far);
    // **Its eaves and not its wall against the parapet.** The wall
    // flush with the parapet's inner face puts the eave eleven
    // centimetres past the slab, which is eleven centimetres of roof
    // over a two and a half kilometre drop. Set back by the oversail,
    // the roof ends where the landing does and the gap left behind the
    // wall is 0.45, which is half a body and so nowhere.
    let back = head.z + LANDING_WIDE * 0.5 - RAIL_THICK - STATION_EAVES;
    let east = head.x - STATION_EAST;

    (east, east - STATION_LONG, back - STATION_DEEP, back)
}

/// The waystation at the head of the work. Spec 0428.
///
/// **A place and not a shelter from anything.** Jake, looking at the head
/// of a four-span bridge: *can you see how this is a confusing place to
/// land as a user on the bridge?* Everything in that frame was hundreds
/// of metres long and painted one gradient, so there was nothing in it a
/// body's own size to measure the rest against. This is that thing.
///
/// **Open down its south side.** A closed box is a shed with a door to
/// find. Open, you can see the inside of it from the moment you arrive,
/// and standing in it you still have the gantry, the drop and the rest of
/// the arc in front of you, which is what spec 0426 put there.
///
/// **The gable faces the way you come.** The ridge runs along the bridge,
/// so the last of the climb has a triangle on a rectangle in it, which is
/// the one silhouette nobody has to be told to read.
///
/// **The crane's own timber**, through the same `Member` and the same
/// `draw_a_member`, so spec 0354 figures its boards and the two things up
/// here are made of one material rather than two that nearly match.
pub fn waystation(reaches: f32, far: f32) -> Vec<Member> {
    let mut out = station_shell(reaches, far);

    out.extend(station_roof(reaches, far));

    out
}

/// Everything of it but the roof: what is drawn and what stops you.
///
/// **The roof is not in here** because it oversails the walls by
/// `STATION_EAVES` on all four sides, and a box round that is a brim you
/// walk into half a metre before the doorway.
pub fn station_shell(reaches: f32, far: f32) -> Vec<Member> {
    let head = head(reaches, far);
    let (east, west, south, north) = station_at(reaches, far);
    let floor = head.y;
    let along = (east + west) * 0.5;
    let middle = (south + north) * 0.5;
    let mut out = Vec::new();

    // the floor, laid on the slab and proud of it
    out.push(member(
        vec3(along, floor + STATION_BOARD * 0.5, middle),
        vec3(STATION_LONG, STATION_BOARD, STATION_DEEP),
        MadeOf::Timber,
    ));

    // the back wall, and the two gable ends. Each runs the full corner,
    // so two of them meet rather than leaving a notch.
    out.push(member(
        vec3(
            along,
            floor + STATION_CLEAR * 0.5,
            north - STATION_WALL * 0.5,
        ),
        vec3(STATION_LONG, STATION_CLEAR, STATION_WALL),
        MadeOf::Timber,
    ));

    for side in [east, west] {
        let step = (side - along).signum() * STATION_WALL * 0.5;

        out.push(member(
            vec3(side - step, floor + STATION_CLEAR * 0.5, middle),
            vec3(STATION_WALL, STATION_CLEAR, STATION_DEEP),
            MadeOf::Timber,
        ));

        // and the gable over it, stepped rather than cut, because a
        // triangle here is a mesh of its own and the steps are under
        // the roof boards from every angle but straight on the end.
        //
        // **Each step is the width the triangle has at its top**, so it
        // stands inside the slope rather than through it.
        for n in 0..STATION_GABLE {
            let share = n as f32 / STATION_GABLE as f32;
            let next = (n + 1) as f32 / STATION_GABLE as f32;

            out.push(member(
                vec3(
                    side - step,
                    floor + STATION_CLEAR + STATION_RIDGE * (share + next) * 0.5,
                    middle,
                ),
                vec3(
                    STATION_WALL,
                    STATION_RIDGE / STATION_GABLE as f32,
                    STATION_DEEP * (1.0 - next),
                ),
                MadeOf::Timber,
            ));
        }
    }

    // the two posts at the open corners, carrying the eaves
    for side in [east, west] {
        let step = (side - along).signum() * STATION_POST * 0.5;

        out.push(member(
            vec3(
                side - step,
                floor + STATION_CLEAR * 0.5,
                south + STATION_POST * 0.5,
            ),
            vec3(STATION_POST, STATION_CLEAR, STATION_POST),
            MadeOf::Timber,
        ));
    }

    // and the eaves plate along the open side, which is what a post
    // carries and what stops the opening reading as a hole in a wall
    out.push(member(
        vec3(
            along,
            floor + STATION_CLEAR - STATION_WALL * 0.5,
            south + STATION_WALL * 0.5,
        ),
        vec3(STATION_LONG, STATION_WALL, STATION_WALL),
        MadeOf::Timber,
    ));

    // the bench down the back wall, which is the thing that says you
    // could stay
    //
    // **Its own numbers and not the cabin's.** `cabin::BENCH_UP` and its
    // neighbours are a bench at a table in a village room, and a bench
    // down the back of a shelter is a bench that happens to be a similar
    // size. Two uses that would not move together get two numbers.
    let seat = north - STATION_WALL - STATION_SEAT_DEEP * 0.5;

    out.push(member(
        vec3(along, floor + STATION_BOARD + STATION_SEAT_UP, seat),
        vec3(
            STATION_LONG - STATION_WALL * 2.0,
            STATION_SEAT_THICK,
            STATION_SEAT_DEEP,
        ),
        MadeOf::Timber,
    ));

    for end in [-1.0f32, 1.0] {
        out.push(member(
            vec3(
                along + end * (STATION_LONG * 0.5 - STATION_WALL - 0.45),
                floor + STATION_BOARD + STATION_SEAT_UP * 0.5,
                seat,
            ),
            vec3(
                STATION_LEG,
                STATION_SEAT_UP,
                STATION_SEAT_DEEP - STATION_LEG,
            ),
            MadeOf::Timber,
        ));
    }

    // and the brazier at the open end, which is why you can see any of
    // the above after dark. Spec 0428, and this building's own rule:
    // every lamp sits in a fitting.
    let fire = station_fire(reaches, far);

    out.push(Member {
        at: fire - Vec3::Y * STATION_FIRE_DEEP * 0.5,
        size: vec3(STATION_FIRE_WIDE, STATION_FIRE_DEEP, STATION_FIRE_WIDE),
        lean: glam::Quat::IDENTITY,
        made: MadeOf::Round,
    });

    for leg in 0..3 {
        let turn = leg as f32 / 3.0 * std::f32::consts::TAU;
        let foot = fire
            + vec3(
                turn.cos() * STATION_FIRE_WIDE * 0.42,
                -STATION_FIRE_UP - STATION_FIRE_DEEP,
                turn.sin() * STATION_FIRE_WIDE * 0.42,
            );

        out.push(run(
            fire - Vec3::Y * STATION_FIRE_DEEP,
            foot,
            STATION_LEG,
            MadeOf::Iron,
        ));
    }

    out
}

/// How many steps a gable is cut into, and how many courses of boards
/// each slope of the roof is laid in.
pub const STATION_GABLE: usize = 5;
pub const STATION_COURSES: usize = 3;

/// The bench down the back wall: how high its top is, how deep, how
/// thick the seat board is and how square its legs are.
pub const STATION_SEAT_UP: f32 = 0.46;
pub const STATION_SEAT_DEEP: f32 = 0.5;
pub const STATION_SEAT_THICK: f32 = 0.08;
pub const STATION_LEG: f32 = 0.09;

/// The brazier: how wide the bowl is, how deep, and how high its rim
/// stands over the floor boards.
pub const STATION_FIRE_WIDE: f32 = 0.78;
pub const STATION_FIRE_DEEP: f32 = 0.2;
pub const STATION_FIRE_UP: f32 = 0.5;

/// How hot it burns, and how far its light carries.
pub const STATION_FIRE_KILOWATTS: f32 = 30.0;

/// How much of the bowl's width the coals fill, and how wide a ring
/// the brazier is drawn as.
///
/// **A pan is not a ring.** `valhalla::ring_coals` lays its coals over
/// `RING_BED` of the width it is given, because a fire ring has stones
/// round it and the fire is the middle of it. A brazier has a rim, and
/// the fire fills the pan inside it. Told the bowl's width straight,
/// it put a bed a quarter of a metre across in a bowl three quarters
/// of one: a small bright thing on a large dark base, which is what a
/// lamp looks like. So the number said here is how much of the pan the
/// coals take, and the nominal width the ring wants follows from it.
pub const STATION_FIRE_BED: f32 = 0.44;

pub fn station_fire_ring() -> f32 {
    STATION_FIRE_WIDE * STATION_FIRE_BED / crate::valhalla::RING_BED
}

/// And how thick the wood on it is.
///
/// **Kindling, because a brazier is not a yard fire.** `valhalla::LOG_THICK`
/// is 0.22, a billet for a ring two metres across, and this bed is half
/// a metre: three of those on it are cordwood in a bucket, and the
/// flame, lifted off the coals in billets, floated a third of a metre
/// over the top of them. Jake, 2027-01-01, looking at it: *almost a
/// believable fire in a sconce.*
pub const STATION_FIRE_LOG: f32 = 0.06;

/// Where the coals in it sit.
///
/// **At the open end and off the middle**, so the light falls out of the
/// doorway and across the landing rather than only onto the back wall,
/// and so that walking in you pass it rather than walk into it.
pub fn station_fire(reaches: f32, far: f32) -> Vec3 {
    let head = head(reaches, far);
    let (east, _west, south, north) = station_at(reaches, far);

    vec3(
        east - STATION_WALL - STATION_FIRE_WIDE,
        head.y + STATION_BOARD + STATION_FIRE_UP + STATION_FIRE_DEEP,
        (south + north) * 0.5 - 0.6,
    )
}

/// The roof over it: two slopes of boards, cut into courses.
///
/// **Cut, because a course in one piece is a plank.**
/// `roofing::coursed` is the village's shingles and the steading's turf
/// and is this as well, rather than a third account of the same
/// staggering.
pub fn station_roof(reaches: f32, far: f32) -> Vec<Member> {
    let head = head(reaches, far);
    let (east, west, south, north) = station_at(reaches, far);
    let floor = head.y;
    let along = (east + west) * 0.5;
    let middle = (south + north) * 0.5;
    let long = STATION_LONG + STATION_EAVES * 2.0;
    let mut out = Vec::new();

    // how far out the eave stands from the ridge, and how steep that
    // makes the slope. Said once: the lean, the length of a board and
    // where a course sits all read it.
    let out_to = STATION_DEEP * 0.5 + STATION_EAVES;
    let pitch = STATION_RIDGE.atan2(out_to);

    for side in [-1.0f32, 1.0] {
        // **The lean is about x and its sign is the side.** A box whose
        // length runs along z, turned by `Rx(t)`, sends +z to
        // `(0, -sin t, cos t)`: down for a positive turn. The north
        // slope runs from the ridge out along +z and downhill, so it
        // takes +pitch, and the south slope the other.
        let lean = glam::Quat::from_rotation_x(side * pitch);
        let ridge = floor + STATION_CLEAR + STATION_RIDGE;
        let slope = STATION_RIDGE.hypot(out_to);

        for course in 0..STATION_COURSES {
            let up = (course as f32 + 0.5) / STATION_COURSES as f32;

            for (at, piece) in crate::roofing::coursed(long, 0.9, 0.035, course) {
                out.push(Member {
                    // **`coursed` is centred on nought**, whatever its
                    // doc line says about along the roof, so a piece is
                    // placed off the middle and not off the end. Taken
                    // off the end, the whole roof stood three and a
                    // half metres west of its own walls.
                    at: vec3(
                        along + at,
                        ridge - STATION_RIDGE * up,
                        middle + side * out_to * up,
                    ),
                    size: vec3(piece, STATION_SLATE, slope / STATION_COURSES as f32),
                    lean,
                    made: MadeOf::Timber,
                });
            }
        }
    }

    out
}

/// Where the waystation is looked at from: standing on the landing off
/// its open corner, at a body's eye height, with the whole of it in the
/// frame.
///
/// **On the landing and not in the air**, which is the point of the
/// picture: what this room is for is the thing at a body's own size, so
/// the camera stands where a body stands.
pub const STATION_SEEN_UP: f32 = 1.7;
pub const STATION_SEEN_OFF: f32 = 3.0;
pub const STATION_SEEN_BACK: f32 = 9.0;

/// What the waystation is called, to the word that takes you there and
/// to the shot of it.
pub const STATION_SLUG: &str = "waystation";

pub fn station_seen_from(reaches: f32, far: f32) -> (Vec3, Vec3) {
    let head = head(reaches, far);
    let (east, west, south, north) = station_at(reaches, far);
    // **And kept on the landing, which is the thing it is standing on.**
    // A camera a step off the east edge is a camera with nothing under
    // it, and a landmark plants a body rather than hanging one: it falls
    // for as long as the shot is held, so `--go waystation` came back as
    // the field from twenty metres up at one span and as clear sky at
    // four. `STATION_SEEN_OFF` was three metres east of the gable and
    // the gable was four metres in, until spec 0428's second pass moved
    // it to two to fit a landing of nine. Three from a gable two in is
    // half a metre past the edge.
    //
    // So the offset is what there is room for rather than what was
    // asked: the landing's own east edge, less the width a body needs
    // to stand clear of it. — `tests::the_waystations_camera_stands_on_the_landing`
    let slab = landing(reaches, far)[0];
    let stands = (east + STATION_SEEN_OFF).min(slab.max.x - crate::RADIUS * 2.0);

    (
        vec3(stands, head.y + STATION_SEEN_UP, south - STATION_SEEN_BACK),
        vec3(
            (east + west) * 0.5,
            head.y + STATION_CLEAR * 0.5,
            (south + north) * 0.5,
        ),
    )
}

/// What the waystation stops you with: its shell, which is everything
/// but the roof.
pub fn station_solid(reaches: f32, far: f32) -> Vec<Aabb> {
    station_shell(reaches, far)
        .iter()
        .map(Member::whole)
        .collect()
}

/// Whether a body at this flat spot is standing on the landing, and so
/// goes where the landing goes. Spec 0315.
///
/// **The landing's own footprint and a step either side of it.** The
/// parapets stand on the slab, the gantry's posts stand on the slab, and
/// a body up here is on the slab or it is on the deck, which is carried
/// by `ride` instead.
pub fn rides_with_the_head(reaches: f32, far: f32, flat: Vec3) -> Option<Vec3> {
    let head = head(reaches, far);
    let slab = landing(reaches, far)[0];
    let out = crate::walk::STEP;

    match flat.x >= slab.min.x - out
        && flat.x <= slab.max.x + out
        && flat.z >= slab.min.z - out
        && flat.z <= slab.max.z + out
        && (flat.y - head.y).abs() < RAIL_UP + crate::walk::CLIMBS
    {
        true => Some(flat - head),
        false => None,
    }
}

/// How far from the gantry you can work it.
///
/// **Not the room's own reach, which is the one place in this building
/// that argument fails.** It was `crate::room::REACH`, on the reasoning
/// that a crane you can work from the middle of the landing is a button
/// on the scenery and one you have to walk up to is a machine. True of a
/// cabinet, a case and a door, and wrong here, because four metres puts
/// you under the jib: the posts stand either side of you and the beam is
/// overhead, so the only part of the machine in frame is the stone, and
/// at the press that stone goes down out of sight behind the parapet.
///
/// The thing is at its best from about fourteen metres back down the
/// deck, where the posts, the beam, the jib, the fall and the piece are
/// all in one frame with the road running up to them. Eight, fourteen
/// and sixteen metres were rendered, standing on the deck's own line:
/// eight runs the posts off the top of the frame and shows no road,
/// sixteen is the fourteen shot smaller. Sixteen is the reach so that
/// the plate is already up when you stop at fourteen, rather than
/// appearing as you stop.
pub const WORKED_FROM: f32 = 16.0;

/// Where the gantry is and where you stand to work it, both placed. Spec
/// 0314.
///
/// **One answer for the tour and the test.** Both want the same two
/// points and neither has any business working them out of the frame's
/// constants, which is how two accounts of one place start.
///
/// **It stands on the landing, which is not the same question as how
/// far the key carries.** The spot was [`WORKED_FROM`] halved, so when
/// that reach grew from four metres to sixteen on 2026-12-21 the tour
/// stepped back off the landing onto the deck, and the deck does not
/// ride the head: `rides_with_the_head` carries what is on the slab, so
/// the walk pressed, the landing left without it, and the trail never
/// reached the watchman. Half the landing's own length, which is the
/// question actually being asked.
pub fn at_the_crane(reaches: f32, far: f32) -> Option<(Vec3, Vec3)> {
    let standing = gantry(reaches, far);

    if standing.is_empty() {
        return None;
    }

    let head = head(reaches, far);
    let (anchor, turn) = crate::world::riding(head);
    let posts = head.x - LANDING_OUT + GANTRY_IN;
    let put = |at: Vec3| anchor + turn * (at - head);

    Some((
        put(vec3(posts, head.y + GANTRY_TALL * 0.5, head.z)),
        put(vec3(head.x - LANDING_OUT * 0.5, head.y + 1.0, head.z)),
    ))
}

/// Whether you are looking at the gantry, near enough to put a hand on it.
///
/// **One box round the whole frame rather than a post at a time.** You
/// point at a crane, not at a member of it, and three boxes to sight
/// against would be three answers to one question.
pub fn worked(reaches: f32, far: f32, from: Vec3, way: Vec3) -> bool {
    let way = way.normalize_or_zero();
    let standing = gantry(reaches, far);

    if way == Vec3::ZERO || standing.is_empty() {
        return false;
    }

    let head = head(reaches, far);
    let mut low = standing[0].min;
    let mut high = standing[0].max;

    for box_ in standing.iter().skip(1) {
        low = low.min(box_.min);
        high = high.max(box_.max);
    }

    // **Read in the bridge's own frame and not in the world.** It used to
    // carry the box out to where the landing rides and test it square
    // there, which answers correctly about what you are pointing at and
    // wrongly about how far away it is: `world::placed` wraps this flat
    // plan onto a globe, and out here that stretches a distance by about
    // a sixth. Fourteen metres of deck measured as sixteen, which is how
    // a reach of sixteen refused a stone fourteen metres in front of it.
    //
    // `read` next door already does it this way, and now the two reaches
    // are in the one frame and can be compared with each other.
    let (anchor, turn) = crate::world::riding(head);
    let back = turn.inverse();
    let (eye, aimed) = (back * (from - anchor) + head, back * way);

    crate::room::slab(eye, aimed, &Aabb::new(low, high)).is_some_and(|off| off <= WORKED_FROM)
}

/// What hangs off the jib: the fall, and the stone on the end of it.
///
/// **Stopped mid-lift and not set down.** A stone on the landing is
/// material; a stone in the air is a job somebody walked away from, and it
/// is the only thing up here that says the work stopped rather than ended.
/// How far through laying the span that is winding out now is, nought at
/// the press and one when the road has arrived. `None` when nothing is
/// going out.
///
/// **Because the stone used to leave on the frame you pressed.** Spec 0314
/// gave the crane the action and `slung` showed a stone exactly while one
/// was owed, so the press spent the owing and the stone was gone before
/// the span had moved a metre. Six seconds of `winding` then ran with
/// nothing attached to them: Jake's own frames, 2026-12-21, are a stone
/// hanging at 0.9 seconds and empty sky at 2.2, with the only evidence
/// that anything happened being to turn round and see the old deck behind
/// you.
///
/// Read off the two reaches rather than kept as a clock of its own. What
/// the trail owes and what the deck has arrived at are already two numbers
/// for exactly these six seconds, per spec 0119, so a third would be a
/// third account of one thing.
///
/// **Clamped at a span's worth behind.** Two earned and one laid moves the
/// owed reach by one span while the drawn one is still coming; more than a
/// span behind reads as nought, which is the stone still up at the jib.
pub fn laying(drawn: f32, owed: f32) -> Option<f32> {
    if drawn >= owed {
        return None;
    }

    let span = 1.0 / (Asked::every().len() + 1) as f32;

    Some((1.0 - (owed - drawn) / span).clamp(0.0, 1.0))
}

/// SPARKLE, look six: the glitter is weather of its own.
///
/// **His own comparison, taken literally.** *Tiny, as detailed as the
/// clouds in the sky.* A cut picture cannot be: a speck a texel wide is
/// averaged away by the third mip and the whole band goes out at fifty
/// metres, which is what look five did. What holds its grain at every
/// distance is the thing he named, because the clouds are marched
/// through rather than drawn, so this is a cloud: a patch of weather the
/// size of the working edge, hung on the deck's head, lighting itself.
pub const PUFF_UNDER: f32 = 3.0;
pub const PUFF_OVER: f32 = 18.0;
pub const PUFF_WIDE: f32 = 80.0;
pub const PUFF_GRAIN: f32 = 11.0;
pub const PUFF_COVER: f32 = 0.78;

/// How much of a ray a metre of the glitter takes.
///
/// **Thin, because you stand in it.** The crane works at the growing
/// edge and the patch is hung there, so anyone watching a span go out
/// is inside the cloud, and every metre of it counts twice: once over
/// the hundreds of metres out to the far side of the patch, which is
/// the glitter, and once over the three between your eye and the
/// gantry's own timber, which is a green film over the wood.
///
/// At 0.055 those two came out the wrong way round. Measured at the
/// gantry mid-lay against the same frame with no cloud in it, the near
/// post moved 38 and the sparkle moved 25: the wash was stronger than
/// the thing it was washing. At 0.012 the post moves 12 and the
/// sparkle 16.
///
/// It goes that way because the far reading saturates and the near one
/// does not. A ray takes `1 - exp(-dense * metres)`, so across a
/// hundred and sixty metres of patch a fifth of the density still
/// takes most of the light, while across three metres of air it takes
/// almost none. Thinning costs the glitter a third and costs the wash
/// two thirds.
///
/// **Spec 0417 tried to fix this by distance and it was the wrong
/// lever.** Turning the glitter off near the eye turns it off at the
/// gantry, which is where you stand to watch it, and Jake: *we lost
/// the sparkles that made it beautiful.* Lifting the patch clear
/// overhead was tried too and takes it out of the frame. Only the
/// density separates the two readings, because only the density is
/// what makes them different.
pub const PUFF_DENSE: f32 = 0.012;
pub const PUFF_BURNS: f32 = 2.6;
pub const PUFF_TURNS: f32 = 0.33;
pub const PUFF_CHURNS: f32 = 3.5;
/// What share of the lay the glitter takes to come up, and the same
/// again to go out.
///
/// **Because it was switched on and off.** Jake, 2026-12-31, off a clip
/// of a span landing: *the last half second or so isn't smooth.
/// Everything up until it is good, but then it snaps to a landing.*
/// `laying` answers yes or no, and the cloud was drawn on that answer,
/// so the whole of it arrived in one frame and left in one. Measured
/// across the landing, the frame that ended the lay moved three times
/// as much as any frame of the lay itself, and every frame after it
/// moved nothing at all.
///
/// The deck's own wind already eases off: `winding` brakes on a square
/// root and arrives at no speed. It was only ever the light that
/// snapped.
///
/// A fifth of the lay, which at `WINDS` of six is a little over a
/// second.
///
/// **The near end only, since spec 0421.** It eased out at the far end
/// too until Jake asked for the glitter to stay: *the sparkles should
/// linger after the segment lands.* What the far end does now is
/// [`PUFF_LINGERS`], which is the same easing against the clock rather
/// than against the lay.
pub const PUFF_FADES: f32 = 0.2;

/// How much of the glitter stands on a head that is not moving.
///
/// **Because the bridge is unfinished whether or not you are working
/// it.** Jake, 2027-01-01: *the sparkles should linger after the
/// segment lands, it's a nice effect. I want to use it even when not
/// actively laying a section.* Spec 0412 drew the patch on `laying`
/// alone, so it existed only during the six seconds a span winds out
/// and the head stood bare the rest of the time.
///
/// Under a half, so that laying one is still the thing that lights it
/// up: the glitter says *here is where the road ends* at rest and
/// *here is where it is going* while a span is on its way, and those
/// have to read differently or the second says nothing.
pub const PUFF_RESTS: f32 = 0.45;

/// How long the glitter takes to settle back to [`PUFF_RESTS`] once a
/// span has landed, in seconds.
///
/// **Against the clock and not against the lay**, because a lay is over
/// by the time this starts. It reads off the same `landed_since` the
/// crane's reload does, per spec 0418, so there is one account of when
/// the span landed rather than two.
///
/// Three seconds against `WINDS` of six, so settling takes half as long
/// as the work it follows: long enough to read as the light going out
/// of the thing rather than as the thing being switched off.
pub const PUFF_LINGERS: f32 = 3.0;

pub const PUFF_RISES: f32 = 0.08;
pub const PUFF_THINS: f32 = 0.22;

/// How far out in front of the road's edge the glitter hangs, in metres.
///
/// **Ahead of the work and not on it.** Jake, having seen it sitting on
/// the head: *make it lead the edge instead of sitting on it.* A patch
/// centred on the edge spreads back over road already laid as much as
/// forward, which reads as the end of the bridge being foggy rather than
/// as the bridge arriving. The light goes first and the road comes up
/// under it, which is the half of *magically extends* that the grain on
/// its own does not say.
///
/// A little over half [`PUFF_WIDE`], so the patch's near side still has
/// the working edge in it and its bulk is out in the air.
pub const PUFF_AHEAD: f32 = 46.0;

/// **Without its shape, which the caller hangs on after.** A `VolumeId`
/// is the engine's and cannot be made up, so a signature that took one
/// would be a function no test could call. Everything here that is worth
/// holding is held.
pub fn sparkle_cloud(
    reaches: f32,
    drawn: f32,
    owed: f32,
    since: f32,
    landed: f32,
) -> Option<blitzkit::renderer::scene::Cloud> {
    let down = laying(drawn, owed);

    // **A finished bridge still wears none.** Spec 0412, and the half of
    // it spec 0421 left standing: the glitter is what says the road is
    // unfinished, so a road that is finished has nothing for it to say.
    //
    // **Nor one that has not started.** `reach` gives the bridge one
    // span before anything is earned, so a fresh game has a stub
    // standing out over the void, and the head of that stub is 207
    // metres from the pond. A glitter that stands all the time stood
    // there: the pond's reflection went pale and the sky over the
    // village moved, in eighteen picture tests of rooms with no bridge
    // work in them at all. The same sentence as the line above it, at
    // the other end: the glitter says the road is being built, and a
    // road nobody has earned a span of is not being built.
    let span = 1.0 / (Asked::every().len() + 1) as f32;

    if down.is_none() && (owed >= 1.0 || owed <= span) {
        return None;
    }

    let eased = |share: f32| {
        let share = share.clamp(0.0, 1.0);

        share * share * (3.0 - 2.0 * share)
    };
    // **Up over `PUFF_FADES` of the lay, and back down over
    // `PUFF_LINGERS` seconds once it has landed**, smoothed at both ends
    // of each ramp so there is no corner where one starts or stops. The
    // two meet at full strength on the frame the span lands, which is
    // the frame Jake saw the old fade snap on.
    let strength = match down {
        Some(down) => PUFF_RESTS + (1.0 - PUFF_RESTS) * eased(down / PUFF_FADES),
        None => 1.0 - (1.0 - PUFF_RESTS) * eased(landed / PUFF_LINGERS),
    };

    let middle = crate::world::middle();
    let head = crate::world::placed(deck_at(reaches, 1.0, drawn));
    // where this span puts the edge when it lands, which is where the
    // glitter is pointing all along
    let lands = crate::world::placed(deck_at(reaches, 1.0, owed));
    // **Along the straight between the two, and not along the arc.**
    // Spec 0316: the owed reach is a bigger arc than the drawn one and
    // the two edges lie on no single curve, so there is no arc to run
    // along. What joins them is where the edge itself goes over the six
    // seconds, and over one span that path is very nearly straight.
    let gap = head.distance(lands);
    // **Shrinking to nothing as the span lands.** The lead is capped at
    // what is left, so the glitter never hangs past the place the road
    // is going, and the last thing it does is settle onto it.
    let ahead = head.lerp(lands, (PUFF_AHEAD / gap.max(1e-3)).min(1.0));
    let out = ahead - middle;
    // **Deep enough to hold both ends of the lead.** The band is a shell
    // round the ball, and the edge climbs as it goes: leading by
    // `PUFF_AHEAD` up a slope this steep lifts the glitter forty metres,
    // which a band hung off the lead alone carries clean off the road it
    // is supposed to be leading. So the floor is under whichever of the
    // two is lower and the ceiling over whichever is higher.
    let high = out.length();
    let stands = (head - middle).length();

    Some(blitzkit::renderer::scene::Cloud {
        at: middle,
        floor: high.min(stands) - PUFF_UNDER,
        ceiling: high.max(stands) + PUFF_OVER,
        shape: None,
        across: PUFF_GRAIN,
        // **The thickness alone, since spec 0421.** Both were scaled
        // while the glitter went out at the end of a lay, because a
        // cloud thinned without being cleared is a haze that never
        // quite goes. It no longer goes: it settles to `PUFF_RESTS`
        // and stands there, so there is nothing for the coverage to
        // clear. Left scaled it cleared anyway, and under about two
        // thirds the layout had too little of the patch to put a puff
        // anywhere, so the glitter did not thin out as `PUFF_RESTS`
        // came down, it vanished between one value and the next.
        cover: PUFF_COVER,
        dense: PUFF_DENSE * strength,
        // **Churning rather than still**, so it reads as something
        // happening and not a lump of fog parked on the end.
        drift: out.normalize_or_zero() * (since * PUFF_CHURNS),
        reach: PUFF_WIDE,
        banks: 0.0,
        toward: out.normalize_or_zero(),
        // **Nought, so it is its own light.** Spec 0157: the march
        // toward the sun is not walked and `sunlit` is all of its
        // colour, which is how it glows at any hour.
        sunward: Vec3::ZERO,
        // **Through the road's own seven stops rather than one of
        // them**, since a cloud takes a single colour and the bridge
        // is a rainbow: turning slowly through the spectrum is how
        // one colour says rainbow.
        sunlit: spectrum((since * PUFF_TURNS).rem_euclid(1.0)) * PUFF_BURNS,
        ambient: Vec3::ZERO,
        rises: PUFF_RISES,
        thins: PUFF_THINS,
    })
}

/// Where the stone hanging off the jib is: the fall, then the stone.
///
/// `down` is [`laying`]'s answer: `None` for a stone waiting to be laid,
/// and nought to one for one on its way to the deck.
pub fn slung(reaches: f32, far: f32, trail: &Trail, down: Option<f32>) -> Option<(Aabb, Waiting)> {
    let owes = trail.owes();
    // **A stone in the crane means a span to lay, and nothing else does.**
    // Spec 0314. Jake: *a crane and stone suggest action is possible.* They
    // do, and now it is: the jib holds a stone exactly when you have earned
    // a span and not laid it, so the thing that invites a hand is only
    // there when a hand would do something.
    // **A stone on its way counts as a stone**, where it used to count as
    // none. The press spends the owing and the laying begins in the same
    // breath, so asking only what is owed is asking after the one frame
    // the answer has stopped being true.
    if far >= 1.0 || (owes == 0 && down.is_none()) {
        return None;
    }

    let head = head(reaches, far);
    let at = head.x - LANDING_OUT + GANTRY_IN - GANTRY_JIB + GANTRY_THICK;
    let top = head.y + GANTRY_TALL - GANTRY_THICK;

    // held at the jib, and paid out to the deck as the span goes. The road
    // it is being laid for is further out than this, which nothing here
    // pretends otherwise about: what the gesture says is that the stone
    // went down over the edge, and from the landing that is what it looks
    // like, because the parapet takes it as it passes.
    let rests = head.y + SLUNG.y;
    let hangs = (top - SLUNG_DROP) + (rests - (top - SLUNG_DROP)) * down.unwrap_or(0.0);
    let half = FALL_THICK * 0.5;

    // **The span it is, and not a slab.** Jake, 2027-01-01, looking up
    // at it from under the jib: *it's too plain.* It was: the thing in
    // the sling is the next piece of road, and the five behind it on
    // the landing have said so since spec 0313, each carrying a strip
    // of the rainbow it becomes, a kerb either side wearing the colour
    // of the room that paid for it, and that room's own token on its
    // end. This one was a bare box. `block_of` is now the one account
    // of what a block is and this is the sixth caller of it.
    //
    // **The next one to lay**, which is the first room given and not
    // laid, and while one is going down the last one laid.
    //
    // Two cases because the press spends the owing and lays the span in
    // one breath: for the six seconds the stone is on its way to the
    // deck the trail already counts it as laid, and the thing in the
    // sling is that span rather than the one after it.
    let every = crate::trail::Asked::every();
    let what = *every
        .iter()
        .find(|one| trail.given().contains(one) && !trail.laid().contains(one))
        .or_else(|| every.iter().rev().find(|one| trail.laid().contains(one)))?;

    Some((
        Aabb::new(
            vec3(at - half, hangs + RIGGED, head.z - half),
            vec3(at + half, top, head.z + half),
        ),
        block_of(vec3(at - SLUNG.x * 0.5, hangs - SLUNG.y, head.z), what),
    ))
}

/// What the fall ends in and what the stone hangs by: a block, a hook
/// and a two-legged strop. Spec 0355.
///
/// **Taken off the stone's own box and nothing else.** Where the stone
/// is is a question `slung` has already answered, and it answers it
/// differently on every frame a span is going out. Asked a second time
/// here, the hook would hold a stone that is no longer there.
///
/// **The strop passes outside the ends and under.** A leg that stopped
/// on the stone's top would be a rope resting on it; these run to the
/// bottom corners, a finger's width clear of the end faces, so what
/// holds the stone up is under it where it has to be.
pub fn rigging(stone: Aabb) -> Vec<Member> {
    let at = (stone.min.x + stone.max.x) * 0.5;
    let across = (stone.min.z + stone.max.z) * 0.5;
    let top = stone.max.y;
    let block = top + RIGGED - BLOCK_TALL * 0.5;

    // the block the fall ends in, and the hook under it: a shank, the
    // bend, and the point back up, which is the shape that says hook at
    // the one distance anybody sees it from
    let shank = top + RIGGED - BLOCK_TALL - HOOK_DROP;
    let bight = vec3(at + HOOK_OUT * 0.5, shank - HOOK_OUT * 0.4, across);

    // **A pulley and not a lump.** Jake, 2027-01-01, looking straight up
    // at it: *the pulley is just a block.* It was one iron box. A block
    // is a wheel held between two cheeks on a pin, and that is three
    // parts: the two cheeks stand out to the sides with the wheel in
    // the gap between them, so the shape reads as something a rope runs
    // over from every side but dead on.
    let cheek = (BLOCK_WIDE - BLOCK_GAP) * 0.5;
    let mut out = vec![
        member(
            vec3(at, block, across - (BLOCK_GAP + cheek) * 0.5),
            vec3(BLOCK_WIDE, BLOCK_TALL, cheek),
            MadeOf::Iron,
        ),
        member(
            vec3(at, block, across + (BLOCK_GAP + cheek) * 0.5),
            vec3(BLOCK_WIDE, BLOCK_TALL, cheek),
            MadeOf::Iron,
        ),
        Member {
            at: vec3(at, block, across),
            size: vec3(
                BLOCK_WIDE * BLOCK_WHEEL,
                BLOCK_GAP,
                BLOCK_WIDE * BLOCK_WHEEL,
            ),
            lean: glam::Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            made: MadeOf::Round,
        },
        run(
            vec3(at, top + RIGGED - BLOCK_TALL, across),
            vec3(at, shank, across),
            HOOK_THICK,
            MadeOf::Round,
        ),
        run(vec3(at, shank, across), bight, HOOK_THICK, MadeOf::Round),
        run(
            bight,
            vec3(at + HOOK_OUT, shank + HOOK_OUT * 0.5, across),
            HOOK_THICK,
            MadeOf::Round,
        ),
    ];

    // and the strop, a leg to each end of the stone
    for end in [stone.min.z - STROP_CLEAR, stone.max.z + STROP_CLEAR] {
        out.push(run(
            bight,
            vec3(at, stone.min.y + STROP_CLEAR, end),
            FALL_THICK,
            MadeOf::Rope,
        ));
    }

    out
}

/// One block on the landing: a piece of this road before it is road.
///
/// **Three parts and not a painted slab.** Spec 0313 twice tried to make
/// a colour say what these are, and twice Jake read them and said it did
/// not: *these colored blocks don't convey meaning*, and then *the blocks
/// conceptually need work, there's no clear way to know what they mean.*
/// A hue is a label and a label has to be learnt.
///
/// So a block is the span it becomes, at [`UNLAID_SCALE`]: a stone with a
/// strip of the same rainbow lying on it and a kerb down either side of
/// that strip, wearing the colour that kerb will wear up on the deck.
/// Nothing is being said about it. It is the thing.
pub struct Waiting {
    /// The stone it is cut from.
    pub stone: Aabb,
    /// The strip of road lying on it. Its rainbow runs across the width,
    /// the way [`ribbon`] lays the deck's.
    pub road: Aabb,
    /// The kerb down either side of that strip, south then north.
    pub kerbs: [Aabb; 2],
    /// What those kerbs wear: the room that will pay for this span.
    pub paint: Vec3,
    /// Which room that is, which is what stands on the block's end.
    pub what: crate::trail::Asked,
    /// Where that room's own thing stands: a box of [`TOKEN_WIDE`] on
    /// the block's east face, turned towards the way you arrive.
    pub token: Aabb,
}

impl Waiting {
    /// The whole block as one box, which is what you walk round.
    pub fn whole(&self) -> Aabb {
        // **The token too**, since spec 0329 stands it out over the east
        // face and anything standing in the yard has to be in the box the
        // yard is measured against.
        Aabb::new(
            self.stone.min,
            self.kerbs[1].max.max(self.kerbs[0].max).max(self.token.max),
        )
    }
}

/// One waiting block, built where it is told to stand.
///
/// **Said once**, because the block hanging in the crane's sling is the
/// same object as the ones stacked behind it: it is the next span, and
/// spec 0313's whole answer to *these colored blocks don't convey
/// meaning* was that a block is the span it becomes. Built in two
/// places it would have been the same thing drawn two ways, which is
/// how the one in the sling came to be a bare slab while the stack
/// behind it carried road and kerb and a token.
///
/// `at` is the block's west face, its underside and the middle of its
/// width, which is the corner both callers happen to know.
pub fn block_of(at: Vec3, what: crate::trail::Asked) -> Waiting {
    let stone = Aabb::new(
        vec3(at.x, at.y, at.z - SLUNG.z * 0.5),
        vec3(at.x + SLUNG.x, at.y + SLUNG.y, at.z + SLUNG.z * 0.5),
    );
    // the strip of road, floating clear of the stone's own top
    let top = stone.max.y + UNLAID_PROUD;
    let road = Aabb::new(
        vec3(at.x, top, at.z - SLUNG.z * 0.5),
        vec3(at.x + SLUNG.x, top + UNLAID_PROUD, at.z + SLUNG.z * 0.5),
    );
    // and the kerb either side of it, the bridge's own kerb taken
    // down to the block's size
    let (thick, up) = (UNLAID_LIP_THICK, UNLAID_LIP_UP);
    let kerbs = [-1.0f32, 1.0].map(|side| {
        let edge = at.z + side * SLUNG.z * 0.5;

        Aabb::new(
            vec3(at.x, road.max.y, edge.min(edge - side * thick)),
            vec3(
                at.x + SLUNG.x,
                road.max.y + up,
                edge.max(edge - side * thick),
            ),
        )
    });
    // the room's own colour, relit: a block on a landing in
    // daylight is not a ribbon you look along for a kilometre, so
    // [`room_colour`] names the hue and this names the brightness
    let paint = room_colour(what).truncate();

    // and the room's own thing standing on the end of it, turned
    // the way you arrive. Spec 0329.
    let (along, up) = (
        (stone.min.x + stone.max.x) * 0.5,
        (stone.min.y + stone.max.y) * 0.5,
    );
    let token = Aabb::new(
        vec3(
            along - TOKEN_FRAME * 0.5,
            up - TOKEN_FRAME * 0.5,
            stone.min.z - TOKEN_PROUD,
        ),
        vec3(
            along + TOKEN_FRAME * 0.5,
            up + TOKEN_FRAME * 0.5,
            stone.min.z,
        ),
    );

    Waiting {
        stone,
        road,
        kerbs,
        paint: paint / paint.max_element() * UNLAID_PAINT,
        what,
        token,
    }
}

/// The blocks stacked on the landing, waiting their turn: one a room you
/// have not answered, wearing that room's own colour.
///
/// **The road, before it is road.** Each one carries the colour of the
/// band it will be, so what is stacked here is plainly the same rainbow
/// you walked up: the bridge stops because these have not been laid, and
/// nothing has to say so in words.
///
/// **The stack is what is left, and used to be five of them always.**
/// Jake, standing on the landing at three spans: *the blocks are intended
/// as what's left? what's accomplished on the trail? because i count five
/// and i asked for 3 spans.* They were what is left, and they were a
/// constant, so the thing whose whole job is to say how much road there
/// is to come said the same number the whole way up and only went out at
/// the end. Six stones on a bridge with one span standing, five of them
/// stacked and one in the crane, and five of them again with four spans
/// up.
///
/// **So the stack holds what you have not earned**, the crane what you
/// have earned and not laid, and the deck what is laid. Those three and
/// the span nobody paid for are [`SPANS`] at every stage, which is
/// `tests::every_span_is_somewhere` and is the whole account.
///
/// **And the trail and `far` are two readings.** `far` is where the deck
/// has got to and animates over the six seconds a span winds in; the
/// trail is the record. They agree everywhere except those six seconds,
/// which is spec 0119, so one of them cannot stand in for the other.
pub fn unlaid(reaches: f32, far: f32, trail: &Trail) -> Vec<Waiting> {
    let waiting: Vec<crate::trail::Asked> = crate::trail::Asked::every()
        .iter()
        .filter(|one| !trail.given().contains(one))
        .copied()
        .collect();

    if far >= 1.0 || waiting.is_empty() {
        return Vec::new();
    }

    let head = head(reaches, far);
    // back against the north parapet, out of the lane you walk up, and
    // clear of the gantry's own post
    // **And right back against it**, within two centimetres, since spec
    // 0329. It stood a quarter of a metre off the parapet for no reason
    // anybody wrote down, and the token on the block's south face wants
    // every centimetre there is between the stack and the lane.
    let z = head.z + LANDING_WIDE * 0.5 - RAIL_THICK - SLUNG.z * 0.5 - 0.02;
    let west = head.x - LANDING_OUT + GANTRY_IN + GANTRY_THICK + 0.6;
    let step = SLUNG.x + UNLAID_APART;

    waiting
        .into_iter()
        .enumerate()
        .map(|(n, what)| {
            // two to a course, squared up, each course standing on the
            // whole of the one below it rather than on its stone alone.
            //
            // **Squared and not set back.** A hand's width of setback on
            // a block 1.4 long does not read as a stack left by a mason,
            // it reads as a pile that has slipped. Jake, 2026-12-20:
            // *the blocks are stacked poorly.*
            //
            // **And `UNLAID_COURSE` and not `SLUNG.y`.** Stepping by the
            // stone's own height buried every lower block's road strip
            // and its lips inside the stone above, so a pile of five
            // pieces of rainbow road showed one rainbow. The course is
            // the whole block.
            //
            // **Two and not three.** Spec 0328. Three was 4.88 m of the
            // 5.5 the yard has and the third one hung over the head of
            // the deck by half a metre, into the deck's own kerb and
            // into spec 0327's return across the corner: Jake, standing
            // at the stack, *there's some oddness here.* And the setback
            // is `UNLAID_APART` rather than half a step, or a third
            // course puts the pile back in the rail it was moved out of.
            let (row, up) = (n % 2, n / 2);
            let at = vec3(
                west + row as f32 * step,
                head.y + up as f32 * UNLAID_COURSE,
                z,
            );
            block_of(at, what)
        })
        .collect()
}

/// Which waiting block you are looking at, near enough to read.
///
/// **Out here with the gantry and the watchman, and for their reason.**
/// Spec 0333. The stack stands on a landing that is wherever the deck
/// has got to and holds what the trail has not been given, which is
/// twice over a question `crate::room::Room` has no business answering.
///
/// **The nearest and not the first.** They are stacked two to a course
/// and you stand close enough to touch one, so from most of the landing
/// the sight line runs through more than one of them: a line taken from
/// the lane by the bottom block, up at the one beside it, crosses three.
/// The one that answers is the one in front.
///
/// **The eye is carried to the blocks, and not the blocks to the eye.**
/// `worked` does the other thing, putting the gantry's box where the
/// landing is and reading it square to the world, and says why: over
/// ten metres of crane the ground's own turn is nothing. The turn it
/// means is the fall across the yard. The landing's whole frame is a
/// different matter, because the bridge rises 2600 m over a globe, and
/// squaring these boxes against the world moves a corner by 0.34 m with
/// one span laid and 1.43 m with five. They are half a metre high. So
/// the ray goes the other way, back through the landing's own turn, and
/// is read against the blocks where they are written.
pub fn read(
    reaches: f32,
    far: f32,
    trail: &Trail,
    from: Vec3,
    way: Vec3,
) -> Option<crate::trail::Asked> {
    let way = way.normalize_or_zero();

    if way == Vec3::ZERO {
        return None;
    }

    let head = head(reaches, far);
    let (anchor, turn) = crate::world::riding(head);
    let back = turn.inverse();
    let (eye, aimed) = (back * (from - anchor) + head, back * way);

    unlaid(reaches, far, trail)
        .iter()
        .filter_map(|one| {
            crate::room::slab(eye, aimed, &one.whole())
                .filter(|off| *off <= crate::room::REACH)
                .map(|off| (one.what, off))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(what, _)| what)
}

/// How big the room's own thing stands on the end of a waiting block,
/// and how far out from the stone.
///
/// **On the south face and not on the top or the end.** Spec 0329. Jake,
/// looking at the stack: *i still feel like those blocks could have more
/// obvious clues other than color.* The top of a block is where the
/// rainbow is and is also what the next course sits on, so most of the
/// stack has no top you can see; the east end is 0.34 from the next
/// block's west end, so only the last one in a course shows it. The
/// south face is the long one, it faces the lane you walk up, and every
/// block in the pile has its own.
///
/// **Set in a panel of the block's own stone, and not bolted onto it.**
/// It was 0.36 across and stood its whole width proud on the first
/// build, which put a cannonball on the side of each block. Jake: *the
/// idea sounds good but this looks worse.* A mason setting a mark in a
/// face sinks it in a panel, so the stone carries a plaque of itself
/// [`TOKEN_FRAME`] across standing [`TOKEN_PROUD`] off the face, and
/// the emblem lies on that. The round ones bulge out of it like a
/// cabochon rather than standing off it like a ball.
/// How thick the coloured lip down either edge of a waiting block's road
/// strip is.
///
/// **A lip, and not the deck's kerb taken down to size.** That is what
/// it was: `KERB_THICK * UNLAID_SCALE` by `KERB_UP * UNLAID_SCALE`, 0.22
/// by 0.22 on a block half a metre high. Standing along the stack, where
/// the block's own length is foreshortened to nothing, each one read as
/// a green panel the size of spec 0329's token stuck flat to the face.
/// Jake, 2026-12-20: *this looks worse.*
///
/// Half as thick and a quarter as tall is paint on an edge, which is all
/// it has to do now the token says which room it is.
/// How far the stone of one block in the stack stands over the stone of
/// the one under it.
///
/// **The whole block and not its stone.** A block is its stone, the
/// strip of road floating over it and the lip either side of that, and
/// stepping a course by `SLUNG.y` put all three of those inside the
/// stone above: a pile of five pieces of rainbow road showed one
/// rainbow, on the top one. Jake, 2026-12-20: *the blocks are stacked
/// poorly.* Every course shows its own band now, which is what says
/// what the pile is.
pub const UNLAID_COURSE: f32 = SLUNG.y + UNLAID_PROUD * 2.0 + UNLAID_LIP_UP;

pub const UNLAID_LIP_THICK: f32 = KERB_THICK * UNLAID_SCALE * 0.55;

/// And how far it stands over that strip. See [`UNLAID_LIP_THICK`].
pub const UNLAID_LIP_UP: f32 = KERB_UP * UNLAID_SCALE * 0.28;

pub const TOKEN_WIDE: f32 = 0.24;

/// The panel of the block's own stone it is set in, which is what stops
/// it reading as something stuck on.
pub const TOKEN_FRAME: f32 = 0.34;

/// How far that panel stands off the block's face. A finger's width:
/// enough for the shadow line that says it is a panel, and no more.
pub const TOKEN_PROUD: f32 = 0.03;

/// Where the watchman stands, and which way he faces.
///
/// **Off the line you walk in on, and not off the end of it.** Dead centre
/// he is a man standing in a doorway and you would walk into him: a body is
/// 0.9 across. Out at a third of the landing's width he is exactly on the
/// edge of the deck's own six, which is past the lane you come up and so is
/// somebody you never pass. A fifth of it leaves a metre of daylight either
/// side of two bodies and still puts him in front of you.
///
/// **Facing the climb**, which is back east down the deck. The yaw is the
/// one `draw_the_people` reads, where ahead is `(sin, 0, -cos)`, so east is
/// a quarter turn.
pub fn watchman(reaches: f32) -> (Vec3, f32) {
    let top = top(reaches);

    (
        vec3(top.x - WATCHMAN_OUT, top.y, top.z + WATCHMAN_ASIDE),
        std::f32::consts::FRAC_PI_2,
    )
}

/// How far out from the head he stands, and how far off the middle of
/// the road.
///
/// **His own numbers, and they were shares of the landing.** They were
/// `LANDING_OUT * 0.48` and `LANDING_WIDE * 0.20`, which at ten by
/// seven came to 3.4 and 2.0 and were right. What he is placed against
/// is the road you walk up: far enough out that you are on the landing
/// before you reach him, and off the middle by more than a body is wide
/// and less than half the road, so you pass him rather than walk
/// through him or never meet him. Spec 0428 took the landing to
/// twenty-two by fourteen and those two shares to 6.7 and 4.4, and 4.4
/// is outside a road six across:
/// `tests::the_watchman_is_not_in_the_way` said so.
pub const WATCHMAN_OUT: f32 = 3.4;
pub const WATCHMAN_ASIDE: f32 = 2.0;

/// The landing and what stands on it, carried as one thing from the top.
///
/// **A cluster at the end of a thing that leans.** Spec 0136. The deck
/// leans with the ground along its whole run, station by station, because
/// it is eleven hundred metres long. The landing is ten by seven and its slab,
/// its parapet and its piers are level with each other, so it rides from
/// `top` the way the village rides from its own middle.
pub fn rides_on_top(reaches: f32, stood: blitzkit::mesh::Transform) -> blitzkit::mesh::Transform {
    rides_on_head(reaches, 1.0, stood)
}

/// The same, about the head of the work, for a landing that is not at the
/// top yet.
///
/// **One map and not two.** The landing moves up the arc as spans wind in
/// and everything standing on it moves with it; `rides_on_top` is this
/// map asked at the end of the run, so a change to how a cluster is
/// carried cannot reach one of them and miss the other.
pub fn rides_on_head(
    reaches: f32,
    far: f32,
    stood: blitzkit::mesh::Transform,
) -> blitzkit::mesh::Transform {
    let head = head(reaches, far);
    let (anchor, turn) = crate::world::riding(head);

    blitzkit::mesh::Transform {
        position: anchor + turn * (stood.position - head),
        rotation: turn * stood.rotation,
        scale: stood.scale,
    }
}

/// What you can stand on, carried onto the ground. Spec 0136.
///
/// **Each box on its own bit of ground, and not the whole bridge
/// rigidly.** The village rides as one thing because its parts are level
/// with each other and have to stay so. A bridge is the opposite: Jake
/// decided on 2026-11-28 that it leans with the ground rather than
/// standing level on a curve, which is what took the floor off the
/// radius. So a tread eleven hundred metres out is turned by the ground
/// under *it*, and the deck's own climb and the ground's curve compose.
pub fn solid_turned(reaches: f32, far: f32, trail: &Trail) -> Vec<blitzkit::collision::Obb> {
    let (ramp, aloft) = solid_parts(reaches, far, trail);
    let stood = head(reaches, far);
    let (anchor, turn) = crate::world::riding(stood);
    let mut out: Vec<blitzkit::collision::Obb> = ramp.iter().map(crate::world::laid).collect();

    out.extend(aloft.iter().map(|box_| {
        blitzkit::collision::Obb::new(
            anchor + turn * (box_.center() - stood),
            turn,
            box_.size() * 0.5,
        )
    }));

    out
}

/// **Read by tests and no longer by the game**, which takes
/// `solid_turned` above. What is left asks where the bridge roughly is,
/// which is a floor plan question and a wrong thing to walk on.
#[cfg(test)]
pub fn solid(reaches: f32, far: f32, trail: &Trail) -> Vec<Aabb> {
    solid_turned(reaches, far, trail)
        .iter()
        .map(|box_| box_.bounds())
        .collect()
}

/// **Read by tests and no longer by the game.** The game walks
/// [`solid_turned`], which carries the two halves onto the world by their
/// own two maps; this is the floor plan, which is both of them as written.
#[cfg(test)]
pub(crate) fn solid_flat(reaches: f32, far: f32, trail: &Trail) -> Vec<Aabb> {
    let (mut out, aloft) = solid_parts(reaches, far, trail);

    out.extend(aloft);
    out
}

/// What stops you, as two lists: the ramp, and what stands at its top.
///
/// **Two, because they are carried onto the world two different ways.**
/// The deck is eleven hundred metres of staircase following the ground, and
/// every tread leans with the ground under it, which is what
/// [`crate::world::laid`] does to a box. The landing is one flat plate
/// and is drawn by [`rides_on_top`], rigid from [`top`], along with the
/// piers that stand on it and the hall past its west end.
///
/// Laid box by box instead, a corner of that plate goes where the
/// sphere's own stretch puts it rather than where the plate is. The
/// stretch is the radius plus your height over the radius, so while the
/// deck topped out at twenty six metres it was eight parts in a thousand
/// and the gap was centimetres. At fifteen hundred it is half as much
/// again: the landing's colliders came out three metres west of the
/// landing you can see, and the first of them stood across Valhalla's
/// doorway with nothing drawn there at all.
/// `valhalla::tests::the_hall_is_a_way_in_and_a_way_out` is what said so.
fn solid_parts(reaches: f32, far: f32, trail: &Trail) -> (Vec<Aabb>, Vec<Aabb>) {
    // **As far as it has got, and no further.** Spec 0117: the deck is
    // drawn to `reach` and this is what you stand on, so the two read the
    // same number or there is invisible deck past the cut end.
    let mut out = treads(reaches, far);

    out.extend(kerbs(reaches, far));
    // and the earth it comes out of, which is what stops you where the deck
    // is too low to duck under and too high to step over. Spec 0117.
    out.extend(abutment(reaches, far));

    // and the landing and what stands on it.
    //
    // **Asked of the reach and not of the trail.** They say the same thing
    // at rest, `reach` being exactly 1.0 when every question is given, and
    // they come apart for the six seconds the last span is winding in:
    // asked of the trail, the landing would stand in the air at the end of
    // a deck that has not arrived. Spec 0119. It travels up the arc with
    // the head while a span winds in, which is the same answer said for
    // every reach rather than only the last.
    // **`runestone_at` and not `runestone`.** That one takes a trail it
    // has not read since spec 0118 and hands back an `Option` that is
    // always `Some`; this is the place that is left and the stone's own
    // account of where it stands. It stands at the foot, so it rides
    // with the ramp.
    let (stone, size) = runestone_at(reaches);

    out.push(Aabb::from_center_size(stone, size));

    let mut aloft = landing(reaches, far);

    // and the work standing on it, where the work has not finished. Spec
    // 0313. The gantry's posts and the blocks waiting to be laid are
    // things you walk round, not through, and the beam and the jib go in
    // with them because a crane you can walk through at the top and not
    // at the bottom is worse than either.
    //
    // **The slung stone is not here**, which this said it was until
    // 2026-12-20. It hangs 2.2 m over the landing, which is `GANTRY_TALL`
    // less `GANTRY_THICK`, less `SLUNG_DROP`, less its own half-height,
    // so you walk under it; and `gantry` is the only thing listed and
    // cannot know whether a stone is slung, since that takes what the
    // trail owes.
    aloft.extend(gantry(reaches, far));
    // and the waystation, which you walk into and not through. Spec
    // 0428. Its roof is not here: it oversails the walls by 0.45 and a
    // box round it is a brim you walk into a metre before the door.
    aloft.extend(station_solid(reaches, far));
    aloft.extend(unlaid(reaches, far, trail).iter().map(Waiting::whole));
    // and the piers, which oversail the kerb they stand on by enough to
    // put your head in one if they were only drawn
    aloft.extend(piers(reaches, far).into_iter().map(|at| {
        Aabb::from_center_size(
            at + Vec3::Y * (PIER_UP + PIER_CAP) * 0.5,
            vec3(PIER_WIDE, PIER_UP + PIER_CAP, PIER_WIDE),
        )
    }));

    (out, aloft)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const REACHES: f32 = 20.0;
    /// Spec 0428: the waystation stands on the landing and nowhere
    /// over its edge.
    ///
    /// **Against the parapet's inner faces and not the slab's.** The
    /// slab is what the parapet stands on, so a shelter flush with the
    /// slab's edge would be a shelter with a parapet through it.
    #[test]
    fn the_waystation_stands_on_the_landing() {
        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let head = head(REACHES, far);
            let slab = slab(REACHES, far);

            for one in waystation(REACHES, far) {
                let box_ = one.whole();

                assert!(
                    box_.min.x >= slab.min.x - 1e-3
                        && box_.max.x <= slab.max.x + 1e-3
                        && box_.min.z >= slab.min.z - 1e-3
                        && box_.max.z <= slab.max.z + 1e-3,
                    "at {spans} spans a piece of the waystation runs from {:?} to {:?}, \
                     off a landing that runs from {:?} to {:?}",
                    box_.min,
                    box_.max,
                    slab.min,
                    slab.max
                );

                assert!(
                    box_.min.y >= head.y - 1e-3,
                    "at {spans} spans a piece of the waystation hangs to {:.2}, \
                     under a landing whose top is {:.2}",
                    box_.min.y,
                    head.y
                );
            }
        }
    }

    /// Spec 0426, second pass: the ghost of what is coming is not drawn
    /// over the landing, the waystation, or the eye of anyone on it.
    ///
    /// **Measured on the mesh and not on the share.** What went wrong
    /// was geometric — a translucent slab standing where a shelter
    /// stands — so the claim is about where the vertices are, and a
    /// change to how `to_come_from` is worked out cannot pass this by
    /// arithmetic that happens to agree.
    ///
    /// The control is `to_come_from`: hand back `far` and the ghost's
    /// near end sits nine metres inside the landing at every span.
    #[test]
    fn the_ghost_starts_past_the_landing() {
        for spans in 1..SPANS {
            let far = spans as f32 / SPANS as f32;
            let slab = landing(REACHES, far)[0];

            for one in [
                to_come_mesh(REACHES, far),
                to_come_soffit_mesh(REACHES, far),
            ] {
                for vertex in one.vertices.iter() {
                    let at = Vec3::from(vertex.position);

                    assert!(
                        at.x <= slab.min.x + 1e-3,
                        "at {spans} spans the ghost reaches {:.2}, over a landing \
                         whose west lip is at {:.2}",
                        at.x,
                        slab.min.x
                    );
                }
            }
        }
    }

    /// Spec 0428: the brazier burns kindling, and its flame stands on
    /// the wood rather than over it.
    ///
    /// **Because `burn_a_ring` was written for a ring two metres
    /// across.** `valhalla::LOG_THICK` is a billet for that, and the
    /// lift off the coals was counted in billets, so a bed half a
    /// metre wide came out with cordwood stacked in it and the flame
    /// floating a third of a metre over the top. Jake, 2027-01-01:
    /// *almost a believable fire in a sconce.*
    ///
    /// The control is `STATION_FIRE_LOG`: hand it
    /// `valhalla::LOG_THICK` and the flame stands 0.33 over a bed
    /// 0.56 across.
    #[test]
    fn the_brazier_burns_kindling() {
        let wide = station_fire_ring();

        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let fire = station_fire(REACHES, far);
            let bed = crate::valhalla::ring_coals(fire, wide);
            let (burns, _) = crate::valhalla::ring_burns(fire, wide, STATION_FIRE_LOG);

            // the bed is square and the bowl is round, so it is the
            // corners that have to be inside the rim
            assert!(
                bed.size().x * 2.0f32.sqrt() <= STATION_FIRE_WIDE,
                "at {spans} spans the brazier's coals are {:.2} corner to corner in a bowl \
                 {:.2} across",
                bed.size().x * 2.0f32.sqrt(),
                STATION_FIRE_WIDE
            );

            assert!(
                burns.y - bed.max.y < bed.size().x * 0.5,
                "at {spans} spans the brazier's flame stands {:.2} over coals {:.2} across, \
                 which is a flame in the air above a fire and not on one",
                burns.y - bed.max.y,
                bed.size().x
            );

            for (at, long, _, _) in crate::valhalla::ring_wood(fire, wide, STATION_FIRE_LOG) {
                assert!(
                    long <= STATION_FIRE_WIDE && at.y - bed.max.y < bed.size().x * 0.5,
                    "at {spans} spans a billet is {:.2} long and sits {:.2} over the coals, \
                     in a bowl {:.2} across",
                    long,
                    at.y - bed.max.y,
                    STATION_FIRE_WIDE
                );
            }
        }
    }

    /// Spec 0428: the camera that takes its picture stands on the
    /// landing, at every stage of the work.
    ///
    /// **Because a landmark plants a body and a body falls.** This is
    /// not a framing test: off the edge there is nothing underfoot, the
    /// shot is held for a second or two, and what comes back is
    /// whatever is under the bridge by then. It went unnoticed because
    /// the frame it returns is a plausible picture of somewhere.
    ///
    /// The control is `STATION_SEEN_OFF`: take the clamp out and three
    /// metres east of a gable two metres in is half a metre past the
    /// edge at every span.
    #[test]
    fn the_waystations_camera_stands_on_the_landing() {
        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let slab = landing(REACHES, far)[0];
            let (eye, _) = station_seen_from(REACHES, far);

            assert!(
                eye.x >= slab.min.x + crate::RADIUS
                    && eye.x <= slab.max.x - crate::RADIUS
                    && eye.z >= slab.min.z + crate::RADIUS
                    && eye.z <= slab.max.z - crate::RADIUS,
                "at {spans} spans the waystation's camera stands at {:.2}, {:.2}, \
                 off a landing that runs {:.2}..{:.2} by {:.2}..{:.2}",
                eye.x,
                eye.z,
                slab.min.x,
                slab.max.x,
                slab.min.z,
                slab.max.z
            );
        }
    }

    /// Spec 0428: and leaves the crane room to work.
    ///
    /// **A metre, which is what a body needs to pass.** The gap between
    /// the shelter's open side and the gantry's north post is the only
    /// way round the back of the crane, and a gap of 0.6 is a gap you
    /// can see through and not get to.
    #[test]
    fn the_waystation_is_clear_of_the_crane() {
        for spans in 1..SPANS {
            let far = spans as f32 / SPANS as f32;
            let shed: Vec<Aabb> = waystation(REACHES, far).iter().map(Member::whole).collect();

            for one in gantry(REACHES, far) {
                for other in &shed {
                    let apart =
                        (one.center() - other.center()).abs() - (one.size() + other.size()) * 0.5;

                    assert!(
                        apart.x.max(apart.y).max(apart.z) >= 1.0,
                        "at {spans} spans a crane member at {:?} comes within {:.2} of the \
                         waystation",
                        one.center(),
                        apart.x.max(apart.y).max(apart.z)
                    );
                }
            }
        }
    }

    /// Spec 0428: you can walk in off the landing and out again.
    ///
    /// **Through the open side and not over a wall.** Started on the
    /// landing south of it and walked north: a body that ends up inside
    /// the footprint got in, and one that ends up short of the opening
    /// walked into the eaves plate or a post.
    #[test]
    fn nothing_stands_in_the_waystations_doorway() {
        for spans in 1..SPANS {
            let far = spans as f32 / SPANS as f32;
            let head = head(REACHES, far);
            let (east, west, south, north) = station_at(REACHES, far);
            let floor = head.y + STATION_BOARD;
            let along = (east + west) * 0.5;

            // everything up here that a body could meet, which is
            // neither what is under your feet nor what is over your
            // head.
            //
            // **Asked of where a box is and not of which one it is.**
            // Written as two indices into `station_shell` this went
            // green with the open side walled up, because the wall took
            // the eaves plate's slot in the list and so its exemption.
            let clear_of = |box_: &Aabb| box_.max.y <= floor + 0.12 || box_.min.y >= floor + 1.75;
            let in_the_way: Vec<Aabb> = landing(REACHES, far)
                .into_iter()
                .chain(gantry(REACHES, far))
                .chain(station_shell(REACHES, far).iter().map(Member::whole))
                .filter(|box_| !clear_of(box_))
                .collect();

            // a lane a body wide and a body tall, from three metres out
            // on the landing to the middle of the floor
            for step in 0..=24 {
                let at = south - 3.0
                    + (north + south) * 0.5 * 0.0
                    + step as f32 / 24.0 * ((south + north) * 0.5 - (south - 3.0));

                for aside in [-crate::RADIUS, 0.0, crate::RADIUS] {
                    for up in [0.1, 0.9, 1.7] {
                        let here = vec3(along + aside, floor + up, at);

                        for box_ in &in_the_way {
                            assert!(
                                !box_.contains_point(here),
                                "at {} spans, walking into the waystation at {:.2} off the \
                                 middle and {:.2} up runs into a box from {:?} to {:?}",
                                spans,
                                aside,
                                up,
                                box_.min,
                                box_.max
                            );
                        }
                    }
                }
            }
        }
    }

    /// Spec 0428: it is there at every stage and travels with the head.
    ///
    /// **Unlike the crane**, which `crane` empties at the end because a
    /// crane left on a finished span is a crane nobody came back for. A
    /// shelter on a road is not site plant.
    #[test]
    fn the_waystation_travels_with_the_work() {
        let mut was: Option<Vec3> = None;

        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let shed = waystation(REACHES, far);

            assert!(
                !shed.is_empty(),
                "there is no waystation at {} spans",
                spans
            );

            let head = head(REACHES, far);
            let (east, _west, _south, north) = station_at(REACHES, far);
            let off = vec3(east - head.x, 0.0, north - head.z);

            if let Some(was) = was {
                assert!(
                    (off - was).length() < 1e-3,
                    "at {spans} spans the waystation sits {:?} off the head, where it sat {:?}",
                    off,
                    was
                );
            }

            was = Some(off);
        }
    }

    /// Spec 0418: the crane fetches the next piece up rather than
    /// finding it under the jib.
    ///
    /// Jake: *the gantry reloading with a pop is the most noticeable
    /// thing.*
    ///
    /// **Measured as the stone's drop below the head** rather than as
    /// its height. The head climbs four hundred metres while a span
    /// winds out, which swamps the two or three the stone itself moves;
    /// what the reload is about is where the stone hangs on its line,
    /// and that is what this reads.
    #[test]
    fn the_crane_fetches_the_next_piece_up() {
        // **Frame by frame at sixty a second**, driven by `winding`
        // itself, because a reload is quick or slow against the clock
        // and not against its own length: a fetch done in a twentieth
        // of a second is the pop back, and walking it in its own
        // fractions would call that smooth.
        let dt = 1.0 / 60.0;
        let span = 1.0 / (crate::trail::Asked::every().len() + 1) as f32;
        let owed = span * 4.0;

        let mut drawn = owed - span;
        let mut pace = 0.0;
        let mut since = 0.0;
        let mut landed = 0;
        let mut drops = Vec::new();

        for _ in 0..((WINDS + 4.0) / dt) as usize {
            // wound first and read once, the way the building does
            // it: reading `laying` before the wind and using it after
            // is a frame with the stone in two places
            (drawn, pace) = winding(drawn, owed, pace, dt);
            let down = match laying(drawn, owed) {
                Some(gone) => {
                    since = 0.0;
                    Some(gone)
                }
                None => {
                    if landed == 0 {
                        landed = drops.len();
                    }
                    since += dt;
                    hauling(since)
                }
            };
            // one more span owed, which is the whole of the reload's case
            let (_, block) = slung(REACHES, drawn, &owing(2, 1), down)
                .expect("a span is owed, so a stone hangs");
            let stone = block.stone;

            drops.push(head(REACHES, drawn).y - stone.center().y);
        }

        let step = drops
            .windows(2)
            .map(|two| (two[1] - two[0]).abs())
            .fold(0.0f32, f32::max);
        let travel = drops[landed] - drops[drops.len() - 1];

        assert!(
            travel > 1.0,
            "the stone is fetched up {:.3} metres, which is no fetch at all",
            travel
        );

        // **A fiftieth of the travel in one step**, against a reload
        // that used to do the whole of it in one.
        assert!(
            step < travel / 50.0,
            "the stone moves {:.3} metres on its line in one step, of the {:.3} it travels",
            step,
            travel
        );
    }

    /// Spec 0412: the growing edge wears weather of its own, and a
    /// finished bridge wears none.
    ///
    /// The two reaches a laying bridge has: three spans down of six, and
    /// the fourth a third of the way in.
    fn mid_lay() -> (f32, f32) {
        let span = 1.0 / (crate::trail::Asked::every().len() + 1) as f32;
        let owed = span * 4.0;

        (owed - span * 0.67, owed)
    }

    /// **A bridge that is not growing is a bridge that is finished**,
    /// since spec 0421. It used to mean a bridge standing still as well,
    /// and Jake: *I want to use it even when not actively laying a
    /// section.* What a head at rest wears is
    /// `the_glitter_stands_on_a_head_that_is_not_moving`.
    #[test]
    fn no_cloud_stands_over_a_bridge_that_is_not_growing() {
        for landed in [0.0, PUFF_LINGERS, PUFF_LINGERS * 10.0, f32::MAX] {
            assert!(
                sparkle_cloud(REACHES, 1.0, 1.0, 3.0, landed).is_none(),
                "a finished bridge is lit {} seconds after the last span landed",
                landed
            );
        }

        let (drawn, owed) = mid_lay();

        assert!(
            sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0).is_some(),
            "nothing is lit over a span that is winding out"
        );
    }

    /// Where the cloud's own axis meets the height it is hung at, which
    /// is the one point that says where the patch is.
    fn puff_at(drawn: f32, owed: f32) -> Vec3 {
        let puff = sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0).unwrap();

        let head = crate::world::placed(deck_at(REACHES, 1.0, drawn));
        let high = (head - crate::world::middle()).length();

        crate::world::middle() + puff.toward * (puff.ceiling - PUFF_OVER).max(high)
    }

    /// Spec 0412: the glitter goes in front of the work, not over it.
    #[test]
    fn the_cloud_leads_the_edge_it_is_lighting() {
        let (drawn, owed) = mid_lay();
        let head = crate::world::placed(deck_at(REACHES, 1.0, drawn));
        let lands = crate::world::placed(deck_at(REACHES, 1.0, owed));
        let at = puff_at(drawn, owed);
        let lead = at.distance(head);

        assert!(
            (lead - PUFF_AHEAD).abs() < 1.0,
            "the glitter leads the edge by {:.1} m, against {:.1}",
            lead,
            PUFF_AHEAD
        );

        // and in front rather than behind: along the way the edge is
        // going, and never past where it is going to
        assert!(
            (at - head).dot(lands - head) > 0.0,
            "the glitter is {:.1} m from the edge, on the side it came from",
            lead
        );

        assert!(
            lead < head.distance(lands),
            "the glitter is {:.1} m out, past the {:.1} m the span has left",
            lead,
            head.distance(lands)
        );
    }

    /// Spec 0412: and it is still the working edge it is leading.
    ///
    /// **A lead is only a lead while the thing led is inside it.** Push
    /// `PUFF_AHEAD` past the patch's own reach and the glitter is a
    /// cloud in the sky with a bridge somewhere behind it.
    #[test]
    fn the_cloud_still_holds_the_edge_it_leads() {
        let (drawn, owed) = mid_lay();
        let head = crate::world::placed(deck_at(REACHES, 1.0, drawn));
        let puff = sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0).unwrap();
        let high = (head - crate::world::middle()).length();

        assert!(
            puff.floor < high && high < puff.ceiling,
            "the road's edge is at {:.1} and the cloud runs {:.1} to {:.1}",
            high,
            puff.floor,
            puff.ceiling
        );

        assert!(
            puff_at(drawn, owed).distance(head) < puff.reach,
            "the edge stands outside a patch that reaches {:.0} m",
            puff.reach
        );
    }

    /// Spec 0412: the lead runs out as the span lands.
    #[test]
    fn the_cloud_settles_onto_the_place_the_span_lands() {
        let span = 1.0 / (crate::trail::Asked::every().len() + 1) as f32;
        let owed = span * 4.0;
        let lands = crate::world::placed(deck_at(REACHES, 1.0, owed));
        let mut was = f32::MAX;

        for step in 0..=12 {
            let drawn = owed - span * 0.9 * (1.0 - step as f32 / 12.0).max(1e-3);
            let off = puff_at(drawn, owed).distance(lands);

            assert!(
                off <= was + 1e-3,
                "the glitter moved back from the landing, {:.1} m after {:.1}",
                off,
                was
            );

            was = off;
        }

        assert!(
            was < 1.0,
            "at the end of the lay the glitter is still {:.1} m short of the landing",
            was
        );
    }

    /// Spec 0412: it is a patch and not the weather.
    ///
    /// **The one thing that would go unnoticed.** A `reach` of nought
    /// means a cloud that reaches everywhere, which is what every other
    /// cloud in the building is, and a bridge that lit the whole sky
    /// would look deliberate for about a second.
    #[test]
    fn the_cloud_is_a_patch_and_not_the_sky() {
        let (drawn, owed) = mid_lay();
        let puff = sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0).unwrap();

        assert!(
            puff.reach > 0.0 && puff.reach < RUN / 6.0,
            "the cloud reaches {:.0} m, against a span of {:.0}",
            puff.reach,
            RUN / 6.0
        );

        assert!(
            puff.ceiling - puff.floor < puff.reach,
            "the cloud is {:.0} m thick and {:.0} m across, which is a tower",
            puff.ceiling - puff.floor,
            puff.reach
        );
    }

    /// Spec 0412: it carries its own light, so it glows at any hour.
    #[test]
    fn the_cloud_is_its_own_light() {
        let (drawn, owed) = mid_lay();
        let puff = sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0).unwrap();

        assert_eq!(
            puff.sunward,
            Vec3::ZERO,
            "the cloud is lit by the sun, so it goes out at night"
        );

        assert!(
            puff.sunlit.max_element() > 1.0,
            "the cloud's colour is {:?}, which is a surface and not a light",
            puff.sunlit
        );
    }

    /// Spec 0416: the glitter comes up rather than being switched on.
    ///
    /// Jake, off a clip of a span landing: *the last half second or so
    /// isn't smooth. Everything up until it is good, but then it snaps
    /// to a landing.*
    ///
    /// **Both ends of the lay, and neither of them is nought any
    /// more.** 0416 eased the glitter out again over the last fifth of
    /// the lay and spec 0421 took that out: it now begins at
    /// [`PUFF_RESTS`], where the resting head left it, and ends at full,
    /// where the settle picks it up. What this holds is what it always
    /// held, that nothing jumps.
    #[test]
    fn the_glitter_comes_up_without_a_step() {
        let span = 1.0 / (crate::trail::Asked::every().len() + 1) as f32;
        let owed = span * 4.0;
        let steps = 400;
        let thick = |n: usize| {
            let drawn = owed - span * (1.0 - n as f32 / steps as f32);

            sparkle_cloud(REACHES, drawn, owed, 3.0, 0.0)
                .map(|puff| puff.dense)
                .unwrap_or(0.0)
        };
        let most = (0..steps).map(thick).fold(0.0f32, f32::max);
        // **Up to and including the step off the end of the lay**,
        // where `laying` stops answering and the settle takes over.
        // That is the step Jake saw.
        let step = (0..=steps)
            .map(|n| (thick(n + 1) - thick(n)).abs())
            .fold(0.0f32, f32::max);

        assert!(
            most > PUFF_DENSE * 0.99,
            "the glitter never gets past {:.4} of its own {:.4}, so it fades in and never arrives",
            most,
            PUFF_DENSE
        );

        // where the resting head left it, rather than at nothing
        assert!(
            (thick(0) - PUFF_DENSE * PUFF_RESTS).abs() < PUFF_DENSE * 0.02,
            "the lay starts at {:.4} rather than at the resting {:.4}",
            thick(0),
            PUFF_DENSE * PUFF_RESTS
        );
        // and full at the far end, which is where the settle picks it up
        assert!(
            thick(steps) > PUFF_DENSE * 0.99,
            "the lay ends at {:.4} of the glitter's {:.4}, so the settle starts from a step",
            thick(steps),
            PUFF_DENSE
        );

        // **A twentieth of its own thickness a step**, four hundred
        // steps being about the frames a six second lay is drawn in at
        // sixty a second. A fade over a fifth of the lay moves two
        // hundredths of it a frame at the steepest; a switch moves all
        // of it in one, so there is a twenty-fold gap here and nothing
        // delicate about the number.
        assert!(
            step < PUFF_DENSE * 0.05,
            "the glitter moves {:.5} in one step of the lay, against its own {:.4}",
            step,
            PUFF_DENSE
        );
    }

    /// Spec 0421: a bridge that has not started wears none either.
    ///
    /// **The one that cost eighteen picture tests.** Making the glitter
    /// stand all the time made it stand over a bridge with no span in
    /// it, whose head is its foot, and the foot is beside the garden:
    /// the pond's reflection went pale and the sky over the village
    /// moved.
    #[test]
    fn the_glitter_waits_for_the_first_span() {
        let stub = reach(&crate::trail::Trail::new());

        for (since, landed) in [(0.0, 0.0), (3.0, 0.0), (30.0, PUFF_LINGERS * 4.0)] {
            assert!(
                sparkle_cloud(REACHES, stub, stub, since, landed).is_none(),
                "a bridge with no span earned is lit {} seconds in",
                since
            );
        }

        // and the first span earned and winding out is lit, which is
        // where the work starts
        let owed = stub * 2.0;

        assert!(
            sparkle_cloud(REACHES, stub, owed, 3.0, 0.0).is_some(),
            "the first span earned is winding out and nothing is lit"
        );
        assert!(
            sparkle_cloud(REACHES, owed, owed, 3.0, 0.0).is_some(),
            "the first span has landed and the head is dark"
        );
    }

    /// Spec 0421: the glitter stands on a head that is not moving, and
    /// settles onto it rather than going out.
    ///
    /// Jake: *the sparkles should linger after the segment lands, it's
    /// a nice effect. I want to use it even when not actively laying a
    /// section.*
    ///
    /// **Walked in frames of wall clock**, because the settle is
    /// against the clock and not against the lay: a fetch or a fade
    /// done in a twentieth of a second is the snap back, and walking it
    /// in its own fractions would call that smooth.
    #[test]
    fn the_glitter_stands_on_a_head_that_is_not_moving() {
        let span = 1.0 / (crate::trail::Asked::every().len() + 1) as f32;
        let owed = span * 4.0;
        let dt = 1.0 / 60.0;
        let thick = |landed: f32| {
            sparkle_cloud(REACHES, owed, owed, 3.0, landed)
                .map(|puff| puff.dense)
                .unwrap_or(0.0)
        };

        // **Thick enough to be seen**, which `PUFF_RESTS` on its own
        // cannot say: compared only against itself, a rest of nought
        // passes every line below. A fifth is where the patch stops
        // showing from the foot of the bridge.
        assert!(
            thick(f32::MAX) > PUFF_DENSE * 0.2,
            "a resting head wears {:.4} of the glitter's {:.4}, which is nothing to see",
            thick(f32::MAX),
            PUFF_DENSE
        );

        // **It is still there long after the span landed**, which is
        // the whole of what was asked for.
        for landed in [PUFF_LINGERS * 2.0, PUFF_LINGERS * 100.0, f32::MAX] {
            assert!(
                (thick(landed) - PUFF_DENSE * PUFF_RESTS).abs() < PUFF_DENSE * 0.01,
                "{} seconds after the span landed the head wears {:.4}, against the resting {:.4}",
                landed,
                thick(landed),
                PUFF_DENSE * PUFF_RESTS
            );
        }

        // and it starts from full, where the lay left it
        assert!(
            thick(0.0) > PUFF_DENSE * 0.99,
            "the settle starts at {:.4} of the glitter's {:.4}, which is a step",
            thick(0.0),
            PUFF_DENSE
        );

        // and gets there without one
        let frames = ((PUFF_LINGERS * 1.5) / dt) as usize;
        let step = (0..frames)
            .map(|n| (thick((n + 1) as f32 * dt) - thick(n as f32 * dt)).abs())
            .fold(0.0f32, f32::max);

        assert!(
            step < PUFF_DENSE * 0.05,
            "the glitter moves {:.5} in one frame of the settle, against its own {:.4}",
            step,
            PUFF_DENSE
        );
    }

    /// Spec 0419: a metre of the glitter is nearly clear, and the whole
    /// patch is not.
    ///
    /// Jake, on the distance fade spec 0417 tried: *we lost the
    /// sparkles that made it beautiful.*
    ///
    /// **The two readings the same number has to serve.** Standing at
    /// the gantry, the glitter is between your eye and the timber an
    /// arm away as much as it is between your eye and the far side of
    /// the patch. A ray takes `1 - exp(-dense * metres)`, which
    /// saturates, so there is a density at which the far reading is
    /// nearly all of the light and the near one is nearly none. This
    /// holds that the chosen one is in that band.
    #[test]
    fn a_metre_of_the_glitter_is_nearly_clear() {
        let taken = |metres: f32| 1.0 - (-PUFF_DENSE * metres).exp();

        // an arm's length of air between the eye and the gantry's post
        let near = taken(3.0);
        // and the whole patch, which is a reach either side of its axis
        let far = taken(PUFF_WIDE * 2.0);

        assert!(
            near < 0.05,
            "three metres of the glitter take {:.3} of a ray, which is a film over everything you stand near",
            near
        );
        assert!(
            far > 0.8,
            "the whole patch takes {:.3} of a ray, which is not a thing you can see",
            far
        );
    }

    /// Spec 0412: one colour at a time, turning through the road's own.
    #[test]
    fn the_cloud_turns_through_the_colours_of_the_road() {
        let (drawn, owed) = mid_lay();
        let mut worn = [false; BANDS];
        let stops: Vec<Vec3> = (0..BANDS)
            .map(|n| spectrum(n as f32 / (BANDS - 1) as f32) * PUFF_BURNS)
            .collect();

        for step in 0..60 {
            let since = step as f32 / PUFF_TURNS / 60.0;
            let puff = sparkle_cloud(REACHES, drawn, owed, since, 0.0).unwrap();
            let (which, off) = stops
                .iter()
                .enumerate()
                .map(|(n, one)| (n, one.distance(puff.sunlit)))
                .min_by(|one, two| one.1.total_cmp(&two.1))
                .unwrap();

            // **Half the widest step between neighbouring stops**, which
            // is the furthest a colour on the spectrum's own path can be
            // from the nearest stop. A fixed slack here passed a cloud
            // that was any colour at all.
            let slack = stops
                .windows(2)
                .map(|two| two[0].distance(two[1]))
                .fold(0.0f32, f32::max)
                * 0.5
                + 1e-3;

            assert!(
                off < slack,
                "the cloud is {:?}, {:.2} off the nearest stop of the deck's spectrum",
                puff.sunlit,
                off
            );

            worn[which] = true;
        }

        assert!(
            worn.iter().filter(|one| **one).count() >= BANDS - 1,
            "over one turn it wears {} of the road's {} colours",
            worn.iter().filter(|one| **one).count(),
            BANDS
        );
    }

    /// How far a vertex read back through [`as_cut`] is allowed to be from
    /// the profile it was cut to.
    ///
    /// Five millimetres, which is an eighth of `KERB_PROUD`, the smallest
    /// thing any of these tests looks for. The map's own round trip costs
    /// 0.76 of a millimetre at this radius and grows with it, and
    /// `world::tests::placing_a_shape_and_reading_it_back_leaves_it_where_it_was`
    /// holds it under two. The gap between those is the room a bigger world
    /// has before anything here has to move.
    const CUT_SLACK: f32 = 0.005;

    /// A drawn vertex read back into the flat frame, where the profile is
    /// written down.
    ///
    /// **The section is the claim and the placing is not.** Spec 0136 hands
    /// every position in this file through `world::placed`, so once the
    /// world curves a kerb comes back bent round the ball with its faces
    /// turned to match, and a test comparing `position[2]` to `foot.z` is
    /// asking where the bridge stands rather than what its section is. Undo
    /// the placing and the same assertions hold at any radius, which is what
    /// lets them be written once and committed while the flag is false.
    ///
    /// The position is exact to a rounding, per
    /// `world::tests::placing_and_flattening_undo_each_other`. The normal is
    /// not: the map carries a tangential squeeze as well as a turn, and
    /// `stands_at` is the turn alone. What is left after undoing the turn is
    /// measured by `the_flat_frame_gives_the_section_back`, and is far
    /// inside what anything here asks of a normal.
    fn as_cut(one: &blitzkit::mesh::Vertex) -> (Vec3, Vec3) {
        let at = Vec3::from(one.position);

        (
            crate::world::flattened(at),
            crate::world::stands_at(at).inverse() * Vec3::from(one.normal),
        )
    }

    /// Spec 0420: the rail is a curve, not a row of chords.
    ///
    /// Jake, off a clip riding up: *the guardrails should be perfectly
    /// curved with the bridge, they look like clear segments with
    /// angled joints.*
    ///
    /// **Measured as how far the curve leaves the chord drawn across
    /// it**, against the bar's own thickness, because that is what
    /// decides whether a facet can be seen: a chord that stays well
    /// inside the bar can have none standing proud of it, however many
    /// of them there are. Evenly spaced at forty-eight it was 2.25
    /// metres on a bar half a metre thick.
    ///
    /// Walked over [`stations_along`], which is the list the sweep
    /// itself walks, so this cannot pass on a finer curve than the one
    /// that is drawn. A run of the kerb is cut shorter still where a
    /// span or a joint ends, and a shorter piece leaves its chord by
    /// less, so the list is the worst case.
    #[test]
    fn the_rail_is_a_curve_and_not_a_row_of_chords() {
        // twice what the walk allows itself, so the rule has room to
        // land on its own grid rather than sitting on the line
        let allowed = DRAWN_WITHIN * 2.0;
        // **And a loose net on the angle at a joint**, which is how
        // Jake said it: *angled joints*. Loose because the angle is
        // not the criterion and cannot be: under a fixed allowance a
        // piece turns through `sqrt(8 * DRAWN_WITHIN / radius)`, so the
        // tighter the bend the more each joint turns, and the crest
        // turns about six degrees however close the stations are put.
        // What decides whether a facet shows is the chord, and the
        // shading does not facet at all, since `surface` works its
        // normals out of the curve rather than out of the triangles.
        // Evenly spaced at forty-eight this was 18.6.
        let turns = 8.0;

        for spans in 1..=SPANS {
            let reach = reach(&built(spans));
            let at = |along: f32| crate::world::placed(deck_at(REACHES, along, reach));
            let marks = stations_along(REACHES, reach);
            let mut worst = 0.0f32;
            let mut bend = 0.0f32;
            let mut before: Option<Vec3> = None;

            for pair in marks.windows(2) {
                let (one, next) = (pair[0], pair[1]);
                let (begins, ends) = (at(one), at(next));
                let line = ends - begins;
                let long = line.length().max(1e-6);
                let way = line / long;

                // the curve itself, sampled between the two ends of the
                // chord that is drawn in its place
                for part in 1..16 {
                    let along = one + (next - one) * part as f32 / 16.0;

                    worst = worst.max((at(along) - begins).cross(way).length());
                }

                if let Some(before) = before {
                    bend = bend.max(before.dot(way).clamp(-1.0, 1.0).acos().to_degrees());
                }

                before = Some(way);
            }

            assert!(
                worst < allowed,
                "at {} spans the rail leaves its curve by {:.3} metres, on a bar {} thick",
                spans,
                worst,
                KERB_THICK
            );
            assert!(
                bend < turns,
                "at {} spans a joint in the rail turns through {:.2} degrees",
                spans,
                bend
            );
        }
    }

    /// Spec 0420: the rail is cut where the deck is cut.
    ///
    /// Jake: *can't the mesh of the rails match the mesh of the bridge
    /// itself so its triangles match up perfectly?*
    ///
    /// **Read off the bar's own vertices**, and not off the list the
    /// sweep was handed. Walking [`stations_along`] and [`cut_between`]
    /// here would be this test calling the same two functions
    /// [`kerb_mesh`] calls and agreeing with itself; what is worth
    /// holding is that the thing actually built landed on them.
    ///
    /// Every station of the bar is a station of the deck, bar the ends
    /// of a run: those are where a span or a joint falls, which the
    /// trail decides and the deck knows nothing about.
    #[test]
    fn the_rail_and_the_deck_are_cut_at_the_same_places() {
        for spans in 1..=SPANS {
            let far = reach(&built(spans));
            let deck = stations_along(REACHES, far);
            let run = grown(far).0.max(1e-3);
            let foot = foot(REACHES).x;
            let ends: Vec<f32> = kerb_runs(far)
                .into_iter()
                .flat_map(|(from, to, _)| [from, to])
                .collect();
            let near = |along: f32, list: &[f32]| list.iter().any(|one| (one - along).abs() < 1e-3);

            for side in [-1.0f32, 1.0] {
                let bar = kerb_mesh(REACHES, side, far);
                let mut shared = 0;

                for one in &bar.vertices {
                    let along = (foot - crate::world::flattened(Vec3::from(one.position)).x) / run;

                    assert!(
                        near(along, &deck) || near(along, &ends),
                        "at {} spans the bar has a station {} along, and neither the deck nor a \
                         run of the kerb is cut there",
                        spans,
                        along
                    );

                    if near(along, &deck) {
                        shared += 1;
                    }
                }

                // and it is sharing rather than sitting on the handful
                // of places a run begins and ends
                assert!(
                    shared * 4 > bar.vertices.len(),
                    "at {} spans only {} of the bar's {} vertices stand on a station of the deck",
                    spans,
                    shared,
                    bar.vertices.len()
                );
            }
        }
    }

    /// The bar is capped where the bar stops, and not where `reach` says.
    ///
    /// Spec 0118. The two were one number until spec 0316, and the cap
    /// kept the old one: at three spans it stood halfway down a bar that
    /// ran to the head, leaving the head end open.
    #[test]
    fn the_bar_is_capped_where_it_ends() {
        for spans in 1..=SPANS {
            let far = reach(&built(spans));
            let (begins, ends) = kerb_ends(far);
            let runs = kerb_runs(far);
            let (first, last) = (runs.first().unwrap(), runs.last().unwrap());

            assert!(
                (begins - first.0).abs() < 1e-6,
                "at {} spans the near cap stands at {} and the bar begins at {}",
                spans,
                begins,
                first.0
            );
            assert!(
                (ends - last.1).abs() < 1e-6,
                "at {} spans the far cap stands at {} and the bar ends at {}",
                spans,
                ends,
                last.1
            );
            // and the bar runs the whole of the arc, which is what makes
            // `reach` the wrong number to cap it at
            assert!(
                (ends - 1.0).abs() < 1e-6,
                "at {} spans the bar ends at {} rather than the head",
                spans,
                ends
            );

            if far < 1.0 {
                assert!(
                    (ends - far).abs() > 1e-3,
                    "at {} spans the far cap is at reach, which is the fault",
                    spans
                );
            }
        }
    }

    /// Spec 0326: the platform's edge wears the colour the rail arrives
    /// in, which is the last span laid.
    ///
    /// **Two readings of one list.** [`span_colours`] writes a picture
    /// the shader samples and [`rail_at_the_head`] hands a colour to the
    /// CPU, and both read the trail's given rooms. Two accounts of one
    /// thing drift, so this is the test that they do not: the colour the
    /// landing is painted has to be the last pixel of the strip the deck
    /// is painted from, at every stage.
    #[test]
    fn the_rail_at_the_head_is_the_last_span_laid() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let strip = span_colours(&trail);
            let laid = trail.given().len();
            let at = laid * 4;
            let rail = rail_at_the_head(&trail);

            for (c, channel) in ["red", "green", "blue"].iter().enumerate() {
                let want = strip.levels[0].pixels[at + c];
                let got = (rail[c].clamp(0.0, 1.0) * 255.0).round() as u8;

                assert_eq!(
                    got, want,
                    "at {} spans the landing takes {} {} where the strip \
                     gives the deck's own last span {}",
                    spans, channel, got, want
                );
            }
        }
    }

    /// Spec 0324: the climb goes past every one of the sky's cloud decks.
    ///
    /// Which is the whole reason [`drawn_over_the_sky`] exists. A deck is
    /// over everything the world has in it, per the engine's spec 0099,
    /// and this road leaves the world: raise the sky over the bridge and
    /// the rung is a lie rather than a trade.
    #[test]
    fn the_climb_goes_past_every_cloud_deck() {
        for deck in &crate::sky::DECKS {
            let up = crate::sky::deck_up(deck);

            assert!(
                up < RISE,
                "the {} deck hangs at {:.0} m and the bridge tops out at \
                 {:.0}, so the road is drawn over a cloud that is above it",
                deck.name,
                up,
                RISE
            );
        }
    }

    /// Spec 0327: the rail turns the corner onto the landing with no gap
    /// in it, at every length of the bridge.
    ///
    /// **Three joins and all of them butt.** The return meets the side
    /// run's inner face at one end and the kerb's inner face at the
    /// other, and its own east face is the plane the kerb stops on. Two
    /// numbers short of each other by a hand's width is the fault Jake
    /// read as *the ramp to the platform is disconnected from it*, and it
    /// is not a thing a picture shows until you are standing in it.
    #[test]
    fn the_rail_turns_the_corner_without_a_gap() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let head = head(REACHES, far);
            let rail = landing_rail(REACHES, far);
            let bars = kerbs(REACHES, far);

            for (side, run, turn) in [(-1.0f32, &rail[0], &rail[2]), (1.0, &rail[1], &rail[3])] {
                // the kerb's inner face on this side, off the bars
                // themselves rather than off KERB_BY, so the two cannot
                // drift apart
                let inner = bars
                    .iter()
                    .filter(|bar| (bar.min.z - head.z) * side > 0.0)
                    .fold(f32::MAX, |near, bar| {
                        near.min((bar.min.z - head.z).abs().min((bar.max.z - head.z).abs()))
                    });
                let (out, home) = match side < 0.0 {
                    true => (run.max.z, turn.min.z),
                    false => (run.min.z, turn.max.z),
                };

                assert!(
                    (turn.max.z - turn.min.z) > 0.0,
                    "at {} spans the return on side {} has no length",
                    spans,
                    side
                );
                assert!(
                    (home - out).abs() < 1e-3,
                    "at {} spans the return on side {} starts at {} and the \
                     side run's inner face is at {}, so there is a gap at \
                     the outside corner",
                    spans,
                    side,
                    home,
                    out
                );
                assert!(
                    ((turn.max.z - head.z).abs().min((turn.min.z - head.z).abs()) - inner).abs()
                        < 1e-3,
                    "at {} spans the return on side {} reaches {} from the \
                     middle of the road and the kerb's inner face is {}, so \
                     the rail notches at the inside corner",
                    spans,
                    side,
                    (turn.max.z - head.z).abs().min((turn.min.z - head.z).abs()),
                    inner
                );
                assert!(
                    (turn.max.x - head.x).abs() < 1e-3,
                    "at {} spans the return on side {} ends at {} and the \
                     kerb stops at {}",
                    spans,
                    side,
                    turn.max.x,
                    head.x
                );
            }
        }
    }

    /// Spec 0327: the way through is never painted as rail.
    ///
    /// **Which an index got wrong for an hour.** The far parapet is one
    /// piece while the bridge is growing and two once there is a way
    /// through it, so the side runs are in slot two and three for five of
    /// the six lengths and three and four for the last one. Spec 0326
    /// read them by number and painted half the threshold in the rail's
    /// colour at six spans. This holds the two lists to being a partition
    /// of the one they came from, and holds the rail off the west edge.
    #[test]
    fn the_landing_is_stone_or_rail_and_never_both() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let head = head(REACHES, far);
            let whole = landing(REACHES, far);
            let stone = landing_stone(REACHES, far);
            let rail = landing_rail(REACHES, far);

            assert_eq!(
                stone.len() + rail.len(),
                whole.len(),
                "at {} spans the landing has {} boxes and the two lists \
                 account for {} of them",
                spans,
                whole.len(),
                stone.len() + rail.len()
            );

            for box_ in &rail {
                assert!(
                    box_.max.x > head.x - LANDING_OUT + RAIL_THICK * 1.5,
                    "at {} spans a box of the rail stands at {:?}, which is \
                     the far wall: that is the way through to Valhalla and \
                     it is threshold stone",
                    spans,
                    box_
                );
            }
        }
    }

    /// Spec 0328: nothing waiting to be laid stands in a rail.
    ///
    /// **The deck's kerb and the landing's both.** The yard the blocks
    /// are stacked in is 5.5 m between the gantry's post and the head,
    /// and a row of three is 4.88 of it with the setback still to come.
    /// What it ran into was the return spec 0327 put across the corner
    /// and the deck's own kerb beyond it, which from the ground is a
    /// wedge of parapet crossing a block at an angle. Jake: *there's
    /// some oddness here.*
    #[test]
    fn nothing_waiting_to_be_laid_stands_in_a_rail() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let bars: Vec<_> = landing_rail(REACHES, far)
                .into_iter()
                .chain(kerbs(REACHES, far))
                .collect();

            for (n, block) in unlaid(REACHES, far, &trail).iter().enumerate() {
                let whole = block.whole();

                for bar in &bars {
                    assert!(
                        !whole.intersects(bar),
                        "at {} spans block {} of the stack stands at {:?} \
                         and a bar of the rail is at {:?}",
                        spans,
                        n,
                        whole,
                        bar
                    );
                }
            }
        }
    }

    /// Spec 0328: and all of it stands on the landing.
    ///
    /// A block of stone floating off the east edge is what a row too long
    /// for its yard does next, and the slab is the only thing up here
    /// holding anything.
    #[test]
    fn nothing_waiting_to_be_laid_hangs_off_the_landing() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let slab = slab(REACHES, far);

            for (n, block) in unlaid(REACHES, far, &trail).iter().enumerate() {
                let whole = block.whole();

                assert!(
                    whole.min.x > slab.min.x - 1e-3 && whole.max.x < slab.max.x + 1e-3,
                    "at {} spans block {} runs {:.2} to {:.2} and the slab \
                     runs {:.2} to {:.2}",
                    spans,
                    n,
                    whole.min.x,
                    whole.max.x,
                    slab.min.x,
                    slab.max.x
                );
            }
        }
    }

    /// Spec 0332: a billow stands up, wherever it is looked at from.
    #[test]
    fn a_billow_is_held_upright() {
        let trail = built(3);
        let far = reach(&trail);
        let mut checked = 0;

        for deck in crate::sky::DECKS.iter() {
            for one in billows(
                REACHES,
                far,
                crate::sky::deck_up(deck),
                crate::sky::deck_through(deck),
            ) {
                let at = crate::world::placed(one.at);
                let up = crate::world::up_at(at);

                for step in 0..8 {
                    let round = step as f32 / 8.0 * std::f32::consts::TAU;
                    let eye = at
                        + vec3(
                            round.cos() * 30.0,
                            (step as f32 - 4.0) * 4.0,
                            round.sin() * 30.0,
                        );
                    let turned = billow_turn(eye, at);

                    // its own across is level
                    let tipped = (turned * Vec3::X).dot(up);

                    assert!(
                        tipped.abs() < 1e-3,
                        "a billow at {:.1},{:.1} seen from {:.1},{:.1} has its across {:.4} out of level",
                        one.at.x,
                        one.at.y,
                        eye.x,
                        eye.y,
                        tipped
                    );

                    // and its own up is the world's, not the world's
                    // upside down
                    assert!(
                        (turned * Vec3::Z).dot(up) > 0.0,
                        "a billow at {:.1},{:.1} is hanging from its own top",
                        one.at.x,
                        one.at.y
                    );

                    checked += 1;
                }
            }
        }

        assert!(checked > 100, "only {} turns looked at", checked);
    }

    /// Spec 0332: a billow stands where its deck does, and nowhere
    /// else.
    #[test]
    fn billows_stand_where_the_deck_is() {
        // **The slack is a share of the deck and not of the billow.**
        // The sink and the jitter are a few metres about a band 190
        // deep, and a slack worked out of those same constants widens
        // with them: `BILLOW_UNDER` taken up a hundredfold passed.
        let mut stood = 0;

        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);

            for deck in crate::sky::DECKS.iter() {
                let at = crate::sky::deck_up(deck);
                let through = crate::sky::deck_through(deck);
                let slack = through * 0.1;
                let piled = billows(REACHES, far, at, through);
                let rise = grown(far).1;

                // nothing where the climb does not reach the deck
                if rise + slack < at - through * 0.5 {
                    assert!(
                        piled.is_empty(),
                        "at {} spans the bridge tops out at {:.1} and the \
                         {} deck starts at {:.1}, and {} billows stand in \
                         it anyway",
                        spans,
                        rise,
                        deck.name,
                        at - through * 0.5,
                        piled.len()
                    );

                    continue;
                }

                stood += piled.len();

                for one in piled.iter() {
                    assert!(
                        one.at.y > at - through * 0.5 - slack
                            && one.at.y < at + through * 0.5 + slack,
                        "at {} spans a billow stands at {:.1} and the {} \
                         deck runs {:.1} to {:.1}",
                        spans,
                        one.at.y,
                        deck.name,
                        at - through * 0.5,
                        at + through * 0.5
                    );
                }
            }
        }

        assert!(stood > 0, "no billow stands anywhere, at any length");
    }

    /// Spec 0332: and never over the road or the landing.
    ///
    /// **Which nothing in the drawing enforces**, spec 0324 putting the
    /// road over anything the sky hangs, so a billow in the middle of
    /// the deck would be hidden from above and show from below.
    #[test]
    fn no_billow_stands_over_the_road() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let head = head(REACHES, far);
            let slab = slab(REACHES, far);

            for deck in crate::sky::DECKS.iter() {
                for one in billows(
                    REACHES,
                    far,
                    crate::sky::deck_up(deck),
                    crate::sky::deck_through(deck),
                )
                .iter()
                {
                    // east of the head is the deck, and the road is
                    // `WIDE` about its own middle
                    if one.at.x >= head.x {
                        assert!(
                            (one.at.z - head.z).abs() >= WIDE * 0.5,
                            "at {} spans a billow stands {:.2} off the \
                             middle of a road {} across",
                            spans,
                            (one.at.z - head.z).abs(),
                            WIDE
                        );

                        continue;
                    }

                    // and west of it is the landing
                    assert!(
                        one.at.x < slab.min.x
                            || one.at.x > slab.max.x
                            || one.at.z < slab.min.z
                            || one.at.z > slab.max.z,
                        "at {} spans a billow stands at {:.2},{:.2} over a \
                         slab running {:.2}..{:.2} by {:.2}..{:.2}",
                        spans,
                        one.at.x,
                        one.at.z,
                        slab.min.x,
                        slab.max.x,
                        slab.min.z,
                        slab.max.z
                    );
                }
            }
        }
    }

    /// Spec 0333. Jake, at the stack: *even I'm not sure what these
    /// clues on the sides of blocks mean.*
    #[test]
    fn a_block_you_look_at_says_which_room_it_waits_for() {
        let mut looked = 0;

        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let head = head(REACHES, far);
            let stack = unlaid(REACHES, far, &trail);

            for one in stack.iter() {
                // two metres south of it, out in the lane you walk up,
                // at the height of its own middle
                let (anchor, turn) = crate::world::riding(head);
                let out = |p: Vec3| anchor + turn * (p - head);
                let middle = one.whole().center();
                let eye = out(middle - Vec3::Z * 2.0);
                let (there, back) = (turn * Vec3::Z, turn * -Vec3::Z);

                looked += 1;
                assert_eq!(
                    read(REACHES, far, &trail, eye, there),
                    Some(one.what),
                    "a block at {:.1},{:.1} does not say what it waits for",
                    middle.x,
                    middle.y
                );
                // and the same eye turned round answers nothing, which
                // is the half that says the sight line is doing the work
                assert_eq!(
                    read(REACHES, far, &trail, eye, back),
                    None,
                    "the stack answered from behind"
                );
                // nor from across the landing, which is what keeps a
                // block a thing you walk up to
                assert_eq!(
                    read(
                        REACHES,
                        far,
                        &trail,
                        out(middle - Vec3::Z * (crate::room::REACH + 2.0)),
                        there
                    ),
                    None,
                    "the stack answered from out of reach"
                );
            }
        }

        assert!(looked > 10, "only {} blocks were looked at", looked);

        // **And the one in front answers, where two are in line.** With
        // one span laid there are five in the yard and a line taken
        // from the lane by the bottom block up at the one beside it
        // crosses three of them.
        let trail = built(1);
        let far = reach(&trail);
        let head = head(REACHES, far);
        let stack = unlaid(REACHES, far, &trail);
        let (near, far_one) = (stack[2].whole(), stack[0].whole());
        let eye = near.center() - Vec3::Z * 2.5;
        let way = (far_one.center() - eye).normalize();

        assert!(
            crate::room::slab(eye, way, &near).is_some()
                && crate::room::slab(eye, way, &far_one).is_some(),
            "the line does not cross both, so this asks nothing"
        );
        assert!(
            (near.center() - eye).length() < (far_one.center() - eye).length(),
            "the block called near is the far one"
        );
        let (anchor, turn) = crate::world::riding(head);
        let out = |p: Vec3| anchor + turn * (p - head);

        assert_eq!(
            read(REACHES, far, &trail, out(eye), turn * way),
            Some(stack[2].what),
            "the block behind answered over the one in front"
        );
    }

    /// Spec 0332: and a landing standing in a deck has them all round
    /// it, not only down the two sides the road has.
    #[test]
    fn a_landing_in_a_deck_is_ringed() {
        let mut rung = 0;

        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let head = head(REACHES, far);
            let slab = slab(REACHES, far);

            for deck in crate::sky::DECKS.iter() {
                let at = crate::sky::deck_up(deck);
                let through = crate::sky::deck_through(deck);

                if !(at - through * 0.5..=at + through * 0.5).contains(&head.y) {
                    continue;
                }

                rung += 1;

                let piled = billows(REACHES, far, at, through);
                let (mut west, mut east, mut south, mut north) = (0, 0, 0, 0);

                for one in piled.iter() {
                    west += usize::from(one.at.x < slab.min.x);
                    east += usize::from(one.at.x > slab.max.x);
                    south += usize::from(one.at.z < slab.min.z);
                    north += usize::from(one.at.z > slab.max.z);
                }

                assert!(
                    west > 0 && east > 0 && south > 0 && north > 0,
                    "at {} spans the landing stands in the {} deck and has \
                     {} billows west, {} east, {} south and {} north",
                    spans,
                    deck.name,
                    west,
                    east,
                    south,
                    north
                );
            }
        }

        assert!(
            rung > 0,
            "no landing stands in a deck, so this asks nothing"
        );
    }

    /// Spec 0331: a landing really does park inside a cloud deck.
    ///
    /// **The guard is load-bearing, and this is what says so.** If the
    /// decks or the climb ever move so that no landing stands in one,
    /// `stands_clear_of_the_weather` is doing nothing and should go.
    /// This fails the day that happens rather than leaving a rule
    /// nobody can see the reason for.
    #[test]
    fn a_landing_stands_in_a_cloud_deck() {
        let mut found = Vec::new();

        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let up = crate::world::over_the_ground(crate::world::placed(stood_on(far)));

            for deck in crate::sky::DECKS.iter() {
                let at = crate::sky::deck_up(deck);
                let half = crate::sky::deck_through(deck) * 0.5;

                if (at - half..=at + half).contains(&up) {
                    found.push((spans, deck.name, up));
                }
            }
        }

        assert!(
            !found.is_empty(),
            "no landing of the six stands in any of the three decks, so \
             the weather never reaches one and the guard is dead"
        );
    }

    /// Spec 0331: and the guard answers at the place you stand on it.
    ///
    /// **Feet and not the eye, flat plan and not the globe.** Both are
    /// easy to get the wrong way round here and neither shows up as
    /// anything but the fog staying on.
    #[test]
    fn the_bridge_stands_clear_of_the_weather() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let on = crate::world::placed(stood_on(far));

            assert!(
                stands_clear_of_the_weather(REACHES, on, far),
                "at {} spans the weather reaches the landing",
                spans
            );

            // and off the end of it, where it must not
            let off = stood_on(far) + vec3(0.0, 0.0, LANDING_WIDE);

            assert!(
                !stands_clear_of_the_weather(REACHES, crate::world::placed(off), far),
                "at {} spans the bridge keeps the weather off thin air \
                 beside it",
                spans
            );
        }
    }

    /// Where a body stands on the landing, for the two tests above.
    fn stood_on(far: f32) -> Vec3 {
        let slab = slab(REACHES, far);

        vec3(
            (slab.min.x + slab.max.x) * 0.5,
            slab.max.y,
            (slab.min.z + slab.max.z) * 0.5,
        )
    }

    /// Spec 0330: a course stands on the whole of the block below it.
    ///
    /// **The road and its lips are the block too.** Stepping a column by
    /// `SLUNG.y`, which is the stone alone, put every lower block's
    /// rainbow and both its lips inside the stone above, so a pile of
    /// five pieces of road showed two. This holds each block's road to
    /// being clear of the stone over it.
    #[test]
    fn every_block_in_a_column_shows_its_road() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let stacked = unlaid(REACHES, far, &trail);

            for (n, under) in stacked.iter().enumerate() {
                let top = under
                    .kerbs
                    .iter()
                    .fold(under.road.max.y, |so_far, kerb| so_far.max(kerb.max.y));

                for over in stacked.iter().skip(n + 1) {
                    // only what is in this block's own column can bury it
                    if over.stone.max.x < under.stone.min.x + 1e-3
                        || over.stone.min.x > under.stone.max.x - 1e-3
                    {
                        continue;
                    }

                    assert!(
                        over.stone.min.y > top - 1e-4,
                        "at {} spans a block's stone starts at {:.3} over a \
                         block whose road and lip reach {:.3}",
                        spans,
                        over.stone.min.y,
                        top
                    );
                }
            }
        }
    }

    /// Spec 0330: the columns are square.
    ///
    /// **Jake: *the blocks are stacked poorly.*** Each course was set
    /// back `UNLAID_APART` on the one under it, which on a block
    /// `SLUNG.x` long is a quarter of its length of lean. A mason
    /// squares dressed stone up.
    #[test]
    fn the_stack_is_squared_up() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);
            let stacked = unlaid(REACHES, far, &trail);

            for (n, one) in stacked.iter().enumerate() {
                for other in stacked.iter().skip(n + 1) {
                    let apart = (other.stone.min.x - one.stone.min.x).abs();

                    // either the next column along, or the same one
                    assert!(
                        apart < 1e-4 || apart > SLUNG.x - 1e-4,
                        "at {} spans two blocks start {:.3} apart in a \
                         column {:.3} long, which is a lean",
                        spans,
                        apart,
                        SLUNG.x
                    );
                }
            }
        }
    }

    /// Spec 0329: every block in the yard carries the room's own thing,
    /// standing on its south face.
    ///
    /// **Mounted and not buried.** A token flush with the face is a
    /// painted square, and one the size of the face is the face. This
    /// holds it to standing proud of the stone, being inside the block's
    /// own length and height, and leaving a margin of plain stone above
    /// and below.
    #[test]
    fn every_waiting_block_carries_a_token() {
        for spans in 1..=SPANS {
            let trail = built(spans);
            let far = reach(&trail);

            for (n, block) in unlaid(REACHES, far, &trail).iter().enumerate() {
                let (token, stone) = (block.token, block.stone);

                assert!(
                    (token.max.z - stone.min.z).abs() < 1e-3,
                    "at {} spans block {}'s token backs onto {} and the \
                     stone's south face is {}",
                    spans,
                    n,
                    token.max.z,
                    stone.min.z
                );
                assert!(
                    token.min.z < stone.min.z - 1e-3,
                    "at {} spans block {}'s token stands nothing proud of \
                     the face",
                    spans,
                    n
                );
                assert!(
                    token.min.x > stone.min.x && token.max.x < stone.max.x,
                    "at {} spans block {}'s token runs {:.2} to {:.2} on a \
                     stone running {:.2} to {:.2}",
                    spans,
                    n,
                    token.min.x,
                    token.max.x,
                    stone.min.x,
                    stone.max.x
                );
                assert!(
                    token.min.y > stone.min.y + 1e-3 && token.max.y < stone.max.y - 1e-3,
                    "at {} spans block {}'s token runs {:.2} to {:.2} tall \
                     on a stone running {:.2} to {:.2}",
                    spans,
                    n,
                    token.min.y,
                    token.max.y,
                    stone.min.y,
                    stone.max.y
                );
            }
        }
    }

    /// A trail with `spans` of the bridge standing: the one nobody paid
    /// for, and `spans - 1` answered and laid.
    ///
    /// **So the reach and the record are one number in a test.** They are
    /// two in the game, for the six seconds a span winds in, and a test
    /// that writes `0.3333` beside a trail it built separately is a test
    /// where the stack and the deck can drift apart without anything
    /// saying so.
    ///
    /// **One span at the least, because the foot is there before anything
    /// is answered.** Nought is not a length this bridge has, and it is
    /// what thirteen tests asked for first: `take(0 - 1)` underflowed,
    /// which in debug panicked and in release wrapped to `usize::MAX` and
    /// handed back a finished bridge under a message reading nought
    /// spans. Ten of the thirteen walked `0..SPANS` and so stopped one
    /// short of six as well, `the_landing_is_stone_or_rail_and_never_both`
    /// among them, whose whole argument is about what the landing does at
    /// six. Said out loud rather than saturated, since saturating would
    /// leave nought a legal way of asking for one.
    fn built(spans: usize) -> Trail {
        assert!(
            (1..=SPANS).contains(&spans),
            "a bridge of {} spans: the run is 1 to {}",
            spans,
            SPANS
        );

        let mut trail = Trail::new();

        for one in Asked::every().iter().take(spans - 1) {
            trail.gave(*one);
            trail.lay_one();
        }

        trail
    }

    /// A trail with `laid` spans down and `owes` more given and waiting.
    ///
    /// **Because `slung` reads the trail now**, per spec 0422: the stone
    /// in the sling is a whole block and a block knows which room paid
    /// for it, which a count of what is owed cannot say.
    fn owing(laid: usize, owes: usize) -> Trail {
        let mut trail = Trail::new();

        for one in Asked::every().iter().take(laid) {
            trail.gave(*one);
            trail.lay_one();
        }

        for one in Asked::every().iter().skip(laid).take(owes) {
            trail.gave(*one);
        }

        trail
    }

    fn done() -> Trail {
        let mut trail = Trail::new();

        for one in Asked::every() {
            trail.gave(*one);
            trail.lay_one();
        }

        trail
    }

    /// Spec 0136: the deck is a run of treads end to end and stays one
    /// once it is laid on the ground.
    ///
    /// **Because flat `x` is a distance along the ground and the deck is
    /// not on the ground.** Two boxes that touch on the plan are pushed
    /// apart by their own height over the radius when they are stood up,
    /// which twenty two metres up is seven per cent: a tread 0.12 long
    /// came out 0.128 from its neighbour, with eight millimetres of air
    /// between each pair all the way up. The drawn deck never had the gap
    /// because it is placed by its own corners. `world::laid` is the same
    /// answer for a box.
    ///
    /// What it cost, found at an eighteenth of a second: a body landed in
    /// one of those gaps two thirds of the way up, where the ground query
    /// looked straight down and found nothing, and stopped there with the
    /// deck half a metre over its head.
    #[test]
    fn the_deck_has_no_gaps_between_its_treads() {
        let laid: Vec<blitzkit::collision::Obb> = treads(REACHES, 1.0)
            .iter()
            .map(crate::world::laid)
            .collect();

        assert!(laid.len() > 100, "{} treads is not a deck", laid.len());

        for pair in laid.windows(2) {
            let (one, two) = (pair[0], pair[1]);
            // along the run, which is the one way they have to meet: a
            // tread is a step up as well as a step along, and the plain
            // distance between two middles carries the riser with it
            let apart = (one.turn.inverse() * (two.at - one.at)).x.abs();
            let fills = one.half.x + two.half.x;
            // **Slack off the size of the numbers, not a tenth of a
            // millimetre.** These are positions on a sphere of radius
            // 3183, and at the top of a fifteen hundred metre bridge they
            // stand 4700 from its middle: a float's own step there is six
            // ten-thousandths, so the fixed bound was reading the
            // subtraction's rounding and calling it air. Measured from
            // the world's middle, which is where the magnitude the
            // subtraction loses its last bits to actually comes from.
            let middle = crate::world::middle();
            let slack =
                (one.at - middle).length().max((two.at - middle).length()) * f32::EPSILON * 8.0;

            assert!(
                apart <= fills + slack,
                "two treads stand {:.4} apart along the run and fill \
                 {:.4} of it, leaving {:.4} of air {:.1} up",
                apart,
                fills,
                apart - fills,
                crate::world::flattened(one.at).y
            );
        }
    }

    /// Spec 0118: the rail's spans divide the deck that is standing.
    ///
    /// **Because `along` is a fraction of the grown deck.** [`high`]
    /// passes it to [`unit`], which clamps it at one, and the sweep
    /// multiplies it by `grown(reach).0`. `kerb_runs` cut the runs off
    /// at `reach` as though it were a fraction of the full run instead,
    /// so the two counted `reach` twice and the drawn rail covered
    /// `reach` of the deck: thirty-three metres of two hundred at one
    /// span, three hundred of six hundred at three, and only at six did
    /// it reach the head. [`kerbs`] walks nought to one, so the rail
    /// you could not see was still the rail that stopped you, which is
    /// why nothing caught it.
    ///
    /// Jake found it off a clip at the foot: *what are the disconnected
    /// guardrails about.* That turned out to be the taper rather than
    /// this, per [`tests::the_rail_melts_into_the_ground`], and this was
    /// underneath it.
    #[test]
    fn the_rail_runs_the_deck_at_every_stage() {
        let foot = foot(REACHES);

        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let deck = grown(far).0;

            for side in [-1.0f32, 1.0] {
                let mesh = kerb_mesh(REACHES, side, far);
                let furthest = mesh
                    .vertices
                    .iter()
                    .map(|one| foot.x - as_cut(one).0.x)
                    .fold(f32::MIN, f32::max);

                assert!(
                    (furthest - deck).abs() < 0.5,
                    "at {} spans side {} the deck runs {:.1} m and the rail \
                     {:.1}, so {:.1} m of road is edged by something nobody \
                     can see",
                    spans,
                    side,
                    deck,
                    furthest,
                    deck - furthest
                );
            }

            // and the spans are the spans, not a share of six
            assert_eq!(
                kerb_runs(far).len(),
                spans * 2 - 1,
                "at {} spans the rail is swept in {} runs rather than {} \
                 spans and the {} joints between them",
                spans,
                kerb_runs(far).len(),
                spans,
                spans - 1
            );
        }
    }

    /// Spec 0296: the rail melts into the ground where the deck does.
    ///
    /// **Because a floor under the taper was the wrong answer.** Asked
    /// for a rail that ran to the foot, this got one that never went
    /// below a third of a metre, and the deck is flush with the grass
    /// for its first twenty to thirty metres at every stage. So the
    /// rail stood on ground you cannot tell from the field, the turf
    /// chopped it into pieces, and what Jake saw was two stone lines
    /// lying on a lawn: *they should just melt into the ground like the
    /// bridge, not cut off randomly and start again.*
    ///
    /// Three things, and the middle one is the whole of what he asked
    /// for: it is nothing where the deck is nothing, it never falls
    /// going up, and it never jumps. A rail that cuts off and starts
    /// again fails the second or the third whichever way round it does
    /// it.
    #[test]
    fn the_rail_melts_into_the_ground() {
        for spans in 1..=SPANS {
            let far = spans as f32 / SPANS as f32;
            let step = 1.0 / 2000.0;

            assert!(
                kerb_up(0.0, far) < 1e-4,
                "at {} spans the rail stands {:.3} at the foot, where the \
                 deck is in the grass and there is nothing to guard",
                spans,
                kerb_up(0.0, far)
            );

            let (mut was, mut most) = (kerb_up(0.0, far), 0.0f32);

            for n in 1..=2000 {
                let up = kerb_up(n as f32 * step, far);

                assert!(
                    up >= was - 1e-6,
                    "at {} spans the rail is {:.5} at {:.4} along and was \
                     {:.5} a step back, so it is on its way out and then \
                     back in",
                    spans,
                    up,
                    n as f32 * step,
                    was
                );

                most = most.max(up - was);
                was = up;
            }

            // a step in the taper is a rail that ends. Two thousand
            // samples over the run, and the bound is a twentieth of the
            // bar in one of them: the taper's own steepest sample is
            // 0.0027, and anything that cuts off and starts again moves
            // the whole height in one.
            assert!(
                most < KERB_UP * 0.05,
                "at {} spans the rail gains {:.4} in one step of the taper, \
                 which is an edge and not a melt",
                spans,
                most
            );

            // and it is a rail by the time there is a fall worth one
            assert!(
                kerb_up(along_at(KERB_BY, far), far) > KERB_UP * 0.98,
                "at {} spans the rail is only {:.3} where the deck stands \
                 {} over the ground",
                spans,
                kerb_up(along_at(KERB_BY, far), far),
                KERB_BY
            );
        }
    }

    /// Spec 0296: the rail runs the whole deck and no further.
    ///
    /// **It used to hold the other claim.** A bar of nothing is still
    /// three faces and an end cap, so while the taper ran the rail out
    /// to nothing over the first twenty-five metres this asked that
    /// nothing be drawn there. What it drew was never on the road: the
    /// bar hangs from the skirt to the top, so at no height it is all
    /// under the deck. Jake, 2026-12-19, at the foot looking back:
    /// *the rails still seem to end, the bridge goes on.*
    ///
    /// **Both ends, since a filter that ate the whole rail would pass
    /// the first half of this.** How tall it is where it runs is
    /// [`tests::the_rail_melts_into_the_ground`].
    #[test]
    fn the_rail_runs_the_whole_deck() {
        let foot = foot(REACHES);
        let starts = 0.0;

        for side in [-1.0f32, 1.0] {
            let mesh = kerb_mesh(REACHES, side, 1.0);
            let mut first = f32::MAX;
            let mut atop = 0;

            for one in &mesh.vertices {
                let (cut, _) = as_cut(one);
                let along = (foot.x - cut.x) / RUN;

                first = first.min(along);

                if along > 0.9 {
                    atop += 1;
                }
            }

            assert!(
                first <= starts + 1e-3,
                "side {}: the rail is drawn from {:.4} along, so the first \
                 {:.1} metres of the road has no line to it",
                side,
                first,
                (first - starts) * RUN
            );
            // more than the four an end cap alone would put there
            assert!(
                atop > 8,
                "side {}: only {} vertices of rail in the last tenth of the \
                 climb, which is a cap and not a bar",
                side,
                atop
            );
        }
    }

    /// Spec 0296: you can get on the bridge from the grass beside it.
    ///
    /// **Because for a fortnight you could not.** `walk::STEP` is 0.42, the
    /// height this body steps over, and the kerb stood a flat 0.52 over the
    /// deck from end to end. At the foot the deck is on the ground, so the
    /// first stretch of the road was a surface at your feet behind a wall
    /// you could not climb: the only way on was the gap at the very end.
    /// Jake, 2026-12-15: *they make it hard to get on the bridge.*
    ///
    /// Asked of the colliders and not of [`kerb_up`], because what stops
    /// you is the box and not the formula, and asked as a length of road
    /// rather than at a point, since one metre you can step onto is not a
    /// way in.
    #[test]
    fn you_can_step_onto_the_road_at_the_foot() {
        let foot = foot(REACHES);
        let boxes = kerbs(REACHES, 1.0);
        let step = crate::walk::STEP;
        let mut open = 0.0f32;

        for metres in 0..200 {
            let metres = metres as f32 * 0.5;
            let x = foot.x - metres;
            let over = boxes
                .iter()
                .filter(|one| one.min.x <= x && x <= one.max.x)
                .fold(0.0f32, |most, one| most.max(one.max.y));

            // the ground out here is flat at nought, and the deck has to
            // be steppable too or there is nothing to step onto
            if over > step || high(metres / RUN, 1.0) > step {
                break;
            }

            open = metres;
        }

        assert!(
            open >= 10.0,
            "only {:.1} metres of the road can be stepped onto from the grass, \
             and a rail you cannot climb down one side of a road you cannot \
             climb is not a way in",
            open
        );
    }

    /// And there is still a rail wherever there is a drop.
    ///
    /// **The other end of the taper.** [`kerb_up`] runs the rail out where
    /// the deck is on the ground, and a run-out with nothing holding it
    /// could take the rail off the whole climb and this would not notice.
    #[test]
    fn a_rail_stands_wherever_the_deck_is_up() {
        for n in 0..=400 {
            let along = n as f32 / 400.0;

            if high(along, 1.0) < KERB_BY {
                continue;
            }

            assert!(
                (kerb_up(along, 1.0) - KERB_UP).abs() < 1e-4,
                "the deck stands {:.1} up at {:.3} along and its rail is {:.3}, \
                 which is not a rail",
                high(along, 1.0),
                along,
                kerb_up(along, 1.0)
            );
        }
    }

    /// Spec 0292: a kerb is seen through, and by less than the belly is.
    ///
    /// **Both ends, because either alone is half of what Jake asked for.**
    /// He said roughly as transparent as the bridge itself, and roughly is
    /// the whole instruction: an opaque kerb is the rail he was looking at
    /// and a kerb as thin as the belly or thinner stops being an edge. So
    /// this holds it strictly between the belly and solid, and leaves him
    /// the width of that gap to move it in.
    ///
    /// **And the colour stays the tint that tints nothing**, per spec
    /// 0118. The strip is the cellar's own colour, and a kerb that carried
    /// a colour of its own would be the building disagreeing with the room
    /// about what the room looks like. Grey and not white since
    /// [`KERB_GLOWS`]: a brightness over one on all three channels alike
    /// moves no hue, and what this is guarding is that the three stay
    /// alike.
    #[test]
    fn the_rails_carry_their_own_light() {
        assert!(
            kerb_glow() > 0.0,
            "a rail with no light of its own is lit by the hour, and after \
             dark that is black: Jake, 2026-12-15 and again 2026-12-19"
        );

        // Measured on Jake's frame: at 0.35 the night rail came to 139
        // against a road at 36 to 44. A ceiling and not the value, which
        // is his eye.
        assert!(
            kerb_glow() < 0.35,
            "a rail giving off {:.2} out-glows the road it edges",
            kerb_glow()
        );
    }

    #[test]
    fn the_rails_are_seen_through_and_still_read_as_rails() {
        let painted = crate::aim::AS_PAINTED * KERB_GLOWS;

        // **Every rung and not the one it starts on.** A dial with a
        // broken setting on it is worse than no dial: Jake walks these
        // with a key and nothing warns him which ones were checked.
        for (rung, look) in LOOKS.iter().enumerate() {
            let kerb = kerb_paint(look);

            assert_eq!(
                (kerb.x, kerb.y, kerb.z),
                (painted.x, painted.y, painted.z),
                "a kerb has an opinion about the colour of the room that paid for it"
            );
            assert_eq!(
                (kerb.x, kerb.y),
                (kerb.z, kerb.z),
                "the lift on a kerb is a tint rather than a brightness"
            );
            assert!(
                kerb.x > 1.0,
                "rung {}: a kerb at {:.2} does not read against the road",
                rung + 1,
                kerb.x
            );

            assert!(
                kerb.w < 1.0,
                "rung {}: a kerb at {:.2} is the solid rail Jake was looking at",
                rung + 1,
                kerb.w
            );
            assert!(
                kerb.w > soffit_glow(look).w,
                "rung {}: a kerb at {:.2} against a belly at {:.2} is not the edge \
                 of anything any more",
                rung + 1,
                kerb.w,
                soffit_glow(look).w
            );
        }
    }

    /// Spec 0054: the deck's underside is its own strip, dimmer than the
    /// top and seen through, and still a rainbow.
    ///
    /// **Asked as the gap between the two and not as either number.** The
    /// fault was that the belly and the top were one value, so the two
    /// could only ever agree; what matters is that they differ, which is
    /// what this holds while leaving Jake free to move both. The bounds at
    /// each end are his words: obviously a rainbow, and not an invisible
    /// bridge.
    #[test]
    fn the_belly_is_dimmer_than_the_top_and_still_a_rainbow() {
        let top = glow();

        assert_eq!(top.w, 1.0, "the top is seen through");

        // **Every rung**, for the reason above: these are the bounds the
        // ladder was built inside, and the sixth rung is hard against
        // both of them on purpose.
        for (rung, look) in LOOKS.iter().enumerate() {
            let belly = soffit_glow(look);

            assert!(
                belly.x < top.x * 0.75,
                "rung {}: the belly is {} against a top of {}",
                rung + 1,
                belly.x,
                top.x
            );
            assert!(
                belly.x > top.x * 0.1,
                "rung {}: the belly is {}, which is a black hump",
                rung + 1,
                belly.x
            );
            assert!(
                belly.w < 0.8 && belly.w > 0.25,
                "rung {}: the belly is {} through, which is a pane or a hole",
                rung + 1,
                belly.w
            );
        }
    }

    /// And the ladder climbs, so a key walks it one way.
    ///
    /// **Because a rung out of order is a dial that goes backwards.** The
    /// three move together by hand and nothing else holds them in step.
    #[test]
    fn every_rung_of_the_bridge_is_brighter_than_the_last() {
        for (rung, pair) in LOOKS.windows(2).enumerate() {
            let (under, over) = (&pair[0], &pair[1]);

            assert!(
                over.lit > under.lit && over.see > under.see && over.kerb > under.kerb,
                "rung {} is {:.2}/{:.2}/{:.2} and rung {} is {:.2}/{:.2}/{:.2}, \
                 which is not up the ladder",
                rung + 1,
                under.lit,
                under.see,
                under.kerb,
                rung + 2,
                over.lit,
                over.see,
                over.kerb,
            );
        }

        assert!(
            LOOK_RUNG < LOOKS.len(),
            "the bridge starts on rung {} of {}",
            LOOK_RUNG + 1,
            LOOKS.len()
        );
    }

    /// And splitting it off lost no strip: the deck keeps three of the
    /// four and the underside is the fourth.
    ///
    /// **A control the picture tests cannot be.** A strip dropped from both
    /// meshes is a hole in the bridge that no reference of this building
    /// looks at, and one left in both is the fight this change was made to
    /// end, drawn twice.
    #[test]
    fn the_four_strips_are_split_three_and_one() {
        let deck = deck_mesh(REACHES, 1.0);
        let belly = soffit_mesh(REACHES, 1.0);

        assert_eq!(
            deck.indices.len(),
            belly.indices.len() * 3,
            "the deck has {} indices against the underside's {}",
            deck.indices.len(),
            belly.indices.len()
        );
        assert_eq!(
            deck.vertices.len(),
            belly.vertices.len() * 3,
            "the deck has {} vertices against the underside's {}",
            deck.vertices.len(),
            belly.vertices.len()
        );
    }

    /// One question short of done, which is what the bridge must not show
    /// for.
    fn nearly() -> Trail {
        let mut trail = Trail::new();

        for one in Asked::every().iter().skip(1) {
            trail.gave(*one);
            trail.lay_one();
        }

        trail
    }

    #[test]
    fn the_foot_is_there_before_anything_is_asked() {
        let empty = Trail::new();

        assert!(!whole(&empty), "nothing has been given");

        // **Not empty, which is the whole of spec 0117.** It used to be, and
        // a bridge that is nothing until the first question is answered is
        // the same surprise moved one step earlier rather than a promise.
        assert!(
            !solid(REACHES, reach(&empty), &empty).is_empty(),
            "the foot is not there to stand on"
        );

        let far = reach(&empty);
        let every = Asked::every().len();

        assert!(
            (far - 1.0 / (every + 1) as f32).abs() < 1e-6,
            "the foot is {} of the run and should be one of {}",
            far,
            every + 1
        );
    }

    /// Every run of the landing's west parapet, as the stretch of `z` it
    /// covers. The south and north runs start at the same `x` and are the
    /// length of the whole slab, so they are told apart by thickness.
    fn west_runs(built: &[Aabb], head: Vec3) -> Vec<(f32, f32)> {
        let west = head.x - LANDING_OUT;

        built[1..]
            .iter()
            .filter(|box_| {
                (box_.min.x - west).abs() < 1e-4 && box_.max.x - box_.min.x < RAIL_THICK * 1.5
            })
            .map(|box_| (box_.min.z, box_.max.z))
            .collect()
    }

    /// Spec 0117 as amended 2026-12-19: one answer short there is a
    /// landing, and no way off the west side of it.
    #[test]
    fn one_short_has_a_landing_with_no_way_through() {
        let nearly = nearly();
        let far = reach(&nearly);

        assert!(!whole(&nearly), "one answer short and it is still there");
        assert!(
            !solid(REACHES, reach(&nearly), &nearly).is_empty(),
            "five sixths of a bridge is still a bridge"
        );

        let head = head(REACHES, far);
        let built = landing(REACHES, far);

        assert!(
            !built.is_empty(),
            "the work has a head and nothing stands at it"
        );
        assert!(
            (built[0].max.y - head.y).abs() < 1e-4,
            "the slab tops out at {:.3} and the head is at {:.3}",
            built[0].max.y,
            head.y
        );

        // **Closed where the way through will be.** A gap in the west
        // parapet is spec 0056's door to Valhalla, and there is nothing
        // past this one but a thousand metres of air.
        let runs = west_runs(&built, head);

        assert_eq!(
            runs.len(),
            1,
            "the west parapet is in {} pieces one answer short, so there              is a way through to nowhere",
            runs.len()
        );
        assert!(
            (runs[0].0 - (head.z - LANDING_WIDE * 0.5)).abs() < 1e-4
                && (runs[0].1 - (head.z + LANDING_WIDE * 0.5)).abs() < 1e-4,
            "the west parapet runs {:?} of a landing {} wide",
            runs[0],
            LANDING_WIDE
        );

        // and no ironwork on it, which is what a mason puts up once the
        // span is standing
        assert!(
            piers(REACHES, far).is_empty(),
            "piers on the head of the work"
        );
        assert!(
            balusters(REACHES, far).is_empty(),
            "iron on the head of the work"
        );
    }

    /// Spec 0313: and a finished bridge has none of it.
    ///
    /// **Every reach and not only the whole one.** A crane that stayed up
    /// at one reach in nine would be found by Jake and not by this.
    #[test]
    fn the_finished_bridge_has_no_work_standing_on_it() {
        assert!(
            gantry(REACHES, 1.0).is_empty(),
            "a gantry on a finished bridge"
        );
        assert!(
            slung(REACHES, 1.0, &owing(2, 1), None).is_none(),
            "a stone slung over a finished bridge"
        );
        assert!(
            slung(REACHES, 0.3333, &owing(2, 0), None).is_none(),
            "a stone in the crane with no span owed"
        );
        assert!(
            unlaid(REACHES, 1.0, &done()).is_empty(),
            "blocks left on a finished bridge"
        );

        let mut trail = Trail::new();

        for asked in crate::trail::Asked::every() {
            trail.gave(*asked);

            let far = reach(&trail);

            assert_eq!(
                gantry(REACHES, far).is_empty(),
                far >= 1.0,
                "at a reach of {} the gantry is the wrong way about",
                far
            );
        }
    }

    /// Spec 0313: and what stands on the landing stands on the landing.
    ///
    /// **Inside its footprint and on its top.** The first cut had the
    /// stack laid along the way you arrive, which is seven and a half
    /// metres of landing against three blocks of 2.6 and the gaps: two of
    /// the five hung in the air off the east end, over a thousand metres
    /// of nothing, and from the climb they read as two coloured slabs
    /// floating beside the bridge.
    #[test]
    fn the_work_stands_on_the_landing() {
        let trail = built(2);
        let far = reach(&trail);
        let slab = landing(REACHES, far)[0];
        let head = head(REACHES, far);
        // **What stands on the floor, which is the posts and the stack.**
        // The beam is over their heads and the jib reaches out past the
        // parapet on purpose, which is what the next test is about.
        let stacked = unlaid(REACHES, far, &trail);
        let standing = gantry(REACHES, far)
            .into_iter()
            .filter(|box_| box_.min.y < head.y + 1e-3)
            .chain(stacked.iter().map(Waiting::whole));

        for box_ in standing {
            assert!(
                box_.min.x >= slab.min.x - 1e-3
                    && box_.max.x <= slab.max.x + 1e-3
                    && box_.min.z >= slab.min.z - 1e-3
                    && box_.max.z <= slab.max.z + 1e-3,
                "{:?} of the work is outside a landing that runs {:?} to {:?}",
                box_,
                slab.min,
                slab.max
            );
            assert!(
                box_.min.y >= head.y - 1e-3,
                "{:?} of the work is sunk into a landing whose top is {}",
                box_,
                head.y
            );
        }
    }

    /// Spec 0313: a block is stone with its top painted, and the paint
    /// does not light itself.
    ///
    /// **Twice wrong before this was written.** `spectrum` answers above
    /// one, so the first cut drew five slabs of light; scaling the whole
    /// of it by a fifth put that right and took the hue out with it, and
    /// Jake read the second one off the landing at dawn: *these colored
    /// blocks don't convey meaning.* What holds both ends is that each
    /// block keeps its own hue at full strength and no part of it is
    /// over one.
    /// The ride takes you at the pace you arrive with, and never slower.
    ///
    /// **Both ends, and both of the paces you can arrive at.** Jake,
    /// 2026-12-19: *walking to the bridge speeds up quite a bit before it
    /// is even really reached.* What he crossed was a step from his own
    /// pace to 37 metres a second, taken on one frame at a place where
    /// the deck is still at the height of the grass.
    ///
    /// The middle is checked too, because a blend that starts right and
    /// never leaves is not a ride.
    #[test]
    fn the_ride_starts_at_the_pace_you_came_on_at() {
        for far in [1.0 / 6.0, 2.0 / 6.0, 4.0 / 6.0, 1.0] {
            for own in [crate::SPEED, crate::walk::FASTEST] {
                for end in [0.0, 1.0] {
                    assert!(
                        (pace_at(end, far, own) - own).abs() < 1e-3,
                        "arriving at {:.2} metres a second on a bridge \
                         reaching {:.3}, the deck takes you at {:.2} at \
                         {:.1} along",
                        own,
                        far,
                        pace_at(end, far, own),
                        end
                    );
                }

                for n in 0..=200 {
                    let along = n as f32 / 200.0;

                    assert!(
                        pace_at(along, far, own) >= own - 1e-3,
                        "a bridge reaching {:.3} carries you at {:.2} \
                         metres a second at {:.3} along, and you came on \
                         at {:.2}",
                        far,
                        pace_at(along, far, own),
                        along,
                        own
                    );
                }

                assert!(
                    pace_at(0.5, far, own) > own * 1.5,
                    "a bridge reaching {:.3} never gets going: {:.2} at \
                     its middle against the {:.2} you walked on at",
                    far,
                    pace_at(0.5, far, own),
                    own
                );
            }
        }
    }

    /// Spec 0316: the ride carries you down a bridge that is still growing.
    ///
    /// **Jake, 2026-12-19, on a bridge of one span:** *i still get stuck
    /// trying to come down.* The handover at the head asked whether the
    /// next step was past `far` while `along` had become a share of the
    /// arc that stands, so on a sixth of a bridge everything past a sixth
    /// of the deck answered with the head. Stepping off the landing put
    /// you straight back on it.
    ///
    /// Ridden rather than walked, because the ride is what carries you and
    /// a walk on the deck is resolved against no collider at all.
    #[test]
    fn the_ride_carries_you_down_a_bridge_that_is_still_growing() {
        for far in [1.0 / 6.0, 2.0 / 6.0, 4.0 / 6.0, 1.0] {
            let dt = 1.0 / 60.0;
            let foot = foot(REACHES);
            let mut at = crate::world::placed(deck_at(REACHES, 0.99, far));
            let mut ended = None;

            // down the deck is east, and the whole ride is RIDE_TAKES
            for _ in 0..(RIDE_TAKES * 5.0 / dt) as u32 {
                let flat = crate::world::flattened(at);

                match ride(REACHES, flat, vec3(1.0, 0.0, 0.0), dt, far) {
                    Some(went) => at = crate::world::placed(went),
                    None => {
                        ended = Some(flat);
                        break;
                    }
                }
            }

            let end = ended.unwrap_or_else(|| crate::world::flattened(at));

            assert!(
                (end.x - foot.x).abs() < 1.0,
                "a bridge reaching {:.3} rode you down to {:.1} metres from its foot \
                 rather than to the foot, and a way up you cannot come down is a trap",
                far,
                (end.x - foot.x).abs()
            );
        }
    }

    /// The deck carries you faster than feet could ever keep up with.
    ///
    /// **Which is why `Game::aimed_and_moved` has to know about it.**
    /// Jake, 2026-12-19, on the finished bridge: *the bridge sounds like
    /// something i can't describe and the sounds seem to overlap since
    /// they play for quite a while after i stopped moving.* The footfall
    /// in `main` adds up the ground you covered and sounds a step every
    /// stride, which is right for a body and nonsense for a body being
    /// carried: one frame of this ride is several strides, so it fired on
    /// every frame there was, sixty a second, against files a third of a
    /// second long.
    ///
    /// This is the number that makes the guard necessary, held at every
    /// stage rather than only at the finished bridge, where it is worst.
    /// The lane takes hold at the rate the ride does, not from the foot.
    ///
    /// **Jake, 2026-12-19, off his own clip:** *the motion towards the end
    /// seems to think i'm already on the bridge when it's still meters
    /// away.* The clip has the frame: the deck took him 0.15 of a metre
    /// west of the foot, 2.99 off its middle, where it stands 0.00 above
    /// the grass. Forward he was already right, `pace_at` having started
    /// him at the pace he arrived with, so the whole of what he felt was
    /// the lane dragging him two and three quarter metres sideways in a
    /// stride over ground he could not tell from the field.
    ///
    /// Held at both ends: it has to let go at the foot and it has to
    /// still work in the middle, which is what spec 0300 asked it for.
    #[test]
    fn the_lane_lets_go_at_the_foot_and_holds_in_the_middle() {
        let reaches = 9.5;
        let foot = foot(reaches);
        let dt = 1.0 / 60.0;
        let going = glam::Vec3::new(-crate::SPEED, 0.0, 0.0);

        for far in [1.0 / 6.0, 2.0 / 6.0, 4.0 / 6.0, 1.0] {
            let run = grown(far).0;
            let edge = WIDE * 0.5 - 0.01;

            // a stride onto it, at the lane's very edge, where the deck
            // is still flush with the grass
            let at = glam::vec3(foot.x - 0.15, high(0.15 / run, far), foot.z + edge);
            let went = ride(reaches, at, going, dt, far).expect("on the deck at the foot");

            assert!(
                (went.z - at.z).abs() < 0.02,
                "a bridge reaching {:.3} pulls you {:.2} m sideways in one \
                 frame at its foot, where it is {:.2} m above the grass",
                far,
                (went.z - at.z).abs(),
                high(0.15 / run, far)
            );

            // and at the middle, where it is a bridge, it still gathers
            let along = 0.5;
            let at = glam::vec3(foot.x - along * run, high(along, far), foot.z + edge);
            let went = ride(reaches, at, going, dt, far).expect("on the deck at the middle");

            assert!(
                (went.z - foot.z).abs() < edge * 0.95,
                "a bridge reaching {:.3} leaves you on the kerb at its \
                 middle: {:.2} m off, from {:.2}",
                far,
                (went.z - foot.z).abs(),
                edge
            );
        }
    }

    /// The day the ride is slow enough that a frame of it is less than a
    /// stride, the guard can go and this will say so.
    #[test]
    fn the_deck_carries_you_faster_than_feet_can_keep_up() {
        let frame = 1.0 / 60.0;
        let stride = crate::noise::stride(true);

        let whole = pace_at(0.5, 1.0, crate::SPEED) * frame;

        assert!(
            whole > stride * 2.0,
            "a frame of the finished ride covers {:.2} m against a running \
             stride of {:.2}, so it could be paced as a walk after all and \
             `aimed_and_moved` need not know about it",
            whole,
            stride
        );

        // **And the guard cannot be hung on the speed**, which is the other
        // half of this. A one-span deck is carried at a fifth of the
        // finished one's pace and a frame of it is well inside a stride, so
        // a guard that only caught a fast ride would leave the short
        // bridges sounding footfalls for a body that is standing still on
        // a moving floor. What settles it is being carried, not how fast.
        let short = pace_at(0.5, 1.0 / 6.0, crate::SPEED) * frame;

        assert!(
            short < stride,
            "a frame of a one-span ride covers {:.2} m against a stride of \
             {:.2}, so the two cases are not as far apart as this test says",
            short,
            stride
        );
    }

    /// Spec 0313 as amended 2026-12-20: a block is the span it becomes,
    /// at a smaller size.
    ///
    /// **Because twice a colour was asked to say it and twice it did
    /// not.** Jake, the first time: *these colored blocks don't convey
    /// meaning.* The second, standing on the landing: *the blocks
    /// conceptually need work, there's no clear way to know what they
    /// mean.* A hue is a label, and a label has to be learnt before it
    /// says anything.
    ///
    /// So the test is shape rather than brightness: a stone, a strip of
    /// road floating clear of its top, and a kerb either side of that
    /// strip standing in the bridge's own proportion.
    #[test]
    fn an_unlaid_block_is_a_piece_of_the_road() {
        let trail = built(2);
        let far = reach(&trail);
        let stacked = unlaid(REACHES, far, &trail);

        assert_eq!(
            stacked.len(),
            STATIONS - trail.given().len(),
            "the stack is the wrong size"
        );

        for one in stacked.iter() {
            // the road floats over the stone rather than lying in its top
            assert!(
                one.road.min.y - one.stone.max.y > 1e-3,
                "the road sits at {} on a stone whose top is {}, which is \
                 two faces in one plane",
                one.road.min.y,
                one.stone.max.y
            );
            // and it is a surface, not a slab
            assert!(
                one.road.max.y - one.road.min.y < SLUNG.y * 0.1,
                "the strip of road is {} thick on a block {} tall",
                one.road.max.y - one.road.min.y,
                SLUNG.y
            );

            for kerb in one.kerbs.iter() {
                // standing on the road, not floating over it or sunk in
                assert!(
                    (kerb.min.y - one.road.max.y).abs() < 1e-4,
                    "a kerb starts at {} on a road whose top is {}",
                    kerb.min.y,
                    one.road.max.y
                );
                // off the bridge's own proportion, so widening the road
                // cannot leave these behind. **A share of it and not all
                // of it**, since spec 0329: the kerb at full scale is a
                // panel stuck to the block rather than an edge on it.
                assert!(
                    (kerb.size().z - UNLAID_LIP_THICK).abs() < 1e-4,
                    "a lip is {:.3} thick and the one this block's width \
                     asks for is {:.3}",
                    kerb.size().z,
                    UNLAID_LIP_THICK
                );
                assert!(
                    (kerb.size().y - UNLAID_LIP_UP).abs() < 1e-4,
                    "a lip stands {:.3} and the one this block's width \
                     asks for is {:.3}",
                    kerb.size().y,
                    UNLAID_LIP_UP
                );
                // and it is a lip, which is wider than it is tall
                assert!(
                    kerb.size().z > kerb.size().y,
                    "a lip is {:.3} thick and {:.3} tall, which is a kerb",
                    kerb.size().z,
                    kerb.size().y
                );
                // and inside the block, or the stack is wider than it looks
                assert!(
                    kerb.min.z >= one.stone.min.z - 1e-4 && kerb.max.z <= one.stone.max.z + 1e-4,
                    "a kerb runs {} to {} across a stone that runs {} to {}",
                    kerb.min.z,
                    kerb.max.z,
                    one.stone.min.z,
                    one.stone.max.z
                );
            }

            // one kerb each side, and road between them
            assert!(
                one.kerbs[0].max.z < one.kerbs[1].min.z,
                "both kerbs are on the same side: {} to {} and {} to {}",
                one.kerbs[0].min.z,
                one.kerbs[0].max.z,
                one.kerbs[1].min.z,
                one.kerbs[1].max.z
            );

            assert!(
                one.paint.max_element() <= 1.0,
                "the paint is {:?}, which lights itself",
                one.paint
            );
            assert!(
                one.paint.max_element() > 0.5,
                "the paint is {:?}, which is grey with an opinion",
                one.paint
            );
        }

        // and no two of them are the same colour, or the stack says
        // nothing about which band each one is for
        for (n, one) in stacked.iter().enumerate() {
            for two in stacked.iter().skip(n + 1) {
                assert!(
                    one.paint.distance(two.paint) > 0.2,
                    "two blocks are painted {:?} and {:?}",
                    one.paint,
                    two.paint
                );
            }
        }
    }

    /// Spec 0313 as amended 2026-12-20: every span of the bridge is
    /// somewhere, and the stack is the ones you have not earned.
    ///
    /// **Because the stack used to be five of them always.** Jake, on the
    /// landing with three spans standing: *the blocks are intended as
    /// what's left? what's accomplished on the trail? because i count
    /// five and i asked for 3 spans.* The thing whose whole job is to say
    /// how much road is still to come was a constant.
    ///
    /// So the account is: laid, plus the span nobody paid for, is what
    /// you are standing on; earned and not laid is in the crane; and
    /// unearned is on the landing. Nothing is in two places and nothing
    /// is nowhere.
    #[test]
    fn every_span_is_somewhere() {
        for spans in 1..=SPANS {
            let standing = built(spans);
            let mut owing = built(spans);

            // and the same stage with a room answered and the crane not
            // yet worked, which is the one state the two readings differ
            if let Some(next) = Asked::every().get(spans - 1) {
                owing.gave(*next);
            }

            for trail in [standing, owing] {
                // the deck does not move until the crane is worked, so
                // both of these stand on the same `spans`
                let far = reach(&trail);
                let stack = unlaid(REACHES, far, &trail).len();
                let crane = usize::from(slung(REACHES, far, &trail, None).is_some());

                assert_eq!(
                    stack + crane + spans,
                    SPANS,
                    "at {} spans with {} earned there are {} on the \
                     landing and {} in the crane, which is {} stones for \
                     a bridge of {}",
                    spans,
                    trail.given().len(),
                    stack,
                    crane,
                    stack + crane + spans,
                    SPANS
                );
            }
        }
    }

    /// Spec 0313: and the stone is slung out over the place it is going.
    ///
    /// **Past the parapet, which is the whole of what it says.** A stone
    /// set down on the landing is material. A stone hanging over the drop
    /// is a job somebody stopped doing.
    /// Spec 0314, amended 2026-12-21: worked from where it reads, which
    /// is about fourteen metres back and was four.
    ///
    /// **Both ends of the reach, and the watching spot inside it.** A
    /// test that only says the far end carries would pass with a reach of
    /// a kilometre.
    #[test]
    fn the_crane_carries_to_where_it_is_worth_looking_at() {
        let far = 0.3333;
        let stood = |reaches: f32, back: f32| {
            let head = head(reaches, far);
            let posts = head.x - LANDING_OUT + GANTRY_IN;
            let (anchor, turn) = crate::world::riding(head);
            let put = |at: Vec3| anchor + turn * (at - head);
            let at = put(vec3(posts + back, head.y + 1.6, head.z));
            let aim = (put(vec3(posts, head.y + GANTRY_TALL * 0.5, head.z)) - at).normalize();
            worked(reaches, far, at, aim)
        };

        // **At the building's own size as well as the tests' own.** The
        // globe only stretches a distance where the bridge actually is,
        // and the tests' `REACHES` puts it somewhere it hardly does, so
        // a reach measured in the wrong frame passes at 20 and fails in
        // front of Jake. 9.5 is what a running arcade reports.
        for reaches in [REACHES, 9.5] {
            for back in [1.0, 14.0, WORKED_FROM - 0.25] {
                assert!(
                    stood(reaches, back),
                    "at reaches {} the crane is dead {} metres back",
                    reaches,
                    back
                );
            }
            // **Six tenths past it and not a quarter**, since spec 0353
            // put a pad under each post: the frame's east face is
            // `GANTRY_PAD` further back than the posts are, this measures
            // from the posts, and `worked` measures from the frame.
            assert!(
                !stood(reaches, WORKED_FROM + 0.6),
                "at reaches {} the crane answers from {} metres back, which \
                 is past its own reach of {}",
                reaches,
                WORKED_FROM + 0.6,
                WORKED_FROM
            );
        }
    }

    /// Spec 0314, amended 2026-12-21: the tour stands on the landing.
    ///
    /// **Both halves, because the spot has two jobs.** It has to be
    /// somewhere the key answers from, and it has to be somewhere that
    /// rides the head when the span goes out. The reach grew to sixteen
    /// metres and the spot was that reach halved, so it stepped back off
    /// the landing and the walk was left behind by its own bridge.
    #[test]
    fn the_spot_the_tour_works_the_crane_from_rides_the_head() {
        let (reaches, far) = (REACHES, 0.3333);
        let (look, stand) = at_the_crane(reaches, far).expect("no crane");
        let head = head(reaches, far);
        let (anchor, turn) = crate::world::riding(head);
        let flat = turn.inverse() * (stand - anchor) + head;

        assert!(
            worked(reaches, far, stand, (look - stand).normalize()),
            "the crane cannot be worked from the spot it names to stand on"
        );
        assert!(
            rides_with_the_head(reaches, far, flat).is_some(),
            "the spot the tour works the crane from is at {:.2} {:.2} \
             {:.2}, which the landing leaves behind",
            flat.x,
            flat.y,
            flat.z
        );
    }

    /// Spec 0314, amended 2026-12-21: the stone goes down while the span
    /// goes out, rather than leaving on the frame you pressed.
    ///
    /// **Three places and not two**, because the fault was that the
    /// middle one did not exist. A stone held at the jib, a stone part
    /// way down, and a stone on the deck, each strictly below the one
    /// before it.
    #[test]
    fn the_stone_comes_down_while_the_span_goes_out() {
        let far = 0.3333;
        let head = head(REACHES, far);
        let stood = |owes, down| {
            let (fall, block) =
                slung(REACHES, far, &owing(2, owes), down).expect("nothing is in the sling");

            (fall, block.stone)
        };
        let held = stood(1, None);
        let half = stood(0, Some(0.5));
        let laid = stood(0, Some(1.0));

        for (before, after, what) in [
            (held, half, "half way down"),
            (half, laid, "the whole way down"),
        ] {
            assert!(
                after.1.max.y < before.1.max.y,
                "the stone is at {:.2} {} and was at {:.2} before it, so it \
                 does not come down",
                after.1.max.y,
                what,
                before.1.max.y
            );
            assert!(
                after.0.min.y < before.0.min.y,
                "the fall ends at {:.2} {} and ended at {:.2} before it, so \
                 it does not pay out",
                after.0.min.y,
                what,
                before.0.min.y
            );
        }

        assert!(
            (laid.1.min.y - head.y).abs() < 0.01,
            "a laid stone sits at {:.2} where the deck is at {:.2}",
            laid.1.min.y,
            head.y
        );
        assert!(
            (laid.0.max.y - laid.0.min.y) > (held.0.max.y - held.0.min.y),
            "the fall is {:.2} long with the stone down and {:.2} with it up",
            laid.0.max.y - laid.0.min.y,
            held.0.max.y - held.0.min.y
        );
    }

    /// Spec 0426: the rest of the arc picks up where the work leaves
    /// off and ends at Valhalla, and covers none of what is already
    /// built.
    ///
    /// **The join is what spec 0425 bought.** Under the arc that
    /// scaled with the reach the laid deck was not on the finished
    /// curve, so a ghost of the finished curve would have crossed it
    /// rather than met it, and there would have been nothing honest to
    /// draw here.
    ///
    /// **And the gap it allows is the landing.** This read the join at
    /// the head and wanted the ghost inside `WIDE` of it, which is
    /// what `to_come_from` gave until it had to clear the landing: the
    /// first stretch of the ghost was being drawn through the landing,
    /// the waystation and the eye of anyone standing in it. So what
    /// the ghost joins is the lip the next span is laid from, and the
    /// break this allows is as long as the landing and no longer. A
    /// ghost that came adrift still fails. —
    /// `tests::the_ghost_starts_past_the_landing` holds the other half
    #[test]
    fn the_rest_of_the_arc_runs_from_the_head_to_valhalla() {
        for spans in 1..SPANS {
            let far = reach(&built(spans));
            let coming = to_come_mesh(REACHES, far);
            let at = |one: &blitzkit::mesh::Vertex| Vec3::from(one.position);
            let nearest = |to: Vec3| {
                coming
                    .vertices
                    .iter()
                    .map(|one| (at(one) - to).length())
                    .fold(f32::INFINITY, f32::min)
            };

            let head = crate::world::placed(deck_at(REACHES, 1.0, far));
            let top = crate::world::placed(deck_at(REACHES, 1.0, 1.0));

            // **And the gap is measured on the ball, not off
            // `LANDING_OUT`.** That is a length along the flat x and
            // the break is a length along the arc, which at two spans
            // the deck climbs steeply enough to make 19.7 metres of
            // nine. The two only agree where the deck is level.
            //
            // **Walked off the curve and not off `to_come_from`.** Read
            // from the same function the mesh is built with, this
            // allowance moves wherever the ghost moves: pushed 75
            // metres out, the ghost still passed. So the lip is found
            // on the curve, from the one thing that says how long the
            // landing is.
            let lip_x = deck_at(REACHES, 1.0, far).x - LANDING_OUT;
            let mut share = far;

            while share < 1.0 && deck_at(REACHES, 1.0, share).x > lip_x {
                share += 1.0 / RUN;
            }

            let landing = (crate::world::placed(deck_at(REACHES, 1.0, share)) - head).length();

            assert!(
                nearest(head) < landing + WIDE,
                "at {} spans the rest of the arc comes no nearer the head \
                 of the work than {:.1} m, where the landing reaches {:.1} \
                 along the arc",
                spans,
                nearest(head),
                landing
            );
            assert!(
                nearest(top) < WIDE,
                "at {} spans the rest of the arc stops {:.1} m short of \
                 the finished head",
                spans,
                nearest(top)
            );

            // and none of it lies over what is already built, which is
            // the control on drawing the whole curve and calling it a
            // ghost.
            //
            // **Measured from the foot and not against an x.** The
            // mesh is placed on the ball, so its x is bent away from
            // the flat one the deck is written in, and at a six
            // kilometre run that bend is metres.
            let from = crate::world::placed(foot(REACHES));
            let out = (head - from).length() - WIDE;
            let inside = coming
                .vertices
                .iter()
                .filter(|one| (at(one) - from).length() < out)
                .count();

            assert_eq!(
                inside, 0,
                "at {} spans {} of the rest of the arc is drawn over deck \
                 that is already there",
                spans, inside
            );
        }
    }

    /// Spec 0426: and there is none of it once the bridge is whole.
    #[test]
    fn nothing_is_coming_once_the_bridge_is_whole() {
        let coming = to_come_mesh(REACHES, 1.0);

        assert!(
            coming.indices.is_empty(),
            "a finished bridge is drawn {} triangles of bridge to come",
            coming.indices.len() / 3
        );
    }

    /// Spec 0425: a span you have laid never moves again.
    ///
    /// **The control is the shape this replaced.** `grown(far).1 *
    /// unit(along)` fails this at every step: growing from four spans
    /// to five it moved the deck over a point four hundred metres out
    /// by two hundred and eighteen metres, and the one over eight
    /// hundred by four hundred and thirty-nine.
    #[test]
    fn a_span_you_have_laid_never_moves_again() {
        for spans in 1..SPANS {
            let (was, now) = (reach(&built(spans)), reach(&built(spans + 1)));

            for step in 0..=20 {
                let along = step as f32 / 20.0;
                // the same place in the field, read off both decks
                let one = deck_at(REACHES, along, was);
                let then = (foot(REACHES).x - one.x) / grown(now).0;
                let other = deck_at(REACHES, then, now);

                assert!(
                    (one - other).length() < 0.05,
                    "laying span {} moved the deck {:.1} m where it stood \
                     {:.0} m out",
                    spans + 1,
                    (one - other).length(),
                    foot(REACHES).x - one.x
                );
            }
        }
    }

    /// Spec 0425: and it lies at the same angle it always did.
    ///
    /// The other half of the same claim, and the half the colliders and
    /// the drawn cross-section read: a slope that changed with the reach
    /// would tilt every tread and every bar of the rail as the work went
    /// on, even where the deck itself held still.
    #[test]
    fn the_deck_lies_at_one_angle_wherever_the_work_has_got_to() {
        for spans in 1..SPANS {
            let (was, now) = (reach(&built(spans)), reach(&built(spans + 1)));

            for step in 1..=20 {
                let along = step as f32 / 20.0;
                let out = foot(REACHES).x - deck_at(REACHES, along, was).x;
                let then = out / grown(now).0;
                let (one, other) = (pitch(along, was), pitch(then, now));

                assert!(
                    (one - other).abs() < 1e-3,
                    "at {:.0} m out the deck lies at {:.2} with {} spans \
                     standing and {:.2} with {}",
                    out,
                    one.atan().to_degrees(),
                    spans,
                    other.atan().to_degrees(),
                    spans + 1
                );
            }
        }
    }

    /// Spec 0422: the fall lies on the frame.
    ///
    /// Jake, 2027-01-01, looking up at the gantry from under the jib:
    /// *the rope runs off to the right and disappears.* One straight
    /// line from the drum at waist height to the sheave five metres up
    /// and four along is a cable across the sky towards nothing you can
    /// see.
    ///
    /// **Every leg but the lift off the drum.** A rope leaves a drum
    /// straight up and into thin air, which is what a drum is for;
    /// after that it turns on a wheel and runs along timber. So exactly
    /// one leg is upright, and every other leg lies in a member of the
    /// crane from end to end.
    ///
    /// **Read off the rope the crane is built of**, and not off
    /// [`fall_path`]. Walking the path here would be this test calling
    /// the function `crane` calls and agreeing with itself: put back as
    /// one diagonal, the drawing failed nothing.
    #[test]
    fn the_fall_lies_on_the_frame() {
        for spans in 1..SPANS {
            let far = reach(&built(spans));
            let built = crane(REACHES, far);
            let solid: Vec<Aabb> = built
                .iter()
                .filter(|one| one.made != MadeOf::Rope)
                .map(Member::whole)
                .collect();
            let held = |one: Vec3| {
                solid.iter().any(|box_| {
                    let grown = Aabb::new(
                        box_.min - Vec3::splat(FALL_THICK),
                        box_.max + Vec3::splat(FALL_THICK),
                    );

                    one.cmpge(grown.min).all() && one.cmple(grown.max).all()
                })
            };
            let mut upright = 0;

            for rope in built.iter().filter(|one| one.made == MadeOf::Rope) {
                let half = rope.lean * vec3(0.0, rope.size.y * 0.5, 0.0);
                let (from, to) = (rope.at - half, rope.at + half);
                let along = to - from;

                if along.x.abs() + along.z.abs() < 1e-3 {
                    upright += 1;
                    continue;
                }

                for one in [from, rope.at, to] {
                    assert!(
                        held(one),
                        "at {} spans a leg of the fall passes {:.2} {:.2} \
                         {:.2}, where the crane has nothing",
                        spans,
                        one.x,
                        one.y,
                        one.z
                    );
                }
            }

            assert_eq!(
                upright, 1,
                "at {} spans {} legs of the fall are upright, and the lift off \
                 the drum is the one that should be",
                spans, upright
            );
        }
    }

    /// Spec 0422: the stone in the sling is the span it becomes.
    ///
    /// Jake: *it's too plain.* It was a bare slab, while the five
    /// stacked behind it have carried a strip of the rainbow, a kerb
    /// either side wearing the colour of the room that paid for it, and
    /// that room's token, since spec 0313. The same object drawn two
    /// ways.
    #[test]
    fn the_stone_in_the_sling_is_the_span_it_becomes() {
        for laid in 0..SPANS - 1 {
            let trail = owing(laid, 1);
            let far = reach(&trail);
            let (_, block) = slung(REACHES, far, &trail, None).expect("nothing is slung");
            let next = Asked::every()[laid];

            assert_eq!(
                block.what, next,
                "the stone in the sling is for {:?} and the next span to lay is {:?}",
                block.what, next
            );
            assert!(
                block.road.min.y >= block.stone.max.y,
                "the road strip is at {:.2} and the stone's top is at {:.2}",
                block.road.min.y,
                block.stone.max.y
            );

            for kerb in block.kerbs {
                assert!(
                    kerb.min.y >= block.road.min.y && kerb.size().y > 0.0,
                    "a kerb of the slung block stands from {:.2} and the road \
                     from {:.2}",
                    kerb.min.y,
                    block.road.min.y
                );
            }

            assert!(
                block.paint.max_element() > 0.0,
                "the slung block wears nothing"
            );
        }
    }

    /// Spec 0422: the block is a wheel between two cheeks.
    ///
    /// Jake: *the pulley is just a block.* It was one iron box.
    #[test]
    fn the_block_is_a_wheel_between_two_cheeks() {
        let trail = owing(2, 1);
        let far = reach(&trail);
        let (_, hung) = slung(REACHES, far, &trail, None).expect("nothing is slung");
        let parts = rigging(hung.stone);
        let wheel = parts
            .iter()
            .find(|one| one.made == MadeOf::Round && one.whole().size().y > one.whole().size().z)
            .expect("the block has no wheel in it")
            .whole();
        let cheeks: Vec<Aabb> = parts
            .iter()
            .filter(|one| one.made == MadeOf::Iron)
            .map(Member::whole)
            .filter(|one| (one.center().y - wheel.center().y).abs() < 1e-3)
            .collect();

        assert_eq!(
            cheeks.len(),
            2,
            "the block has {} cheeks beside its wheel",
            cheeks.len()
        );

        for cheek in &cheeks {
            assert!(
                cheek.max.z <= wheel.min.z + 1e-3 || cheek.min.z >= wheel.max.z - 1e-3,
                "a cheek runs from {:.3} to {:.3} and the wheel from {:.3} to \
                 {:.3}, so one is inside the other",
                cheek.min.z,
                cheek.max.z,
                wheel.min.z,
                wheel.max.z
            );
            assert!(
                cheek.size().y > wheel.size().y * 0.9,
                "a cheek is {:.3} deep against a wheel of {:.3}, so the wheel \
                 stands out of it",
                cheek.size().y,
                wheel.size().y
            );
        }
    }

    /// Spec 0314, amended 2026-12-21: what the trail owes and what the deck
    /// has arrived at are the two numbers those six seconds live in, per
    /// spec 0119, so the laying is read off them rather than clocked again.
    #[test]
    fn a_span_is_being_laid_for_exactly_as_long_as_it_is_winding() {
        let span = 1.0 / (Asked::every().len() + 1) as f32;
        let owed = 0.5;

        assert_eq!(
            laying(owed, owed),
            None,
            "a deck that has arrived is still laying something"
        );
        assert_eq!(
            laying(owed + 0.1, owed),
            None,
            "a deck past what it owes is laying something"
        );
        assert_eq!(
            laying(owed - span, owed),
            Some(0.0),
            "a span just pressed is already part way down"
        );

        let part = laying(owed - span * 0.25, owed).expect("nothing is going out");

        assert!(
            (part - 0.75).abs() < 0.001,
            "a span three quarters out is {:.3} laid",
            part
        );

        // two earned and one laid moves the owed reach a span while the
        // drawn one is still a span behind, which is a held stone and not
        // a stone below the deck
        assert_eq!(
            laying(owed - span * 2.0, owed),
            Some(0.0),
            "a deck two spans behind reads as part way down"
        );
    }

    #[test]
    fn the_slung_stone_hangs_out_over_the_drop() {
        let far = 0.3333;
        let head = head(REACHES, far);
        let west = head.x - LANDING_OUT;
        let (_, block) = slung(REACHES, far, &owing(2, 1), None).expect("nothing is slung");
        let stone = block.stone;

        assert!(
            stone.max.x < west,
            "the slung stone runs to {} where the parapet is at {}, so it is \
             over the landing and not over the drop",
            stone.max.x,
            west
        );
        assert!(
            stone.max.y < head.y + GANTRY_TALL - GANTRY_THICK,
            "the slung stone is at {} and the jib it hangs off is at {}",
            stone.max.y,
            head.y + GANTRY_TALL - GANTRY_THICK
        );
    }

    /// Spec 0353: a member set at a lean is boxed square to the bridge,
    /// and its length and its lean both come off its two ends.
    ///
    /// **Because the box is what everything else uses.** What you point
    /// at, what you walk into and what the lane test reads are all the
    /// boxed member, so a lean the box did not know about is a brace
    /// drawn in one place and bumped into in another.
    #[test]
    fn a_leaned_member_is_boxed_square_to_the_bridge() {
        let from = vec3(1.0, 2.0, 3.0);
        let to = vec3(4.0, 6.0, 3.0);
        let one = run(from, to, 0.2, MadeOf::Iron);
        let box_ = one.whole();

        assert!(
            (one.size.y - 5.0).abs() < 1e-4,
            "a member from {:?} to {:?} came out {} long",
            from,
            to,
            one.size.y
        );
        assert!(
            (one.lean * Vec3::Y * one.size.y - (to - from)).length() < 1e-4,
            "its lean points it at {:?} and its ends are {:?} apart",
            one.lean * Vec3::Y * one.size.y,
            to - from
        );

        // a three by four run with a fifth of thickness turned along
        // with it: 3.16 across by 4.12 up, since the thickness leans too
        // and puts four fifths of itself on the one and three fifths on
        // the other
        assert!(
            (box_.min - vec3(0.92, 1.94, 2.9)).length() < 0.01
                && (box_.max - vec3(4.08, 6.06, 3.1)).length() < 0.01,
            "boxed {:?}",
            box_
        );
    }

    /// Spec 0355: the strop passes outside the stone's ends and under
    /// its bottom, which is the whole of what holding a thing up means.
    ///
    /// **A leg that stopped on the stone's top would be a rope lying on
    /// it.** The drawing cannot tell the two apart and neither could
    /// anybody looking, which is why this is arithmetic and not a
    /// picture.
    #[test]
    fn the_strop_goes_under_the_stone() {
        let (_, block) = slung(REACHES, 0.3333, &owing(2, 1), None).expect("nothing is slung");
        let stone = block.stone;
        let legs: Vec<_> = rigging(stone)
            .into_iter()
            .filter(|one| one.made == MadeOf::Rope)
            .collect();

        assert_eq!(legs.len(), 2, "a strop has two legs");

        for (leg, end) in legs.iter().zip([stone.min.z, stone.max.z]) {
            let box_ = leg.whole();

            assert!(
                box_.min.y <= stone.min.y + 0.01,
                "a leg of the strop stops at {:.2} where the stone's \
                 bottom is {:.2}, so it holds nothing up",
                box_.min.y,
                stone.min.y
            );

            let outside = if end < stone.max.z {
                box_.min.z < end
            } else {
                box_.max.z > end
            };

            assert!(
                outside,
                "a leg of the strop runs {:.2} to {:.2} and the end it \
                 passes is at {:.2}, so it goes through the stone rather \
                 than round it",
                box_.min.z, box_.max.z, end
            );
        }
    }

    /// Spec 0355: and the iron does not.
    ///
    /// **The hook holds the strop and the strop holds the stone**, which
    /// is the one arrangement of the three that is a sling. A hook in the
    /// stone's own box is a hook driven into it.
    #[test]
    fn no_iron_of_the_rigging_is_in_the_stone() {
        let (fall, block) = slung(REACHES, 0.3333, &owing(2, 1), None).expect("nothing is slung");
        let stone = block.stone;

        for one in rigging(stone) {
            if one.made == MadeOf::Rope {
                continue;
            }

            assert!(
                one.whole().min.y >= stone.max.y,
                "the {:?} of the rigging reaches {:.2} and the stone's \
                 top is {:.2}",
                one.made,
                one.whole().min.y,
                stone.max.y
            );
        }

        // and the fall pays out to the block and no further, so the rope
        // is a rope all the way to the thing it ends in
        let block = rigging(stone)
            .into_iter()
            .find(|one| one.made == MadeOf::Iron)
            .expect("nothing for the fall to end in");

        assert!(
            (fall.min.y - block.whole().max.y).abs() < 0.01,
            "the fall ends at {:.2} and the block's top is {:.2}",
            fall.min.y,
            block.whole().max.y
        );
    }

    /// Spec 0354: every timber of the crane is cut with its length on
    /// its own `y`, which is the axis its figure runs down.
    ///
    /// **Because a cube's face takes the picture one way up.** The face
    /// runs `u` along its own horizontal and `v` down it, and
    /// `carpet::grained` lays a board's length on `v`, so a member whose
    /// length is on its `x` or its `z` is drawn with the grain running
    /// across it. That is a plank with the figure the wrong way and is
    /// read as wrong before it is understood, which is why the beam and
    /// the jib are laid with `run` and leaned rather than boxed along
    /// the axis they happen to lie on.
    ///
    /// **A pad is not a baulk and is let through by the rule rather
    /// than by an exception**: it is as wide as it is deep, so no one
    /// axis is its length, and which way its figure runs is nobody's
    /// question.
    #[test]
    fn the_grain_runs_along_every_timber() {
        for one in crane(REACHES, 0.3333) {
            if one.made != MadeOf::Timber {
                continue;
            }

            let size = one.size;
            let most = size.x.max(size.y).max(size.z);
            let longest = [size.x, size.y, size.z]
                .iter()
                .filter(|side| (*side - most).abs() < 1e-5)
                .count();

            if longest > 1 {
                continue;
            }

            assert!(
                (size.y - most).abs() < 1e-5,
                "a timber of {:?} is {} long on an axis that is not its \
                 own y, so its figure runs across it",
                size,
                most
            );
        }
    }

    /// Spec 0353: and you can walk up the lane without ducking or
    /// turning sideways.
    ///
    /// **A body's height and not a step's.** The test below this one
    /// reads what is low enough to trip over, which is what spec 0313
    /// asked of a gantry that was four boxes. The windlass is the member
    /// that made the question bigger: a drum at waist height across the
    /// lane clears a step by half a metre and stops you dead.
    #[test]
    fn nothing_of_the_crane_stands_in_the_lane_you_walk_up() {
        let far = 0.3333;
        let head = head(REACHES, far);
        let lane = WAY_WIDE * 0.5;
        let tall = head.y + 1.9;

        for box_ in gantry(REACHES, far) {
            if box_.min.y > tall {
                continue;
            }

            assert!(
                box_.min.z > head.z + lane || box_.max.z < head.z - lane,
                "{:?} of the crane stands in the lane, which runs {} to {} \
                 across and is walked up to a height of {}",
                box_,
                head.z - lane,
                head.z + lane,
                tall
            );
        }
    }

    /// Spec 0313: and you can still walk up to the parapet past it.
    ///
    /// **The lane and not the landing.** The gantry straddles wider than
    /// the deck on purpose, so the way you arrive is between its posts;
    /// this is the test that says so, and it is the one that fails the day
    /// somebody narrows the straddle to make the crane look better.
    #[test]
    fn the_way_up_the_landing_is_clear_of_the_work() {
        let trail = built(2);
        let far = reach(&trail);
        let head = head(REACHES, far);
        let lane = WAY_WIDE * 0.5;
        let stacked = unlaid(REACHES, far, &trail);
        let standing = gantry(REACHES, far)
            .into_iter()
            .filter(|box_| box_.min.y < head.y + crate::walk::CLIMBS)
            .chain(stacked.iter().map(Waiting::whole));

        for box_ in standing {
            assert!(
                box_.min.z > head.z + lane || box_.max.z < head.z - lane,
                "{:?} of the work is in the {} of lane you walk up, which \
                 runs {} to {} across",
                box_,
                WAY_WIDE,
                head.z - lane,
                head.z + lane
            );
        }
    }

    /// Spec 0117: the bank runs exactly the stretch you cannot pass.
    ///
    /// **Both ends matter.** Short of the clearance it has to be there, or
    /// the wall is back. Past it the bank has to stop, or you can no longer
    /// walk under a bridge that is plainly high enough to walk under.
    #[test]
    fn the_bank_runs_out_where_the_deck_clears_your_head() {
        let banked = abutment(REACHES, 1.0);

        assert!(!banked.is_empty(), "nothing is banked at all");

        let foot = foot(REACHES);
        let ends = banked
            .iter()
            .map(|box_| box_.min.x)
            .fold(f32::MAX, f32::min);
        let along = (foot.x - ends) / RUN;

        assert!(
            high(along, 1.0) <= BANK_CLEAR + 1e-3,
            "the bank runs to {} up, past the {} it is for",
            high(along, 1.0),
            BANK_CLEAR
        );
        assert!(
            high(along, 1.0) > BANK_CLEAR - 0.5,
            "the bank gives up at {} up and leaves a wall to {}",
            high(along, 1.0),
            BANK_CLEAR
        );
    }

    /// Spec 0117, and Jake on 2026-11-18: the ramp doesn't make sense.
    ///
    /// **Because it began in the middle of a field.** The bank started
    /// where the deck's underside leaves the ground, six and a half
    /// metres in, so the first stretch of the ramp was a thin slab lying
    /// on grass with nothing to say a bridge began there. The gravel runs
    /// the whole way now and a little past the foot.
    ///
    /// The depths here are written out and not read off `BANK_LEAST` and
    /// `BANK_APRON`: a test that reads the constant agrees with the code
    /// whatever the constant says, which is how the first go at
    /// `the_bank_is_narrower_...` came to prove nothing.
    #[test]
    fn the_gravel_runs_to_the_foot_and_past_it() {
        let (begins, _) = bank_runs(1.0);

        assert!(
            begins < 0.0,
            "the gravel starts {} along, which is not in front of the foot",
            begins
        );

        assert!(
            bank_high(-1.0 / RUN, 1.0) > 0.03,
            "the bed is {} deep a metre in front of the foot",
            bank_high(-1.0 / RUN, 1.0)
        );

        let half = WIDE * 0.5;

        for step in 0..=200 {
            // only the stretch the bank used to skip: from the foot to
            // where the deck's underside leaves the ground. In front of
            // the foot it is thinning away, per `BANK_EDGE`, so the depth
            // there is asked for once above rather than all along.
            let along = along_at(DEEP, 1.0) * step as f32 / 200.0;

            assert!(
                bank_high(along, 1.0) >= 0.04,
                "the gravel is {} deep a share {} along",
                bank_high(along, 1.0),
                along
            );
            assert!(
                bank_spread(along, 1.0) >= 0.25,
                "the gravel reaches {} past the deck a share {} along",
                bank_spread(along, 1.0),
                along
            );
            // and it is a bed on the ground, not a lip standing off it
            assert!(
                bank_at(along, half + bank_spread(along, 1.0), 1.0) <= 1e-3,
                "the gravel's toe stands {} proud of the field",
                bank_at(along, half + bank_spread(along, 1.0), 1.0)
            );
            // **and nowhere under the field.** Where the bed's middle
            // sank below the ground there was no deck over it yet, so
            // what showed through was the field's own grass in a lane
            // between two strips of gravel.
            for across in 0..=12 {
                let out = half * across as f32 / 12.0;

                assert!(
                    bank_at(along, out, 1.0) > 1e-3,
                    "the bed is {} at {} out a share {} along, under the field",
                    bank_at(along, out, 1.0),
                    out,
                    along
                );
            }
        }
    }

    /// And none of it stands in the deck, nor in the deck's own plane.
    ///
    /// **A clearance written out rather than read off `BANK_SHY`.** The
    /// bank's top was `high(along) - DEEP` exactly, which is the soffit's
    /// plane to the millimetre, and it drew as grey bars sliding across
    /// the rainbow as you walked. A test that reads the same constant the
    /// code does agrees with the code whatever the constant says, so the
    /// number here is the margin the fault needs, not the margin the
    /// building happens to use.
    const CLEARS_THE_SOFFIT: f32 = 0.02;

    ///
    /// Asked from where the deck's underside stands clear of the field by
    /// `BANK_ONTO`. Below that the bed is lying on the ground rather than
    /// hanging under the deck, and it crosses the soffit's line once on
    /// its way down. A crossing is a line and draws clean; what speckles
    /// is two faces sharing a plane over an area, which is what this
    /// holds everywhere the two actually run together.
    #[test]
    fn the_bank_is_not_in_the_decks_own_plane() {
        let (_, ends) = bank_runs(1.0);
        let begins = along_at(DEEP + BANK_ONTO + 0.05, 1.0);

        for step in 0..=400 {
            let along = begins + (ends - begins) * step as f32 / 400.0;
            let soffit = high(along, 1.0) - DEEP;
            let bank = bank_at(along, 0.0, 1.0);

            assert!(
                bank <= soffit - CLEARS_THE_SOFFIT,
                "the bank's top is {} a share {} along and the soffit is {}",
                bank,
                along,
                soffit
            );
        }
    }

    /// And none of the boxes that stop you stand in it either.
    #[test]
    fn the_bank_stops_under_the_deck() {
        let foot = foot(REACHES);

        for box_ in abutment(REACHES, 1.0) {
            let along = (foot.x - box_.max.x) / RUN;
            let deck = foot.y + high(along, 1.0);

            assert!(
                box_.max.y <= deck - DEEP - CLEARS_THE_SOFFIT,
                "the bank reaches {} and the deck's underside is {}",
                box_.max.y,
                deck - DEEP
            );
        }
    }

    /// And nothing stops you where there is nothing to see stopping you.
    ///
    /// **The fault this building has been caught by three times**, under
    /// three names: a face at the walking surface, an unseen ledge, a
    /// slab you cannot step over or duck under. The bank's whole claim in
    /// spec 0117 is that what stops you is a bank you can see, and the
    /// first build broke it by pushing one full height box a step: two
    /// metres of wall standing where the drawing is an inch of gravel.
    ///
    /// Read against `bank_at`, which the surface itself is drawn from, so
    /// this is the drawing and not a second copy of its arithmetic. The
    /// surface also carries up to `0.05` of roughness either way, which is
    /// below the allowance here and is not a wall at any height.
    #[test]
    fn nothing_stops_you_higher_than_the_bank_is_drawn() {
        let foot = foot(REACHES);
        let banked = abutment(REACHES, 1.0);

        assert!(!banked.is_empty(), "nothing is banked at all");

        for box_ in &banked {
            let outer = (box_.max.z - foot.z).max(foot.z - box_.min.z);
            let stands = box_.max.y - foot.y;

            // at both ends of the box and across it, since the surface
            // falls as well as rises over the stretch one box covers
            for end in 0..=4 {
                let span = (box_.max.x - box_.min.x) * end as f32 / 4.0;
                let along = (foot.x - box_.max.x + span) / RUN;
                let drawn = bank_at(along, outer, 1.0);

                assert!(
                    stands <= drawn + 0.06,
                    "a box stands {} at {} out, where the bank is drawn {} \
                     high a share {} along",
                    stands,
                    outer,
                    drawn,
                    along
                );
            }
        }
    }

    /// Spec 0054: the kerb is a solid bar, and both of them face outward.
    ///
    /// **The one a picture could not catch.** It had three of its four
    /// corners from the day it was built, because `surface` samples `v` at
    /// nought, a third, two thirds and one and the cut between the corners
    /// was at 0.34: the third landed back in the first corner, so the outer
    /// foot was drawn twice and the inner top never. Every reference of the
    /// bridge passed through it, and so did two goes at making the thing
    /// thicker, because a wedge scaled up is still a wedge.
    ///
    /// **And the second one a picture could only name.** Jake,
    /// 2026-11-28: the railings look hollow. Four corners it had by then,
    /// and all four shared between two faces, so `compute_normals` gave
    /// every vertex on the bar the average of the two and not the normal of
    /// either: the top shaded as though it faced under the horizon and both
    /// sides wound inward. So the normals are tested, and not just the
    /// corners, which is the difference between a bar and a picture of one.
    #[test]
    fn the_kerb_is_a_solid_bar_and_not_a_shell() {
        for side in [-1.0f32, 1.0] {
            let mesh = kerb_mesh(REACHES, side, 1.0);
            let foot = foot(REACHES);
            let middle = foot.z + side * (WIDE * 0.5 - KERB_THICK * 0.5);
            let outer = middle + side * (KERB_THICK * 0.5 + KERB_PROUD);
            let inner = middle - side * KERB_THICK * 0.5;
            let near = |a: f32, b: f32| (a - b).abs() <= CUT_SLACK;
            // **Looked for where the bar is a bar**, and not at the foot,
            // which is where this stood until 2026-12-15. [`kerb_up`] runs
            // the rail out to nothing over the first forty metres, so down
            // there the top corner and the deck's own surface are the same
            // point and a test asking for four distinct corners is asking
            // about a place that has two. Every vertex is read at its own
            // station, since the two that matter both move with the climb,
            // and only the ones standing on full-height bar are counted:
            // a rail flattened everywhere would otherwise answer this with
            // its top sitting on the road.
            let has = |y: fn(f32) -> f32, z: f32| {
                mesh.vertices.iter().any(|one| {
                    let (cut, _) = as_cut(one);
                    let along = ((foot.x - cut.x) / RUN).clamp(0.0, 1.0);

                    kerb_up(along, 1.0) > KERB_UP * 0.99
                        && near(cut.y, high(along, 1.0) + y(along))
                        && near(cut.z, z)
                })
            };

            for (name, y, z) in [
                (
                    "outer foot",
                    (|a| -kerb_skirt(a, 1.0)) as fn(f32) -> f32,
                    outer,
                ),
                ("outer top", (|a| kerb_up(a, 1.0)) as fn(f32) -> f32, outer),
                ("inner top", (|a| kerb_up(a, 1.0)) as fn(f32) -> f32, inner),
                (
                    "inner foot",
                    (|a| -kerb_skirt(a, 1.0)) as fn(f32) -> f32,
                    inner,
                ),
            ] {
                assert!(
                    has(y, z),
                    "the kerb at side {} has no {}, at z {}",
                    side,
                    name,
                    z
                );
            }

            // **Proud of the deck on the side it is on**, which is the half
            // the sign used to be missing from.
            assert!(
                (outer - foot.z).abs() > WIDE * 0.5,
                "the kerb at side {} stands {} from the middle, inside the deck's {}",
                side,
                outer - foot.z,
                WIDE * 0.5
            );

            let middle_of_the_run = foot.x - RUN * 0.5;
            let mut ends = 0;

            for one in &mesh.vertices {
                let (cut, normal) = as_cut(one);
                // **Asked in the deck's frame and not the world's**, per
                // spec 0296. A kerb is cut square to the deck it stands
                // on, so its ends look along the climb and its top looks
                // out of it, and neither of those is an axis once the
                // climb is steep: while the deck went up fifteen hundred
                // over a run of a hundred, four vertices a side came out
                // 0.89 of x and 0.45 of y, which is neither the 0.9 this
                // read as along nor the 0.5 it read as up. At the arc it
                // is now the steepest pitch is one in one and nothing on
                // the bar misses an axis, so this is kept for following
                // the deck rather than for what it catches: the axes
                // agree again, and they agree by accident.
                let share = (foot.x - cut.x) / RUN;
                let rise = pitch(share.clamp(0.0, 1.0), 1.0);
                let climbing = glam::vec2(-1.0, rise).normalize();
                let out_of_it = glam::vec2(rise, 1.0).normalize();
                let flat = glam::vec2(normal.x, normal.y);

                let across = normal.z.abs() > 0.9;
                let along = flat.dot(climbing).abs() > 0.9;
                let up_or_down = flat.dot(out_of_it);

                assert!(
                    across || along || up_or_down.abs() > 0.5,
                    "a kerb vertex at side {} faces {:?}, which is none of out across the road, along it, up or down",
                    side,
                    normal
                );

                // **And what faces down is the skirt's own foot**, the
                // face that closes the bar where it hangs under the deck.
                if up_or_down < -0.5 {
                    let along = (foot.x - cut.x) / RUN;

                    assert!(
                        (cut.y - (high(along, 1.0) - kerb_skirt(along, 1.0))).abs() < CUT_SLACK,
                        "a kerb face at side {} looks down from {:?}, which is not its foot at {}",
                        side,
                        cut,
                        high(along, 1.0) - kerb_skirt(along, 1.0)
                    );
                }

                if across {
                    let out = near(cut.z, outer);
                    let want = if out { side } else { -side };

                    assert!(
                        normal.z * want > 0.0,
                        "the kerb's {} face at side {} faces {:?}, which is into the bar",
                        if out { "outer" } else { "inner" },
                        side,
                        normal
                    );
                }

                if along {
                    ends += 1;

                    assert!(
                        normal.x * (cut.x - middle_of_the_run) > 0.0,
                        "a kerb end at side {} faces {:?}, which is back into the bar",
                        side,
                        normal
                    );
                }
            }

            // **And the skirt hangs under the deck's own underside, the
            // whole way up.** This is the leak: the deck's cross-section
            // stands square to its slope, so a slab `DEEP` along its own
            // normal is thicker than that straight down, and a skirt
            // stopping short of it leaves the deck's side face on show
            // below the bar, mapped at the end of the rainbow.
            //
            // **`DEEP * sec` and not `DEEP / sec`**, which is how this
            // went green over a leak for a fortnight. Divided, what it
            // asked for shrank as the deck got steeper, which is the
            // wrong way round and is slacker than the truth everywhere
            // but level. The deck's own underside point is `DEEP * cos`
            // below and `DEEP * sin` further along, and carrying that
            // shift back to this station is what turns the cosine into a
            // secant: `high(a) - DEEP*cos` at `a + DEEP*sin` is
            // `high(a) - DEEP/cos` here.
            //
            // Measured against the sweep itself rather than against the
            // formula alone, so that a kerb built from some other number
            // than `kerb_skirt` still has to clear the deck.
            for one in &mesh.vertices {
                let (cut, _) = as_cut(one);
                let along = ((foot.x - cut.x) / RUN).clamp(0.0, 1.0);

                // the bar is swept with one step across each face, so
                // every vertex of it is either the top or the skirt's
                // foot, and this is the second kind. **Told apart by
                // being the top and not by being above the deck**, which
                // was the same thing only while the rail had a height
                // everywhere: over the first forty metres [`kerb_up`]
                // runs out to nothing, and down there a top corner sits
                // on the deck's own surface and lands a rounding either
                // side of it.
                if near(cut.y, high(along, 1.0) + kerb_up(along, 1.0)) {
                    continue;
                }

                let soffit = high(along, 1.0) - DEEP * (1.0 + pitch(along, 1.0).powi(2)).sqrt();

                assert!(
                    cut.y <= soffit,
                    "the skirt reaches {} at {} along and the deck's underside is {}",
                    cut.y,
                    along,
                    soffit
                );
            }

            // **Both ends, and only the ends.** Two quads of four corners.
            assert_eq!(
                ends, 8,
                "the kerb at side {} has {} vertices facing along the road, not the eight of two caps",
                side, ends
            );
        }
    }

    /// Spec 0118: the spans are counted, which wants edges.
    ///
    /// **The gradient nobody asked for.** The spec said whole slots and
    /// never a gradient, and one sweep with the slot written into each
    /// vertex is not that: the quad between the last vertex of one span
    /// and the first of the next has its `u` running from one slot's
    /// middle to the other's, which walks the strip through whatever lies
    /// between. Two metres of fade at every boundary, five times up the
    /// climb, is what "orange to blue and back" was looking at.
    #[test]
    fn the_spans_are_counted_and_not_blended() {
        let mesh = kerb_mesh(REACHES, 1.0, 1.0);
        let foot = foot(REACHES);

        for triangle in mesh.indices.chunks(3) {
            let slots: Vec<f32> = triangle
                .iter()
                .map(|n| mesh.vertices[*n as usize].uv[0])
                .collect();

            assert!(
                slots.iter().all(|one| (one - slots[0]).abs() < 1e-6),
                "a kerb triangle runs from slot {} to slot {}",
                slots[0],
                slots[2]
            );
        }

        // and a joint wearing the bar's own slot stands at every boundary
        // between one span and the next
        for boundary in 1..SPANS {
            let at = boundary as f32 / SPANS as f32;
            let joint: Vec<f32> = mesh
                .vertices
                .iter()
                .filter(|one| (one.uv[0] - slot_at(0)).abs() < 1e-6)
                .map(|one| (foot.x - as_cut(one).0.x) / RUN)
                .filter(|along| (along - at).abs() <= JOINT / RUN)
                .collect();
            let (from, to) = joint.iter().fold((f32::MAX, f32::MIN), |(from, to), one| {
                (from.min(*one), to.max(*one))
            });

            assert!(
                !joint.is_empty() && ((to - from) * RUN - JOINT).abs() < 0.05,
                "the joint {} of the way up is {} wide, not {}",
                at,
                (to - from) * RUN,
                JOINT
            );
        }
    }

    /// Spec 0117, and Jake twice, in opposite directions.
    ///
    /// **Wide** is 2026-11-28: make the rock bed much wider so it's more
    /// obvious the rainbow starts on a pile of stone. It held the opposite
    /// bound until then, from 2026-11-18, when the bank was a bed of
    /// chippings down either side of the deck and he read it off the
    /// picture as a gravel road. What changed between the two is what the
    /// bed is for: it was a verge, and it is the thing the road comes out
    /// of. The far end of that argument is in spec 0054.
    ///
    /// Bounded both ways, because "wider" with no ceiling is a car park.
    ///
    /// **Broken** is the edge not running straight, which both readings
    /// want. Tested as bounds and a spread of values rather than as a
    /// shape, since the thing wanted is an edge with no shape at all.
    #[test]
    fn the_bank_is_wider_than_the_deck_and_its_edge_wanders() {
        let (begins, ends) = bank_runs(1.0);
        let mut least = f32::MAX;
        let mut most = f32::MIN;

        for step in 0..=200 {
            let along = begins + (ends - begins) * step as f32 / 200.0;
            // **Before the wander takes anything off it**, since the rim
            // only ever pulls in. Read as `bank_spread` this passed at the
            // old 1.5 as well: the rim happens to run narrow just where
            // the bank is tallest, so the sampled widest came in under the
            // bar and the test said nothing about the constant at all.
            let spread = BANK_APRON + bank_high(along, 1.0) * BANK_SLOPE;

            assert!(
                spread * 2.0 >= WIDE * 0.8,
                "the bank puts only {} of gravel beside {} of bridge, which \
                 is a verge and not a pile",
                spread * 2.0,
                WIDE
            );

            assert!(
                spread * 2.0 <= WIDE * 2.0,
                "the bank puts {} of gravel beside {} of bridge, which is a \
                 yard it is parked in",
                spread * 2.0,
                WIDE
            );

            assert!(
                bank_spread(along, 1.0) <= spread + 1e-4,
                "the wander puts the edge out to {} past a spread of {}",
                bank_spread(along, 1.0),
                spread
            );

            let rim = bank_rim(along, 1.0);

            assert!(
                (1.0 - BANK_RAGGED - 1e-4..=1.0 + 1e-4).contains(&rim),
                "the edge wanders to {} of its spread",
                rim
            );

            least = least.min(rim);
            most = most.max(rim);
        }

        assert!(
            most - least > BANK_RAGGED * 0.75,
            "the edge only wanders over {} of the {} it is allowed",
            most - least,
            BANK_RAGGED
        );
    }

    /// Spec 0117: each question given puts the end one span further out.
    #[test]
    fn a_question_adds_a_span() {
        let every = Asked::every();
        let mut trail = Trail::new();
        let mut was = reach(&trail);
        let span = 1.0 / (every.len() + 1) as f32;

        for one in every {
            trail.gave(*one);

            // **A question earns a span and does not lay it.** Spec 0314.
            // The deck is what the crane has laid, so answering a room
            // moves nothing until you have gone up to the head of the work
            // and laid it, and this is the test that says which of the two
            // the deck follows.
            assert!(
                (reach(&trail) - was).abs() < 1e-6,
                "a question on its own moved the end by {}",
                reach(&trail) - was
            );

            trail.lay_one();

            let now = reach(&trail);

            assert!(
                (now - was - span).abs() < 1e-6,
                "laying a span moved the end by {} and a span is {}",
                now - was,
                span
            );

            was = now;
        }

        assert!(
            (was - 1.0).abs() < 1e-6,
            "five questions and it ends at {}",
            was
        );
    }

    /// Spec 0119: the ledger says what was done and then what is left.
    ///
    /// **And every station has both lines**, which is checked here rather
    /// than in `says` because a line is nothing without the station it
    /// belongs to. Both matches are exhaustive, so a sixth question stops
    /// this compiling rather than leaving a row blank.
    #[test]
    fn the_stone_says_what_was_done_and_what_is_left() {
        let mut trail = Trail::new();

        assert_eq!(
            ledger(&trail),
            vec![crate::says::still_held(Asked::every()[0])],
            "a stone with nothing answered says something other than the \
             first question"
        );

        for (n, one) in Asked::every().iter().enumerate() {
            trail.gave(*one);

            let said = ledger(&trail);
            let done: Vec<&'static str> = Asked::every()[..=n]
                .iter()
                .map(|one| crate::says::given(*one))
                .collect();

            assert_eq!(
                said[..=n],
                done[..],
                "after {} answers the entries are not the {} rooms that \
                 answered, in the order they did",
                n + 1,
                n + 1
            );

            for (what, line) in Asked::every().iter().zip(&said) {
                assert!(!line.is_empty(), "{:?} has a blank line", what);
            }
        }
    }

    /// The rows of ink in a cut ledger, each as its top and bottom row of
    /// the picture.
    ///
    /// **Read off the picture and not off the arithmetic.** What the
    /// layout is supposed to do is one thing and what `cut_in` draws is
    /// another, and the gap between them is where every fault on this
    /// stone has lived: a line sized by its own width, a block placed by
    /// its top when it is measured from its bottom, a picture squeezed by
    /// the shape of what it is laid on.
    fn inked(cut: &blitzkit::texture::TextureData) -> Vec<(u32, u32)> {
        let (w, h) = (SAID_ACROSS, SAID_DOWN);
        let px = &cut.levels[0].pixels;
        let mut out = Vec::new();
        let mut run: Option<(u32, u32)> = None;

        for y in 0..=h {
            let any = y < h && (0..w).any(|x| px[((y * w + x) * 4 + 3) as usize] > 0);

            match (any, run) {
                (true, None) => run = Some((y, y)),
                (true, Some((a, _))) => run = Some((a, y)),
                (false, Some(was)) => {
                    out.push(was);
                    run = None;
                }
                (false, None) => {}
            }
        }

        out
    }

    /// Spec 0342: every row of the ledger is cut at one size, and every
    /// one of them lands where the layout says it does.
    ///
    /// **Because `cut_in` takes a line down on its own to fit the
    /// face.** Left to itself it cuts a short entry larger than a long
    /// one, and five entries at five sizes is not a ledger. What stops
    /// it now is `wrapped`, which breaks a line that will not fit rather
    /// than letting the whole stone shrink to hold it, and this reads
    /// the picture to check that it did.
    ///
    /// **And the rows are read against the arithmetic rather than
    /// against each other.** The gaps are no longer all one number, an
    /// entry of two rows having a leading inside it and a wider step to
    /// the next entry, so what is checked is the thing the layout
    /// actually promises: row `r` of entry `e` is cut where
    /// `ledger_foot` puts it.
    #[test]
    fn every_row_of_the_ledger_is_cut_at_one_size() {
        let said = ledger(&done());
        let tall = ledger_tall();
        let inked = inked(&said_cut(&said));
        let mut want: Vec<f32> = Vec::new();

        for (entry, line) in said.iter().enumerate() {
            let rows = wrapped(line, tall);
            let from = (SLOT_ROWS as f32 - rows.len() as f32) * 0.5;

            for row in 0..rows.len() {
                let foot = ledger_foot(entry, from + row as f32, tall);

                // the picture's row nought is its top and a foot is
                // measured up from its bottom, so the top of the
                // capitals is this far down
                want.push((1.0 - foot - tall) * SAID_DOWN as f32);
            }
        }

        assert_eq!(
            inked.len(),
            want.len(),
            "the stone cut {} rows of ink and the layout wanted {}",
            inked.len(),
            want.len()
        );

        // **Against the first row and not against the picture's edge.**
        // What is drawn is a letter box with the font's own padding in
        // it, so every row of ink sits a few pixels under the top of
        // the box the layout asked for. That offset is the font's and
        // the same for all of them; the spacing is this layout's.
        let (was, from) = (inked[0].0 as f32, want[0]);

        for (row, ((top, _), at)) in inked.iter().zip(&want).enumerate() {
            assert!(
                ((*top as f32 - was) - (at - from)).abs() <= 2.0,
                "{}",
                format_args!(
                    "row {row} is cut {:.1} pixels under the first and \
                     wanted {:.1}",
                    *top as f32 - was,
                    at - from
                )
            );
        }

        let tall: Vec<u32> = inked.iter().map(|(a, b)| b - a + 1).collect();
        let (least, most) = (
            tall.iter().copied().min().expect("rows"),
            tall.iter().copied().max().expect("rows"),
        );

        // **A descender's worth and not a pixel.** Ink height is the
        // proxy for the size here, and a line with no lowercase
        // descender inks shorter at the same size: Jake's signed copy of
        // 2026-12-18 has one, *You have walked the mirrors to the far
        // end*, which cut 14 where the other four cut 16. What this
        // guards against is `cut_in` sizing each line to fit, which put
        // a short entry half as large again as a long one, and that is
        // nowhere near two pixels.
        assert!(
            most - least <= 3,
            "the rows are cut from {} pixels tall to {}, which is five \
             sizes on one stone",
            least,
            most
        );

        let gaps: Vec<u32> = inked.windows(2).map(|two| two[1].0 - two[0].0).collect();

        assert!(
            gaps.iter().copied().min().expect("gaps") > most,
            "two rows sit {} pixels apart and stand {} tall, so they touch",
            gaps.iter().copied().min().expect("gaps"),
            most
        );
        assert!(
            inked.first().expect("rows").0 > 0 && inked.last().expect("rows").1 < SAID_DOWN - 1,
            "the block runs off the stone, from {} to {} of {}",
            inked.first().expect("rows").0,
            inked.last().expect("rows").1,
            SAID_DOWN
        );
    }

    /// Spec 0342: no line the stone could ever say wants more rows than
    /// an entry has.
    ///
    /// **This is the one that fails when the copy grows.** Spec 0119
    /// sized the writing to the longest line, so a sentence rewritten
    /// longer took every row on the stone down with it and nothing said
    /// so: the cap height went from 2.25 centimetres to 1.33 between
    /// November and December, on copy alone. Now the size is held and
    /// this fails instead, which is a sentence to shorten or a stone to
    /// widen, asked out loud.
    #[test]
    fn no_entry_wants_more_rows_than_its_slot() {
        let tall = ledger_tall();

        for one in Asked::every() {
            for line in [crate::says::given(*one), crate::says::still_held(*one)] {
                let rows = wrapped(line, tall);

                assert!(
                    rows.len() <= SLOT_ROWS,
                    "{}",
                    format_args!(
                        "{:?} wants {} rows of the {SLOT_ROWS} an entry \
                         has, at a cap of {LEDGER_TYPE} m: {line:?}",
                        one,
                        rows.len()
                    )
                );
            }
        }
    }

    /// Spec 0342: a line too wide for the face is broken rather than
    /// shrunk.
    ///
    /// **The negative control for the one above.** `wrapped` could
    /// satisfy it by handing back one row and leaving `cut_in` to take
    /// the line down, which is the fault it was written to end, so this
    /// asks whether every row it hands back actually fits at the size
    /// the stone is cut at.
    #[test]
    fn a_row_of_the_ledger_fits_the_face_as_it_is() {
        let tall = ledger_tall();

        for one in Asked::every() {
            for line in [crate::says::given(*one), crate::says::still_held(*one)] {
                for row in wrapped(line, tall) {
                    assert!(
                        fits_whole(&row, tall),
                        "{}",
                        format_args!("a row is cut down to fit: {row:?}")
                    );
                }
            }
        }
    }

    /// Spec 0342: the writing on the ledger is the size the stone says
    /// it is.
    ///
    /// **Read off the picture, because the arithmetic has been wrong
    /// before.** `LEDGER_TYPE` is a number somebody chose by eye and
    /// this is the check that the letters arrive at it: 2.25
    /// centimetres was measured in November, "about 2.8 once the
    /// markers are struck" was guessed in the same week and wrong by
    /// half a centimetre, and 1.33 is what it had quietly become by
    /// December, on copy alone.
    ///
    /// The tallest row and not the shortest, and a band rather than a
    /// number: what is drawn is the whole letter box and the ink is
    /// whatever of it the line happens to use, so a row with no
    /// descender falls short of its own size without anything being
    /// wrong. What this catches is the type shrinking, which is a
    /// third of it and not a tenth.
    #[test]
    fn the_writing_on_the_ledger_is_the_size_it_says() {
        let rows = inked(&said_cut(&ledger(&done())));
        let most = rows
            .iter()
            .map(|(a, b)| b - a + 1)
            .max()
            .expect("rows of ink");
        let on_the_stone = most as f32 / SAID_DOWN as f32 * SLAB_LONG;

        assert!(
            on_the_stone <= LEDGER_TYPE && on_the_stone > LEDGER_TYPE * 0.8,
            "{}",
            format_args!(
                "the writing stands {on_the_stone:.4} metres on the stone \
                 and the stone is cut at {LEDGER_TYPE}"
            )
        );
    }

    /// Spec 0119: an entry already written does not move.
    ///
    /// **Which is why the rows are laid out for five however many are on
    /// it.** A block centred on what it holds would walk every entry down
    /// the stone each time one was added.
    #[test]
    fn an_entry_already_written_does_not_move() {
        let tall = ledger_tall();
        let top = ledger_foot(0, 0.0, tall);

        for entry in 0..entries() {
            for row in 0..SLOT_ROWS {
                assert!(
                    ledger_foot(entry, row as f32, tall) <= top,
                    "{}",
                    format_args!("row {row} of entry {entry} sits above the first one")
                );
            }
        }

        assert!(
            ledger_foot(0, 0.0, tall) > ledger_foot(0, 1.0, tall),
            "the rows of one entry do not run down the stone"
        );
        assert!(
            ledger_foot(0, (SLOT_ROWS - 1) as f32, tall) > ledger_foot(1, 0.0, tall),
            "the entries do not run down the stone"
        );
        assert!(
            ledger_foot(entries() - 1, (SLOT_ROWS - 1) as f32, tall) > 0.0,
            "the last row's foot is off the bottom of the slab"
        );
        assert!(
            ledger_foot(0, 0.0, tall) + tall < 1.0,
            "the first row runs off the top of the slab"
        );
    }

    /// Spec 0118 and 0119: nothing is held once every one has been given,
    /// and the entries stay.
    #[test]
    fn a_finished_trail_leaves_nothing_held() {
        let said = ledger(&done());

        assert_eq!(
            said.len(),
            Asked::every().len(),
            "a finished trail leaves {} lines on the stone",
            said.len()
        );
        assert!(
            held_line(&done()).is_none(),
            "a finished trail still holds something"
        );
        assert!(
            !said.contains(&crate::says::still_held(Asked::every()[0])),
            "a finished trail still says what it is waiting for"
        );
    }

    /// Spec 0119: the ledger never wants more rows than the slab has.
    ///
    /// A row is filled by a question answered and the last by the one
    /// still held, so four answered is four and one, and five answered is
    /// five and none. It cannot be six.
    #[test]
    fn the_ledger_never_wants_more_rows_than_it_has() {
        let mut trail = Trail::new();

        assert!(
            ledger(&trail).len() <= entries(),
            "an empty trail overflows"
        );

        for one in Asked::every() {
            trail.gave(*one);

            assert!(
                ledger(&trail).len() <= entries(),
                "{} answered wants {} rows and there are {}",
                trail.given().len(),
                ledger(&trail).len(),
                entries()
            );
        }
    }

    /// Spec 0118: every line of the ledger lies on stone you can read.
    ///
    /// **Which is not the whole slab.** The near end of it is inside the
    /// heap it is set into, and the picture is laid corner to corner, so
    /// a block centred on the picture is not centred on what shows: Jake
    /// read it back as space above the text and none below, with the last
    /// line on the edge of the stone. The control is `LEDGER_CLEARS` at
    /// nought, which puts the bottom row within a centimetre of the
    /// gravel.
    #[test]
    fn every_line_of_the_ledger_lies_on_stone_you_can_read() {
        let (at, lean) = slab_at();
        let up = vec3(-lean.sin(), lean.cos(), 0.0) * SLAB_PROUD;
        let tall = ledger_tall();

        for entry in 0..entries() {
            for row in 0..SLOT_ROWS {
                // the foot is a share up from the near end, and the near
                // end is the one in the heap
                let t = 1.0 - ledger_foot(entry, row as f32, tall);
                let along = (t - 0.5) * SLAB_LONG;
                let (x, high) = (at.x + along * lean.cos(), at.y + up.y + along * lean.sin());
                let heap = mound_high(x / RUBBLE_OUT);

                assert!(
                    high > heap,
                    "{}",
                    format_args!(
                        "row {row} of entry {entry} sits {:.3} m into the \
                         heap, its foot being {:.3} of the way along the slab",
                        heap - high,
                        t
                    )
                );
            }
        }

        // and the block is centred on what shows rather than on the
        // picture, which is the fault itself: with the old arithmetic the
        // gap below came out a fifth of the gap above
        let shows = ledger_shows();
        let over = 1.0 - (ledger_foot(0, 0.0, tall) + tall);
        let under = ledger_foot(entries() - 1, (SLOT_ROWS - 1) as f32, tall) - (1.0 - shows);

        assert!(
            (over - under).abs() < shows * 0.1,
            "{}",
            format_args!(
                "the ledger has {over:.3} of the slab over it and {under:.3} \
                 under it, of the {shows:.3} that shows"
            )
        );
    }

    /// Spec 0342: the ledger lies within the bank it is set into.
    ///
    /// **Because a slab wider than its footing is a board on the
    /// grass.** Spec 0119 widened this stone to 2.1 metres on
    /// arithmetic that said a bank of `RUBBLE_OUT` would take it, and
    /// the first picture said otherwise: a mound falls away from its
    /// middle, so what the rim can hold is not what the slope can
    /// carry, and the slab stood out past the rubble on both sides.
    /// The number went back and nothing was written down that would
    /// catch the next try.
    ///
    /// Against the rim at its narrowest rather than its nominal reach,
    /// the edge of the bank wandering in by `RUBBLE_RAGGED`.
    #[test]
    fn the_ledger_lies_within_the_bank() {
        let (at, lean) = slab_at();
        let rim = RUBBLE_OUT * (1.0 - RUBBLE_RAGGED);

        for along in [-0.5f32, 0.5] {
            for across in [-0.5f32, 0.5] {
                let x = at.x + along * SLAB_LONG * lean.cos();
                let z = across * SLAB_WIDE;
                let out = (x * x + z * z).sqrt();

                assert!(
                    out < rim,
                    "{}",
                    format_args!(
                        "a corner of the ledger is {out:.2} m out and the \
                         bank is {rim:.2} m at its narrowest"
                    )
                );
            }
        }
    }

    /// Spec 0119: the ledger's picture is the slab's own shape.
    ///
    /// **Because `said_mesh` lays it on corner to corner.** A picture of
    /// another aspect stretches every letter, which is the thing
    /// `cut_in`'s `stretch` exists to undo on the panel above and which
    /// this avoids by matching.
    #[test]
    fn the_ledgers_picture_is_the_slabs_own_shape() {
        let picture = SAID_ACROSS as f32 / SAID_DOWN as f32;
        let slab = SLAB_WIDE / SLAB_LONG;

        assert!(
            (picture / slab - 1.0).abs() < 0.01,
            "the picture is {:.3} wide to tall and the slab {:.3}",
            picture,
            slab
        );
    }

    /// Spec 0119: a span is laid rather than switched on.
    ///
    /// **One frame is the control.** What this replaced was a step
    /// function, so a test that only checked the end arrives would have
    /// passed against the code that had the fault.
    #[test]
    fn a_span_takes_time_to_arrive() {
        let every = Asked::every();
        let span = 1.0 / (every.len() + 1) as f32;
        let mut trail = Trail::new();
        let was = reach(&trail);

        // **Given and then laid.** Spec 0314 put the crane between the
        // two: a question earns a span and the span stands when you have
        // gone up and laid it, so `reach` does not move on `gave` alone.
        trail.gave(every[0]);
        trail.lay_one();

        let owed = reach(&trail);
        let dt = 1.0 / 60.0;

        assert!(
            winding(was, owed, 0.0, dt).0 < owed - span * 0.5,
            "one frame of sixty got more than half the span in"
        );

        let mut drawn = was;
        let mut pace = 0.0;
        let mut frames = 0;

        while drawn < owed && frames < 60 * 60 {
            (drawn, pace) = winding(drawn, owed, pace, dt);
            frames += 1;
        }

        let took = frames as f32 * dt;

        // **Within a tenth of a second and not within two frames**, since
        // spec 0352. The pace ramps up over half of [`RAMPS`] and the
        // brake gives the same back, and neither lands on a frame
        // boundary: a span measures 5.95 seconds against the six the
        // arithmetic asks for, which is one per cent and not a span that
        // arrives late.
        assert!(
            (took - WINDS).abs() < 0.1,
            "a span took {}s and `WINDS` is {}",
            took,
            WINDS
        );
        assert_eq!(
            drawn, owed,
            "it stopped near what was owed rather than on it, which is              what keeps a finished bridge's landing from being kept out              by a millionth"
        );
    }

    /// Every frame of one span going out, as how far the deck moved in
    /// each.
    fn a_span_frame_by_frame(from: f32, owed: f32) -> Vec<f32> {
        let dt = 1.0 / 60.0;
        let mut drawn = from;
        let mut pace = 0.0;
        let mut steps = Vec::new();

        while drawn < owed && steps.len() < 60 * 60 {
            let was = drawn;

            (drawn, pace) = winding(drawn, owed, pace, dt);
            steps.push(drawn - was);
        }

        steps
    }

    /// Spec 0352: a span sets off and comes to rest rather than jumping.
    ///
    /// **Because you are standing on it.** Spec 0315 carries a body on
    /// the landing with the head of the work, so the pace the deck winds
    /// at is the pace you are thrown about at: measured off Jake's own
    /// run, a press took him from a standstill to 84 metres a second
    /// between one frame and the next and stopped him dead six seconds
    /// later.
    ///
    /// A twentieth of the biggest step, which the ramp beats by three
    /// times over: the first frame is a sixtieth of it and no frame
    /// changes the step by more than a sixtieth either.
    #[test]
    fn a_span_sets_off_and_comes_to_rest() {
        let span = 1.0 / (Asked::every().len() + 1) as f32;
        let steps = a_span_frame_by_frame(span, span * 2.0);
        let most = steps.iter().copied().fold(0.0f32, f32::max);
        let first = steps[0];
        let last = *steps.last().expect("nothing wound out at all");
        let jolt = steps
            .windows(2)
            .map(|two| (two[1] - two[0]).abs())
            .fold(0.0f32, f32::max);

        assert!(
            first < most * 0.05,
            "the first frame of a press moved {:.1} per cent of the \
             biggest frame",
            first / most * 100.0
        );
        assert!(
            last < most * 0.05,
            "the last frame moved {:.1} per cent of the biggest",
            last / most * 100.0
        );
        assert!(
            jolt < most * 0.05,
            "one frame changed the step by {:.1} per cent of the biggest",
            jolt / most * 100.0
        );
    }

    /// Spec 0352: and a press while one is already going out is the same
    /// journey gone longer, not a stop and a start.
    #[test]
    fn a_press_while_a_span_is_going_out_does_not_slow_the_ride() {
        let span = 1.0 / (Asked::every().len() + 1) as f32;
        let cruise = span / (WINDS - RAMPS);
        let dt = 1.0 / 60.0;
        let mut drawn = span;
        let mut pace = 0.0;

        // half way out, which is well past the ramp
        while drawn < span * 1.5 {
            (drawn, pace) = winding(drawn, span * 2.0, pace, dt);
        }

        assert!(
            (pace - cruise).abs() < cruise * 0.01,
            "half way out it is winding at {:.4} and the pace is {:.4}",
            pace,
            cruise
        );

        // and the crane is worked again, which it can be, since the
        // landing carries you along with it
        let owed = span * 3.0;
        let mut least = f32::MAX;

        while drawn < owed - span * 0.5 {
            (drawn, pace) = winding(drawn, owed, pace, dt);
            least = least.min(pace);
        }

        assert!(
            least > cruise * 0.99,
            "the join dropped the ride to {:.1} per cent of its pace",
            least / cruise * 100.0
        );
    }

    /// Spec 0119: there is a note for every span the deck grows in.
    ///
    /// **The one number this building writes down twice.** The notes are a
    /// list of ratios and nothing can derive them, so a sixth question
    /// would leave the sixth span silent and nothing else would say so.
    #[test]
    fn there_is_a_note_for_every_span() {
        assert_eq!(
            crate::noise::STEPS.len(),
            Asked::every().len(),
            "there are {} notes and {} questions",
            crate::noise::STEPS.len(),
            Asked::every().len()
        );
    }

    /// Spec 0117: what holds you up stops where what is drawn stops.
    ///
    /// **Both ways round.** Deck past the treads is a step into the air on
    /// something you can see; treads past the deck is standing on nothing.
    #[test]
    fn you_cannot_walk_past_the_end() {
        for trail in [Trail::new(), nearly(), done()] {
            let far = reach(&trail);
            let foot = foot(REACHES);
            let ends = foot.x - far * RUN;
            let drawn = stations(REACHES, far);
            let stood = treads(REACHES, far);

            let past = drawn.iter().map(|at| at.x).fold(f32::MAX, f32::min);
            let held = stood.iter().map(|box_| box_.min.x).fold(f32::MAX, f32::min);

            assert!(
                (past - ends).abs() < 1e-3,
                "the deck ends at {} and the reach is {}",
                past,
                ends
            );
            assert!(
                (held - ends).abs() < TREAD,
                "what holds you up ends at {} and the deck at {}",
                held,
                ends
            );
        }
    }

    /// And the ride stops there too.
    #[test]
    fn nothing_rides_you_past_the_end() {
        let foot = foot(REACHES);
        let up = vec3(-1.0, 0.0, 0.0);

        for trail in [Trail::new(), nearly()] {
            let far = reach(&trail);
            let beyond = far + (1.0 - far) * 0.5;
            let at = vec3(foot.x - beyond * RUN, high(beyond, 1.0), foot.z);

            assert!(
                ride(REACHES, at, up, 1.0 / 60.0, far).is_none(),
                "it carried at {} of the run with {} built",
                beyond,
                far
            );
        }
    }

    /// And it holds you there rather than letting go of you there.
    ///
    /// Spec 0117 as amended 2026-12-19: the ride sets you down on the
    /// landing at the head of the work, at every reach and not only at the
    /// last.
    ///
    /// **Driven through the round trip the game drives it through.** Spec
    /// 0136: `main` hands `ride` a flattened position and places the answer
    /// back on the globe, so the frames are joined by `placed` and
    /// `flattened` and the deck is only ever read through both. A test that
    /// rides in the flat frame alone is exact, holds for ever, and says
    /// nothing about the one thing that went wrong, which is that the trip
    /// reads back a sixth of a millionth of the run past the clamp.
    ///
    /// **Every reach and not two of them.** The round trip's error is a
    /// property of the numbers, so where it lands is a different question
    /// at each of the six places the deck can stop. The fault it was
    /// written for was a fall of nine hundred and seventy six metres off a
    /// deck cut at half its run, which went green at a reach of a sixth
    /// and red at a half.
    ///
    /// Five times `RIDE_TAKES` at full push, so it reaches the head
    /// whatever the reach and hands over there.
    ///
    /// **Taken off the constant and not written out.** This said thirty,
    /// which was five times six, and spec 0310 made it ten: the window
    /// stayed at thirty while the ride itself grew, and the loop ran out
    /// nine centimetres under the head of a deck laid to a third.
    #[test]
    fn the_ride_sets_you_down_on_the_landing_at_the_head() {
        let mut trail = Trail::new();
        let mut stops = vec![reach(&trail)];

        for one in Asked::every() {
            trail.gave(*one);
            stops.push(reach(&trail));
        }

        for far in stops {
            let dt = 1.0 / 60.0;
            let mut at = crate::world::placed(deck_at(REACHES, 0.5, far));
            let mut handed = None;

            for _ in 0..(RIDE_TAKES * 5.0 / dt) as u32 {
                let flat = crate::world::flattened(at);

                match ride(REACHES, flat, vec3(-1.0, 0.0, 0.0), dt, far) {
                    Some(went) => at = crate::world::placed(went),
                    None => {
                        handed = Some(flat);
                        break;
                    }
                }
            }

            let head = head(REACHES, far);
            let flat = handed.unwrap_or_else(|| {
                panic!(
                    "{:.0} seconds at full push up a deck reaching {} never                      reached its head at {:?}",
                    RIDE_TAKES * 5.0,
                    far,
                    head
                )
            });

            // it let go at the head and nowhere short of it
            assert!(
                (flat.x - head.x).abs() < 0.05 && (flat.y - head.y).abs() < 0.05,
                "the ride let go at {:?} of a deck whose head is {:?}, a reach of {}",
                flat,
                head,
                far
            );

            // and the landing's slab is under its feet, which is what
            // takes you now that nothing holds you short of the end
            let slab = landing(REACHES, far)[0];

            assert!(
                (slab.max.y - head.y).abs() < 1e-4,
                "the landing's top is {:.3} and the head is {:.3}, a reach of {}",
                slab.max.y,
                head.y,
                far
            );
            assert!(
                (slab.min.x..=slab.max.x).contains(&flat.x)
                    && (slab.min.z..=slab.max.z).contains(&flat.z),
                "it was set down at {:?}, off a slab from {:?} to {:?}",
                flat,
                slab.min,
                slab.max
            );
        }
    }

    /// Spec 0117: only the far end moves, so the foot never shifts.
    #[test]
    fn it_grows_from_the_far_end() {
        let foot = foot(REACHES);
        let mut trail = Trail::new();
        let mut was: Option<f32> = None;

        for one in Asked::every()
            .iter()
            .chain(std::iter::once(&Asked::every()[0]))
        {
            let near = treads(REACHES, reach(&trail))
                .iter()
                .map(|box_| box_.max.x)
                .fold(f32::MIN, f32::max);

            assert!(
                (near - foot.x).abs() < TREAD,
                "the foot is at {} and the bridge starts at {}",
                foot.x,
                near
            );

            if let Some(was) = was {
                assert!((was - near).abs() < 1e-4, "the foot moved");
            }

            was = Some(near);
            trail.gave(*one);
        }
    }

    /// **A sum, and it cannot tell you a term is empty.** This went green
    /// through the whole of the day `abutment` returned nothing at all,
    /// because the abutment was not one of the terms: a count that adds up
    /// the same calls `solid` makes says only that nothing is lost or
    /// counted twice on the way. What catches an empty one is a test that
    /// asks for a box and looks at it, which is what
    /// `the_bank_runs_out_where_the_deck_clears_your_head` and
    /// `nothing_stops_you_higher_than_the_bank_is_drawn` do.
    #[test]
    fn it_is_there_once_every_room_has_answered() {
        assert!(whole(&done()));
        assert_eq!(
            solid(REACHES, reach(&done()), &done()).len(),
            (RUN / TREAD).ceil() as usize
                + kerbs(REACHES, 1.0).len()
                + abutment(REACHES, 1.0).len()
                + landing(REACHES, reach(&done())).len()
                + station_solid(REACHES, reach(&done())).len()
                + piers(REACHES, reach(&done())).len()
                + runestone(REACHES, &done()).iter().count()
        );
    }

    /// Jake, twice: it reads as a slab with no reason to be standing, and
    /// then that it is still a thin slab. The answer both times was mass
    /// low down, so this holds the profile's shape rather than a number.
    #[test]
    fn the_stone_is_heaviest_where_it_leaves_the_ground() {
        let grass = RUNE_SUNK / RUNE_TALL;
        let (foot, _) = half_at(grass);
        let (shoulder, _) = half_at(0.78);

        assert!(
            foot > shoulder * 1.4,
            "{:.3} through at the grass line against {:.3} at the shoulder",
            foot,
            shoulder
        );

        // and it only ever loses width going up from there: a bulge
        // anywhere above the grass is a stone balanced on a waist
        let mut last = f32::INFINITY;

        for step in 0..=60 {
            let v = grass + (0.92 - grass) * step as f32 / 60.0;
            let (now, _) = half_at(v);

            assert!(now <= last + 1e-4, "it widens again at {:.3}", v);
            last = now;
        }

        // and it is a slab and not a post: wider across the face than it
        // is through, all the way up
        for step in 0..=20 {
            let v = grass + (0.92 - grass) * step as f32 / 20.0;
            let (through, across) = half_at(v);

            assert!(across > through * 1.15, "it is square at {:.3}", v);
        }
    }

    /// The carved panel keeps one width down a stone that does not, which
    /// is what stops the name reading as if seen from below.
    #[test]
    fn the_carved_panel_is_one_width_all_the_way_down() {
        let (mut least, mut most) = (f32::INFINITY, 0.0f32);

        for step in 0..=40 {
            let v = FACE_FROM + (FACE_TO - FACE_FROM) * step as f32 / 40.0;
            let arc = face_wide(v) * girth(v);

            least = least.min(arc);
            most = most.max(arc);
        }

        assert!(
            most - least < least * 0.01,
            "the band runs {:.4} to {:.4} across the face",
            least,
            most
        );
    }

    /// Jake: the stones around it do not make visual sense unless it was a
    /// gravel or rubble pile it sat on. A pile banks against what it was
    /// heaped against and thins to nothing at its edge; a ring of stones
    /// at one height is the thing he was looking at.
    #[test]
    fn the_rubble_banks_against_the_stone_and_thins_outward() {
        let (at, _) = runestone_at(30.0);
        let heap = rubble(30.0, &done());

        assert_eq!(heap.len(), RUBBLE);

        let reach = |where_: Vec3| {
            ((where_.x - at.x).powi(2) + (where_.z - at.z).powi(2)).sqrt() / RUBBLE_OUT
        };
        let mut near = (0.0f32, 0);
        let mut far = (0.0f32, 0);

        for (where_, size, _) in &heap {
            let top = where_.y + size.y * 0.5;

            if reach(*where_) < 0.5 {
                near = (near.0 + top, near.1 + 1);
            } else {
                far = (far.0 + top, far.1 + 1);
            }
        }

        assert!(
            near.1 > 10 && far.1 > 10,
            "{} in close, {} out",
            near.1,
            far.1
        );

        let (near, far) = (near.0 / near.1 as f32, far.0 / far.1 as f32);

        assert!(
            near > far * 1.8,
            "it stands {:.3} in close and {:.3} at the rim",
            near,
            far
        );
    }

    /// The bank and the pieces lying on it have to agree about where the
    /// edge is. They did not: the pieces read the rim at the opposite
    /// direction, so round half the heap they lay out past it.
    #[test]
    fn nothing_lies_off_the_edge_of_the_bank() {
        let (at, _) = runestone_at(30.0);

        for (where_, size, _) in rubble(30.0, &done()) {
            let off = ((where_.x - at.x).powi(2) + (where_.z - at.z).powi(2)).sqrt();
            let round = (where_.z - at.z).atan2(where_.x - at.x);
            let rim = RUBBLE_OUT * mound_rim(round);

            assert!(
                off <= rim + size.x * 0.5,
                "a piece sits {:.3} out where the bank ends at {:.3}",
                off,
                rim
            );
        }
    }

    /// And the bank itself keeps off the ramp, which the pieces alone
    /// cannot say: its edge wanders a fifth further than its nominal
    /// reach, and the clearance was worked out without that.
    #[test]
    fn the_bank_keeps_off_the_bridge() {
        let foot = foot(30.0);
        let (at, _) = runestone_at(30.0);

        for step in 0..360 {
            let round = step as f32 * std::f32::consts::TAU / 360.0;
            let out = RUBBLE_OUT * mound_rim(round);

            assert!(out <= rubble_reaches() + 1e-4, "the rim reaches {:.3}", out);

            let edge = vec3(at.x + round.cos() * out, 0.0, at.z + round.sin() * out);
            let aside = (edge.z - foot.z) - WIDE * 0.5;
            let behind = edge.x - foot.x;

            // how far that is from the deck's own footprint, which is
            // the half strip running out in -x within `WIDE` of the
            // line. **Not `aside > 0 || behind > 0`**, which is only
            // whether it is off the deck: at the offset this had, the
            // bank came within five centimetres of the ramp and that
            // test said nothing.
            let clear = match (aside > 0.0, behind > 0.0) {
                (true, true) => aside.hypot(behind),
                (true, false) => aside,
                (false, true) => behind,
                (false, false) => 0.0,
            };

            assert!(
                clear >= RUBBLE_CLEARS,
                "the bank comes within {:.3} of the ramp at {:.2} radians",
                clear,
                round
            );
        }
    }

    /// And it stops under the runes. A footing lapping the first row is a
    /// name that has to be read round.
    #[test]
    fn no_rubble_laps_the_carved_band() {
        let (at, _) = runestone_at(30.0);
        let band = at.y + (FACE_FROM - 0.5) * RUNE_TALL;

        for (where_, size, _) in rubble(30.0, &done()) {
            let top = where_.y + size.y * 0.5;

            assert!(
                top < band - 0.05,
                "a piece tops out at {:.3}, band at {:.3}",
                top,
                band
            );
        }
    }

    /// None of the heap is solid, so any of it over the ramp is rubble you
    /// walk through. It ran a metre onto the deck when the stone's offset
    /// was its own number rather than the heap's reach.
    #[test]
    fn the_rubble_keeps_off_the_bridge() {
        let foot = foot(30.0);

        for (where_, size, _) in rubble(30.0, &done()) {
            let (wide, deep) = (size.x * 0.5, size.z * 0.5);
            let aside = (where_.z - deep - foot.z) - WIDE * 0.5;
            let behind = (where_.x - wide) - foot.x;

            assert!(
                aside > 0.1 || behind > 0.1,
                "a piece sits {:.3} aside and {:.3} behind the foot",
                aside,
                behind
            );
        }
    }

    /// Where the run levels off, as a share of it.
    ///
    /// **[`LEVELS_AT`] is a share of the warped run and this is a
    /// share of the real one.** They were one number until the heads
    /// were flattened and now they are two, because the warp runs the
    /// share slowly at a head and the last head is where the climb
    /// tops out: the curve is still level from here to Valhalla, just
    /// a little further out along the run than the constant says.
    /// Nothing the game draws asks this, since everything that reads
    /// the curve goes through [`landings`] already and sees the
    /// constant on the right side of it. Only the test below asks,
    /// which is why it lives here.
    fn levels_off() -> f32 {
        unlanded(LEVELS_AT)
    }

    /// Spec 0430: the flattening never moves a head.
    ///
    /// **The whole of why it is a warp and not a brow.** A brow eases
    /// the head itself and so travels with the work, and a travelling
    /// shape puts the deck under you back on the curve as it passes,
    /// which is the fault 0425 exists to stop. This leaves the curve
    /// exactly where it was and changes only the rate it is read at,
    /// and the rate's own wobble has a whole number of turns in the
    /// run, so it is nought at every head. Every head therefore stands
    /// at the height it always did, the finished bridge arrives at
    /// Valhalla where it always did, and nothing can move.
    #[test]
    fn the_flattening_never_moves_a_head() {
        for span in 0..=SPANS {
            let head = span as f32 / SPANS as f32;

            assert!(
                (landings(head) - head).abs() < 1e-6,
                "the run reads {:.7} at span {}'s head, which stands at {:.7}",
                landings(head),
                span,
                head
            );
        }
    }

    /// Spec 0430: and the deck comes into each head flatter for it.
    ///
    /// **Seventy, which the plain curve fails and this passes.** The
    /// arc without the warp comes into the fourth head at 75.2
    /// degrees, which is the ledge Jake stood on; with it the same
    /// head is 64.3. A bound between the two is the only one worth
    /// holding: it catches the warp being taken out or turned down to
    /// nothing, and it does not pin `LEVELS_EACH` to the value it
    /// happens to have.
    #[test]
    fn the_deck_comes_in_flatter_at_every_head() {
        for span in 1..=SPANS {
            let head = span as f32 / SPANS as f32;
            let coming = pitch(head, 1.0).atan().to_degrees();

            assert!(
                coming < 70.0,
                "at {} spans the deck comes into its head at {:.1} degrees",
                span,
                coming
            );
        }
    }

    #[test]
    fn it_rises_out_of_the_field_and_levels_off() {
        assert_eq!(high(0.0, 1.0), 0.0, "it starts on the ground");
        assert!(
            (high(1.0, 1.0) - RISE).abs() < 0.001,
            "it reaches its full rise"
        );

        // level over the last stretch, which is what makes the top a place
        // to stand rather than an edge
        assert!(
            (high(levels_off(), 1.0) - high(1.0, 1.0)).abs() < 0.001,
            "it is still climbing at {:.4} along, where the run levels",
            levels_off()
        );

        // and climbing all the way up to there
        let mut was = -1.0;
        for step in 0..=40 {
            let now = high(step as f32 / 40.0 * levels_off(), 1.0);
            assert!(now > was, "it climbs the whole way to the level part");
            was = now;
        }
    }

    #[test]
    fn the_treads_lie_under_the_drawn_deck() {
        let treads = treads(REACHES, 1.0);
        let foot = foot(REACHES);

        // one curve, two lists off it: a tread's top has to be the deck's
        // own height somewhere inside the tread's own span.
        //
        // **Inside its span, and not within a fifth of a metre of its
        // middle.** A box cannot tilt, so its top is the deck at one of
        // its two ends and a riser away from the other. A fifth of a
        // metre covered that while the whole deck rose twenty six; at
        // fifteen hundred a riser is 13.7, and the bound said nothing
        // except that the deck used to be low.
        for box_ in &treads {
            // the deck runs west, so the box's larger `x` is its near end
            let near = (foot.x - box_.max.x) / RUN;
            let far = (foot.x - box_.min.x) / RUN;
            let (low, tall) = (high(near, 1.0), high(far, 1.0));
            let slack = tall.max(1.0) * 1e-4;

            assert!(
                (low - slack..=tall + slack).contains(&box_.max.y),
                "a tread over {} to {} along tops out at {} and the deck \
                 runs {} to {} there",
                near,
                far,
                box_.max.y,
                low,
                tall
            );
        }
    }

    #[test]
    fn every_band_is_the_same_width_and_they_fill_it() {
        let made = deck_mesh(REACHES, 1.0);
        let foot = foot(REACHES);
        let (mut south, mut north) = (f32::MAX, f32::MIN);

        for one in made.vertices.iter() {
            let (cut, _) = as_cut(one);

            south = south.min(cut.z);
            north = north.max(cut.z);
        }

        assert!(
            (north - south - WIDE).abs() < CUT_SLACK,
            "the deck is {:.3} across and should be {:.3}",
            north - south,
            WIDE
        );
        assert!(
            ((north + south) * 0.5 - foot.z).abs() < CUT_SLACK,
            "and it is centred on {:.3} rather than {:.3}",
            (north + south) * 0.5,
            foot.z
        );
    }

    /// Spec 0117: and no gap the other way, every drawn piece having tread
    /// under it.
    ///
    /// **The criterion that spec shipped without a test for.** Its pair,
    /// `you_cannot_walk_past_the_end`, holds that the colliders stop where
    /// the drawing does. This is the same claim the other way about: the
    /// drawing stops where the colliders do, so there is no stretch of
    /// deck you can see and fall through.
    #[test]
    fn every_piece_drawn_can_be_stood_on() {
        let mut trail = Trail::new();

        for one in Asked::every()
            .iter()
            .chain(std::iter::once(&Asked::every()[0]))
        {
            let far = reach(&trail);
            // the far end is the smallest x, the bridge running west
            // read back flat, since what this asks is where along the
            // bridge the deck stops. Placed, a vertex high over the
            // ground stands on a sphere of `radius` plus its own height
            // and so spans further for the same distance walked: with
            // every span answered the drawn deck reached to -71.55 where
            // the last tread ended at -70.18, which is the ground falling
            // away under it rather than an overhang.
            let drawn = deck_mesh(REACHES, far)
                .vertices
                .iter()
                .map(|v| as_cut(v).0.x)
                .fold(f32::MAX, f32::min);
            let stood = treads(REACHES, far)
                .iter()
                .map(|box_| box_.min.x)
                .fold(f32::MAX, f32::min);

            assert!(
                // **An allowance of `DEEP` and not of `TREAD`.**
                // `stations` ends the centre line exactly at `reach`, so
                // the walking surface does not overhang at all. What does
                // is the cut end's own face: a slab `DEEP` thick on a
                // slope reaches past its own top by `DEEP` times the sine
                // of the pitch, which at a reach of two sevenths measured
                // 0.133 and is underside rather than anything you could
                // stand on and fall through.
                drawn >= stood - DEEP,
                "with {} answered the deck is drawn to {} and the last \
                 tread ends at {}",
                trail.given().len(),
                drawn,
                stood
            );

            trail.gave(*one);
        }
    }

    /// Spec 0054: no two runes of the name are the same shape.
    ///
    /// **Because two of them were.** `fe` and `oss` are a stave with two
    /// branches each, and both were drawn with the branches falling to
    /// the right: the same glyph to within a few hundredths of a square,
    /// so BIFROST read b i f r f s t for as long as the stone has stood.
    /// Jake found it by looking at it, which is the only way anything
    /// here could have, since nothing reads these strokes but the chisel.
    ///
    /// Compared as sets of strokes, because the order they are cut in is
    /// not part of the letter.
    #[test]
    fn no_two_runes_of_the_name_are_the_same_shape() {
        let rounded = |one: &[(f32, f32, f32, f32)]| {
            let mut cut: Vec<[i32; 4]> = one
                .iter()
                .map(|(a, b, c, d)| {
                    [
                        (a * 20.0).round() as i32,
                        (b * 20.0).round() as i32,
                        (c * 20.0).round() as i32,
                        (d * 20.0).round() as i32,
                    ]
                })
                .collect();

            cut.sort();
            cut
        };

        for (one, first) in RUNES.iter().enumerate() {
            for (other, second) in RUNES.iter().enumerate().skip(one + 1) {
                assert_ne!(
                    rounded(first),
                    rounded(second),
                    "runes {} and {} of the name are cut the same",
                    one,
                    other
                );
            }
        }
    }

    /// Spec 0118: the stone is there before anything has been answered.
    ///
    /// **Because it is the one thing out there that says what any of this
    /// is**, and it used to arrive once the bridge was whole, which is
    /// after you have stopped needing telling. `shades` made this argument
    /// one object along for the clearing in the trees: a thing that
    /// appears the moment somebody finishes the building is worse to watch
    /// than a thing that was always there.
    #[test]
    fn the_stone_stands_before_the_first_answer() {
        let nothing = Trail::new();

        assert!(
            runestone(REACHES, &nothing).is_some(),
            "the stone is not there until the bridge is"
        );
        assert!(
            !rubble(REACHES, &nothing).is_empty(),
            "its footing is not there until the bridge is"
        );
        assert_eq!(
            runestone(REACHES, &nothing),
            runestone(REACHES, &done()),
            "the stone moves when the trail fills up"
        );
    }

    /// And its face names the first thing not given, and then nothing.
    #[test]
    fn the_stone_names_what_is_still_held() {
        let mut trail = Trail::new();

        for one in Asked::every() {
            assert_eq!(
                still_held(&trail),
                Some(*one),
                "with {:?} given it does not name {:?}",
                trail.given(),
                one
            );
            assert!(held_line(&trail).is_some(), "{:?} has no line to cut", one);

            trail.gave(*one);
        }

        assert_eq!(
            still_held(&trail),
            None,
            "it still names something once every room has answered"
        );
        assert_eq!(held_line(&trail), None, "and still has a line to cut");
    }

    /// And it names what is left rather than what has been done, whatever
    /// order the rooms were answered in.
    ///
    /// **The one that would catch a `given().last()`.** Naming the first
    /// not-given and naming the one after the last given are the same
    /// answer for anybody who walks the list in order, which is what the
    /// test above does, so it cannot tell them apart.
    #[test]
    fn it_names_what_is_left_and_not_what_was_last_done() {
        let mut trail = Trail::new();

        // the fifth one first, which nothing in the order forbids
        trail.gave(Asked::every()[4]);

        assert_eq!(
            still_held(&trail),
            Some(Asked::every()[0]),
            "answering the fifth made it name something other than the first"
        );
    }

    /// Spec 0118: a span wears the room that paid for it.
    #[test]
    fn a_span_wears_the_room_that_paid_for_it() {
        let mut trail = Trail::new();

        for (nth, one) in Asked::every().iter().enumerate() {
            trail.gave(*one);

            let strip = span_colours(&trail);
            let want = room_colour(*one);
            let at = (nth + 1) * 4;
            let got = [
                strip.levels[0].pixels[at] as f32 / 255.0,
                strip.levels[0].pixels[at + 1] as f32 / 255.0,
                strip.levels[0].pixels[at + 2] as f32 / 255.0,
            ];

            for c in 0..3 {
                assert!(
                    (got[c] - want[c]).abs() < 1.0 / 255.0 + 1e-4,
                    "span {} wears {:?} and {:?} paid for it, which is {:?}",
                    nth + 1,
                    got,
                    one,
                    want
                );
            }
        }
    }

    /// Spec 0118, and Jake on 2026-11-28: no two stations wear the same
    /// colour.
    ///
    /// **The one the old rule failed.** Taking each station's colour from
    /// its room's own material gave four warm browns and a teal, three of
    /// them within a tenth of each other in every channel, so the kerb
    /// read as one colour that wobbled. Off the spectrum the five are a
    /// quarter of it apart by construction, and the two ends of the trail
    /// are the two ends of the spectrum.
    #[test]
    fn no_two_stations_wear_the_same_colour() {
        let every = Asked::every();
        let worn: Vec<glam::Vec4> = every.iter().map(|one| room_colour(*one)).collect();

        for (n, one) in worn.iter().enumerate() {
            for (m, other) in worn.iter().enumerate().skip(n + 1) {
                let apart =
                    (one.x - other.x).abs() + (one.y - other.y).abs() + (one.z - other.z).abs();

                assert!(
                    apart > 0.35,
                    "{:?} and {:?} are {:.3} apart, wearing {:?} and {:?}",
                    every[n],
                    every[m],
                    apart,
                    one,
                    other
                );
            }
        }

        // and the trail's first and last stand at the spectrum's own ends
        for (at, want) in [(0usize, COLOURS[0]), (STATIONS - 1, COLOURS[BANDS - 1])] {
            let got = room_colour(every[at]);
            let lift = KERB_LIT / want.x.max(want.y).max(want.z);

            for (channel, one) in [want.x, want.y, want.z].iter().enumerate() {
                assert!(
                    (got[channel] - one * lift).abs() < 1e-3,
                    "station {} wears {:?} and the end of the spectrum is {:?}",
                    at,
                    got,
                    want
                );
            }
        }
    }

    /// And the first span is nobody's: it was there before anything was
    /// asked, per spec 0117, so it keeps the kerb's own colour.
    #[test]
    fn the_first_span_is_nobodys() {
        for trail in [Trail::new(), done()] {
            let strip = span_colours(&trail);
            for c in 0..3 {
                assert!(
                    (strip.levels[0].pixels[c] as f32 / 255.0 - crate::aim::KERB[c]).abs()
                        < 1.0 / 255.0 + 1e-4,
                    "the first span is painted by somebody"
                );
            }
        }
    }

    /// And the strip is a record of your own walk rather than of how much
    /// of it is done.
    ///
    /// **The one that would catch a progress bar.** Painting span `k` by
    /// `Asked::every()[k - 1]` instead of by what was actually answered
    /// `k`th gives the same strip to anybody who walks the list in order,
    /// which is what `a_span_wears_the_room_that_paid_for_it` does.
    #[test]
    fn the_kerbs_are_a_record_of_your_own_walk() {
        let every = Asked::every();
        let mut one = Trail::new();
        let mut other = Trail::new();

        // the same two rooms, the other way about. Nothing in the order
        // forbids either, these two having no door between them.
        one.gave(every[1]);
        one.gave(every[4]);
        other.gave(every[4]);
        other.gave(every[1]);

        assert_ne!(
            span_colours(&one).levels[0].pixels,
            span_colours(&other).levels[0].pixels,
            "two walks that answered the same rooms in different orders \
             paint the kerbs the same"
        );
    }

    /// And every span has a slot to be painted in.
    #[test]
    fn there_is_a_slot_for_every_span() {
        let grows_in = Asked::every().len() + 1;

        assert_eq!(
            STATIONS,
            Asked::every().len(),
            "the spectrum is handed out in {} stops and the trail has {} stations",
            STATIONS,
            Asked::every().len()
        );

        assert_eq!(
            SPANS, grows_in,
            "the strip holds {} colours and the deck grows in {} spans",
            SPANS, grows_in
        );
        assert_eq!(span_colours(&done()).width() as usize, SPANS);
    }

    /// Spec 0117: and there is no lane under the bank to drop into.
    ///
    /// **Because half of it was missing.** The box under the deck was
    /// written from the middle out and mirrored only for the bands
    /// outside it, so it ran from the deck's centre line to one edge and
    /// the other three metres had nothing. You could walk in under the
    /// deck on that side, follow it down toward the foot, and be wedged
    /// between the field and the soffit with the bank's outer bands
    /// standing beside you as a wall. Jake, 2026-11-18, stuck coming up
    /// from under the bridge, which is the fault spec 0117 exists to
    /// fix and had not fixed.
    ///
    /// Asked of the boxes rather than by walking, because a walk proves
    /// one path and a gap is a place.
    #[test]
    fn there_is_no_lane_under_the_bank() {
        let foot = foot(REACHES);
        let boxes = abutment(REACHES, 1.0);
        let (_, ends) = bank_runs(1.0);
        let half = WIDE * 0.5;

        for step in 0..=160 {
            let along = ends * step as f32 / 160.0;
            let top = bank_high(along, 1.0);

            // **Where it stands taller than a step**, which is where
            // being stopped by it is a thing that can happen to you. A
            // quarter of a metre was the bar while the bank ran nineteen
            // metres and died back over the last six of them. It dies
            // back over four centimetres now, because what ends it is the
            // deck clearing your head and the deck is going up at
            // eighty-eight degrees: inside that the drawn gravel passes a
            // quarter of a metre with no box under it, and a notch four
            // centimetres long is not a lane anybody gets into.
            if top <= crate::walk::STEP {
                continue;
            }

            let x = foot.x - along * RUN;

            for across in -8..=8 {
                // inside the deck's own edge rather than on it: a body
                // has a radius, and the kerb stands on that line anyway
                let z = foot.z + half * 0.98 * across as f32 / 8.0;
                // **Asked at shin height and not just under the top.** The
                // boxes are as high as the lower end of the stretch they
                // cover, so near the bank's steep dying back a box's top
                // can sit a riser under `bank_high` and an answer taken
                // from the top alone fails on a bank that is there. What
                // the fault was is a lane you can walk into, so the
                // question is whether anything is in the way at all.
                let y = foot.y + 0.15;
                let held = boxes.iter().any(|box_| {
                    box_.min.x <= x
                        && x <= box_.max.x
                        && box_.min.z <= z
                        && z <= box_.max.z
                        && box_.min.y <= y
                        && y <= box_.max.y
                });

                assert!(
                    held,
                    "nothing fills the bank at {:.2} {:.2} {:.2}, a share \
                     {:.4} along and {:.2} off the middle",
                    x,
                    y,
                    z,
                    along,
                    z - foot.z
                );
            }
        }
    }

    /// Spec 0054: what you see is what you stand on.
    ///
    /// **Jake, 2026-11-04: the base of the bridge should be flush with the
    /// grass, not a step.** It was worse than the base. The drawn deck was
    /// hung `DEEP * 0.5` above its own middle rather than below it, so the
    /// whole of it floated a third of a metre over its own treads: a step
    /// up out of the field at the foot, a step down onto spec 0055's
    /// landing at the top, and shin deep the length of it.
    #[test]
    fn the_deck_you_see_is_the_deck_you_stand_on() {
        let foot = foot(REACHES);

        for middle in stations(REACHES, 1.0) {
            let along = (foot.x - middle.x) / RUN;

            // **A flat millimetre, and it was a share of the height.**
            // A tenth of a millimetre held while the deck topped out at
            // twenty six; a hundred-thousandth of the height was the
            // answer to that, and it is two bad answers in one. At
            // twenty six hundred metres it allows a step of twenty six
            // millimetres, which is a step you would feel through your
            // boot, and near the foot it allows ten microns, which is
            // below what f32 can say about a coordinate out at fifteen
            // hundred: flattening the heads pushed the worst reading to
            // seventy-seven microns and this called it a fault. A
            // millimetre is under what a foot can feel anywhere on the
            // deck and thirteen times the worst arithmetic, which is
            // the right way round.
            assert!(
                (middle.y - high(along, 1.0)).abs() < 0.001,
                "at {:.3} along, what you see tops out at {:.3} and what \
                 holds you up is at {:.3}",
                along,
                middle.y,
                high(along, 1.0)
            );
        }
    }

    /// Spec 0054: and it comes out of the grass rather than off a kerb.
    #[test]
    fn it_springs_flush_from_the_grass() {
        // the top of what is drawn, which is what you would step up onto
        let lowest = deck_mesh(REACHES, 1.0)
            .vertices
            .iter()
            .map(|one| one.position[1])
            .fold(f32::MIN, f32::max)
            .min(
                stations(REACHES, 1.0)
                    .into_iter()
                    .map(|middle| middle.y)
                    .fold(f32::MAX, f32::min),
            );

        assert!(
            lowest < 0.05,
            "the near end of it stands {:.3} proud of the field",
            lowest
        );
    }

    /// Spec 0054: the seven run into each other rather than meeting at an
    /// edge.
    ///
    /// **Jake's other half of the same note**, on 2026-11-04: the colours
    /// between the bands should blend together, like a real rainbow.
    ///
    /// Two halves, and the first alone passes on a picture of one colour.
    /// Neighbouring texels have to be close, which is the blend, *and* the
    /// picture has to go somewhere over its width, which is what says
    /// there is still a rainbow in it.
    ///
    /// **Over the road and not over the whole picture.** Outside the first
    /// stop and the last is the half metre each kerb stands on, which
    /// `rainbow` runs out to nothing now rather than holding the end
    /// colour: a run-out is a step by this test's measure and is not a
    /// band edge, because nobody is looking at a rainbow there. The claim
    /// is about the five metres between the rails.
    #[test]
    fn the_rainbow_blends_rather_than_steps() {
        let made = rainbow();
        let pixels = &made.levels[0].pixels;
        let mut biggest = 0i32;
        let mut over_all = 0i32;
        let road = |at: usize| {
            let u = (at as f32 + 0.5) / RAINBOW_WIDE as f32;

            u >= stop_at(0) && u <= stop_at(BANDS - 1)
        };

        for at in (1..RAINBOW_WIDE as usize).filter(|at| road(*at) && road(at - 1)) {
            for channel in 0..3 {
                let one = pixels[at * 4 + channel] as i32;
                let last = pixels[(at - 1) * 4 + channel] as i32;

                biggest = biggest.max((one - last).abs());
            }
        }

        for channel in 0..3 {
            let (mut low, mut high) = (255i32, 0i32);

            for at in (0..RAINBOW_WIDE as usize).filter(|at| road(*at)) {
                let one = pixels[at * 4 + channel] as i32;
                low = low.min(one);
                high = high.max(one);
            }

            over_all = over_all.max(high - low);
        }

        assert!(
            biggest < 12,
            "two texels next to each other differ by {}, which is a band \
             edge and not a blend",
            biggest
        );
        assert!(
            over_all > 120,
            "the whole picture only moves by {}, so it is one colour and \
             not a rainbow",
            over_all
        );
    }

    /// Spec 0292: a see-through rail shows what is under it, so what is
    /// under it has to be worth showing.
    ///
    /// **The brightest half metre on the bridge used to be the hidden
    /// one.** `rainbow` held the end colour outside the stops, which is
    /// the strip each kerb stands on, so a fourteen per cent leak through
    /// the rail was fourteen per cent of a flat saturated primary at the
    /// full `GLOW`, two and a half times the kerb's own paint. One rail
    /// came out red and the other violet and both read as the rainbow
    /// going on past the road. Jake, 2026-12-15: *the rainbow bleeds over
    /// them.*
    ///
    /// **And nothing is a colour too.** It ran out to black from
    /// 2026-12-15, which this held as "next to nothing left at the
    /// picture's edge", and black down each edge of the road is what
    /// Jake found on 2026-12-19 from up the climb. So the strip is the
    /// kerb's own stone and what this asks is that it walks to the
    /// stone rather than away from the rainbow: a measure that fails
    /// for the bleed and for the hole both.
    ///
    /// Both edges, because the fault was one each side and a test on one
    /// of them is half a test.
    #[test]
    fn the_rainbow_is_not_painted_where_the_kerbs_stand() {
        let made = rainbow();
        let pixels = &made.levels[0].pixels;
        let wide = RAINBOW_WIDE as usize;

        // the stone the strip is meant to come to, put through the same
        // arithmetic the picture is
        let stone = crate::aim::KERB.truncate() * KERB_GLOWS;
        let want: Vec<u8> = [stone.x, stone.y, stone.z]
            .iter()
            .map(|one| ((one / GLOW).clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect();

        let off = |at: usize| {
            (0..3)
                .map(|c| (pixels[at * 4 + c] as i32 - want[c] as i32).abs())
                .max()
                .unwrap_or(0)
        };

        let inner = (stop_at(0) * RAINBOW_WIDE as f32) as usize;
        let outer = wide - 1 - inner;

        // **It only ever comes nearer the stone, going outward.** Both
        // strips, walked from the stop to the picture's own edge.
        for (from, step) in [(inner, -1isize), (outer, 1isize)] {
            let mut last = i32::MAX;

            for n in 0.. {
                let at = from as isize + step * n;

                if at < 0 || at as usize >= wide {
                    break;
                }

                let one = off(at as usize);

                assert!(
                    one <= last,
                    "the strip under a kerb is {} off the kerb's own stone \
                     at texel {}, having been {} a texel inward",
                    one,
                    at,
                    last
                );

                last = one;
            }
        }

        // and by the picture's own edge it is the stone, which is also
        // what the deck's side faces read: nought and one
        for at in [0usize, wide - 1] {
            assert!(
                off(at) < 14,
                "the picture's edge texel {} is {} off the kerb's own \
                 stone, and a face nobody can see is the one face the \
                 whole climb looks along",
                at,
                off(at)
            );
        }
    }

    /// Spec 0289: the light goes up the bridge, at the pace it was given,
    /// and the picture never runs out of lap to be on.
    ///
    /// **Up is a drift that falls.** A texel is read at `v + drift` and
    /// the deck's own `v` is nought at the foot, so a picture that walks
    /// toward the top is one whose drift walks the other way. Written
    /// positive the light pours down the bridge into the ground, which is
    /// the one way round this can be wrong and reads perfectly fine in a
    /// still.
    #[test]
    fn the_light_goes_up_the_bridge_and_keeps_going() {
        assert_eq!(drift(0.0).y, 0.0, "it starts somewhere other than nought");

        // a second in, the picture has moved toward the foot by a second's
        // worth of the run, which is what puts the light at the top
        let one = drift(1.0).y;

        assert!(
            (one + FLOWS_RUN / RUN).abs() < 1e-5,
            "a second of drift is {}, and a second of travel is {}",
            one,
            -FLOWS_RUN / RUN
        );

        // and an hour in it is still a fraction of a lap rather than a
        // number with nothing left under the point
        for since in [0.0, 1.0, 37.0, 600.0, 3600.0] {
            let y = drift(since).y;

            assert!(
                (-1.0..=0.0).contains(&y),
                "at {} seconds the drift is {}, which is off the picture",
                since,
                y
            );
        }

        // the whole run takes the picture exactly one lap, so the light
        // arrives at the top as the next of it leaves the foot
        let lap = RUN / FLOWS_RUN;

        assert!(
            drift(lap).y.abs() < 1e-5,
            "a lap of {} seconds leaves the picture at {}",
            lap,
            drift(lap).y
        );
    }

    /// Spec 0054: and every one of the seven is still in it, where it was.
    ///
    /// The stops sit at the middles of the bands they used to fill, so the
    /// colour at those seven places is what it always was and only what is
    /// between them is new.
    ///
    /// **Through spec 0289's flow, at four places down the run.** The
    /// picture has a second axis now and the flow is a brightness on it,
    /// so what is held is that dividing the flow back out gives the seven
    /// exactly: the hue at a stop is the hue at that stop wherever down
    /// the deck it is read. A flow that touched the hue rather than the
    /// brightness fails here, and so does one baked at the wrong scale.
    ///
    /// The rows are the crest, the trough and the two the flow passes
    /// through on its way between them, which is every part of it that
    /// reads differently.
    #[test]
    fn every_colour_of_the_rainbow_is_still_in_the_picture() {
        let made = rainbow();
        let pixels = &made.levels[0].pixels;
        let quarter = RAINBOW_TALL / (FLOWS * 4);

        for down in [0, quarter, quarter * 2, quarter * 3] {
            let v = (down as f32 + 0.5) / RAINBOW_TALL as f32;
            let row = (down * RAINBOW_WIDE * 4) as usize;

            every_colour_of_the_row(pixels, row, flows(v));
        }
    }

    /// One row of [`rainbow`], read back through the flow that was baked
    /// into it. See the test above.
    fn every_colour_of_the_row(pixels: &[u8], row: usize, lift: f32) {
        for (n, want) in COLOURS.iter().enumerate() {
            // **And every one of them where somebody can see it.** The two
            // ends used to sit on the strip of deck the kerbs stand on.
            assert!(
                stop_at(n) >= KERB_COVERS && stop_at(n) <= 1.0 - KERB_COVERS,
                "band {} sits at {} across the deck, under a kerb that covers {}",
                n,
                stop_at(n),
                KERB_COVERS
            );

            // the texel whose middle lies nearest the stop, which is up to
            // half a texel off it
            let at = (stop_at(n) * RAINBOW_WIDE as f32 - 0.5).round().max(0.0) as usize;
            let at = row + at.min(RAINBOW_WIDE as usize - 1) * 4;

            for (channel, one) in [want.x, want.y, want.z].iter().enumerate() {
                let got = pixels[at + channel] as f32 / 255.0 * GLOW * CRESTS / lift;

                // **Half a texel's worth of the steepest step.** The
                // nearest texel to a stop is up to half a texel off it,
                // which at 192 across is a fiftieth of a band, and the
                // sharpest neighbours here differ by 1.84 in a channel.
                assert!(
                    (got - one).abs() < 0.05,
                    "band {} channel {} came out {:.3} and is {:.3}, at a flow of {:.3}",
                    n,
                    channel,
                    got,
                    one,
                    lift
                );
            }
        }
    }

    /// Walked rather than measured, which is the lesson of the pool's
    /// steps: four legal risers in a row were one solid block you could
    /// not get out of, and every rise passed.
    /// Spec 0055 as amended by 0117 on 2026-12-19: the landing stands at
    /// the head of the work from the first span, and the way off its west
    /// side opens only when the building has been done.
    ///
    /// **Every reach, because the head moves.** A landing written against
    /// the top would sit at the end of a run the deck has not reached, and
    /// one written against the trail would stand in the air for the six
    /// seconds the last span winds in. Spec 0119.
    #[test]
    fn the_way_through_opens_only_when_the_building_is_done() {
        let mut trail = Trail::new();
        let mut stops = vec![reach(&trail)];

        for one in Asked::every() {
            trail.gave(*one);
            stops.push(reach(&trail));
        }

        for far in stops {
            let head = head(REACHES, far);
            let built = landing(REACHES, far);

            assert!(
                !built.is_empty(),
                "nothing stands at the head of a deck reaching {}",
                far
            );
            assert!(
                (built[0].max.y - head.y).abs() < 1e-4,
                "at a reach of {} the slab tops out at {:.3} and the head                  is at {:.3}",
                far,
                built[0].max.y,
                head.y
            );

            let runs = west_runs(&built, head);

            match far >= 1.0 {
                // the two pieces and spec 0056's way between them, on the
                // line you walk in on
                true => {
                    assert_eq!(runs.len(), 2, "the way through is not open at the top");

                    let gap = (
                        runs[0].1.min(runs[1].1).max(runs[0].0.min(runs[1].0)),
                        runs[0].0.max(runs[1].0),
                    );

                    assert!(
                        (gap.1 - gap.0 - WAY_WIDE).abs() < 1e-4,
                        "the way through is {:.3} wide and should be {}",
                        gap.1 - gap.0,
                        WAY_WIDE
                    );
                    assert!(
                        ((gap.0 + gap.1) * 0.5 - head.z).abs() < 1e-4,
                        "the way through is centred at {:.3} and the deck                          comes in at {:.3}",
                        (gap.0 + gap.1) * 0.5,
                        head.z
                    );
                }
                false => assert_eq!(
                    runs.len(),
                    1,
                    "at a reach of {} the west parapet is in {} pieces, so                      there is a way through to nowhere",
                    far,
                    runs.len()
                ),
            }
        }
    }

    /// Spec 0055: you step out onto it rather than up onto it.
    #[test]
    fn the_landing_is_flush_with_the_deck() {
        let slab = landing(REACHES, reach(&done()))[0];

        assert!(
            (slab.max.y - top(REACHES).y).abs() < 1e-4,
            "the landing's top is {:.3} and the deck's is {:.3}",
            slab.max.y,
            top(REACHES).y
        );
    }

    /// Spec 0055, and the fault this building keeps making: two faces at
    /// the walking surface stop a walk dead and `walk` reports nothing.
    #[test]
    fn the_landing_laps_the_deck() {
        let slab = landing(REACHES, reach(&done()))[0];
        let top = top(REACHES);

        assert!(
            slab.max.x > top.x + 1e-3,
            "the landing stops at {:.3} and the deck ends at {:.3}, which \
             is two faces in one plane",
            slab.max.x,
            top.x
        );
    }

    /// Spec 0055: wider than the deck, on both sides.
    #[test]
    fn the_landing_is_wider_than_the_deck() {
        let slab = landing(REACHES, reach(&done()))[0];
        let top = top(REACHES);

        for (side, got) in [
            ("north", slab.max.z - (top.z + WIDE * 0.5)),
            ("south", (top.z - WIDE * 0.5) - slab.min.z),
        ] {
            assert!(
                got > 1.0,
                "the landing stands {:.2} proud of the deck on the {}",
                got,
                side
            );
        }
    }

    /// Spec 0055: the parapet closes three sides and leaves the way you
    /// arrive open, and spec 0056's way through is cut in the far one.
    #[test]
    fn the_parapet_leaves_the_arriving_side_open() {
        let built = landing(REACHES, reach(&done()));
        let top = top(REACHES);
        let rails = &built[1..];

        // six pieces: three sides, the far one split round the way
        // through to spec 0056, and spec 0327's two returns across the
        // head that join the parapet to the deck's own kerb
        assert_eq!(rails.len(), 6, "a parapet of {} pieces", rails.len());

        // nothing of it stands across the lane you walk in on, which is
        // the road between the kerbs. **The road and not the deck**,
        // since spec 0327: the returns reach the kerb's inner face, so
        // they stand in the deck's own last half metre either side and
        // nowhere you could have walked.
        let road = KERB_BY - KERB_THICK;

        for rail in rails {
            let across = rail.min.z < top.z + road && rail.max.z > top.z - road;
            let at_the_east = rail.max.x > built[0].max.x - 1e-3;

            assert!(
                !(across && at_the_east),
                "a rail closes the way you arrive over: {:?} to {:?}",
                rail.min,
                rail.max
            );
        }
    }

    /// Spec 0056: and there is a way through the far side.
    ///
    /// A gate with no gap in it is a wall. This was found by the walk that
    /// crosses into Valhalla fetching up eight tenths of a metre short of
    /// the edge, against a rail built to stop somebody falling.
    #[test]
    fn the_far_parapet_has_a_way_through_it() {
        // **Off the stone and not off the whole landing**, since spec
        // 0327: the two returns across the head are thin in x as well,
        // and they are rail rather than threshold.
        let built = landing_stone(REACHES, reach(&done()));
        let top = top(REACHES);
        // the far ones are the thin-in-x pieces. Taken by where they
        // start instead, the north and south rails come too: they run the
        // full corner, so they begin at the same west face.
        let far: Vec<_> = built[1..]
            .iter()
            .filter(|rail| rail.max.x - rail.min.x < RAIL_THICK * 1.5)
            .collect();

        assert_eq!(far.len(), 2, "the far side is in {} pieces", far.len());

        let gap = far
            .iter()
            .map(|rail| {
                if rail.max.z < top.z {
                    rail.max.z
                } else {
                    rail.min.z
                }
            })
            .collect::<Vec<_>>();
        let wide = (gap[0] - gap[1]).abs();

        assert!(
            wide > crate::RADIUS * 3.0,
            "the way through is {:.2} and a body is {:.2}",
            wide,
            crate::RADIUS * 2.0
        );
        // and it is on the line you walk in on
        assert!(
            ((gap[0] + gap[1]) * 0.5 - top.z).abs() < 1e-3,
            "the way through is off the middle by {:.2}",
            ((gap[0] + gap[1]) * 0.5 - top.z).abs()
        );
    }

    /// Spec 0054: nothing is sown where the bridge comes down, or where
    /// the stone stands.
    ///
    /// **The field's scatter has only ever known about the building.**
    /// `field::open` keeps trees west of the garden's face and asks
    /// nothing else, so one grew through the runestone and the low
    /// stretch of the deck ran through whatever was under it.
    ///
    /// Swept over the cells round the foot rather than checked at a
    /// point, because a scatter is the one thing you cannot reason about
    /// from one sample.
    #[test]
    fn nothing_is_sown_where_the_bridge_comes_down() {
        let foot = foot(REACHES);
        let (stone, size) = runestone_at(REACHES);
        let mut looked = 0;

        for cell in crate::field::cells_round(foot, 46.0) {
            for stood in crate::field::trees(REACHES, cell) {
                looked += 1;

                let off_stone = (stood.at.x - stone.x)
                    .abs()
                    .max((stood.at.z - stone.z).abs() - size.z * 0.5);

                assert!(
                    off_stone > 1.0,
                    "a tree is sown {:.2} from the runestone, at {:?}",
                    off_stone,
                    stood.at
                );

                let along = (foot.x - stood.at.x) / RUN;

                if (0.0..=1.0).contains(&along)
                    && (stood.at.z - foot.z).abs() < WIDE * 0.5
                    && high(along, 1.0) < crate::field::TREE_TALL
                {
                    panic!(
                        "a tree is sown under the deck at {:?}, where it is \
                         {:.2} up and a tree is {:.2}",
                        stood.at,
                        high(along, 1.0),
                        crate::field::TREE_TALL
                    );
                }
            }
        }

        assert!(
            looked > 20,
            "only {} trees anywhere near the bridge, so this test is not \
             looking at a field",
            looked
        );
    }

    /// Spec 0055: you can walk off the end of the deck onto it.
    #[test]
    fn walked_from_the_top_of_the_deck_onto_the_landing() {
        let solid = solid_turned(REACHES, reach(&done()), &done());
        let top = top(REACHES);
        // standing on the last of the level stretch, walking on west
        let start = vec3(top.x + 6.0, top.y + 0.6, top.z);
        let ended = walked(
            start,
            vec3(top.x - LANDING_OUT * 0.5, top.y, top.z),
            12.0,
            &solid,
        );

        assert!(
            ended.x < top.x - 1.0,
            "it got to {:.2} and the deck ends at {:.2}, so it never \
             stepped off onto the landing",
            ended.x,
            top.x
        );
        assert!(
            (ended.y - top.y).abs() < 0.4,
            "it ended {:.2} up and the landing is at {:.2}",
            ended.y,
            top.y
        );
    }

    /// Spec 0055: and the parapet stops you walking off the far edge.
    ///
    /// Twenty-six metres up, which is the whole reason for a kerb.
    #[test]
    fn the_parapet_stops_you_at_the_far_edge() {
        let solid = solid_turned(REACHES, reach(&done()), &done());
        let top = top(REACHES);
        let slab = landing(REACHES, reach(&done()))[0];
        // off the middle line, because the middle of the far side is the
        // way through to spec 0056 and is meant to be open
        let aside = top.z + WAY_WIDE * 0.5 + crate::RADIUS * 2.0;
        let start = vec3(top.x - 1.0, top.y + 0.4, aside);
        // aimed well past the far parapet
        let ended = walked(start, vec3(slab.min.x - 20.0, top.y, aside), 10.0, &solid);

        assert!(
            ended.x > slab.min.x,
            "it walked out to {:.2} and the landing stops at {:.2}",
            ended.x,
            slab.min.x
        );
        assert!(
            ended.y > top.y - 1.0,
            "it ended {:.2} up, off a landing at {:.2}",
            ended.y,
            top.y
        );
    }

    /// Spec 0117 as amended 2026-12-19: and the parapet at the head of
    /// the work stops you where the stand-off used to.
    ///
    /// **Walked and not measured**, because what this replaces was a
    /// clamp inside the ride and this is a kerb you walk into. Nine
    /// hundred and seventy six metres up at the reach Jake was standing
    /// on, which is the whole reason for it.
    #[test]
    fn the_head_of_the_work_stops_you_walking_off_it() {
        let mut trail = Trail::new();
        let mut stops = vec![reach(&trail)];

        for one in Asked::every() {
            trail.gave(*one);
            stops.push(reach(&trail));
        }

        for far in stops.into_iter().filter(|far| *far < 1.0) {
            let solid = solid_turned(REACHES, far, &trail);
            let head = head(REACHES, far);
            let slab = landing(REACHES, far)[0];
            // a metre out onto the slab, walking on west at the parapet
            let start = vec3(head.x - 1.0, head.y + 0.6, head.z);
            let ended = walked_on(
                start,
                vec3(slab.min.x - 40.0, head.y, head.z),
                12.0,
                far,
                &solid,
            );

            assert!(
                ended.x > slab.min.x,
                "at a reach of {} it walked out to {:.2} and the landing                  stops at {:.2}",
                far,
                ended.x,
                slab.min.x
            );
            assert!(
                ended.y > head.y - 1.0,
                "at a reach of {} it ended {:.2} up, off a landing at {:.2}",
                far,
                ended.y,
                head.y
            );
        }
    }

    /// Spec 0055: he is on the landing, not in the air and not in the
    /// parapet.
    #[test]
    fn the_watchman_stands_on_the_landing() {
        let built = landing(REACHES, reach(&done()));
        let slab = built[0];
        let (at, _) = watchman(REACHES);

        assert!(
            (at.y - slab.max.y).abs() < 1e-4,
            "he stands at {:.3} and the landing's top is {:.3}",
            at.y,
            slab.max.y
        );
        assert!(
            at.x > slab.min.x && at.x < slab.max.x && at.z > slab.min.z && at.z < slab.max.z,
            "he stands at {:?}, off a landing from {:?} to {:?}",
            at,
            slab.min,
            slab.max
        );

        // and his own width is clear of every rail, since a body is 0.9
        for rail in &built[1..] {
            let near = (at.x - at.x.clamp(rail.min.x, rail.max.x)).abs()
                + (at.z - at.z.clamp(rail.min.z, rail.max.z)).abs();

            assert!(
                near > crate::RADIUS,
                "he stands {:.2} from a rail, and he is {:.2} across",
                near,
                crate::RADIUS * 2.0
            );
        }
    }

    /// Spec 0055: facing back down the climb.
    ///
    /// Taken the way `draw_the_people` takes it, where ahead of a figure is
    /// `(sin, 0, -cos)` of its yaw. Written as a number here it would say
    /// nothing: a quarter turn is only east because of that line.
    ///
    /// **Compared as a bearing and not as a line**, per spec 0296. A yaw
    /// is a compass direction and a figure standing on its feet has no
    /// other; asked against the whole line down to the foot it agreed
    /// only while the climb was gentle enough for the drop in it not to
    /// matter. Over six hundred and a run of eleven hundred that line
    /// falls away at twenty eight degrees, which reads 0.88 against the
    /// 0.9 below, so he was failed for standing upright.
    #[test]
    fn the_watchman_faces_the_climb() {
        let (at, facing) = watchman(REACHES);
        let ahead = vec3(facing.sin(), 0.0, -facing.cos());
        let down = foot(REACHES) - at;
        let climb = vec3(down.x, 0.0, down.z).normalize_or_zero();

        assert!(
            ahead.dot(climb) > 0.9,
            "he faces {:?} and the climb comes up from {:?}",
            ahead,
            climb
        );
    }

    /// Spec 0055: and clear of the way you arrive, so that you are met
    /// rather than blocked.
    #[test]
    fn the_watchman_is_not_in_the_way() {
        let (at, _) = watchman(REACHES);
        let top = top(REACHES);
        let off = (at.z - top.z).abs();

        assert!(
            off > crate::RADIUS * 2.0,
            "he stands {:.2} off the middle of a lane {:.2} wide, and a \
             body is {:.2} across",
            off,
            WIDE,
            crate::RADIUS * 2.0
        );
        assert!(
            off < WIDE * 0.5,
            "he stands {:.2} off the middle, which is outside the lane \
             you walk up: you would never pass him",
            off
        );
    }

    /// A body walked from one flat place toward another, and where it
    /// finished, also flat.
    ///
    /// **Said in the flat frame at both ends, and walked in the placed
    /// one.** Spec 0136 puts the bridge on the ground, so a body on it
    /// stands where `world::placed` says and its `y` out at the top is
    /// nothing like the twenty six metres the deck is written as. Every
    /// caller here asks about the bridge rather than about the world, so
    /// the placing goes on at the door and comes off at the end, and the
    /// assertions are the assertions they always were.
    ///
    /// The wish is a direction on the ground, so it is worked out flat,
    /// where north is north, and turned onto the ground the body is
    /// standing on before the walk sees it.
    ///
    /// Walked through `world::walked`, which is the game's own walk: the
    /// scene turned into the frame the ground puts under your feet. Out at
    /// the bridge's top that frame is eighteen degrees off the world's, and
    /// a walk that does not ask for it arrives short.
    pub fn walked(from: Vec3, to: Vec3, seconds: f32, solid: &[blitzkit::collision::Obb]) -> Vec3 {
        walked_on(from, to, seconds, reach(&done()), solid)
    }

    /// The same on a bridge that has only got so far.
    ///
    /// **Because the ride below reads a reach and this one hard-coded a
    /// whole one.** A body put down anywhere on a finished deck is picked
    /// up and carried at `ride_pace`, which is two hundred metres a second
    /// of run: asked about the head of a deck reaching a sixth, the helper
    /// rode it thirty metres up the arc in four frames and through every
    /// collider on the way. Nothing was wrong with the bridge and the
    /// reading was four hundred metres a second.
    pub fn walked_on(
        from: Vec3,
        to: Vec3,
        seconds: f32,
        far: f32,
        solid: &[blitzkit::collision::Obb],
    ) -> Vec3 {
        let step = 1.0 / 60.0;
        let mut at = crate::world::placed(from);
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            let here = crate::world::flattened(at);
            let way = vec3(to.x - here.x, 0.0, to.z - here.z);
            let going = match way.length_squared() > 1e-4 {
                true => way.normalize() * crate::SPEED,
                false => Vec3::ZERO,
            };

            // **Ridden where the game rides**, per spec 0296, and before
            // the walk for the same reason the game asks it first: on the
            // deck nothing is resolved against a collider at all, so a
            // walk asked here would report a climb nobody takes.
            if let Some(rode) = super::ride(REACHES, here, going, step, far) {
                at = crate::world::placed(rode);
                falling = 0.0;

                continue;
            }

            let (next, fell) = crate::world::walked(
                REACHES,
                at,
                crate::world::stands_at(at) * going,
                falling,
                step,
                solid,
                true,
            );
            at = next;
            falling = fell;
        }

        crate::world::flattened(at)
    }

    /// Spec 0117: the deck walks you down its own middle.
    ///
    /// **Because steering across it is bouncing off the rails.** It used
    /// to take `going.z` and clamp the result a body's radius short of
    /// the kerb, so holding a diagonal at a run parked you against one
    /// rail, and a flick of the mouse sent you across to the other. Jake,
    /// 2026-12-16: *it can be jarring to bounce between the guardrails at
    /// high speed.*
    ///
    /// Started hard against the kerb, which is where the old carry left
    /// you, and pushed sideways the whole way, which is the input that
    /// used to hold you there. The control is the first frame: it is not
    /// a snap, so the answer has to be off the middle before it is on it.
    #[test]
    fn the_deck_walks_you_down_its_middle() {
        let foot = foot(REACHES);
        let kerb = WIDE * 0.5 - crate::RADIUS;
        let dt = 1.0 / 60.0;
        // up the deck and hard to one side, which is the diagonal that
        // used to pin you
        let going = vec3(-1.0, 0.0, 1.0).normalize() * crate::SPEED;
        let mut at = vec3(foot.x - RUN * 0.5, high(0.5, 1.0), foot.z + kerb);
        let first = ride(REACHES, at, going, dt, reach(&done())).expect("carried");

        assert!(
            (first.z - foot.z).abs() < kerb && (first.z - foot.z).abs() > kerb * 0.5,
            "the first frame put you {:.2} off the middle, which is a snap and not an ease",
            first.z - foot.z
        );

        for _ in 0..30 {
            at = ride(REACHES, at, going, dt, reach(&done())).expect("carried");
        }

        assert!(
            (at.z - foot.z).abs() < 0.15,
            "half a second of pushing sideways leaves you {:.2} off the middle",
            at.z - foot.z
        );
    }

    /// The deck carries you along itself, both ways, and only on itself.
    #[test]
    fn the_deck_carries_you_along_and_nothing_else_does() {
        let foot = foot(REACHES);
        let up = vec3(-1.0, 0.0, 0.0);
        let down = vec3(1.0, 0.0, 0.0);
        let dt = 1.0 / 60.0;
        let on = vec3(foot.x - RUN * 0.5, high(0.5, 1.0), foot.z);

        let rode = ride(REACHES, on, up, dt, reach(&done())).expect("carried at the middle");
        assert!(
            rode.y > on.y,
            "pushed up and went from {} to {}",
            on.y,
            rode.y
        );

        // **And down as well**, which spec 0117's carry would not do.
        let back = ride(REACHES, on, down, dt, reach(&done())).expect("carried back down");
        assert!(
            back.y < on.y,
            "pushed down and went from {} to {}",
            on.y,
            back.y
        );

        // **And halfway up a bridge that is not finished.** Spec 0316:
        // the deck at five sixths is its own arc rather than five sixths
        // of this one, so the middle of it is somewhere else in the
        // world. The question is still whether the ride has you there.
        let short = reach(&nearly());
        let halfway = vec3(foot.x - grown(short).0 * 0.5, high(0.5, short), foot.z);

        assert!(
            ride(REACHES, halfway, up, dt, short).is_some(),
            "five sixths of a bridge does not carry you at its own halfway"
        );

        for (what, at) in [
            ("off the side", vec3(on.x, on.y, foot.z + WIDE)),
            ("underneath it", vec3(on.x, 0.0, foot.z)),
            ("past the top", vec3(foot.x - RUN * 1.4, on.y, foot.z)),
            ("short of the foot", vec3(foot.x + 6.0, 1.4, foot.z)),
        ]
        .iter()
        {
            assert!(
                ride(REACHES, *at, up, dt, reach(&done())).is_none(),
                "{}",
                what
            );
        }
    }

    /// And the whole climb is a climb and not a chore.
    ///
    /// **Bounds and not a number**, since spec 0310. The trip is
    /// `RIDE_TAKES` plus whatever the two ramps cost, which is two
    /// numbers and not one, and writing their sum down here would be a
    /// third that goes quietly wrong whenever either moves. What is worth
    /// holding is the feel: long enough that two and a half thousand
    /// metres took something, short enough that Jake's *the bridge
    /// shouldn't be a chore* still holds. It measures 12.05 at the values
    /// in the file.
    ///
    /// **The whole of what the height cost.** A carry written as a
    /// multiple of walking pace meant a different climb at every height,
    /// and the height has now moved four times. This one is seconds, so
    /// it reads the same at twenty six metres and at fifteen hundred.
    #[test]
    fn the_ride_takes_the_time_it_says() {
        let foot = foot(REACHES);
        let up = vec3(-1.0, 0.0, 0.0);
        let dt = 1.0 / 60.0;
        let far = reach(&done());
        // a hundredth along rather than at the foot, because the ride
        // answers your height off `high` and at the very foot that is
        // under the 0.4 `on_the_deck` asks for: the abutment there is
        // walked, and the deck has you from a step above it.
        let mut at = vec3(foot.x - RUN * 0.01, high(0.01, 1.0), foot.z);
        let mut took = 0.0;

        // it lets go at the top, which is how you get onto the landing,
        // so letting go is what ends this rather than a bound on `along`
        while took < RIDE_TAKES * 3.0 {
            match ride(REACHES, at, up, dt, far) {
                Some(next) => at = next,
                None => break,
            }

            took += dt;
        }

        // **Thirteen to seventeen, and it was eleven to fourteen.** Spec
        // 0427 doubled the run, and the ride's pace is the deck's own
        // length over `RIDE_TAKES`, so the middle of it is no slower for
        // that. What does not scale is the eased ends: they are a share
        // of the run, and a share of twice the run is twice the metres
        // spent coming up to pace and back down. It measures 14.67 where
        // it measured 12.05, and every second of the difference is at
        // the two ends.
        //
        // Flattening every head took 1.35 seconds back out of those
        // ends, and `RIDE_TAKES` went from ten to eleven to put it
        // back. That is the band doing its job: what is held here is
        // the whole climb and not the constant under it.
        assert!(
            (13.0..=17.0).contains(&took),
            "the whole climb took {:.2}s, which wants to be between 13 and 17",
            took
        );
        assert!(
            at.y > RISE * 0.999,
            "it ended {} up and the top is {}",
            at.y,
            RISE
        );
    }

    /// Spec 0310: and it is wound on and off rather than switched.
    ///
    /// **Metres of deck in a second, from three standing starts.** Jake,
    /// 2026-12-19: *the velocity up the bridge starts a lot sooner than i
    /// expected [...] a more gentle slope in to the velocity increase as
    /// well as out would make sense.* Before this there was no shape at
    /// all: `steps_along` is a flat rate along the deck's own surface and
    /// nothing multiplied it, so the frame your foot touched the first
    /// tread you were at five hundred and twenty metres a second.
    ///
    /// **Along the surface and not along the run**, which is the one way
    /// to write this that says anything. The pace is already divided by
    /// the lean, so a second spent on the flat at the foot covers a great
    /// deal of run at any pace at all and a second at the steep middle
    /// covers almost none at full pace. In metres of deck the two are
    /// the same number when nothing is winding them.
    #[test]
    fn the_ride_is_wound_on_and_off_rather_than_switched() {
        let up = vec3(-1.0, 0.0, 0.0);
        let dt = 1.0 / 60.0;
        let far = reach(&done());

        // how many metres of deck a second of pushing covers from here
        let second_from = |from: f32| {
            let foot = foot(REACHES);
            let mut at = vec3(foot.x - RUN * from, high(from, 1.0), foot.z);
            let mut went = 0.0;

            for _ in 0..60 {
                match ride(REACHES, at, up, dt, far) {
                    Some(next) => {
                        went += (next.x - at.x).hypot(next.y - at.y);
                        at = next;
                    }
                    None => break,
                }
            }

            went
        };

        let (on, middle, off) = (
            second_from(0.01),
            second_from(far * 0.5),
            second_from(far - EASES_OVER * 0.3),
        );

        assert!(
            on < middle * 0.5,
            "the first second covered {:.1} metres of deck and a second at \
             the middle covers {:.1}: it is switched on, not wound",
            on,
            middle
        );
        assert!(
            off < middle * 0.5,
            "the last second covered {:.1} metres of deck and a second at \
             the middle covers {:.1}: it is switched off, not wound",
            off,
            middle
        );

        // and the winding never gives you more than the pace itself, nor
        // so little that the handover at the head is never reached
        for step in 0..=40 {
            let along = step as f32 / 40.0;
            let got = eases(along);

            assert!(
                (0.0..=1.0).contains(&got),
                "at {:.3} of a deck laid to {:.3} the ride is given {} of \
                 its pace",
                along,
                far,
                got
            );
        }
    }

    #[test]
    fn walked_from_the_foot_to_the_top() {
        let solid = solid_turned(REACHES, reach(&done()), &done());
        let foot = foot(REACHES);
        let top = vec3(foot.x - RUN + 2.0, RISE, foot.z);

        // dropped in from above the foot rather than placed, because a
        // point on a deck can be inside it
        // **Half as long again as the ride, and not a minute.** Jake: it
        // takes way too long to run up the rainbow bridge, and a test
        // that gave it a minute could never have told anybody that. So
        // the window is tight on purpose and it still fails the day the
        // climb becomes a chore.
        //
        // **Off `RIDE_TAKES` rather than written out**, which is what
        // broke it: nine seconds fitted a ride of six, spec 0310 made it
        // ten with ramps at either end costing two more, and nine
        // seconds got to 2064 of 2600. The half again is for getting
        // onto the deck at the bottom and off it at the top, neither of
        // which the ride's own constant covers.
        let window = RIDE_TAKES * 1.5;
        let start = vec3(foot.x - 1.0, 1.4, foot.z);
        let ended = walked(start, top, window, &solid);

        assert!(
            ended.y > RISE * 0.9,
            "walked for {:.0} seconds and got to {} up, and the top is {}",
            window,
            ended.y,
            RISE
        );
        // **0.92 and not 0.4.** Unassisted this walk covers 37.8 in nine
        // seconds, so a bound under that passed whether the deck carried
        // you or not and said nothing about the thing it is there for.
        assert!(
            foot.x - ended.x > RUN * 0.92,
            "got {} of the way along a run of {}",
            foot.x - ended.x,
            RUN
        );
    }

    /// The control. Without it the walk above passes for a bridge that is
    /// one flat slab at the height of the foot.
    #[test]
    fn a_walk_off_the_side_does_not_climb() {
        let solid = solid_turned(REACHES, reach(&done()), &done());
        let foot = foot(REACHES);
        let beside = vec3(foot.x - 1.0, 1.4, foot.z + WIDE);
        let ended = walked(beside, vec3(foot.x - RUN, 0.0, foot.z + WIDE), 60.0, &solid);

        assert!(
            ended.y < 1.0,
            "walking beside it climbed to {}, so the deck is wider than it says",
            ended.y
        );
    }

    #[test]
    fn it_crosses_nothing() {
        // west of where the garden's ground stops, every piece of it, so
        // it never lands on the garden or on the building behind it
        let stops = crate::field::starts(REACHES);

        for one in deck_mesh(REACHES, 1.0).vertices.iter() {
            assert!(
                one.position[0] < stops,
                "a corner of it at {} is east of the field's start at {}",
                one.position[0],
                stops
            );
        }
    }
}

#[cfg(test)]
mod look {
    #[test]
    #[ignore]
    fn write_the_carving() {
        let made = super::carving();
        let (wide, tall) = (made.width(), made.height());
        let mut out = format!("P6\n{} {}\n255\n", wide, tall).into_bytes();

        for texel in made.levels[0].pixels.chunks(4) {
            let a = texel[3] as f32 / 255.0;

            for under in [120u8, 60, 44] {
                out.push((255.0 * a + under as f32 * (1.0 - a)) as u8);
            }
        }

        let to = std::env::temp_dir().join("carving.ppm");
        std::fs::write(&to, out).unwrap();
        eprintln!("WROTE {}", to.display());
    }
}

/// The piers along the landing's parapet, and the railing between them.
///
/// **A kerb you can count along.** Spec 0055's note on the photograph:
/// the parapet was one bar of grey from corner to corner, 0.62 high, and
/// a surface with nothing marking its length reads as one thing however
/// long it is. Piers at intervals in a warm stone, iron between them,
/// and the kerb becomes the plinth it already was.
///
/// **And it gives the landing a height.** At 0.62 you are standing at
/// the edge of a twenty-six metre drop behind something knee high, which
/// the walk tests say you cannot fall over and the eye does not believe
/// for a moment. The railing reaches `RAIL_HIGH`, which is a hand's
/// height, and you can still see over it because that is what the
/// landing is for.
/// **A pier stands through the railing and not under it.** At 0.30 on a
/// kerb of 0.62 its top came to 0.92 and the rail runs at 1.05, so the
/// iron passed over every pier and what the eye read was a railing with
/// some red blocks behind it. In the photograph the stone is the tall
/// thing and the iron stops at it, which is also what holds a railing
/// up.
/// **And it is sunk into the kerb rather than stood on it.** A pier is
/// wider than the parapet it marks, so its underside oversails the kerb
/// by three centimetres each side and those two strips share a plane
/// with the kerb's own top. Two drawn faces in one plane is the fault
/// this building has found eight times. Sunk by `PIER_SINKS` the
/// underside is inside the kerb and there is nothing to fight.
pub const PIER_SINKS: f32 = 0.02;
pub const PIER_WIDE: f32 = 0.46;
pub const PIER_UP: f32 = 1.16;
pub const PIER_CAP: f32 = 0.10;
pub const RAIL_HIGH: f32 = 1.05;
pub const BALUSTER: f32 = 0.055;

/// And the stone is the tall thing, which is checked where the numbers
/// are rather than in a test.
///
/// **A test comparing two constants is a test of nothing at run time.**
/// Clippy says so and it is right: these are known when the file is
/// compiled, so the place to refuse them is there. Change either number
/// the wrong way and the build stops.
const _: () = assert!(
    PIER_UP + PIER_CAP > RAIL_HIGH + BALUSTER,
    "a pier has to stand through the railing it carries, not under it"
);

/// How far apart the balusters are, centre to centre.
///
/// **Close enough to read as a railing from the foot of the deck.** At a
/// hundred metres a bar every half metre is a grey smear and a bar every
/// 0.14 is a line somebody drew, which is what the photograph's is. It
/// costs a draw each and they are the cheapest thing in the building.
pub const BALUSTER_STEP: f32 = 0.14;

/// Each run of the landing's parapet, as the line it follows: where it
/// starts, where it ends, and how high the kerb under it is.
///
/// Taken off `landing` rather than written again, so a parapet that
/// moves takes its railing with it.
pub fn parapet_runs(reaches: f32, far: f32) -> Vec<(Vec3, Vec3)> {
    // **The finished landing's only.** The head of the work carries the
    // same slab and the same stone kerb, and no ironwork: a railing with
    // piers and bars is what a mason puts up once the span is standing,
    // and the working end is where the work has got to.
    if far < 1.0 {
        return Vec::new();
    }

    // **The far wall and the sides, and not spec 0327's returns.** A
    // return is a half metre of stone taking the rail round a corner the
    // balustrade already ends at with a pier of its own.
    landing_stone(reaches, far)
        .into_iter()
        .skip(1)
        .chain(landing_sides(reaches, far))
        .map(|box_| {
            let (low, high) = (box_.min, box_.max);
            let along_x = high.x - low.x > high.z - low.z;
            let middle = box_.center();

            if along_x {
                (
                    vec3(low.x, high.y, middle.z),
                    vec3(high.x, high.y, middle.z),
                )
            } else {
                (
                    vec3(middle.x, high.y, low.z),
                    vec3(middle.x, high.y, high.z),
                )
            }
        })
        .collect()
}

/// A pier standing on the parapet: the foot of it, which is a little
/// inside the kerb's top.
///
/// One at each end of every run, so two runs meeting at a corner put a
/// pier on the corner rather than leaving the two railings to meet in
/// mid air.
pub fn piers(reaches: f32, far: f32) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::new();

    for (from, to) in parapet_runs(reaches, far) {
        for end in [from, to] {
            let foot = end - Vec3::Y * PIER_SINKS;

            if !out.iter().any(|at| at.distance(foot) < PIER_WIDE) {
                out.push(foot);
            }
        }
    }

    out
}

/// And the balusters, as the middle of each one.
///
/// **Laid out from the middle of a run outward**, so the gaps either end
/// are equal and a run that changes length does not slide every bar
/// along it.
///
/// **And cleared against the piers rather than against the run's own
/// ends.** Two runs meeting at a corner have ends 0.24 apart and share
/// one pier, so a bar kept clear of its own run's end still stood inside
/// the stone of the other run's. `no_baluster_stands_inside_a_pier`
/// found it. The piers are placed first and the iron fits between them,
/// which is both the order a mason works in and the only way the two
/// cannot disagree.
pub fn balusters(reaches: f32, far: f32) -> Vec<Vec3> {
    let piers = piers(reaches, far);
    let clear = (PIER_WIDE + BALUSTER) * 0.5;
    let mut out = Vec::new();

    for (from, to) in parapet_runs(reaches, far) {
        let along = to - from;
        let fits = (along.length() / BALUSTER_STEP) as u32;
        let spread = fits as f32 * BALUSTER_STEP;
        let way = along.normalize_or_zero();
        let middle = (from + to) * 0.5;

        for n in 0..=fits {
            let at = middle + way * (n as f32 * BALUSTER_STEP - spread * 0.5);
            let inside = piers
                .iter()
                .any(|pier| (at.x - pier.x).abs() < clear && (at.z - pier.z).abs() < clear);

            if !inside {
                out.push(at);
            }
        }
    }

    out
}

#[cfg(test)]
mod railing_tests {
    use super::*;
    use crate::trail::Asked;

    const REACHES: f32 = 20.0;

    fn done() -> Trail {
        let mut trail = Trail::new();

        for one in Asked::every() {
            trail.gave(*one);
            trail.lay_one();
        }

        trail
    }

    /// Spec 0055: a pier at every end of every run, and one where two
    /// runs meet rather than two in the same place.
    ///
    /// **Six and not eight.** The landing's parapet is four runs with
    /// eight ends, and two pairs of those ends are the same corner. A
    /// pier drawn twice is a pier with a face in its own plane.
    #[test]
    fn a_corner_has_one_pier_and_not_two() {
        let piers = piers(REACHES, reach(&done()));

        assert_eq!(piers.len(), 6, "four runs, eight ends, two corners shared");

        for (n, one) in piers.iter().enumerate() {
            for other in piers.iter().skip(n + 1) {
                assert!(
                    one.distance(*other) > PIER_WIDE,
                    "two piers at {:?} and {:?} overlap",
                    one,
                    other
                );
            }
        }
    }

    /// Spec 0014: and its underside is not in the plane of the kerb's top.
    #[test]
    fn a_pier_is_sunk_into_the_kerb_it_stands_on() {
        let top = top(REACHES).y + RAIL_UP;

        for at in piers(REACHES, reach(&done())) {
            assert!(
                at.y < top - 1e-3,
                "a pier foot at {:.3} sits in the plane of the kerb top at {:.3}",
                at.y,
                top
            );
        }
    }

    /// Spec 0055: every baluster stands between two piers and none in one.
    #[test]
    fn no_baluster_stands_inside_a_pier() {
        let piers = piers(REACHES, reach(&done()));

        for bar in balusters(REACHES, reach(&done())) {
            for pier in piers.iter() {
                let apart = glam::vec2(bar.x - pier.x, bar.z - pier.z).abs();

                assert!(
                    apart.x > (PIER_WIDE + BALUSTER) * 0.5 - 1e-3
                        || apart.y > (PIER_WIDE + BALUSTER) * 0.5 - 1e-3,
                    "a baluster at {:?} stands inside the pier at {:?}",
                    bar,
                    pier
                );
            }
        }
    }
}

#[cfg(test)]
mod chisel_tests {
    use super::*;

    /// What the carving comes to on screen at an hour, which is the
    /// colour times the fill the engine multiplies it by.
    fn on_screen(share: f32) -> glam::Vec3 {
        let since = crate::sky::when(share);

        alight(since, crate::world::standing()).truncate()
            * crate::sky::filled(since, crate::world::standing())
    }

    /// Spec 0054: and it burns hardest in the dark.
    ///
    /// **Written because it was backwards and read as right.** Every
    /// number round `alight` says the carving burns at night, and the
    /// fill the engine multiplies the colour by falls faster than those
    /// numbers rise: at midnight the carving was a third of white and at
    /// noon it was past it. Nothing in the arithmetic looked wrong,
    /// because the half that undid it lived in the shader.
    #[test]
    fn the_carving_burns_brightest_at_night() {
        let noon = on_screen(0.25).max_element();
        let dusk = on_screen(0.5).max_element();
        let midnight = on_screen(0.75).max_element();

        assert!(
            midnight > dusk && dusk > noon,
            "the carving comes to {:.2} at noon, {:.2} at dusk and {:.2} at \
             midnight, which is not a thing that burns in the dark",
            noon,
            dusk,
            midnight
        );

        // and past one, which is the whole of what a glow is here: a
        // channel clipped at the top of the canvas with its own colour
        // round it. Under one is a painted mark.
        assert!(
            midnight > 2.0,
            "at midnight the carving comes to {:.2}, which is lit like any \
             other paint",
            midnight
        );
    }

    /// Spec 0054: the glow round a cut carries the ember's colour and
    /// the cut itself does not.
    ///
    /// **Because the canvas clips and cannot tell them apart.** Past one
    /// every channel comes out the same white, so a glow that is gold in
    /// the groove and orange at its edge has to say so in the picture.
    /// Writing the skirt white is one line and leaves a pale wash round
    /// the runes that reads as fog.
    #[test]
    fn the_glow_round_a_cut_is_warmer_than_the_cut() {
        let cut = carving();
        let pixels = &cut.levels[0].pixels;
        let mut whole = None;
        let mut skirt = None;

        // **Above the name, because a part covered texel is not always a
        // skirt.** This read the whole picture and called anything between
        // the two alphas skirt. The name is cut after the halo now, so its
        // holes survive `HALO_OUT`, and that leaves its own antialiased
        // edges part covered and white: a cut, not a glow, and the last
        // one the scan met. What carries a skirt is the ribbon, and the
        // ribbon is everything above the lettering.
        let lettering = (CARVED as f32 * (LATIN_FOOT + LATIN_TALL * FACE_SQUEEZE)) as u32;

        for i in 0..((CARVED - lettering) * CARVED) as usize {
            let (red, green, alpha) = (pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 3]);

            match alpha {
                255 => whole = Some((red, green)),
                a if a > 16 && a < 64 => skirt = Some((red, green)),
                _ => (),
            }
        }

        let whole = whole.expect("nothing was cut whole");
        let skirt = skirt.expect("nothing carries a faint skirt");

        assert_eq!(whole, (255, 255), "a texel cut whole is not white");
        assert!(
            skirt.1 < whole.1 / 2,
            "the skirt's green is {} against the cut's {}, so the glow is \
             the same colour as what it comes off",
            skirt.1,
            whole.1
        );
    }

    /// Spec 0054: the carving has edges and not steps.
    ///
    /// **Because the blockiness was the alpha and not the width.** Every
    /// texel the chisel touched was written at 255 and every one it
    /// missed stayed at nought, so a stroke at any angle but a right one
    /// came out a staircase. Jake read the stone and said so. A part
    /// covered texel says how much of it was cut now, which the blended
    /// pass `aim::RUNE_GLAZE` puts the face in can actually show.
    ///
    /// Asked of the picture, because that is where the fault was. The
    /// same change made to the two width constants and checked against
    /// each other passed while altering nothing.
    #[test]
    fn the_carving_is_cut_with_edges_and_not_steps() {
        let cut = carving();
        let pixels = &cut.levels[0].pixels;
        let mut soft = 0;
        let mut hard = 0;

        // **Over what the halo can reach, which is the trap this test
        // fell into first.** `halo` lays a soft skirt round everything
        // cut, so part covered texels exist whether or not a stroke has
        // an edge, and the first version of this passed its own control.
        // The skirt tops out at `255 * HALO`, so anything above that and
        // short of solid came off a chisel.
        let skirt = (255.0 * HALO) as u8;

        for i in 0..(CARVED * CARVED) as usize {
            match pixels[i * 4 + 3] {
                255 => hard += 1,
                a if a > skirt => soft += 1,
                _ => (),
            }
        }

        assert!(hard > 0, "nothing was cut at all");

        // **Against the length of an edge and not the area inside it.**
        // This asked for a tenth as many part cut as cut whole, which
        // compares a perimeter with an area: raising `CARVED` four times
        // multiplies the inside by sixteen and the edge by four, and the
        // test failed on a picture that had got better. A row of the
        // face is a perimeter-sized number and holds at any resolution.
        assert!(
            soft > CARVED as usize,
            "{} texels are part cut against {} cut whole, which is a \
             picture drawn in steps",
            soft,
            hard
        );
    }

    /// And the writing is cut finer than the ribbon round it.
    ///
    /// **A width is a distance now.** It used to be a whole number of
    /// texels, so 0.0085 against 0.0115 was 1.09 against 1.47, both
    /// rounded to 2, and the two chisels were one. Nothing quantises it
    /// any more, so the only thing to hold is the order, and the place
    /// to hold that is where the numbers are.
    const _: () = assert!(
        RUNE_STROKE < STROKE,
        "the writing inside the ribbon is the finer work"
    );
}
