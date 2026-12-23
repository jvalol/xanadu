//! The gold cloud Valhalla stands in. Spec 0297.
//!
//! **Jake, having asked for the height first:** *surround it with godly
//! glowing gold clouds, give the aura of absolute peace and perfection,
//! glory, etc.*
//!
//! **Its own cloud and not the weather's.** The sky has three decks of it
//! already, at three hundred, five hundred and fifty and a thousand metres
//! over the ground, which spec 0140 hangs on shells round the world.
//! Valhalla stands six hundred up, over the first two of those and under
//! the third, so the weather's own cloud is not out of reach from up here:
//! it is level with the place. What rules it out is the hour and not the
//! height. So this is cloud that belongs to the place rather than to the
//! hour, the way the hall's own fire is its light and the painted ceiling
//! is its sky.
//!
//! **It read the other way round until the bridge became an arc.** It had
//! Valhalla a hundred metres up a flight at sixty one degrees, with the
//! lowest deck three times higher than the place and the real cloud
//! somewhere stairs could not reach. Six hundred over a run of eleven
//! hundred is a climb of forty five degrees that ends over two of the
//! three.
//!
//! **Lit by nothing.** Colour is an unclamped multiplier in this engine and
//! anything over one glows with no light on it, which is the cellar's neon
//! at 3.2 and the rainbow's bands at 2.0. Gold over one is the whole of why
//! this reads as glory rather than as weather: a cloud the sun lights goes
//! grey when the sun goes down, and the thing at the top of the bridge is
//! not supposed to have an hour.
//!
//! **A floor and a wall and no roof.** What is wanted is the steading
//! standing on cloud with more of it banked round the edges, so that from
//! the field you see gold at the top of the rainbow and from the landing you
//! see the world through a gap in it. A lid over the top would make a room
//! of the sky, which is the opposite of the feeling asked for.

use glam::{vec3, Vec3};

/// How far out the cloud reaches, in shares of Valhalla's own half-width.
///
/// **A disc and not a ring.** The first build of this stood eleven heaps
/// of cloud at even angles round the lip, which from the foot of the
/// bridge, where you see the whole thing face on and small, read as a
/// zodiac: a wheel of countable signs with the place in the middle of it.
/// Jake named it on the first look. What a ring is, is a shape, and a
/// shape has a middle you look through. So the cloud fills a disc out to
/// here and under the place as well, and the only part of it that is a
/// ring is where it stands highest.
///
/// **Twenty and not twelve, because the far bank had to go somewhere.**
/// [`PILES`] stands the outside of this up, and a crest wants to be far
/// from the one person standing on the landing and near to the one in the
/// field. Those pull the same number opposite ways, and the reach is what
/// buys both: out here the crest is three hundred metres from the landing,
/// where it reads as hills, and still only nine hundred and fifty from an
/// eye at the foot of the bridge, where it reads as the top of the world.
/// At twelve there was no height that did both, measured.
///
/// **And it stops short of the arc on purpose.** Three hundred and
/// eighty-four metres out is seven hundred and seventy along the bridge,
/// which is past the arc's own crest, so the deck climbs into the bank
/// rather than running under a shelf of it. Wider than this and the last
/// third of the walk is spent under gold with the field seen through it.
pub const REACH: f32 = 24.0;

/// The gold as a body of air rather than five thousand billboards. Spec
/// 0157, and engine spec 0157 for the shell it is handed on.
///
/// **A disc and not a band round the world**, which is the whole of what
/// the engine had to learn to take this: the weather's shell is every
/// point at a height, and this one is every point at a height within
/// [`body_reach`] of the place. Beyond that fifth it fades, so there is
/// no edge to find.
///
/// **And its own light**, per spec 0298 and Jake again on 2026-12-23: the
/// gold glows at every hour, so the shell is handed no sun and the march
/// toward one is never walked. That is also most of what a second cloud
/// would have cost.
///
/// How far below [`middle`] the floor stands, and how thick it is. The
/// billboards sat [`UNDER`] below the place and [`TALL`] thick, rising to
/// [`PILES_THICK`] at the crest; a body wants rather more than fourteen
/// metres to be a body, so these are its own numbers and are meant to be
/// looked at.
pub const BODY_UNDERFOOT: f32 = 6.0;
pub const BODY_THICK: f32 = 220.0;

/// How far the band climbs by the edge of its reach.
///
/// **This is [`PILES`] said to a body.** The billboards piled two hundred
/// and sixty metres up at the crest, which is what you look over from the
/// landing and what reads as the top of the world from the field. A band
/// that does not climb is a lid: the first build of this stood level at
/// the yard's own height and fogged the whole frame gold from the
/// landing, hall, tree, bridge and all.
pub const BODY_BANKS: f32 = 380.0;

/// How far the field is stretched over the world, in metres a turn.
///
/// **Smaller than the weather's eleven hundred**, because this is a few
/// hundred metres across in all and a field stretched wider than the
/// cloud it shapes gives one lump and no shape at all.
pub const BODY_ACROSS: f32 = 520.0;

/// How much of its shell is cloud, and how much of a ray a unit of the
/// field takes.
pub const BODY_COVER: f32 = 0.82;
pub const BODY_DENSE: f32 = 0.07;

/// How much of [`GOLD`] the body sends back.
///
/// **Just over one, and the ratio is the whole of it.** [`GOLD`] is 2.55
/// red to 1.46 green to 0.46 blue, and a body sends back what it is
/// handed: at three quarters every channel but blue clipped and the cloud
/// came out pale cream with a peach edge. Scaled so red sits a little over
/// one, the ratio survives on the screen and the thing is gold, while the
/// part over one still glows the way the lumps did.
pub const BODY_GOLD: f32 = 0.42;

pub fn body_reach() -> f32 {
    told("GLORY_REACH").unwrap_or(BODY_REACH)
}

/// How far out the body holds, in metres.
///
/// **Its own number and not [`REACH`]'s.** That one is in shares of the
/// lip, which comes to four hundred and sixty metres, and the billboards
/// read far wider than that: `bank` rounds their footprint off as it goes
/// out, widens each lump with its distance, and piles them
/// [`PILES`] high at the crest, so what the eye reads is well past where
/// the last one stands. A body has none of that. Measured against the
/// billboards from the foot of the bridge, this is where the two agree.
pub const BODY_REACH: f32 = 900.0;

/// The four of these a run may be told from the outside, for looking at
/// one number at a time without a rebuild.
pub fn body_banks() -> f32 {
    told("GLORY_BANKS").unwrap_or(BODY_BANKS)
}

pub fn body_thick() -> f32 {
    told("GLORY_THICK").unwrap_or(BODY_THICK)
}

pub fn body_across() -> f32 {
    told("GLORY_ACROSS").unwrap_or(BODY_ACROSS)
}

pub fn body_dense() -> f32 {
    told("GLORY_DENSE").unwrap_or(BODY_DENSE)
}

pub fn body_cover() -> f32 {
    told("GLORY_COVER").unwrap_or(BODY_COVER)
}

pub fn body_gold() -> f32 {
    told("GLORY_GOLD").unwrap_or(BODY_GOLD)
}

fn told(name: &str) -> Option<f32> {
    std::env::var(name).ok().and_then(|one| one.parse().ok())
}

/// Where the bank stands highest, and where it has fallen back to the
/// floor, in the same shares.
///
/// Inside `1.0` is under the ground, so the lift starts at the lip. The
/// peak is just outside it, which is what you look over from the landing,
/// and from there it falls away for a further two thirds of the reach.
pub const BANKS_AT: f32 = 1.3;
pub const BANKS_TO: f32 = 2.0;

/// Where the far bank crests, in the same shares, and how far it stands
/// over the floor there.
///
/// **Because an arch is higher than what it arrives at.** Jake, looking up
/// the rainbow from the field on 2026-12-15: *they look like they're only
/// halfway up the bridge.* They did, and the cloud was not the reason. The
/// arc's apparent crown is six hundred and twenty-five metres along, and
/// from the foot it reads twenty-five degrees above the horizon, while
/// Valhalla at the far end reads fifteen: the crown is nearer by four
/// hundred and seventy-five metres and wins on angle, and the ball takes a
/// further hundred and eighty-eight off the far end by falling away under
/// it. Eight rises and runs were measured and every one of them put the
/// end six to twelve degrees under the crown. There is no arc that arrives
/// level and does not arch over the place it arrives at, seen from the
/// other end of itself.
///
/// So it is the cloud that moves. Past [`BANKS_TO`] the floor climbs again
/// instead of lying flat, to here, and from the field that puts gold over
/// the top of the arc: the bridge is seen climbing into the heavens rather
/// than over them. Seventy-five metres is the small end of what does it.
/// The gold's top read 21.7 degrees against the crown's 25.4, and the near
/// rim of the bank stands about nine hundred and fifty metres from an eye
/// at the foot, so sixty-one metres is level and this clears it.
///
/// **And not a metre more than that, because of the other end of the
/// walk.** The crest is two hundred and fifty-five metres out from the
/// landing, so seventy-five metres of it reads sixteen degrees from up
/// there, which is just inside the near ring's own eighteen. Raise it and
/// the far bank climbs out from behind the ring and closes the sky, which
/// is the lid this was written not to have. The two ends of the bridge
/// want opposite things of this number and it sits where they meet.
pub const PILES_AT: f32 = 16.0;
pub const PILES: f32 = 260.0;

/// And how much thicker the slab of it is at the crest than on the floor.
///
/// **A sheet bent upward is still a sheet.** The first build of this
/// raised the floor and left the mass [`TALL`] thick all through, so the
/// far bank came out as a bowl of gold foil: a rim with a lit edge and
/// nothing inside it. What a cloud bank has that a bent sheet has not is
/// depth, and the depth is what the light rolls about in.
pub const PILES_THICK: f32 = 80.0;

/// How far the bank stands over the floor at its peak.
///
/// **Enough to be a shore and not a wall.** The mass of it at the lip
/// comes to about the height of the yard and its topmost lumps a few
/// metres over, so from the landing you see the world past it rather than
/// a hedge. A lid over the top would make a room of the sky, which is the
/// opposite of the feeling asked for.
pub const RISES: f32 = 9.0;

/// How far under the ground the floor of it lies.
///
/// Deep enough that a lump at the top of the floor, drawn `WIDE` across,
/// still laps the underside of the ground rather than coming through the
/// yard.
pub const UNDER: f32 = 14.0;

/// How thick the cloud is, from its floor to its top.
pub const TALL: f32 = 14.0;

/// How many lumps the whole of it is.
///
/// **Scattered and not arranged.** Each one takes its own angle from its
/// own seed rather than from its place in a list, so there is no spacing
/// to be even and nothing to count. That is the whole of the fix for the
/// zodiac: the lumps did not need to be softer or more numerous, they
/// needed to stop being eleven of anything.
///
/// **Twice what it was, for twice the bank.** [`PILES`] gave the outside of
/// this eighty metres of thickness where it had fourteen, and [`REACH`]
/// spread it over two and a half times the ground. Held at 2600 the crest
/// came out as separate puffs with sky between them.
pub const LUMPS: usize = 5200;

/// How wide a lump is drawn, in metres.
pub const WIDE: f32 = 10.5;

/// How much a lump's width may vary either way.
pub const WIDE_BY: f32 = 0.45;

/// And how much wider a lump gets for each share of the reach it stands
/// out.
///
/// **Because the far half of this is seen from a thousand metres under
/// it.** Lumps of one size over a bank two hundred metres across are
/// confetti from the ground and coarse from the landing, and the two
/// complaints are about the same number. Fine where you walk past them,
/// broad where the only eye on them is at the foot of the bridge.
///
/// **Said against the reach, so it moved when [`REACH`] did.** At 0.35 a
/// lump at the old rim came out four and a half times its own width; at a
/// reach of twenty the same number made it eight, which is a sixty metre
/// puff and reads as one cauliflower rather than a bank of cloud. This
/// keeps the rim's lumps about the size they were, which is what the
/// number was ever about.
pub const WIDENS: f32 = 0.18;

/// How long the bank takes to go once round, in seconds.
///
/// **Slow enough to be weather and not a carousel.** Two minutes for a
/// disc a hundred and twenty metres across is about two metres a second at
/// the rim, which is a drift you notice only by looking away and back.
/// Spec 0129's note about the pond applies: what makes a still thing read
/// as alive is that it is not quite still.
pub const TURNS_IN: f32 = 120.0;

/// How far a lump rises and falls as the bank turns, and how many times
/// over one turn.
pub const SWELLS: f32 = 1.6;
pub const SWELLS_OVER: f32 = 3.0;

/// The gold itself, which glows because it is over one.
///
/// **Warm rather than yellow.** A cloud lit from inside by something
/// golden is not the colour of gold paint: the light that gets through a
/// drop of water comes out long, so the red runs ahead of the green and
/// the blue is most of the way gone. Written as the rainbow's bands are,
/// off what the colour is rather than off a swatch.
pub const GOLD: Vec3 = vec3(2.55, 1.46, 0.46);

/// How much darker the underside of the bank is than its top.
///
/// Not nought, because a mass with no shading in it is a flat shape
/// whatever colour it glows, and that is the paper collage again. Not much,
/// because what is under it is lit by it rather than hidden from it.
pub const UNDERSIDE: f32 = 0.30;

/// How solid a lump is drawn.
///
/// **Thin, because they lap.** Any line through the mass crosses a dozen
/// of these, and at anything like a solid alpha the result is a wall of
/// gold with a hard edge.
pub const ALPHA: f32 = 0.20;

/// How much thinner the outermost lumps of a body are than its middle.
///
/// What wisps is the outside of a cloud, per spec 0140's own note: a mass
/// whose every lump hides the same share of what is behind it has one
/// density and a hard silhouette, which is a solid.
///
/// **Nearly all the way to nothing, because this one ends in mid air.**
/// The sky's decks run to the horizon and never show you an edge. This is
/// a raft two hundred metres across with sky all round it, so the edge is
/// the whole of what you see of its shape, and at anything less than this
/// it stopped dead rather than feathering.
pub const WISPS: f32 = 0.92;

/// How wide a berth the cloud gives the way in, in metres.
///
/// **Because the cloud turns and the bridge does not.** The whole disc
/// goes round once every two minutes and the deck arrives from the east,
/// so sooner or later some of it is exactly where you walk. A gap cut in
/// the cloud would turn away with the cloud; what holds is a rule about
/// the corridor rather than about the cloud, so whatever is passing is
/// what gives way.
///
/// **It fades and it does not move.** The first of these moved the lump
/// instead, clamping it to the deck's own height where it stood over the
/// corridor. Jake, looking up the deck from the foot, where that corridor
/// is the whole middle of the view: *the foreground clouds snap in and
/// out of existence. They should not do that, fade, like clouds do.* The
/// deck stands at eighty-six degrees, so three quarters of the way down
/// it is only a few hundred metres up, and a lump drifting in over it did
/// not duck by three metres. It fell seven hundred, in one frame, and was
/// gone. Nothing has to move for this: a lump nearer the deck than this
/// is thinner for it, and one on the deck is not there at all.
pub const CLEARS: f32 = 16.0;

/// The seed the eight outlines are cut from.
pub const FACES_FROM: u32 = 0x60_1D;

/// One lump of it: where it stands, how wide, which of the eight faces it
/// wears, and how far out of its own body it is.
pub struct Lump {
    pub at: Vec3,
    pub wide: f32,
    pub face: usize,
    /// Nought in the thick of the mass and one at its outside, which is
    /// what [`WISPS`] reads.
    pub out: f32,
    /// Minus one under the bank and plus one over it, which is what
    /// [`UNDERSIDE`] reads.
    pub up: f32,
    /// One well clear of the way in and nought standing on it, which is
    /// what [`CLEARS`] reads. Worked out here rather than at the draw
    /// because it wants the whole deck walked, and the deck is the same
    /// for every lump in a frame.
    pub clear: f32,
}

/// How many points of the deck a lump's clearance is measured against.
///
/// **Walked and not solved.** The deck is a cosine ease: flat at the
/// foot, eighty-six degrees through the middle, level again over the last
/// seventh. The first fade asked it for its height at the lump's own x,
/// and at eighty-six degrees two metres of x is forty metres of deck, so
/// that point is nowhere near the nearest one and lumps four fifths of
/// the way up came out clear while you stood inside them. There is no
/// cheap inverse of a curve like that worth trusting. A hundred and
/// twenty-eight points puts them seven metres apart at the steepest of
/// it, which is inside [`CLEARS`].
const WALKED_AT: usize = 128;

/// Where the middle of the bank is: the middle of Valhalla's ground, hung
/// `UNDER` below it.
///
/// **Read off `valhalla::at` and not written again.** The place has moved
/// once already, from twenty six metres up to a hundred, and it moved by
/// one number because everything out here asks that one. Spec 0296.
pub fn middle(reaches: f32) -> Vec3 {
    crate::valhalla::at(reaches) - Vec3::Y * UNDER
}

/// A number from a seed, which is the same shuffle the rest of the
/// building uses.
fn rolled(seed: u32) -> f32 {
    let mut n = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    n ^= n >> 15;
    n = n.wrapping_mul(0x2545_F491);
    n ^= n >> 13;

    (n & 0xFF_FFFF) as f32 / 0xFF_FFFF as f32
}

/// How high the cloud's floor stands at a given share of the reach: nought
/// under the ground, most at [`BANKS_AT`], and nought again past
/// [`BANKS_TO`].
///
/// **Its own function because three things ask it.** The draw asks it for
/// every lump, the test that nothing stands in the yard asks it, and the
/// test that you can see out over it asks it. Written at any one of those
/// it would be a second account of where the cloud's top is.
pub fn lift(out: f32) -> f32 {
    let turns = match out < BANKS_AT {
        true => (out - 1.0) / (BANKS_AT - 1.0),
        false => (BANKS_TO - out) / (BANKS_TO - BANKS_AT),
    };

    RISES * turns.clamp(0.0, 1.0) + PILES * piled(out)
}

/// How much of the far bank's own height a given reach has standing under
/// it: nought on the floor, one at [`PILES_AT`], and nought again at the
/// rim.
///
/// **One account of the hump, because two things stand on it.** The floor
/// climbs by it and the slab thickens by it, and those are the same hump
/// seen twice rather than two shapes that happen to agree. Written at both
/// ends, a change to one would tilt the bank without thickening it, which
/// is the gold foil again.
///
/// Rounded at both ends rather than straight, so the floor leaves flat and
/// the crest is a brow and not a ridge.
fn piled(out: f32) -> f32 {
    let along = match out < PILES_AT {
        true => (out - BANKS_TO) / (PILES_AT - BANKS_TO),
        false => (REACH - out) / (REACH - PILES_AT),
    }
    .clamp(0.0, 1.0);

    along * along * (3.0 - 2.0 * along)
}

/// How thick the slab of cloud is at a given share of the reach.
pub fn thick(out: f32) -> f32 {
    TALL + PILES_THICK * piled(out)
}

/// The whole bank at a moment.
///
/// **Built each frame rather than kept.** It is [`LUMPS`] lumps of
/// arithmetic, which is nothing beside the field's own trees, and a kept
/// one would be a second account of where the cloud is that has to be told
/// when the place moves.
pub fn bank(reaches: f32, since: f32) -> Vec<Lump> {
    let middle = middle(reaches);
    let turned = since / TURNS_IN * std::f32::consts::TAU;
    let along = crate::valhalla::SPAN * 0.5;
    let across = crate::valhalla::DEEP * 0.5;
    let way_in = way_in(reaches);
    let mut out = Vec::with_capacity(LUMPS);

    for lump in 0..LUMPS {
        let seed = lump as u32;
        let (a, b, c, d) = (
            rolled(seed),
            rolled(seed ^ 0x51A7),
            rolled(seed ^ 0xC19B),
            rolled(seed ^ 0x9E37),
        );

        // **The angle is rolled and not counted.** Nothing here is the
        // nth of anything, so there is no step between neighbours for the
        // eye to find.
        let round = a * std::f32::consts::TAU + turned;
        // and the reach is rolled flat, which puts more of them inward
        // than outward because the room out there is wider: a floor under
        // the place that feathers away rather than a band round it
        let far = b * REACH;
        // where in the thickness this one sits, nought at the floor and
        // one at the top
        let up = c;
        let high = middle.y + lift(far) + (up - 0.5) * thick(far);
        // and it breathes, each lump at its own place in the swell so the
        // mass rolls rather than pulsing
        let swell = (round * SWELLS_OVER + d * std::f32::consts::TAU).sin() * SWELLS;

        // **The ground's own box near it, a circle away from it.** An
        // ellipse drawn inside the rectangle falls short of the corners
        // by a third, and cloud scaled that way stood proud of the lip
        // while still over the yard, so at the lip this is the distance
        // to the ground's own edge at this angle. Held all the way out it
        // draws a rectangle in the sky, which from the foot of the bridge
        // is a gold box: the first fix for the zodiac traded a wheel for
        // a crate. So it rounds off as it goes, and the far half of it
        // knows nothing about the shape of what it stands under.
        let box_ = (across / round.cos().abs().max(1e-3)).min(along / round.sin().abs().max(1e-3));
        let edge = box_ + ((across * along).sqrt() - box_) * ((far - 1.0) / 1.5).clamp(0.0, 1.0);
        let at = vec3(
            middle.x + round.cos() * edge * far,
            high + swell,
            middle.z + round.sin() * edge * far,
        );
        let wide = WIDE * (1.0 + (d - 0.5) * 2.0 * WIDE_BY) * (1.0 + far * WIDENS);

        out.push(Lump {
            at,
            wide,
            face: seed as usize,
            // **What wisps is the top of it and the rim past the
            // crest**, and the rim alone rather than everything outward
            // of the middle. Measured off the reach as a whole, the far
            // bank's own mass was the far half of the disc, so piling it
            // up made a wall of wisp: Jake, on the first look at the
            // bowl, had a crest the colour of the sky behind it. The
            // outside of this cloud is its top, its brow and whatever
            // lies past [`PILES_AT`]; the slope up to the crest is the
            // thick of it and is drawn as such.
            out: (up).max(((far - PILES_AT) / (REACH - PILES_AT)).clamp(0.0, 1.0)),
            up: (up - 0.5) * 2.0,
            // and it gives way to the way in, per `CLEARS`
            clear: clear_of(&way_in, at, wide),
        });
    }

    out
}

/// Where the way in runs, as points to measure against.
///
/// **The corridor is the deck's own width and not a guess.** Two readings
/// of how wide the way in is would come apart the first time either moved,
/// and `bridge::WIDE` is already the one the kerbs and the carry both ask.
fn way_in(reaches: f32) -> Vec<Vec3> {
    let foot = crate::bridge::foot(reaches);

    (0..=WALKED_AT)
        .map(|step| {
            let along = step as f32 / WALKED_AT as f32;

            vec3(
                foot.x - along * crate::bridge::RUN,
                crate::bridge::high(along, 1.0),
                foot.z,
            )
        })
        .collect()
}

/// How much of a lump is left, by how near it stands to the way in: one
/// well clear of the deck and nought on it.
fn clear_of(way_in: &[Vec3], at: Vec3, wide: f32) -> f32 {
    let off = way_in
        .iter()
        .map(|on| {
            // **The deck's width comes off the across and not the along.**
            // You can stand anywhere between the kerbs, so a lump level
            // with the deck and two metres to the side of its middle is
            // still standing on it.
            let across = ((at.z - on.z).abs() - crate::bridge::WIDE * 0.5).max(0.0);

            vec3(at.x - on.x, at.y - on.y, across).length()
        })
        .fold(f32::MAX, f32::min);

    // **Measured from the lump's own edge and not its middle.** A lump is
    // up to fifty metres across out at the reach, so one whose middle
    // clears the deck by thirty still has the deck inside it.
    ((off - wide * 0.5) / CLEARS).clamp(0.0, 1.0)
}

/// What a lump is drawn in: the gold, darkened under and thinned at the
/// rim.
///
/// **One account of both, because the two are the same question asked of
/// the two axes.** Written at the draw site they would be two more numbers
/// in a file that already has the colour.
pub fn worn(lump: &Lump) -> (Vec3, f32) {
    let shade = 1.0 - UNDERSIDE * (-lump.up).max(0.0);
    let alpha = ALPHA * (1.0 - WISPS * lump.out) * lump.clear;

    (GOLD * shade, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REACHES: f32 = 20.0;

    /// It stands round the place rather than on it.
    ///
    /// **Because cloud where you walk is fog.** The steading is a hall and
    /// four outbuildings on a ground 46 by 32, and the thing asked for is
    /// the look of standing above a cloud deck. A lump inside the footprint
    /// is a golden blob in the middle of the yard.
    #[test]
    fn nothing_of_it_stands_where_you_walk() {
        let middle = crate::valhalla::at(REACHES);
        let (along, across) = (crate::valhalla::SPAN * 0.5, crate::valhalla::DEEP * 0.5);

        for since in [0.0f32, 17.0, 61.0, 119.0] {
            for lump in bank(REACHES, since) {
                let over = lump.at.y - middle.y;

                if over < 0.0 {
                    continue;
                }

                let (x, z) = ((lump.at.x - middle.x).abs(), (lump.at.z - middle.z).abs());

                assert!(
                    x > across || z > along,
                    "at {since}s a lump stands {:.1} over the ground and {:.1} by {:.1} \
                     from its middle, inside a floor of {:.1} by {:.1}",
                    over,
                    x,
                    z,
                    across,
                    along
                );
            }
        }
    }

    /// And it closes round the whole of it, with no gap to see the sky
    /// through at the lip.
    ///
    /// **Asked of the cloud and not of the picture.** What a gap looks
    /// like is a wedge of plain sky between two heaps, which is a thing to
    /// measure before it is a thing to look at.
    #[test]
    fn it_closes_all_the_way_round() {
        let middle = middle(REACHES);
        let lumps = bank(REACHES, 0.0);

        for step in 0..72 {
            let round = step as f32 / 72.0 * std::f32::consts::TAU;
            let way = vec3(round.cos(), 0.0, round.sin());
            let nearest = lumps
                .iter()
                .map(|lump| {
                    let off = lump.at - middle;
                    let beside = vec3(off.x, 0.0, off.z);
                    let along = beside.dot(way);

                    (beside - way * along).length() - lump.wide * 0.5
                })
                .fold(f32::MAX, f32::min);

            assert!(
                nearest < 0.0,
                "at {:.0} degrees round, the nearest lump misses the line by {:.1}",
                round.to_degrees(),
                nearest
            );
        }
    }

    /// And it is a disc and not a ring: there is cloud under the middle of
    /// the place, not only round its lip.
    ///
    /// **The zodiac test.** From the foot of the bridge you see the whole
    /// of this face on and small, and a ring at that distance is a wheel
    /// with the place in the middle of it, which is what Jake saw the
    /// first time. A ring has a hole and a hole has a shape. What is held
    /// here is that the middle is filled: every quarter of the footprint
    /// has cloud under it, so what you look up at from the ground is a
    /// mass rather than an outline.
    #[test]
    fn it_fills_its_own_middle() {
        let yard = crate::valhalla::at(REACHES);
        let (along, across) = (crate::valhalla::SPAN * 0.5, crate::valhalla::DEEP * 0.5);
        let lumps = bank(REACHES, 0.0);

        for (x, z) in [(0.5f32, 0.5f32), (-0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)] {
            let under = vec3(yard.x + across * x, 0.0, yard.z + along * z);
            let near = lumps
                .iter()
                .filter(|lump| {
                    let off = lump.at - under;

                    vec3(off.x, 0.0, off.z).length() < lump.wide * 0.5
                })
                .count();

            assert!(
                near >= 4,
                "only {near} lumps lie under the yard at {:.0} by {:.0} of its half-width, \
                 which is a ring rather than a floor",
                x,
                z
            );
        }
    }

    /// And you can see out over it from the landing.
    ///
    /// **The other half of the same number.** [`RISES`] has to be enough
    /// that the lip reads as a shore and little enough that it is not a
    /// hedge: the mass of it at the lip comes to about the height of the
    /// yard. Asked of [`lift`], which is what the draw asks too.
    ///
    /// **The five reaches at the end are where it lies flat, and they are
    /// not the same five they were.** Three of them are under the ground,
    /// where there is no bank of any kind; the other two are the feet of
    /// the far hump rather than open floor, since [`PILES`] stands between
    /// them. What they hold is unchanged: the lip you look over is the
    /// near ring and nothing else is standing in front of it.
    #[test]
    fn its_bank_is_a_shore_and_not_a_hedge() {
        let thick = lift(BANKS_AT) - UNDER;
        let tops = thick + TALL * 0.5;

        assert!(
            thick < 0.0,
            "the thick of the bank stands {:.1} over the yard, so you look at it \
             rather than over it",
            thick
        );
        assert!(
            (0.0..=6.0).contains(&tops),
            "the top of the bank comes to {:.1} against the yard, which is {}",
            tops,
            match tops < 0.0 {
                true => "under the lip and invisible from the landing",
                false => "a hedge",
            }
        );

        for out in [0.0f32, 0.5, 0.99, BANKS_TO, REACH] {
            assert!(
                lift(out) < 0.01,
                "the cloud stands {:.1} proud at {:.2} of the reach, \
                 where it is meant to lie flat",
                lift(out),
                out
            );
        }
    }

    /// Where an eye at the foot of the bridge sees a thing standing, in
    /// degrees over its own horizon.
    ///
    /// **Over its own and not over the world's.** A kilometre west the two
    /// are seventeen degrees apart, which is the whole size of the thing
    /// being measured here.
    fn reads(eye: Vec3, flat: Vec3) -> f32 {
        let up = crate::world::up_at(eye);
        let to = crate::world::placed(flat) - eye;
        let over = to.dot(up);

        over.atan2((to - up * over).length()).to_degrees()
    }

    /// Where the eye stands for the two that measure from the field: the
    /// walk up to the bridge, fifty metres short of the foot.
    fn from_the_field() -> Vec3 {
        let foot = crate::bridge::foot(REACHES);

        crate::world::placed(vec3(foot.x + 50.0, 1.53, foot.z))
    }

    /// The gold stands over the top of the bridge, seen from the field.
    ///
    /// **Which is not the top of the bridge.** The arc's highest point in
    /// the sky is six hundred metres along, not eleven hundred, because
    /// that part of it is nearer: see [`PILES`]. So this walks the deck for
    /// whatever reads highest and asks the bank to beat it, rather than
    /// comparing two heights, which is the arithmetic that said this was
    /// fine while Jake was looking at it being wrong.
    #[test]
    fn it_stands_over_the_top_of_the_arc() {
        let eye = from_the_field();
        let foot = crate::bridge::foot(REACHES);
        let mut crown = (0.0f32, -90.0f32);

        for n in 0..=220 {
            let metres = n as f32 * crate::bridge::RUN / 220.0;
            let deck = reads(
                eye,
                vec3(
                    foot.x - metres,
                    crate::bridge::high(metres / crate::bridge::RUN, 1.0),
                    foot.z,
                ),
            );

            if deck > crown.1 {
                crown = (metres, deck);
            }
        }

        // **And the gold it has to beat is the gold beside it**, not the
        // highest lump anywhere in the bank. What reads as the bridge
        // going over the heavens is one piece of deck with sky above it,
        // so the question is about a column of the picture: a bearing, not
        // a whole sky. Asked of the bank as a whole this went green with
        // the spike standing clear of the cloud in the render.
        let bearing = |flat: Vec3| {
            let to = crate::world::placed(flat) - eye;
            let up = crate::world::up_at(eye);
            let flat_to = to - up * to.dot(up);

            flat_to.z.atan2(flat_to.x)
        };
        let aimed = bearing(vec3(foot.x - crown.0, 0.0, foot.z));
        let top = bank(REACHES, 0.0)
            .iter()
            .filter(|lump| {
                let off = (bearing(lump.at) - aimed).abs();

                off.min(std::f32::consts::TAU - off) < 2.0f32.to_radians()
            })
            // **And the thick of it rather than the last wisp of it.** The
            // outermost lumps are half an alpha of nothing and sixty metres
            // across, so measured by where the geometry ends this cleared
            // the arc by two thirds of a degree while the render showed the
            // deck standing out of the top of the cloud. A lump drawn at
            // under half the bank's own alpha is not what anybody is
            // calling a cloud, and its middle is as high as it counts.
            .filter(|lump| worn(lump).1 >= ALPHA * 0.5)
            .fold(-90.0f32, |most, lump| most.max(reads(eye, lump.at)));

        assert!(
            top >= crown.1,
            "from the field the arc crests at {:.2} degrees, {:.0} metres along, \
             and the gold tops out at {:.2}, so the bridge is seen going over \
             the heavens rather than into them",
            crown.1,
            crown.0,
            top
        );
    }

    /// And there is still sky over you at the landing.
    ///
    /// **The other end of [`PILES`].** The crest is two hundred metres from
    /// where you arrive and nine hundred and fifty from an eye in the field,
    /// so every metre of it is worth five times as much up there as it is
    /// down here. The one above wants it high and this one wants it low,
    /// and between them the number has nowhere left to go, which is why
    /// both are written down.
    ///
    /// **And this one counts the last wisp of it where the one above counts
    /// only the thick.** The two are asking opposite questions of the same
    /// edge. A wisp between you and a deck lit at two and a half hides
    /// nothing, so it cannot be what stands over the arc; a wisp overhead
    /// is still gold where sky should be, so it is exactly what a lid is
    /// made of.
    #[test]
    fn you_still_stand_under_sky_at_the_landing() {
        let foot = crate::bridge::foot(REACHES);
        let eye = crate::world::placed(vec3(
            foot.x - crate::bridge::RUN + 16.0,
            crate::bridge::RISE + 1.6,
            foot.z,
        ));
        let top = bank(REACHES, 0.0).iter().fold(-90.0f32, |most, lump| {
            most.max(reads(eye, lump.at + Vec3::Y * lump.wide * 0.5))
        });

        assert!(
            top < 45.0,
            "the gold reaches {:.1} degrees over the landing, which is halfway \
             to straight up and is the lid this was written not to have",
            top
        );
    }

    /// A bowl over the steading, not a lid over it.
    ///
    /// **The two halves of the one shape.** Low enough in the middle that
    /// you stand on it rather than in it, and high enough at the rim to be
    /// the wall spec 0297 asks for. The first build of the body had only
    /// the first half and was a level slab at the yard's own height: from
    /// the landing the hall, the tree and the bridge all went out at once
    /// in gold fog.
    #[test]
    fn the_body_is_a_bowl_and_not_a_lid() {
        let away = crate::world::middle();
        let yard = (crate::world::placed(crate::valhalla::at(REACHES)) - away).length();
        let stands = (crate::world::placed(middle(REACHES)) - away).length();
        let top = stands - BODY_UNDERFOOT;

        assert!(
            top < yard,
            "the body's top is {:.1} and the yard is {:.1}, so you stand in it rather than on it",
            top,
            yard
        );
        assert!(
            top + body_banks() > yard + TALL,
            "the body banks to {:.1} and the yard with a body on it reaches {:.1},              so there is no wall round the steading at all",
            top + body_banks(),
            yard + TALL
        );
    }

    /// And its gold reaches the screen as gold.
    ///
    /// **A ratio, not a brightness.** Colour over one in this engine is
    /// light, and what a body sends back is handed straight to the frame,
    /// which has nowhere above one to put it. At three quarters of
    /// [`GOLD`] every channel but blue clipped and the cloud came out pale
    /// cream with a peach edge, so the one that must stay under one is the
    /// second.
    #[test]
    fn the_bodys_gold_is_light_that_is_still_gold() {
        let lit = GOLD * body_gold();
        let mut three = [lit.x, lit.y, lit.z];

        three.sort_by(|one, two| two.partial_cmp(one).unwrap());

        assert!(
            three[0] > 1.0,
            "the body's gold comes to {:?}, which is paint and will not glow",
            lit
        );
        assert!(
            three[1] < 1.0,
            "two of the body's gold clip at one, so what reaches the screen              is white with a tint rather than {:?}",
            lit
        );
    }

    /// It glows rather than being lit.
    ///
    /// **A negative control nobody can write.** There is no test that says
    /// a thing looks golden, so what is held here is the one mechanical
    /// fact that makes it glow at all: colour over one in this engine is
    /// light rather than paint, and a gold under one would go grey with the
    /// hour like any other surface.
    #[test]
    fn its_colour_is_light_and_not_paint() {
        assert!(
            GOLD.max_element() > 1.0,
            "the gold is {:?}, which is paint and will take the hour's own light",
            GOLD
        );

        for lump in bank(REACHES, 0.0) {
            let (colour, _) = worn(&lump);

            assert!(
                colour.max_element() > 1.0,
                "a lump comes out {:?}, which no longer glows",
                colour
            );
        }
    }

    /// And nothing you can see stands on the way in.
    ///
    /// **The one thing it must not do.** You arrive along the deck from
    /// the east, and the landing is the first thing you need to see.
    /// Cloud below the deck is the whole look being asked for and cloud
    /// beside it is the same; cloud where your head is, is a wall you
    /// walk through.
    ///
    /// **Asked of what you would be standing in, not of where lumps are.**
    /// The fix here is a fade, so a lump over the corridor still stands
    /// there and is simply not there to look at. The test this replaces
    /// asked that no lump be above the deck at all, which both passed the
    /// clamp that caused the snapping and would fail a lump eighteen
    /// metres over your head that was never in the way.
    #[test]
    fn nothing_you_can_see_stands_on_the_way_in() {
        let foot = crate::bridge::foot(REACHES);
        let head = 1.7;

        for since in [0.0f32, 29.0, 73.0, 108.0] {
            let lumps = bank(REACHES, since);

            for step in 0..=40 {
                let along = step as f32 / 40.0;
                let eye = vec3(
                    foot.x - along * crate::bridge::RUN,
                    crate::bridge::high(along, 1.0) + head,
                    foot.z,
                );
                let around: f32 = lumps
                    .iter()
                    .filter(|lump| (lump.at - eye).length() < lump.wide * 0.5)
                    .map(|lump| worn(lump).1)
                    .sum();

                assert!(
                    around < 0.01,
                    "at {since}s, {:.2} of the way along, you would be standing in \
                     {:.3} of cloud",
                    along,
                    around,
                );
            }
        }
    }

    /// And it gives way gradually, so nothing snaps.
    ///
    /// **The negative control for the fade.** A clamp passes the test
    /// above and is exactly what Jake saw go wrong. What makes this a
    /// fade rather than a cut is that the number is continuous, so what
    /// is held is that a metre of movement never costs more than a
    /// metre's worth of it.
    #[test]
    fn it_gives_way_gradually() {
        let way_in = way_in(REACHES);
        let foot = crate::bridge::foot(REACHES);
        let step = 0.05;

        for along in [0.1f32, 0.5, 0.9, 1.0] {
            let deck = vec3(
                foot.x - along * crate::bridge::RUN,
                crate::bridge::high(along, 1.0),
                foot.z,
            );
            let from = CLEARS * 2.0 + WIDE;
            let mut was = clear_of(&way_in, deck + Vec3::Y * from, WIDE);

            for up in 1..((from / step) as usize) {
                let at = deck + Vec3::Y * (from - up as f32 * step);
                let now = clear_of(&way_in, at, WIDE);

                assert!(
                    (now - was).abs() <= step / CLEARS + 1e-4,
                    "at {:.2} along, {:.2} metres over the deck, what is left of a \
                     lump goes {:.3} to {:.3} in {:.2} of a metre",
                    along,
                    at.y - deck.y,
                    was,
                    now,
                    step,
                );

                was = now;
            }
        }
    }
}
