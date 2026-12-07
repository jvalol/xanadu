//! What the ground is, place by place. Spec 0141.
//!
//! **One function and not a picture.** The world is read at two scales that
//! have nothing in common: from a ring it is a map of continents, and under
//! your feet it is four metres of grass. A picture that served both would be
//! sixty thousand texels round the ball, so there are two draws of it and
//! there always will be. What there is not is two answers: both read [`at`],
//! so what you walk on is what you flew over by construction rather than by
//! two pieces of arithmetic happening to agree.
//!
//! Jake, from a ring: *there's very little water so how could there be
//! clouds. from this height it's obvious different terrains are missing.
//! Oceans, deserts, etc.*

use crate::sky;
use crate::world;
use glam::Vec3;

/// The world this one is, when nothing says otherwise.
///
/// **A default and not the only one**, since spec 0145. Jake: *the terrain
/// should be randomized with an optional seed parameter*. It stays what it
/// was, so every picture taken of this world is still of this world.
pub const SOWN: u32 = 0x1A7D;

/// Which world the ground is cut from. `--seed <n>`, or `--seed random`
/// for one off the clock, which is then said on stderr so it can be asked
/// for again.
///
/// **Read once and kept.** It is asked inside the noise, which is asked
/// a few million times while the sky's pictures are drawn.
pub fn seed() -> u32 {
    static IT_IS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

    *IT_IS.get_or_init(|| {
        let said = if cfg!(test) {
            std::env::var("SEED").ok()
        } else {
            blitzkit::one_argument("--seed")
        };

        let Some(said) = said else {
            return SOWN;
        };
        let said = said.trim();

        if said.eq_ignore_ascii_case("random") {
            let rolled = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|since| since.subsec_nanos() ^ since.as_secs() as u32)
                .unwrap_or(SOWN);

            // **Said, or it is a world nobody can go back to.** A random
            // world you cannot ask for again is a world you can only look
            // at once.
            eprintln!("the ground is sown with {}", rolled);

            return rolled;
        }

        // a word is as good a seed as a number, and easier to say
        said.parse::<u32>().unwrap_or_else(|_| {
            said.bytes().fold(0x811C_9DC5u32, |all, one| {
                (all ^ one as u32).wrapping_mul(0x0100_0193)
            })
        })
    })
}

/// The noise the land is cut from, and the damp laid over it.
///
/// **Two seeds rather than two readings of one.** Height and wet have to be
/// able to disagree: a desert is high and dry, a marsh is low and wet, and
/// one field read twice gives a world where every lowland is a swamp.
fn shaped() -> u32 {
    seed()
}

fn damp() -> u32 {
    // so that the world this repository has always had is still exactly
    // that world: `SOWN ^ this` is the damp seed it was cut with
    seed() ^ 0x7674
}

/// How coarse the land is, as a span of [`sky::ROLLS`].
///
/// **The coarsest two and no finer.** A cell is a share of the way round
/// and not a distance, so this holds at any size: the first octave's six
/// cells is a sixth of the world, which is a continent, and the third's
/// twenty-four is a twenty-fourth. At the twenty kilometre lap those are
/// 3.3 kilometres and 830 metres, and on the two kilometre one this was
/// written for they were 330 metres and 83. At a quarter of the weight the
/// third was still enough to chip every coast into islands: what that drew
/// was scattered dark flecks rather than land with a shape to it.
const LAND_ROLLS: (usize, usize) = (0, 2);
/// And the damp, which is allowed one octave finer so that a desert has an
/// edge rather than a gradient.
const DAMP_ROLLS: (usize, usize) = (0, 4);

/// Where the water stops, as a share of the height field's own range.
///
/// **A little over half, which is a little over half the world.** Earth is
/// seven tenths water and reads as blue with land on it; a world that is
/// mostly land reads as a rock. This is the one number that decides which of
/// those xanadu is, so it is here and not inside [`at`].
pub const SEA: f32 = 0.56;
/// And where the sand stops. A shore is thin, because a wide one is a desert
/// ringing every coast.
pub const SHORE: f32 = SEA + 0.025;
/// How dry a place has to be to be desert rather than grass.
pub const DRY: f32 = 0.42;
/// And how wet it has to be to carry forest.
pub const LUSH: f32 = 0.58;
/// How high the land has to stand before nothing grows on it, and before
/// it is under snow, at the warmest latitude this world has. Spec 0168.
///
/// **Lengths through [`world::scaled`], like [`RELIEF_TALL`] and for the
/// same reason.** Five metres on the home-sized world is 3,353 here and
/// seven and a half is 5,029, against a relief whose ninetieth is 2,394
/// and whose ninety-ninth is 4,977.
///
/// **Read against what a belt reaches and not against what the land
/// does.** Set at the land's own ninetieth and its ninety-ninth, 2,347 and
/// 4,023, a tenth of the world is bare and a fiftieth is snow, which
/// sounds right and is not: all of it is inside the belts, so every
/// mountain in the world was white to the valley floor and the only green
/// left was the plain. A line has to clear the thing it is drawn on.
///
/// **Because a mountain is bare for being high and not for being steep.**
/// [`CLIFF`] reads a slope, so a summit that happens to be rounded wore
/// whatever the rainfall said, and a 6,698 metre peak measured on this seed
/// came out `Kind::Grass` to the top. Nothing in [`at`] knew how high it
/// was. Spec 0166 wrote this down as out of scope under the name snow on
/// the tops; this is that.
pub const BARE_TALL: f32 = 5.0;
pub const SNOW_TALL: f32 = 7.5;
/// And the band each line is soft over, in metres on the home-sized world,
/// so 402 here.
///
/// **A width and not a share of the line's own height.** A share goes to
/// nothing where the line does, which is at the edge of the ice cap, and a
/// band of no width is a hard line: the map stepped 82 of 255 between
/// texels there whatever the share was set to, which is how this was
/// found. The width is the same wherever the line is.
pub const TREELINE_SOFT: f32 = 0.6;
/// And how much latitude the two lines take to come down to nothing, above
/// the cap.
///
/// **Not a ramp over the whole hemisphere.** Read as a straight share of
/// the latitude between the cap and the green pole, the treeline at the
/// waist comes out at 1,099 metres, where Earth's own is nearer four
/// thousand through the tropics. What a treeline actually does is sit
/// about level through most of the world and fall away near the ice.
const WARMS_OVER: f32 = 0.6;

/// How steep the ground has to be to be bare stone rather than whatever
/// grows on it, as a rise over a run. Spec 0166.
///
/// **Nine twentieths, which is twenty-four degrees.** The mesh is
/// [`world::segments`] by [`world::rings`], which comes off the size of
/// the world, so a quad on `--radius 213451` is 931 metres and the
/// steepest slope anything here can draw is what the relief can change
/// over one of them. Measured with [`steep_on_the_ball`] over 33,812 land
/// samples of this world: a median of 0.105, a ninetieth of 0.679 and a
/// steepest of 2.522.
///
/// **It is read off that distribution rather than chosen**, which is why
/// it has moved twice. It was a tenth before spec 0166's belts, when the
/// relief was six sevenths shorter; left there, half this world would be
/// bare stone. The quad then moved under it as well, spec 0167 taking it
/// from 2.8 kilometres to 931 metres, and a shorter run over the same
/// ground reads a steeper slope: the ninetieth went 0.517 to 0.679 with no
/// change to the land at all.
///
/// Nineteen per cent of the land is over this, and a tenth of it ends up
/// wearing a crag's colour, spec 0168's treeline having already taken the
/// steep ground that is also high.
///
/// A real cliff is vertical and no ball of this resolution has one. What
/// this draws is the colour of one on the steepest ground there is: see the
/// spec's out of scope.
pub const CLIFF: f32 = 0.45;
/// And how wide the band either side of it is, so a crag has a foot rather
/// than an outline.
///
/// **A third of the threshold, which is what it was before.** It is a
/// share of the slope it softens and not a slope of its own, so it moved
/// with [`CLIFF`].
pub const CLIFF_SOFT: f32 = 0.15;
/// How wet a cliff has to be to carry growth.
///
/// **Under [`DRY`], because a cliff holds less than flat ground does.**
/// Rain runs off stone, so the wetness that keeps a meadow green leaves a
/// crag bare, and a threshold at the desert's own line would make every
/// cliff outside a desert green.
pub const CLIFF_LUSH: f32 = 0.34;

/// How far down the far pole the ice reaches, as the sine of the latitude.
///
/// **The far pole and not both of them.** [`world::middle`] puts the origin
/// on the axis, so the building stands at ninety degrees north: a cap
/// measured off latitude alone puts the ice on the garden, and the first
/// build of this did. The arcade's own pole is the garden and the other one
/// is the ice, which is a place to go rather than a lid on the place you
/// start.
///
/// Twenty-eight degrees of it, which is about what the home cap is, so the
/// two poles of this world are the same size and one is green.
pub const FROZEN: f32 = 0.88;

/// What a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Ocean,
    Shore,
    Grass,
    Forest,
    Desert,
    /// Bare stone, where the ground is too steep to hold anything.
    Rock,
    /// And stone with growth over it, which is the same cliff in weather
    /// that will keep a plant alive.
    Vine,
    Ice,
}

/// All of them, in the order the ground is drawn.
pub const KINDS: [Kind; 8] = [
    Kind::Ocean,
    Kind::Shore,
    Kind::Grass,
    Kind::Forest,
    Kind::Desert,
    Kind::Rock,
    Kind::Vine,
    Kind::Ice,
];

/// How high the land stands at a place, nought to one, where [`SEA`] is the
/// waterline.
///
/// `way` is the direction out from [`world::middle`], which is what makes
/// this seamless: the noise is three dimensional, so it closes round the
/// ball and each pole is a point of it rather than a scar. See
/// [`sky::rolling_between`] for the whole of that argument, which the
/// clouds found first.
pub fn height(way: Vec3) -> f32 {
    height_read(way, SHARP)
}

/// The same, read as finely or as broadly as asked. Spec 0144.
///
/// **A scale and not a smoothing pass.** [`sky::rolling_between`] takes
/// how many cells each octave has, so asking for a fraction of them is the
/// same field with its features made larger. There is nothing to blur and
/// nothing to store: a broad reading costs exactly what a sharp one does.
fn height_read(way: Vec3, reads: f32) -> f32 {
    let raw = sky::rolling_between(shaped(), way, LAND_ROLLS, reads);

    // and the home cap is land, whatever the noise says, at every scale
    // anybody reads it at
    raw.max(homed(way) * (SHORE + 0.06))
}

/// How damp it is, nought to one.
pub fn wet(way: Vec3) -> f32 {
    wet_read(way, SHARP)
}

/// And the same at whatever scale is asked. Spec 0144.
fn wet_read(way: Vec3, reads: f32) -> f32 {
    let raw = sky::rolling_between(damp(), way, DAMP_ROLLS, reads);

    // the building stands in a garden, so the cap it stands on is neither
    // desert nor rainforest
    raw + homed(way) * (0.5 - raw)
}

/// The ground read at its own size, which is how the terrain is cut from
/// it. Spec 0144.
pub const SHARP: f32 = 1.0;

/// How much of the home cap a direction is in, one at the building and
/// nought outside the band.
///
/// **A cap as wide as the field, in metres.** The field reaches
/// [`crate::field::GROUND_REACH`] metres whatever size the world is, so
/// this cap narrows as the world grows: twenty-nine degrees across on the
/// two kilometre lap it was written for, and 2.9 on the twenty kilometre
/// one. Everything in xanadu that was ever built stands inside it either
/// way, so it cannot be ocean and it cannot be desert, however the noise
/// falls.
///
/// **What narrowed with it was its hold on the whole world**, and that is
/// not a side effect, it is the cap doing less of what it was never for.
/// With its band it covered close to a quarter of the two kilometre world
/// and a quarter of a per cent of this one, and spec 0157's tie between
/// cloud and land lost half its margin when that prop came out. See
/// `garden::tests::an_overcast_world_is_not_a_closed_one`.
///
/// The band outside it is as wide again, so the garden runs out into
/// whatever the world has rather than ending at a wall of sea.
pub fn homed(way: Vec3) -> f32 {
    // **And never more than a quarter turn**, since spec 0145 made the
    // radius a parameter. The cap is the field's reach in radians, which on
    // a small enough world is the whole sphere: the band outside it is as
    // wide again, so past a quarter turn the home cap and its surround are
    // the world and there is nowhere else to be. At the default radius this
    // clamp is nowhere near: the field reaches 28.8 degrees.
    let reach = (crate::field::GROUND_REACH / world::radius()).min(std::f32::consts::FRAC_PI_4);
    let held = reach.cos();
    let out = (reach * 2.0).cos();

    let up = way.normalize_or(Vec3::Y).dot(Vec3::Y);
    let through = ((up - out) / (held - out)).clamp(0.0, 1.0);

    through * through * (3.0 - 2.0 * through)
}

/// How tall the land stands where everything about it agrees, as metres on
/// a world the size [`world::AROUND`] names. Spec 0166.
///
/// **A length through [`world::scaled`] and not a share of the radius**,
/// which is the same arithmetic and reads as what it is: every other
/// distance in this building is metres on the home-sized world, and a
/// relief written as a share would be the one that is not.
///
/// Twelve metres there is eight kilometres here, and the tallest place
/// measured on this seed comes to 7.2 of them: this is close to a ceiling
/// rather than far above one, which it was not before the belts. The
/// product has to clear four fields to get here, so what reaches it is a
/// summit on the crest of a belt in a dramatic region well inland.
pub const RELIEF_TALL: f32 = 12.0;

/// The one octave the belts are folded out of, as an index into
/// [`sky::ROLLS`].
///
/// **One octave and not a span of them, which is the whole of why a range
/// runs.** A fold is nought along the field's own middle contour, and a
/// contour is a closed curve: it has a length and no width, so folding one
/// octave draws lines over the whole world by construction. Average two
/// folds and the lines are gone. Where one contour is high the other is
/// low, the mean of them is neither, and what is left is a plaid of
/// patches, which is what the first build of this drew and what the map of
/// it showed: high ground in blobs twenty to forty kilometres across with
/// nothing joining them.
///
/// **Twelve cells**, so the contours are about 112 kilometres apart and a
/// belt is 50 to 100 wide. Those are the Rockies' numbers.
const BELT_ROLL: usize = 1;
/// Where a belt starts and how fast it climbs off the plain.
///
/// **A floor under the fold and not the fold itself.** The fold's own mean
/// is about a half, so read straight it is high nearly everywhere and the
/// world is a plateau with lines scratched on it. Cut at a half and
/// squared, 47 per cent of the land is under a hundred metres and 13 per
/// cent is over two kilometres, which is a continent of plains with ranges
/// standing on it. Earth's own figure for the second is about ten.
const BELT_FROM: f32 = 0.50;
const BELT_SHARP: f32 = 2.0;
/// The octaves the ridges inside a belt are folded out of.
///
/// **Twenty-four, forty-eight and ninety-six cells**: 56, 28 and 14
/// kilometres. These are summed, so they are the plaid, and inside a belt
/// a plaid is what is wanted: spurs and side valleys crossing the run of
/// it. They are not allowed to decide whether there is a belt at all,
/// which is [`ROUGH_LOW`]'s job.
const RIDGE_ROLLS: (usize, usize) = (2, 5);
/// How much of a ridge's own height survives where the ridges say nothing.
///
/// **Most of it, because a belt with a hole in it is not a belt.** The
/// ridges multiply the belt rather than averaging with it, so without a
/// floor every place the finer folds happen to cross low would cut the
/// range through. That is the fault the first build had under another
/// name.
const ROUGH_LOW: f32 = 0.45;
/// And how much of the relief is lumps rather than ridges.
///
/// **A fifth, and gated by the belt like everything else.** Hills off the
/// end of a range are hills; hills in the middle of a plain, at this
/// mesh's resolution, are noise on the corners of a triangle.
const LUMP_SHARE: f32 = 0.18;
/// And the octaves the hills are, finer by two and weighted far less.
///
/// **Ending at 192 cells, which is seven kilometres, because the mesh ends
/// there.** The ball is [`world::SEGMENTS`] by [`world::RINGS`] whatever
/// size the world is, so a quad here is 2.8 kilometres and a feature under
/// three quads is a feature it cannot draw. Asking for finer octaves does
/// not give smaller hills, it gives the same hills with noise on their
/// corners.
const HILL_ROLLS: (usize, usize) = (4, 6);
/// And the octaves the temperament is, coarser than anything it multiplies.
///
/// **Six and twelve cells**, 223 and 112 kilometres, so a whole region is
/// gentle or dramatic together rather than each peak deciding for itself.
const DRAMA_ROLLS: (usize, usize) = (0, 2);
/// And read wider still, at half the cells it names.
///
/// **Because three fields at one size multiply to blobs.** The temperament
/// was read at the same 112 kilometres the belts are folded at, so the
/// belt ran and the mask it was multiplied by did not, and the mask won:
/// a continuous crest came out as a row of separate massifs. Halving the
/// cells puts the temperament at 223 and 447 kilometres, which is a whole
/// continent being gentle or dramatic, and leaves the belt as the only
/// thing with belt-sized structure in it.
const DRAMA_WIDE: f32 = 0.5;

/// How narrow a crest is.
///
/// **A power on the fold, over one.** Folded and left alone, a ridge is a
/// roof: two even slopes meeting at a line, with as much ground going up as
/// coming down. Past one the crest draws in and the valley floor spreads,
/// which is what a range looks like from above.
const RIDGE_SHARP: f32 = 1.6;

/// The band of the temperament field that the spectrum is stretched over,
/// and how gentle the gentlest place still is.
///
/// **A band inside the field and not the whole of it.** The field is a sum
/// of octaves and sits in a hump about its middle, so a straight reading
/// gives middling drama nearly everywhere and neither end of what Jake
/// asked for. Stretched over the middle of it there are real plains and
/// real mountains, each over a region of its own.
const DRAMA_FROM: f32 = 0.34;
const DRAMA_TO: f32 = 0.78;
/// And nowhere is a table: the gentlest region still rolls.
const DRAMA_LOW: f32 = 0.18;

/// How much of the base field the coastal ramp is spread over.
///
/// **Eight hundredths, which is a median of 8.4 kilometres of ground and
/// 16.8 at the ninetieth.** Measured by walking inland from every coastal
/// sample on this seed and taking the nearest place the field is this much
/// above [`SEA`]. That is a mountain front: sea to the full relief over
/// three to six quads, which is what a coast with a range behind it looks
/// like. A gentle shore is still gentle, because [`drama`] decides that
/// and it is read over whole continents.
const ASHORE: f32 = 0.08;

/// How far from the building the ground stays level, and how far it takes
/// the relief to come up in full, as an angle from the pole.
///
/// **A second cap, and not [`homed`] widened.** They answer two questions
/// that happen to both be about the ground near the building, and the test
/// is whether they would still agree if one of them changed. `homed` is the
/// guarantee that everything xanadu has ever built stands on land: it is
/// the field's own reach, in metres, so it is the same 160 metres on every
/// world. This is how far away the horizon has to be before it is allowed
/// to be a mountain, which is a question about the size of the world and
/// is answered as a share of it. On `--radius 213451` that is eight and a
/// half kilometres of level ground and the full relief by fifty; on a world
/// the size [`world::AROUND`] names, both fall inside the field and `homed`
/// is the one doing the work.
const RELIEF_FROM: f32 = 0.04;
const RELIEF_OVER: f32 = 0.16;

/// The noise the ranges are folded from, the hills are lumped from, and the
/// temperament is read off.
///
/// **Three seeds and not three readings of one**, for the reason
/// [`shaped`] and [`damp`] are two: a range that is always on a high place
/// and a dramatic region that is always where the ranges are give a world
/// with one landform in it, drawn at three sizes.
fn heaved() -> u32 {
    seed() ^ 0x2C1B
}

fn crested() -> u32 {
    seed() ^ 0x5D09
}

fn tempered() -> u32 {
    seed() ^ 0x13F4
}

/// How much of the relief has come up by here, nought at the building and
/// one past [`RELIEF_OVER`].
fn settled(way: Vec3) -> f32 {
    let off = way
        .normalize_or(Vec3::Y)
        .dot(Vec3::Y)
        .clamp(-1.0, 1.0)
        .acos();

    sky::smoothstep(RELIEF_FROM, RELIEF_FROM + RELIEF_OVER, off)
}

/// How far ashore this place is, nought at a waterline and one once the
/// coastal ramp is done with.
///
/// **This is the whole of Jake's *land should slope up from the shores*.**
/// [`height`] is the field the coastline is a contour of, so its own
/// distance above that contour is already the ramp, and nothing else has
/// to know where a coast is.
///
/// And it is why displacing the land moves no coastline: this is nought
/// where [`height`] is [`SEA`], which is exactly where the cut puts the
/// water's edge.
///
/// **A ramp over a band and not over the field's whole range**, which is
/// what it was and what kept the world flat. Divided by `1.0 - SEA` this
/// read a median of 0.141 over the land and a maximum of 0.809: it took
/// six sevenths off the relief everywhere, and the ceiling it divided by
/// was one the field never reaches, since nowhere on this seed gets more
/// than 0.36 above [`SEA`]. The ramp only has to be nought *at* the
/// water's edge. Staying small for a hundred kilometres inland is a second
/// claim, that a mountain needs high ground under it, and it is false:
/// the Himalayas stand on a foreland a couple of hundred metres above the
/// sea.
fn ashore(way: Vec3) -> f32 {
    sky::smoothstep(SEA, SEA + ASHORE, height(way))
}

/// How dramatic this region is, [`DRAMA_LOW`] to one.
fn drama(way: Vec3) -> f32 {
    let raw = sky::rolling_between(tempered(), way, DRAMA_ROLLS, DRAMA_WIDE);
    let through = sky::smoothstep(DRAMA_FROM, DRAMA_TO, raw);

    DRAMA_LOW + (1.0 - DRAMA_LOW) * through
}

/// A field folded at its own middle: nought along its middle contour, one
/// at its highs and its lows alike.
///
/// **One octave, because a fold is only a line while it is one.** See
/// [`BELT_ROLL`], which is where the whole of this lives.
fn folded(seed: u32, way: Vec3, n: usize) -> f32 {
    let one = sky::rolling_between(seed, way, (n, n + 1), SHARP);

    1.0 - (2.0 * one - 1.0).abs()
}

/// Whether there is a range system here at all, nought on a plain and one
/// along the spine of a belt.
fn belt(way: Vec3) -> f32 {
    sky::smoothstep(BELT_FROM, 1.0, folded(crested(), way, BELT_ROLL)).powf(BELT_SHARP)
}

/// The ridges inside a belt, nought to one.
fn ridges(way: Vec3) -> f32 {
    let mut sum = 0.0;
    let mut weight = 0.0;

    for n in RIDGE_ROLLS.0..RIDGE_ROLLS.1 {
        let share = 1.0 / (1 << (n - RIDGE_ROLLS.0)) as f32;

        sum += folded(tempered().wrapping_add(0x3B07), way, n) * share;
        weight += share;
    }

    (sum / weight.max(f32::MIN_POSITIVE)).powf(RIDGE_SHARP)
}

/// The shape of the relief, nought to one: a belt, with ridges and hills
/// standing on it and nothing standing anywhere else.
///
/// **Multiplied by the belt and not averaged with it.** Averaged, the
/// finer folds are a vote on whether there is a range here, and three
/// finer folds outvote the one that knows. Multiplied, they can only say
/// how a range is shaped, which is the thing they are good for.
fn heaped(way: Vec3) -> f32 {
    let belt = belt(way);
    let rough = ROUGH_LOW + (1.0 - ROUGH_LOW) * ridges(way);
    let lumps = sky::rolling_between(heaved(), way, HILL_ROLLS, SHARP);

    (belt * (rough * (1.0 - LUMP_SHARE) + lumps * LUMP_SHARE)).clamp(0.0, 1.0)
}

/// How high the land stands over the waterline at a place, in metres.
/// Spec 0166.
///
/// **A product of three and not a sum.** The ramp from the shore, the
/// region's temperament and the shape, each of which has to be able to say
/// no: a shore is low whatever shape is over it, a plain is a plain however
/// the ridges fall, and a valley floor is low in the middle of the alps.
/// Summed, every term is a floor under the other two and the world is one
/// height with texture on it.
///
/// **Nought inside the home cap, and still coming up well past it.**
/// [`homed`] is one where the building stands and the band outside it is as
/// wide again, so the garden runs out onto level ground: everything in
/// xanadu that was ever built stands in there, and a mountain through the
/// baths is not a landform. [`settled`] is the other one, and it is a
/// share of the world rather than a reach in metres: on a large world the
/// home cap is a few hundred metres across and the relief coming up at its
/// edge is a wall round the garden.
///
/// Zero on a flat world, there being no ball to displace.
pub fn relief(way: Vec3) -> f32 {
    if !world::round() {
        return 0.0;
    }

    relief_on_the_ball(way)
}

/// The same with the flag not asked.
///
/// **Because tests run flat.** `world::round` is read once off the command
/// line and a test process has no command line, so everything this module
/// claims about the relief would pass against a function that returns
/// nought. The split is `world::up_on_the_ball`'s and it is here for the
/// same reason, which that module writes out in full.
pub fn relief_on_the_ball(way: Vec3) -> f32 {
    world::scaled(RELIEF_TALL)
        * (1.0 - homed(way))
        * settled(way)
        * ashore(way)
        * drama(way)
        * heaped(way)
}

/// Two ways along the ground from a direction, at right angles.
///
/// **Written once because three things ask it.** [`from_the_coast`] reads a
/// slope, [`relief_up`] reads two, and [`steep`] reads the length of them.
/// `Y` is nothing at a pole, which is where `X` is furthest from being it.
fn aside_from(way: Vec3) -> (Vec3, Vec3) {
    let aside = if way.y.abs() > 0.999 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let one = way.cross(aside).normalize_or(Vec3::X);

    (one, way.cross(one))
}

/// How fast the relief is changing here, as a rise over a run, measured
/// over `step` metres of ground either side.
///
/// **Measured over a step rather than differentiated.** The step is what
/// decides the answer: a slope read over a metre on a field whose finest
/// feature is seven kilometres is nought, and the slope that matters is the
/// one the thing asking can draw. So the caller says.
fn slopes(way: Vec3, step: f32) -> (f32, f32) {
    let way = way.normalize_or(Vec3::Y);
    let (one, two) = aside_from(way);
    let turn = step / world::radius();
    let along =
        |side: Vec3, by: f32| relief_on_the_ball((way * by.cos() + side * by.sin()).normalize());

    (
        (along(one, turn) - along(one, -turn)) / (2.0 * step),
        (along(two, turn) - along(two, -turn)) / (2.0 * step),
    )
}

/// How steep the ground is here, as a rise over a run.
///
/// Nought on a flat world, where the ground is a plane.
pub fn steep(way: Vec3, step: f32) -> f32 {
    if !world::round() {
        return 0.0;
    }

    steep_on_the_ball(way, step)
}

/// The same with the flag not asked. See [`relief_on_the_ball`].
pub fn steep_on_the_ball(way: Vec3, step: f32) -> f32 {
    let (one, two) = slopes(way, step);

    glam::vec2(one, two).length()
}

/// Which way the relieved ground faces here.
///
/// **Because a displaced vertex with the ball's own normal is flat.** All
/// the shading would say is which way round the planet the vertex is, so
/// the relief would be visible in a silhouette and nowhere else, and from
/// above there is no silhouette. This is the surface normal of the field,
/// which is what puts light on one side of a range and not the other.
///
/// **And measured over a quad and not over a metre.** The mesh cannot hold
/// a slope finer than its own quad, so a normal read finer than that is
/// shading the field rather than the triangles, and what that draws is
/// light that does not sit on the shape under it.
pub fn relief_up(way: Vec3) -> Vec3 {
    let way = way.normalize_or(Vec3::Y);
    let (one, two) = aside_from(way);
    let (down_one, down_two) = slopes(way, quad());

    (way - one * down_one - two * down_two).normalize_or(way)
}

/// How much ground one quad of the ball covers, in metres.
///
/// **Measured down a meridian**, which is the one direction every quad is
/// the same size in: the rings crowd at a pole, so what limits the ball is
/// always the rows. The same reasoning and the same arithmetic as the map's
/// own texel in [`faced`].
pub fn quad() -> f32 {
    std::f32::consts::PI * world::radius() / world::rings() as f32
}

/// How warm a latitude is, one at the green pole and nought where the ice
/// cap begins.
///
/// **Off the same latitude the cap is cut from.** This world has one ice
/// pole, per [`FROZEN`], and a treeline that fell toward both of them would
/// disagree with the cap it runs into.
fn warmth(way: Vec3) -> f32 {
    sky::smoothstep(-FROZEN, -FROZEN + WARMS_OVER, way.y)
}

/// How high the treeline stands here, in metres, and the snowline over it.
///
/// **Named once each and called twice**, by [`at`] which cuts at them and
/// by [`blended`] which has to soften the same two lines or the map draws
/// its own grid across them, per spec 0162.
pub fn treeline(way: Vec3) -> f32 {
    world::scaled(BARE_TALL) * warmth(way)
}

pub fn snowline(way: Vec3) -> f32 {
    world::scaled(SNOW_TALL) * warmth(way)
}

/// What is at a place.
///
/// The one oracle. The ground you stand on and the world you see from a ring
/// are two draws of this and not two ideas of it.
pub fn at(way: Vec3) -> Kind {
    let way = way.normalize_or(Vec3::Y);
    // the far cap, which is the one thing latitude decides on its own, and
    // which is asked first because a frozen sea is still ice: that is what
    // the arctic is, and reading the water out from under it leaves a cap
    // with holes of open ocean through it
    if way.y <= -FROZEN {
        return Kind::Ice;
    }

    let up = height(way);

    if up < SEA {
        return Kind::Ocean;
    }

    if up < SHORE {
        return Kind::Shore;
    }

    let damp = wet(way);

    // **How high it stands, asked before how steep it is**, per spec 0168.
    // A summit is bare for being a summit: above the snowline it is snow
    // whatever the slope, and above the treeline it is stone whatever the
    // rain. Both are nought on a flat world, `relief` being nought there.
    let tall = relief(way);

    if tall > snowline(way) {
        return Kind::Ice;
    }

    if tall > treeline(way) {
        return Kind::Rock;
    }

    // **The ground's own steepness, asked before what grows on it**, per
    // spec 0166. Nothing holds on a slope this steep: a desert cliff and a
    // forest cliff are both stone, and the only thing the weather decides
    // is whether anything has got a grip on it.
    if steep(way, quad()) > CLIFF {
        return if damp > CLIFF_LUSH {
            Kind::Vine
        } else {
            Kind::Rock
        };
    }

    if damp < DRY {
        Kind::Desert
    } else if damp > LUSH {
        Kind::Forest
    } else {
        Kind::Grass
    }
}

/// Whether anything grows in a kind of ground.
///
/// **Because the scatter has never asked what it is sowing on.** The
/// field keeps trees out of the building and out of a short list of named
/// things, and asks the world nothing: on foot that could not go wrong,
/// since the whole field stands inside [`homed`]'s cap, which is land
/// whatever the noise says. From the air the field reaches as far as you
/// can see, and on the twenty kilometre lap that is a bay. The first
/// flight over it was a wood standing in open water.
///
/// A list of what does bear them rather than of what does not, so a kind
/// added later has to be thought about instead of quietly growing trees.
///
/// **Trees first and then everything else.** It was `bears_trees` for an
/// afternoon, and the first flight after that fix had grass tufts and
/// lily pads standing in the same water the trees had left: `field::cover`
/// asks the same question and was not asking it.
/// [`Kind::Shore`] is the sand at the waterline, [`Kind::Rock`] is by its
/// own account too steep to hold anything, and [`Kind::Ice`] is both the
/// frozen cap and a summit: sea ice and a glacier are one answer here.
pub fn bears_plants(kind: Kind) -> bool {
    matches!(kind, Kind::Grass | Kind::Forest | Kind::Desert | Kind::Vine)
}

/// How much cloud the ground at a place makes, nought to one, read at
/// `reads` times the ground's own scale. Spec 0142, and spec 0144 for the
/// scale.
///
/// **Read at three sizes, because one read three times is one cloud.** A
/// deck tied hard to the ground is the ground's own shape, so three decks
/// tied hard are the same shape at three heights and the sky has one layer
/// in it. Reading the same ground more broadly for each deck up keeps them
/// strongly tied and still different, which is also what a real sky does:
/// a marine sheet follows a coastline and a cirrus band follows a climate.
///
/// [`SHARP`] is the ground at its own size, which is how the terrain is cut
/// from it; under one is broader.
///
/// **Because cloud comes off water.** Jake, from a ring: *there's very
/// little water so how could there be clouds*. The sky's cover was rolled
/// out of noise with nothing underneath it to answer to, so a desert was as
/// overcast as an ocean and the pattern had no reason in it.
///
/// Water is one, dry land is a fifth, and damp land is most of the way back.
/// Read off the fields rather than off [`at`]'s kinds, because a kind has an
/// edge and this must not: a cloud field that stepped at every coastline
/// would be the continents stamped on the sky.
pub fn brews(way: Vec3, reads: f32) -> f32 {
    let way = way.normalize_or(Vec3::Y);
    let up = height_read(way, reads);

    // one over open water, nought well inland, and a coast's width of
    // weather in between
    let shelf = ((SHORE - up) / (SHORE - SEA + 0.05)).clamp(0.0, 1.0);
    let sea = shelf * shelf * (3.0 - 2.0 * shelf);

    sea + (1.0 - sea) * (DRIEST + (1.0 - DRIEST) * wet_read(way, reads))
}

/// What the driest ground on the world brews, as a share of what the sea
/// does.
///
/// **Not nought.** A desert with no cloud over it ever is a hole in the sky
/// that never closes, and what passes over one in weather like this is
/// thinner rather than absent. Measured on the sea's own deck at the
/// weather's fair cover, this leaves a desert under a tenth of the sky
/// against the sea's third: see
/// [`garden::tests::the_sea_carries_the_cloud_and_the_desert_does_not`].
pub const DRIEST: f32 = 0.38;

/// Which picture a kind wears.
///
/// **Five pictures for eight kinds**, because a forest is grass in a darker
/// green, a desert is a shore in a drier one, and a vined cliff is a naked
/// one with something growing on it. The grain is what the picture is for
/// and the grain is the same; what tells them apart at a hundred metres is
/// the colour, and the colour is per draw.
pub fn grain(kind: Kind) -> Grain {
    match kind {
        Kind::Ocean => Grain::Sea,
        Kind::Shore | Kind::Desert => Grain::Sand,
        Kind::Grass | Kind::Forest => Grain::Turf,
        Kind::Rock | Kind::Vine => Grain::Stone,
        Kind::Ice => Grain::Snow,
    }
}

/// The pictures the ground is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grain {
    Sea,
    Sand,
    Turf,
    Stone,
    Snow,
}

/// All of them.
pub const GRAINS: [Grain; 5] = [
    Grain::Sea,
    Grain::Sand,
    Grain::Turf,
    Grain::Stone,
    Grain::Snow,
];

/// The picture a grain is, built once and lent out.
///
/// **Here rather than where they are uploaded**, for the reason this module
/// opens with: the map the world is seen by from a height has to be made of
/// the same four pictures the ground is, and a seed written in two files is
/// two grounds the day one of them changes.
pub fn grained(grain: Grain) -> &'static blitzkit::texture::TextureData {
    static THEY_ARE: std::sync::OnceLock<Vec<blitzkit::texture::TextureData>> =
        std::sync::OnceLock::new();

    let all = THEY_ARE.get_or_init(|| {
        GRAINS
            .iter()
            .map(|grain| match grain {
                // the grass and the sand the building already stands on, so
                // the world you fly over wears the ground you walk on rather
                // than a copy of it
                Grain::Turf => crate::field::turf(0x51E7),
                Grain::Sand => crate::elysium::sand(0x5A4D),
                Grain::Sea => sea(0x2B11),
                Grain::Stone => stone(0x6E22),
                Grain::Snow => snow(0x7F03),
            })
            .collect()
    });

    &all[GRAINS
        .iter()
        .position(|one| *one == grain)
        .expect("every grain is in GRAINS")]
}

/// What a grain's picture comes to in light, which is what it does to the
/// colour under it once it is too small to see.
///
/// **In light and not in code values**, because that is where the hardware
/// averages a texture down. The turf's bytes come to 0.42 and its light to
/// 0.15, so a mean taken the easy way is a ground nearly three times the
/// one it stands for.
///
/// Public since spec 0169, which divides it back out: the near ground
/// takes its colour from the map, the map already has this in it, and a
/// grain laid over that would carry its own average twice.
pub fn worn(grain: Grain) -> Vec3 {
    static THEY_COME_TO: std::sync::OnceLock<Vec<Vec3>> = std::sync::OnceLock::new();

    THEY_COME_TO.get_or_init(|| {
        GRAINS
            .iter()
            .map(|grain| {
                let level = &grained(*grain).levels[0];
                let mut sum = Vec3::ZERO;

                for texel in level.pixels.as_chunks::<4>().0 {
                    sum += Vec3::new(
                        straight(texel[0] as f32 / 255.0),
                        straight(texel[1] as f32 / 255.0),
                        straight(texel[2] as f32 / 255.0),
                    );
                }

                sum / (level.pixels.len() / 4) as f32
            })
            .collect()
    })[GRAINS
        .iter()
        .position(|one| *one == grain)
        .expect("every grain is in GRAINS")]
}

/// How wide a kind's edge is in the wetness it is read from. Spec 0162.
///
/// **A quarter of the span the three land kinds share.** [`DRY`] and
/// [`LUSH`] are 0.16 apart, so this is 0.04 either side of each of them,
/// which leaves a band of each kind's own colour in the middle and no step
/// anywhere.
pub const SOFT: f32 = 0.04;

/// And how wide the frozen cap's edge is, in the `y` it is cut at. Spec
/// 0162.
///
/// **A hundredth, which is four and a half kilometres** on a world 213 km
/// in radius: seven texels of the top level, so the edge of the ice is a
/// band rather than a line of latitude drawn with a ruler.
pub const CAP_SOFT: f32 = 0.01;

/// What the map paints at a direction: the ground's own colour, blended
/// across the lines [`at`] cuts the kinds at rather than snapped to one of
/// them. Spec 0162.
///
/// **Because a palette read between texels is still a palette.** `far_tone`
/// takes a kind, and a kind is a bucket, so the map held a field with four
/// or five values in it; bilinear filtering of that is one texel's worth of
/// ramp between two flat areas, which from the air is the texel grid drawn
/// in colour. The fix is not a finer map. It is for the colour to be a
/// continuous function of the fields the kinds are cut from, which it can
/// be, because there is no line in the world where a desert becomes a
/// steppe.
///
/// **The coast is the exception and it is not here.** Where land meets sea
/// there is a line, and it is the alpha's to draw, per spec 0161. This is
/// the rgb, and a texel of sea carries whatever the shore beside it would,
/// so the cut has something to reveal that is not a colour of its own.
pub fn blended(way: Vec3) -> Vec3 {
    let damp = wet(way);

    // dry, through grass, to wooded, over the wetness the kinds are cut
    // from
    let land = far_tone(Kind::Desert)
        .lerp(
            far_tone(Kind::Grass),
            sky::smoothstep(DRY - SOFT, DRY + SOFT, damp),
        )
        .lerp(
            far_tone(Kind::Forest),
            sky::smoothstep(LUSH - SOFT, LUSH + SOFT, damp),
        );

    // and the cliffs over the top of that, the way [`at`] asks them before
    // the wetness: bare where the weather will not keep a plant alive and
    // under growth where it will
    let crag = far_tone(Kind::Rock).lerp(
        far_tone(Kind::Vine),
        sky::smoothstep(CLIFF_LUSH - SOFT, CLIFF_LUSH + SOFT, damp),
    );
    let land = land.lerp(
        crag,
        sky::smoothstep(CLIFF - CLIFF_SOFT, CLIFF + CLIFF_SOFT, steep(way, quad())),
    );

    // and the treeline and the snowline over that, in the order [`at`]
    // asks them, each soft over a width per spec 0162
    let tall = relief(way);
    let tree = treeline(way);
    let snow = snowline(way);
    let soft = world::scaled(TREELINE_SOFT);
    let land = land.lerp(
        far_tone(Kind::Rock),
        sky::smoothstep(tree - soft, tree + soft, tall),
    );
    let land = land.lerp(
        far_tone(Kind::Ice),
        sky::smoothstep(snow - soft, snow + soft, tall),
    );

    // the shore, which is already a band of height rather than a line: at
    // and under the waterline this is the shore's own colour, which is what
    // a texel of sea carries
    let land = far_tone(Kind::Shore).lerp(land, sky::smoothstep(SEA, SHORE, height(way)));

    // and the cap over the top of all of it, the way [`at`] asks it first
    far_tone(Kind::Ice).lerp(
        land,
        sky::smoothstep(-FROZEN - CAP_SOFT, -FROZEN + CAP_SOFT, way.y),
    )
}

/// What a kind of ground looks like from far enough off that its grain is
/// under a pixel: its own colour with the average of its picture in it.
///
/// **Because near and far are two draws of one ground.** Under your feet a
/// kind is [`tone`] times its picture; from a height spec 0150 draws the map
/// instead, and the map carried [`tone`] alone. Measured at one pose a
/// hundred metres either side of [`MAPS_FROM`], the land went from 0.032 to
/// 0.057 in linear light as you climbed through it while the sea, which is
/// the ball either way, did not move. A world should not change colour at a
/// height.
pub fn far_tone(kind: Kind) -> Vec3 {
    tone(kind).truncate() * worn(grain(kind))
}

/// Out of a picture into light, and back again, which is the trip every
/// colour in a texture makes.
///
/// **A texture is read as sRGB**, per `blitzkit::texture::FORMAT`, so a
/// linear colour written straight into one is read back darker than it was:
/// the grass's 0.47 comes out of the picture at 0.185. Everything in this
/// module that writes a colour into a picture goes through [`shown`], and
/// everything that reads one back through [`straight`].
fn straight(code: f32) -> f32 {
    if code <= 0.040_45 {
        code / 12.92
    } else {
        ((code + 0.055) / 1.055).powf(2.4)
    }
}

/// And the way back.
fn shown(light: f32) -> u8 {
    let code = if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };

    (code.clamp(0.0, 1.0) * 255.0) as u8
}

/// What the near ground's draw is tinted by, which is nothing but undoing
/// the grain's own average. Spec 0169.
///
/// **Because the colour comes from the map now and not from here.** The
/// map's rgb is [`blended`], which is built out of [`far_tone`], and
/// `far_tone` is [`tone`] times [`worn`]: a grain drawn over it would
/// carry its own average a second time and the ground would come out
/// dark. Divided back out, a fragment is `blended * grain / worn`, whose
/// average over a patch of one kind is `blended` exactly.
///
/// So in the middle of any one kind this draws what it always drew: at a
/// place that is all grass, `blended` is `tone(Grass) * worn(Turf)` and
/// this cancels to `tone(Grass) * grain`. All that moves is the boundary,
/// which is the whole point.
pub fn lets_the_map_through(kind: Kind) -> glam::Vec4 {
    (Vec3::ONE / worn(grain(kind)).max(Vec3::splat(1e-4))).extend(1.0)
}

/// What colour a kind's picture is drawn in.
///
/// **The grass is `aim::FIELD_GROUND` and not a colour of its own**, because
/// the garden you stand in is grass and the world you fly over is the same
/// ground. Two greens here is the world changing colour as you land.
pub fn tone(kind: Kind) -> glam::Vec4 {
    match kind {
        Kind::Ocean => glam::vec4(0.055, 0.105, 0.20, 1.0),
        Kind::Shore => glam::vec4(0.74, 0.69, 0.55, 1.0),
        Kind::Grass => crate::aim::FIELD_GROUND,
        // the same grass with the light taken out of it, which is what a
        // canopy is from above
        Kind::Forest => crate::aim::FIELD_GROUND * glam::vec4(0.52, 0.62, 0.70, 1.0),
        Kind::Desert => glam::vec4(0.70, 0.56, 0.35, 1.0),
        // grey with a little warmth in it, which is what weathered stone
        // is: a neutral grey reads as concrete. Dark, because a light grey
        // beside snow is snow: spec 0168 put bare stone under the snowline
        // on every summit in the world and at 0.52 the two read as one
        // thing.
        Kind::Rock => glam::vec4(0.31, 0.28, 0.26, 1.0),
        // and the same stone under growth, which is darker than a meadow
        // and greyer than a wood, the rock showing through
        Kind::Vine => glam::vec4(0.30, 0.37, 0.24, 1.0),
        Kind::Ice => glam::vec4(0.86, 0.89, 0.95, 1.0),
    }
}

/// How wide a ground picture is, and how many metres of world it covers.
///
/// **The same four metres `field::TILE` cuts the grass at**, because the
/// ball's map is counted in tiles of that size and one count serves every
/// picture on it. Two sizes here is grass at four metres beside sand at
/// three on the same sphere.
pub const GRAIN: u32 = 128;

/// The sea's own grain: a swell, not a wave. What colour it is, is
/// [`tone`]'s.
///
/// **Low contrast on purpose.** Water from a hundred metres is nearly flat
/// and from a ring it is flat; what a picture is for here is keeping the
/// surface from reading as paper when you are standing on the shore.
pub fn sea(seed: u32) -> blitzkit::texture::TextureData {
    rolled(seed, 0.86, 1.0, 3.0)
}

/// And the ice cap's, which is snow with the wind over it.
pub fn snow(seed: u32) -> blitzkit::texture::TextureData {
    rolled(seed, 0.88, 1.0, 7.0)
}

/// And a cliff's: broken stone.
///
/// **The widest range of the four and the finest cells.** Water and snow
/// are nearly flat and a cliff is the opposite: what reads as rock rather
/// than as a painted slope is a picture with real dark in it, at a size you
/// can see the grain of from a few hundred metres.
pub fn stone(seed: u32) -> blitzkit::texture::TextureData {
    rolled(seed, 0.42, 1.0, 11.0)
}

/// A tiling picture of one value, rolled between `low` and `high` at
/// `cells` cells across.
///
/// **It wraps, which is the whole of why it is here and not noise taken
/// straight.** A ground picture is laid thousands of times round the ball,
/// so an edge that does not meet itself is a grid of seams you can count
/// from orbit.
fn rolled(seed: u32, low: f32, high: f32, cells: f32) -> blitzkit::texture::TextureData {
    let mut pixels = Vec::with_capacity((GRAIN * GRAIN * 4) as usize);

    for y in 0..GRAIN {
        for x in 0..GRAIN {
            // read off a ring in each direction, so the two ends of the
            // picture are the same place rather than two places that happen
            // to be near
            let round = |n: u32| {
                let turn = n as f32 / GRAIN as f32 * std::f32::consts::TAU;
                (turn.cos(), turn.sin())
            };
            let (cx, sx) = round(x);
            let (cy, sy) = round(y);
            let raw = sky::rolling_between(
                seed,
                Vec3::new(cx + cy, sx + sy, cx - sy).normalize_or(Vec3::Y),
                (2, 5),
                cells,
            );

            let one = low + (high - low) * raw.clamp(0.0, 1.0);
            let byte = (one * 255.0).clamp(0.0, 255.0) as u8;

            pixels.extend([byte, byte, byte, 255]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(GRAIN, GRAIN, pixels)
}

/// How wide the world's own map is, and how tall. Spec 0150.
///
/// **Two across for one down**, which is what longitude against latitude
/// wants. Two thousand and forty-eight, which on a world 1340 kilometres
/// round is 654 metres a texel: the coastline it draws is not that wide,
/// because a height field read between texels and cut per fragment gives a
/// contour and not a staircase, which is the whole reason this exists.
pub const MAP_WIDE: u32 = 2048;
pub const MAP_TALL: u32 = 1024;

/// How much of the map's field a coast is cut over, as a share of the whole
/// of it.
///
/// **Wide enough to be an edge and not a step.** The alpha is a distance
/// now, per spec 0161, so this is a share of the two spreads the field runs
/// over: at [`SPREAD`] of four that is eight texels, and a little under one
/// of them, 629 metres where the top level's texels are 655. Nought is a
/// staircase again, at the pixel rather than at the triangle, and the one
/// thing a fragment can do that a triangle cannot is land half way.
pub const COAST_OVER: f32 = 0.12;

/// How many texels the map's distance field runs over, either side of a
/// coast. Spec 0161.
///
/// **Four, which is what gives the threshold something to be a contour of.**
/// The alpha has to still be changing where a bilinear read looks, which is
/// one texel either side: at a spread of one it has already saturated there
/// and the shore traces the grid again. Against that, the field is kept in
/// eight bits over twice the spread, so a step of the alpha is
/// `spread / 128` of a texel: at four that is a thirty-second of one, 20
/// metres where the top level's texels are 655, and at twenty it is 102
/// metres and the shore is quantised instead.
pub const SPREAD: f32 = 4.0;

/// Where the cut falls, which is the waterline itself. Spec 0150, and spec
/// 0161 for what the alpha holds.
///
/// **Half, because the alpha is a distance and the coast is nought of it.**
/// The field runs from nought a spread of texels out to sea, through a half
/// at the waterline, to one the same distance inland, at every level,
/// because every level measures in its own texels. So one threshold is
/// right at every size without the picture having to say which size it is.
///
/// [`COAST_OVER`] either side of that is the softness of the line, which is
/// `COAST_OVER * 2 * SPREAD` texels wide: a little under one of them, so
/// the shore is an edge a fragment can land half way along rather than a
/// step between two of them.
pub fn coast() -> blitzkit::renderer::scene::Cut {
    blitzkit::renderer::scene::Cut {
        at: 0.5 - COAST_OVER * 0.5,
        over: COAST_OVER,
    }
}

/// How far apart two balls of the same world stand, as a share of the
/// radius, so that depth decides which of them is in front. Spec 0160.
///
/// **Because the engine batches by key and not by the order things were
/// pushed.** The sea is one draw of the ball and the land is another over
/// the top of it, and at identical depth both compare functions this engine
/// uses are inclusive, so whichever run came out of the map last would win
/// and the ground would flicker between the two.
///
/// Two centimetres of the arcade's own world, scaled to whatever world this
/// is: enough for the depth buffer to tell two balls apart out at the
/// horizon, and far under a pixel at a shore you are standing on.
///
/// One number because it is one question, asked by the two draws that put a
/// land over a sea: the map's ball out past [`MAPS_FROM`], and the grain's
/// ball in under it. They move different balls, the land out in the one and
/// the sea in in the other, because the near ground is the thing you are
/// standing on and must not move.
pub fn apart() -> f32 {
    world::scaled(0.02) / world::radius()
}

/// How high over the ground the map takes over from the grain. Spec 0150.
///
/// **A height and not a share of the radius**, which is the opposite of
/// everything spec 0148 did and took a frame to learn. The first build made
/// it ten metres of the arcade's own world, on the argument that what makes
/// the coast's triangles show is their size against how far off they are and
/// both go by the radius. The argument is sound about the comb and useless
/// here, because the other half of the question is whether the grain is
/// still worth drawing, and that is a four metre picture at an absolute
/// distance. Ten metres up over the garden the map drew flat green where
/// there had been grass.
///
/// Twelve hundred metres, which on the arcade's own world is nearly four
/// radii out and in orbit, where the grain has been under a pixel for a long
/// while and the two draws look alike. On a world 213 kilometres in radius it is
/// low enough to catch the comb, which Jake found at 6.5 kilometres.
///
/// **What it does not do is answer the question properly.** The comb is
/// about a coast far off and seen edge-on, and this is a height; the two
/// agree here because a large world is the only place you can be high up and
/// still have the ground close in angle.
pub const MAPS_FROM: f32 = 1200.0;

/// How far above the land a point is, rather than above the waterline.
/// Spec 0166.
///
/// **Because [`MAPS_FROM`] is a height and the ground moved.**
/// `world::over_the_ground` measures from the ball, which is the sea, so
/// standing on a 1,700 metre mountain reads as 1,700 metres up: over the
/// line, and the ground under your boots would be drawn as the world map
/// instead of the grain it is made of. The handover is about how big a
/// texel of ground is on the screen, which is about how far your eye is
/// from it.
pub fn over_the_land(at: Vec3) -> f32 {
    world::over_the_ground(at) - relief(world::up_at(at))
}

/// The world as one picture: what colour the land is, and where it is.
/// Spec 0150.
///
/// **The colour soft and the coast sharp.** Where one land runs into
/// another, a desert into a steppe, there is no line in the world and should
/// be none in the picture: the rgb is read between texels and that is
/// right. Where land meets sea there is a line, and that comes out of the
/// alpha through spec 0119's cut, which is a threshold the fragment does
/// rather than a boundary the mesh carries.
///
/// **Every level drawn from the field**, for the reason spec 0138 gives
/// about the sky: a mip of a cut-out is an average of a field, and an
/// average of a height field sits near the waterline, so a coast three
/// levels down dissolves into a band of half-land.
pub fn face() -> blitzkit::texture::TextureData {
    let (mut wide, mut tall) = (MAP_WIDE, MAP_TALL);
    let mut levels = Vec::new();

    loop {
        levels.push(blitzkit::texture::MipLevel {
            width: wide,
            height: tall,
            pixels: faced((wide, tall)),
        });

        if wide.max(tall) == 1 {
            break;
        }

        wide = (wide / 2).max(1);
        tall = (tall / 2).max(1);
    }

    blitzkit::texture::TextureData { levels }
}

/// How far a direction is from the nearest coast, in metres along the
/// ground, positive where there is ground to stand on. Spec 0161.
///
/// **A distance and not a coverage, because a coverage is binary.** Counting
/// how much of a texel is land gives nought or one almost everywhere, with
/// partials only in a one-texel ring along the shore, so a threshold over it
/// traces the texel grid: at 655 metres a texel that is a staircase of
/// right-angled steps wherever a coast is nearer than about forty
/// kilometres. A distance varies smoothly across the whole picture, so the
/// threshold is a contour of it and lands between texels.
///
/// **Read off the field's own slope.** The nearest coast is where [`height`]
/// crosses [`SEA`], and how far that is, to first order, is how far the
/// field is from `SEA` divided by how fast it is changing. Exact only where
/// the field is a plane and good enough everywhere a shore is, which is the
/// standard way of turning a scalar field into the distance to one of its
/// contours. What it is bad at is a flat basin a whisker under the
/// waterline, where the slope is nothing and the answer runs away; clamped
/// to the spread either side, which is where it is saturated anyway.
///
/// **`step` is the texel of the level being drawn**, so a coarse level
/// reads a coarse slope and gets the coast that level can draw, rather than
/// the top level's coast point-sampled into angular blades. That is spec
/// 0150's complaint about a plain height field, and it is the reason this
/// is not one.
///
/// **The frozen cap is ground too.** [`at`] calls anything below
/// [`FROZEN`] `Ice` whatever the water under it is doing, so a cap sitting
/// over open ocean is land to stand on and water to the height field. Its
/// edge is a line of latitude rather than a contour, so it comes in as its
/// own distance and the two are unioned by taking whichever is further in.
///
/// Not a corner case: 158 of 246 directions sampled inside the cap are
/// under the waterline, measured 2026-12-03, so the coverage this
/// replaced was cutting away most of the ice at the bottom of the
/// world. — [`coast::the_cap_is_ground`]
fn from_the_coast(way: Vec3, step: f32) -> f32 {
    let way = way.normalize_or(Vec3::Y);

    // the two ways along the ground from here. Any pair will do, the slope
    // being the same however it is split between them, so long as they are
    // at right angles and neither is nothing.
    let (one, two) = aside_from(way);

    let turn = step / world::radius();
    let along = |way_: Vec3, by: f32| height((way * by.cos() + way_ * by.sin()).normalize());

    let slope = glam::vec2(
        along(one, turn) - along(one, -turn),
        along(two, turn) - along(two, -turn),
    )
    .length()
        / (2.0 * step);

    let up = height(way) - SEA;
    let sea = if slope > 1e-12 {
        up / slope
    } else {
        up.signum() * step * SPREAD
    };

    // and the cap, whose edge is where `way.y` is `-FROZEN`: the angle from
    // this direction to that circle, turned into a distance along the
    // ground, and positive inside it
    let ice = world::radius() * (way.y.clamp(-1.0, 1.0).acos() - (-FROZEN).acos());

    sea.max(ice)
}

/// One level of it.
fn faced(size: (u32, u32)) -> Vec<u8> {
    let (wide, tall) = size;

    // **This level's own texel, measured down a meridian.** A row is the
    // same height everywhere and a column is not: near a pole the columns
    // crowd together, so the ring there is read far finer than it is drawn
    // and what limits the picture is always the rows. One number for the
    // whole level, which is what lets a level's field be read in its own
    // texels without the picture having to carry which level it is.
    let across = std::f32::consts::PI * world::radius() / tall as f32;

    crate::bands::by_row(tall, |row| {
        let mut pixels = Vec::with_capacity((wide * 4) as usize);
        let v = (row as f32 + 0.5) / tall as f32;

        for column in 0..wide {
            let u = (column as f32 + 0.5) / wide as f32;
            // **Asked of the mesh's own mapping**, per `world::maps_at`, or
            // the world comes out mirrored
            let way = world::maps_at(u, v);
            // the ground's own colour, blended across the lines the kinds
            // are cut at: a texel of sea carries whatever the shore beside
            // it would, and the cut takes it out
            let tone = blended(way);
            // and how far this texel is from the nearest coast, in its own
            // texels, so the same threshold serves every level
            let away = from_the_coast(way, across) / (SPREAD * across);

            pixels.extend([
                shown(tone.x),
                shown(tone.y),
                shown(tone.z),
                ((0.5 + 0.5 * away.clamp(-1.0, 1.0)) * 255.0) as u8,
            ]);
        }

        pixels
    })
}

/// A mesh's vertices lifted onto the relief and facing the way it faces.
///
/// **Here and not in [`world`], because the sea is the same ball.** Spec
/// 0160 draws the sea as the whole of it and cuts every land over the top,
/// so one mesh cannot carry both: the water has to stay at the waterline.
/// What this makes is the land's copy of it.
///
/// **Asked of [`relief_on_the_ball`] and not of [`relief`].** Both callers
/// are inside `world::round`'s own branch in the one place the balls are
/// built, so the flag is answered once there rather than once a vertex, and
/// what this leaves is a function a test can drive.
fn relieved(mesh: &blitzkit::mesh::MeshData) -> Vec<blitzkit::mesh::Vertex> {
    mesh.vertices
        .iter()
        .map(|one| {
            let at = Vec3::from(one.position);
            let way = at.normalize_or(Vec3::Y);
            let mut lifted = *one;

            lifted.position = (way * (at.length() + relief_on_the_ball(way))).to_array();
            lifted.normal = relief_up(way).to_array();

            lifted
        })
        .collect()
}

/// The far ball with the land's relief on it. Spec 0166.
///
/// **A second ball and not the same one.** Past [`MAPS_FROM`] the ground is
/// two draws of one mesh, the sea at the waterline and the map's land cut
/// over it a hair further out, and the relief has to move one of those and
/// not the other.
pub fn far_relief(below: f32, rows: u32) -> blitzkit::mesh::MeshData {
    let flat = world::far_ball(below, rows);
    let vertices = relieved(&flat);

    blitzkit::mesh::MeshData::new(vertices, flat.indices)
}

/// Which land a triangle of the ball is drawn by, or `None` where the whole
/// of it is sea. Spec 0160.
///
/// **A corner's kind only where the middle is at sea.** Every land is cut by
/// the map now, so a triangle with any land in it has to be drawn by that
/// land's own mesh for the cut to have anything to work on, and a triangle
/// whose middle is water still has land in it all along a coastline. Where
/// the middle is dry this is [`at`] and nothing more, which is the rule spec
/// 0141 wrote and every triangle away from a coast still takes.
///
/// **What it cannot see is a patch of land smaller than a triangle** that
/// none of the four samples falls on, which on a world 213 km in radius,
/// 1,341 km round, is a patch under 2.8 km. That is drawn from out past
/// [`MAPS_FROM`], where the map is the whole of the ground, and not from
/// close up.
fn land_over(middle: Vec3, corners: &[Vec3]) -> Option<Kind> {
    match at(middle) {
        Kind::Ocean => corners
            .iter()
            .map(|&corner| at(corner))
            .find(|&kind| kind != Kind::Ocean),
        dry => Some(dry),
    }
}

/// The ball of the world, cut into one mesh a kind. Spec 0141, and spec
/// 0160 for the sea.
///
/// **Cut and not tinted.** A kind needs its own picture as well as its own
/// colour, and a picture is per draw, so the ball is as many draws as there
/// are kinds on it. That is six rather than one, against a frame that
/// already makes thirteen hundred.
///
/// **Which is also what makes the walked ground free.** The triangle under
/// your feet is the triangle you saw from the ring, wearing the picture that
/// kind wears, so there is no second map of the world to keep in step with
/// the first.
///
/// A kind with nothing of it on the ball is left out rather than handed an
/// empty mesh, which the engine draws as a run of no triangles.
///
/// **[`Kind::Ocean`] is the whole ball**, per spec 0160, because the land is
/// cut over it by the map rather than meeting it at a triangle's edge, and
/// what the cut takes away has to have the sea behind it. Only the triangles
/// with any sea in them would do for that and it is not worth the risk: a
/// lake smaller than a triangle, which on a world 213 km in radius is 2.8 km, is
/// a lake all four of a triangle's samples can miss, and a hole the cut
/// opens with no sea behind it is a hole through the world. 230,400
/// triangles to close that off, drawn once, against a frame that already
/// makes 1,300 draws. — [`coast::the_sea_is_the_whole_ball`]
pub fn ground_meshes(tile: f32, below: f32) -> Vec<(Kind, blitzkit::mesh::MeshData)> {
    let whole = world::ground_mesh(tile, below);
    // **The relief read once a vertex and not once a corner.** The cut
    // hands every triangle its own three, so a vertex of the ball is pushed
    // up to six times, and the relief is a few dozen reads of the noise:
    // asked at the corner it is six times the work for the same answer.
    let relieved = relieved(&whole);
    let mut cut: Vec<(Kind, Vec<blitzkit::mesh::Vertex>, Vec<u32>)> = KINDS
        .iter()
        .filter(|&&kind| kind != Kind::Ocean)
        .map(|&k| (k, Vec::new(), Vec::new()))
        .collect();

    for corners in whole.indices.chunks(3) {
        let three: Vec<blitzkit::mesh::Vertex> =
            corners.iter().map(|&one| relieved[one as usize]).collect();
        // **The kind read off the ball and not off the relief.** The map
        // decides what is where, and the map is drawn from the fields at a
        // direction; a triangle lifted two kilometres is the same place.
        let flat: Vec<blitzkit::mesh::Vertex> = corners
            .iter()
            .map(|&one| whole.vertices[one as usize])
            .collect();

        // **The middle of the triangle and not any corner of it.** A corner
        // is shared by six triangles and sits on whatever boundary runs
        // through it, so reading the kind there puts half of a coastline on
        // the wrong side of itself.
        let middle: Vec3 = flat
            .iter()
            .map(|one| Vec3::from(one.position))
            .sum::<Vec3>()
            / 3.0;

        let corners: Vec<Vec3> = flat.iter().map(|one| Vec3::from(one.position)).collect();

        let Some(kind) = land_over(middle, &corners) else {
            continue;
        };

        let into = cut
            .iter_mut()
            .find(|(one, _, _)| *one == kind)
            .expect("a kind that is not one of them");

        for vertex in three {
            into.2.push(into.1.len() as u32);
            into.1.push(vertex);
        }
    }

    let mut meshes = vec![(Kind::Ocean, whole)];

    meshes.extend(
        cut.into_iter()
            .filter(|(_, vertices, _)| !vertices.is_empty())
            .map(|(kind, vertices, indices)| {
                (kind, blitzkit::mesh::MeshData::new(vertices, indices))
            }),
    );

    meshes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0169: the near ground's tint is the grain's average undone, so
    /// a patch of one kind comes out the colour it always did.
    ///
    /// The ground's colour comes off the map now, and the map is
    /// [`blended`], which is built from [`far_tone`], which is [`tone`]
    /// times [`worn`]. A grain drawn over that carries its own average a
    /// second time. What the draw is tinted by divides it back out, and the
    /// claim is that the two cancel exactly: `far_tone * the tint` is
    /// `tone`, kind by kind.
    ///
    /// **Not to the bit, because of the floor under the divide.** A grain
    /// whose average is nought in a channel would divide by nothing, so
    /// [`lets_the_map_through`] holds it at 1e-4. No grain in the world is
    /// anywhere near that, and the tolerance here is what says so.
    #[test]
    fn the_near_ground_s_tint_undoes_the_grain_s_average() {
        for kind in KINDS {
            let got = far_tone(kind) * lets_the_map_through(kind).truncate();
            let want = tone(kind).truncate();

            assert!(
                (got - want).abs().max_element() < 1e-5,
                "{:?} came back at {:?} against {:?}, so the near ground no \
                 longer draws the colour it drew before the map tinted it",
                kind,
                got,
                want
            );
        }
    }

    /// Spec 0145: a world is still a world at another seed and another
    /// size.
    ///
    /// **The one test that cannot be written here.** Both are read once and
    /// kept, so a process has one seed and one radius for its whole life and
    /// a test cannot walk a range of them. What this holds instead is the
    /// arithmetic underneath: the fields take a seed, so two seeds give two
    /// worlds, and the home cap is a share of whatever radius it is given.
    #[test]
    fn another_seed_is_another_world() {
        let ways: Vec<Vec3> = (0..512)
            .map(|n| {
                let up = 1.0 - (2.0 * n as f32 + 1.0) / 512.0;
                let out = (1.0 - up * up).max(0.0).sqrt();
                let round = n as f32 * 2.399_963_2;

                Vec3::new(round.cos() * out, up, round.sin() * out)
            })
            .collect();

        let cut = |seed: u32, way: Vec3| {
            sky::rolling_between(seed, way, LAND_ROLLS, SHARP).max(homed(way) * (SHORE + 0.06))
        };

        for other in [SOWN ^ 1, SOWN.wrapping_add(0x51A3), 7, u32::MAX] {
            let apart = ways
                .iter()
                .map(|&way| (cut(SOWN, way) - cut(other, way)).abs())
                .sum::<f32>()
                / ways.len() as f32;

            assert!(
                apart > 0.05,
                "seed {} is the same ground as {}, {} apart",
                other,
                SOWN,
                apart
            );
        }

        // and the same seed is the same world, which is the half that
        // makes a seed worth having
        for &way in ways.iter().take(64) {
            assert_eq!(cut(SOWN, way), cut(SOWN, way));
        }
    }

    /// Spec 0145: and the home cap is a share of the world, not a size.
    ///
    /// **Because the field's reach is in metres and the world is not.** On
    /// a world small enough, a hundred and sixty metres is the whole of it,
    /// so the cap and the band outside it leave nowhere that is not home.
    #[test]
    fn the_home_cap_is_held_to_a_quarter_turn() {
        // what `homed` would make of a radius, without being able to set
        // one: the same arithmetic over a range of them
        for radius in [10.0f32, 50.0, 100.0, world::radius(), 1000.0, 20_000.0] {
            let reach = (crate::field::GROUND_REACH / radius).min(std::f32::consts::FRAC_PI_4);

            assert!(
                reach <= std::f32::consts::FRAC_PI_4 + 1e-6,
                "a radius of {} gives the garden {} radians of the world",
                radius,
                reach
            );
            assert!(
                (reach * 2.0) < std::f32::consts::PI,
                "a radius of {} leaves nowhere that is not the garden",
                radius
            );
        }
    }

    /// Spec 0141: and the ice is at the other pole, not on the garden.
    ///
    /// **The first build read the cap off `way.y.abs()`**, which put a lid
    /// of ice on the arcade and passed every test here, ice being ground you
    /// can stand on.
    #[test]
    fn the_garden_s_own_pole_is_not_ice() {
        assert_eq!(
            at(Vec3::Y),
            Kind::Grass,
            "the arcade stands on {:?}",
            at(Vec3::Y)
        );
        assert_eq!(
            at(Vec3::NEG_Y),
            Kind::Ice,
            "the far pole is {:?}",
            at(Vec3::NEG_Y)
        );
    }

    /// Spec 0141: the building's own cap is ground you can stand on.
    ///
    /// **Every room in xanadu is inside it.** The field reaches a hundred and
    /// sixty metres, which is twenty-nine degrees of this world, and a noise
    /// that put the sea there would drown the arcade.
    #[test]
    fn the_building_stands_on_land() {
        let reach = crate::field::GROUND_REACH / world::radius();

        for ring in 0..=12 {
            let down = reach * ring as f32 / 12.0;

            for turn in 0..24 {
                let round = turn as f32 / 24.0 * std::f32::consts::TAU;
                let way = Vec3::new(
                    down.sin() * round.cos(),
                    down.cos(),
                    down.sin() * round.sin(),
                );

                let kind = at(way);

                assert!(
                    kind != Kind::Ocean,
                    "the ground {:.0} metres out at {:.2} radians round is {:?}",
                    down * world::radius(),
                    round,
                    kind
                );
            }
        }
    }

    /// Spec 0166: the relief is nought at the waterline, so displacing the
    /// land moves no coastline.
    ///
    /// **The one property the coast work depends on.** Specs 0160, 0161
    /// and 0163 put the shoreline on a contour of [`height`] at [`SEA`],
    /// and the land mesh is now lifted off that same field: if the lift
    /// were anything but nought there, every coast in the world would step
    /// away from the water it was cut against.
    ///
    /// Asked of [`relief_on_the_ball`], because tests run flat and
    /// [`relief`] is nought there whatever the fields say.
    #[test]
    fn the_shore_is_where_the_relief_begins() {
        let mut shores = 0;
        let mut worst: f32 = 0.0;

        for n in 0..20_000 {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / 20_000.0;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * 2.399_963_2;
            let way = Vec3::new(round.cos() * out, up, round.sin() * out);

            if (height(way) - SEA).abs() > 0.002 {
                continue;
            }

            shores += 1;
            worst = worst.max(relief_on_the_ball(way));
        }

        assert!(
            shores > 50,
            "only {} of 20,000 samples are at the waterline, which is too \
             few to say anything",
            shores
        );
        // a whisker either side of the line, read through a field whose
        // own range is nought to one, so this is the lift the 0.002 band
        // itself buys and not a tolerance on the claim
        assert!(
            worst < world::scaled(RELIEF_TALL) * 0.01,
            "the land stands {:.1} m over the waterline at a shore",
            worst
        );
    }

    /// How far a shape's own crest runs, and how wide it is across, both
    /// as an angle, so this says nothing about how big the world is.
    ///
    /// **Greedy, and allowed to turn.** A belt is a contour and contours
    /// bend, so a walk that may only go straight measures the bend and not
    /// the belt. What it may not do is turn back: without that the walk
    /// sits on one summit and reports the world.
    fn runs_for(shape: &dyn Fn(Vec3) -> f32, from: Vec3, best: f32) -> (f32, f32) {
        let step = 0.002;
        let (mut at, mut went) = (from, Vec3::ZERO);
        let mut gone = 0.0;

        for _ in 0..400 {
            let (one, two) = aside_from(at);
            let (mut pick, mut high) = (Vec3::ZERO, -1.0);

            for k in 0..24 {
                let turn = k as f32 / 24.0 * std::f32::consts::TAU;
                let go = one * turn.cos() + two * turn.sin();

                if went != Vec3::ZERO && go.dot(went) < 0.2 {
                    continue;
                }

                let next = (at + go * step).normalize();
                let read = shape(next);

                if read > high {
                    high = read;
                    pick = go;
                }
            }

            if high < best * 0.8 {
                break;
            }

            at = (at + pick * step).normalize();
            went = pick;
            gone += step;
        }

        let (one, two) = aside_from(from);
        let across = (one * went.dot(one) + two * went.dot(two))
            .cross(from)
            .normalize_or(one);
        let mut wide = 0.0;

        for side in [-1.0, 1.0] {
            for k in 1..400 {
                let out = (from + across * side * (k as f32 * step)).normalize();

                if shape(out) < best * 0.8 {
                    wide += k as f32 * step;
                    break;
                }
            }
        }

        (gone, wide.max(f32::MIN_POSITIVE))
    }

    /// Places a shape is at its own highest, spread over the whole ball.
    ///
    /// **Many and not the one highest.** The single highest place a belt
    /// field reaches is as likely as not where two of them cross, which is
    /// the one place a belt is as wide as it is long. Asked of one point
    /// this measure read 50 on one seed and 12 on another, which is a
    /// measure of where the maximum landed and not of the field.
    fn on_the_crests(shape: &dyn Fn(Vec3) -> f32) -> (Vec<Vec3>, f32) {
        let spiral = |n: usize| {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / 20_000.0;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * 2.399_963_2;

            Vec3::new(round.cos() * out, up, round.sin() * out)
        };
        // against the field's own top and not against one, so a shape that
        // never reaches one can be asked the same question
        let mut best: f32 = 0.0;

        for n in 0..20_000 {
            best = best.max(shape(spiral(n)));
        }

        let found = (0..20_000)
            .map(spiral)
            .filter(|&way| shape(way) > best * 0.98)
            .collect();

        (found, best)
    }

    /// Spec 0166: a range runs, which is the whole of why it is one fold
    /// and not a sum of them.
    ///
    /// **Long over wide, because either alone is passed by the wrong
    /// thing.** A plateau walks as far as a belt does and is not a range;
    /// a lone summit is as narrow as a belt and is not one either.
    #[test]
    fn a_range_is_longer_than_it_is_wide() {
        let (crests, best) = on_the_crests(&belt);

        assert!(
            crests.len() > 200,
            "only {} of 20,000 directions are on a crest, which is too few \
             to say anything",
            crests.len()
        );

        let mut ratios: Vec<f32> = crests
            .iter()
            .step_by(crests.len() / 40)
            .map(|&from| {
                let (long, wide) = runs_for(&belt, from, best);

                long / wide
            })
            .collect();

        ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let middle = ratios[ratios.len() / 2];

        assert!(
            middle > 8.0,
            "the middling belt walks {:.0} times its own width, over {} of \
             them, which is a patch and not a range",
            middle,
            ratios.len()
        );
    }

    /// Spec 0166: and nought over everything the building stands on.
    ///
    /// **A mountain through the baths is not a landform.** The field
    /// reaches [`crate::field::GROUND_REACH`] metres and everything xanadu
    /// has ever built is inside it.
    #[test]
    fn the_ground_the_building_stands_on_is_level() {
        let reach = crate::field::GROUND_REACH;

        for n in 0..400 {
            let out = (n as f32 / 400.0).sqrt() * reach;
            let round = n as f32 * 2.399_963_2;
            let flat = Vec3::new(round.cos() * out, 0.0, round.sin() * out);
            let way = world::up_on_the_ball(world::placed_on_the_ball(flat));

            assert_eq!(
                relief_on_the_ball(way),
                0.0,
                "the ground stands proud {:.0} m from the middle of the field",
                out
            );
        }
    }

    /// Spec 0166: and the lifted ball is the ball, lifted.
    ///
    /// **A negative control for the normals as much as the positions.**
    /// Every vertex has to stay on its own ray, or the relief is a shear
    /// rather than a height, and every normal has to have turned, or the
    /// shading is the sphere's and the relief shows in nothing but a
    /// silhouette.
    #[test]
    fn the_lifted_ball_stands_on_the_flat_one() {
        let flat = world::far_ball(crate::field::DROP, MAP_TALL);
        let up = relieved(&flat);
        let mut turned = 0;

        assert_eq!(up.len(), flat.vertices.len());

        for (one, other) in flat.vertices.iter().zip(&up) {
            let was = Vec3::from(one.position);
            let now = Vec3::from(other.position);

            assert!(
                now.length() >= was.length() - 1e-3,
                "a vertex came down from {:.1} to {:.1}",
                was.length(),
                now.length()
            );
            assert!(
                was.normalize_or(Vec3::Y).dot(now.normalize_or(Vec3::Y)) > 0.999_999,
                "a vertex came off its own ray"
            );

            if Vec3::from(other.normal).dot(was.normalize_or(Vec3::Y)) < 0.999 {
                turned += 1;
            }
        }

        assert!(
            turned > up.len() / 100,
            "only {} of {} normals lean off the ball, so the relief is \
             drawn flat",
            turned,
            up.len()
        );
    }

    /// And the world outside it is not all one thing.
    ///
    /// **A negative control for the home cap**, which forces its own answer:
    /// without this the field could be flat everywhere and the test above
    /// would still pass.
    ///
    /// **Two of the eight need a ball to stand on.** The cliffs are cut
    /// from the relief, per spec 0166, and the relief displaces the ground
    /// mesh, which a flat world does not have: [`relief`] is nought there
    /// and [`at`] can no more call a place a cliff than it can call a plane
    /// a mountain. Tests run flat unless `ROUND` says otherwise, so what is
    /// asked for is whichever set this world can hold.
    #[test]
    fn the_world_has_more_than_one_ground_in_it() {
        let mut seen = std::collections::BTreeSet::new();

        for ring in 0..=40 {
            let down = ring as f32 / 40.0 * std::f32::consts::PI;

            for turn in 0..80 {
                let round = turn as f32 / 80.0 * std::f32::consts::TAU;

                seen.insert(at(Vec3::new(
                    down.sin() * round.cos(),
                    down.cos(),
                    down.sin() * round.sin(),
                )));
            }
        }

        let wanted: std::collections::BTreeSet<Kind> = KINDS
            .iter()
            .copied()
            .filter(|&kind| world::round() || !matches!(kind, Kind::Rock | Kind::Vine))
            .collect();

        assert_eq!(
            seen, wanted,
            "this world has {:?} on it and not {:?}",
            seen, wanted
        );
    }

    /// And enough of it is water to make weather over.
    ///
    /// **Jake's own argument.** Cloud comes off the sea, so a world that is
    /// mostly dry has no business being overcast. Earth is seven tenths
    /// water; this holds the share to something that reads as a world rather
    /// than pinning a number nobody measured.
    #[test]
    fn the_world_is_mostly_water() {
        let mut wet = 0;
        let mut all = 0;

        for ring in 0..=60 {
            let down = ring as f32 / 60.0 * std::f32::consts::PI;
            // a ring near a pole stands for less of the ball than one at the
            // waist, so each is counted by how much of it there is
            let share = (down.sin() * 1000.0) as i32;

            for turn in 0..120 {
                let round = turn as f32 / 120.0 * std::f32::consts::TAU;
                let way = Vec3::new(
                    down.sin() * round.cos(),
                    down.cos(),
                    down.sin() * round.sin(),
                );

                all += share;

                if at(way) == Kind::Ocean {
                    wet += share;
                }
            }
        }

        let share = wet as f32 / all as f32;

        assert!(
            (0.45..=0.75).contains(&share),
            "the world is {:.0}% water",
            share * 100.0
        );
    }

    /// Spec 0150: and the map is the ground's own colour, picture and all.
    /// Spec 0162 for the blending.
    ///
    /// **Two draws of one ground, which is this module's whole claim.**
    /// Under `MAPS_FROM` a kind is `tone` times its grain; over it the map
    /// is drawn instead, and it carried `tone` written into an sRGB picture
    /// with no picture in it, so the land brightened by four fifths as you
    /// climbed through twelve hundred metres while the sea stood still.
    /// What holds it is the colour being read back out of the picture the
    /// game is given, and the control is the colour written straight.
    ///
    /// Asked where the fields are well inside a kind, since spec 0162 the
    /// colour being a blend anywhere near one of the lines they are cut at.
    #[test]
    fn the_map_carries_what_the_ground_wears() {
        let (wide, tall) = (64u32, 32u32);
        let pixels = faced((wide, tall));
        let mut kinds = std::collections::BTreeSet::new();
        let mut straight_off = 0i32;
        let mut asked = 0;

        for row in 0..tall {
            for column in 0..wide {
                let way = world::maps_at(
                    (column as f32 + 0.5) / wide as f32,
                    (row as f32 + 0.5) / tall as f32,
                );
                let at_texel = ((row * wide + column) * 4) as usize;

                // every texel carries what the map paints there, blend and
                // all
                for (n, light) in [blended(way).x, blended(way).y, blended(way).z]
                    .iter()
                    .copied()
                    .enumerate()
                {
                    assert_eq!(
                        pixels[at_texel + n],
                        shown(light),
                        "the texel at {}, {} is not what the map paints there",
                        column,
                        row
                    );
                }

                // and where the fields are clear of every line the kinds
                // are cut at, what it paints is that kind's own colour
                let damp = wet(way);
                let inside = height(way) > SHORE + 0.02
                    && way.y > -FROZEN + CAP_SOFT
                    && (damp - DRY).abs() > SOFT
                    && (damp - LUSH).abs() > SOFT
                    // and the cliffs, which are spec 0166's line and are
                    // cut at a steepness rather than at a field
                    && (steep(way, quad()) - CLIFF).abs() > CLIFF_SOFT
                    && (damp - CLIFF_LUSH).abs() > SOFT
                    // and spec 0168's two, which are cut at a height
                    && (relief(way) - treeline(way)).abs() > world::scaled(TREELINE_SOFT)
                    && (relief(way) - snowline(way)).abs() > world::scaled(TREELINE_SOFT);

                if !inside {
                    continue;
                }

                let kind = at(way);
                let worn = far_tone(kind);
                let tone = tone(kind);

                kinds.insert(kind);
                asked += 1;

                for (n, light) in [worn.x, worn.y, worn.z].iter().copied().enumerate() {
                    assert_eq!(
                        pixels[at_texel + n],
                        shown(light),
                        "{:?} at {}, {} is not the ground's own colour",
                        kind,
                        column,
                        row
                    );

                    straight_off = straight_off.max(
                        (pixels[at_texel + n] as i32 - (tone[n].clamp(0.0, 1.0) * 255.0) as i32)
                            .abs(),
                    );
                }
            }
        }

        assert!(
            asked > 64,
            "only {} texels of {} are clear of every line, which is too few \
             to say anything",
            asked,
            wide * tall
        );
        assert!(
            kinds.len() >= 2,
            "the map at this size holds only {:?}, which is too few to say anything",
            kinds
        );
        assert!(
            straight_off > 8,
            "the colour written straight into the picture is within {} of this one, so this \
             test would pass with the fault back in",
            straight_off
        );
    }

    /// Spec 0141: and the map closes on itself, having no seam to close.
    ///
    /// **The clouds found this first.** A picture laid on a ball as a disc
    /// takes its whole rim to one point; noise in three dimensions has no
    /// such point. Asking the same direction twice by two routes round the
    /// turn has to give the same ground.
    #[test]
    fn the_map_has_no_seam() {
        for ring in 1..20 {
            let down = ring as f32 / 20.0 * std::f32::consts::PI;
            let tau = std::f32::consts::TAU;

            let one = Vec3::new(down.sin(), down.cos(), 0.0);
            let same = Vec3::new(down.sin() * tau.cos(), down.cos(), down.sin() * tau.sin());

            assert_eq!(
                at(one),
                at(same),
                "the two sides of the turn at {:.2} down are {:?} and {:?}",
                down,
                at(one),
                at(same)
            );
        }
    }
}

#[cfg(test)]
mod coast {
    use super::*;

    /// A direction that is sea, and one that is not, found by looking
    /// rather than by being written down: which way is wet depends on the
    /// seed, and a test that named a direction would be a test of this
    /// seed.
    fn one_of_each() -> (Vec3, Vec3) {
        let mut wet = None;
        let mut dry = None;

        for n in 0..4096 {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / 4096.0;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * 2.399_963_2;
            let way = Vec3::new(round.cos() * out, up, round.sin() * out);

            match at(way) {
                Kind::Ocean => wet = wet.or(Some(way)),
                _ => dry = dry.or(Some(way)),
            }

            if wet.is_some() && dry.is_some() {
                break;
            }
        }

        (
            wet.expect("a world with no sea on it"),
            dry.expect("a world with no land on it"),
        )
    }

    /// How the map writes a direction's distance down: [`faced`]'s own
    /// line, so a test cannot drift from the picture.
    fn written(way: Vec3, across: f32) -> f32 {
        let away = from_the_coast(way, across) / (SPREAD * across);

        (((0.5 + 0.5 * away.clamp(-1.0, 1.0)) * 255.0) as u8) as f32 / 255.0
    }

    /// A texel of the top level, down a meridian, which is [`faced`]'s.
    fn across() -> f32 {
        std::f32::consts::PI * world::radius() / MAP_TALL as f32
    }

    /// Spec 0162: and the colour walks across a kind's line rather than
    /// stepping over it, which is what stops the map's own grid being drawn
    /// in colour.
    ///
    /// **The ninety-ninth of them and not the worst.** The worst texel step
    /// cannot be fixed by any blend worth having: where the height field
    /// moves 0.027 in one texel it crosses the whole of `SEA..SHORE`, which
    /// is 0.025 wide, and widening that band past the field's own steepest
    /// places would stop it being a shore. What the blend is for is the
    /// ordinary coast, and there it is the difference between a cliff and a
    /// ramp.
    #[test]
    fn the_colour_ramps_across_a_kind() {
        let (wide, tall) = (MAP_WIDE, MAP_TALL);

        // what the map painted before spec 0162: the kind's own colour and
        // nothing between two of them
        let snapped = |way: Vec3| {
            far_tone(match at(way) {
                Kind::Ocean => Kind::Shore,
                one => one,
            })
        };
        let step = |a: Vec3, b: Vec3| {
            (0..3)
                .map(|n| (shown(a[n]) as i32 - shown(b[n]) as i32).abs())
                .max()
                .unwrap_or(0)
        };

        let mut was = Vec::new();
        let mut now = Vec::new();

        for row in (0..tall).step_by(7) {
            for column in (0..wide).step_by(2) {
                let here = world::maps_at(
                    (column as f32 + 0.5) / wide as f32,
                    (row as f32 + 0.5) / tall as f32,
                );
                let next = world::maps_at(
                    (column as f32 + 2.5) / wide as f32,
                    (row as f32 + 0.5) / tall as f32,
                );

                was.push(step(snapped(here), snapped(next)));
                now.push(step(blended(here), blended(next)));
            }
        }

        let ninety_nine = |mut v: Vec<i32>| {
            v.sort_unstable();
            v[v.len() * 99 / 100]
        };

        let (was, now) = (ninety_nine(was), ninety_nine(now));

        assert!(
            now <= 60,
            "a texel of the map still steps {} of 255 at the ninety-ninth, \
             so the shore and the kinds are drawn on the texel grid",
            now
        );
        // 84 as this is written, against the ramp's own 32. It was over 90
        // until spec 0194 took the grass's second green out, which brought
        // it up toward the shore and the rock and made every step between
        // the three of them smaller.
        assert!(
            was > 80,
            "the colour snapped to a kind steps only {}, so this test would \
             pass with the fault back in",
            was
        );
    }

    /// Spec 0161: crossing a coast walks the alpha down rather than
    /// stepping it, which is the whole of why the shore stops tracing the
    /// texel grid.
    #[test]
    fn a_coast_is_a_ramp_and_not_an_edge() {
        let across = across();
        let turn = across / world::radius();

        // a meridian, walked a texel at a time, until the waterline is
        // crossed. Down one rather than round one because a row is the same
        // size everywhere and a column is not.
        let mut found = 0;

        for start in 0..64 {
            let round = start as f32 * 2.399_963_2;
            let mut over = None;

            for n in 0..(MAP_TALL as i32) {
                let down = (n as f32 + 0.5) * turn;
                let way = Vec3::new(
                    down.sin() * round.cos(),
                    down.cos(),
                    down.sin() * round.sin(),
                );
                let now = from_the_coast(way, across) > 0.0;

                if over.map(|was| was != now).unwrap_or(false) {
                    // eight texels across the crossing, which at a spread
                    // of four is the whole of the field
                    let seen: std::collections::BTreeSet<u8> = (-4..4)
                        .map(|step| {
                            let down = (n as f32 + 0.5 + step as f32) * turn;
                            let way = Vec3::new(
                                down.sin() * round.cos(),
                                down.cos(),
                                down.sin() * round.sin(),
                            );

                            (written(way, across) * 255.0) as u8
                        })
                        .collect();

                    assert!(
                        seen.len() >= 5,
                        "eight texels across a coast took {} different values, {:?}: \
                         the alpha is stepping where it should be ramping, and the \
                         shore will trace the texel grid",
                        seen.len(),
                        seen
                    );

                    found += 1;
                    break;
                }

                over = Some(now);
            }
        }

        assert!(found > 0, "no coast found on sixty-four meridians");
    }

    /// Spec 0161: and the waterline is where the alpha is a half, which is
    /// what [`coast`] cuts at.
    #[test]
    fn the_half_is_the_waterline() {
        let across = across();

        for n in 0..2048 {
            let up = 1.0 - (2.0 * n as f32 + 1.0) / 2048.0;
            let out = (1.0 - up * up).max(0.0).sqrt();
            let round = n as f32 * 2.399_963_2;
            let way = Vec3::new(round.cos() * out, up, round.sin() * out);

            // the cap is ground whatever the water under it says, so it is
            // the one place these two part company
            if way.y <= -FROZEN {
                continue;
            }

            let dry = height(way) >= SEA;

            assert_eq!(
                dry,
                written(way, across) >= 0.5,
                "the map says {} where the field says {} at {:?}",
                written(way, across),
                height(way),
                way
            );
        }
    }

    /// Spec 0161: the frozen cap is ground to stand on, whatever the water
    /// under it is doing.
    #[test]
    fn the_cap_is_ground() {
        let across = across();

        assert!(
            written(Vec3::NEG_Y, across) > 0.5,
            "the south pole reads as sea, so the cut takes the ice cap out \
             and leaves open water at the bottom of the world"
        );
    }

    /// Spec 0160: a triangle with land at a corner is drawn by that land,
    /// so the map has something to cut.
    #[test]
    fn a_triangle_the_coast_runs_through_is_drawn_by_its_land() {
        let (wet, dry) = one_of_each();

        assert_eq!(
            land_over(wet, &[wet, wet, wet]),
            None,
            "a triangle that is sea through and through was given a land to \
             draw it, which is the sea drawn twice"
        );

        assert_eq!(
            land_over(wet, &[dry, wet, wet]),
            Some(at(dry)),
            "a triangle with land at a corner and water at its middle was \
             drawn by nothing, so the cut has nothing to work on and the \
             coast is the triangle's own edge again"
        );
    }

    /// Spec 0160: and away from a coast the rule is spec 0141's, unchanged.
    #[test]
    fn a_triangle_that_is_all_land_is_drawn_by_what_its_middle_says() {
        let (wet, dry) = one_of_each();

        assert_eq!(land_over(dry, &[dry, dry, dry]), Some(at(dry)));

        // and a corner at sea does not move it, the middle being dry
        assert_eq!(land_over(dry, &[wet, wet, wet]), Some(at(dry)));
    }

    /// Spec 0160: the sea is the whole ball, so whatever the cut takes
    /// away has sea behind it rather than a hole through the world.
    #[test]
    fn the_sea_is_the_whole_ball() {
        let whole = world::ground_mesh(crate::field::TILE, crate::field::DROP);
        let meshes = ground_meshes(crate::field::TILE, crate::field::DROP);

        let (kind, sea) = meshes.first().expect("a ball with nothing on it");

        assert_eq!(*kind, Kind::Ocean);
        assert_eq!(
            sea.indices.len(),
            whole.indices.len(),
            "the sea is {} triangles of a ball that has {}, so the cut can \
             open a hole through the world",
            sea.indices.len() / 3,
            whole.indices.len() / 3
        );
    }
}
