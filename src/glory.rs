//! The gold cloud Valhalla stands in. Spec 0297.
//!
//! **Jake, having asked for the height first:** *surround it with godly
//! glowing gold clouds, give the aura of absolute peace and perfection,
//! glory, etc.*
//!
//! **Its own cloud and not the weather's.** The sky has three decks of it
//! already, at three hundred, five hundred and fifty and a thousand metres
//! over the ground, which spec 0140 hangs on shells round the world. Spec
//! 0296 puts Valhalla a hundred metres up, and a hundred is a long way
//! under the lowest of those: reaching the real cloud by stairs would want
//! a flight three times again as steep as the one that is already sixty one
//! degrees. So this is cloud that belongs to the place rather than to the
//! hour, the way the hall's own fire is its light and the painted ceiling
//! is its sky.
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
pub const REACH: f32 = 12.0;

/// Where the bank stands highest, and where it has fallen back to the
/// floor, in the same shares.
///
/// Inside `1.0` is under the ground, so the lift starts at the lip. The
/// peak is just outside it, which is what you look over from the landing,
/// and from there it falls away for a further two thirds of the reach.
pub const BANKS_AT: f32 = 1.3;
pub const BANKS_TO: f32 = 2.0;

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
pub const LUMPS: usize = 2600;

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
pub const WIDENS: f32 = 0.35;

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
pub const CLEARS: f32 = 9.0;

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

    RISES * turns.clamp(0.0, 1.0)
}

/// The whole bank at a moment.
///
/// **Built each frame rather than kept.** It is seven hundred lumps of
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
        let high = middle.y + lift(far) + (up - 0.5) * TALL;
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
            // what wisps is the top of it and the far edge of it
            out: (up).max(far / REACH),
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
                crate::bridge::high(along),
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
                    crate::bridge::high(along) + head,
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
                crate::bridge::high(along),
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
