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

/// How far out from the middle of Valhalla's ground the bank stands, along
/// and across.
///
/// **Past the edge rather than at it.** The ground is 46 by 32 and its edge
/// is a cut face a metre and a bit thick: cloud laid level with that edge
/// draws a seam the length of the place. Standing out past it, what you see
/// from the landing is cloud below and beyond the lip, which is what being
/// above a cloud deck looks like.
pub const OUT: f32 = 8.0;

/// And how far out the second ring stands, and how much lower.
///
/// **Two rings, because one is a hedge.** A single bank just past the lip
/// is a rim you look over and nothing beyond it, which from the landing
/// reads as a wall round a yard. What the look asks for is a sea: the near
/// ring is the shore of it and this is the rest, lower and wider so the eye
/// goes out over the first onto the second.
pub const SEA_OUT: f32 = 52.0;
pub const SEA_UNDER: f32 = 16.0;

/// How far under the ground the bank's own middle lies.
///
/// A lump is `WIDE` across and this is a little over half of that, so the
/// top of the bank laps the ground's underside and nothing of the edge
/// shows from below.
pub const UNDER: f32 = 10.0;

/// How tall the bank is from its lowest lump to its highest.
///
/// **Taller than it is deep, and on purpose.** A single layer of billboards
/// is a paper collage from the side, which is the fault spec 0140's own
/// draft came back with. Three deep at this spread is a mass.
pub const TALL: f32 = 16.0;

/// How many bodies of cloud stand round the ring, and how many lumps a body
/// is made of.
///
/// **Enough that the ring has no gap in it.** Nine bodies at `OUT` leaves
/// fifteen metres between their middles, against bodies about twenty across:
/// they lap, which is what makes one bank out of nine heaps.
pub const BODIES: usize = 11;
pub const LUMPS: usize = 34;

/// How wide a lump is drawn, in metres.
pub const WIDE: f32 = 10.5;

/// How much a lump's width may vary either way.
pub const WIDE_BY: f32 = 0.45;

/// How far a lump wanders from its body's middle, as a share of `WIDE`.
pub const WANDER: f32 = 1.25;

/// How long the bank takes to go once round, in seconds.
///
/// **Slow enough to be weather and not a carousel.** Two minutes for a
/// ring ninety metres across is about two metres a second at the rim, which
/// is a drift you notice only by looking away and back. Spec 0129's note
/// about the pond applies: what makes a still thing read as alive is that
/// it is not quite still.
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
/// **Thin, because they lap.** Sixteen lumps a body and nine bodies means
/// any line through the bank crosses a dozen of these, and at anything like
/// a solid alpha the result is a wall of gold with a hard edge.
pub const ALPHA: f32 = 0.25;

/// How much thinner the outermost lumps of a body are than its middle.
///
/// What wisps is the outside of a cloud, per spec 0140's own note: a body
/// whose every lump hides the same share of what is behind it has one
/// density and a hard silhouette, which is a solid.
pub const WISPS: f32 = 0.55;

/// How far under the deck a lump is pushed where it would stand on the
/// way in.
///
/// **Because the ring turns and the bridge does not.** The bank goes round
/// once every two minutes and the deck arrives from the east, so sooner or
/// later a body of it is exactly where you walk. A gap cut in the ring
/// would turn away with the ring; what holds is a rule about the corridor
/// rather than about the cloud, so whichever body is passing is the one
/// that ducks.
///
/// Three metres, which is a quarter of a lump: it puts the middle of one
/// under the deck and leaves its top lapping the edge, which is the look
/// of walking in over cloud rather than through it.
pub const CLEARS: f32 = 3.0;

/// The seed the eight outlines are cut from.
pub const FACES_FROM: u32 = 0x60_1D;

/// One lump of it: where it stands, how wide, which of the eight faces it
/// wears, and how far out of its own body it is.
pub struct Lump {
    pub at: Vec3,
    pub wide: f32,
    pub face: usize,
    /// Nought at the body's middle and one at its rim, which is what
    /// [`WISPS`] reads.
    pub out: f32,
    /// Minus one under the bank and plus one over it, which is what
    /// [`UNDERSIDE`] reads.
    pub up: f32,
}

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

/// The whole bank at a moment.
///
/// **Built each frame rather than kept.** It is a hundred and forty four
/// lumps of arithmetic, which is nothing beside the field's own trees, and
/// a kept one would be a second account of where the cloud is that has to
/// be told when the place moves.
pub fn bank(reaches: f32, since: f32) -> Vec<Lump> {
    let middle = middle(reaches);
    let turned = since / TURNS_IN * std::f32::consts::TAU;
    let along = crate::valhalla::SPAN * 0.5 + OUT;
    let across = crate::valhalla::DEEP * 0.5 + OUT;
    let mut out = Vec::with_capacity(BODIES * LUMPS);

    for body in 0..BODIES * 2 {
        // **The two rings share the turn and not the ring.** Even bodies
        // are the shore and odd ones the sea, offset half a step so the
        // far ring stands in the gaps of the near one rather than behind
        // it.
        let sea = body % 2 == 1;
        let (stands_out, sinks) = match sea {
            true => (SEA_OUT, SEA_UNDER - UNDER),
            false => (0.0, 0.0),
        };
        let round = body as f32 / (BODIES * 2) as f32 * std::f32::consts::TAU + turned;
        let stem = middle
            + vec3(
                round.cos() * (across + stands_out),
                -sinks,
                round.sin() * (along + stands_out),
            );

        for lump in 0..LUMPS {
            let seed = (body * LUMPS + lump) as u32;
            let (a, b, c, d) = (
                rolled(seed),
                rolled(seed ^ 0x51A7),
                rolled(seed ^ 0xC19B),
                rolled(seed ^ 0x9E37),
            );

            // **Flattened on purpose.** A ball of lumps is a ball; what a
            // cloud bank is, is wider than it is tall, and the one term
            // that says so is this.
            let off = vec3(
                (a - 0.5) * 2.0 * WANDER * WIDE,
                (b - 0.5) * TALL,
                (c - 0.5) * 2.0 * WANDER * WIDE,
            );
            // and it breathes, each lump at its own place in the swell so
            // the bank rolls rather than pulsing
            let swell = (round * SWELLS_OVER + d * std::f32::consts::TAU).sin() * SWELLS;
            let at = stem + off + Vec3::Y * swell;
            // and it ducks under the way in, per `CLEARS`
            let at = ducked(reaches, at);
            let from_middle = (off.x * off.x + off.z * off.z).sqrt() / (WANDER * WIDE);

            out.push(Lump {
                at,
                wide: WIDE * (1.0 + (d - 0.5) * 2.0 * WIDE_BY),
                face: seed as usize,
                out: from_middle.clamp(0.0, 1.0),
                up: (off.y / (TALL * 0.5)).clamp(-1.0, 1.0),
            });
        }
    }

    out
}

/// A lump pushed under the deck where it would otherwise stand on it.
///
/// **The corridor is the deck's own width and not a guess.** Two readings
/// of how wide the way in is would come apart the first time either moved,
/// and `bridge::WIDE` is already the one the kerbs and the carry both ask.
fn ducked(reaches: f32, at: Vec3) -> Vec3 {
    let foot = crate::bridge::foot(reaches);

    if (at.z - foot.z).abs() > crate::bridge::WIDE {
        return at;
    }

    let share = (foot.x - at.x) / crate::bridge::RUN;

    if !(0.0..=1.0).contains(&share) {
        return at;
    }

    vec3(at.x, at.y.min(crate::bridge::high(share) - CLEARS), at.z)
}

/// What a lump is drawn in: the gold, darkened under and thinned at the
/// rim.
///
/// **One account of both, because the two are the same question asked of
/// the two axes.** Written at the draw site they would be two more numbers
/// in a file that already has the colour.
pub fn worn(lump: &Lump) -> (Vec3, f32) {
    let shade = 1.0 - UNDERSIDE * (-lump.up).max(0.0);
    let alpha = ALPHA * (1.0 - WISPS * lump.out);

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
    /// through at the rim.
    ///
    /// **Asked of the ring and not of the picture.** What a gap looks like
    /// is a wedge of plain sky between two heaps, which is a thing to
    /// measure before it is a thing to look at: nine bodies at this spread
    /// have to lap.
    #[test]
    fn the_ring_closes_all_the_way_round() {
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

    /// And it lies under the way in rather than across it.
    ///
    /// **The one thing it must not do.** You arrive along the deck from
    /// the east, and the landing is the first thing you need to see. Cloud
    /// below the deck is the whole look being asked for and cloud beside it
    /// is the same; cloud standing on the deck is a wall you walk through.
    ///
    /// Asked against the deck's own height at each lump rather than
    /// against the landing's, because the deck falls away eastward and a
    /// lump four metres under the landing can be four metres over the deck.
    #[test]
    fn it_lies_under_the_way_in_and_not_across_it() {
        let foot = crate::bridge::foot(REACHES);

        for since in [0.0f32, 29.0, 73.0, 108.0] {
            for lump in bank(REACHES, since) {
                if (lump.at.z - foot.z).abs() > crate::bridge::WIDE * 0.5 {
                    continue;
                }

                let share = (foot.x - lump.at.x) / crate::bridge::RUN;

                if !(0.0..=1.0).contains(&share) {
                    continue;
                }

                let deck = crate::bridge::high(share);

                assert!(
                    lump.at.y < deck,
                    "at {since}s a lump stands {:.1} up over the deck's own {:.1}, \
                     at {:.2} of the way along and {:.1} off its middle",
                    lump.at.y,
                    deck,
                    share,
                    lump.at.z - foot.z
                );
            }
        }
    }
}
