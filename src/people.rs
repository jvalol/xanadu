//! The first people in this building. Spec 0033.
//!
//! **Because forty lamps blinking is not forty guests changing rooms.** Spec
//! 0029 settled that a guest is the light under a shut door, which is right
//! for a corridor at rest and wrong for one in motion: spec 0030's whole
//! demonstration was a row of strips going out and coming back on, and Jake
//! watched it and said it would make more sense if there were bodies
//! actually moving rooms.
//!
//! What is left is the figure and its gait.

/// How tall somebody is, and where they come apart.
///
/// **Four parts and three colours, which is the whole of why the first one
/// did not work.** It was a single lathe from crown to toe in one colour: a
/// shape of a person in one material, which is what a shop window puts
/// clothes on. Jake walked up to it and called it a creepy mannequin, and
/// that is the word for it.
///
/// So a head, a torso, two legs and two arms, and the head is not the colour
/// of the coat and the coat is not the colour of the trousers. No face and
/// no hands still: those are detail the corridor cannot carry. What makes
/// somebody read as dressed is where the colour changes, not what is drawn
/// on them.
pub const TALL: f32 = 1.73;

/// How one person differs from the next in the body rather than the
/// coat.
///
/// **Because a crowd of one mesh is a crowd of one person.** Spec 0033
/// gave everybody a coat, trousers and a head of their own and left the
/// body identical: same height, same build, same outline. Colour does
/// the work at a glance and then the eye notices the outline repeating,
/// which is the second thing that reads as mannequins after the missing
/// face.
///
/// Nothing dramatic. Height within a hand either way of `TALL` and
/// build within an eighth, which is the spread a room full of people
/// actually has. A figure half again as tall as its neighbour is a
/// different problem.
#[derive(Clone, Copy)]
pub struct Build {
    /// A share of `TALL`.
    pub tall: f32,
    /// A share of how wide the parts are drawn: the limbs and the head.
    pub wide: f32,
    /// And the chest, which goes further either way. See `STOUTER`.
    pub girth: f32,
}

/// How tall and how heavy the person with this seed is.
///
/// **Hashed rather than indexed.** The wardrobe is four coats picked by
/// `seed % 4`, and taking the build off the same four would tie a
/// height to a coat: every person in the green coat the same height as
/// every other, which is worse than no variety at all because it is a
/// pattern. This is a different mix of the same number.
pub fn built(seed: usize) -> Build {
    let mut n = (seed as u32).wrapping_mul(0x9E37_79B9) ^ 0x5BF0_3635;
    let mut roll = move || {
        n ^= n << 13;
        n ^= n >> 17;
        n ^= n << 5;

        (n % 10_000) as f32 / 10_000.0
    };

    let tall = 1.0 + (roll() - 0.5) * 2.0 * TALLER;
    let wide = 1.0 + (roll() - 0.5) * 2.0 * HEAVIER;

    Build {
        tall,
        wide,
        girth: wide + (roll() - 0.5) * 2.0 * STOUTER,
    }
}

/// How far either way of the standard a person may be.
pub const TALLER: f32 = 0.075;
pub const HEAVIER: f32 = 0.11;

/// And how much further the chest alone may go.
///
/// **Because a build is not one number.** `wide` scaled the arms, the
/// legs, the chest and the head together, so everybody was the same
/// person photographed from nearer or further away: that is a zoom,
/// not a build. Stature spread one way and girth the other is what
/// tells two people apart across a room.
///
/// It is added to `wide` rather than rolled on its own, so a barrel
/// chest does not arrive on twig arms. Together they give the chest
/// 0.165 either way against the limbs' 0.11, which is roughly how the
/// two actually run in a population.
///
/// **0.055 and not 0.11, since the torso is the hips too.** One
/// number scales the whole garment, so a chest an eighth under the
/// limbs is also hips an eighth under the legs hanging off them, and
/// those builds pushed a thigh through the coat before any other did.
/// Nobody's hips are narrower than their own thighs, and the spread
/// that said otherwise was bought at the price of the slim builds
/// being wrong rather than slim. The chest still runs half again as
/// far as the limbs do, which is the whole of what this is for.
///
/// The head is deliberately left out of it, on `wide` alone. Head
/// breadth is the measurement that varies least on a grown person, and
/// a heavy man with a head a fifth over size is the doll Jake started
/// this by naming.
pub const STOUTER: f32 = 0.055;

/// The bar of shadow over the eyes, which is how you can tell which way
/// somebody is facing.
///
/// **Not a face.** A face at corridor distance is a promise the geometry
/// cannot keep, and spec 0033 settled that. But a head with no front at
/// all is a thing that might be looking at you, and that is most of what
/// is left of the uncanny once the proportions are right. One bar across
/// the brow says which way somebody is turned and says nothing else.
/// **Two of them, above the eyes.** It was one bar across 82% of the face,
/// which at the far end of a corridor is a brow and at arm's length in a
/// mirror is a visor: it covered spec 0061's eyes entirely, so the whole
/// face was a dark stripe. Jake, 2026-11-09: the figure needs work.
///
/// Two answers to "no face" had been stacked on one head, each right for its
/// own distance. A pair of brows is both answers at once, because that is
/// what a brow is, and it leaves the eyes somewhere to be.
///
/// Up the head from the chin at nought to the crown at one, so this sits
/// above `EYE_UP` the way a brow sits above an eye.
pub const BROW_UP: f32 = 0.57;
/// How far the pair reaches across the face, and the gap between them.
pub const BROW_WIDE: f32 = 0.62;
pub const BROW_APART: f32 = 0.16;
/// **A brow is a line and not a patch.** 0.042 was the height of the one
/// bar, where it read as the shadow under a brow ridge. Halved into a pair
/// it came out square, which is two eyes drawn in the wrong place and above
/// the real ones. A brow is about a centimetre.
pub const BROW_TALL: f32 = 0.013;
/// **How thick a brow is through, which is millimetres.** 0.055 was most
/// of a head's radius, and a flat bar laid across a round head sticks out
/// at its ends by however far the head has curved away: the brows poked
/// off the sides of the skull like the edge of a visor. Jake, 2026-11-09,
/// the eyebrows poke out noticeably.
///
/// **Then they went the other way.** The answer to the poking was to set
/// the bar at the depth of its own outer end, which buried everything
/// inboard of that in the head: fifteen millimetres deep at the inner
/// end, so what was left on the face was a dash at each temple. Jake,
/// 2026-12-21: *their faces don't land.*
///
/// The bar lies along the chord now, per `laid_across`, so this is only
/// how thick it is: half of it stands off the face at the ends and a
/// little under half of that at the middle, where the head bulges past
/// the chord. Thinner than that bulge and the middle of the brow
/// disappears, which `tests::a_brow_shows_along_its_whole_length` holds.
pub const BROW_OUT: f32 = 0.009;

/// What a figure is made to look like.
///
/// **Two populations, on purpose.** The arcade's guests are people in a
/// corridor and want to be plain: spec 0033 settled what they are and
/// why they have no faces. The ones at the top of the bridge are not
/// guests who wandered outside. Jake wants a little style on them, and
/// the style that costs this renderer nothing is carving: a thing that
/// in life also has no face, so the absence stops being a gap.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Guest,
    /// The watchman at the top of the bridge, and nobody else. Spec 0055.
    Carved,
    /// The ones already in Valhalla. Spec 0056.
    ///
    /// **Carved like him, and without his horn.** They were `Carved`,
    /// which is the whole kit, so every one of them was holding
    /// Gjallarhorn. Jake saw it and said he thought that was just
    /// Heimdall. It is: the horn he has held since the world began and
    /// sounds once is not something a hall full of people each have one
    /// of, and it is the one thing on him that says he is the gate
    /// rather than another of them.
    Einherjar,
}

impl Look {
    /// Whether this one is cut from a block rather than grown: the head,
    /// the cloak and the helm. Both of the ones at the top of the climb
    /// are, which is what makes them read as somebody rather than as
    /// guests who came outside.
    pub fn carved(self) -> bool {
        matches!(self, Look::Carved | Look::Einherjar)
    }

    /// And whether Gjallarhorn hangs from the left fist, which is his
    /// alone.
    pub fn horn(self) -> bool {
        matches!(self, Look::Carved)
    }
}

/// How many sides a carved part has.
///
/// **Few, and that is the whole point.** Eighteen is a lathe turning so
/// fine that the facets are gone, which is right for somebody at the
/// far end of a corridor. A carving shows the cuts. Seven was tried on
/// the guests on 2026-10-21 and made them hooded, but the fault there
/// was a crown closing to a point, not the count: [`carved_head`] ends
/// flat, the way a billet does when the carver stops.
pub const CUT_SIDES: u32 = 9;

/// How many sides a cap of hair has.
///
/// **More than a body's, because what it sits on is smooth.** The skull
/// was a lathe with the same count and the same facets, so the two
/// agreed facet for facet and the cap covered it. A carved skull is the
/// true ellipse, which stands proud of an eighteen-sided cap wherever
/// that cap's facets fall away from it: what came out was a scalloped
/// hairline with skin showing through each notch. Spec 0388.
///
/// Its own number and not `COAT_SIDES`, which happens to be near it:
/// one is a loop that goes out and comes back and the other is a cap on
/// a smooth egg, and the next change to either should not move the
/// other.
pub const HAIR_SIDES: u32 = 44;

/// How far the cloak hangs down the figure, and how wide at each end.
///
/// **The one change that buys the most at a distance.** A coloured
/// cylinder thirty metres off is nothing. A cloak is immediately
/// somebody, because the outline stops being a person's and becomes a
/// shape nobody mistakes for furniture.
/// **A mantle over the shoulders, not a cloak to the calf.** A full
/// cloak is open down the front and this is a lathe, which cannot be:
/// closed all the way round and hanging to mid calf it swallowed the
/// arms and the legs and came out a barrel with a head on it. Cut to
/// the chest, the same closed cone reads as cloth over the shoulders
/// and leaves the figure underneath it a figure.
///
/// **And it hangs, which until 2026-12-26 it did not.** It was 0.68
/// across at the throat and 0.47 at the hem: widest where the neck is
/// 0.116 and narrowing to the waist, which is a lampshade and not a
/// garment. Jake had the cloth named first on his list of what made
/// these people unnatural, and then on the next clip said they looked
/// the same as before. They did: the clip was in the steading and the
/// coat that had just been given a belt and a hem is worn by the
/// village out in the field, while everybody up here wears this.
/// Cloth over a shoulder falls away from the body as it goes down,
/// so the throat is the narrow end now and the hem the wide one.
///
/// How wide at each end is `CLOAK_SHAPE`, which is the one account of
/// it: a pair of constants beside these two was a second, and a second
/// account of a number is a number that drifts.
pub const CLOAK_FROM: f32 = 1.47;
pub const CLOAK_TALL: f32 = 0.74;

/// How wide it is where it leaves the shoulder, and at the hem.
pub const CLOAK_WIDE: f32 = 0.600;
pub const CLOAK_HEM: f32 = 0.650;

/// How wide it is, hem to throat.
///
/// **A power curve made an umbrella out of it.** Jake, 2026-12-27:
/// *they look like they're wearing umbrellas.* One power from the
/// throat to the hem swells hardest at the top and flattens toward the
/// bottom, so the cloth left the neck steeply and then ran out almost
/// level: a canopy on a stick, with a rim standing out in the air. The
/// fall of real cloth is the other shape. It goes out fast to clear
/// the shoulder and then hangs, within a few degrees of plumb the rest
/// of the way down, which is what the last four rows here are.
///
/// 0.6457 is where the arm hangs off, and there is no row at it: the
/// shoulder is the thing the cloth has to clear rather than a place it
/// turns, and `the_cloak_covers_the_shoulders` reads it off whatever
/// the rows either side give.
///
/// **And it is as narrow as the arms under it allow.** Jake,
/// 2026-12-27, off a clip: *nobody wears a top that is nearly twice
/// the width of their own shoulders, it looks ridiculous.* It was
/// 0.70 at the hem and 0.787 at the crest of a fold, against arms
/// spanning 0.50 and a head 0.15 across: five and a quarter heads
/// wide on a body three heads across the shoulders. Every
/// centimetre of it was being spent twice, once to clear the arm and
/// again on a flare below the arm that has nothing to clear.
///
/// So the hem is the shoulder's own width and the cloth hangs plumb
/// from there, and the shoulder's width is what
/// `the_cloak_covers_the_shoulders` asks for and a twentieth more. The
/// rest of the way down is nothing to cover, so there is nothing to
/// pay for.
///
/// **0.65 of that, and then 0.60 once the arms came in.** The first
/// cut was all the garment had to give on its own: what the cloth has
/// to clear is the upper arm, and the arm was out at 0.195 because the
/// chest was 0.45. With the chest at 0.36 and the arm at 0.172 the
/// same rule gives 0.60, which is 4.3 head-widths against the 5.05 it
/// started at. Every one of those centimetres is the body's and not
/// the cloth's: this number is read off the arm under it and has never
/// been picked.
/// **And it goes out at a shoulder's slope and not a funnel's.** Jake,
/// 2026-12-30, standing in the hall: *it looks like a skirt around the
/// neck.* The cloth reached the arm, which hangs off at `ARM_FROM`,
/// 1.3456, and was 0.5967 across by 1.372: that was never the fault
/// and the first reason written here said it was. What it did was get
/// there too steeply. Twenty-two centimetres out while dropping ten is
/// a slope of twenty-four degrees, and the top of a shoulder somebody
/// has laid cloth over is nearer twelve: what reads at twenty-four is
/// a cone hung off a throat, which is also what a skirt gathered at a
/// waist is. The same width arrives by 1.421 now, which is thirteen
/// degrees.
/// How far the cloth falls while it is going out over the shoulder,
/// and how wide it is at each step of that fall: nought at the throat
/// and one at the shoulder's own edge.
///
/// **In metres down from the throat and not as a share of the whole.**
/// The rows used to be `v` up the cloak, so every one of them moved
/// when the length did, and a cloak to the thigh would have spread its
/// shoulder over a quarter of a metre. What goes over a shoulder is
/// the same five centimetres however long the cloth below it is.
pub const CLOAK_SHOULDER: f32 = 0.049;

/// What share of the cloth's rows are spent going over the shoulder.
///
/// **Jake, 2026-12-31:** *the shoulders look like they're built from
/// stacked ovals, or the previous simplistic geometry we used.* They
/// were one ring. The shoulder is 49 millimetres of a cloak 740 long,
/// which at `CLOAK_STEPS` of 14 is **0.93 of a row**: the whole of the
/// curve that makes a shoulder a shoulder was a single flat band, and
/// a smoother profile through it would have drawn exactly the same
/// thing.
///
/// Rows where the bend is rather than more rows: the fall below is
/// very nearly straight, so the nine it keeps are nine more than it
/// needs, and `v` costs the same either way.
///
/// In rows, since that is the thing being shared out, and a whole
/// number of them: at 0.34 of `v` the fifth straddled the shoulder's
/// edge, half of it on the curve and half on the fall, and came out
/// turning 2.1 where the four above it each turned 1.9. A row either
/// goes over the shoulder or hangs off it. `cloak_shoulder_v` is where
/// that puts the last of them.
pub const CLOAK_OVER_ROWS: u32 = 5;

/// How far down from the throat `v` has fallen, in metres.
///
/// **One account of it.** `cloak_profile` turns this into a width and
/// `cloak_open` turns it into a height to measure an arm against, and
/// the two were each doing `(1.0 - v) * CLOAK_TALL` separately. They
/// agreed while that was a straight line and would not survive this
/// one being bent.
/// Where the last row that goes over the shoulder sits in `v`.
pub fn cloak_shoulder_v() -> f32 {
    1.0 - CLOAK_OVER_ROWS as f32 / CLOAK_STEPS as f32
}

/// How many rows below the shoulder the cloth takes to come off the
/// yoke and onto the body's own section.
///
/// **There has to be some.** The cloth is tight over the shoulders and
/// loose below them, so the two regimes meet somewhere; met in one
/// step it is a ring in the mesh, and spread over the whole fall the
/// cape is nowhere the body's own depth, which is what spec 0394 is
/// about. Two rows is a sixth of a metre of wool.
pub const CLOAK_RELAXES: u32 = 2;

/// The highest `v` at which the cloth hangs on the body's own section
/// rather than lying on the shoulder or coming off it.
pub fn cloak_hangs_v() -> f32 {
    cloak_shoulder_v() - CLOAK_RELAXES as f32 / CLOAK_STEPS as f32
}

/// Which `v` is that far down from the throat: `cloak_down` backwards.
///
/// **Four places turned a height into a `v` by hand** and every one of
/// them was `1.0 - down / CLOAK_TALL`, which was the whole truth until
/// spec 0402 bent `v` to put five rows over the shoulder. They all
/// still passed, since each is a clearance checked at a height that
/// merely stopped being the height it names. Spec 0404 found them.
///
/// **Asked by tests and not by the game**, which only ever goes the
/// other way: the mesh is built from `v` and the drawing never has a
/// height it needs a `v` for.
#[cfg(test)]
pub fn cloak_up(down: f32) -> f32 {
    let over = 1.0 - cloak_shoulder_v();
    let fell = match down < CLOAK_SHOULDER {
        true => down / CLOAK_SHOULDER * over,
        false => over + (down - CLOAK_SHOULDER) / (CLOAK_TALL - CLOAK_SHOULDER) * (1.0 - over),
    };

    1.0 - fell
}

pub fn cloak_down(v: f32) -> f32 {
    let fell = (1.0 - v).clamp(0.0, 1.0);

    let over = 1.0 - cloak_shoulder_v();

    match fell < over {
        true => fell / over * CLOAK_SHOULDER,
        false => CLOAK_SHOULDER + (fell - over) / (1.0 - over) * (CLOAK_TALL - CLOAK_SHOULDER),
    }
}

/// How wide the cloth is at the throat, before it goes anywhere.
pub const CLOAK_THROAT: f32 = 0.160;

/// The torso at its widest, through the body, as a share of `girth`.
///
/// Where the arms hang, which `torso_profile` says is 0.88 up it and
/// says in a table, so this reads the table rather than repeating the
/// row.
pub fn chest_deep() -> f32 {
    (0..=100)
        .map(|n| torso_profile(n as f32 / 100.0).1)
        .fold(0.0f32, f32::max)
        * TORSO_DEEP
}

/// How wide the cloth's section is through the body at the shoulders.
///
/// **Jake, 2026-12-31:** *too elipsoid. broad shoulders is good, disc
/// like from an above angle is not, they need to look like shoulders.
/// not inverted saucers/dishes.* Measured on build 0, the cloth at the
/// shoulder's edge came out 0.582 across by 0.407 through, the same
/// 0.70 it carries everywhere, and from overhead that is a dish. A
/// head on that body is 0.148 across, so the shoulders were 3.9 heads
/// broad and 2.8 deep: the breadth is the half he wants kept and the
/// depth is twice a person's.
///
/// A shoulder is a yoke over a chest and not a tube round one, so the
/// chest under it is what sets this and nothing else: the torso at its
/// widest plus the cloth's own thickness either side. Divided by
/// `TORSO_DEEP`, because `worn_as` squashes every section by that and
/// the body's depth is already in this one. It comes to 0.397, which
/// draws 0.254 metres on that build, 1.7 heads.
pub fn cloak_yoke() -> f32 {
    (chest_deep() + CLOAK_CLOTH * 2.0) / TORSO_DEEP
}

/// How wide the cloth's section is through the body at a height up it,
/// against `cloak_profile`'s width across it.
///
/// Over the shoulder it goes to `cloak_yoke` on the same parabola the
/// width uses, so the two land flat together and neither creases. The
/// throat is `CLOAK_THROAT` in both, because a neck goes through it
/// and a slot there would cut into one.
///
/// Below the shoulder it flares by exactly what the width flares by.
/// One sheet of cloth hanging clear of a body does not widen one way
/// and hold still the other, and that keeps the cape a band the whole
/// way down rather than a bell.
pub fn cloak_through(v: f32) -> f32 {
    let down = cloak_down(v.clamp(0.0, 1.0));

    match down < CLOAK_SHOULDER {
        true => {
            let over = down / CLOAK_SHOULDER;

            CLOAK_THROAT + (cloak_yoke() - CLOAK_THROAT) * over * (2.0 - over)
        }
        false => {
            let fallen = ((down - CLOAK_SHOULDER) / (CLOAK_TALL - CLOAK_SHOULDER)).clamp(0.0, 1.0);
            let wide = CLOAK_WIDE + (CLOAK_HEM - CLOAK_WIDE) * fallen;
            let shoulder = cloak_shoulder_v();
            let loose = ((shoulder - v) / (shoulder - cloak_hangs_v()).max(1e-6)).clamp(0.0, 1.0);

            // flat at both ends of the blend: the yoke's curve lands
            // flat and the body's section is a straight fall, so a
            // smoothstep between them leaves no corner at either
            cloak_yoke() + (wide - cloak_yoke()) * loose * loose * (3.0 - 2.0 * loose)
        }
    }
}

/// How deep the cloth's own section is against how wide, before the
/// draw squashes it by `TORSO_DEEP`.
///
/// **One account of it**, because anything reading an angle off the
/// cloth has to undo the squash to find it, and the squash is no
/// longer one number up the whole cloak.
pub fn cloak_squashed(v: f32) -> f32 {
    cloak_through(v) / cloak_profile(v).1.max(1e-6)
}

/// How deep the cloth hangs against how wide, which is the body's own
/// ratio and not a number anybody picked: [`TORSO_DEEP`].
///
/// **A circle of cloth round a body that is not one.** `cloak_cloth`
/// multiplied both axes of the section by the same half-width, so a
/// garment 0.60 across hung as a 0.60 circle round a torso 0.36 wide
/// and a quarter of a metre deep, standing seventeen centimetres off
/// the chest with nothing under it. That is the other half of why it
/// read as a skirt: a skirt is a cone of cloth touching nothing, and
/// this was one.
/// What a garment built round a figure is scaled by, to be worn on
/// this build.
///
/// **One place, since spec 0394.** `main` had this written out beside
/// the push and `cloak_cloth` had a second copy of the depth in it, so
/// the squash went on twice and the cape was a third shallower than
/// the body in it: at a stride the hands came out through the back.
/// A garment and the chest under it have to agree about how deep a
/// person is, and that is one number.
pub fn worn_as(build: &Build) -> glam::Vec3 {
    // The chest takes `girth` rather than `wide`, so a build is two
    // numbers and not a zoom: see `STOUTER`. The limbs and the head
    // keep `wide`.
    glam::vec3(build.girth, build.tall, build.girth * TORSO_DEEP)
}

/// The cloak's section: the fall of the cloth gathered into folds down
/// it.
///
/// **Folds round it and not along it.** The old ones were a ripple in
/// the profile, which varies with height alone, so every fold was a
/// hoop round the cloak rather than a crease down it and the only
/// thing it changed was the taper. Cloth hangs in vertical folds, and
/// those are what break a cone's silhouette: at the hem the outline is
/// scalloped, which no traffic cone is.
///
/// **And not an even rosette.** Eight folds of one depth at one
/// spacing is a pie crust, which is a made thing and reads as one. A
/// slower crease laid over them puts the deep ones somewhere rather
/// than everywhere. Three of it: a whole number, so the seam still
/// closes, and one that lines up with eight only once the whole way
/// round.
pub const CLOAK_FOLDS: f32 = 8.0;
pub const CLOAK_SLACK: f32 = 3.0;
pub const CLOAK_FOLD_DEEP: f32 = 0.125;
pub const CLOAK_SIDES: u32 = 48;
pub const CLOAK_STEPS: u32 = 14;

/// How near somebody has to be for their cloak to be worth building.
///
/// **Because the cloth was costing 22 milliseconds a frame in the
/// cellar.** Spec 0410. The four cloaks are rebuilt point by point
/// every frame, and `MeshData::surface` asks for each point five
/// times to difference a normal, so [`cloak_worn`] ran 14,700 times
/// a frame wherever you were standing, for three figures at the
/// steading and a watchman on the bridge who were usually three
/// kilometres off and behind you.
///
/// **Measured off the drift and not off the mesh.** What freezing a
/// cloak costs is how far a point of it would have moved, which is
/// up to 238 millimetres between a still cloak and one the wind and
/// a raised arm have taken hold of. A frame at the engine's 60
/// degree `fov_y` is `2·d·tan(30°)` tall, so at this distance that
/// drift is a 583rd of the frame: under two pixels on a frame a
/// thousand lines tall, where the whole figure is twenty-five. —
/// `tests::a_frozen_cloak_drifts_less_than_two_pixels`
///
/// **And far enough out to keep the bridge head.** Nothing in this
/// building stands between fifteen metres and three kilometres of a
/// cloak except the bridge itself, so the distance only decides one
/// place: the head of the climb, where the watchman is a hundred
/// metres off and is the thing you are looking at. He keeps his
/// cloth. The three kilometres everywhere else is what this is for.
pub const CLOAK_READS: f32 = 120.0;

/// Whether a cloak worn at `at` is near enough the eye to rebuild.
///
/// **Its own function so a test can read it**, since the frame this
/// is asked in holds a renderer and no test here may build one.
pub fn cloak_worth_building(eye: glam::Vec3, at: glam::Vec3) -> bool {
    eye.distance_squared(at) <= CLOAK_READS * CLOAK_READS
}

/// How far the cloth stands out of its section at an angle round it,
/// one at a crest and about minus one in a trough.
pub fn cloak_crease(round: f32) -> f32 {
    (round * CLOAK_FOLDS).cos() * 0.72 + (round * CLOAK_SLACK + 0.8).cos() * 0.28
}

/// How square the cloth's section is where it lies on the shoulders.
///
/// **Two is a circle, and a person has two shoulders.** A surface of
/// revolution squashed front to back is still an ellipse, and there is
/// no shoulder anywhere in an ellipse: the cloth came off the neck as
/// one smooth dome and Jake said it was very stiff and barely readable
/// as a top someone would wear. Cloth on somebody is a flat panel down
/// the front, a flat panel down the back, and a corner at each
/// shoulder where it goes over. That is a squared section, and it
/// relaxes to round by the hem, where there is nothing under the cloth
/// to hold a corner in it.
pub const CLOAK_SQUARE: f32 = 2.7;

/// A point on a superellipse of that squareness.
pub fn cornered(round: f32, how: f32) -> (f32, f32) {
    let (sin, cos) = round.sin_cos();
    let pull = 2.0 / how.max(2.0);

    (
        cos.signum() * cos.abs().powf(pull),
        sin.signum() * sin.abs().powf(pull),
    )
}

/// The cloak, hanging from the shoulders.
pub fn cloak_profile(v: f32) -> (f32, f32) {
    let down = cloak_down(v.clamp(0.0, 1.0));
    // over the shoulder, and then hanging off it
    let wide = match down < CLOAK_SHOULDER {
        true => {
            // **One curve and not three straight segments.** The table
            // it replaces broke slope twice going over and then a
            // third time at the edge, where it went from 4.18 out per
            // metre down to 0.036 in one step: a flat shelf meeting a
            // vertical tube, which is the crease Jake could see. This
            // lands on the shoulder's edge going straight down, so the
            // fall below carries on from it with no corner at all.
            //
            // **A parabola, after two others.** A quarter ellipse was
            // the first build: it leaves the throat horizontal, which
            // is true of a real shoulder and puts 61 per cent of the
            // flare in the first of the five rows there, and in that
            // many bands a true thing drawn coarsely is a flat collar.
            // A quarter sine spends 32 per cent on it but flattens too
            // fast at the end, leaving one band turning 2.5 where its
            // neighbours turn 1.4.
            //
            // This one's slope falls off straight, so every band turns
            // by the same 1.8, which is as even as five bands get.
            let over = down / CLOAK_SHOULDER;

            CLOAK_THROAT + (CLOAK_WIDE - CLOAK_THROAT) * over * (2.0 - over)
        }
        false => {
            let fallen = ((down - CLOAK_SHOULDER) / (CLOAK_TALL - CLOAK_SHOULDER)).clamp(0.0, 1.0);

            CLOAK_WIDE + (CLOAK_HEM - CLOAK_WIDE) * fallen
        }
    };

    (-down, wide)
}

/// How much wider than the round section the cloth stands at `u`, with
/// the folds in it: deepest at the hem where the cloth has the most
/// slack, and gone at the throat where it is gathered.
pub fn cloak_fold(round: f32, v: f32) -> f32 {
    1.0 + cloak_crease(round) * CLOAK_FOLD_DEEP * (1.0 - v)
}

/// Everything about one wearer that shapes their cloak this frame.
///
/// **Which is why there is a cloak a wearer.** Spec 0393 gave each of
/// them their own mesh for the wind alone; spec 0395 adds where their
/// arms are, and no two of them are standing the same way either.
#[derive(Clone)]
pub struct Wearing {
    pub build: Build,
    /// how far over the wind is holding the hem, and which way, in this
    /// wearer's own frame
    pub lean: f32,
    pub toward: f32,
    /// each arm as a string of balls, worked out once a wearer a frame
    /// rather than once a stitch
    beads: [[(glam::Vec3, f32); ARM_BEADS]; 2],
    /// what the cloth is lying on, in the cloak mesh's own `y`, or
    /// nothing where the wearer is on their feet. See [`cloak_floor`].
    rests_on: Option<f32>,
}

/// How many balls an arm is, bones and hand together.
///
/// **A string of balls and not a slice through a cylinder.** Spec 0395
/// asked where the arm crossed each ring's height, which wants the
/// thickness over the cosine of the tilt, because a slice across a
/// leaning cylinder is an ellipse. That term runs away: an arm with its
/// elbow out is most of the way to level, where the widening goes to
/// six times the arm. A ball has no tilt, its slice is exact
/// arithmetic, and the ball on the end is the round end the same spec
/// had to write out as a case of its own. Both of those go.
///
/// Sixteen down the two bones and eight along the hand. The cloth
/// scallops between them by under two millimetres, against the
/// twenty-four of `CLOAK_OVER`.
pub const ARM_BONE_BEADS: usize = 16;
pub const ARM_HAND_BEADS: usize = 8;
pub const LOAD_BEADS: usize = 10;
pub const ARM_BEADS: usize = ARM_BONE_BEADS + ARM_HAND_BEADS + LOAD_BEADS;

/// What a hand is carrying, as far as the cloth needs to know it.
///
/// **Jake, 2026-12-30: *do the carried loads too.*** A pail, a log and
/// a sack are drawn in the fist and none of them was in the model, so
/// the cloak went through a load the way it went through the hand, and
/// a sack is 0.40 across where a hand is 0.085.
///
/// A ball every so far down `along` from the fist, which is the same
/// string the arm already is. Where it hangs from is the fist that
/// `Wearing` works out, so there is one account of that too.
#[derive(Clone, Copy)]
pub struct Carried {
    /// which way it hangs off the fist, in the wearer's own frame
    pub along: glam::Vec3,
    pub long: f32,
    pub round: f32,
}

/// How a thing held in a hand hangs, which is plumb, in the frame the
/// cloth is cut in.
///
/// **Not straight down the mesh's own y.** The draw hangs a load by the
/// world's up and the cloak carries the body's lean, so in the cloth's
/// own terms a plumb load leans back by exactly what the body leans
/// forward. Somebody reaching over a fire leans 0.42.
///
/// **No test holds this.** Taking the lean out leaves
/// `nothing_carried_goes_through_the_cloth` green at every lean
/// `gesture` writes: it tips the load back, away from the cloth, so
/// ignoring it is wrong and never short. It is here because it is
/// where the load is, not because anything would catch it going.
pub fn hangs_plumb(lean: f32) -> glam::Vec3 {
    glam::Quat::from_axis_angle(glam::Vec3::X, -lean) * -glam::Vec3::Y
}

impl Wearing {
    /// Somebody standing the way `arms` says, a shoulder and an elbow
    /// each side.
    pub fn on(
        build: Build,
        lean: f32,
        toward: f32,
        arms: [[f32; 2]; 2],
        carried: [Option<Carried>; 2],
        rests_on: Option<f32>,
    ) -> Self {
        let mut beads = [[(glam::Vec3::ZERO, 0.0); ARM_BEADS]; 2];

        for (leg, arm) in beads.iter_mut().enumerate() {
            let side = match leg {
                0 => 1.0,
                _ => -1.0,
            };
            let [swung, bent] = arms[leg];
            // where the draw hangs a carried thing: a hand's width down
            // the forearm from the wrist, which in a hand's own length
            // is this far along it
            let fist = hand_down(&build, swung, bent, side, HAND_WIDE / HAND_LONG).0;

            for (n, one) in arm.iter_mut().enumerate() {
                *one = match n {
                    n if n < ARM_BONE_BEADS => arm_down(
                        &build,
                        swung,
                        bent,
                        side,
                        n as f32 / (ARM_BONE_BEADS - 1) as f32,
                    ),
                    n if n < ARM_BONE_BEADS + ARM_HAND_BEADS => hand_down(
                        &build,
                        swung,
                        bent,
                        side,
                        (n - ARM_BONE_BEADS) as f32 / (ARM_HAND_BEADS - 1) as f32,
                    ),
                    // **Nought across where there is nothing.** A ball of
                    // no size is never the nearest thing to a stitch and
                    // never lifts it, so an empty hand costs the arithmetic
                    // and not the cloth.
                    n => match carried[leg] {
                        Some(load) => {
                            let f = (n - ARM_BONE_BEADS - ARM_HAND_BEADS) as f32
                                / (LOAD_BEADS - 1) as f32;

                            (fist + load.along * (f * load.long), load.round)
                        }
                        None => (glam::Vec3::ZERO, 0.0),
                    },
                };
            }
        }

        Self {
            build,
            lean,
            toward,
            beads,
            rests_on,
        }
    }

    /// Nobody in particular, standing still in no wind: the cloak as it
    /// is cut rather than as anybody is wearing it.
    pub fn nobody() -> Self {
        Self::on(
            Build {
                tall: 1.0,
                wide: 1.0,
                girth: 1.0,
            },
            0.0,
            0.0,
            [[0.0; 2]; 2],
            [None; 2],
            None,
        )
    }
}

/// Which way the wind crosses this building, how far over it holds a
/// cloak's hem, how much more in a gust, and how often it gusts.
///
/// **Because a cape that does not move is a board.** Jake, 2026-12-30:
/// *a cape flows, with motion and wind [...] right now it reads weak and
/// flimsy.* Spec 0392 gave it the length. Nothing on these figures has
/// ever moved but their legs.
///
/// **`WIND_FROM` is a yaw in the world**, so every wearer leans the same
/// way whichever way they are facing. Four of them stand within sight of
/// each other up here, and four winds is no wind at all. It costs a mesh
/// a wearer, which is what `CLOAKS` is: the cloth is a different shape on
/// each of them at the same second, so there is nothing to share.
pub const WIND_FROM: f32 = 2.1;
pub const WIND_SWAY: f32 = 0.26;
pub const WIND_GUST: f32 = 0.18;
pub const WIND_BEAT: f32 = 0.55;

/// How far over the wind is holding a hem just now.
///
/// Two beats that do not divide, so it never comes round on a count
/// anybody can watch: the trick `cloak_fold` plays round the cloth,
/// played along the clock instead.
pub fn wind_lean(since: f32) -> f32 {
    let blown = (since * WIND_BEAT).sin() * 0.62 + (since * WIND_BEAT * 2.7 + 1.3).sin() * 0.38;

    WIND_SWAY + WIND_GUST * blown
}

/// How much of that has reached this height of the cloth: none at the
/// shoulder and all of it at the hem.
///
/// **Which is the whole reason this is in the mesh and not on the
/// garment.** Leaning the cloak as one piece about the throat was built
/// first and is nearly free, needing no mesh at all. It cannot be made
/// to work: the sideways travel is the drop from the throat times the
/// sine, so it is already 50 millimetres at the forearm, where the
/// cloth only clears the arm by about 30. Widening the cape does not
/// buy that back, because the lean grows with the drop and the flare
/// does not; it only moves the place the arm comes through further
/// down. Graded, the forearm sees a third of the swing and the hem sees
/// all of it.
///
/// Squared rather than straight, because cloth hanging off a shoulder
/// bends rather than hinging: near the top it is held by what it is
/// lying on and only the free part below swings.
pub fn cloak_caught(v: f32) -> f32 {
    let down = cloak_down(v);
    let below = ((down - CLOAK_SHOULDER) / (CLOAK_TALL - CLOAK_SHOULDER)).clamp(0.0, 1.0);

    below * below
}

/// One point of the cloak with the wind in it, leaning `lean` at the hem
/// toward `toward` in the wearer's own frame.
///
/// **It swings rather than shears.** Every ring of the cloth keeps its
/// own distance below the shoulder it hangs from, so it rises as it goes
/// over, which is what a hem on a pivot does. Displacing sideways alone
/// would stretch the cloth by a couple of centimetres at full gust and
/// read as the garment growing.
pub fn cloak_blow(at: glam::Vec3, v: f32, lean: f32, toward: f32) -> glam::Vec3 {
    // how far this ring hangs below the shelf across the shoulders,
    // which is what it swings on
    let below = -CLOAK_SHOULDER - at.y;

    if below <= 0.0 {
        return at;
    }

    let blows = glam::vec2(toward.sin(), -toward.cos());
    let out = glam::vec2(at.x, at.z).normalize_or_zero();
    // how much of this part of the cloth the wind is behind, which is
    // none of the side it is pressing flat
    let lifted = out.dot(blows).max(0.0);
    let (gone, held) = (lean * cloak_caught(v) * lifted * lifted).sin_cos();
    let went = blows * below * gone;

    glam::vec3(at.x + went.x, -CLOAK_SHOULDER - below * held, at.z + went.y)
}

/// How much the cloth stands off a limb it is lying on, and how wide
/// the swell either side of it is.
///
/// **A soft shoulder and not a step.** The lift is a largest-of between
/// the cloth's own radius and what the arm under it needs, and a plain
/// largest-of creases along the line where the two cross. Six
/// centimetres of blend is about a hand's width of cloth either side of
/// the limb, which is what a sleeve of a cloak looks like.
pub const CLOAK_OVER: f32 = 0.024;
pub const CLOAK_DRAPES: f32 = 0.06;

/// A largest-of with a soft shoulder on it.
fn lifted(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);

    a + (b - a) * h + k * h * (1.0 - h)
}

/// Lay the cloth over this wearer's arms rather than through them.
///
/// **Only ever outward**, like the wind, and for the same reason: the
/// cloth's job here is to clear a limb, and anything that moved it
/// toward one would be undoing the work.
pub fn cloak_over(at: glam::Vec3, on: &Wearing) -> glam::Vec3 {
    let worn = worn_as(&on.build);
    // the cloth in the body's own terms, where the arms are written
    let line = glam::vec2(at.x * worn.x, at.z * worn.z);
    let out = line.length();

    if out <= 1e-6 {
        return at;
    }

    let aim = line / out;
    // the cloth is drawn at `CLOAK_FROM` and scaled by the build, both
    // of which the draw puts through `build.tall`
    let y = (CLOAK_FROM + at.y) * on.build.tall;
    let mut want = out;

    for arm in &on.beads {
        for (ball, round) in *arm {
            let Some(wide) = across(ball, round, y) else {
                continue;
            };
            // how far out this ball sits on the line the cloth is on,
            // and how far off that line its middle is
            let flat = glam::vec2(ball.x, ball.z);
            let along = flat.dot(aim);

            if along <= 0.0 {
                continue;
            }

            let off = (flat - aim * along).length();

            if off >= wide {
                continue;
            }

            let needs = along + (wide * wide - off * off).sqrt() + CLOAK_OVER;

            want = lifted(want, needs, CLOAK_DRAPES);
        }
    }

    let by = want / out;

    glam::vec3(at.x * by, at.y, at.z * by)
}

/// How many cloaks this building flies, and whose each one is.
///
/// **One a wearer and not one shared.** They are different shapes at the
/// same second, because the wind is the world's and they face different
/// ways. Three are the steading's rounds and the fourth is the watchman
/// at the top of the climb.
pub const CLOAKS: usize = 4;

/// Which cloak a figure of this look and this round wears, or `None` for
/// anybody who wears no cloak at all.
pub fn cloak_of(look: Look, shade: usize) -> Option<usize> {
    match look {
        Look::Einherjar => Some(shade),
        Look::Carved => Some(CLOAKS - 1),
        _ => None,
    }
}

/// How far round the front the cloth stands open, each side of the
/// middle, and how thick it is.
///
/// **Because a closed shell is never a garment.** Jake, 2026-12-27,
/// on the third go at this: *very stiff, the shape is barely readable
/// as a top someone would wear.* He was right about all three of
/// them, and the thing they had in common was that a surface of
/// revolution has no way in and no way out. Nothing about a cone says
/// which way it faces or how somebody got into it; what reads as
/// clothing is the edges, where the body goes in. Open down the front
/// it is a cloak fastened at the throat with the tunic showing
/// between the two edges, and it cannot be mistaken for a lampshade
/// or an umbrella because neither of those is open anywhere.
///
/// **And the cloth has a thickness.** A sheet with no thickness is
/// one-sided, so from the front you see straight through it, and the
/// hem is a mathematical line rather than a cut. Thirteen millimetres
/// of it is a heavy wool, and the band it leaves down each front edge
/// and round the hem is the edge the facing used to be drawn for.
pub const CLOAK_GAP: f32 = 0.75;
pub const CLOAK_CLOTH: f32 = 0.013;

/// And how far it stands open at the throat, where it is pinned.
///
/// **Because the top edge cut straight across the collarbone.** The
/// gap was the same 0.42 all the way up, so the two front edges ran
/// parallel from hem to throat and stopped there, level, with the
/// neck standing free in the slot between them. That is a poncho
/// somebody has cut down the front, not a cloak: a cloak is held at
/// the throat by one thing, and everything below the pin opens
/// because of it.
///
/// Not nought. The two edges still have their cut faces and the
/// brooch sits over the seam, and a gap of exactly nothing is two
/// surfaces in one plane.
pub const CLOAK_PINNED: f32 = 0.055;

/// How far open it stands at a height up it, hem to throat.
pub fn cloak_gap(v: f32) -> f32 {
    CLOAK_GAP + (CLOAK_PINNED - CLOAK_GAP) * v.clamp(0.0, 1.0)
}

/// How much room the cloth leaves round an arm, and how far an arm may
/// push the front edge open before it has gone behind the cloth.
///
/// **Jake, 2026-12-30, on a clip:** *pieces of the figure move through
/// each other. they should flow naturally with each other.* Measured,
/// the whole of it is the arms: standing still nothing comes through,
/// and neither the torso nor the legs ever do. A stride puts the hand
/// 52 millimetres out through the side, and an errand's reach puts a
/// quarter of a metre of forearm through the front panel, the shoulder
/// going to a radian when somebody is carrying against the gait's 0.23.
///
/// Those want different answers, because cloth does two things. You
/// reach *through* a cloak, pushing the panel aside; you do not inflate
/// it, and a bulge of 26 centimetres at the chest is a balloon. Behind,
/// where there is no edge to push, the cloth lifts over the limb
/// instead. `CLOAK_PUSHED` is the sector in front of the body an arm has
/// to be in to be pushing anything: out to the side there is no edge
/// near it, and an arm that opened the cloak from there would be holding
/// it off the shoulder.
pub const CLOAK_CLEARS: f32 = 0.10;
pub const CLOAK_PUSHED: f32 = 0.60;

/// Where the front edge on one side stands at a height up the cloak.
/// Where a seat is, in the cloak mesh's own `y`, for a body sat on it.
///
/// **Jake, 2026-12-30, on a clip of the steading's bench:** *parts of
/// the figure clip through surfaces and they should not.* The cloak is
/// cut to hang off a standing body and nothing told it the body had
/// sat down, so the hem went 103 to 133 millimetres below the plank,
/// depending on the build, and hung there in front of the bench's face.
///
/// **The whole hem is over the bench, so one height is the whole
/// answer.** It stands 0.27 to 0.30 out from the body, where the draw
/// sits somebody 0.26 in from the near edge of a bench 1.1 deep: two
/// or three centimetres of it are past that edge, at the front, which
/// is where the cloak's own gap is and there is no cloth. A bench edge
/// in the model would be three numbers to keep in step for a fold
/// nobody can see.
///
/// The seat in the wearer's own terms is where the body's lowest point
/// is, which is what [`sat_at`] worked out to put it there, so this
/// asks that rather than working it out a second way.
pub fn cloak_floor(build: &Build, seat: f32, stance: &crate::gesture::Stance) -> f32 {
    (seat - sat_at(build, seat, stance)) / build.tall - CLOAK_FROM
}

/// How round a fold the cloth makes where it comes to rest.
pub const CLOAK_POOLS: f32 = 0.05;

/// How far above what it is lying on the cloth actually comes to rest.
///
/// **Jake, 2026-12-31, on a second clip of the same figure:** *while
/// sitting the figure still clips through the surfaces of the bench.*
/// Nothing of it was below the plank: the hem was laid *on* it, which
/// put a wide flat sheet of cloth in exactly the plane of the bench's
/// top face, and two exposed faces in one plane speckle as you walk.
/// This building has made that mistake seven times and this is the
/// eighth, in a new disguise: resting on a surface is the one case
/// where getting the height exactly right is the thing that breaks it.
pub const CLOAK_RESTS: f32 = 0.006;

pub fn cloak_open(v: f32, on: &Wearing, side: f32) -> f32 {
    let gap = cloak_gap(v);
    let leg = usize::from(side < 0.0);
    let y = (CLOAK_FROM - cloak_down(v)) * on.build.tall;
    let mut open = gap;

    for (at, round) in on.beads[leg] {
        let Some(wide) = across(at, round, y) else {
            continue;
        };
        // **In the cloth's own round and not the body's.** `cloak_gap`
        // is an angle on a section the draw squashes by `TORSO_DEEP`
        // when it puts it on, so an angle read off where the arm is in
        // the world does not find it on the cloth.
        // **And the section's own squash and not the body's**, since
        // spec 0404 made the cloth a yoke over the shoulders: it is
        // `TORSO_DEEP` down the fall and two thirds of that at the
        // shoulder's edge.
        let squash = TORSO_DEEP * cloak_squashed(v);
        let flat = glam::vec2(at.x, at.z / squash);
        let out = flat.length();

        if out <= wide {
            continue;
        }

        let off = (flat.y.atan2(flat.x) - CLOAK_AHEAD).rem_euclid(std::f32::consts::TAU);
        let off = off.min(std::f32::consts::TAU - off);
        let want = off + (wide / squash / out).clamp(0.0, 1.0).asin() + CLOAK_CLEARS;
        // how much of the push the cloth takes, all of it while the arm
        // is out in front and none of it by the time it is at the side
        let gone = ((off - CLOAK_PUSHED) / CLOAK_PUSHED).clamp(0.0, 1.0);
        let holds = 1.0 - gone * gone * (3.0 - 2.0 * gone);

        open = open.max(gap + (want - gap).max(0.0) * holds);
    }

    open
}

/// How wide a ball of radius `round` centred at `at` is where a height
/// cuts it, if it reaches that height at all.
fn across(at: glam::Vec3, round: f32, y: f32) -> Option<f32> {
    let past = (at.y - y).abs();

    match past < round {
        true => Some((round * round - past * past).sqrt()),
        false => None,
    }
}

/// The brooch that holds it, which is the thing the pin is for.
///
/// A round boss, standing proud of the cloth at the throat over the
/// seam where the two edges meet. Brass, so there is one warm point
/// at the throat and one at the brow and nothing else on the figure
/// is that colour.
pub const BROOCH_WIDE: f32 = 0.054;
pub const BROOCH_PROUD: f32 = 0.017;

/// How far out of the body's middle the brooch sits: where the cloth
/// is at the throat, down the front.
pub fn brooch_out() -> f32 {
    -cloak_cloth(CLOAK_AHEAD, 1.0, 1.0).z
}

pub fn brooch_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);

    (
        v * BROOCH_PROUD,
        BROOCH_WIDE * (1.0 - v * v).max(0.0).sqrt(),
    )
}

/// Which way round the mesh the front of the body is.
///
/// **Minus, and the first build of this had it plus.** The mesh's own
/// x is the walker's right, because that is what `held` lines the
/// arms up with, and the frame is right handed with y up, so local
/// plus z is behind somebody and the opening was down their back.
/// The tell was a picture with the nose bar peeping round the side of
/// the face and the tunic showing between the two edges in the same
/// frame, which cannot both be the front.
const CLOAK_AHEAD: f32 = -std::f32::consts::FRAC_PI_2;

/// How much of the way round the loop a cut edge takes.
const CLOAK_CUT: f32 = 0.045;

/// How much lower than the level the cloth hangs at an angle round it.
///
/// **Because a level rim is a canopy's.** An umbrella's edge is cut
/// round and it ends on one height all the way round, and so did this:
/// the folds scalloped the outline from the side and the bottom was
/// still a flat ring in the air. Cloth gathered into folds has more of
/// itself in a crest than in a trough, so the crests hang lower, and
/// the hem goes up and down round the figure.
pub const CLOAK_HEM_WAVE: f32 = 0.055;

pub fn cloak_hangs(round: f32, v: f32) -> f32 {
    cloak_crease(round).max(0.0) * CLOAK_HEM_WAVE * (1.0 - v)
}

/// Where the cloth is at an angle round the body and a height up it,
/// `side` being 1 on the outside of it and -1 on the lining.
pub fn cloak_cloth(round: f32, v: f32, side: f32) -> glam::Vec3 {
    let (along, waist) = cloak_profile(v);
    // square at the shoulders and round by the hem
    let (across, through) = cornered(round, 2.0 + (CLOAK_SQUARE - 2.0) * v);
    // **Over the section's own radius**, which a superellipse carries
    // a few percent of at the corners: the offset is laid along it, so
    // without this the wool is that much thicker at the shoulders than
    // at the back and it is meant to be one cloth.
    let reach = glam::vec2(across, through).length().max(1e-6);
    let fold = cloak_fold(round, v);
    // one cloth's thickness whichever way the section is facing
    let thick = side * CLOAK_CLOTH * 0.5 / reach;
    let out = waist * 0.5 * fold + thick;
    // **And its own radius through the body**, which is a yoke's over
    // the shoulders and the width's below them. Spec 0404.
    let deep = cloak_through(v) * 0.5 * fold + thick;

    // **Round here, and squashed to the body by what wears it.** Spec
    // 0394: this had a `CLOAK_DEEP` on the second of these while
    // `worn_as` was already squashing the whole mesh by the same
    // `TORSO_DEEP` the torso under it uses, so the cape anybody saw
    // came out 0.49 as deep as it is wide against a body at 0.70.
    glam::vec3(across * out, along - cloak_hangs(round, v), through * deep)
}

/// Which angle round the body, and which face of the cloth, `u` is.
///
/// The loop goes out from one front edge, round the back to the other,
/// across the cut there, home along the lining, and across the cut it
/// started at. So it closes, which a sheet that only goes one way does
/// not, and a run of `u` either side of a cut crosses the thickness
/// rather than jumping it.
pub fn cloak_round(u: f32, v: f32, on: &Wearing) -> (f32, f32) {
    use std::f32::consts::TAU;

    // the two edges separately, since one arm may be reaching through
    // its side of the front while the other hangs
    let (one, other) = (cloak_open(v, on, 1.0), cloak_open(v, on, -1.0));
    let (from, to) = (CLOAK_AHEAD + one, CLOAK_AHEAD + TAU - other);
    let arc = 0.5 - CLOAK_CUT;

    if u < arc {
        (from + (to - from) * (u / arc), 1.0)
    } else if u < 0.5 {
        (to, 1.0 - 2.0 * ((u - arc) / CLOAK_CUT))
    } else if u < 1.0 - CLOAK_CUT {
        (to + (from - to) * ((u - 0.5) / arc), -1.0)
    } else {
        (from, -1.0 + 2.0 * ((u - (1.0 - CLOAK_CUT)) / CLOAK_CUT))
    }
}

/// One point of the cloak's surface.
pub fn cloak_point(u: f32, v: f32) -> glam::Vec3 {
    cloak_worn(u, v, &Wearing::nobody())
}

/// One point of the cloak as this wearer is wearing it: cut, hung,
/// blown, and laid over whatever of them is under it.
pub fn cloak_worn(u: f32, v: f32, on: &Wearing) -> glam::Vec3 {
    let (round, side) = cloak_round(u.clamp(0.0, 1.0), v, on);
    let hangs = cloak_cloth(round, v, side);

    // **The limb first and the wind after.** Both only ever move the
    // cloth outward, so either order clears the arm, and this one is
    // the order that can be held: the wind turns a point a little as it
    // lifts it, so a lift worked out after it is worked out on a line
    // that is no longer the arm's.
    let hangs = cloak_over(hangs, on);

    // **What it is lying on before the wind, not after.** `cloak_blow`
    // only ever raises a point: it swings the cloth about the shelf
    // across the shoulders, and a swing from plumb is shorter than
    // plumb. So cloth laid on the seat first cannot be put back through
    // the plank by any gust, while a gust can still take the hem up off
    // it, which it cannot if the seat has the last word. Checked both
    // ways in `a_seated_cloak_does_not_hang_through_the_bench`.
    let hangs = match on.rests_on {
        Some(floor) => glam::vec3(
            hangs.x,
            lifted(hangs.y, floor + CLOAK_RESTS / on.build.tall, CLOAK_POOLS),
            hangs.z,
        ),
        None => hangs,
    };

    cloak_blow(hangs, v, on.lean, on.toward)
}

/// A helm: a cap over the crown with a straight bar down the nose.
///
/// **The bar, which is not a nose.** These three were `NOSE_LONG`,
/// `NOSE_WIDE` and `NOSE_THICK`, which is what a helm's nose guard is
/// called and also what a nose would be called. A strip of iron and the
/// nose under it sit in the same place and are not the same size, so one
/// set of names for both is the fault this file keeps finding: see
/// `HEAD_WIDE`.
pub const HELM_FROM: f32 = 0.52;
pub const HELM_WIDE: f32 = 1.12;

/// **Narrower, shorter and thinner again, now there is a face under
/// it.** Spec 0390. At 42 millimetres across it covered better than a
/// quarter of the head and every feature on the midline with it; at 92
/// long it ran past [`CHIN_AT`] and was a chin strap; at 20 thick it
/// was a post. Jake, standing in the hall: *the nasal bar is too big.*
/// It is two fingers across and stops just under the nostrils now, which
/// is where a nasal stops.
///
/// **Long and narrow, because 0.30 by 0.055 by 0.035 is not a bar.**
/// Jake's standing note on the figure, carried a week: *the helm is a
/// plain grey cap whose nose bar reads as an ear flap from behind.*
/// On a head 0.23 tall that was a block 69 millimetres long, 55 wide
/// and 35 thick, which is as square as it is long and lands beside
/// the face rather than down it. A nasal is a strip: a hand's length
/// of iron, two fingers wide and as thin as it can be beaten.
///
/// **And the same metal as the band**, which is what stopped it
/// reading as a flap. A grey bar hanging off a brass rim is two
/// things, and from behind the one in front of the face is a plate
/// over the ear. Brass band and brass nasal is one piece: a rim round
/// the brow with a strip dropped off the front of it, which is how a
/// helm of this kind is actually made.
pub const BAR_LONG: f32 = 0.20;
pub const BAR_WIDE: f32 = 0.020;
pub const BAR_THICK: f32 = 0.009;

/// How far the nasal clears the face it guards.
///
/// **Off the nose and not off the brow.** The draw set the strip's
/// depth from the skull at [`BROW_UP`], which was right while a face
/// was a dome: the nose was a lathe laid on top and the bar simply
/// missed it. A carved nose reaches two centimetres past the ellipse,
/// and a bar at the brow's own depth has the whole of it inside the
/// iron.
pub const NASAL_CLEAR: f32 = 0.0015;

/// Where the middle of the nasal sits, out from the head's axis:
/// clear of the furthest the face reaches anywhere under the strip.
///
/// **Along the whole length and not at the tip.** The nose's furthest
/// point is a little above `NOSE_FROM`, so a bar set from that one
/// place came out four tenths of a millimetre inside it.
///
/// **Worked once.** Every number under it is a constant, so the answer
/// is the same for everybody and the draw asks it for every carved
/// figure in the frame. Twenty-six marches into the field a head, for
/// one float.
pub fn nasal_proud() -> f32 {
    static PROUD: std::sync::OnceLock<f32> = std::sync::OnceLock::new();

    *PROUD.get_or_init(|| {
        let mut most: f32 = 0.0;

        for step in 0..=12 {
            let up = (HELM_FROM - BAR_LONG) + BAR_LONG * step as f32 / 12.0;

            for across in [0.0, BAR_WIDE * 0.5] {
                most = most.max(face_at(up, across));
            }
        }

        most + NASAL_CLEAR + BAR_THICK * 0.5
    })
}

/// A rib over the crown: how much of the dome's width it takes, and how
/// far it stands off it.
///
/// **Because a dome and a band is a bucket with a stripe on it.** What
/// makes a helm of this kind a helm is the frame it is built on, a rim
/// round the brow with strips over the crown and the plates set in
/// between. Two of these crossed at the apex are four ribs, and each is
/// the dome's own mesh squashed flat in one axis and grown a little in
/// the others, so it stands proud along one meridian and is buried
/// everywhere else. No new mesh, two more draws, and the facets a
/// carving is meant to show come with it.
pub const RIB_WIDE: f32 = 0.10;
pub const RIB_PROUD: f32 = 1.03;

/// How coarsely a carving's head is cut.
///
/// **Five times the spacing a villager's gets.** Spec 0389 put a brow
/// ridge, cheekbones, a chin and lips in the field, and the carvings
/// went on taking a lathe with no face at all. Jake walked into the
/// hall, which spec 0056 calls the last thing anybody sees of this
/// building, and the first person he met had none.
///
/// **And lit flat**, by [`blitzkit::mesh::MeshData::faceted`] and
/// engine spec 0171, or the coarse cut is a stain rather than a chisel
/// mark: a marching cut takes its normals off the field's slope, which
/// stays smooth however big the steps are. Ten millimetres was tried
/// first and is rubble, two and a half is the villagers' own skin in
/// another finish. At four the cuts show and the brow, the cheekbones
/// and the mouth all still read.
pub const CUT_APART: f32 = 0.0040;

/// The brow band, which is what makes a cap a helm.
///
/// **It was there and it was invisible.** `helm_profile` stepped out
/// by six per cent for the bottom sixth of the dome, in the helm's
/// own colour, so what it drew was a step in one grey surface and the
/// thing read as a plain cap. A band is a band because it is another
/// metal: this is its own ring, drawn brass, and the dome above it is
/// a plain dome again.
pub const BAND_TALL: f32 = 0.17;
pub const BAND_PROUD: f32 = 1.07;

pub fn helm_band_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);

    (
        v * HEAD_TALL * (1.0 - HELM_FROM) * BAND_TALL,
        HEAD_WIDE * HELM_WIDE * BAND_PROUD,
    )
}

/// Where the hairline sits, as a fraction of the head's height up from the
/// chin.
///
/// **Above the brow, which is at `BROW_UP`.** A lathe is the same all the
/// way round, so whatever this is at the back it is at the front too, and
/// a hairline level with the eyes is a fringe somebody cannot see past.
/// **Three of them, because a cut is a pick like a coat's colour.**
/// Jake, 2026-12-22: *hair is a cultural and personal thing, not a
/// gender thing.* One cap on every head that had any was the last
/// thing about these people that came in one size.
///
/// Each is a hairline and how far the cap is tipped back, in radians,
/// and the second is what makes the first work. A lathe's rim is level
/// and a hairline is not: flat on, the first cap was a bathing cap, the
/// same height at the brow, the ear and the nape. Tipped, the rim
/// climbs at the brow and drops at the nape, so a low hairline can be
/// low at the back without being a fringe over the eyes. The long one
/// would be exactly that without its tip, since 0.52 is under `BROW_UP`.
pub const CUTS: [(f32, f32); 3] = [(0.74, 0.14), (0.63, 0.22), (0.52, 0.34)];

/// Which of them somebody has. The longest also gets the fall behind.
pub const FALLS: usize = 2;

/// How far proud of the skull the hair stands, and how far above its
/// crown.
///
/// **It sits on the head rather than in it.** The profile below is the
/// skull's own curve read at the same height, so without these two the
/// hair and the scalp would be the same surface twice over: the fault Jake
/// reported in the mirror corridor on this same day, one size down.
pub const HAIR_PROUD: f32 = 1.065;
pub const HAIR_LIFT: f32 = 0.022;

/// The hank of hair that hangs behind the longest cut.
///
/// **Behind, because a lathe cannot be.** Hair down the back wants a
/// shape that is there at the nape and not at the chin, and everything
/// else on this head is turned, which is the same all the way round. So
/// this is the head's own egg squashed flat and set back past the
/// skull: rounded at the crown and at the shoulder, wider than the neck
/// it hangs either side of, and hidden by the face from straight ahead.
///
/// `FALL_FROM` is where its bottom sits, off `HEAD_FROM`, and
/// `FALL_BACK` how far behind the head's axis.
pub const FALL_WIDE: f32 = HEAD_WIDE * 1.09;
pub const FALL_TALL: f32 = 0.26;
pub const FALL_THICK: f32 = 0.095;
pub const FALL_FROM: f32 = -0.13;
pub const FALL_BACK: f32 = 0.078;

/// The parts of somebody's kit that are picked off a list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Worn {
    Coat,
    Trousers,
    Skin,
    Hair,
    Cut,
    Cloak,
    Shirt,
}

/// Which of `kinds` this seed gets for one of those.
///
/// **Four lists off one remainder is four people.** The coat, the
/// trousers, the skin and the brows all came off `seed % 4`, so colour
/// did its work at a glance and then the eye found the fifth person
/// wearing the first one's whole kit. Jake, 2026-12-21: *very little
/// variety between each of them.*
///
/// **And a different divisor per slot is not the answer either.** Hair
/// took `seed / 3` and whiskers `seed % 5` for exactly this reason, each
/// with a paragraph saying why that number and not another. Three ad hoc
/// slices is three things to reason about and a fourth one coming. One
/// hash, salted by the slot, so a green coat says nothing about the
/// trousers under it and nobody has to pick a coprime.
///
/// The rates stay remainders: how often somebody is bald or bearded is a
/// share rather than a pick, and `seed % 7` says a seventh in a way no
/// hash does.
pub fn worn(seed: usize, slot: Worn, kinds: usize) -> usize {
    if kinds == 0 {
        return 0;
    }

    let salt = match slot {
        Worn::Coat => 0u32,
        Worn::Trousers => 1,
        Worn::Skin => 2,
        Worn::Hair => 3,
        Worn::Cut => 4,
        Worn::Cloak => 5,
        Worn::Shirt => 6,
    };
    let mut n = (seed as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B))
        ^ 0x5BF0_3635;

    n ^= n << 13;
    n ^= n >> 17;
    n ^= n << 5;

    n as usize % kinds
}

/// How light a cloth is, nought to one.
///
/// **Rec. 709, because the eye is not a thermometer.** Green carries
/// about seven tenths of what a colour looks like and blue about a
/// fourteenth, so the plain average calls the blue trousers and the
/// olive coat the same brightness and they are two stops apart to
/// look at.
pub fn value(cloth: glam::Vec4) -> f32 {
    0.2126 * cloth.x + 0.7152 * cloth.y + 0.0722 * cloth.z
}

/// How far apart in lightness two garments on one person have to be.
///
/// **A crowd spread by lightness is not a person spread by it.** The
/// coats run 0.08 to 0.33 and the trousers 0.10 to 0.22, each picked
/// on its own, so about half of the pairings put a coat within a
/// tenth of the trousers under it. Jake, 2026-12-27: *the trousers
/// are close enough to some coats that the whole body below the neck
/// is one dark column.* The pairing was blind, and `aim::TROUSERS`
/// was the wrong shape to pair with: see the note there.
///
/// **Seven tenths and not a tenth, because the coat is not one
/// colour.** A coat measured 59 at the shoulder and 35 at the hem out
/// of 255, so a step smaller than its own shading is read as more
/// coat. Half a stop was tried and moved a villager's legs from 47 to
/// 54, which is inside that range and looks like nothing.
///
/// **Lightness and not colour, because distance takes the hue
/// first.** `aim::COATS` says so in its own note: at forty metres hue
/// is gone and lightness is not, and a body reading as one column is
/// a thing you see from across a yard. A rule that let a teal coat
/// over tan trousers through on the strength of the hue would pass
/// every pair that fails here at the range the fault was reported
/// from.
pub const APART: f32 = 1.7;

/// Which of a set of cloths somebody wears next to one they already
/// have on.
///
/// Every one that stands far enough off it, and then [`worn`] picks
/// among those, so this is still a crowd and not two uniforms. With
/// nothing far enough off, the furthest, which these lists never
/// need: `every_coat_has_trousers_to_stand_against` is what holds
/// that.
pub fn worn_apart(seed: usize, slot: Worn, cloths: &[glam::Vec4], next_to: glam::Vec4) -> usize {
    let off = |cloth: &glam::Vec4| {
        let (one, other) = (value(*cloth), value(next_to));

        one.max(other) / one.min(other).max(1e-4)
    };
    let apart: Vec<usize> = (0..cloths.len())
        .filter(|n| off(&cloths[*n]) >= APART)
        .collect();

    match apart.is_empty() {
        true => (0..cloths.len())
            .max_by(|one, other| off(&cloths[*one]).total_cmp(&off(&cloths[*other])))
            .unwrap_or(0),
        false => apart[worn(seed, slot, apart.len())],
    }
}

/// What colour somebody's hair is, whether or not they have any.
///
/// **One answer for the hair, the beard and the brows.** A bald man's
/// beard is the colour his hair would have been, and a brow is hair, so
/// three places wanting the same number is three places that would come
/// apart.
pub fn hair_colour(seed: usize, kinds: usize) -> usize {
    worn(seed, Worn::Hair, kinds)
}

/// Which hair somebody has, and whether they have any.
pub fn hair(seed: usize, kinds: usize) -> Option<usize> {
    // **Three and not nought.** One in seven has no hair, and the figure
    // of you in the mirrors is seed 0 like everybody's first: on `== 0`
    // the one head in this building you can walk up to and study is the
    // one that is bald for ever.
    if kinds == 0 || seed % 7 == 3 {
        return None;
    }

    Some(hair_colour(seed, kinds))
}

/// Which cut somebody has.
pub fn cut(seed: usize) -> usize {
    worn(seed, Worn::Cut, CUTS.len())
}

/// The cap of one: the top of the skull, grown a little.
pub fn hair_profile(cut: usize, v: f32) -> (f32, f32) {
    let from = CUTS[cut.min(CUTS.len() - 1)].0;
    let v = v.clamp(0.0, 1.0);
    let tall = HEAD_TALL * (1.0 - from);
    // the height on the skull this ring of the cap is copied from, which
    // is `HAIR_LIFT` below the height it is drawn at
    let up = from + v * (1.0 - from);
    // **And the rim tucks in rather than ending in a cliff.** Full
    // `HAIR_PROUD` from the first ring is a two millimetre step all the
    // way round the head, which is the brim of a cap and reads as one.
    // Easing the excess in over the first eighth puts the rim on the
    // scalp and lets the cap lift off it above that.
    //
    // **On the scalp and not in it.** The rim used to ease in from
    // flush, which was true of the circles and not of the polygons
    // turned from them: a facet runs the chord between its corners, so
    // a cap level with the skull has the skull through it at every
    // facet's middle. That never showed while the skull was a lathe of
    // the same count, since the facets fell in the same places. The
    // carved skull is the true ellipse and the hairline came out
    // scalloped. The floor is that inset and nothing more, which at
    // `HAIR_SIDES` is two tenths of a millimetre.
    let clears = 1.0 / (std::f32::consts::PI / HAIR_SIDES as f32).cos();
    let proud = clears + (HAIR_PROUD - clears) * (v / 0.125).clamp(0.0, 1.0);

    (v * tall, head_profile(up).1 * proud)
}

pub fn helm_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    let tall = HEAD_TALL * (1.0 - HELM_FROM);
    // a dome that stops short of a point. The band round its foot is
    // `helm_band_profile`, which is its own ring in its own metal.
    let dome = (1.0 - v * v).max(0.0).powf(0.42);

    (v * tall, HEAD_WIDE * HELM_WIDE * dome)
}

/// How many sides a turned part has.
///
/// ~~Seven, so the silhouette has corners in it and nothing promises a face
/// it has not got.~~
///
/// Struck 2026-10-21, the same hour it was tried. Faceting made it worse in
/// both rooms: seven sides with a crown that closes to a point is a spike
/// rather than a head, so a mannequin became something hooded, and a
/// corridor of them was a corridor of hooded things. The answer was never
/// the geometry's resolution.
/// **Measured against the canon rather than adjusted by eye**, because
/// three of these were wrong together and each hid the others. Jake,
/// 2026-11-08, standing at a mirror: the figure needs a face and better
/// proportions. Spec 0033 settled these for somebody at the far end of a
/// corridor, where none of it showed; a mirror is nothing but close range.
///
/// As fractions of `TALL`, against a 7.5 head figure:
///
/// - the head was 0.26, which is one head in 6.65 rather than one in 7.5.
/// - the arms reached to 0.51 of the height where a hand hangs at 0.39, so
///   they were a quarter short and ended at the hip.
/// - the shoulder sat at 1.50 and the head began at 1.47, so the head was
///   sunk into the shoulders and there was no neck at all.
///
/// A big head, short arms and no neck is the mannequin read, and no one of
/// them alone would have given it.
pub const SIDES: u32 = 18;

/// Where the parts sit, in metres off the floor.
///
/// **A seventh of the height, not a fifth.** The head ran from 0.66 of the
/// way up to the crown, which is 0.35 of a 1.72 figure: a doll's head, and
/// doll proportions are most of what reads as uncanny before anybody gets
/// close enough to look for a face.
pub const LEG_TALL: f32 = 0.95;
pub const TORSO_FROM: f32 = 0.80;
pub const TORSO_TALL: f32 = 0.62;
pub const HEAD_FROM: f32 = 1.50;
pub const HEAD_TALL: f32 = TALL - HEAD_FROM;
/// **Across, and `HEAD_DEEP` through.** A head is not round and this one
/// was: the lathe gives a circular section, so one number was answering
/// both how wide a head is and how deep it is, and the two are not close.
/// 0.2 was about right for the depth, which made the face 0.85 as wide as
/// it is tall, and a head that wide is the egg Jake has been looking at.
/// Jake, 2026-12-21: *their faces don't land.*
///
/// A head is about 0.152 across and 0.196 through, against 0.23 from the
/// chin to the crown. The profile's widest point is 0.975 of this, so
/// this is 0.156 and `HEAD_DEEP` carries the rest.
///
/// **And everything measured off it had to say which of the two it
/// meant.** `EYE_APART` is across and `EYE_OUT` is through, and both were
/// written as fractions of the one number. So were the brows' sink and
/// the nose bar's stand-off, which are depths taken off a width.
pub const HEAD_WIDE: f32 = 0.156;
pub const HEAD_DEEP: f32 = 1.29;

/// Where the eyes sit on the head, how far apart, and how big.
///
/// **Spec 0033 said no face, and was right for what it was deciding.** Its
/// reasoning is that a face is detail a corridor cannot carry, and at the far
/// end of one it cannot. A mirror is the opposite case: it is nothing but
/// close range, and a featureless head at arm's length is the mannequin that
/// spec spent itself avoiding. Jake, 2026-11-08: the figure needs a face.
///
/// **Guests only.** The watchman and the ones in the hall are carvings, and
/// that spec's other half holds for them: a carved thing has no face in life
/// either, so the absence is not a gap. Giving them eyes would take away the
/// one thing that says they are not guests who wandered outside.
///
/// Measured off the head rather than written in metres, so a short person's
/// eyes are not a tall person's eyes in the wrong place.
pub const EYE_UP: f32 = 0.50;
/// **Small, because the first go came out as a visor.** At 0.17 of the
/// head's width each and 0.27 apart they ran together into one dark band
/// across the whole face. An eye is about a tenth of a head's width and
/// they sit about a third of it apart, which leaves an eye's worth of gap
/// between them, which is what a face has.
/// **The fractions grew when the head narrowed and the eyes did not
/// move.** These were 0.16, 0.085, 0.055 and 0.05 of a head 0.2 across,
/// and they are the same distances in metres off a head 0.156 across.
/// Which lands them where a face has them: 0.064 between the pupils
/// against a face 0.152 wide is 0.42 of it, and 0.42 is what a face is.
/// On the old round head the same eyes were 0.32 of it and reading close
/// together.
pub const EYE_APART: f32 = HEAD_WIDE * 0.205;
pub const EYE_WIDE: f32 = HEAD_WIDE * 0.109;
pub const EYE_TALL: f32 = HEAD_WIDE * 0.071;
pub const EYE_DEEP: f32 = HEAD_WIDE * 0.064;

/// How far forward of the head's axis the skull is, at a height up it
/// and a distance across it: the ellipse the lathe turns, with
/// `HEAD_DEEP` in it.
///
/// **One number, where there were three and a half.** The eyes had a
/// constant of their own, the brows worked theirs out in `main` from a
/// bare 0.25 that was half the head squared, and the helm's bar read
/// the profile straight. Each was answering the same question about the
/// same ellipse.
///
/// **And the answer is not the profile.** `head_profile` gives how wide
/// the head is at a height, which is the whole of the circle the lathe
/// turns; the section is that circle stretched `HEAD_DEEP` through, and
/// anything sitting off the midline is further back than the middle of
/// the face by however far the ellipse has curved away. The eyes were
/// put at the depth of the middle and sat a centimetre off the cheek,
/// which at a mirror is a head with its eyes glued on.
///
/// **The skull and not the face**, since spec 0388. What a nose grows
/// out of is this; what a brow lies on is [`face_at`], which is this
/// with the nose in it. Before the head was carved the two were the
/// same question and this function answered both.
pub fn skull_at(up: f32, across: f32) -> f32 {
    let wide = head_profile(up).1;

    if wide <= 0.0 {
        return 0.0;
    }

    let out = (2.0 * across / wide).clamp(-1.0, 1.0);

    wide * 0.5 * HEAD_DEEP * (1.0 - out * out).sqrt()
}

/// How close to the surface a march has to come before it has found it.
///
/// A fifth of a millimetre, which is a quarter of the finest spacing
/// [`HEAD_APART`] will ever be carved at, so what this answers is
/// nearer the surface than any triangle the carve can make.
pub const TOUCHING: f32 = 0.0002;

/// How far forward of the head's axis the face is, at a height up the
/// head and a distance across it.
///
/// **Walked in to the surface rather than worked out.** This used to be
/// the ellipse, which was the whole truth while the head was a lathe of
/// one. Spec 0388 welded a nose into it, and an analytic answer about
/// the skull is then wrong by the whole of the nose: the one place on a
/// face where something has to be laid at the right depth is the place
/// the formula knows nothing about.
///
/// **So it asks the field, which is the thing that is drawn.** A march
/// in from well clear of the nose, stepping by whatever
/// [`head_field`] says is safe, which is never past the surface because
/// that field is short of the truth rather than over it. Off the nose
/// it gives the ellipse back to within [`TOUCHING`], so the lathe head
/// and the carved one get the same answer everywhere it matters to
/// them both, and there is still one account of where the face is.
pub fn face_at(up: f32, across: f32) -> f32 {
    let y = up.clamp(0.0, 1.0) * HEAD_TALL;
    // clear of the nose at its proudest, whatever height this is
    let mut out = skull_at(up, across) + NOSE_WIDE * NOSE_DEEP + NOSE_ROUND;

    for _ in 0..24 {
        let far = head_field(glam::vec3(across, y, -out));

        if far <= TOUCHING {
            return out.max(0.0);
        }
        out -= far.max(TOUCHING);

        if out <= 0.0 {
            return 0.0;
        }
    }

    out.max(0.0)
}

/// Where a flat thing laid across the face sits, and how far it has to be
/// turned to lie along it: how far forward of the axis its middle goes,
/// and its yaw in radians.
///
/// **A flat thing on a round head is a chord, not a tangent.** A brow set
/// at the depth of the middle of the face stands off the cheek at both
/// ends. Set at the depth of its outer end, which is what the brows did
/// until now, all but that end is inside the head: what showed on a face
/// Jake walked up to was a dash at each temple, and the brow he had asked
/// for twice was mostly buried. Laid on the chord between its own two
/// ends it is within a few millimetres of the face along its whole
/// length, and the few millimetres are what the thickness has to cover.
///
/// `from` and `to` are distances across the face from the midline, both
/// on the same side.
pub fn laid_across(up: f32, from: f32, to: f32) -> (f32, f32) {
    let (near, far) = (face_at(up, from), face_at(up, to));

    ((near + far) * 0.5, ((near - far) / (to - from)).atan())
}

/// Where the chin shows, which is not where the mesh ends.
///
/// **The bottom fifth of this head is inside the neck.** The lathe gives
/// a circular section, a neck is `NECK_WIDE` across, and the head is not
/// that wide until a fifth of the way up it: everything below that is a
/// cone inside the neck's cylinder and none of it is ever drawn. A jaw
/// really is narrower than the neck under it and a real head does the
/// same thing at the throat, so this is a fact to measure from rather
/// than a fault to fix.
///
/// **And the canon's thirds run from here.** Taken from nought they put
/// the base of the nose at the throat, which is a visor and not a face;
/// `tests::the_face_is_laid_out_on_the_part_of_the_head_that_shows`
/// holds the three against it.
///
/// **Read by the tests, and since spec 0388 by the chin itself.** What
/// it decides is where three other constants were written, and writing
/// those as sums of it would claim the canon is exact. It is not. The
/// test says how far off each is allowed to be. The chin that the field
/// stands proud is the chin that shows, so it reads this rather than a
/// height of its own.
pub const CHIN_AT: f32 = 0.20;

/// A nose.
///
/// **The one feature the face was still missing.** Jake, 2026-12-21:
/// *there's no hair or facial features.* Eyes and brows alone leave the
/// bottom two thirds of a head blank, and a blank lower face is the last
/// of the doll.
///
/// Up the head from its bottom at nought to the crown at one, the same as
/// `EYE_UP` and `BROW_UP`. The base of the nose is halfway between the
/// eyes and the chin and the ridge runs up to just under the brows,
/// because a nose starts between the eyes rather than below them.
///
/// **Measured from `CHIN_AT` and not from nought**, which is the whole
/// of why the first go was a visor: the thirds taken off the bottom of
/// the mesh put the base of the nose where the jaw goes into the neck,
/// so what was drawn was a slab from the brows to the throat.
pub const NOSE_FROM: f32 = 0.36;
pub const NOSE_TO: f32 = 0.56;
/// Across at the nostrils, and how much deeper than that it is through.
pub const NOSE_WIDE: f32 = HEAD_WIDE * 0.165;
pub const NOSE_DEEP: f32 = 1.5;
/// How far forward of the cheek the nose's own axis runs at the base.
///
/// Small, because half of the turned form stands in front of its axis
/// and that is most of the projection: the tip ends about sixteen
/// millimetres past the brow, which is what a nose does.
pub const NOSE_PROUD: f32 = 0.004;

/// The mouth, which is a line and not a hole.
///
/// Halfway between the base of the nose and the chin is the lower lip,
/// and the opening sits a little above that. Drawn as two halves meeting
/// at the midline, because one bar across a round face either buries its
/// middle or pokes its corners out: see `laid_across`.
pub const MOUTH_UP: f32 = 0.265;
pub const MOUTH_WIDE: f32 = HEAD_WIDE * 0.27;
pub const MOUTH_TALL: f32 = 0.006;
pub const MOUTH_DEEP: f32 = 0.008;

/// A moustache: the same pair of halves, under the nose and above the
/// mouth, in whatever colour the hair is.
pub const MOUST_UP: f32 = 0.345;
pub const MOUST_WIDE: f32 = HEAD_WIDE * 0.26;
pub const MOUST_TALL: f32 = 0.010;
pub const MOUST_DEEP: f32 = 0.009;

/// A beard: the skull's own curve again, round the chin and the jaw.
///
/// **A cap, the way the hair is.** Spec 0335 guessed this would want to
/// be colour on the lower face rather than geometry, and colour on a
/// lathe is geometry here: the hair is a second skull a little bigger
/// than the first, taken over the top, and a beard is the same thing
/// taken over the bottom. A flat patch across the chin cannot be, for
/// the reason `laid_across` gives.
///
/// **Up to just under the nose, and level all the way round.** The hair
/// is tipped back, which works because its rim is the bottom of a cap
/// standing well clear of the skull. Tipping this one forward was tried
/// the same hour: the rim swings on an arc about the chin, so the front
/// of it climbed to the nose and went four centimetres inside the head
/// on the way. Level, the band it leaves round the back of the jaw is
/// the bottom fifth of the skull, which is where a beard does in fact
/// wrap to.
pub const BEARD_TO: f32 = 0.31;
pub const BEARD_PROUD: f32 = 1.07;

/// The beard's profile, from the chin at nought to its top at one: the
/// skull's own curve again, grown the way the hair's is.
pub fn beard_profile(v: f32) -> (f32, f32) {
    let up = v.clamp(0.0, 1.0) * BEARD_TO;

    (up * HEAD_TALL, head_profile(up).1 * BEARD_PROUD)
}

/// How far `point` is from a head, negative inside it, in the head's
/// own frame: y up from under the jaw, **`-z` the way the face looks**,
/// and the depth already in it, so what draws this scales it evenly.
///
/// **The face looks along `-z` and not `+z`, which is the third time
/// that sign has cost a day.** A figure is turned by
/// `Quat::from_rotation_y(-facing)`, which carries a mesh's own `+z` to
/// `(-sin, 0, cos)`, and the way somebody faces is `ahead`, which is
/// `(sin, 0, -cos)`: the negative of it. Nothing on this body had a
/// front before, because a lathe is the same all the way round, so the
/// first thing that did went on the back of the head and drew a
/// perfectly good nose where nobody stands. Spec 0387 had the same sign
/// wrong in both close-ups of a dressed figure.
///
/// **The nose is in the head rather than on it.** Spec 0387 opened the
/// coat for the reason spec 0076 gives: what reads as a thing somebody
/// is wearing is the edges. A face is the same argument one layer
/// further in. A nose laid on a skull is two surfaces passing through
/// each other, and they meet along a curve with no shading of its own,
/// so one side of the join is the skull's normals and the other side
/// is the nose's and the brightness steps rather than turns. That is
/// the fault the knight had in its muzzle and the one no number moved:
/// see `chess::knight_field`.
///
/// **And nothing is hollowed out of it.** Sockets were tried here and
/// taken out again on 2026-12-30. A hollow's upper surface faces up
/// into whatever is lit overhead, so what came out under the brows was
/// two pale almonds that read as swelling rather than as shadow. A
/// hollow wants its light coming from above the face; in this building
/// it comes off a ceiling, and in the village off a whole sky.
///
/// **Carved at startup**, the way the knight is, so it costs a
/// fraction of a second when the building opens and nothing per frame.
pub fn head_field(point: Vec3) -> f32 {
    let mut head = crate::carve::welded(skull_field(point), nose_field(point), NOSE_ROUND);

    for hand in [-1.0f32, 1.0] {
        head = crate::carve::welded(head, brow_ridge_field(point, hand), BROW_RIDGE_ROUND);
        head = crate::carve::welded(head, cheek_field(point, hand), CHEEK_ROUND);
    }
    head = crate::carve::welded(head, chin_field(point), CHIN_ROUND);

    // **The pair of lips welds in once and meets plainly.** Welded one
    // after the other, each fillet reaches into the gap between them
    // and the two add up: the middle of the mouth came out prouder than
    // either lip, which is a gap that is not a gap. They do not touch,
    // so taking the nearer of them needs no fillet at all.
    let lips = lip_field(point, -1.0).min(lip_field(point, 1.0));

    crate::carve::welded(head, lips, LIP_ROUND)
}

/// Where a thing laid along the face runs, at a height up the head and
/// a distance across it: on the skull's own surface, facing out.
///
/// **One accessor, for the same reason `laid_across` is one.** A ridge,
/// a bone and a lip are each run between two points on the face, and
/// each of them working out where those points were would be three
/// answers to where a skull is.
fn on_the_face(up: f32, across: f32) -> Vec3 {
    glam::vec3(across, up * HEAD_TALL, -skull_at(up, across))
}

/// How many lengths a ridge is laid in.
///
/// **Because a rod between two points on a face is a chord, and this
/// file has paid for that once already.** `laid_across` exists because
/// a brow set at the depth of its own two ends is buried everywhere
/// between them; a ridge is the same thing in solid, and the first one
/// written here spanned from the nose to the temple, where the ellipse
/// falls two centimetres, and sank its own middle four millimetres into
/// the head. A chain of short ones has both ends of every length on the
/// face, so the sag is a sixth of a sixth and there is nothing to tune.
const RIDGE_STEPS: usize = 6;

/// A ridge laid along the face from one place to another, `near` thick
/// at the first and `far` at the second, standing `proud` off the
/// skull all the way.
///
/// Each place is a height up the head and a distance across it, which
/// is what every other thing on this face is written in.
fn ridge(point: Vec3, from: (f32, f32), to: (f32, f32), near: f32, far: f32, proud: f32) -> f32 {
    let at = |t: f32| on_the_face(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
    let thick = |t: f32| near + (far - near) * t;
    let mut least = f32::MAX;

    for n in 0..RIDGE_STEPS {
        let (a, b) = (
            n as f32 / RIDGE_STEPS as f32,
            (n + 1) as f32 / RIDGE_STEPS as f32,
        );
        let deep = proud / thick(a).max(1e-6);

        least = least.min(crate::carve::rod(
            point,
            at(a),
            at(b),
            thick(a),
            thick(b),
            glam::vec3(1.0, 1.0, deep),
        ));
    }

    least
}

/// How tall the ridge over the eyes is, how far it stands off the
/// skull, and how far the join is rounded.
///
/// **It is a bar of bone and not a brow.** The brow itself is hair, and
/// is laid on this in whatever colour the hair is: see `BROW_OUT`,
/// which is millimetres because it is a line drawn on a face. What was
/// missing is the thing it is drawn on. A forehead that runs smoothly
/// into an eye has no shelf over it and no socket under it, and a pair
/// of dark bars on a dome is a face drawn rather than built.
///
/// **Rounded wide**, because what shows a brow ridge is not its edge.
/// It is the shadow the forehead above it loses and the eye below it
/// gains, and that wants a slope rather than a lip.
pub const BROW_RIDGE_TALL: f32 = 0.010;
pub const BROW_RIDGE_PROUD: f32 = 0.0030;
pub const BROW_RIDGE_ROUND: f32 = 0.0040;

/// The ridge over one eye, running from the root of the nose out to
/// the temple.
///
/// Between the brow's own two ends, since the hair that lies on this
/// has to lie on it along its whole length: see `BROW_WIDE` and
/// `BROW_APART`, which are the one account of how far a brow reaches.
pub fn brow_ridge_field(point: Vec3, hand: f32) -> f32 {
    let wide = head_profile(BROW_UP).1;
    let (near, far) = (BROW_APART * 0.5 * wide, BROW_WIDE * 0.5 * wide);
    let thick = BROW_RIDGE_TALL * 0.5;

    // **Level, and not falling away at the temple.** The hair laid on
    // this is a straight bar on the chord between its own two ends, per
    // `laid_across`. A ridge that drops as it goes out tilts that chord
    // and leaves its own middle five millimetres through the brow,
    // which is `a_brow_shows_along_its_whole_length` all over again. The
    // taper is what fades it at the temple; the line is the brow's.
    ridge(
        point,
        (BROW_UP, hand * near),
        (BROW_UP, hand * far),
        thick,
        thick * 0.7,
        BROW_RIDGE_PROUD,
    )
}

/// Where a cheekbone starts and ends, how thick it is, how proud it
/// stands and how far the join is rounded.
///
/// **The one feature here that is a plane and not a lump.** What a
/// cheekbone does to a face is divide it: everything above it catches
/// the light and everything under it falls away, which is why a face
/// without one reads as a balloon however many parts are stuck on it.
/// Rounder than the brow ridge, since a cheek has no edge anywhere on
/// it and the whole of this is the slope.
pub const CHEEK_FROM: f32 = 0.395;
pub const CHEEK_TO: f32 = 0.470;
pub const CHEEK_TALL: f32 = 0.013;
pub const CHEEK_PROUD: f32 = 0.0026;
pub const CHEEK_ROUND: f32 = 0.0060;
/// How far out the bone runs, as a share of the half-width at its own
/// height: short of the rim, since past that it is an ear.
pub const CHEEK_OUT: f32 = 0.86;

/// One cheekbone, from beside the nose out and up to the temple.
pub fn cheek_field(point: Vec3, hand: f32) -> f32 {
    let near = NOSE_WIDE * 0.75;
    let far = head_profile(CHEEK_TO).1 * 0.5 * CHEEK_OUT;
    let thick = CHEEK_TALL * 0.5;

    ridge(
        point,
        (CHEEK_FROM, hand * near),
        (CHEEK_TO, hand * far),
        thick * 0.8,
        thick,
        CHEEK_PROUD,
    )
}

/// How wide the chin is, how thick, how proud, and the round.
///
/// **A short ridge across and not a ball.** A ball sized to show at the
/// front of the jaw reaches below `CHIN_AT`, where the jaw has narrowed
/// a long way, and what hangs there is a chin on the end of a chin.
/// Its height is [`CHIN_AT`], which is where the jaw comes out of the
/// neck and the one number this file has for where a chin is.
pub const CHIN_WIDE: f32 = 0.042;
pub const CHIN_TALL: f32 = 0.009;
pub const CHIN_PROUD: f32 = 0.0030;
pub const CHIN_ROUND: f32 = 0.0075;
/// And how far over `CHIN_AT` the point of it sits.
pub const CHIN_OVER: f32 = 0.012;

/// The chin.
pub fn chin_field(point: Vec3) -> f32 {
    let up = CHIN_AT + CHIN_OVER;
    let half = CHIN_WIDE * 0.5;
    let thick = CHIN_TALL * 0.5;

    ridge(point, (up, -half), (up, half), thick, thick, CHIN_PROUD)
}

/// How far a lip stands off the face, how tall it is, and the round.
///
/// **Two of them and no line between.** A crease is the obvious way to
/// draw a mouth and it is the way this building has already learned not
/// to light: a hollow takes the light coming from over it, and in these
/// rooms that is a ceiling. Two soft rolls with the skull showing
/// between them leaves the dark bar that is already drawn there sitting
/// in a gap, which is what a closed mouth is.
///
/// **Rounded tight, or the two of them fill the gap they are for.** At
/// five and a half millimetres the fillets met over the mouth and the
/// middle of it stood prouder than either lip.
pub const LIP_PROUD: f32 = 0.0022;
pub const LIP_TALL: f32 = 0.0070;
pub const LIP_ROUND: f32 = 0.0022;
/// How much fuller the lower lip is, which is what a mouth is.
pub const LIP_LOWER: f32 = 1.25;
/// And how far each runs from the midline, against the mouth's own
/// half-width: short of it, since a lip thins to nothing at the corner
/// and the bar drawn there is already the corner.
pub const LIP_REACH: f32 = 0.82;

/// One lip: `1.0` the upper and `-1.0` the lower.
pub fn lip_field(point: Vec3, lip: f32) -> f32 {
    let half = MOUTH_WIDE * 0.5 * LIP_REACH;
    let full = match lip < 0.0 {
        true => LIP_LOWER,
        false => 1.0,
    };
    // clear of the mouth's own bar, over it or under it
    let up = MOUTH_UP + lip * (MOUTH_TALL * 0.5 + LIP_TALL * 0.5 * full) / HEAD_TALL;
    let thick = LIP_TALL * 0.5 * full;

    ridge(
        point,
        (up, -half),
        (up, half),
        thick,
        thick,
        LIP_PROUD * full,
    )
}

/// The skull: [`head_profile`]'s own ellipse with the jaw taper in it,
/// turned and then stretched `HEAD_DEEP` through.
///
/// **Read at the point's own height and not written again.** The lathe
/// and this have to be the same egg, or a hat sits on one and a face on
/// the other.
pub fn skull_field(point: Vec3) -> f32 {
    let up = (point.y / HEAD_TALL).clamp(0.0, 1.0);
    let round = (1.0 - (2.0 * up - 1.0).powi(2)).max(0.0).sqrt();
    // the jaw taper, and nothing else: `head_profile` is the ellipse
    // times the taper, so dividing the one by the other leaves the
    // taper, and this egg carries the ellipse itself.
    //
    // **Against the ellipse at this height and not against the widest
    // part.** Taken against the middle it came out 1.0 at the eyes, so
    // the carved skull was the full `HEAD_WIDE` where the lathe is
    // `HEAD_WIDE` times the taper: two and a half millimetres fatter
    // all the way round. Which is a hair cap scalloped by the skull
    // coming through it, and every brow, eye and lip laid on the chord
    // of an ellipse the head had outgrown.
    let narrow = match round > 1e-3 {
        true => (head_profile(up).1 / (HEAD_WIDE * round)).clamp(0.5, 1.0),
        false => 1.0,
    };
    let semi = glam::vec3(
        HEAD_WIDE * 0.5 * narrow,
        HEAD_TALL * 0.5,
        HEAD_WIDE * HEAD_DEEP * 0.5 * narrow,
    );

    crate::carve::egg(point, glam::vec3(0.0, HEAD_TALL * 0.5, 0.0), semi)
}

/// How far the nose stands clear of the cheek at the root, as a share
/// of its width at the nostrils, and how much the join is rounded.
///
/// **A fillet and not a crease.** A nose runs into the cheek over
/// about half a centimetre; welded tighter than that it is a tube
/// stuck on a face, and wider it is a muzzle.
pub const NOSE_ROOT: f32 = 0.28;
pub const NOSE_ROUND: f32 = 0.0035;
/// And how far the underside of the nostrils is rounded off.
pub const NOSE_UNDER: f32 = 0.0030;

/// The nose, as a tapered rod from the nostrils up to the root between
/// the eyes.
///
/// **Two points and not a point and an angle**, which is the argument
/// `nose_ridge` already makes for the lathe this replaces: a nose runs
/// into the face where it starts and stands `NOSE_PROUD` clear of it at
/// the base, and anything else is a third number that agrees with those
/// two today and not after the next change to the skull.
pub fn nose_field(point: Vec3) -> f32 {
    let base = glam::vec3(
        0.0,
        NOSE_FROM * HEAD_TALL,
        -(skull_at(NOSE_FROM, 0.0) + NOSE_PROUD),
    );
    let root = glam::vec3(0.0, NOSE_TO * HEAD_TALL, -skull_at(NOSE_TO, 0.0));

    let ridge = crate::carve::rod(
        point,
        base,
        root,
        NOSE_WIDE * 0.5,
        NOSE_WIDE * 0.5 * NOSE_ROOT,
        glam::vec3(1.0, 1.0, NOSE_DEEP),
    );

    // and cut off level at the nostrils, since a rod has a round end
    // and a nose does not hang a hemisphere below its own base. Left
    // round, that end reached `NOSE_WIDE` half-widths down the lip,
    // which is `MOUST_UP`, and a moustache laid on the face there came
    // out two centimetres clear of it on the nose.
    crate::carve::hollowed(ridge, point.y - NOSE_FROM * HEAD_TALL, NOSE_UNDER)
}

/// The box the head is carved in, and how far apart the samples are.
///
/// **The nose stands past the skull and the box has to hold it**, or
/// the tip is clipped flat by the edge of the grid.
pub const HEAD_APART: f32 = 0.0020;

pub fn head_box() -> (Vec3, Vec3) {
    let out = HEAD_WIDE * 0.5 + NOSE_ROUND;
    let fore = skull_at(NOSE_FROM, 0.0) + NOSE_PROUD + NOSE_WIDE * 0.5 * NOSE_DEEP + NOSE_ROUND;
    let back = HEAD_WIDE * 0.5 * HEAD_DEEP + NOSE_ROUND;

    (
        glam::vec3(-out, -NOSE_ROUND, -fore),
        glam::vec3(out, HEAD_TALL + NOSE_ROUND, back),
    )
}

/// What is on somebody's lower face.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Whiskers {
    Shaven,
    /// Under the nose and nothing else.
    Moustache,
    /// Round the chin and the jaw, up to under the nose. It takes in
    /// where the moustache and the mouth would be and they are not drawn
    /// under it, which is what a full beard does to a face.
    Beard,
}

/// Which of the three somebody has.
///
/// **A fifth of the seed, and the third slice of it.** The coat, the
/// trousers, the skin and the brows all come off `seed % 4` and the hair
/// off `seed / 3`; a remainder on five crosses with both, so whiskers do
/// not arrive with a particular coat or a particular head of hair. Five
/// rather than seven, which is what decides baldness: on seven every bald
/// man in the building would have had the same chin.
///
/// **And seed 0 is shaven.** That is the figure of you in the mirrors, and
/// the one head here anybody walks up to and studies. Whether Jake has a
/// beard is not something this file knows.
pub fn whiskers(seed: usize) -> Whiskers {
    match seed % 5 {
        1 => Whiskers::Beard,
        3 => Whiskers::Moustache,
        _ => Whiskers::Shaven,
    }
}

/// Where the neck starts, which is the top of the torso, and how wide it is.
///
/// **It exists because the proportions were fixed.** The shoulder used to
/// sit at 1.50 and the head began at 1.47, so the head was sunk three
/// centimetres into the shoulders and nothing between them was ever needed.
/// Putting the shoulder where a shoulder goes opened an eight centimetre gap
/// and the head floated in it.
///
/// Narrow enough to be a neck and not a second torso: a little over half the
/// head's width, which is what a neck is.
pub const NECK_FROM: f32 = TORSO_FROM + TORSO_TALL;
pub const NECK_TALL: f32 = HEAD_FROM - NECK_FROM;
/// **0.744 and not 0.58, which is the same neck.** It was 0.58 of a head
/// 0.2 across and is 0.744 of one 0.156 across: 0.116 either way. A neck
/// is 0.118 and does not get thinner because a skull stopped being round.
pub const NECK_WIDE: f32 = HEAD_WIDE * 0.744;

/// How far the neck runs into the shoulders below it and the head above,
/// so there is no seam at either end. Spec 0076.
pub const NECK_SUNK: f32 = 0.025;

/// A neck: a column, a little wider where it meets the shoulders.
///
/// **Its own profile, because the torso's is not one.** Spec 0076. The
/// neck was the torso's mesh scaled down, and the torso closes to nothing
/// at its foot, so every neck in this building tapered to a point at the
/// base and sat in the hole in the shoulders like a peg in a socket two
/// sizes too big. What showed through round it was the inside of the far
/// wall of the torso.
///
/// Closed at both ends, like everything else off this lathe.
///
/// **In metres, like every other profile in this file.** The first build
/// of this one was normalised and took its size from the scale it was
/// drawn with, which is the only one of its kind here and is exactly the
/// mismatch spec 0076 is about: `torso_profile` gives 0.45 and
/// `cloak_profile` gives `CLOAK_TALL`, and what the drawing multiplies
/// them by is how big this particular person is. A neck scaled that way
/// by somebody who had not read this would have come out 1.18 metres
/// across.
///
/// It runs `NECK_SUNK` past each end, because what it joins is the
/// shoulders below and the head above and a seam at either is worse than
/// the overlap.
pub fn neck_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    // a little wider where it meets the shoulders, which is what a neck
    // does
    let waist = if v < 0.06 {
        (v / 0.06) * 1.18
    } else if v > 0.94 {
        (1.0 - v) / 0.06
    } else {
        1.18 - (v - 0.06) / 0.88 * 0.18
    };

    (v * NECK_LONG, waist * NECK_WIDE)
}

/// Where the collar's foot stands on the torso, as a fraction of its
/// height, and how far up the neck it rises.
///
/// **A neck is bare from the jaw down to the coat and should not be.**
/// Jake, 2026-12-21, naming it second on the list: *the shoulders are
/// unnatural, the neck.* All eight centimetres of it showed, in skin, so
/// the head sat on a peg. Dressed to here, three of those are collar and
/// the rest is a neck.
///
/// The foot is at 0.965 and not 1.00 because the torso shuts from 0.26 to
/// 0.10 over its last fiftieth, to let the neck through without a rim, so
/// a collar standing on 1.00 would stand on nothing and overhang the
/// shoulder on every side.
pub const COLLAR_AT: f32 = 0.965;
pub const COLLAR_TALL: f32 = 0.072;

/// How far clear of the neck the collar's rim stands, as a multiple of
/// `NECK_WIDE`.
///
/// **Measured front to back and not across.** The collar is drawn on the
/// torso's own section, which is `TORSO_DEEP` as deep as it is wide, and
/// the neck inside it is round. A rim sized to clear the neck at the
/// sides is narrower than the neck front and back, and a throat comes
/// through it.
pub const COLLAR_CLEARS: f32 = 1.62;

/// The collar: the body's own width at its foot, drawn up to a rim that
/// stands just clear of the neck.
pub fn collar_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    let foot = torso_profile(COLLAR_AT).1;
    let rim = NECK_WIDE * COLLAR_CLEARS;

    (v * COLLAR_TALL, foot + (rim - foot) * v.powf(0.7))
}

/// Where the belt sits on the torso, how deep it is, and how far proud
/// of the cloth it stands.
///
/// **A tunic is a tunic because of where it is gathered.** Jake, on a
/// clip, 2026-12-26: *the people look unnatural, for lots of reasons,
/// but number one is their shirts or tunics or whatever they're
/// supposed to be.* The garment was one colour over a smooth lathe
/// from the hem to the collar with the sleeves in it, so there was no
/// edge anywhere on it: not a tunic, not a coat, not a shirt, a shape
/// with a head on top. A belt is the one line that says which.
///
/// At 0.40 of the torso, which is where `torso_profile` is narrowest
/// and therefore where a waist already is. Put higher it is a bandeau
/// and lower it is a hip belt, and both of those were drawn.
pub const BELT_AT: f32 = 0.40;
pub const BELT_TALL: f32 = 0.028;
pub const BELT_PROUD: f32 = 1.08;

/// And where the garment's hem is faced, which is the other edge.
///
/// **Because the coat ended in a cut and not a hem.** Seen from behind
/// at eight metres the cloth stopped on a level line with two thin
/// legs under it, which is a bell and not clothing. A facing a
/// finger deep gives the bottom its own shadow, so the hem reads as
/// cloth ending rather than as the mesh running out.
pub const HEM_AT: f32 = 0.045;
pub const HEM_TALL: f32 = 0.030;
pub const HEM_PROUD: f32 = 1.045;

/// And the cuff, which is the same answer on the sleeve.
///
/// **The arms wear the coat all the way to the hand.** Upper, elbow
/// and forearm are all `coat`, so an arm hanging against the body is
/// invisible: in the clip the near figure had no arms at all until it
/// moved one. A cuff is the cheapest line that gives the sleeve an end
/// and the arm its own edge, and a sleeve that stops at a cuff is what
/// everybody in this building would be wearing.
///
/// Measured off the forearm's own length, from the wrist up.
pub const CUFF_AT: f32 = 0.86;
pub const CUFF_TALL: f32 = 0.055;
pub const CUFF_PROUD: f32 = 1.22;

/// A plain band of cloth or leather: diameter one, a unit tall,
/// centred on its own middle, with the body's own facet count so a
/// belt's corners sit on the torso's.
///
/// One mesh for the belt, the hem and both cuffs, because a band is a
/// band and everything that differs between them is in the transform.
/// `cellar::hoop_mesh` is this shape already and is turned with
/// `STAVES`, which is a barrel's count and not a body's.
pub fn band_profile(v: f32) -> (f32, f32) {
    (v - 0.5, 1.0)
}

/// What a belt is made of.
///
/// **Leather, and its own colour rather than the coat's darkened.**
/// A band at half the cloth's value is a shadow, which is what the
/// first one looked like: the belt has to be a different material or
/// it is a crease. Dark enough to sit under every coat in `aim::COATS`
/// including the pale one at 0.35, and not so dark it vanishes against
/// the near black one at 0.085.
pub const BELT_COLOUR: glam::Vec4 = glam::vec4(0.105, 0.072, 0.048, 1.0);

/// How much darker cloth is where it is turned back on itself, which
/// is what a hem and a cuff are.
pub const TURNED_BACK: f32 = 0.72;

/// How long the neck's own mesh is, which is the gap it spans plus the
/// `NECK_SUNK` it runs into each end of it.
pub const NECK_LONG: f32 = NECK_TALL + NECK_SUNK * 2.0;

/// How far from the middle a leg and an arm hang.
///
/// **0.094 and not 0.1, since the chest came in on 2026-12-27.** The
/// coat's hem has to cover the tops of the legs or it is a wedge
/// hanging between them, and the hem is what stops the arm coming in
/// with the rest of the body. So the legs came in with it, as far as
/// they can: a thigh is 0.158 across, so at 0.094 the inner edges are
/// 0.015 apart and any closer they meet in the middle.
///
/// **0.080 the same day, so the coat can hold them while they walk.**
/// The leg's own width and the width of the coat round it are the two
/// halves of one sum, and the sum was over: see `SKIRT_DEEP`. A thigh
/// is 0.150 across now rather than 0.158, so at 0.080 its inner edge
/// is five millimetres off the middle and there is a centimetre
/// between the thighs, which is a person standing with their feet
/// together and is the last fifth of the clearance the skirt's own
/// depth could not buy.
pub const LEGS_APART: f32 = 0.080;
/// **At the shoulder an arm is the body, and below it it is not.** The
/// torso is 0.45 across where the arms hang and an arm is 0.055 of radius,
/// so at 0.245 the arm's outer edge stood 0.075 past the widest part of the
/// body: a ball sitting on each shoulder rather than a shoulder. Jake,
/// 2026-12-21: *the shoulders are unnatural.*
///
/// At 0.195 the arm reaches 0.25 against the body's 0.225, which is the
/// two and a half centimetres a deltoid actually stands out, and the hand
/// at the bottom comes down just outside the hip rather than a hand's
/// width away from it.
///
/// It was 0.205 before 2026-11-09 and the note then said that stood four
/// centimetres proud and read as a seam. Both halves of that were true of
/// the shoulder it had then, which went widest under the armpit; the
/// torso has since been reshaped to go widest at the arms, and 0.245 is
/// the old answer still being carried.
///
/// **And 0.172 once the chest came in.** The paragraph above has the
/// arm 0.025 proud of a body 0.45 across, which was the part of the
/// figure Jake kept reading as wrong: a deltoid does stand out that
/// far, but on a chest 0.32 wide, not on one as wide as a whole pair
/// of shoulders. The chest is 0.36 now, and this is what keeps the
/// arm against it with 0.023 of itself showing rather than 0.003.
/// How far in it could come was set by the coat's hem and not by the
/// chest: below the elbow the arm has to clear the flare, which is
/// why the hem and the legs moved too.
pub const ARMS_APART: f32 = 0.172;

/// How far out of plumb an arm hangs, in radians.
///
/// **An arm that hangs straight down is inside the coat.** The
/// shoulder sits against the body on purpose, which is right at the
/// deltoid, and `an_arm_hangs_against_the_body` holds it there. Below
/// that the arm was plumb while the torso came in to the waist, so
/// the whole limb lay flush along the coat: it stands two and a half
/// centimetres proud at the widest and there is nothing between the
/// two. Jake, 2026-12-27: *the arms hang inside the torso's
/// silhouette from behind*, which is a figure with no arms until it
/// moves one.
///
/// **And colour cannot fix it.** A sleeve is the coat, so the sliver
/// that does show is the same cloth at the same angle: the coat's own
/// shading runs 35 to 59 out of 255 down its back and any step small
/// enough to still read as one garment is lost inside that. What
/// separates an arm from a body is daylight, which is the background
/// and is as different as anything in the frame can be.
///
/// Six and a half degrees, which is where an arm at rest actually
/// hangs. It puts a centimetre and a half between the elbow and the
/// waist and nearly four at the wrist, and leaves the shoulder
/// touching.
///
/// **Which way is out is [`arm_turn`]'s to say and nobody else's.**
/// This tipped the arm the wrong way for a day: a positive turn about
/// the walker's own forward carries the right arm across the chest,
/// not away from it, so the wrist came in to 0.142 where the thigh
/// reaches 0.153 and the coat's hem 0.19. Jake, 2026-12-27: *the arms
/// go through the torso and thighs.* The test that was meant to hold
/// the clearance wrote the sign out a second time, in its own model of
/// where an arm is, and got it the same way round as the doc rather
/// than the same way round as the code, so it agreed with the comment
/// while the picture disagreed with both.
pub const ARMS_OFF_PLUMB: f32 = 0.113;

/// Which way an arm hangs: swung by `angle`, then tipped
/// [`ARMS_OFF_PLUMB`] away from the body on whichever side `out` says.
///
/// **One answer to where an arm is.** The draw used to build this
/// itself and the tests built their own copy of it, which is two
/// accounts of one rotation and they came apart on the sign. Anything
/// that wants to know where an arm points asks here.
///
/// `side` is the walker's own right, `ahead` the way they face, and
/// `held` the turn of the torso the arm hangs off. The lean is about
/// `ahead` rather than `side`, so it is spent as the arm swings
/// forward: a limb that has swung a right angle is pointing along the
/// axis it would be tipped about, and the clearance it buys at rest is
/// gone. That is on purpose, because an arm held out in front has the
/// whole of the body behind it and needs none.
pub fn arm_turn(
    side: glam::Vec3,
    ahead: glam::Vec3,
    held: glam::Quat,
    angle: f32,
    out: f32,
) -> glam::Quat {
    // negated, because a right-handed turn about the way somebody
    // faces takes their right arm across them rather than away
    glam::Quat::from_axis_angle(ahead, -ARMS_OFF_PLUMB * out)
        * glam::Quat::from_axis_angle(side, angle)
        * held
}

/// Where one arm is, a fraction `f` of its length down from the
/// shoulder, and how thick it is there.
///
/// **One account of where an arm is.** The draw builds this in world
/// terms off `up_to` and `side`, the clearance tests built it again in
/// the figure's own, and spec 0395 wanted it a third time to lay the
/// cloth over it. `arm_at` in the tests is this now, and so is the
/// cloak.
///
/// **Two bones and not one.** Spec 0395 took it as a straight stick to
/// the wrist, which is the same line while an arm hangs and is not one
/// while an elbow is bent. An errand bends it half a radian.
pub fn arm_down(build: &Build, swung: f32, bent: f32, side: f32, f: f32) -> (glam::Vec3, f32) {
    let turn = |angle| {
        arm_turn(
            glam::Vec3::X,
            -glam::Vec3::Z,
            glam::Quat::IDENTITY,
            angle,
            side,
        )
    };
    let drop = |by: glam::Quat, far: f32| by * glam::vec3(0.0, -far * ARM_TALL * build.tall, 0.0);
    let at = glam::vec3(
        ARMS_APART * side * build.girth,
        // **Every height the draw takes is a share of this build's own.**
        // `plumb` multiplies by `build.tall` on the way in, so a shoulder
        // written as a bare `ARM_FROM` is a tall person's shoulder on a
        // short person, out by eight centimetres at the ends of the
        // spread. Metres off the floor from here down.
        ARM_FROM * build.tall,
        ARMS_BEHIND * build.girth,
    );
    let at = match f <= KNEE_AT {
        true => at + drop(turn(swung), f),
        false => at + drop(turn(swung), KNEE_AT) + drop(turn(swung + bent), f - KNEE_AT),
    };

    (at, limb_wide(1.0 - f) * ARM_THIN * 0.5 * build.wide)
}

/// And where the hand on the end of it is, a fraction `f` of its own
/// length past the wrist.
///
/// **Jake, 2026-12-30: *now do the hands, they also pass through the
/// cloak.*** A hand is its own mesh hung off the forearm, twice as long
/// as it is wide, so the arm's clearance stopped seventeen centimetres
/// short of the end of the limb.
///
/// Round, where the thing drawn is a paddle a third as thick as it is
/// wide. The way a hand is turned is not the way the cloth comes at it,
/// and the direction that matters out at the hem is across the hand
/// rather than through it, so this is its widest way about.
pub fn hand_down(build: &Build, swung: f32, bent: f32, side: f32, f: f32) -> (glam::Vec3, f32) {
    let turn = arm_turn(
        glam::Vec3::X,
        -glam::Vec3::Z,
        glam::Quat::IDENTITY,
        swung + bent,
        side,
    );
    let wrist = arm_down(build, swung, bent, side, 1.0).0;

    (
        wrist + turn * glam::vec3(0.0, -f * HAND_LONG * build.tall, 0.0),
        HAND_WIDE * 0.5,
    )
}

/// How far behind the middle of the body a shoulder joint sits.
///
/// **The arm was inside the coat, not beside it.** Out of plumb is a
/// fact about width and the fault is a fact about depth: the torso is
/// `TORSO_DEEP` as deep as it is wide, so at the arm's own distance
/// from the middle its back surface is 6.2 centimetres behind the
/// midline while the arm's is 5.4, and the coat covered the whole
/// limb bar the outer sliver. Painting the arms magenta is what
/// showed it: two narrow crescents hugging the silhouette with the
/// coat drawn over everything else.
///
/// Four centimetres, which is about a quarter of the torso's depth at
/// the shoulder, and is where a shoulder joint is on a body. The arm
/// hangs behind the chest rather than in the middle of it, so from
/// behind the whole cylinder stands clear of the back and from in
/// front the chest is in front of it, which is also what a person
/// looks like.
pub const ARMS_BEHIND: f32 = 0.040;
/// **Where the body is widest and not where it stops.** Spec 0075. It was
/// 1.42, which is `TORSO_FROM + TORSO_TALL`, the very top of the lathe,
/// and the profile there has already come in to 0.21 to let a neck
/// through. The arm hangs `ARMS_APART` off the middle, so a shoulder at
/// that height stood fourteen centimetres clear of the body with daylight
/// between the two: arms pinned on rather than grown.
///
/// The widest point of the torso is at 0.92 of its height, which is what
/// this is now, and the shoulder sits against the body there.
pub const ARM_FROM: f32 = TORSO_FROM + TORSO_TALL * 0.88;
/// How far it is from the shoulder to the wrist.
///
/// **Measured against the canon again, because the last correction
/// overshot by about as much as it was short.** The note above this says
/// the target is a hand hanging at 0.39 of the height, and records that
/// at 0.51 the arms were a quarter short and stopped at the hip. They
/// were lengthened to 0.74 and the fingertips landed at 0.249: below the
/// knee, which is the other end of the same fault and the one nobody
/// measured afterwards. Jake, 2026-12-21: *there have to be sources you
/// can reference for the shape of a person.*
///
/// The shoulder is at 1.346, a hand is `HAND_LONG`, and 0.39 of 1.73 is
/// 0.675, so this is 0.496 and nothing about it is a matter of taste.
/// Richer's average figure puts the fingertips at mid-thigh and this
/// building's own comment picked the same number out of it in November.
pub const ARM_TALL: f32 = 0.496;

/// Where a limb bends, as a fraction of its length down from the joint it
/// hangs off. Spec 0046.
///
/// **A knee is not the middle of a leg.** It sits a little above it, and
/// getting that wrong is most of what makes a walk read as a puppet's.
pub const KNEE_AT: f32 = 0.53;

/// The two bones that fall out of it.
pub const THIGH_TALL: f32 = LEG_TALL * KNEE_AT;
pub const SHIN_TALL: f32 = LEG_TALL - THIGH_TALL;

/// An arm is the same two bones, thinner and shorter.
pub const ARM_THIN: f32 = 0.62;
pub const ARM_SHORT: f32 = ARM_TALL / LEG_TALL;

/// How far somebody can put a hand out from where they stand.
///
/// **The arm and the hand, which `ARM_TALL` is not.** The well's test
/// asked whether a pail set down 0.52 away was within reach and measured
/// that against `ARM_TALL`, which is the shoulder to the wrist. The two
/// only ever agreed because the arm was 0.74 and long enough to cover
/// the hand as well; cut to the canon's 0.496 it stopped agreeing and the
/// pail went out of reach without moving. How long an arm is and how far
/// somebody can reach are two questions, so each says its own.
///
/// Only the tests ask for it so far, which is why it is `cfg(test)`:
/// nothing drawn needs to know, and a `pub const` nobody reads is dead
/// code the gate will not have.
#[cfg(test)]
pub const ARM_REACH: f32 = ARM_TALL + HAND_LONG;

/// A foot, which is most of what says which way somebody is facing when you
/// are behind them, and in the imaginarium you usually are.
///
/// **A shape and not a plank.** Jake, twice, at a metre: *the legs look
/// like logs.* The leg above it was a turned cylinder and the thing it
/// ended in was one box, 0.24 by 0.09 by 0.05, flat on top and the same
/// thickness from heel to toe, with five centimetres of it behind the
/// ankle. Nothing at the bottom of the leg said which end of it was the
/// end, which is what a foot is for. [`foot_point`] is a foot sitting
/// on its own sole: a heel behind the ankle, the instep standing where
/// the shin comes down, and the whole thing falling away to a toe.
pub const FOOT_BACK: f32 = 0.065;
pub const FOOT_FORE: f32 = 0.185;
pub const FOOT_LONG: f32 = FOOT_BACK + FOOT_FORE;

/// How square the section is, which is a sole with a rounded top on it
/// rather than an egg.
pub const FOOT_SQUARE: f32 = 2.8;

/// How long a foot is, how wide, and how high the top of it stands, at
/// a fraction of the way from the back of the heel to the end of the
/// toe. The sole is at nought all the way along.
pub fn foot_profile(v: f32) -> (f32, f32, f32) {
    const WIDE: [(f32, f32); 6] = [
        (0.00, 0.000),
        (0.07, 0.060),
        (0.30, 0.072),
        (0.68, 0.090),
        (0.93, 0.070),
        (1.00, 0.000),
    ];
    // the instep: highest just forward of the heel, where the shin
    // comes down into it, and falling away over the toes
    const TALL: [(f32, f32); 6] = [
        (0.00, 0.000),
        (0.05, 0.068),
        (0.26, 0.078),
        (0.58, 0.052),
        (0.88, 0.030),
        (1.00, 0.000),
    ];

    (
        -FOOT_BACK + v * FOOT_LONG,
        through(&WIDE, v),
        through(&TALL, v),
    )
}

/// Where the foot's surface is, round the section and along its length.
///
/// The origin is the ankle, which is `FOOT_BACK` forward of the heel,
/// and the sole is at nought so a foot set on the ground stands on it.
/// Ahead is `-z`, the way it is on every other part of a body here.
pub fn foot_point(u: f32, v: f32) -> glam::Vec3 {
    let (along, wide, tall) = foot_profile(v);
    let (across, through) = cornered(u * std::f32::consts::TAU, FOOT_SQUARE);

    glam::vec3(across * wide * 0.5, tall * (1.0 + through) * 0.5, -along)
}

/// A hand, which is the head's own egg squashed into a paddle.
///
/// **Three numbers and not one.** It was `Vec3::splat(HAND_WIDE)`, which
/// is the head at a fifth of the size and in the shape of a head: a ball
/// on the end of a sleeve, with a seam where the two meet. Jake, 2026-12-21,
/// on the figure at arm's length in the mirrors: *they look like animatronic
/// dolls with odd shapes to their parts.* A ball hand is the oldest of
/// those shapes.
///
/// A hand is twice as long as it is wide and a third as thick as it is
/// wide, and at this range that is all of it that reads. No fingers: the
/// same argument as the face, one size down.
pub const HAND_WIDE: f32 = 0.085;
pub const HAND_LONG: f32 = 0.175;
pub const HAND_THICK: f32 = 0.032;

/// The two angles a leg takes to stand with its sole on the ground when
/// the hip joint above it is only `drop` up, foot square under hip.
///
/// **Because a body that comes down has to bend to do it.** Spec 0405
/// put the foot on the end of the shin, which is where a foot goes,
/// and that turned every gesture's `rise` into a boot through the
/// floor: `gesture::standing` writes how far the body dips and wrote
/// a knee bend beside it by eye, and the two were never the same
/// squat. Measured on the hall's own rounds, a waiting body went 20
/// millimetres under, one stirring a pot 55, one lifting 97 and one
/// stooping to the fire 216. Jake, 2026-12-31: *the feet go through
/// the floor at the stairs.* Spec 0406.
///
/// Two bones and the straight line between the hip and the sole is a
/// triangle with every side known, so this is the law of cosines and
/// nothing else. The thigh comes forward, the shin goes back the same
/// distance, and the foot lands square under the joint it hangs off.
///
/// Returns the hip and the knee in spec 0046's convention: the thigh
/// swung forward from plumb, and the shin's own angle is `hip - knee`.
pub fn legs_for(drop: f32, tall: f32) -> (f32, f32) {
    let (a, b) = (THIGH_TALL * tall, SHIN_TALL * tall);
    // a leg cannot be longer than itself, and the sole is 6 millimetres
    // over the ground at the top of a breath rather than reaching for it
    let v = drop.clamp((a - b).abs() + 1e-4, a + b);
    let hip = ((a * a + v * v - b * b) / (2.0 * a * v))
        .clamp(-1.0, 1.0)
        .acos();

    (hip, knee_for(hip, drop, tall))
}

/// The knee that puts the sole `drop` under the hip when the thigh is
/// already swung `hip` forward, which is the same triangle with one
/// side's angle taken as given.
///
/// **Because a stance says which way the thigh goes and the floor says
/// where the leg ends.** Spec 0406. Every per-leg difference
/// `gesture` writes is a difference between two legs rather than a
/// second opinion on how far the body has come down, so the hip goes
/// in here and the knee comes back out of it.
///
/// A hip too far forward for the shin to reach back down is a foot
/// off the ground, which is what a loose leg does. A foot through the
/// ground is the one answer this never gives.
pub fn knee_for(hip: f32, drop: f32, tall: f32) -> f32 {
    let (a, b) = (THIGH_TALL * tall, SHIN_TALL * tall);

    hip + ((drop - a * hip.cos()) / b).clamp(-1.0, 1.0).acos()
}

/// How high the hip joint rides on a body sat on something this high.
///
/// **One answer, because two of them is why the feet left the floor.**
/// [`sat_at`] drops the body until its backside is on the plank, which
/// puts the hip joint `LEG_TALL - TORSO_FROM` above the seat and not on
/// it; `gesture::sitting` worked the thigh's angle out from the seat
/// instead, so it hung the legs off a hip fifteen centimetres lower
/// than the one they were drawn from and the feet came out 228
/// millimetres in the air. Jake, 2026-12-31: *the figure's feet
/// disappear.* Spec 0405.
pub fn hips_sat(seat: f32, tall: f32) -> f32 {
    seat + (LEG_TALL - TORSO_FROM) * tall
}

/// How far behind the front edge of a seat a body's middle sits.
///
/// **Because the thigh has to be off the plank before it dips below
/// it.** A knee has to come out a shin's height off the floor, and the
/// steading's bench is 0.52 where a shin is 0.447, so a seated thigh
/// slopes *down* to the knee by about 26 degrees. From the hip joint
/// that puts the underside of it through the plank's own top 71
/// millimetres along, on the build it happens soonest for. A body sat
/// 0.26 back therefore had the next 190 millimetres of both thighs
/// inside the bench, and the test that should have said so was reading
/// the seat as a plane that goes on for ever rather than as the box it
/// is.
///
/// **It is a perch and that is what a bench this high is.** Sit back on
/// a seat above your own knee and your feet leave the floor; sit where
/// your feet reach and you are on the lip. The alternative is a figure
/// dangling 228 millimetres of air under both boots, which is what
/// this was doing. Lowering the bench barely moves it: at 0.42 the
/// thigh still only clears 0.17 along, so this is the model's
/// proportions and not the plank's height.
///
/// `tests::a_seated_body_is_on_the_bench_and_not_in_it` holds it over
/// every build and the whole of the gesture.
pub const SITS_BACK: f32 = 0.035;

/// How far a seated body rides off where a standing one does, given the
/// seat under it.
///
/// **Jake, 2026-12-30, on the steading's bench: *this figure is sitting
/// inside the bench, not on it.*** It put the hip joint on the seat,
/// which is a hip joint's height and not a body's: the torso is drawn
/// from `TORSO_FROM`, fifteen centimetres below the hip, because
/// standing that stretch is the crotch and there are legs either side
/// of it. Sitting, there is a bench there instead, and sixteen
/// centimetres of torso went into it along with the top half of both
/// thighs. The visible figure was a chest growing out of a plank.
///
/// **The torso's foot and nothing else, since spec 0405.** It used to
/// take the lowest of the torso and the two thighs, which reads as
/// caution and is a body hung off whichever part of it is lowest. The
/// thigh is only ever the lowest when it slopes down to the knee, and
/// a thigh that slopes down to the knee is one whose low end is out
/// past the front edge with nothing under it: asking it lifted the
/// whole body so that the *knee* rested on the plank, which is what
/// held the feet in the air. Where the thigh is over the plank is
/// `SITS_BACK`, and that is a question about the bench and not about
/// the lift.
pub fn sat_at(build: &Build, seat: f32, stance: &crate::gesture::Stance) -> f32 {
    // **And the breath lifts, where standing it rocks.** A bench does
    // not give. Four millimetres either way puts a backside through it
    // on every other beat, and half a wave of it reads the same.
    hips_sat(seat, build.tall) - LEG_TALL * build.tall + stance.rise.max(0.0)
}

/// How far apart two people have to be before they are passing each other
/// rather than walking through each other.
///
/// **Not `ARMS_APART`, which the imaginarium's crowd used to borrow.** How
/// wide to hang an arm and how much room two people need to pass are two
/// questions that happened to have the same answer, and spec 0046 moved
/// the arms out four centimetres to clear the shoulders and tightened a
/// test about a different room by eight.
///
/// It is less than a body is wide, on purpose. Nobody in that room gives
/// way and the paces differ, so one walking the same way as another does
/// catch it up and pass through it, which over the shoulder at a glance is
/// a crowd. What this holds is that two coming the other way never share a
/// space.
///
/// Nothing draws with it, so it is only compiled for the tests that hold
/// it. A number that exists to be asserted against should say so rather
/// than sit in the build pretending somebody reads it.
#[cfg(test)]
pub const PASSES: f32 = 0.41;

/// Read a profile off a table of `(how far up, how wide)`, between the two
/// entries either side.
///
/// **Rather than a formula.** A body is not an equation and the places it
/// changes are the shoulders, the neck and the jaw, which is three numbers to
/// move when Jake says it does not read.
fn through(table: &[(f32, f32)], v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);

    for pair in table.windows(2) {
        let (from, was) = pair[0];
        let (to, is) = pair[1];

        if v <= to {
            let how_far = ((v - from) / (to - from).max(1e-6)).clamp(0.0, 1.0);

            return was + (is - was) * how_far;
        }
    }

    table.last().map(|(_, wide)| *wide).unwrap_or(0.0)
}

/// How deep a torso is against how wide, per spec 0075.
///
/// **Because a lathe is round and a person is not.** The body comes off
/// the same wheel as everything else here, which makes its section a
/// circle: as deep front to back as it is wide across. That is a barrel,
/// and it is why the figure read as a dome with a head on it from every
/// angle at once, with no shoulder line anywhere in it.
///
/// A chest is about 0.32 across and 0.22 through.
pub const TORSO_DEEP: f32 = 0.70;

/// And how deep it is lower down, where a coat's skirt is.
///
/// **A skirt is not a chest and cannot be shaped like one.** Jake,
/// 2026-12-27, on a clip: *the thighs move through the shirt.* They
/// did, by a quarter of the garment's own depth, from the hem up to
/// a third of the way to the belt, and they had since long before the
/// chest was narrowed. The thigh hangs `LEGS_APART` off the middle and
/// swings 0.42 of a radian, so at the height the hem is it wants
/// 0.126 either way of the middle line, against a chest-shaped
/// section with 0.1225 at its deepest and less than that out where the
/// leg is.
///
/// A chest is flattened because a ribcage is. Cloth hanging over two
/// walking legs is not, and the proportion a coat's skirt wants is a
/// rounder one.
pub const SKIRT_DEEP: f32 = 1.00;

/// And how square the section is at each end of that.
///
/// **An ellipse gives its depth away where the legs are.** Depth alone
/// does not fix this: the leg is 0.094 off the middle and an ellipse
/// has lost a fifth of its depth by there, so the skirt would have to
/// be deeper than it is wide to hold a leg at the side of it. A
/// squared section keeps its depth out to the corner, which is also
/// what cloth hanging in front and behind two legs actually does: the
/// cloak is squared for the same reason, at the shoulders, and this is
/// the same argument at the hem.
///
/// Four at the hem and a plain ellipse by the chest, where there is a
/// ribcage and no legs.
pub const SKIRT_SQUARE: f32 = 4.0;

/// How far up the torso the skirt's shape has given way to the
/// chest's, which is the waist.
pub const SKIRT_TO: f32 = 0.50;

/// How deep the body is at a height up it, against how wide it is
/// there.
pub fn torso_deep(v: f32) -> f32 {
    let up = (v / SKIRT_TO).clamp(0.0, 1.0);

    SKIRT_DEEP + (TORSO_DEEP - SKIRT_DEEP) * up
}

/// And how square its section is there.
pub const SHOULDER_SQUARE: f32 = 2.7;
pub const SHOULDER_FROM: f32 = 0.62;

pub fn torso_square(v: f32) -> f32 {
    let up = (v / SKIRT_TO).clamp(0.0, 1.0);
    let over = ((v - SHOULDER_FROM) / (1.0 - SHOULDER_FROM)).clamp(0.0, 1.0);

    SKIRT_SQUARE + (2.0 - SKIRT_SQUARE) * up + (SHOULDER_SQUARE - 2.0) * over
}

/// Where the body's surface is, at an angle round it and a height up
/// it.
///
/// **Its own surface rather than a lathe with a squash on it.** The
/// torso came off `cellar::turned` and was scaled flat front to back
/// by `TORSO_DEEP` in the drawing, which is one shape for the whole
/// body: the chest's. A skirt and a chest are not the same shape and
/// the legs inside the skirt are what say so.
pub fn torso_point(u: f32, v: f32) -> glam::Vec3 {
    let (round, side) = coat_round(u.clamp(0.0, 1.0), v);

    coat_cloth(round, v, side)
}

/// How far round the front the coat stands open, each side of the
/// middle, at a height up it. Spec 0387.
///
/// **The one thing the cloak was given and this was not.** Spec 0076
/// answered *very stiff, the shape is barely readable as a top someone
/// would wear* by opening the cloak down the front, and wrote down why
/// it worked: a surface of revolution has no way in and no way out, so
/// nothing about it says which way it faces or how anybody got into it.
/// The village's coat is the same closed shell that argument was about
/// and it kept it, because the clip that asked was taken in the
/// steading. See the note on `CLOAK_GAP`, which is this reasoning in
/// full.
///
/// **Open upward from the belt and not down from it**, which is the
/// other way round from the cloak. A cloak hangs from a pin at the
/// throat and everything below it opens; a coat is held shut at the
/// waist and opens above into the V you put your head through. Opening
/// it below the belt as well would be a dressing gown, and it would
/// take the skirt's silhouette with it: that section is sized to hold
/// two thighs at full stride inside it, per `SKIRT_DEEP`.
///
/// **Not nought at the hem.** Two cut faces at one angle are two
/// surfaces in one plane, which is the fault this building has found
/// seven times. `COAT_SEAM` is a front seam you can just see, and the
/// shirt rather than a thigh is what is behind it: see `SHIRT_INSIDE`.
///
/// **A width across and not an angle round.** The cloak's gap is an
/// angle because a cloak's section is near enough round that the two
/// are the same question. A coat's is not: at the hem it is four-square
/// per `SKIRT_SQUARE`, which holds its width out to the corner, so
/// three hundredths of a radian off the middle is already three
/// centimetres across. Written as an angle, a seam at the hem came out
/// 57 millimetres open, which is a coat worn hanging and a thigh
/// showing through it at full stride.
pub const COAT_SEAM: f32 = 0.006;
pub const COAT_OPENS: f32 = 0.075;

/// How far up the coat the opening has finished opening.
///
/// The top of the chest, which is where the coat is widest and where
/// the arms hang. Above that the profile necks in hard to pass under
/// the collar, and an opening that went on widening there would take
/// the whole front of the garment with it.
pub const COAT_OPENS_AT: f32 = 0.88;

/// And the most of the coat's own half-width the opening may ever be.
///
/// The cap is what the neck needs. `torso_profile` shuts to 0.10 at the
/// very top so the neck passes through with no rim to see, and a fixed
/// width against a half-width of 0.05 asks for a front open a hundred
/// and eighty degrees: no front at all, with the head sitting over the
/// gap.
pub const COAT_MOST_OPEN: f32 = 0.55;

/// How far the two front edges stand each side of the middle, as a
/// distance across the front.
pub fn coat_apart(v: f32) -> f32 {
    let up = ((v - BELT_AT) / (COAT_OPENS_AT - BELT_AT)).clamp(0.0, 1.0);

    // **Squared, so the two edges leave the belt together and part
    // near the top.** Straight, the opening is a wedge from the waist
    // and the lapels start at the belt buckle; a V on somebody starts
    // at the chest.
    COAT_SEAM + (COAT_OPENS - COAT_SEAM) * up * up
}

/// And what angle round the section that width comes to.
///
/// The section is a superellipse of `torso_square`, so `cornered` puts
/// the surface at `sin(angle)` to the power of its pull: this is that
/// read backwards.
pub fn coat_gap(v: f32) -> f32 {
    let out = torso_profile(v).1 * 0.5;

    if out <= 1e-4 {
        return 0.0;
    }

    let want = coat_apart(v).min(out * COAT_MOST_OPEN);
    let pull = 2.0 / torso_square(v).max(2.0);

    (want / out).clamp(0.0, 1.0).powf(1.0 / pull).asin()
}

/// Which way the front of the coat is, in the body's own frame, and how
/// much of the loop a cut edge takes.
///
/// `CLOAK_AHEAD`'s own angle, because the cloak hangs on this body and
/// the two fronts are the same front. Named here rather than shared,
/// since a coat and a cloak are two garments and only happen to agree:
/// `the_coat_and_the_cloak_open_the_same_way` is what holds them
/// together.
const COAT_AHEAD: f32 = -std::f32::consts::FRAC_PI_2;
const COAT_CUT: f32 = 0.045;

/// How thick the coat's cloth is.
///
/// **Thinner than the cloak's.** `CLOAK_CLOTH` is 13 millimetres of
/// heavy wool worn outermost; this is the garment under it, and a
/// coat's own front edge is a hem rather than a blanket's cut end.
pub const COAT_CLOTH: f32 = 0.009;

/// Which angle round the body, and which face of the cloth, `u` is.
///
/// The same four-arc loop `cloak_round` walks: out from one front edge,
/// round the back to the other, across the cut there, home along the
/// lining, and across the cut it started at.
pub fn coat_round(u: f32, v: f32) -> (f32, f32) {
    use std::f32::consts::TAU;

    let gap = coat_gap(v);
    let (from, to) = (COAT_AHEAD + gap, COAT_AHEAD + TAU - gap);
    let arc = 0.5 - COAT_CUT;

    if u < arc {
        (from + (to - from) * (u / arc), 1.0)
    } else if u < 0.5 {
        (to, 1.0 - 2.0 * ((u - arc) / COAT_CUT))
    } else if u < 1.0 - COAT_CUT {
        (to + (from - to) * ((u - 0.5) / arc), -1.0)
    } else {
        (from, -1.0 + 2.0 * ((u - (1.0 - COAT_CUT)) / COAT_CUT))
    }
}

/// Where the coat's cloth is: `side` is 1 on the outside and -1 on the
/// lining.
pub fn coat_cloth(round: f32, v: f32, side: f32) -> glam::Vec3 {
    let (along, wide) = torso_profile(v);
    // **Never through the middle.** The profile shuts to nothing at the
    // very bottom, and half a thickness taken off nothing is a lining
    // drawn at a negative radius, which is a surface turned inside out.
    let out = (wide * 0.5 + side * COAT_CLOTH * 0.5).max(0.0);
    let (across, through) = cornered(round, torso_square(v));

    glam::vec3(across * out, along, through * out * torso_deep(v))
}

/// How many sides the coat's loop is drawn in.
///
/// **More than the lathe's eighteen, because the loop is twice the
/// garment.** It goes round the outside and home along the lining, so
/// eighteen would leave eight facets on the chest: an octagon where a
/// body is. `CLOAK_SIDES`' own argument, one garment down.
pub const COAT_SIDES: u32 = 44;

/// The shirt the coat opens onto. Spec 0387.
///
/// **Because an opening wants something behind it.** The V is what
/// says somebody put this on, and a V onto the inside of the coat's
/// own back is a hole. A second cloth at the chest is also the last
/// unbroken stretch of this body given a line: spec 0076 put a belt at
/// the waist, a facing at the hem and cuffs at the wrists, and left
/// the chest, which is the part nearest the eye.
///
/// **Its width and not its own number.** It follows `torso_profile`
/// and stands `SHIRT_INSIDE` of it, so a stout body has a stout shirt
/// and neither has an idea of how wide a person is. Far enough in that
/// the coat's cut edges stand clear of it: at the chest that is 15
/// millimetres, against cloth 9 thick.
pub const SHIRT_INSIDE: f32 = 0.88;

/// How far up the torso the shirt starts.
///
/// Under the belt, so the bottom of the V has cloth behind it and the
/// seam below the belt has something other than a thigh behind it, and
/// no further down than that: it is drawn under a coat and the rest of
/// it would never be seen.
pub const SHIRT_FROM: f32 = 0.28;

pub fn shirt_profile(v: f32) -> (f32, f32) {
    let up = SHIRT_FROM + (1.0 - SHIRT_FROM) * v.clamp(0.0, 1.0);
    let (along, wide) = torso_profile(up);

    (along, wide * SHIRT_INSIDE)
}

/// Hips, waist, chest, shoulders and a neck to sit a head on.
///
/// Closed at the bottom, because an open lathe is one you see through from
/// the far side, and the point it closes to is at `TORSO_FROM`, between the
/// tops of the legs and out of sight. Open at the neck, which the head caps.
pub fn torso_profile(v: f32) -> (f32, f32) {
    const SHAPE: [(f32, f32); 10] = [
        (0.00, 0.00),
        // **Shut in a thirtieth and not a tenth.** Spec 0075. The line
        // above said the point it closes to is out of sight between the
        // tops of the legs, and it is not: the legs stand `LEGS_APART`
        // either side and you see straight up between them, so a tenth of
        // the torso's height spent tapering to nothing is a cone where a
        // body is widest. Closed at once, it is a flat bottom you cannot
        // see anyway.
        // **A coat flares to its hem and this one tapered to it.** Jake,
        // 2026-12-21: *odd shapes to their parts.* The hem sat at 0.30
        // across and the legs stand 0.10 either side of the middle at
        // 0.18 of their own, so they came out past the coat on both
        // sides and what was left of it between them was a narrow wedge
        // hanging to a point: from the front, not a coat.
        //
        // Wider at the hem than at the hips, which is what a coat is, and
        // wide enough to cover the tops of the legs.
        // **And 0.38 and not 0.42, once the arms came in.** At 0.42 the
        // hem reaches 0.21 either side and an arm hangs at 0.195, so with
        // the arms shortened to the canon the wrist sits above the hem
        // and the hand came down inside the coat: a stump at the hip.
        // 0.38 covers the tops of the legs, which stand out to 0.19, and
        // leaves the arm's own line outside it.
        // **And 0.35 once the chest came in.** 2026-12-27, below: the
        // hem is the thing that stops the arm coming in with the rest
        // of the body, so it came in too, and the legs under it with
        // it. It covers the tops of them, which now stand out to
        // 0.173, and still leaves the arm's line outside.
        (0.03, 0.350),
        (0.10, 0.350),
        (0.22, 0.340),
        (0.42, 0.29),
        (0.70, 0.345),
        // **The widest part is where the arms are, which it was not.** It
        // went widest at 0.84 and narrowed from there to the neck, so the
        // body bulged under the armpit and the shoulder itself was narrow:
        // a dome with the head set behind it, which is the silhouette of a
        // back however the figure is facing. Jake, 2026-11-09, twice.
        //
        // Wide at the arms and sloping in from there, which is a shoulder.
        // Flat to the neck instead is a drum with a hole in the lid, and
        // the opening has to come back in to 0.21 or the collar is a wide
        // dark ring with a head floating over it. Four shapes were drawn
        // and looked at; this is the one Jake picked.
        //
        // **0.36 and not the 0.45 he picked, since 2026-12-27.** The
        // head is 0.156 across, so 0.45 is 2.9 head-widths, which is a
        // whole person's shoulder width spent on the chest alone: the
        // arms then hang outside that and the cloth outside them, and
        // the mantle came out 5.05 heads across. Jake: *nobody wears a
        // top that is nearly twice the width of their own shoulders.*
        // A chest is 0.32 to 0.36 on a person and the arms are what
        // make up the shoulder width, which is what these are now. The
        // waist, the hem and the legs came in behind it, because each
        // of them in turn was what stopped the arm following.
        (0.88, 0.36),
        (0.94, 0.325),
        // **And in to under the neck, over a slope rather than a step.**
        // Spec 0076. It went 0.40 at 0.98 and 0.21 at 1.00, which is a
        // flat shelf a fiftieth of the torso's height deep with a neck of
        // 0.116 standing in the middle of it: from arm's length in the
        // mirrors, a pale ring round the throat and the inside of the far
        // wall showing through what the neck did not fill.
        //
        // Shut to 0.10, which is narrower than the neck, so the neck
        // passes through and there is no rim to see. The widest point
        // stays at 0.92, because that is where the arms hang.
        (0.97, 0.24),
        // **And it shuts to under the neck.** Spec 0076. The top of a
        // lathe is a hole, and this one was 0.21 across with a neck of
        // 0.052 standing in it: what the pale disc on every shoulder in
        // this building was is the inside of the far wall, seen through
        // the gap. Narrower than the neck, there is no gap to see
        // through.
        (1.00, 0.10),
    ];

    (v * TORSO_TALL, through(&SHAPE, v))
}

/// A head, which is an egg rather than a cone.
///
/// **The crown closed to a point and that is what read as a hood.** It went
/// 0.19 wide at 0.95 of the way up and nothing at all at the top, which over
/// the last twentieth is a spike. This is an ellipsoid, so the top of it is
/// a dome the way a skull is, slightly narrower at the jaw than at the
/// temples.
pub fn head_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    // an ellipsoid, pulled in a little under the widest part for a jaw
    let round = (1.0 - (2.0 * v - 1.0).powi(2)).max(0.0).sqrt();
    let jaw = 1.0 - 0.1 * (1.0 - v).powi(2);

    (v * HEAD_TALL, HEAD_WIDE * round * jaw)
}

/// How wide a limb is, from the foot at nought to the hip at one.
///
/// **One table read by both bones.** The bottom of a thigh and the top of a
/// shin are the same circle, and two tables for one circle is two answers
/// that will come apart.
pub fn limb_wide(v: f32) -> f32 {
    const SHAPE: [(f32, f32); 8] = [
        // an ankle, where this used to close to a point. A leg that tapers
        // to nothing had nothing to meet, and now there is a foot under it:
        // a point above a flat sole reads as a tile lying beside a leg
        // rather than as the end of one.
        (0.00, 0.062),
        (0.04, 0.070),
        (0.11, 0.090),
        (0.30, 0.145),
        (0.52, 0.118),
        // **0.158 and not 0.175, since the chest came in on
        // 2026-12-27.** This is the thigh just under the hip, and
        // read as an arm it is the middle of the upper arm, which is
        // the widest thing the mantle has to hang over. A 0.175 thigh
        // is 17.5 centimetres on a body 1.73 tall, where a person is
        // about 16, and the two legs at that width had 0.0125 of
        // daylight between them.
        (0.80, 0.150),
        // and the joint itself, which the hip and the shoulder both are.
        // Flat across the top, an arm hung level with the shoulders put a
        // square corner out over each of them and the figure wore
        // epaulettes.
        (0.94, 0.152),
        (1.00, 0.105),
    ];

    through(&SHAPE, v)
}

/// How much deeper a leg is front to back than it is across.
///
/// **Because a lathe is round and a leg is not.** Jake, twice, on a
/// figure at a metre: *the legs look like logs*, and a log is what a
/// turned profile makes. A thigh and a calf are both deeper than they
/// are wide, which is most of what says leg rather than table leg from
/// the side.
/// The ball that fills a joint, as half-extents: across the joint, and
/// along and through it.
///
/// **A limb is an ellipse and a joint turns it.** `cellar::turned`
/// makes a skin with no ends, so a bone finishes on a flat disc of its
/// own section, and the ball at the joint is turned to the *other*
/// bone. A thigh is `LEGS_DEEP` deeper than it is broad, so its disc
/// comes at a ball of the limb's width `LEGS_DEEP` long where the ball
/// is only `1.0`, and three tenths of the disc stands out: a thin lit
/// wedge, coming to a point, lying along the top of a bent knee.
///
/// A ball `deep` all round swallows it and is a third wider than the
/// leg, which you can see from the side. A knee bends in one plane,
/// though, so only that plane has to reach. At `deep` along and
/// through and the limb's own width across, a turned bone's rim lands
/// *exactly* on the ball at every angle, because rotating a point of
/// an ellipse about the one axis the ellipse is round in leaves it on
/// the ellipsoid. That is why this is the limb's own depth rather than
/// a number picked until the wedge went away.
///
/// An arm is round, so its `deep` is one and its elbow is a sphere.
///
/// Jake, 2026-12-30: *the knees are balls with some contouring. they
/// should be more natural and less doll like.* They were the head's
/// mesh, which has had a face on it since spec 0388.
pub fn joint_ball(round: f32, deep: f32) -> glam::Vec3 {
    glam::vec3(round, round * deep, round * deep) * 0.5
}

pub const LEGS_DEEP: f32 = 1.3;

/// A thigh, hanging from the hip. Spec 0046.
///
/// **Hung rather than stood on its own foot, which is the whole of the first
/// fault that spec names.** `with_rotation` turns a mesh about its origin,
/// so a limb whose origin is at the floor swings its hip out of the body
/// when you turn it, and a figure with a leg a third of a metre clear of its
/// hip is the stiff, disconnected thing Jake saw.
///
/// The answer is not to flip the lathe. That reverses the winding and a limb
/// wound away from you is drawn nowhere at all, which is the trap the first
/// attempt fell into and the reason the legs were slid instead. It is to run
/// the profile from minus its length up to nought: the origin is the joint,
/// `v` still climbs, and the winding never changes.
pub fn thigh_profile(v: f32) -> (f32, f32) {
    (
        (v - 1.0) * THIGH_TALL,
        limb_wide(1.0 - KNEE_AT + v * KNEE_AT),
    )
}

/// Over how much of a shin it narrows to a point at the ankle.
///
/// **Because a lathe ends in a disc square to its own bone.** Spec
/// 0409. `limb_wide` left the shin 62 millimetres across at the
/// ankle, and the boot sits with its sole on that joint, so a shin
/// leaning back three quarters of a radian hung the back of that disc
/// **15 millimetres under the sole** and the boot's own heel closes
/// to a point and covers nothing. Jake, 2026-12-31: *as a baseline
/// surfaces should be physically impenetrable to figures*, and then:
/// *fix the ankle too.*
///
/// It closes to a point, which is what it did before there was a foot
/// under it, and [`ankle_ball`] answers why that was changed: a point
/// over a flat sole read as a tile lying beside a leg rather than the
/// end of one, and what a leg ends in is an ankle.
///
/// **A third of the shin and not the last twentieth of it**, which is
/// spec 0046's own rule arriving from the other side. A point reached
/// over a short stretch is a chamfer, and this profile's whole
/// trouble twice over was that the narrowing was something you could
/// not see: `a_leg_is_not_a_log` reads how far up the shin is already
/// half as wide as its calf, and a pointed ankle halves that bar as
/// well, so the taper has to carry a good deal more of the leg than
/// the fault itself calls for. 0.35 puts that crossing at about 0.27
/// of the shin against a bar of 0.25, and leaves the bone clear of
/// the sole to a lean of 0.90 radians where a leg with its foot on
/// the ground reaches 0.75. —
/// `tests::no_part_of_a_shin_hangs_below_the_sole`,
/// `tests::a_leg_is_not_a_log`
pub const ANKLE_TAPER: f32 = 0.35;

/// And a shin, hanging from the knee, picking up the width the thigh left
/// off at, and closing to a point at the ankle.
pub fn shin_profile(v: f32) -> (f32, f32) {
    (
        (v - 1.0) * SHIN_TALL,
        limb_wide(v * (1.0 - KNEE_AT)) * (v / ANKLE_TAPER).min(1.0),
    )
}

/// The ankle the shin closes into, which is the width the bone gave
/// up: what `limb_wide` used to leave as a disc square to the shin.
///
/// **Level, and sitting on the sole.** Spec 0409. The foot stays
/// level whatever the shin does, which is what an ankle is for, and
/// this is the same joint: turned with the bone it would swing its
/// own underside through the floor, which is the fault it is here to
/// fix. Its middle is a half-height over the sole, so the lowest
/// point of it is the sole exactly, at any lean.
pub fn ankle_ball(build: &Build) -> glam::Vec3 {
    joint_ball(limb_wide(0.0) * build.wide, LEGS_DEEP)
}

/// How far one step carries somebody. Spec 0046.
///
/// **Here rather than in the room that happens to walk people.** It was
/// `aloft::STRIDE`, which made how far a leg carries you a fact about the
/// imaginarium. Everything below comes out of it and two rooms read it, so
/// it belongs beside the gait.
///
/// It was also being spent twice as fast as it says. The old phase put a
/// whole cycle of both legs into one of these, so a figure took two steps
/// for every one it was paced at and minced. A cycle is two steps.
pub const STEP: f32 = 0.7;

/// Where a leg is in its own cycle, in steps, nought to two.
///
/// Nought to one is the stance, when the foot is on the ground and holding
/// somebody up. One to two is the swing, when it is coming through.
fn cycle(walked: f32, leg: usize) -> f32 {
    (walked / STEP + leg as f32).rem_euclid(2.0)
}

/// Whether this is the leg holding somebody up.
pub fn planted(walked: f32, leg: usize) -> bool {
    cycle(walked, leg) < 1.0
}

/// How far a foot is in front of its own hip, in metres.
///
/// **A sine cannot do this and that is why the old one skated.** A planted
/// foot does not move, so while the body travels a step the foot has to
/// travel exactly one step backwards relative to it, at a constant rate. A
/// sine is only ever momentarily still. So the stance is a straight line
/// and the swing is the curve that joins its two ends.
///
/// The curve lands at the speed the body is going, which is what keeps the
/// plant from being a jerk: a foot that arrives with any speed of its own
/// has to stop dead at the moment it touches, and that is the one place in
/// a walk where the eye is looking. It leaves at rest instead, because a
/// cubic made to match at both ends swings the foot three centimetres
/// further back while the knee has already lifted it ten, which reads as
/// dragging. What is left is a toe lingering at the push off and a heel
/// reaching a little past the plant and settling back, which is what a leg
/// does.
pub fn foot_fore(walked: f32, leg: usize) -> f32 {
    let t = cycle(walked, leg);

    if t < 1.0 {
        STEP * (0.5 - t)
    } else {
        let q = t - 1.0;

        STEP * (-3.0 * q * q * q + 4.0 * q * q - 0.5)
    }
}

/// Which hangs the leg at this angle, positive forward.
pub fn hip(walked: f32, leg: usize) -> f32 {
    (foot_fore(walked, leg) / LEG_TALL).clamp(-1.0, 1.0).asin()
}

/// How far a knee bends at the middle of a swing.
pub const KNEE_BENDS: f32 = 1.0;

/// Bent through the swing, when the foot has to clear the ground, and dead
/// straight through the stance, when it is carrying somebody.
///
/// That is the half of the cycle the old `lift` raised the whole leg
/// through. The foot comes up for the same reason and the hip stays where
/// it belongs.
pub fn knee(walked: f32, leg: usize) -> f32 {
    let t = cycle(walked, leg);

    if t < 1.0 {
        0.0
    } else {
        ((t - 1.0) * std::f32::consts::PI).sin() * KNEE_BENDS
    }
}

/// How high the hips are, which is not a constant.
///
/// A straight leg carrying somebody is the long side of its own swing, so
/// the hips are highest when it is upright under them and lowest at either
/// end of its stance. Twice a cycle, about seven centimetres, and it is the
/// difference between walking and gliding. Taken off whichever leg is
/// planted, and the two agree at the handover because they swap at the same
/// angle.
pub fn hips(walked: f32) -> f32 {
    let holding = if planted(walked, 0) { 0 } else { 1 };

    LEG_TALL * hip(walked, holding).cos()
}

/// Where an ankle ends up in its owner's own terms: how far in front of
/// their middle, and how far off the floor.
///
/// **Nothing sets either number.** Both are where the two bones leave off
/// once the hips and the two angles are known, so a planted foot comes out
/// at exactly nothing off the floor and a swinging one comes up because the
/// knee is bent. The old build raised the whole leg by a number instead,
/// which is the same foot off the ground and a hip off the body with it.
///
/// **And the drawing puts the foot here rather than walking the bones a
/// second time.** A chain written out twice is two answers to where
/// somebody's foot is, and the day they disagree is the day a foot comes
/// off a leg.
/// **And nothing but the tests reads it, since spec 0405.** The draw
/// hangs the foot off the end of the shin it is drawing, which is the
/// chain this one walks a second time. It stays as the independent
/// account that chain is checked against, the way `valhalla::solid`
/// does.
#[cfg(test)]
pub fn ankle(walked: f32, leg: usize) -> (f32, f32) {
    let hip = hip(walked, leg);
    let knee = knee(walked, leg);
    let shin = hip - knee;

    (
        THIGH_TALL * hip.sin() + SHIN_TALL * shin.sin(),
        hips(walked) - (THIGH_TALL * hip.cos() + SHIN_TALL * shin.cos()),
    )
}

/// How far an arm swings against the leg on its own side.
pub const ARM_SWINGS: f32 = 0.55;

pub fn shoulder(walked: f32, leg: usize) -> f32 {
    -hip(walked, leg) * ARM_SWINGS
}

/// Which way the four joints of one side are turned: the gait where
/// there is one, the stance on top of it, and the stance alone while
/// somebody stands.
///
/// **One place, since spec 0395**, for the same reason `stance_of` is.
/// The cloth is laid over the arm this returns, so if the draw hangs
/// the arm somewhere else the cloth lies over nothing.
pub fn joints(stance: &crate::gesture::Stance, walked: Option<f32>, leg: usize) -> [f32; 4] {
    match walked {
        // **The arms take the stance on top of the gait.** Spec 0077:
        // while walking the gait owns the legs, which is what it is
        // for, but the stance is where a load's lean lives and that has
        // to reach the arms. It is nought for anybody carrying nothing.
        Some(walked) => [
            hip(walked, leg),
            knee(walked, leg),
            shoulder(walked, leg) + stance.shoulder[leg],
            elbow(walked, leg) + stance.elbow[leg],
        ],
        // **Not nought.** Spec 0067: every joint at nought is where a
        // figure that read as a person while it walked becomes a
        // mannequin the moment it arrives, and most of anybody's day
        // out here is standing.
        None => [
            stance.hip[leg],
            stance.knee[leg],
            stance.shoulder[leg],
            stance.elbow[leg],
        ],
    }
}

/// How far an elbow bends.
pub const ELBOW_BENDS: f32 = 0.5;

/// Forwards, where a knee bends back, and while the leg on the same side is
/// planted, which is when that arm is the one coming through.
///
/// **The bend is the only thing in this figure that tells an arm from a
/// leg.** The two are the same pair of meshes at a different size, neither
/// hand nor foot is big enough to say it, and a figure whose elbows bend
/// like knees is walking two ways at once.
pub fn elbow(walked: f32, leg: usize) -> f32 {
    let t = cycle(walked, leg);

    if t < 1.0 {
        (t * std::f32::consts::PI).sin() * ELBOW_BENDS
    } else {
        0.0
    }
}

use std::f32::consts::{PI, TAU};

use glam::Vec3;

// --- somebody with somewhere to be, per spec 0067 ---------------------------

/// How fast somebody walks, in metres a second.
///
/// **Slower than you.** The guest runs at `crate::RUNS` and walks at
/// `crate::WALKS`, and a villager crossing a yard is doing neither: this is
/// an errand rather than a journey. Measured against the gait rather than
/// chosen, which is the trap `STEP` records: at 1.1 a stride is 1.27 seconds
/// and the feet read as walking rather than as a wind-up toy.
pub const PACE: f32 = 1.1;

/// How long somebody takes to turn on the spot, in seconds.
///
/// **Because arriving is where a figure stops being a person.** Without it a
/// villager walks up to the fire facing the way it came and is facing the
/// fire on the next frame, which is the one thing in a walk cycle that no
/// amount of leg work survives. The turn is eased at both ends and taken the
/// short way round.
pub const TURNS_IN: f32 = 0.7;

/// Something somebody carries from one stop to the next, per spec 0073.
///
/// **Two, and both of them named by an errand that already existed.** Spec
/// 0067's `Draw` is a bucket up a well and its `Lift` at the steading is an
/// armful off a woodpile, so what is in the hand at the end of either is
/// not a decision anybody has to make. What is in a wagon or a store is,
/// and those stops carry nothing until somebody says what is in them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Pail,
    Log,
    /// A sack of feed off the wagon, for the horses at the rail. Jake,
    /// 2026-11-14, asked what was in it. Spec 0079.
    Feed,
}

/// How big each one is, in metres: across and along.
pub const PAIL_WIDE: f32 = 0.23;
pub const PAIL_TALL: f32 = 0.25;
pub const LOG_WIDE: f32 = 0.11;
pub const LOG_LONG: f32 = 0.42;
pub const SACK_WIDE: f32 = 0.40;
pub const SACK_TALL: f32 = 0.38;

impl Load {
    /// How wide and how long one hangs, which the drawing scales by.
    pub fn size(self) -> (f32, f32) {
        match self {
            Load::Pail => (PAIL_WIDE, PAIL_TALL),
            Load::Log => (LOG_WIDE, LOG_LONG),
            Load::Feed => (SACK_WIDE, SACK_TALL),
        }
    }

    /// Whether one lies down when it is put down. Spec 0078.
    ///
    /// **A pail stands and a log lies.** Both hang plumb from a fist,
    /// because that is gravity on something held at one end, and the
    /// moment it is on the ground that stops being true of the log: a
    /// billet standing on end in a fire is a post.
    pub fn lies_flat(self) -> bool {
        match self {
            // a sack slumps where it is dropped and does not roll, so it
            // stands like the pail does
            Load::Pail | Load::Feed => false,
            Load::Log => true,
        }
    }

    /// How much of a body's business carrying one is, nought to one.
    /// Spec 0077.
    ///
    /// **A pail of water is heavy and a billet is not.** What this moves
    /// is the lean and the swing of the other arm, so one number for both
    /// would say a stick of firewood bends somebody sideways.
    pub fn how_heavy(self) -> f32 {
        match self {
            Load::Pail => 1.0,
            // a sack of feed is the heaviest thing anybody here carries
            Load::Feed => 1.15,
            Load::Log => 0.45,
        }
    }
}

/// A pail: straight-sided, a little wider at the rim than at the foot.
///
/// **Closed at both ends**, like everything else off this lathe. Open at the
/// top is two-sided or it is a tube you see the inside of the far wall of,
/// and a pail with water in it has no inside worth showing at this size.
///
/// Hung rather than stood, so it runs from -1 at the foot to nought at the
/// rim, which is the convention [`thigh_profile`] sets for anything that
/// hangs off a joint.
pub fn pail_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    let waist = if v < 0.08 {
        (v / 0.08) * 0.82
    } else if v > 0.92 {
        (1.0 - v) / 0.08
    } else {
        0.82 + (v - 0.08) / 0.84 * 0.18
    };

    ((v - 1.0) * PAIL_TALL, waist * PAIL_WIDE)
}

/// A sack: full and round at the foot, gathered at the neck. Spec 0079.
///
/// **In metres, like every other profile here**, which spec 0076 is about.
pub fn sack_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    // **Slumped rather than turned.** Full almost all the way up and
    // gathered hard at the throat in the last fifth: the first build
    // tapered evenly from the foot, which off a lathe is an urn, and a
    // sack of feed standing by a rail looked like a piece of pottery.
    let body = (1.0 - ((v - 0.25) / 0.95).powi(2) * 0.55).clamp(0.0, 1.0);
    let neck = if v > 0.78 {
        1.0 - ((v - 0.78) / 0.22).powf(1.6) * 0.78
    } else {
        1.0
    };
    let ends = if v < 0.06 { v / 0.06 } else { 1.0 };

    ((v - 1.0) * SACK_TALL, body * neck * ends * SACK_WIDE)
}

/// And a billet off a woodpile: a plain round log with its ends cut flat.
pub fn log_profile(v: f32) -> (f32, f32) {
    let v = v.clamp(0.0, 1.0);
    let waist = if v < 0.06 {
        v / 0.06
    } else if v > 0.94 {
        (1.0 - v) / 0.06
    } else {
        1.0
    };

    ((v - 1.0) * LOG_LONG, waist * LOG_WIDE)
}

/// One stop on a round: where to stand, which way to face while there, and
/// how long to stay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub at: Vec3,
    pub facing: f32,
    pub stays: f32,
    /// What they are there for, which is what their hands do while they
    /// stand. Spec 0067.
    pub doing: crate::gesture::Errand,
    /// Where a load given up here is put, if it is put anywhere. Spec
    /// 0078.
    ///
    /// **The thing the stop is at, not a reach in front of it.** A stop
    /// that works at something already faces it, and `people::facing` is
    /// the one account of which way round that goes, so the place the
    /// load lands is the same point that account is built from. Written
    /// out as a reach instead, a log would land between somebody and the
    /// fire they were putting it on.
    pub puts_at: Option<Vec3>,
    /// Where a load this stop leaves with is lifted off the ground, if it
    /// comes off the ground at all. Spec 0080.
    ///
    /// **Set with `carries`, which says what comes up.** A stop that takes
    /// something up arrives empty-handed and leaves holding it, and spec
    /// 0073's rule already says the second half of that: this says the
    /// load was lying on the ground beforehand rather than coming off a
    /// shelf, a wagon bed or a well rope, which is the difference between
    /// a stoop and a reach.
    pub takes_at: Option<Vec3>,
    /// How high the seat is, if this stop is one you sit at. Spec 0074.
    ///
    /// **The height and not a flag**, because a body has to be let down
    /// onto something and the bench is the one account of how far. Measured
    /// from the ground this stop stands on.
    pub sits: Option<f32>,
    /// What they are holding when they leave here, and so for the whole of
    /// the walk out and the stay at the other end. Spec 0073.
    ///
    /// **Said on the stop it comes from and not on the one it goes to**,
    /// because a load is picked up somewhere and the place it is put down
    /// is just wherever the round goes next. `None` on every stop is
    /// everybody empty-handed, which is what this building was until spec
    /// 0073.
    pub carries: Option<Load>,
}

/// Where somebody on a round is at a given moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doing {
    pub at: Vec3,
    pub facing: f32,
    /// How far they have walked in all, which is what the gait runs on, or
    /// `None` while they are standing still.
    pub walked: Option<f32>,
    /// What they are doing where they are standing, how long they have been
    /// at it, and how long they are staying. `None` while they are walking.
    pub stopped: Option<(crate::gesture::Errand, f32, f32)>,
    /// What is in their hand now. Spec 0073.
    pub holding: Option<Load>,
    /// How high the seat under them is, or `None` if they are on their
    /// feet. Spec 0074. Never set while they are walking.
    pub seated: Option<f32>,
    /// A load lying on the ground at their feet, and where it is lying.
    /// Spec 0078 for one they have just put down and spec 0080 for one
    /// they are about to take up.
    ///
    /// **Only while they are standing over it.** What happens to a load
    /// after somebody walks away from it is the fire's, or the floor's,
    /// and neither is a thing a round knows: a load that stayed would be
    /// a pile growing for ever off a list that has no memory. The same
    /// bound is why a load waiting to be taken up is not lying there all
    /// round the loop.
    pub left: Option<(Load, Vec3)>,
}

/// How much room two people need between them before they are one person.
///
/// Shoulders are [`ARMS_APART`] either side of the middle, so two bodies
/// touch at about half a metre. A little over that, so they pass rather
/// than brush.
///
/// **And a person is as wide as what they are wearing.** Jake,
/// 2026-12-27, on a clip: *the people can walk into and through each
/// other.* They were never closer than this, which is the whole of
/// what [`apart`] promises, and they still came out as one person:
/// 0.62 is two bare shoulders, and the steading wears a mantle 0.81
/// across at the crest of a fold on the stoutest build. Two of those
/// at 0.62 overlap by nineteen centimetres, and being the same cloth
/// at the same angle they read as one garment with two heads.
///
/// So it is the widest thing anybody here wears, and a hand's breadth
/// over it. `nobody_wears_anybody_else` measures that over every build
/// rather than taking this on trust, which is what the paragraph above
/// did for the year the shoulders changed four times.
///
/// **0.93 since spec 0392**, where the mantle became a cloak to the
/// thigh and had to clear the arm further down than a mantle ever
/// reached: 0.838 at the crest on the stoutest build, and the hand's
/// breadth over it is the same hand's breadth.
pub const ROOM: f32 = 0.93;

/// Nobody standing inside anybody else.
///
/// **Spec 0067 put this out of scope and the arithmetic took it back.** The
/// rounds in one place run on their own lengths, 23 to 106 seconds in the
/// village, and no two of those divide. So every phase relationship between
/// two rounds comes round eventually, and any two paths that cross in space
/// cross in time sooner or later: measured, the closest two villagers ever
/// get is three centimetres, which is one person wearing another.
///
/// The two ways out that need no one to notice anybody else both fail. One
/// clock for the whole village makes the phases fixed and the offsets a
/// one-off choice, and it means padding a round of 23 seconds out to 106,
/// which is somebody standing at a wagon for forty-seven seconds in a
/// building whose day is twenty. Paths that never cross is not a village: a
/// street is a thing people cross.
///
/// So they are moved apart, which is what people do. One symmetric pass per
/// pair closer than [`ROOM`], twice over so a knot of three settles, and
/// each one pushed half the shortfall. It is not steering and nobody looks
/// where they are going: it is the smallest thing that is never wrong.
///
/// **Still a pure function of the time**, because every position handed in
/// is one, which is what keeps a picture test able to pin a second.
pub fn apart(here: &mut [Vec3]) {
    for _ in 0..2 {
        for a in 0..here.len() {
            for b in (a + 1)..here.len() {
                let way = here[b] - here[a];
                let gap = way.length();

                if gap >= ROOM {
                    continue;
                }

                // two in the same spot have no line between them, and
                // normalising nothing is nothing, which would leave them
                // there for ever
                let push = if gap > 1e-4 { way / gap } else { Vec3::X };
                let half = (ROOM - gap) * 0.5;

                here[a] -= push * half;
                here[b] += push * half;
            }
        }
    }
}

/// Which way somebody standing at `at` faces to be looking at `thing`.
///
/// **The one place this is worked out.** A facing of `f` sends a body's own
/// forward to `(sin f, 0, -cos f)`, which is a sign that is easy to write
/// backwards and impossible to see wrong in a number: three of the
/// steading's stops were written by hand with the sign the other way, so
/// three people walked across a yard to a woodpile, a store and a gable and
/// stood with their backs to them. Nobody had to be told the convention to
/// get it wrong, only to write it out.
///
/// Spec 0067 wants a figure that is going somewhere. Arriving and then
/// looking at it is the half that cannot be a constant.
pub fn facing(at: Vec3, thing: Vec3) -> f32 {
    let look = thing - at;

    look.x.atan2(-look.z)
}

/// Which way `from` has to turn to be facing `to`, the short way round.
///
/// **Its own function because the long way round is the obvious bug.** A
/// figure at 3.0 radians asked to face -3.0 turns through nearly a whole
/// circle rather than through the 0.28 that is actually between them.
pub fn shortest_turn(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

/// Where somebody is, somewhere in a round that loops for ever. Spec 0067.
///
/// **Arithmetic and not a simulation**, like the strikes, the koi and the
/// moon. Nothing here is stepped forward and nothing is remembered: hand it
/// the round and the clock and it says where that body is. What it buys is
/// that a frame can be drawn at any `since` at all, which is what every
/// picture in this repo does.
///
/// **A round begins standing.** `walked` runs on across the whole round so
/// the gait never jumps mid-stride, and it starts again at nought when the
/// round comes round. That is only invisible because the first thing on a
/// round is a stop, where the legs are still anyway, and a round that opened
/// with a walk would snap there once a loop.
///
/// An empty round leaves them at the origin, which is a round nobody wrote
/// rather than a place.
/// How far ahead of their own middle a walking body's foot reaches.
///
/// **Because the ground has to know a step is coming.** Spec 0407.
/// Half a stride plus the toe past the ankle, which is where the
/// leading boot touches down: measured over the whole gait and the
/// tallest builds at 0.574, at
/// `tests::no_foot_reaches_further_than_reaches_ahead`.
pub const REACHES_AHEAD: f32 = 0.58;

/// How far behind their own middle a walking body's trailing boot
/// reaches, which is what a seat has to stand off by.
///
/// **The same as [`REACHES_AHEAD`] and written twice on purpose.**
/// They agree because the gait is symmetric and for no other reason:
/// one is what the ground has to know before a body is over it and
/// the other is what a bench has to be clear of behind one. Written
/// once, a change to either would move the other without a word.
pub const REACHES_BEHIND: f32 = 0.58;

/// How far in front of a seat you stand before you sit on it.
///
/// **Because a seat is two places and was written as one.** Spec
/// 0407. [`Stop::sits`] puts the body's middle `SITS_BACK` behind the
/// bench's near face, which is where you sit and is inside the plank
/// by the width of a thigh: standing there, a leg is 111 millimetres
/// into it, and walking in, the gait swings one 148. Jake,
/// 2026-12-31: *as a baseline surfaces should be physically
/// impenetrable to figures.*
///
/// It is the trailing boot's own reach plus how far in from the face
/// the perch is, rather than the shortest number the steading's
/// benches happen to accept, which is 0.455 and is an accident of
/// where the gait is when the walk ends. In front, along the stop's
/// own facing, because a body sits with its back to the bench.
pub const SITS_FROM: f32 = REACHES_BEHIND + SITS_BACK;

/// Where somebody stands to reach a stop, which is the stop itself
/// unless it is one they sit at.
fn stood_at(stop: &Stop) -> Vec3 {
    match stop.sits {
        Some(_) => stop.at + glam::vec3(stop.facing.sin(), 0.0, -stop.facing.cos()) * SITS_FROM,
        None => stop.at,
    }
}

pub fn doing(round: &[Stop], since: f32) -> Doing {
    let Some(first) = round.first() else {
        return Doing {
            at: Vec3::ZERO,
            facing: 0.0,
            walked: None,
            stopped: None,
            holding: None,
            seated: None,
            left: None,
        };
    };

    // each stop, then the walk from it to the next
    let legs: Vec<(f32, f32)> = round
        .iter()
        .enumerate()
        .map(|(n, stop)| {
            let next = round[(n + 1) % round.len()];

            (stop.stays, stood_at(stop).distance(stood_at(&next)) / PACE)
        })
        .collect();
    let whole: f32 = legs.iter().map(|(a, b)| a + b).sum();

    if whole <= 0.0 {
        return Doing {
            at: first.at,
            facing: first.facing,
            walked: None,
            stopped: Some((first.doing, 0.0, first.stays)),
            holding: None,
            seated: first.sits,
            left: None,
        };
    }

    // **What is in the hand is what the last real stop said.**
    // Standing at a stop, that is the one before it, so they arrive with
    // whatever they were sent for and stand there holding it. Walking,
    // it is the stop they have just stepped off, so a pail picked up at
    // a well is in the hand for the whole walk and the whole stay at the
    // other end, and gone the moment they leave that.
    //
    // **And a corner is not a stop.** A stop stayed nought is a bend in a
    // leg, which is what every one of them in this building is written as
    // and what `clip`'s own route calls them. Read without this, the
    // village's pail was picked up at the well and put down again two
    // metres later at the corner that aims the walk across the street,
    // which `tests::the_pail_leaves_the_well_and_comes_back_empty` found.
    let held_from = |mut n: usize| {
        for _ in 0..round.len() {
            if round[n].stays > 0.0 {
                break;
            }

            n = (n + round.len() - 1) % round.len();
        }

        round[n].carries
    };
    let left_behind = |n: usize| held_from((n + round.len() - 1) % round.len());

    let mut left = since.rem_euclid(whole);
    let mut walked = 0.0;

    for (n, (stays, takes)) in legs.iter().copied().enumerate() {
        let stop = round[n];
        let next = round[(n + 1) % round.len()];
        let (from, to) = (stood_at(&stop), stood_at(&next));
        let way = to - from;
        let goes = if way.length_squared() > 1e-8 {
            way.x.atan2(-way.z)
        } else {
            stop.facing
        };

        if left < stays {
            // **Standing, and turning at both ends of it.** The way in is
            // whichever way they came, which is the leg before this one, and
            // the way out is the one they are about to take.
            let before = round[(n + round.len() - 1) % round.len()];
            let came = next_way(stood_at(&before), from, stop.facing);
            // **And not at a stop you are sitting at.** Spec 0405. You
            // turn with your feet, and a seated body's feet are out in
            // front of it: on the steading's bench the turn in and the
            // turn out swung the whole figure eighty degrees about its
            // own middle, which sweeps both shins through the plank it
            // is sitting on. Measured at 256 millimetres in. Jake,
            // 2026-12-31: *the legs go through the bench while
            // sitting.* A body on a bench faces the way the bench
            // does, for the whole of the stay.
            let turns = stop.sits.is_none() && stays > TURNS_IN * 2.0;
            let facing = if turns && left < TURNS_IN {
                turned(came, stop.facing, left / TURNS_IN)
            } else if turns && left > stays - TURNS_IN {
                turned(stop.facing, goes, (left - (stays - TURNS_IN)) / TURNS_IN)
            } else {
                stop.facing
            };

            // **The hand opens partway through the stay, not at the
            // moment they walk off.** Spec 0078. A load given up here is
            // one they arrived with and will not leave with, so there is a
            // moment in between when it stops being in the hand and starts
            // lying where they put it. The errand says when, because the
            // errand is the motion that does it.
            let carried = left_behind(n);
            let leaving = held_from(n);
            let given_up = carried.is_some() && leaving.is_none();
            let let_go = crate::gesture::lets_go_at(stop.doing)
                .map(|when| given_up && left >= when)
                .unwrap_or(false);

            // **And it closes partway through the other way round.** Spec
            // 0080. A stop that arrives empty and leaves holding something
            // off the ground has the same moment in the middle of it, with
            // the load lying there up to it and in the hand after.
            let taken_up = match (carried, leaving, stop.takes_at) {
                (None, Some(load), Some(where_)) => Some((load, where_)),
                _ => None,
            };
            let (holding, put) = match taken_up {
                // an errand that never reaches the ground takes nothing
                // off it, which `tests::every_stop_that_takes_something_up_bends_for_it`
                // is what stops a round saying so
                Some((load, where_)) => match crate::gesture::picks_up_at(stop.doing) {
                    Some(when) if left >= when => (Some(load), None),
                    Some(_) => (None, Some((load, where_))),
                    None => (None, None),
                },
                None => match (let_go, stop.puts_at, carried) {
                    (true, Some(where_), Some(load)) => (None, Some((load, where_))),
                    _ => (carried, None),
                },
            };

            return Doing {
                // **And a seat is somewhere you sit down onto.** Spec
                // 0407: the walk ends in front of the bench and the
                // body slides back onto it over the same ramp
                // `gesture::sitting` settles its fidget in on, so the
                // pose and the place arrive together.
                at: match stop.sits {
                    Some(_) => from.lerp(stop.at, crate::gesture::sat_by(left, stays)),
                    None => stop.at,
                },
                facing,
                walked: None,
                stopped: Some((stop.doing, left, stays)),
                holding,
                seated: stop.sits,
                left: put,
            };
        }

        left -= stays;

        if left < takes {
            let share = if takes > 0.0 { left / takes } else { 0.0 };

            return Doing {
                at: from + way * share,
                facing: goes,
                walked: Some(walked + way.length() * share),
                stopped: None,
                holding: held_from(n),
                seated: None,
                left: None,
            };
        }

        left -= takes;
        walked += way.length();
    }

    Doing {
        at: first.at,
        facing: first.facing,
        walked: None,
        stopped: Some((first.doing, 0.0, first.stays)),
        holding: left_behind(0),
        seated: first.sits,
        left: None,
    }
}

/// Which way a walk from `from` to `to` points, or `spare` if it is no walk
/// at all.
fn next_way(from: Vec3, to: Vec3, spare: f32) -> f32 {
    let way = to - from;

    if way.length_squared() > 1e-8 {
        way.x.atan2(-way.z)
    } else {
        spare
    }
}

/// An eased turn from one facing to another, the short way round.
fn turned(from: f32, to: f32, share: f32) -> f32 {
    let t = share.clamp(0.0, 1.0);

    from + shortest_turn(from, to) * (t * t * (3.0 - 2.0 * t))
}

/// Every point on a body's own surface worth asking a wall about, in
/// the body's own frame: `x` across to leg 0's side, `y` up from the
/// ground it stands on, `z` behind it.
///
/// **Because the rule is about the whole figure and not about feet.**
/// Jake, 2026-12-31: *no part of any figure should ever cross a
/// surface like that, flat rule. not just this clip. i can see a
/// future where there's a reason so never say never but as a baseline
/// surfaces should be physically impenetrable to figures.* Spec 0407.
/// Every fault of this kind so far has been found by him walking into
/// the room it was in, one at a time, and each fix held one body
/// against one box.
///
/// It is the second opinion and not the draw: the chain is walked
/// here from the joint angles the stance gives, the way
/// [`a_seated_body_is_on_the_bench_and_not_in_it`] already did, so a
/// draw that hangs a limb somewhere else is a disagreement rather
/// than a shared mistake.
///
/// What is left out, and knowingly: the cloak, whose own clearance
/// has its specs, and the head, which is a body's height off the
/// ground and has nothing but air round it anywhere a round goes.
#[cfg(test)]
pub fn skin(
    build: &Build,
    pose: &crate::gesture::Stance,
    walked: Option<f32>,
    rise: f32,
) -> Vec<(glam::Vec3, &'static str)> {
    let mut out = Vec::new();
    let lean = |at: glam::Vec3| {
        let hips = LEG_TALL * build.tall + rise;

        match at.y <= hips {
            true => at,
            // the draw folds everything over the hips about the
            // body's own right, which in this frame is +x
            false => {
                let (over, c, s) = (at.y - hips, pose.lean.cos(), pose.lean.sin());

                glam::vec3(at.x, hips + over * c, at.z + over * s)
            }
        }
    };

    out.push((
        lean(glam::vec3(0.0, TORSO_FROM * build.tall + rise, 0.0)),
        "the torso",
    ));

    for leg in 0..2 {
        let side = match leg {
            0 => 1.0,
            _ => -1.0,
        };
        let [hip, knee, shoulder, elbow] = joints(pose, walked, leg);
        let hip_at = glam::vec3(
            LEGS_APART * side * build.wide,
            LEG_TALL * build.tall + rise,
            0.0,
        );
        let bone = |angle: f32| glam::vec3(0.0, -angle.cos(), -angle.sin());
        let aside = |angle: f32| glam::vec3(0.0, -angle.sin(), angle.cos());
        let (thigh, shin) = (hip, hip - knee);
        let knee_at = hip_at + bone(thigh) * (THIGH_TALL * build.tall);
        let ankle = knee_at + bone(shin) * (SHIN_TALL * build.tall);

        for (joint, angle, long, profile) in [
            (
                hip_at,
                thigh,
                THIGH_TALL,
                &thigh_profile as &dyn Fn(f32) -> (f32, f32),
            ),
            (knee_at, shin, SHIN_TALL, &shin_profile),
        ] {
            for k in 0..=12 {
                let f = k as f32 / 12.0;
                let round = profile(1.0 - f).1 * 0.5 * build.wide;
                let on = joint + bone(angle) * (f * long * build.tall);

                for m in 0..2 {
                    out.push((
                        on + aside(angle) * (round * (1.0 - 2.0 * m as f32)),
                        "a leg",
                    ));
                }
            }
        }

        // the ankle the shin closes into, per spec 0409
        let knuckle = ankle_ball(build);

        for k in 0..=10 {
            for j in 0..=10 {
                let (down, about) = (
                    (k as f32 / 10.0 - 0.5) * std::f32::consts::PI,
                    j as f32 / 10.0 * std::f32::consts::TAU,
                );

                out.push((
                    ankle
                        + glam::vec3(
                            knuckle.x * down.cos() * about.cos(),
                            knuckle.y * (1.0 + down.sin()),
                            knuckle.z * down.cos() * about.sin(),
                        ),
                    "an ankle",
                ));
            }
        }

        for k in 0..=8 {
            for j in 0..=8 {
                let on = foot_point(j as f32 / 8.0, k as f32 / 8.0);

                out.push((
                    ankle + glam::vec3(on.x * build.wide, on.y * build.tall, on.z * build.wide),
                    "a foot",
                ));
            }
        }

        for k in 0..=12 {
            let f = k as f32 / 12.0;

            for (at, round) in [
                arm_down(build, shoulder, elbow, side, f),
                hand_down(build, shoulder, elbow, side, f),
            ] {
                for m in 0..2 {
                    let off = glam::vec3(0.0, -round, 0.0) * (1.0 - 2.0 * m as f32);

                    out.push((lean(at + glam::vec3(0.0, rise, 0.0) + off), "an arm"));
                }
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {

    /// A head is not round.
    ///
    /// **Which the lathe cannot say by itself.** It gives a circular
    /// section, so one number was answering both how wide a head is and
    /// how deep it is. Against 0.23 from the chin to the crown, a head is
    /// 0.66 of that across and 0.85 through, and it was 0.85 both ways.
    #[test]
    fn a_head_is_not_round() {
        let across = super::head_profile(0.5).1;
        let through = across * super::HEAD_DEEP;

        assert!(
            (across / super::HEAD_TALL - 0.66).abs() < 0.03,
            "a head {:.4} tall is {:.4} across, which is {:.2} of it",
            super::HEAD_TALL,
            across,
            across / super::HEAD_TALL
        );
        assert!(
            (through / super::HEAD_TALL - 0.85).abs() < 0.03,
            "and {:.4} through, which is {:.2} of it",
            through,
            through / super::HEAD_TALL
        );
    }

    /// And the eyes stand proud of the cheek they are set in, rather than
    /// of the middle of the face.
    ///
    /// **Which is the whole of what `face_at` is for.** The constant this
    /// replaces cleared the deepest point of the skull, and was therefore
    /// a centimetre off the cheek the eyes actually sit on: the pupils are
    /// 0.42 of the face apart and the section has curved a long way back
    /// by then. A head with its eyes glued on.
    #[test]
    fn the_eyes_sit_proud_of_the_cheek_they_are_set_in() {
        let (near, far) = (
            super::EYE_APART - super::EYE_WIDE * 0.5,
            super::EYE_APART + super::EYE_WIDE * 0.5,
        );
        let (middle, _) = super::laid_across(super::EYE_UP, near, far);
        let front = middle + super::EYE_DEEP * 0.5;
        let cheek = super::face_at(super::EYE_UP, super::EYE_APART);

        assert!(
            front > cheek && front - cheek < 0.006,
            "an eye's front is {:.4} and the cheek under it {:.4}",
            front,
            cheek
        );
    }

    /// And they sit where a face has them.
    #[test]
    fn the_pupils_sit_where_a_face_has_them() {
        let across = super::head_profile(super::EYE_UP).1;
        let apart = super::EYE_APART * 2.0;

        assert!(
            (apart / across - 0.42).abs() < 0.03,
            "{:.4} between the pupils of a face {:.4} across is {:.2} of it",
            apart,
            across,
            apart / across
        );
    }

    /// The collar dresses the bottom of the neck and not all of it.
    /// Spec 0076: the belt sits where the body already has a waist.
    ///
    /// **A band put anywhere else is a costume.** The torso is
    /// narrowest at 0.42 and a belt there is what gathers a tunic; the
    /// two drawn higher and lower than that were a bandeau and a hip
    /// belt, neither of which is what anybody in this building wears.
    #[test]
    fn the_belt_is_where_the_waist_is() {
        let mut thinnest = (0.0, f32::MAX);

        // over the garment and not over the whole lathe: the top
        // tenth shuts to the neck and is narrower than any waist
        for n in 0..=80 {
            let v = HEM_AT + n as f32 / 80.0 * (0.85 - HEM_AT);
            let wide = torso_profile(v).1;

            if wide < thinnest.1 {
                thinnest = (v, wide);
            }
        }

        assert!(
            (BELT_AT - thinnest.0).abs() < 0.07,
            "the belt is at {:.2} and the waist is at {:.2}, which is {:.2} of a \
             torso apart",
            BELT_AT,
            thinnest.0,
            (BELT_AT - thinnest.0).abs()
        );
    }

    /// Spec 0076: every band stands clear of the cloth it is on.
    ///
    /// **Two exposed faces in one plane is this building's oldest
    /// fault**, found eight times, and a band drawn at exactly the
    /// width of what it sits on is that fault by construction. It is
    /// invisible while the band is the same colour as the cloth, which
    /// is how the collar carried it for six weeks, so the test is
    /// arithmetic rather than a picture.
    #[test]
    fn every_band_stands_clear_of_the_cloth() {
        // the cuff's cloth is the forearm rather than the torso, and
        // a sleeve is thin enough that the same band is a bigger share
        // of it
        for (what, proud, most) in [
            ("the belt", BELT_PROUD, 1.15),
            ("the hem", HEM_PROUD, 1.15),
            ("the cuff", CUFF_PROUD, 1.35),
        ] {
            assert!(
                proud > 1.01,
                "{} stands {:.3} of its cloth's own width, which is in it",
                what,
                proud
            );
            // and not so proud it is a tyre: a hand's thickness over a
            // 0.17 waist is about a tenth
            assert!(
                proud < most,
                "{} stands {:.3} off the body, which is a ring round it",
                what,
                proud
            );
        }
    }

    /// Spec 0076: the cuff is on the forearm, short of the hand.
    /// Spec 0076: cloth over a shoulder falls away from the body.
    ///
    /// **Because for six weeks it did the opposite.** The cloak was
    /// 0.68 across at the throat, where the neck is 0.116, and narrowed
    /// to 0.47 at the hem: an inverted funnel, which is a lampshade
    /// worn on the shoulders and is what Jake was looking at when he
    /// said these people looked unnatural.
    #[test]
    fn the_cloak_hangs_wider_as_it_falls() {
        let (throat, hem) = (cloak_profile(1.0).1, cloak_profile(0.0).1);

        assert!(
            hem > throat * 2.0,
            "a cloak {:.3} at the throat and {:.3} at the hem barely flares",
            throat,
            hem
        );

        // and all the way down, so there is no waist in it
        let mut last = throat;

        for n in (0..=40).rev() {
            let wide = cloak_profile(n as f32 / 40.0).1;

            assert!(
                wide >= last - 1e-5,
                "the cloth narrows from {:.4} to {:.4} on its way down",
                last,
                wide
            );
            last = wide;
        }

        // **And below the shoulder it hangs rather than flares.** This
        // is the umbrella: a canopy goes out hardest at the top and
        // ends almost level, standing in the air. Cloth clears the
        // shoulder and then falls within a few degrees of plumb, so
        // from the arm down the half-width may gain a hand's breadth
        // over the whole fall and no more.
        let over = ARM_FROM;
        let shoulder = cloak_profile(cloak_up(CLOAK_FROM - over)).1;
        let falls = CLOAK_FROM - CLOAK_TALL;
        let off_plumb = ((hem - shoulder) * 0.5).atan2(over - falls).to_degrees();

        assert!(
            off_plumb < 12.0,
            "the cloth falls {:.1} degrees off plumb from the shoulder, \
             going {:.3} to {:.3} over {:.3}",
            off_plumb,
            shoulder,
            hem,
            over - falls
        );
    }

    /// Spec 0076: and it is over the shoulders, not between them.
    ///
    /// **Over every build and not the average one.** The cloak takes
    /// `girth` and the arms take `wide`, and `STOUTER` is what sets
    /// those two apart, so a slight person with a broad chest and a
    /// stout one with narrow shoulders are different questions. The
    /// straight cone this replaced reached 0.38 at the shoulder joint
    /// against arms spanning 0.50, so they came out through the top of
    /// it on every build there is.
    /// Spec 0076: and it is shut round the neck.
    ///
    /// **Because a lathe has a hole in the top of it.** This is the
    /// fault the whole spec is named for, one garment out: the throat
    /// stood 0.30 across over a neck of 0.116, so from anywhere above
    /// the shoulder line you looked down into the cloak and saw the lit
    /// inside of its own far wall, which came out as a pale horseshoe
    /// standing round the neck. The cloth gathers onto the neck
    /// instead, and the swell that has to clear the shoulders starts
    /// from there.
    #[test]
    fn the_cloak_gathers_at_the_throat() {
        for seed in 0..400 {
            let build = built(seed);
            let throat = cloak_profile(1.0).1 * build.girth;
            let neck = NECK_WIDE * build.wide;

            assert!(
                throat > neck,
                "build {} wears a throat {:.4} across on a neck of {:.4}",
                seed,
                throat,
                neck
            );
            assert!(
                throat < neck * 1.75,
                "build {} wears a throat {:.4} across on a neck of {:.4}, \
                 which is a hole you can see down",
                seed,
                throat,
                neck
            );
        }
    }

    /// **At every height the cloth hangs over, and not one.** This
    /// used to ask the cloth at the shoulder line to clear the arm at
    /// its thickest, which is ten centimetres lower, and it was the
    /// widest thing in the garment: the mantle paid for a bulge that
    /// sits under a part of the cloth nine centimetres wider than the
    /// part being measured. Jake, 2026-12-27: *nobody wears a top
    /// that is nearly twice the width of their own shoulders.* A test
    /// written to the worst case anywhere is a garment cut to it.
    #[test]
    fn the_cloak_covers_the_shoulders() {
        for seed in 0..400 {
            let build = built(seed);

            for n in 0..=20 {
                let f = n as f32 / 20.0;
                let (out, _, round, y) = arm_at(f, &build);
                let v = cloak_up(CLOAK_FROM - y / build.tall);

                // past the hem there is no cloth to be under
                if !(0.0..=1.0).contains(&v) {
                    continue;
                }

                // the trough of a fold and not the crest, since an arm
                // showing through the narrow part of the cloth is an
                // arm showing through
                let dip = (0..180)
                    .map(|m| cloak_fold(m as f32 * 0.0349, v))
                    .fold(f32::MAX, f32::min);
                let cloth = cloak_profile(v).1 * 0.5 * dip * build.girth;

                // a twentieth clear and not a hair, because this is a
                // number on a boundary otherwise and a number on a
                // boundary passes and fails as anything near it moves
                // The wind does not come into this, per spec 0393: it
                // only ever lifts the cloth away from the body, which
                // `the_wind_never_presses_the_cloth_onto_the_body` is
                // what holds.
                assert!(
                    cloth > (out + round) * 1.05,
                    "build {} reaches {:.4} out at {:.2} down the arm, under \
                     {:.4} of cloth",
                    seed,
                    out + round,
                    f,
                    cloth
                );
            }
        }
    }

    /// Spec 0392: the front stands open on the body all the way down.
    ///
    /// **Which is the job the hem used to do.** Spec 0076 stopped the
    /// cloth above the belt so that the figure under it was still a
    /// figure, and `the_cloak_leaves_the_belt_showing` held it there.
    /// Jake wants it to the thigh: *even my real life peacoat goes
    /// halfway past my thighs.* So what keeps the body readable is the
    /// way in, which spec 0387 already called the thing that makes a
    /// shell a garment, and the hem is free to go where he wants it.
    #[test]
    fn the_cloak_stands_open_on_the_body_it_covers() {
        let belt = TORSO_FROM + TORSO_TALL * BELT_AT;
        let down = CLOAK_FROM - belt;

        assert!(
            down < CLOAK_TALL,
            "the cloak is {:.3} long and the belt is {:.3} below its throat, \
             so there is nothing here to be open over",
            CLOAK_TALL,
            down
        );

        let v = cloak_up(down);
        let open = cloak_cloth(CLOAK_AHEAD + cloak_gap(v), v, 1.0).distance(cloak_cloth(
            CLOAK_AHEAD - cloak_gap(v),
            v,
            1.0,
        ));
        let body = torso_profile(BELT_AT).1;

        assert!(
            open > body * 0.8,
            "at the belt the cloth stands {:.3} apart over a body {:.3} across",
            open,
            body
        );
    }

    /// Spec 0076: and the hem is not a level ring.
    ///
    /// **Because that is what an umbrella has.** Jake, 2026-12-27:
    /// *they look like they're wearing umbrellas.* The folds scalloped
    /// the outline seen from the side, and the bottom of it was still
    /// a flat ring standing out in the air, which is a canopy's edge
    /// and not a hem's. The crests carry more cloth, so they hang
    /// lower.
    #[test]
    fn the_hem_is_not_a_level_ring() {
        let (mut least, mut most) = (f32::MAX, f32::MIN);

        for n in 0..CLOAK_SIDES {
            let low = cloak_point(n as f32 / CLOAK_SIDES as f32, 0.0).y;

            least = least.min(low);
            most = most.max(low);
        }

        assert!(
            most - least > 0.015,
            "the hem goes round between {:.4} and {:.4}, which is level",
            least,
            most
        );
        // and the throat does not, since it is gathered onto the neck
        let (mut high, mut low) = (f32::MIN, f32::MAX);

        for n in 0..CLOAK_SIDES {
            let up = cloak_point(n as f32 / CLOAK_SIDES as f32, 1.0).y;

            high = high.max(up);
            low = low.min(up);
        }

        assert!(
            high - low < 1e-5,
            "the throat goes round between {:.4} and {:.4}",
            low,
            high
        );
    }

    /// Spec 0076: and it is open down the front.
    ///
    /// **Which is the whole of what makes it a garment.** Three
    /// builds of a closed shell came back stiff, an umbrella and
    /// barely a top someone would wear, and the thing they shared is
    /// that a surface of revolution has no way in and no way out.
    /// Cloth reads as clothing at its edges.
    /// Spec 0387: the coat is open down the front, so there is a way in.
    ///
    /// **Both ends, because they fail differently.** A coat that is as
    /// open at the hem as it is at the throat is a dressing gown and
    /// takes the skirt's silhouette with it; one shut at the throat is
    /// the closed shell this was about. And nothing anywhere closes to
    /// exactly nothing, which is two cut faces in one plane.
    #[test]
    fn the_coat_is_open_down_the_front() {
        let edge = |v: f32, hand: f32| coat_cloth(COAT_AHEAD + hand * coat_gap(v), v, 1.0);
        let across = |v: f32| edge(v, 1.0).distance(edge(v, -1.0));
        let (throat, hem) = (across(COLLAR_AT), across(HEM_AT));

        assert!(
            throat > 0.12,
            "a front edge to edge of {:.3} at the collar is a slot and not an opening",
            throat
        );
        assert!(
            throat < torso_profile(COLLAR_AT).1,
            "a front open {:.3} of a chest {:.3} across is two scarves",
            throat,
            torso_profile(COLLAR_AT).1
        );
        assert!(
            hem < 0.02 && hem > 0.0,
            "the hem stands {:.4} open, which is a dressing gown or two faces in one plane",
            hem
        );
        assert!(
            throat > hem * 6.0,
            "a coat opening {:.3} at the throat against {:.3} at the hem is not a V",
            throat,
            hem
        );

        // and the opening widens the whole way up, rather than flaring
        // somewhere and coming back. Asked of the width and not of the
        // angle, which the section's own squareness is in: the angle
        // may have to grow where the coat narrows to hold one width.
        let mut last = 0.0;

        for n in 0..=200 {
            let v = n as f32 / 200.0;
            let apart = coat_apart(v);

            assert!(
                apart >= last - 1e-5,
                "the front is {:.4} open at {:.2} and {:.4} lower down",
                apart,
                v,
                last
            );

            last = apart;
        }
    }

    /// Spec 0387: and the loop closes, so the cloth has two sides.
    ///
    /// `the_cloth_has_two_sides` is this argument for the cloak and the
    /// reason is written out there: a sheet with no thickness is one
    /// you see straight through, and its hem is a line rather than a
    /// cut.
    #[test]
    fn the_coats_cloth_has_two_sides_and_closes() {
        for n in 1..=9 {
            let v = n as f32 / 10.0;
            let (ends, starts) = (torso_point(1.0, v), torso_point(0.0, v));

            assert!(
                ends.distance(starts) < 1e-4,
                "at {:.1} the coat's loop ends {:.4} from where it started",
                v,
                ends.distance(starts)
            );

            // **Across the section and not through the point.** The
            // thickness is taken off the half-width before the depth
            // squash, so it is a distance in the plane of the section
            // and the height along the body is no part of it.
            let round = COAT_AHEAD + std::f32::consts::PI;
            let flat = |side| {
                let at = coat_cloth(round, v, side);

                glam::vec2(at.x, at.z).length()
            };
            let thick = (flat(1.0) - flat(-1.0)).abs();

            assert!(
                thick > COAT_CLOTH * 0.5,
                "at {:.1} the face and the lining are {:.5} apart on cloth {:.3} thick",
                v,
                thick,
                COAT_CLOTH
            );

            // and the cut between the two is swept rather than
            // jumped, or the front edge is a line with no surface on
            // it however thick the cloth is. A `u` halfway across the
            // cut stands halfway through the cloth.
            let (_, side) = coat_round(0.5 - COAT_CUT * 0.5, v);

            assert!(
                side.abs() < 0.6,
                "at {:.1} the middle of a cut edge reads {:.2} of the way out, so the \
                 edge is jumped and not crossed",
                v,
                side
            );
        }
    }

    /// Spec 0387: the two garments on one body open the same way.
    ///
    /// **Named twice on purpose and held together here.** A coat and a
    /// cloak are two garments that happen to agree about which way is
    /// forward, which is the case this building writes down rather than
    /// sharing a constant: see the note on `COAT_AHEAD`. What it would
    /// mean to get wrong is an einherjar whose cloak opens at the front
    /// and whose tunic opens at the shoulder blade.
    #[test]
    fn the_coat_and_the_cloak_open_the_same_way() {
        assert!(
            (COAT_AHEAD - CLOAK_AHEAD).abs() < 1e-6,
            "the coat's front is at {:.4} and the cloak's at {:.4}",
            COAT_AHEAD,
            CLOAK_AHEAD
        );
    }

    /// Spec 0387: the shirt fills the opening and never comes through it.
    ///
    /// **Asked of the surface and not of the two widths.** The coat's
    /// section is squared and squashed front to back and the shirt is a
    /// plain lathe, so narrower across is not narrower everywhere: the
    /// place they would meet is the front, where the coat gives its
    /// depth away and the shirt does not.
    #[test]
    fn the_shirt_stays_inside_the_coat() {
        for n in 0..=40 {
            let v = n as f32 / 40.0;
            let (along, wide) = shirt_profile(v);
            // where that height is on the coat, which the shirt's own
            // profile is read off
            let up = SHIRT_FROM + (1.0 - SHIRT_FROM) * v;

            for turn in 0..32 {
                let round = turn as f32 / 32.0 * std::f32::consts::TAU;
                // `cornered`'s own order, which is cosine across and
                // sine through: a lathe read the other way round is
                // a shirt turned a quarter turn inside its coat.
                let (through, across) = round.sin_cos();
                // the lathe's own section, squashed the way the drawing
                // squashes it
                let shirt = glam::vec3(
                    across * wide * 0.5,
                    along,
                    through * wide * 0.5 * TORSO_DEEP,
                );
                let coat = coat_cloth(round, up, -1.0);

                assert!(
                    shirt.x.abs() <= coat.x.abs() + 1e-4 && shirt.z.abs() <= coat.z.abs() + 1e-4,
                    "at {:.2} up and {:.2} round, the shirt is at ({:.4}, {:.4}) and the \
                     coat's lining at ({:.4}, {:.4})",
                    up,
                    round,
                    shirt.x,
                    shirt.z,
                    coat.x,
                    coat.z
                );
            }
        }
    }

    /// Spec 0387: and it starts above the belt, so the V has cloth
    /// behind it the whole way down.
    #[test]
    fn the_shirt_reaches_above_the_belt_and_under_it() {
        // **Read off the profile and not off the two constants.**
        // The shirt's foot is where its own mesh starts, and asking
        // the numbers that go into it is a claim about arithmetic
        // rather than about the garment.
        let foot = shirt_profile(0.0).0;
        let belt = TORSO_TALL * BELT_AT;

        assert!(
            foot < belt,
            "a shirt whose foot is {:.3} up hangs under the belt at {:.3}, so the bottom \
             of the V shows the trousers",
            foot,
            belt
        );
        // and no further down than that: a thigh at full stride stands
        // outside a plain lathe, which is why the coat's own skirt is
        // squared. See `SKIRT_SQUARE`.
        let hip = LEG_TALL - TORSO_FROM;

        assert!(
            foot > hip,
            "a shirt whose foot is {:.3} up hangs past the hip at {:.3}, where the thighs \
             swing",
            foot,
            hip
        );
    }

    /// Spec 0387: every coat has a shirt that shows against it.
    #[test]
    fn every_coat_has_a_shirt_to_stand_against() {
        for (n, coat) in crate::aim::COATS.iter().enumerate() {
            let best = crate::aim::SHIRTS
                .iter()
                .map(|cloth| {
                    let (one, other) = (value(*cloth), value(*coat));

                    one.max(other) / one.min(other)
                })
                .fold(0.0_f32, f32::max);

            assert!(
                best >= APART,
                "coat {} at {:.3} has no shirt over {:.2} off it, the best being {:.2}",
                n,
                value(*coat),
                APART,
                best
            );
        }
    }

    /// Spec 0387: and nobody wears one the lightness of their coat.
    #[test]
    fn nobody_wears_a_shirt_the_lightness_of_their_coat() {
        for seed in 0..400usize {
            let coat = crate::aim::COATS[worn(seed, Worn::Coat, crate::aim::COATS.len())];
            let shirt =
                crate::aim::SHIRTS[worn_apart(seed, Worn::Shirt, &crate::aim::SHIRTS, coat)];
            let (over, under) = (value(coat), value(shirt));
            let off = over.max(under) / over.min(under);

            assert!(
                off >= APART,
                "seed {} wears a shirt of {:.3} in a coat of {:.3}, {:.2} apart, and the \
                 opening is where that stops showing",
                seed,
                value(shirt),
                value(coat),
                off
            );
        }
    }

    /// Spec 0387: and the chest has a corner at each shoulder.
    ///
    /// **An ellipse has no shoulder in it anywhere.** `CLOAK_SQUARE`
    /// is this argument for the cloth that hangs over them and the
    /// coat kept the plain ellipse underneath, which is the dome Jake
    /// read as a top nobody would wear. Square at the hem for the
    /// legs, round at the waist, and square again where the shoulders
    /// are.
    #[test]
    fn the_coats_shoulders_have_corners_in_them() {
        let (waist, shoulder) = (torso_square(SKIRT_TO), torso_square(1.0));

        assert!(
            (waist - 2.0).abs() < 1e-4,
            "the waist is {:.2} square, and a waist is a plain ellipse",
            waist
        );
        assert!(
            shoulder > 2.3,
            "a shoulder {:.2} square is a dome",
            shoulder
        );
        assert!(
            shoulder < torso_square(0.0),
            "the shoulders are {:.2} square against a hem of {:.2}, and the hem is the \
             squarest part of a coat",
            shoulder,
            torso_square(0.0)
        );
    }

    #[test]
    fn every_coat_has_trousers_to_stand_against() {
        for (n, coat) in crate::aim::COATS.iter().enumerate() {
            let best = crate::aim::TROUSERS
                .iter()
                .map(|cloth| {
                    let (one, other) = (value(*cloth), value(*coat));

                    one.max(other) / one.min(other)
                })
                .fold(0.0_f32, f32::max);

            assert!(
                best >= APART,
                "coat {} at {:.3} has no trousers over {:.2} off it, the best being {:.2}",
                n,
                value(*coat),
                APART,
                best
            );
        }
    }

    #[test]
    fn nobody_wears_trousers_the_lightness_of_their_coat() {
        for seed in 0..400usize {
            let coat = crate::aim::COATS[worn(seed, Worn::Coat, crate::aim::COATS.len())];
            let trousers =
                crate::aim::TROUSERS[worn_apart(seed, Worn::Trousers, &crate::aim::TROUSERS, coat)];
            let (over, under) = (value(coat), value(trousers));
            let off = over.max(under) / over.min(under);

            assert!(
                off >= APART,
                "seed {} wears {:.3} over {:.3}, {:.2} apart and the waist is where that stops showing",
                seed,
                over,
                under,
                off
            );
        }
    }

    #[test]
    fn the_trousers_are_still_a_crowd() {
        // **Every coat its own pair is a uniform one step out.** Picking
        // the furthest trousers each time would pass the two above and
        // give seven kits for seven coats, so the seed picks among the
        // ones that clear the step rather than the step picking for it.
        let mut seen = [0usize; 6];

        for seed in 0..400usize {
            let coat = crate::aim::COATS[worn(seed, Worn::Coat, crate::aim::COATS.len())];

            seen[worn_apart(seed, Worn::Trousers, &crate::aim::TROUSERS, coat)] += 1;
        }

        let worn_by_somebody = seen.iter().filter(|count| **count > 0).count();

        assert!(
            worn_by_somebody >= 5,
            "only {} of the {} trousers are worn by anybody: {:?}",
            worn_by_somebody,
            seen.len(),
            seen
        );
    }

    /// Spec 0076: and it is pinned at the throat.
    ///
    /// **Because the top edge cut straight across the collarbone.**
    /// The gap was one angle hem to throat, so the two front edges ran
    /// parallel all the way up and stopped level with the shoulders,
    /// and the neck stood free in the slot between them. A cloak opens
    /// because of the one thing holding it, and the opening is a V
    /// with the pin at its point.
    #[test]
    fn the_cloak_is_pinned_at_the_throat() {
        let across = |v: f32| {
            cloak_cloth(CLOAK_AHEAD + cloak_gap(v), v, 1.0).distance(cloak_cloth(
                CLOAK_AHEAD - cloak_gap(v),
                v,
                1.0,
            ))
        };
        let (hem, throat) = (across(0.0), across(1.0));

        assert!(
            throat < hem * 0.25,
            "the front is {:.3} apart at the throat and {:.3} at the hem, \
             which is a slot and not an opening",
            throat,
            hem
        );
        // and it opens all the way down rather than in one step
        for n in 0..10 {
            let (low, high) = (n as f32 / 10.0, (n + 1) as f32 / 10.0);

            assert!(
                across(low) > across(high),
                "the front is {:.3} apart at {:.1} and {:.3} at {:.1}, so it \
                 does not open as it falls",
                across(low),
                low,
                across(high),
                high
            );
        }
        // and the brooch covers the seam it leaves
        assert!(
            BROOCH_WIDE > throat,
            "a brooch {:.3} across does not cover a seam {:.3} wide",
            BROOCH_WIDE,
            throat
        );
        let boss = brooch_profile(1.0).0;

        assert!(
            boss > CLOAK_CLOTH,
            "a boss {:.3} proud of cloth {:.3} thick is sunk in it",
            boss,
            CLOAK_CLOTH
        );
    }

    /// Spec 0076: a helm is a band, a dome and a nasal.
    ///
    /// **The band was a step in one grey surface.** `helm_profile`
    /// stood six per cent proud for the bottom sixth of the dome, in
    /// the helm's own colour, so what it drew was a cap. The bar under
    /// it was 69 millimetres long against 55 wide, which is a block
    /// beside the face rather than a strip down it, and Jake read it
    /// as an ear flap from behind.
    #[test]
    fn a_helm_is_a_band_and_a_dome_and_a_nasal() {
        // the band stands proud of the dome everywhere it covers
        for n in 0..=10 {
            let v = n as f32 / 10.0;
            let (up, ring) = helm_band_profile(v);
            let dome = helm_profile(up / (HEAD_TALL * (1.0 - HELM_FROM))).1;

            assert!(
                ring > dome + 1e-4,
                "the band is {:.4} across and the dome {:.4} at {:.4} up, so \
                 the band is inside it",
                ring,
                dome,
                up
            );
        }

        // the box the draw actually makes of it
        let bar = glam::vec3(BAR_WIDE, HEAD_TALL * BAR_LONG, BAR_THICK);
        let long = bar.y;

        assert!(
            bar.y > bar.x * 2.0,
            "a nasal {:.3} long and {:.3} wide is a block",
            bar.y,
            bar.x
        );
        assert!(
            bar.x > bar.z * 1.8,
            "a nasal {:.3} wide and {:.3} thick is a post and not a strip",
            bar.x,
            bar.z
        );
        // and it hangs off the band rather than floating under it
        let (band_foot, _) = helm_band_profile(1.0);
        let top = HEAD_TALL * (HELM_FROM - BAR_LONG * 0.5) + long * 0.5;

        assert!(
            top > HEAD_TALL * HELM_FROM - 1e-4 && top < HEAD_TALL * HELM_FROM + band_foot,
            "the nasal's top is {:.4} up and the band runs {:.4} to {:.4}",
            top,
            HEAD_TALL * HELM_FROM,
            HEAD_TALL * HELM_FROM + band_foot
        );
        // and it ends above the chin, since a nasal is not a chin strap
        let foot = HEAD_TALL * (HELM_FROM - BAR_LONG);

        assert!(
            foot > HEAD_TALL * 0.08,
            "the nasal ends {:.4} up a head {:.3} tall",
            foot,
            HEAD_TALL
        );
    }

    /// Spec 0390: the nasal clears the nose it guards.
    ///
    /// **Which it did not, the moment there was a nose.** The draw set
    /// the strip's depth from the skull at `BROW_UP`, and a carved nose
    /// reaches two centimetres past that ellipse: the whole of it was
    /// inside the iron. Asked along the bar's own length, since a strip
    /// that clears the tip and fouls the bridge is no better.
    #[test]
    fn the_nasal_stands_clear_of_the_face_all_the_way_down() {
        let front = nasal_proud() - BAR_THICK * 0.5;

        for step in 0..=8 {
            let up = (HELM_FROM - BAR_LONG) + BAR_LONG * step as f32 / 8.0;

            for across in [0.0, BAR_WIDE * 0.5] {
                let face = face_at(up, across);

                assert!(
                    front > face,
                    "at {:.3} up by {:.3} across the face stands {:.4} and the \
                     nasal's inside face is at {:.4}",
                    up,
                    across,
                    face,
                    front
                );
            }
        }

        // and it is the nose setting that depth and not the brow the
        // strip hangs off, which is the fault this fixed
        let (brow, nose) = (skull_at(BROW_UP, 0.0), face_at(NOSE_FROM, 0.0));

        assert!(
            brow < nose,
            "the brow is {:.4} out and the nose {:.4}, so a strip set at the \
             brow would clear the nose and this test proves nothing",
            brow,
            nose
        );

        // and it is not standing a centimetre off in the air to do it
        let mut most: f32 = 0.0;

        for step in 0..=8 {
            let up = (HELM_FROM - BAR_LONG) + BAR_LONG * step as f32 / 8.0;
            most = most.max(face_at(up, 0.0));
        }

        assert!(
            front - most < 0.004,
            "the nasal floats {:.4} off the face it is meant to lie on",
            front - most
        );
    }

    /// Spec 0390: a rib stands proud of the dome along one meridian and
    /// is buried everywhere else.
    ///
    /// **Which is the whole trick, and it is a scale and not a mesh.**
    /// Squashed flat in one axis and grown in the other two, the dome's
    /// own mesh shows along the line where it was grown and is inside
    /// the dome along the line where it was squashed.
    #[test]
    fn a_rib_shows_over_the_crown_and_nowhere_else() {
        for n in 1..10 {
            let v = n as f32 / 10.0;
            let (up, wide) = helm_profile(v);
            // the rib's own surface at this height, out along each axis
            let (grown, flattened) = (wide * 0.5 * RIB_PROUD, wide * 0.5 * RIB_WIDE);
            // and the dome's, which is round
            let dome = helm_profile(up / (HEAD_TALL * (1.0 - HELM_FROM))).1 * 0.5;

            assert!(
                grown > dome + 1e-4,
                "at {:.3} up the rib reaches {:.4} against a dome at {:.4}",
                up,
                grown,
                dome
            );
            assert!(
                flattened < dome * 0.5,
                "at {:.3} up the rib is {:.4} across against a dome at {:.4}, \
                 so it is a cap and not a strip",
                up,
                flattened,
                dome
            );
        }
    }

    #[test]
    fn the_cloak_is_open_down_the_front() {
        // at the hem, where the section is round and an angle is an
        // angle
        let (one, other) = (
            cloak_cloth(CLOAK_AHEAD + cloak_gap(0.0), 0.0, 1.0),
            cloak_cloth(CLOAK_AHEAD - cloak_gap(0.0), 0.0, 1.0),
        );
        let across = one.distance(other);

        assert!(
            across > 0.18,
            "a front edge to edge of {:.3} is a seam and not an opening",
            across
        );
        assert!(
            across < cloak_profile(0.0).1,
            "a front open {:.3} of a cloak {:.3} across is two scarves",
            across,
            cloak_profile(0.0).1
        );

        // and nothing of the cloth stands in it
        for n in 0..=400 {
            let (round, _) = cloak_round(n as f32 / 400.0, 0.0, &Wearing::nobody());
            let off = (round - CLOAK_AHEAD).rem_euclid(std::f32::consts::TAU);
            let off = off.min(std::f32::consts::TAU - off);

            assert!(
                off >= CLOAK_GAP - 1e-4,
                "there is cloth {:.4} off the middle of the front, \
                 which is open to {:.4}",
                off,
                CLOAK_GAP
            );
        }
    }

    /// Spec 0076: and the cloth has two sides.
    ///
    /// **Because a sheet with no thickness has one.** You see through
    /// an open cloak's front from anywhere the far half is facing
    /// away, and the hem is a mathematical line rather than a cut
    /// edge. The loop the section makes goes out along the face,
    /// across the cut, home along the lining and across the cut it
    /// started at, so it closes and every part of it is a surface
    /// something can be seen on.
    /// Spec 0391: the cloth goes out at a shoulder's slope.
    ///
    /// **Not that it reaches the shoulder, which it always did.** The
    /// arm hangs off at `ARM_FROM` and the cloth was full width above
    /// that before this spec and after it. What made it a skirt
    /// gathered at the neck was the angle it got there at.
    #[test]
    fn the_cloak_goes_out_at_a_shoulders_slope() {
        let (throat, narrow) = cloak_profile(1.0);
        // the highest place it is already the shoulder's own width,
        // which is where the cloth stops lying and starts hanging
        let shoulder = (0..=400)
            .rev()
            .map(|n| n as f32 / 400.0)
            .find(|&v| cloak_profile(v).1 >= CLOAK_WIDE * 0.99)
            .expect("a cloak that reaches the shoulder's width somewhere");

        let (at, wide) = cloak_profile(shoulder);
        let (out, down) = ((wide - narrow) * 0.5, throat - at);
        let slope = down.atan2(out).to_degrees();

        assert!(
            slope < 20.0,
            "the cloth drops {:.3} while going {:.3} out, a slope of {:.1} \
             degrees, which is a funnel and not a shoulder",
            down,
            out,
            slope
        );
        assert!(
            slope > 4.0,
            "the cloth goes out at {:.1} degrees, which is a shelf and not a \
             shoulder",
            slope
        );
        // and once it is out there it hangs: the rest of the fall is
        // within a few degrees of plumb, which is the other half of
        // what tells cloth on a shoulder from cloth on a cone
        let (hem, flared) = cloak_profile(0.0);
        let fall = (down - (throat - hem)).abs();
        let plumb = (hem - at).abs().atan2((flared - wide) * 0.5).to_degrees();

        assert!(
            plumb > 80.0,
            "below the shoulder it goes {:.3} out while dropping {:.3}, which \
             is {:.1} degrees and not a fall",
            (flared - wide) * 0.5,
            fall,
            plumb
        );
    }

    /// Spec 0391, as spec 0394 restates it: the section is the body's
    /// and not a circle, **once it is worn**.
    ///
    /// **Asking the mesh is what hid the fault.** The first of these
    /// read `cloak_cloth` straight and held it to `TORSO_DEEP`, which
    /// it was, and `worn_as` squashed the whole thing by `TORSO_DEEP`
    /// again. A garment is the shape it is worn in and nothing else,
    /// so that is what this asks.
    ///
    /// **Down the fall and no further, since spec 0404.** It swept to
    /// 0.86, which is over the shoulder, where the cloth is a yoke now
    /// and `TORSO_DEEP` is the wrong answer on purpose. It sweeps to
    /// `cloak_hangs_v` instead, which is where the cloth has finished
    /// coming off the yoke and is hanging on the body. The shoulder
    /// has its own check in
    /// `the_shoulders_are_a_yoke_and_not_a_dish`.
    #[test]
    fn the_cloak_hangs_on_a_section_as_deep_as_the_body_under_it() {
        let worn = worn_as(&built(195));

        for n in 0..=4 {
            let v = n as f32 / 4.0 * cloak_hangs_v();
            // the midline of the worn cloth at the arm and at the back
            let across = (cloak_cloth(0.0, v, 0.0) * worn).x.abs();
            let through = (cloak_cloth(CLOAK_AHEAD + std::f32::consts::PI, v, 0.0) * worn)
                .z
                .abs();
            let ratio = through / across.max(1e-6);

            assert!(
                ratio < 0.9,
                "at {:.2} up the cloth is {:.3} out at the arm and {:.3} at the \
                 back, which is a circle of cloth round a body that is not one",
                v,
                across,
                through
            );
            assert!(
                // **A hundredth, where this was two fold depths.** It
                // measured 0.49 against 0.70 for two commits and passed,
                // because a quarter either way admits the fault it names.
                // Measured, the section comes out 0.7005 to 0.7001 across
                // the whole fall, so the folds do not need the room the
                // old bar was giving them.
                (ratio - TORSO_DEEP).abs() < 0.01,
                "at {:.2} up the section is {:.3} as deep as it is wide against \
                 a body at {:.3}",
                v,
                ratio,
                TORSO_DEEP
            );
        }
    }

    /// Spec 0404: the shoulders are broad and the chest under them is
    /// a chest, so from overhead the cloth is a band and not a dish.
    ///
    /// **Jake, 2026-12-31:** *too elipsoid. broad shoulders is good,
    /// disc like from an above angle is not.* Both halves are here,
    /// because taking the depth off a shoulder is one line away from
    /// taking the breadth off with it.
    #[test]
    fn the_shoulders_are_a_yoke_and_not_a_dish() {
        let v = cloak_shoulder_v();
        let mut worst = (0.0f32, 0usize, 0.0f32, 0.0f32);
        let mut tightest = (f32::MAX, 0usize, 0.0f32, 0.0f32);
        let mut narrowest = (f32::MAX, 0usize);

        for seed in 0..60usize {
            let build = built(seed);
            let worn = worn_as(&build);
            let mut across = 0.0f32;
            let mut through = 0.0f32;

            for n in 0..96 {
                let at = cloak_cloth(n as f32 / 96.0 * std::f32::consts::TAU, v, 1.0) * worn;

                across = across.max(at.x.abs());
                through = through.max(at.z.abs());
            }

            let head = HEAD_WIDE * build.wide;

            if across * 2.0 / head < narrowest.0 {
                narrowest = (across * 2.0 / head, seed);
            }

            // the chest it is laid over, which is what sets the depth
            let chest = chest_deep() * build.girth;
            let over = through * 2.0 - chest;

            if over > worst.0 {
                worst = (over, seed, through * 2.0, chest);
            }

            if over < tightest.0 {
                tightest = (over, seed, through * 2.0, chest);
            }
        }

        // **Broad, which is the half of it he wants kept.** Measured
        // 3.9 heads across and this bar is three, so taking the depth
        // off cannot quietly take the breadth with it.
        assert!(
            narrowest.0 > 3.0,
            "build {} wears a shoulder {:.2} heads across, which is not broad",
            narrowest.1,
            narrowest.0
        );

        // **And never inside the chest either.** A yoke pulled in
        // until it reads flat is cloth with a body through the back of
        // it, and the arm checks say nothing about a chest.
        assert!(
            tightest.0 > -1e-4,
            "build {} wears {:.4} m of cloth through the shoulders over a chest of {:.4}",
            tightest.1,
            tightest.2,
            tightest.3
        );

        // **And no further off the chest than the wool it is made of.**
        // It was 0.407 through against a chest of 0.230, which from
        // above is a dish; a fold of cloth either side is 0.05 of
        // `girth` and the bar is that with a quarter over for the
        // creases, which run deepest at the hem and are nearly out by
        // here.
        let bar = CLOAK_CLOTH * 5.0;

        assert!(
            worst.0 < bar * built(worst.1).girth,
            "build {} wears {:.4} m of cloth through the shoulders over a chest of \
             {:.4}, which is {:.4} proud against a bar of {:.4}",
            worst.1,
            worst.2,
            worst.3,
            worst.0,
            bar * built(worst.1).girth
        );
    }

    #[test]
    fn the_cloth_has_two_sides() {
        // **All the way round and not at the back alone**, which is
        // where it used to ask. The two faces are a radius apart, so a
        // fault in how the offset is laid on shows anywhere the radius
        // and the cloth's own normal are not the same line, and at the
        // back they are.
        //
        // **To a hundredth of a millimetre**, which it only holds
        // because `cloak_cloth` divides the offset by the section's
        // own radius. A superellipse runs five percent over one at the
        // corners, so laying the offset along it untouched made the
        // wool that much thicker at the shoulders than at the back.
        for up in 0..=10 {
            let v = up as f32 / 10.0;

            for turn in 0..12 {
                let round = turn as f32 / 12.0 * std::f32::consts::TAU;
                let thick = cloak_cloth(round, v, 1.0).distance(cloak_cloth(round, v, -1.0));

                assert!(
                    (thick - CLOAK_CLOTH).abs() < 1e-5,
                    "the cloth is {:.4} thick at {:.2} up and {:.2} round",
                    thick,
                    v,
                    round
                );
            }
        }

        // **And a thickness the eye can see**, which the loop above
        // cannot hold on its own: it measures the gap against the
        // constant that set it, so at nought it agrees with itself and
        // passes. Five millimetres of wool is a shirt.
        let thick = CLOAK_CLOTH;

        assert!(
            thick > 0.005,
            "cloth {:.4} thick is a sheet with two names",
            thick
        );

        // the lining is half the loop, and the two cuts the rest
        let lined = (0..1000)
            .filter(|n| cloak_round(*n as f32 / 1000.0, 0.0, &Wearing::nobody()).1 < -0.999)
            .count();

        assert!(
            (400..600).contains(&lined),
            "{} parts in a thousand of the loop are lining",
            lined
        );
    }

    /// Spec 0076: the folds run down the cloth, not round it.
    ///
    /// **Which is what the old ones did not.** They were a ripple in
    /// the profile, and a profile is a function of height alone, so
    /// every fold was a hoop round the cloak. The comment over them
    /// said they were there so it was not a traffic cone, and a cone
    /// with rings on it is still a cone.
    #[test]
    fn the_folds_run_down_the_cloak() {
        let (mut least, mut most) = (f32::MAX, f32::MIN);

        for n in 0..CLOAK_SIDES {
            let out = cloak_fold(
                cloak_round(n as f32 / CLOAK_SIDES as f32, 0.0, &Wearing::nobody()).0,
                0.0,
            );

            least = least.min(out);
            most = most.max(out);
        }

        assert!(
            most - least > 0.1,
            "the hem goes round from {:.4} to {:.4}, which is a circle",
            least,
            most
        );
        // and they are gone at the throat, where the cloth is gathered
        let gathered = (0..CLOAK_SIDES)
            .map(|n| {
                cloak_fold(
                    cloak_round(n as f32 / CLOAK_SIDES as f32, 1.0, &Wearing::nobody()).0,
                    1.0,
                )
            })
            .fold(0.0f32, |most, out| most.max((out - 1.0).abs()));

        assert!(
            gathered < 1e-5,
            "the throat is {:.4} out of round",
            gathered
        );
        // and the seam closes, which it only does on a whole number of
        // folds
        // and the loop closes, which an open cloak's does through the
        // cut at the edge it started from rather than round the front
        assert!(
            cloak_point(0.0, 0.0).distance(cloak_point(1.0, 0.0)) < 1e-5,
            "the cloth does not meet itself: {:?} against {:?}",
            cloak_point(0.0, 0.0),
            cloak_point(1.0, 0.0)
        );
    }

    #[test]
    fn the_cuff_stops_before_the_hand() {
        let forearm = SHIN_TALL * ARM_SHORT;
        let down = forearm * CUFF_AT;

        assert!(
            down + ARM_TALL * CUFF_TALL * 0.5 <= forearm,
            "a cuff {:.3} down a forearm of {:.3} hangs off the end of it",
            down,
            forearm
        );
        // and it is on the lower half of it, or it is an elbow patch
        let half = forearm * 0.5;

        assert!(
            down > half,
            "a cuff {:.3} down a forearm is nearer the elbow than the wrist, \
             whose half way is {:.3}",
            down,
            half
        );
    }

    #[test]
    fn the_collar_dresses_the_bottom_of_the_neck_and_not_all_of_it() {
        let rim = super::TORSO_FROM + super::TORSO_TALL * super::COLLAR_AT + super::COLLAR_TALL;

        assert!(
            rim > super::NECK_FROM,
            "the collar tops out at {:.3} and the neck starts at {:.3}, so the join shows",
            rim,
            super::NECK_FROM
        );

        let bare = super::HEAD_FROM - rim;

        assert!(
            (0.02..super::NECK_TALL * 0.8).contains(&bare),
            "{:.3} of neck shows between the collar and the jaw",
            bare
        );
    }

    /// And its rim clears the neck front and back as well as across.
    ///
    /// **The collar is drawn on the torso's section and the neck is
    /// round.** The torso is `TORSO_DEEP` as deep as it is wide, so a rim
    /// sized by eye to clear the neck at the sides is narrower than the
    /// neck front and back, and the throat comes through it.
    #[test]
    fn the_collar_clears_the_neck_front_and_back_as_well_as_across() {
        let foot = super::TORSO_FROM + super::TORSO_TALL * super::COLLAR_AT;

        for step in 0..=20 {
            let v = step as f32 / 20.0;
            let (up, wide) = super::collar_profile(v);
            let on = (foot + up - (super::NECK_FROM - super::NECK_SUNK)) / super::NECK_LONG;

            if !(0.0..=1.0).contains(&on) {
                continue;
            }

            let neck = super::neck_profile(on).1;

            assert!(
                wide * super::TORSO_DEEP > neck,
                "a fifth of the way up at {:.2} the collar is {:.4} through a neck of {:.4}",
                v,
                wide * super::TORSO_DEEP,
                neck
            );
        }
    }

    /// A hand hangs where the canon puts it.
    ///
    /// **The one number here that has now been wrong in both directions.**
    /// `TALL`'s own note records the target, a hand at 0.39 of the height,
    /// and records the arms being a quarter short of it. The correction
    /// then overshot to 0.249, fingertips below the knee, and stood for
    /// six weeks because nobody measured the fix. Written down, it cannot
    /// go wrong a third time quietly.
    #[test]
    fn a_hand_hangs_where_the_canon_puts_it() {
        let tip = super::ARM_FROM - super::ARM_TALL - super::HAND_LONG;
        let of = tip / super::TALL;

        assert!(
            (of - 0.39).abs() < 0.01,
            "the fingertips land at {:.3} of the height where the canon puts them at 0.39",
            of
        );
    }

    /// Hair does not come off the same remainder as everything else.
    ///
    /// **The whole point of adding it.** The coat, the trousers, the skin
    /// and the brows are all `seed % 4`, so if the hair were too there
    /// would still be four people in this building. Crossed with four
    /// coats, six hairs and a bald head give twenty-four.
    #[test]
    fn hair_crosses_with_the_coat_rather_than_following_it() {
        let mut seen = std::collections::BTreeSet::new();
        let mut bald = 0;

        for seed in 0..84usize {
            let hair = super::hair(seed, 6);
            seen.insert((super::worn(seed, super::Worn::Coat, 7), hair));
            if hair.is_none() {
                bald += 1;
            }
        }

        assert!(
            seen.len() >= 30,
            "eighty-four people wear {} of the 49 coat-and-hair pairs there are",
            seen.len()
        );
        assert_eq!(bald, 12, "one in seven of eighty-four is twelve");
    }

    /// And nobody turns up in the whole of somebody else's kit.
    ///
    /// **This is the test the old crowd failed.** Four lists off
    /// `seed % 4` gave four kits, so the fifth person in a room was the
    /// first one again down to the trouser. Jake, 2026-12-21: *very
    /// little variety between each of them.*
    #[test]
    fn a_hundred_people_are_not_four_people() {
        let mut seen = std::collections::BTreeSet::new();

        for seed in 0..100usize {
            seen.insert((
                super::worn(seed, super::Worn::Coat, 7),
                super::worn(seed, super::Worn::Trousers, 6),
                super::worn(seed, super::Worn::Skin, 8),
                super::hair(seed, 6),
                super::cut(seed),
                super::whiskers(seed) == super::Whiskers::Beard,
            ));
        }

        assert!(
            seen.len() >= 95,
            "a hundred people turn up in {} kits",
            seen.len()
        );
    }

    /// And every one of each list is worn by somebody.
    ///
    /// **A colour nobody wears is a colour that is not there.** A hash
    /// that happens to skip one of eight skins costs an eighth of the
    /// variety this was all for, and nothing else would notice.
    #[test]
    fn every_colour_in_every_list_turns_up_in_a_crowd() {
        for (what, slot, kinds) in [
            ("coats", super::Worn::Coat, 7usize),
            ("trousers", super::Worn::Trousers, 6),
            ("skins", super::Worn::Skin, 8),
            ("hairs", super::Worn::Hair, 6),
            ("cloaks", super::Worn::Cloak, 4),
        ] {
            let seen: std::collections::BTreeSet<usize> = (0..60usize)
                .map(|seed| super::worn(seed, slot, kinds))
                .collect();

            assert_eq!(
                seen.len(),
                kinds,
                "sixty people wear {} of the {} {}",
                seen.len(),
                kinds,
                what
            );
        }
    }

    /// And a build is two numbers rather than one.
    ///
    /// **One number is a zoom and not a build.** `wide` scaled the
    /// limbs, the chest and the head together, so everybody was the
    /// same figure seen from nearer or further off. The chest takes
    /// `girth`, which is `wide` plus its own roll, so the spread across
    /// a crowd is twice the limbs' and a barrel chest still arrives on
    /// arms that match it.
    #[test]
    fn a_build_is_a_chest_and_a_frame_and_not_a_zoom() {
        let (mut thinnest, mut stoutest, mut furthest) = (f32::MAX, f32::MIN, 0.0f32);

        for seed in 0..200usize {
            let built = super::built(seed);

            thinnest = thinnest.min(built.girth);
            stoutest = stoutest.max(built.girth);
            furthest = furthest.max((built.girth - built.wide).abs());
        }

        assert!(
            stoutest - thinnest > 2.0 * super::HEAVIER * 1.3,
            "two hundred chests run from {:.3} to {:.3}, which is no wider than the limbs",
            thinnest,
            stoutest
        );
        assert!(
            furthest > super::STOUTER * 0.8,
            "the stoutest chest is only {:.3} off the arms hanging either side of it",
            furthest
        );
    }

    /// And the one head you can walk up to is not the bald one.
    ///
    /// **The figure in the mirrors is seed 0**, which is also everybody's
    /// first, so a rule written `seed % 7 == 0` makes the single head in
    /// this building anybody ever studies the one with no hair on it.
    #[test]
    fn the_figure_of_you_is_not_the_bald_one() {
        assert!(super::hair(0, 6).is_some());
    }

    /// And a cap stands on the skull rather than in it.
    #[test]
    fn the_hair_sits_outside_the_head_all_the_way_round() {
        for (cut, (from, _)) in super::CUTS.iter().enumerate() {
            for step in 0..=20 {
                let v = step as f32 / 20.0;
                let up = from + v * (1.0 - from);
                let (_, skull) = super::head_profile(up);
                let (_, hair) = super::hair_profile(cut, v);

                assert!(
                    hair >= skull - 1e-6,
                    "cut {} a fifth of the way up at {:.2} is {:.4} inside a skull of {:.4}",
                    cut,
                    v,
                    hair,
                    skull
                );
            }
        }
    }

    /// And no cut's hairline ends up below the brow once it is tipped.
    ///
    /// **Which is what the tip is for.** The long one's rim is at 0.52
    /// flat, under `BROW_UP`, and a lathe is the same all the way round:
    /// level, that is a fringe somebody cannot see past. Tipped, the rim
    /// climbs at the brow by the head's own depth times the sine of the
    /// tip, and drops at the nape by the same, which is where a long cut
    /// should be low.
    #[test]
    fn no_cut_hangs_its_hairline_over_the_eyes() {
        for (cut, (from, tips)) in super::CUTS.iter().enumerate() {
            let deep = super::face_at(*from, 0.0);
            let front = from + (deep * tips.sin()) / super::HEAD_TALL;

            assert!(
                front > super::BROW_UP,
                "cut {} comes down to {:.3} at the brow, which is at {:.3}",
                cut,
                front,
                super::BROW_UP
            );
        }
    }

    /// And the hank behind the long one clears the skull it hangs off.
    #[test]
    fn the_fall_hangs_behind_the_head_and_not_in_it() {
        let skull = super::face_at(super::EYE_UP, 0.0) * super::HAIR_PROUD;
        let back = super::FALL_BACK + super::FALL_THICK * 0.5;
        let neck = super::NECK_WIDE * 0.5;
        let front = super::FALL_BACK - super::FALL_THICK * 0.5;

        assert!(
            back > skull,
            "the fall reaches {:.4} behind the axis and the hair {:.4}",
            back,
            skull
        );
        assert!(
            front < neck,
            "the fall starts {:.4} behind the axis and the neck reaches {:.4}",
            front,
            neck
        );
    }

    // --- spec 0067: somebody with somewhere to be -------------------------

    /// Spec 0067: nobody wears anybody else.
    ///
    /// **Over ten minutes and not over a round**, because the rounds in one
    /// place run on lengths that do not divide: the village's are 23, 32, 45
    /// and 106 seconds, so two of them line up only now and then and the
    /// worst second is a long way from the first. Unguarded, the closest two
    /// villagers come is three centimetres, at 633 seconds in.
    /// Spec 0067: and `ROOM` is as wide as what they are wearing.
    ///
    /// **The push held and they still came out as one person.** Jake,
    /// 2026-12-27: *the people can walk into and through each other.*
    /// `apart` was doing exactly what it promises and the promise was
    /// the wrong size: 0.62 is two bare shoulders, written when a
    /// shoulder was the widest part of anybody, and the steading has
    /// worn a mantle since. Two of those overlapped by nineteen
    /// centimetres of the same cloth at the same angle, which is one
    /// garment with two heads in it.
    #[test]
    fn nobody_wears_anybody_else() {
        // the crest of a fold, since that is the part that meets the
        // other person's
        let crest = (0..360)
            .map(|n| cloak_fold(n as f32 * 0.01745, 0.0))
            .fold(0.0f32, f32::max);
        let mut widest = (0usize, 0.0f32, "");

        for seed in 0..400usize {
            let build = built(seed);

            for (what, across) in [
                ("cloak", cloak_profile(0.0).1 * crest * build.girth),
                ("coat", widest_coat() * build.girth),
                // the hands, which hang furthest out of anything on
                // the body itself
                (
                    "hands",
                    (ARMS_APART * build.girth
                        + ARM_TALL * ARMS_OFF_PLUMB.sin() * build.girth
                        + HAND_WIDE * 0.5 * build.wide)
                        * 2.0,
                ),
            ] {
                if across > widest.1 {
                    widest = (seed, across, what);
                }
            }
        }

        // a hand's breadth between them, so they pass rather than brush
        assert!(
            ROOM > widest.1 + 0.08,
            "build {} is {:.3} across its {} and they are kept {:.3} apart",
            widest.0,
            widest.1,
            widest.2,
            ROOM
        );
    }

    // --- spec 0393: a cape with the wind in it ----------------------------

    /// A place on the cloth the wind is squarely behind, as a yaw in the
    /// wearer's own frame.
    ///
    /// **Because half the cloth never moves**, per spec 0393: the wind
    /// presses the upwind side flat and lifts the other, so a test that
    /// picks a point and a direction without pairing them is as likely
    /// to sample the half that is held still.
    fn downwind(u: f32, v: f32) -> f32 {
        let at = cloak_point(u, v);

        at.x.atan2(-at.z)
    }

    /// Spec 0393: the wind takes the hem and lets the shoulder alone.
    ///
    /// **Which is the whole of why this is in the mesh.** Leaning the
    /// garment as one piece about the throat moves the cloth at the arm
    /// as much as it moves the hem, and the cloth only clears the arm by
    /// three centimetres. Graded, the shoulder does not move at all and
    /// the hem goes a quarter of a metre.
    #[test]
    fn the_wind_takes_the_hem_and_lets_the_shoulder_alone() {
        let shelf = cloak_shoulder_v();

        assert!(
            cloak_caught(1.0) < 1e-6 && cloak_caught(shelf) < 1e-6,
            "the wind is already at the throat: {:.4} there and {:.4} on \
             the shoulder",
            cloak_caught(1.0),
            cloak_caught(shelf)
        );

        let mut last = 0.0;

        for n in 0..=40 {
            let v = 1.0 - n as f32 / 40.0;
            let caught = cloak_caught(v);

            assert!(
                caught >= last,
                "the wind lets go again at {:.3} down the cloth: {:.4} \
                 after {:.4}",
                1.0 - v,
                caught,
                last
            );

            last = caught;
        }

        assert!(
            (cloak_caught(0.0) - 1.0).abs() < 1e-5,
            "the hem only gets {:.4} of it",
            cloak_caught(0.0)
        );

        // and how far that actually moves the cloth, which is the thing
        // Jake sees rather than any of the above
        let gust = WIND_SWAY + WIND_GUST;
        let blows = downwind(0.25, 0.0);
        let hem = cloak_point(0.25, 0.0).distance(cloak_blown(0.25, 0.0, gust, blows));

        assert!(
            (0.15..0.40).contains(&hem),
            "the hem goes {:.3} at full gust, which is not a cape flowing",
            hem
        );
    }

    /// Spec 0393: and it never presses the cloth onto the body.
    ///
    /// **Which is what lets the wind be worth seeing at all.** The hand
    /// hangs at 0.85 and the hem is at 0.73, so the arms run down nearly
    /// the whole cape, and on the stoutest build the cloth clears the
    /// hand by nine millimetres. A wind that moved the cloth both ways
    /// is held to nought point nought two of a radian by that, which is
    /// a degree and a third and is invisible: measured, not guessed, by
    /// solving for the largest lean every build and every height would
    /// take.
    ///
    /// So the cloth only ever lifts. The side the wind is behind bellies
    /// out and the side it is pressing flat is left exactly where it
    /// hangs, which is also what cloth on a body does: the upwind face
    /// is against you and the downwind face is the one that flies.
    #[test]
    fn the_wind_never_presses_the_cloth_onto_the_body() {
        let gust = WIND_SWAY + WIND_GUST;

        for blows in 0..16 {
            let toward = blows as f32 / 16.0 * std::f32::consts::TAU;

            for n in 0..=40 {
                for m in 0..=20 {
                    let (u, v) = (n as f32 / 40.0, m as f32 / 20.0);
                    let (was, now) = (cloak_point(u, v), cloak_blown(u, v, gust, toward));
                    let (out, went) = (
                        glam::vec2(was.x, was.z).length(),
                        glam::vec2(now.x, now.z).length(),
                    );

                    assert!(
                        went >= out - 1e-5,
                        "a wind at {:.2} draws the cloth at {:.2} round and \
                         {:.2} up from {:.4} off the body to {:.4}",
                        toward,
                        u,
                        v,
                        out,
                        went
                    );
                }
            }
        }
    }

    /// Spec 0393: and it is one wind over the building, not one a wearer.
    ///
    /// **Jake, 2026-12-30, picking it off a menu**: *one mesh per wearer,
    /// world wind.* The cloth is built in the wearer's own frame, so the
    /// direction has their facing taken off it. Four of them stand within
    /// sight of each other up here and four winds is no wind.
    #[test]
    fn the_hem_goes_one_way_whichever_way_the_wearer_faces() {
        let gust = WIND_SWAY + WIND_GUST;
        let mut first: Option<glam::Vec2> = None;

        for n in 0..12 {
            let facing = n as f32 / 12.0 * std::f32::consts::TAU;
            let toward = WIND_FROM - facing;
            // whichever part of the hem this wind has most behind it,
            // since the half it is pressing flat does not move at all
            let went = (0..=200)
                .map(|m| {
                    let u = m as f32 / 200.0;

                    cloak_blown(u, 0.0, gust, toward) - cloak_point(u, 0.0)
                })
                .fold(glam::Vec3::ZERO, |most, one| {
                    match one.length() > most.length() {
                        true => one,
                        false => most,
                    }
                });

            assert!(
                went.length() > 0.05,
                "the hem only goes {:.4} at facing {:.2}",
                went.length(),
                facing
            );

            // what `main` does with it: the cloth is turned by the
            // wearer's yaw, so the wind is asked for in their frame.
            //
            // **Which way along the ground, and not how far or how
            // high.** The folds are not a whole number of crests round
            // the cloth, so the crest the wind is squarely behind is a
            // different crest on each of them: it hangs a little lower
            // or higher, and rises by that much more or less. Where it
            // goes is the claim, and that is on the ground.
            let out = glam::Quat::from_rotation_y(-facing) * went;
            let along = glam::vec2(out.x, out.z).normalize();
            let was = *first.get_or_insert(along);

            assert!(
                along.distance(was) < 1e-3,
                "facing {:.2} blows the hem {:?} where the first one blew \
                 it {:?}",
                facing,
                along,
                was
            );

            // and up, since it is swinging and not sliding
            assert!(out.y > 0.0, "the hem drops {:.4} as it blows", -out.y);
        }

        // and that one way is the wind's
        let along = first.expect("twelve facings");
        let blows = glam::vec2(WIND_FROM.sin(), -WIND_FROM.cos());

        assert!(
            along.dot(blows) > 0.9999,
            "the hem goes {:?} where the wind goes {:?}",
            along,
            blows
        );
    }

    /// Spec 0393: everybody who wears one has one of their own.
    ///
    /// **Because `CLOAKS` is a count written beside a list it is not.**
    /// The wearers are the steading's rounds and the watchman, and the
    /// rounds are read off `valhalla::rounds`. A fourth round added up
    /// there would hand two people the same mesh and they would lean
    /// together whichever way they faced, which is the bug this whole
    /// spec is spending four meshes to avoid.
    #[test]
    fn every_wearer_has_a_cloak_of_their_own() {
        let rounds = crate::valhalla::rounds(1.0).len();
        let mut worn: Vec<usize> = (0..rounds)
            .filter_map(|n| cloak_of(Look::Einherjar, n))
            .chain(cloak_of(Look::Carved, 0))
            .collect();
        let all = worn.len();

        worn.sort_unstable();
        worn.dedup();

        assert!(
            worn.len() == all && all == CLOAKS,
            "{} wearers share {} cloaks out of {}",
            all,
            worn.len(),
            CLOAKS
        );

        assert!(
            worn.iter().all(|n| *n < CLOAKS),
            "a wearer is handed a cloak that was never built: {:?}",
            worn
        );

        // and nobody else is handed one, since a villager's coat is not
        // this garment and the figure of you in the glass wears neither
        assert!(
            cloak_of(Look::Guest, 0).is_none(),
            "a guest out in the village is handed one of the steading's cloaks"
        );
    }

    /// Spec 0393: and the cloth does not grow as it blows.
    ///
    /// **Because displacing it sideways alone would.** Every ring hangs
    /// its own distance below the shoulder, and a ring pushed over
    /// without being lifted is further from what holds it up than it was:
    /// a couple of centimetres at full gust, which reads as the garment
    /// getting longer rather than swinging.
    #[test]
    fn the_blown_cloth_does_not_stretch() {
        let gust = WIND_SWAY + WIND_GUST;

        for n in 0..=20 {
            for m in 0..=20 {
                let (u, v) = (n as f32 / 20.0, m as f32 / 20.0);
                let (was, now) = (cloak_point(u, v), cloak_blown(u, v, gust, downwind(u, v)));
                // how far this part of the cloth hangs below the shelf it
                // swings on, before and after, and how far round it went
                let (hung, hangs) = (-CLOAK_SHOULDER - was.y, -CLOAK_SHOULDER - now.y);
                let round = glam::vec2(now.x - was.x, now.z - was.z).length();

                if hung <= 0.0 {
                    continue;
                }

                assert!(
                    (glam::vec2(hangs, round).length() - hung).abs() < 1e-4,
                    "at {:.2} round and {:.2} up, cloth hanging {:.4} below \
                     the shoulder goes {:.4} over and ends up {:.4} below: \
                     that is sliding, not swinging",
                    u,
                    v,
                    hung,
                    round,
                    hangs
                );
            }
        }
    }

    // --- spec 0395: cloth that goes round an arm ---------------------------

    /// Spec 0396: no arm and no hand goes through the cloth, however
    /// the arm is swung and however the elbow is bent.
    ///
    /// **Jake, 2026-12-30:** *pieces of the figure move through each
    /// other*, and then *now do the hands, they also pass through the
    /// cloak.* Every clearance before spec 0395 asked about an arm
    /// hanging still, which `arm_at` says in its own first line; 0395
    /// asked about a straight one that stopped at the wrist. A hand is
    /// seventeen centimetres more limb, and an errand bends the elbow
    /// half a radian under it.
    ///
    /// **Asked of the cloth and not of the arm.** The hem has a wave in
    /// it, so the height a sample is drawn at is not the height its own
    /// `v` says, and reading the cloth back from an arm's height lands
    /// up to five centimetres out. Every sample of the drawn surface,
    /// against the balls, in metres off the floor.
    #[test]
    fn no_arm_or_hand_goes_through_the_cloth() {
        let mut worst = (0.0f32, 0usize, 0.0f32, 0.0f32, 0usize);

        for seed in 0..200usize {
            let build = built(seed);
            let worn = worn_as(&build);

            for a in 0..7 {
                for b in 0..5 {
                    let swung = -0.40 + a as f32 / 6.0 * 1.60;
                    let bent = -0.20 + b as f32 / 4.0 * 1.10;
                    // **In no wind.** The limb goes on before the wind
                    // and the wind never draws the cloth toward the
                    // body, which
                    // `the_wind_never_presses_the_cloth_onto_the_body`
                    // holds on its own.
                    let on = Wearing::on(build, 0.0, 0.0, [[swung, bent]; 2], [None; 2], None);

                    for m in 0..CLOAK_SIDES * 2 {
                        for n in 0..=CLOAK_STEPS * 2 {
                            let (u, v) = (
                                m as f32 / (CLOAK_SIDES * 2) as f32,
                                n as f32 / (CLOAK_STEPS * 2) as f32,
                            );
                            let mesh = cloak_worn(u, v, &on);
                            let at = glam::vec3(
                                mesh.x * worn.x,
                                (CLOAK_FROM + mesh.y) * build.tall,
                                mesh.z * worn.z,
                            );

                            for leg in 0..2 {
                                for k in 0..ARM_BEADS {
                                    let (ball, round) = on.beads[leg][k];
                                    let into = round - (at - ball).length();

                                    if into > worst.0 {
                                        worst = (into, seed, swung, bent, k);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 <= 0.0,
            "build {} has cloth {:.4} inside ball {} of its arm, with the \
             shoulder swung {:.2} and the elbow bent {:.2}",
            worst.1,
            worst.0,
            worst.4,
            worst.2,
            worst.3
        );
    }

    /// Spec 0398, and spec 0405 for the box: no part of a seated body
    /// is inside the bench it is sitting on.
    ///
    /// **Jake, 2026-12-30:** *this figure is sitting inside the bench,
    /// not on it.* And 2026-12-31, on the same figure: *the legs go
    /// through the bench while sitting.*
    ///
    /// **A box and not a height, since spec 0405.** It read the seat as
    /// a plane that goes on for ever, which is the thing that forced
    /// the lift to hold the knee up: a thigh that slopes down to a knee
    /// a shin's height off the floor has to go below 0.52 somewhere,
    /// and the only question worth asking is whether there is any plank
    /// left under it when it does. There is not, because a body sits
    /// [`SITS_BACK`] in from the edge. So the whole figure goes in, the
    /// shins and the feet with it, against a bench of the steading's
    /// own size laid where it actually is.
    #[test]
    fn a_seated_body_is_on_the_bench_and_not_in_it() {
        let seat = crate::valhalla::BENCH_HIGH;
        let deep = crate::valhalla::BENCH_DEEP;
        // the body faces -z, so the plank's near face is `SITS_BACK` in
        // front of its middle and the rest of it runs back from there
        let (front, back) = (-SITS_BACK, deep - SITS_BACK);
        // how far into that box a point is, or nothing if it is outside
        let into = |at: glam::Vec3, round: f32| {
            let out = [
                at.y - round,
                seat - (at.y + round),
                at.z - round - front,
                back - (at.z + round),
            ]
            .iter()
            .copied()
            .fold(f32::MAX, f32::min);

            out.max(0.0)
        };
        let mut worst = (0.0f32, 0usize, glam::Vec3::ZERO, "");

        for seed in 0..200usize {
            let build = built(seed);

            for n in 0..60 {
                let stood = n as f32 / 59.0 * 11.0;
                let pose = crate::gesture::sitting(1.3, stood, 11.0, seat, build.tall);
                let rise = sat_at(&build, seat, &pose);
                let up = |at: glam::Vec3| at + glam::vec3(0.0, rise, 0.0);

                // the torso's foot, which is what the body rests on
                let foot = glam::vec3(0.0, TORSO_FROM * build.tall, 0.0);

                if into(up(foot), 0.0) > worst.0 {
                    worst = (into(up(foot), 0.0), seed, up(foot), "the torso");
                }

                for leg in 0..2 {
                    let side = match leg {
                        0 => 1.0,
                        _ => -1.0,
                    };
                    // **The whole chain, hip to sole.** Written here
                    // rather than asked of the draw, which is the
                    // point: the draw hangs these off each other in
                    // world terms and this is the second opinion.
                    let hip_at = glam::vec3(
                        LEGS_APART * side * build.wide,
                        LEG_TALL * build.tall + rise,
                        0.0,
                    );
                    let bone = |angle: f32| glam::vec3(0.0, -angle.cos(), -angle.sin());
                    let aside = |angle: f32| glam::vec3(0.0, -angle.sin(), angle.cos());
                    let (thigh, shin) = (pose.hip[leg], pose.hip[leg] - pose.knee[leg]);
                    let knee_at = hip_at + bone(thigh) * (THIGH_TALL * build.tall);
                    let ankle = knee_at + bone(shin) * (SHIN_TALL * build.tall);

                    // **Each bone's own profile, read backwards.** Both
                    // run from the joint they hang off, where the
                    // profile runs up to it, so `f` of the way down is
                    // `1 - f` of the way up the lathe.
                    for (joint, angle, long, profile) in [
                        (
                            hip_at,
                            thigh,
                            THIGH_TALL,
                            &thigh_profile as &dyn Fn(f32) -> (f32, f32),
                        ),
                        (knee_at, shin, SHIN_TALL, &shin_profile),
                    ] {
                        for k in 0..=37 {
                            let f = k as f32 / 37.0;
                            let round = profile(1.0 - f).1 * 0.5 * build.wide;
                            let on = joint + bone(angle) * (f * long * build.tall);

                            for m in 0..2 {
                                let at = on + aside(angle) * (round * (1.0 - 2.0 * m as f32));

                                if into(at, 0.0) > worst.0 {
                                    worst = (into(at, 0.0), seed, at, "a leg");
                                }
                            }
                        }
                    }

                    // and the foot, which hangs off the end of the shin
                    // and is the thing the whole of spec 0405 is about
                    for k in 0..=20 {
                        for j in 0..=20 {
                            let on = foot_point(j as f32 / 20.0, k as f32 / 20.0);
                            let at = ankle
                                + glam::vec3(
                                    on.x * build.wide,
                                    on.y * build.tall,
                                    on.z * build.wide,
                                );

                            if into(at, 0.0) > worst.0 {
                                worst = (into(at, 0.0), seed, at, "a foot");
                            }
                        }
                    }

                    // **And the arm, which spec 0400 added.** A seated
                    // shoulder only drops by what the body drops to
                    // sit, and the arm is as long as it ever was, so a
                    // hanging one reached 172 millimetres into the
                    // plank. `gesture::sitting` folds the elbow now.
                    for k in 0..=37 {
                        let f = k as f32 / 37.0;

                        for (at, round) in [
                            arm_down(&build, pose.shoulder[leg], pose.elbow[leg], side, f),
                            hand_down(&build, pose.shoulder[leg], pose.elbow[leg], side, f),
                        ] {
                            if into(up(at), round) > worst.0 {
                                worst = (into(up(at), round), seed, up(at), "an arm");
                            }
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 < 1e-5,
            "build {} puts {} {:.4} inside a bench {:.2} high, at {:.3} {:.3} {:.3}",
            worst.1,
            worst.3,
            worst.0,
            seat,
            worst.2.x,
            worst.2.y,
            worst.2.z
        );
    }

    /// Spec 0405: a seated sole is on the floor, with the drop the
    /// drawing actually uses under it.
    ///
    /// **Two places had to agree and did not.** `gesture::sitting`
    /// picks the thigh's angle so the shin reaches the floor, and
    /// [`sat_at`] decides how far the body drops to sit. Each was
    /// right about its own half and they were reckoning off different
    /// hips: the gesture off the plank, the lift off the backside that
    /// rests on it, fifteen centimetres apart. The feet came out 228
    /// millimetres in the air and nobody saw it, because the draw was
    /// putting the foot on the ground under the body's middle rather
    /// than on the end of the leg. Jake, 2026-12-31: *the figure's
    /// feet disappear.*
    ///
    /// This is the pair of them, together, which is the only form the
    /// claim has.
    #[test]
    fn a_seated_sole_is_on_the_floor() {
        let seat = crate::valhalla::BENCH_HIGH;
        let mut worst = (0.0f32, 0usize, 0.0f32);

        for seed in 0..200usize {
            let build = built(seed);

            for n in 0..60 {
                let stood = n as f32 / 59.0 * 11.0;
                let pose = crate::gesture::sitting(1.3, stood, 11.0, seat, build.tall);
                let rise = sat_at(&build, seat, &pose);

                for leg in 0..2 {
                    let (hip, shin) = (pose.hip[leg], pose.hip[leg] - pose.knee[leg]);
                    let sole = LEG_TALL * build.tall + rise
                        - (THIGH_TALL * hip.cos() + SHIN_TALL * shin.cos()) * build.tall;

                    if sole.abs() > worst.0 {
                        worst = (sole.abs(), seed, sole);
                    }
                }
            }
        }

        // the breath lifts a seated body by up to four millimetres and
        // the legs do not follow it, which is the whole of the slack
        assert!(
            worst.0 < 0.01,
            "build {} sits with a sole {:.4} off the floor",
            worst.1,
            worst.2
        );
    }

    /// Spec 0405: nobody sitting at a stop turns on the spot while
    /// they sit.
    ///
    /// **Jake, 2026-12-31:** *the legs go through the bench while
    /// sitting.* A stop turns a body in over its first second and out
    /// over its last, which is right for a body on its feet and is a
    /// swivel for one on a bench: the thighs are out in front and the
    /// shins come down past the plank's face, so eighty degrees about
    /// the middle sweeps both of them through the bench. Measured 256
    /// millimetres in.
    ///
    /// Read off the hall's own rounds rather than a round written
    /// here, because the fault was in what a round does and not in one
    /// round.
    #[test]
    fn nobody_turns_while_they_are_sitting_down() {
        let mut found = 0;

        for round in crate::valhalla::rounds(1.0) {
            let whole: f32 = round
                .iter()
                .enumerate()
                .map(|(n, stop)| {
                    stop.stays + stop.at.distance(round[(n + 1) % round.len()].at) / PACE
                })
                .sum();
            let mut facing: Option<f32> = None;

            for n in 0..4000 {
                let doing = doing(&round, n as f32 / 4000.0 * whole);
                let Some(seat) = doing.seated else {
                    facing = None;
                    continue;
                };

                found += 1;

                match facing {
                    None => facing = Some(doing.facing),
                    Some(was) => assert!(
                        (doing.facing - was).abs() < 1e-5,
                        "somebody on a seat {:.2} high turns {:.4} radians while they sit",
                        seat,
                        doing.facing - was
                    ),
                }
            }
        }

        assert!(found > 0, "no round in the hall sits anybody down");
    }

    /// Spec 0406: every body on its feet has both of them on the ground.
    ///
    /// **Jake, 2026-12-31:** *the feet go through the floor at the
    /// stairs*, and then the rule behind it: *no part of any figure
    /// should ever cross a surface like that, flat rule.* This is the
    /// part of that rule the legs answer for. Every errand, every
    /// build, every moment of a stay, with and without something in
    /// hand, and the chain the draw itself walks.
    #[test]
    fn a_standing_sole_is_on_the_ground() {
        let mut worst = (f32::MIN, 0usize, String::new(), 0.0f32);
        let errands = [
            crate::gesture::Errand::Wait,
            crate::gesture::Errand::Stoop,
            crate::gesture::Errand::Stir,
            crate::gesture::Errand::Lift,
            crate::gesture::Errand::Draw,
            crate::gesture::Errand::Tend,
            crate::gesture::Errand::Knock,
        ];

        for seed in 0..60usize {
            let build = built(seed);

            for errand in errands {
                for holding in [None, Some(Load::Log), Some(Load::Pail)] {
                    for n in 0..160 {
                        let stood = n as f32 / 160.0 * 9.0;
                        let stance = crate::gesture::stance_of(
                            seed,
                            None,
                            Some((errand, stood, 9.0)),
                            None,
                            holding,
                        );

                        // the one the draw uses: the hips are a leg up
                        // plus whatever the gesture came to, and the
                        // two bones hang off them
                        for leg in 0..2 {
                            let (hip, knee) = (stance.hip[leg], stance.knee[leg]);
                            let sole = LEG_TALL * build.tall + stance.rise
                                - (THIGH_TALL * hip.cos() + SHIN_TALL * (hip - knee).cos())
                                    * build.tall;

                            if -sole > worst.0 {
                                worst = (-sole, seed, format!("{:?}", errand), stood);
                            }
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 < 1e-4,
            "build {} doing {} puts a sole {:.4} under the ground {:.2} seconds in",
            worst.1,
            worst.2,
            worst.0,
            worst.3
        );
    }

    /// Spec 0405: a planted foot is on the floor whatever the build.
    ///
    /// **Because the draw hangs the foot off the shin now.** It used
    /// to come off [`ankle`], which works in the canonical body's own
    /// terms, while the bones are drawn at this build's size: the two
    /// agreed at a height of exactly 1.0 and nowhere else, and the
    /// bob the hips ride on was the half of it that was left unscaled.
    /// Nothing saw it, because the foot was not on the end of the leg.
    ///
    /// The chain here is the draw's, written out: hips, thigh, shin.
    /// [`ankle`] is the second opinion it is checked against.
    #[test]
    fn a_planted_foot_is_on_the_floor_whatever_the_build() {
        let mut worst = (0.0f32, 0usize, 0.0f32);

        for seed in 0..200usize {
            let build = built(seed);

            for n in 0..400 {
                let walked = n as f32 / 400.0 * STEP * 2.0;

                for leg in 0..2 {
                    if !planted(walked, leg) {
                        continue;
                    }

                    // what the draw does: the hips ride the bob, times
                    // this build, and the two bones hang off them
                    let rise = (hips(walked) - LEG_TALL) * build.tall;
                    let (hip, knee) = (hip(walked, leg), knee(walked, leg));
                    let sole = LEG_TALL * build.tall + rise
                        - (THIGH_TALL * hip.cos() + SHIN_TALL * (hip - knee).cos()) * build.tall;

                    if sole.abs() > worst.0 {
                        worst = (sole.abs(), seed, sole);
                    }

                    // and the same answer the other way round
                    let (_, off) = ankle(walked, leg);

                    assert!(
                        (off * build.tall - sole).abs() < 1e-5,
                        "the bones put an ankle {:.4} up where `ankle` says {:.4}",
                        sole,
                        off * build.tall
                    );
                }
            }
        }

        assert!(
            worst.0 < 1e-5,
            "build {} plants a foot {:.4} off the floor",
            worst.1,
            worst.2
        );
    }

    /// Spec 0410: a cloak left unbuilt at `CLOAK_READS` is under two
    /// pixels out, and not ten times under.
    ///
    /// **Both halves, because a distance picked too far costs the
    /// whole saving and one picked too near shows.** The engine's
    /// `fov_y` is 60 degrees, so a frame is `2·d·tan(30°)` tall at
    /// distance `d`, and a five hundredth of that is two pixels on a
    /// frame a thousand lines tall.
    #[test]
    fn a_frozen_cloak_drifts_less_than_two_pixels() {
        // **How far a point of the cloth moves, not how far apart two
        // of them are.** A frozen cloak is drawn where the live one
        // was, so what it costs is the drift between them: a still
        // cloak against one the wind and a raised arm have taken
        // hold of, which is the whole range this cloth has.
        let still = Wearing::on(built(0), 0.0, 0.0, [[0.0; 2]; 2], [None, None], None);
        let blown = Wearing::on(
            built(0),
            wind_lean(3.0),
            1.0,
            [[0.4, 0.9]; 2],
            [None, None],
            None,
        );
        let mut drift = 0.0f32;

        for j in 0..=CLOAK_STEPS {
            let v = j as f32 / CLOAK_STEPS as f32;

            for i in 0..=CLOAK_SIDES {
                let u = i as f32 / CLOAK_SIDES as f32;

                drift = drift.max(cloak_worn(u, v, &still).distance(cloak_worn(u, v, &blown)));
            }
        }

        let frame = 2.0 * CLOAK_READS * (60f32.to_radians() * 0.5).tan();
        let share = drift / frame;

        assert!(
            share < 1.0 / 500.0,
            "a frozen cloak is {:.4} out, a {:.0}th of the frame at {} metres",
            drift,
            1.0 / share,
            CLOAK_READS
        );
        assert!(
            share > 1.0 / 2000.0,
            "a frozen cloak is a {:.0}th of the frame at {} metres, which is \
             further out than it needs to be",
            1.0 / share,
            CLOAK_READS
        );
    }

    /// Spec 0409: no part of a shin hangs below the sole under it.
    ///
    /// **Jake, 2026-12-31:** *fix the ankle too.* Both halves of it,
    /// because one without the other says nothing: that the bone
    /// clears the sole as far as a leg leans, and that a leg with its
    /// foot on the ground never leans further.
    #[test]
    fn no_part_of_a_shin_hangs_below_the_sole() {
        const LEANS: f32 = 0.90;
        let mut worst = (f32::MIN, 0usize, 0.0f32);

        for seed in 0..60usize {
            let build = built(seed);

            for n in 0..=60 {
                let lean = (n as f32 / 60.0 * 2.0 - 1.0) * LEANS;

                for k in 0..=200 {
                    let (along, wide) = shin_profile(k as f32 / 200.0);
                    // the profile hangs from the knee, so `along` runs
                    // from minus a shin at the ankle up to nought at the
                    // knee, and how far over the sole a ring is is that
                    // plus a shin
                    let up = (along + SHIN_TALL) * build.tall;
                    let out = wide * 0.5 * build.wide;
                    let under = -(up * lean.cos() - out * lean.abs().sin());

                    if under > worst.0 {
                        worst = (under, seed, lean);
                    }
                }
            }
        }

        assert!(
            worst.0 < 1e-5,
            "build {} leaning {:.2} hangs a shin {:.4} under its own sole",
            worst.1,
            worst.2,
            worst.0
        );

        // and the other half: nobody on the ground leans one further
        let mut leaned = (0.0f32, "");
        let errands = [
            crate::gesture::Errand::Wait,
            crate::gesture::Errand::Stoop,
            crate::gesture::Errand::Stir,
            crate::gesture::Errand::Lift,
            crate::gesture::Errand::Draw,
            crate::gesture::Errand::Tend,
            crate::gesture::Errand::Knock,
        ];

        for seed in 0..40usize {
            for errand in errands {
                for n in 0..120 {
                    let stood = n as f32 / 120.0 * 9.0;
                    let stance = crate::gesture::stance_of(
                        seed,
                        None,
                        Some((errand, stood, 9.0)),
                        None,
                        None,
                    );

                    for leg in 0..2 {
                        let lean = (stance.hip[leg] - stance.knee[leg]).abs();

                        if lean > leaned.0 {
                            leaned = (lean, "standing");
                        }
                    }
                }
            }

            for n in 0..200 {
                let walked = n as f32 / 200.0 * STEP * 2.0;

                for leg in 0..2 {
                    if !planted(walked, leg) {
                        continue;
                    }

                    let lean = (hip(walked, leg) - knee(walked, leg)).abs();

                    if lean > leaned.0 {
                        leaned = (lean, "walking");
                    }
                }
            }

            for n in 0..120 {
                let stance = crate::gesture::stance_of(
                    seed,
                    None,
                    Some((crate::gesture::Errand::Wait, n as f32 / 120.0 * 11.0, 11.0)),
                    Some(crate::valhalla::BENCH_HIGH),
                    None,
                );

                for leg in 0..2 {
                    let lean = (stance.hip[leg] - stance.knee[leg]).abs();

                    if lean > leaned.0 {
                        leaned = (lean, "sitting");
                    }
                }
            }
        }

        assert!(
            leaned.0 <= LEANS,
            "a {} shin leans {:.3} where the taper clears the sole to {:.2}",
            leaned.1,
            leaned.0,
            LEANS
        );
    }

    /// Spec 0407: a foot reaches no further ahead than `REACHES_AHEAD`.
    ///
    /// **Because the ground is told a step is coming off this one.**
    /// `valhalla::stands_at` lifts a body onto a threshold this far
    /// before its middle is over it, so a number too small leaves the
    /// leading boot in the stone and one too big floats a body over
    /// the grass for longer than a stride.
    #[test]
    fn no_foot_reaches_further_than_reaches_ahead() {
        let mut worst = 0.0f32;
        let mut behind = 0.0f32;

        for seed in 0..60usize {
            let build = built(seed);

            for n in 0..400 {
                let walked = n as f32 / 400.0 * STEP * 2.0;
                let stance = crate::gesture::stance_of(seed, Some(walked), None, None, None);
                let rise = (hips(walked) - LEG_TALL) * build.tall;

                for (on, what) in skin(&build, &stance, Some(walked), rise) {
                    if what == "a foot" {
                        worst = worst.max(-on.z);
                        behind = behind.max(on.z);
                    }
                }
            }
        }

        assert!(
            worst <= REACHES_AHEAD,
            "a boot reaches {:.4} ahead where the ground is told {:.4}",
            worst,
            REACHES_AHEAD
        );
        assert!(
            behind <= REACHES_BEHIND,
            "a boot trails {:.4} behind where a seat stands off {:.4}",
            behind,
            REACHES_BEHIND
        );
    }

    /// Spec 0406: and with something in hand, which settles a body on
    /// its feet by bending its knees and has no knee to bend while
    /// the gait owns the legs.
    #[test]
    fn a_planted_foot_is_on_the_floor_with_a_load_in_hand() {
        let mut worst = (f32::MIN, 0usize, 0.0f32);

        for seed in 0..60usize {
            let build = built(seed);

            for holding in [None, Some(Load::Log), Some(Load::Pail), Some(Load::Feed)] {
                let stance = crate::gesture::stance_of(seed, Some(0.0), None, None, holding);

                for n in 0..200 {
                    let walked = n as f32 / 200.0 * STEP * 2.0;

                    for leg in 0..2 {
                        if !planted(walked, leg) {
                            continue;
                        }

                        let rise = (hips(walked) - LEG_TALL) * build.tall + stance.rise;
                        let (hip, knee) = (hip(walked, leg), knee(walked, leg));
                        let sole = LEG_TALL * build.tall + rise
                            - (THIGH_TALL * hip.cos() + SHIN_TALL * (hip - knee).cos())
                                * build.tall;

                        if -sole > worst.0 {
                            worst = (-sole, seed, walked);
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 < 1e-4,
            "build {} plants a foot {:.4} under the floor {:.3} into a step",
            worst.1,
            worst.0,
            worst.2
        );
    }

    /// Spec 0399: no bone's cut end stands out of the ball in its joint.
    ///
    /// **Jake, 2026-12-30:** *the knees are balls with some contouring.
    /// they should be more natural and less doll like.* The ball is
    /// what fills a bend, and a bone that reaches past it is a flat lit
    /// wedge with a point on it. Both bones, every angle a knee or an
    /// elbow goes through, the leg's section and the arm's.
    #[test]
    fn no_bone_stands_out_of_the_ball_in_its_joint() {
        let mut worst = (0.0f32, 0.0f32, 0.0f32, "");

        for (what, deep) in [("a knee", LEGS_DEEP), ("an elbow", 1.0f32)] {
            let round = limb_wide(1.0 - KNEE_AT);
            let ball = joint_ball(round, deep);

            for n in 0..=72 {
                // the whole way a knee folds, and a little past it
                let bend = n as f32 / 72.0 * std::f32::consts::PI;
                let (sin, cos) = bend.sin_cos();

                for k in 0..120 {
                    let about = k as f32 / 120.0 * std::f32::consts::TAU;
                    let (wide, through) =
                        (round * 0.5 * about.cos(), round * 0.5 * deep * about.sin());

                    // the rim of the bone above, which meets the joint
                    // turned by the bend, and the rim of the bone below,
                    // which is in the ball's own frame
                    for at in [
                        glam::vec3(wide, -sin * through, cos * through),
                        glam::vec3(wide, 0.0, through),
                    ] {
                        let out = (at / ball).length();

                        if out - 1.0 > worst.0 {
                            worst = (out - 1.0, bend, about, what);
                        }
                    }
                }
            }
        }

        // the rim lands *on* the ball rather than inside it, so this is
        // a number sitting on nought and the bar is a float's width
        assert!(
            worst.0 < 1e-5,
            "{} at {:.2} stands {:.5} of its own width out of the ball, {:.2} round the rim",
            worst.3,
            worst.1,
            worst.0,
            worst.2
        );
    }

    /// Spec 0400: a seated cloak rests on the seat rather than hanging
    /// through it.
    ///
    /// **Jake, 2026-12-30, on a clip of the steading's bench:** *parts
    /// of the figure clip through surfaces and they should not.*
    #[test]
    fn a_seated_cloak_does_not_hang_through_the_bench() {
        let seat = crate::valhalla::BENCH_HIGH;
        // the closest the cloth comes to the plank, which is above it
        // and so a negative depth: started at nothing, a sheet that
        // never reaches the seat would leave this at nought and read
        // as a sheet lying exactly on it
        let mut worst = (f32::MIN, 0usize, 0.0f32);

        for seed in 0..60usize {
            let build = built(seed);

            for n in 0..7 {
                let stood = n as f32 / 6.0 * 11.0;
                let pose = crate::gesture::sitting(1.3, stood, 11.0, seat, build.tall);
                let rise = sat_at(&build, seat, &pose);
                let floor = cloak_floor(&build, seat, &pose);

                // every wind this building blows, since the hem is
                // lifted after the wind has had it and not before
                for gust in 0..5 {
                    let lean = gust as f32 / 4.0 * (WIND_SWAY + WIND_GUST);
                    let on = Wearing::on(
                        build,
                        lean,
                        0.4,
                        [
                            [pose.shoulder[0], pose.elbow[0]],
                            [pose.shoulder[1], pose.elbow[1]],
                        ],
                        [None, None],
                        Some(floor),
                    );

                    // finer than `CLOAK_STEPS`, so this is not the mesh
                    // read back to itself
                    for i in 0..=97 {
                        for j in 0..=53 {
                            let at = cloak_worn(i as f32 / 97.0, j as f32 / 53.0, &on);
                            let y = (CLOAK_FROM + at.y) * build.tall + rise;

                            if seat - y > worst.0 {
                                worst = (seat - y, seed, lean);
                            }
                        }
                    }
                }
            }
        }

        // the cloth is laid a hair *above* the seat and never below,
        // so this is a number sitting on `-CLOAK_RESTS`
        assert!(
            worst.0 < -CLOAK_RESTS * 0.5,
            "build {} in a wind of {:.2} puts the cloth {:.4} into a bench {:.2} high",
            worst.1,
            worst.2,
            worst.0,
            seat
        );

        // **And the hem still lifts.** The seat goes on before the wind
        // rather than after it, so a gust can take the cloth up off the
        // plank; with the seat last the hem is pinned flat whatever the
        // weather, which passes the check above and is a dead cloak.
        let build = built(7);
        let pose = crate::gesture::sitting(1.3, 4.0, 11.0, seat, build.tall);
        let floor = cloak_floor(&build, seat, &pose);
        let hem = |lean: f32| {
            let on = Wearing::on(
                build,
                lean,
                0.0,
                [
                    [pose.shoulder[0], pose.elbow[0]],
                    [pose.shoulder[1], pose.elbow[1]],
                ],
                [None, None],
                Some(floor),
            );

            (0..=97)
                // `v` is nought at the hem and one at the shoulders
                .map(|i| cloak_worn(i as f32 / 97.0, 0.0, &on).y)
                .fold(f32::MIN, f32::max)
        };
        let (still, blowing) = (hem(0.0), hem(WIND_SWAY + WIND_GUST));

        assert!(
            blowing - still > 0.01,
            "a gust lifts the resting hem by {:.4}, from {still:.4} to {blowing:.4}",
            blowing - still
        );
    }

    /// Spec 0401: the cloth has no crease in it going over a shoulder,
    /// and enough rows there to draw the bend.
    ///
    /// **Jake, 2026-12-31:** *the shoulders look like they're built
    /// from stacked ovals, or the previous simplistic geometry we
    /// used.* They were three straight segments and one row.
    #[test]
    fn the_cloth_turns_a_shoulder_rather_than_creasing_over_it() {
        // **Read off the mesh's own rows and not a fine sweep.** A
        // profile that is smooth in the limit and drawn in four bands
        // is still four bands, which is what this is about.
        let rows: Vec<(f32, f32)> = (0..=CLOAK_STEPS)
            .map(|n| {
                let (down, wide) = cloak_profile(1.0 - n as f32 / CLOAK_STEPS as f32);

                (-down, wide * 0.5)
            })
            .collect();

        let over = rows
            .iter()
            .filter(|(down, _)| *down <= CLOAK_SHOULDER)
            .count();

        assert!(
            over >= 4,
            "the shoulder is {:.3} of a cloak {CLOAK_TALL:.2} long and gets {over} of \
             {CLOAK_STEPS} rows, which cannot draw a bend",
            CLOAK_SHOULDER
        );

        // the slope of each band, out per metre down
        let slopes: Vec<f32> = rows
            .windows(2)
            .map(|pair| (pair[1].1 - pair[0].1) / (pair[1].0 - pair[0].0).max(1e-6))
            .collect();

        // **And no band turns by more than the one before it did.**
        // The crease was a band of 4.18 against the next one's 0.036,
        // which is a shelf meeting a tube. A curve drawn in bands
        // turns a little at each of them.
        let mut worst = (0.0f32, 0usize);

        for (n, pair) in slopes.windows(2).enumerate() {
            let turn = (pair[1] - pair[0]).abs();

            if turn > worst.0 {
                worst = (turn, n);
            }
        }

        // the smoothest five bands can be is every one of them turning
        // by the same amount, which this curve is built to do and
        // comes to 1.8; the crease it replaces turned 4.15 at its edge
        assert!(
            worst.0 < 2.0,
            "band {} turns by {:.3} out per metre down, against the rest of {:?}",
            worst.1,
            worst.0,
            slopes
        );
    }

    /// Spec 0397: nothing anybody carries goes through the cloth.
    ///
    /// **Jake, 2026-12-30:** *do the carried loads too.* A sack is 0.40
    /// across where a hand is 0.085, so this is the same fault one size
    /// up, and Gjallarhorn is 0.70 long on the one carved figure, who
    /// is also the one who wears a cloak.
    ///
    /// The horn goes in as a straight line along the way it leaves the
    /// fist, where the thing drawn curls away: that line reaches
    /// further than the horn does, so cloth cut to clear it clears the
    /// horn.
    #[test]
    fn nothing_carried_goes_through_the_cloth() {
        // (wide, long), the way `Load::size` gives it, and `HORN_BELL`
        // is a radius where the loads are widths
        let horn = (
            crate::bridge::HORN_BELL * 2.0 * crate::bridge::HORN_HELD,
            crate::bridge::HORN_LONG * crate::bridge::HORN_HELD,
        );
        let loads = [Load::Pail, Load::Log, Load::Feed]
            .iter()
            .map(|load| load.size())
            .chain(std::iter::once(horn))
            .collect::<Vec<_>>();
        let mut worst = (0.0f32, 0usize, 0.0f32, 0usize);

        for (which, (wide, long)) in loads.into_iter().enumerate() {
            for seed in 0..60usize {
                let build = built(seed);
                let worn = worn_as(&build);

                for a in 0..5 {
                    // the whole range `gesture` leans anybody, 0.42
                    // over a pot being the deepest one it writes
                    for lean in [0.0f32, 0.25, 0.50] {
                        let swung = -0.30 + a as f32 / 4.0 * 1.20;
                        let held = Some(Carried {
                            along: hangs_plumb(lean),
                            long: long * build.tall,
                            round: wide * 0.5,
                        });
                        let on =
                            Wearing::on(build, 0.0, 0.0, [[swung, 0.2]; 2], [held, held], None);

                        for m in 0..CLOAK_SIDES * 2 {
                            for n in 0..=CLOAK_STEPS * 2 {
                                let mesh = cloak_worn(
                                    m as f32 / (CLOAK_SIDES * 2) as f32,
                                    n as f32 / (CLOAK_STEPS * 2) as f32,
                                    &on,
                                );
                                let at = glam::vec3(
                                    mesh.x * worn.x,
                                    (CLOAK_FROM + mesh.y) * build.tall,
                                    mesh.z * worn.z,
                                );

                                for leg in 0..2 {
                                    for k in ARM_BONE_BEADS + ARM_HAND_BEADS..ARM_BEADS {
                                        let (ball, round) = on.beads[leg][k];
                                        let into = round - (at - ball).length();

                                        if into > worst.0 {
                                            worst = (into, seed, swung, which);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        assert!(
            worst.0 <= 0.0,
            "build {} has cloth {:.4} inside the thing in its hand, load {}, \
             with the shoulder swung {:.2}",
            worst.1,
            worst.0,
            worst.3,
            worst.2
        );
    }

    /// Spec 0396: a reach pushes the panel aside and does not inflate
    /// the cloak.
    ///
    /// **The half of this the clearance test cannot see.** Turning the
    /// front edge off leaves `no_arm_or_hand_goes_through_the_cloth`
    /// green, because the lift will clear a reaching arm too: it tents
    /// the cloth over the forearm and stands the chest out by a quarter
    /// of a metre. Which of the two does the work is a question about
    /// looks, and this is what makes it a question about arithmetic.
    #[test]
    fn a_reach_does_not_blow_the_cloak_out() {
        for seed in 0..60usize {
            let build = built(seed);
            let worn = worn_as(&build);
            let widest = |on: &Wearing, v: f32| {
                (0..200)
                    .map(|m| {
                        let at = cloak_worn(m as f32 / 200.0, v, on);
                        glam::vec2(at.x * worn.x, at.z * worn.z).length()
                    })
                    .fold(0.0f32, f32::max)
            };

            // **All the way up it and not three heights.** Three missed
            // this: with the front edge turned off the cape stands out
            // 1.28 times at this pose, and none of that is at a
            // quarter, a half or three quarters of the way up.
            for n in 1..=11 {
                let v = n as f32 / 12.0;
                let rest = widest(
                    &Wearing::on(build, 0.0, 0.0, [[0.0; 2]; 2], [None; 2], None),
                    v,
                );
                let reach = widest(
                    &Wearing::on(build, 0.0, 0.0, [[1.0, 0.6]; 2], [None; 2], None),
                    v,
                );

                assert!(
                    reach < rest * 1.02,
                    "build {} stands {:.4} out at {:.2} up the cloak with an arm \
                     reaching, against {:.4} at rest",
                    seed,
                    reach,
                    v,
                    rest
                );
            }
        }
    }

    fn widest_coat() -> f32 {
        (0..=100)
            .map(|n| torso_profile(n as f32 / 100.0).1)
            .fold(0.0f32, f32::max)
    }

    #[test]
    fn nobody_ever_stands_inside_anybody_else() {
        for (what, rounds, every) in [
            ("the village", crate::village::rounds(20.0), 5.7f32),
            ("the steading", crate::valhalla::rounds(20.0), 4.3),
        ] {
            let mut closest = f32::MAX;
            let mut when = 0.0;

            for step in 0..24_000 {
                let since = step as f32 * 0.05;
                let mut here: Vec<Vec3> = rounds
                    .iter()
                    .enumerate()
                    .map(|(n, round)| doing(round, since + n as f32 * every).at)
                    .collect();

                apart(&mut here);

                for a in 0..here.len() {
                    for b in (a + 1)..here.len() {
                        let gap = here[a].distance(here[b]);

                        if gap < closest {
                            closest = gap;
                            when = since;
                        }
                    }
                }
            }

            assert!(
                closest > ROOM - 0.01,
                "two of {}'s people come within {:.2} metres at {:.1} seconds, and a \
                 body is half a metre across",
                what,
                closest,
                when
            );
        }
    }

    /// Spec 0078: a load leaves the hand partway through the stay and
    /// lies where it was put.
    ///
    /// **Both halves of one moment.** It stopped being in the hand at the
    /// second they walked off before this, which is a thing vanishing
    /// rather than a thing being put down.
    #[test]
    fn a_load_leaves_the_hand_partway_through_the_stay() {
        let goes = glam::vec3(9.0, 0.5, 9.0);
        let mut round = a_round();
        round[0].carries = Some(Load::Log);
        round[1].doing = crate::gesture::Errand::Stoop;
        round[1].puts_at = Some(goes);

        let legs: Vec<(f32, f32)> = round
            .iter()
            .enumerate()
            .map(|(n, stop)| {
                let next = round[(n + 1) % round.len()];

                (stop.stays, stop.at.distance(next.at) / PACE)
            })
            .collect();
        let at = |n: usize, into: f32| {
            let before: f32 = legs[..n].iter().map(|(a, b)| a + b).sum();

            doing(&round, before + into)
        };
        let when = crate::gesture::lets_go_at(crate::gesture::Errand::Stoop)
            .expect("a stoop lets go of what it is holding");

        // arriving with it, before the hand opens
        let early = at(1, when - 0.2);

        assert_eq!(early.holding, Some(Load::Log), "arrived without it");
        assert_eq!(early.left, None, "put it down before bending");

        // and after
        let late = at(1, when + 0.2);

        assert_eq!(late.holding, None, "still holding it after letting go");
        assert_eq!(late.left, Some((Load::Log, goes)), "it went nowhere");

        // and it is not lying there once they have gone
        assert_eq!(at(2, 0.1).left, None, "it is still there after they leave");
    }

    /// Spec 0080: and it comes up the same way round.
    ///
    /// **Four moments, because the near miss is a pail that was always
    /// there.** A load drawn at `takes_at` for the whole loop would pass a
    /// test that only looked at the stop it comes up on, and would leave a
    /// pail lying at a wellhead that nobody is standing at.
    ///
    /// **Both errands that close a hand, not just the stoop.** Spec 0084
    /// gave `Errand::Lift` its own moment for the sack in the wagon, and
    /// this test had the stoop written into it, so it would have gone on
    /// passing while the lift conjured feed out of nothing. The height is
    /// the only thing that differs and it is the round's to say, so one
    /// body over the two of them is the whole of it.
    #[test]
    fn a_load_comes_up_off_the_ground() {
        for (errand, lies) in [
            (crate::gesture::Errand::Stoop, glam::vec3(6.4, 0.0, 0.5)),
            (crate::gesture::Errand::Lift, glam::vec3(6.4, 0.95, 0.5)),
        ] {
            a_load_comes_up(errand, lies);
        }
    }

    fn a_load_comes_up(errand: crate::gesture::Errand, lies: glam::Vec3) {
        let mut round = a_round();
        round[1].doing = errand;
        round[1].takes_at = Some(lies);
        round[1].carries = Some(Load::Pail);

        let legs: Vec<(f32, f32)> = round
            .iter()
            .enumerate()
            .map(|(n, stop)| {
                let next = round[(n + 1) % round.len()];

                (stop.stays, stop.at.distance(next.at) / PACE)
            })
            .collect();
        let at = |n: usize, into: f32| {
            let before: f32 = legs[..n].iter().map(|(a, b)| a + b).sum();

            doing(&round, before + into)
        };
        let when =
            crate::gesture::picks_up_at(errand).expect("this errand closes its hands on something");

        // standing over it, before the hand closes
        let early = at(1, when - 0.2);

        assert_eq!(early.holding, None, "it was in the hand before they bent");
        assert_eq!(early.left, Some((Load::Pail, lies)), "it was nowhere");

        // and after
        let late = at(1, when + 0.2);

        assert_eq!(late.holding, Some(Load::Pail), "it never came up");
        assert_eq!(late.left, None, "it is both in the hand and on the ground");

        // and it goes with them
        assert_eq!(
            at(1, round[1].stays + 0.3).holding,
            Some(Load::Pail),
            "it was dropped on the way out"
        );

        // and it is not lying there before anybody has hauled it up
        assert_eq!(at(0, 0.1).left, None, "it is lying there a whole loop");
    }

    /// Spec 0080: and nobody takes something off the ground without
    /// bending for it.
    ///
    /// **The one way a round can lie about this.** `Stop::takes_at` says
    /// where a load comes up and the errand says when, so a stop that
    /// takes something up with an errand that never reaches the ground is
    /// a load that appears in a hand out of nothing. Nothing in `doing`
    /// can refuse it, because it is handed the list rather than asked for
    /// one.
    #[test]
    fn every_stop_that_takes_something_up_bends_for_it() {
        for (what, rounds) in [
            ("the village", crate::village::rounds(20.0)),
            ("the steading", crate::valhalla::rounds(20.0)),
        ] {
            for (n, round) in rounds.iter().enumerate() {
                for stop in round {
                    if stop.takes_at.is_none() {
                        continue;
                    }

                    assert!(
                        stop.carries.is_some(),
                        "a stop on {}'s round {} takes something up and leaves \
                         empty-handed",
                        what,
                        n
                    );
                    assert!(
                        crate::gesture::picks_up_at(stop.doing).is_some(),
                        "a stop on {}'s round {} takes something up with an \
                         errand whose hands never close on anything",
                        what,
                        n
                    );
                }
            }
        }
    }

    /// Spec 0073: what is in the hand is what the stop they last left
    /// said, for the whole of the walk out and the stay at the other end.
    ///
    /// **All four moments, because three of them pass on their own.** A
    /// rule that only says "holding while walking" leaves somebody arriving
    /// at a door and putting the pail down before they knock, and one that
    /// says "holding at the stop it is set on" has them draw water they
    /// were already carrying.
    #[test]
    fn a_load_is_carried_from_the_stop_that_gives_it() {
        // the first two stops, because both have a stay: the third is a
        // corner walked straight through, and a corner cannot show the
        // difference between standing with a thing and walking with it
        let mut round = a_round();
        round[0].carries = Some(Load::Pail);

        let legs: Vec<(f32, f32)> = round
            .iter()
            .enumerate()
            .map(|(n, stop)| {
                let next = round[(n + 1) % round.len()];

                (stop.stays, stop.at.distance(next.at) / PACE)
            })
            .collect();
        let at = |n: usize, into: f32| {
            let before: f32 = legs[..n].iter().map(|(a, b)| a + b).sum();

            doing(&round, before + into)
        };

        // standing at the stop that gives it, before they have picked it up
        assert_eq!(
            at(0, 0.1).holding,
            None,
            "holding it before it is picked up"
        );
        // walking away from there with it
        assert_eq!(
            at(0, legs[0].0 + 0.1).holding,
            Some(Load::Pail),
            "left without it"
        );
        // and still holding it at the far end
        assert_eq!(
            at(1, 0.1).holding,
            Some(Load::Pail),
            "put it down on arrival"
        );
        // and gone once they leave that
        assert_eq!(
            at(1, legs[1].0 + 0.1).holding,
            None,
            "carrying it back again"
        );
    }

    fn a_round() -> Vec<Stop> {
        vec![
            Stop {
                at: Vec3::ZERO,
                facing: 0.0,
                stays: 4.0,
                doing: crate::gesture::Errand::Wait,
                carries: None,
                sits: None,
                puts_at: None,
                takes_at: None,
            },
            Stop {
                at: glam::vec3(6.0, 0.0, 0.0),
                facing: 1.0,
                stays: 3.0,
                doing: crate::gesture::Errand::Stir,
                carries: None,
                sits: None,
                puts_at: None,
                takes_at: None,
            },
            // a corner, walked straight through
            Stop {
                at: glam::vec3(6.0, 0.0, -5.0),
                facing: 2.0,
                stays: 0.0,
                doing: crate::gesture::Errand::Wait,
                carries: None,
                sits: None,
                puts_at: None,
                takes_at: None,
            },
        ]
    }

    /// How long one loop of a round takes.
    fn whole(round: &[Stop]) -> f32 {
        round
            .iter()
            .enumerate()
            .map(|(n, stop)| stop.stays + stop.at.distance(round[(n + 1) % round.len()].at) / PACE)
            .sum()
    }

    /// Spec 0067: a round comes round.
    #[test]
    fn a_round_comes_round() {
        let round = a_round();
        let loops = whole(&round);

        for n in 0..50 {
            let t = n as f32 / 50.0 * loops;
            let (now, again) = (doing(&round, t), doing(&round, t + loops));

            assert!(
                now.at.distance(again.at) < 1e-3,
                "at {:.2} they are at {:?} and a round later at {:?}",
                t,
                now.at,
                again.at
            );
        }
    }

    /// Spec 0067: the legs run while walking and not while standing.
    ///
    /// **Both ways round.** A gait that is always on is a figure marching on
    /// the spot, and one that is never on is what this spec was written to
    /// replace, and either passes half of this on its own.
    #[test]
    fn the_legs_run_only_while_walking() {
        let round = a_round();
        let loops = whole(&round);
        let (mut still, mut going) = (0, 0);

        for n in 0..400 {
            let t = n as f32 / 400.0 * loops;
            let doing = doing(&round, t);
            // where they are a blink later says which they are doing, off
            // the positions rather than off the thing under test
            let moved = doing.at.distance(super::doing(&round, t + 0.01).at);

            if moved > 1e-4 {
                going += 1;
                assert!(doing.walked.is_some(), "no gait while walking at {:.2}", t);
            } else {
                still += 1;
                assert!(doing.walked.is_none(), "a gait while standing at {:.2}", t);
            }
        }

        assert!(still > 20 && going > 20, "{} still, {} going", still, going);
    }

    /// Spec 0067: a turn goes the short way round.
    #[test]
    fn a_turn_goes_the_short_way() {
        for (from, to, want) in [
            (3.0f32, -3.0f32, 0.283_185_3f32),
            (-3.0, 3.0, -0.283_185_3),
            (0.0, 1.0, 1.0),
            (0.0, -1.0, -1.0),
        ] {
            let got = shortest_turn(from, to);

            assert!(
                (got - want).abs() < 1e-4,
                "{} to {} turned by {} and not {}",
                from,
                to,
                got,
                want
            );
        }
    }

    /// Spec 0067: nobody teleports.
    ///
    /// **The one a corner could break.** A stay of nought is walked straight
    /// through, and a corner handled by skipping the leg rather than by
    /// walking it would put somebody at the far end of it in one frame.
    #[test]
    fn nobody_moves_faster_than_they_walk() {
        let round = a_round();
        let loops = whole(&round);
        let step = loops / 2_000.0;

        for n in 1..2_000 {
            let (was, now) = (
                doing(&round, step * (n - 1) as f32),
                doing(&round, step * n as f32),
            );
            let moved = was.at.distance(now.at);

            assert!(
                moved <= PACE * step * 1.01,
                "they moved {:.4} in {:.4} seconds, which is {:.2} a second",
                moved,
                step,
                moved / step
            );
        }
    }
    /// Spec 0055: the horn is the watchman's and nobody else's.
    ///
    /// **Because every one of them had it.** The ones already in Valhalla
    /// were drawn `Carved`, which is the whole kit, so a hall full of
    /// people each held Gjallarhorn. Jake saw it and said he thought that
    /// was just Heimdall.
    #[test]
    fn only_the_watchman_carries_the_horn() {
        assert!(Look::Carved.horn());
        assert!(!Look::Einherjar.horn());
        assert!(!Look::Guest.horn());

        // and both of the ones at the top of the climb are cut from a
        // block, which is what keeps them from reading as guests who
        // came outside
        assert!(Look::Carved.carved());
        assert!(Look::Einherjar.carved());
        assert!(!Look::Guest.carved());
    }

    use super::*;

    /// Spec 0033: a figure has a surface.
    ///
    /// **Because three things in this building have had none.** The candles,
    /// the clock dial and the fire's coals were all invisible at once,
    /// because a turned mesh with too few steps draws two points and no skin.
    #[test]
    fn a_figure_is_not_nothing() {
        for (what, profile) in [
            ("the torso", torso_profile as fn(f32) -> (f32, f32)),
            ("the head", head_profile as fn(f32) -> (f32, f32)),
            ("a thigh", thigh_profile as fn(f32) -> (f32, f32)),
            ("a shin", shin_profile as fn(f32) -> (f32, f32)),
            ("the neck", neck_profile as fn(f32) -> (f32, f32)),
            ("the cloak", cloak_profile as fn(f32) -> (f32, f32)),
            ("the helm", helm_profile as fn(f32) -> (f32, f32)),
            // and the things they carry, which are the same rule: spec
            // 0079 wrote a fourth of these in metres while the other
            // three were shapes, and it came out a tenth of a metre
            // across because the drawing scaled it by its own size twice
            ("a pail", pail_profile as fn(f32) -> (f32, f32)),
            ("a log", log_profile as fn(f32) -> (f32, f32)),
            ("a sack", sack_profile as fn(f32) -> (f32, f32)),
        ] {
            let mesh = crate::cellar::turned(16, 24, profile);

            assert!(
                mesh.vertices.len() > 64,
                "{} came out with {} points",
                what,
                mesh.vertices.len()
            );
            assert!(!mesh.indices.is_empty(), "{} has no triangles", what);

            // and it has width somewhere along it, rather than being a line
            let widest = (0..=40)
                .map(|step| profile(step as f32 / 40.0).1)
                .fold(0.0f32, f32::max);

            assert!(
                widest > 0.04,
                "{} is a wire, {:.3} at its widest",
                what,
                widest
            );

            // **And it is in metres.** Spec 0076. Every profile in this
            // file gives a body's own measurements and the drawing scales
            // them by how big this particular person is, which is a
            // number near one. A profile written normalised instead reads
            // as working until somebody scales it the way all the others
            // are scaled, and then it is a metre across. The neck was
            // that for an hour.
            let along = profile(1.0).0 - profile(0.0).0;

            assert!(
                widest < 0.8 && along.abs() < 1.4,
                "{} is {:.3} across and {:.3} long, which is not a part of \
                 anybody: this file's profiles are metres",
                what,
                widest,
                along.abs()
            );
        }
    }

    /// How far back the body reaches at a given distance out from its
    /// middle, which is the ellipse `TORSO_DEEP` makes of its section.
    fn torso_back(x: f32, wide: f32) -> f32 {
        let (across, through) = (wide * 0.5, wide * 0.5 * TORSO_DEEP);

        match x.abs() < across {
            true => through * (1.0 - (x / across).powi(2)).sqrt(),
            false => 0.0,
        }
    }

    /// Where the arm is at a fraction `f` of its length down from the
    /// shoulder: out from the middle, back from it, how thick, and
    /// how high off the floor.
    ///
    /// The same two bones the draw hangs, which both come off
    /// `limb_wide(1.0 - f)`: the thigh's profile reads
    /// `1 - KNEE_AT + v * KNEE_AT` with `v` falling from one at the
    /// joint, and the shin's `v * (1 - KNEE_AT)` picks up where it
    /// left off, so the two agree on one expression.
    /// **Turned by `arm_turn` and not by this writing the turn out
    /// again.** The first of these did write it out, with the lean's
    /// sign the way the doc described it rather than the way the code
    /// computed it, and passed on a figure whose arms were going
    /// through its own thighs. A test that builds its own model of
    /// the thing it is testing tests the model.
    /// Where up a thing drawn from `from` and `tall` metres long a
    /// height off the floor falls, for this build.
    ///
    /// **Because `plumb` puts every height through `build.tall`.** These
    /// comparisons read an arm's height off the floor and asked where up
    /// an unscaled torso it was, so a tall build's arm was read against
    /// a standard body: out by eight centimetres at the ends of the
    /// spread, and in the direction that says there is more clearance
    /// than there is.
    /// A point of the cloak on nobody in particular, in this wind.
    fn cloak_blown(u: f32, v: f32, lean: f32, toward: f32) -> glam::Vec3 {
        cloak_worn(
            u,
            v,
            &Wearing {
                lean,
                toward,
                ..Wearing::nobody()
            },
        )
    }

    fn up_from(y: f32, from: f32, tall: f32, build: &Build) -> f32 {
        (y - from * build.tall) / (tall * build.tall)
    }

    fn arm_at(f: f32, build: &Build) -> (f32, f32, f32, f32) {
        // the walker's own right, the way they face, and no swing:
        // an arm at rest, which is what every clearance here is about
        let (at, thick) = arm_down(build, 0.0, 0.0, 1.0, f);

        (at.x, at.z, thick, at.y)
    }

    /// Spec 0335: an arm leans away from the body, not across it.
    ///
    /// **The one line that would have caught the sign.** Everything
    /// else here asks whether an arm clears the body at some height,
    /// and every one of them passed while the arms hung inside the
    /// coat, because they were all reading the same wrong model. This
    /// asks the question the constant's own name asks: is the wrist
    /// further out than the shoulder it hangs from.
    #[test]
    fn an_arm_leans_away_from_the_body() {
        for seed in 0..400usize {
            let build = built(seed);
            let (shoulder, ..) = arm_at(0.0, &build);
            let (wrist, ..) = arm_at(1.0, &build);

            assert!(
                wrist > shoulder + 0.03,
                "build {} hangs its shoulder {:.4} out and its wrist {:.4}, so the \
                 arm leans {} the body",
                seed,
                shoulder,
                wrist,
                match wrist < shoulder {
                    true => "across",
                    false => "straight down",
                }
            );
        }
    }

    /// Spec 0075: and the coat holds the legs swinging inside it.
    ///
    /// **A lathe cannot do this and nobody had asked it to.** Jake,
    /// 2026-12-27: *the thighs move through the shirt.* The thigh hangs
    /// `LEGS_APART` off the middle and swings 0.42 of a radian, so at
    /// the hem it wants 0.126 either way of the middle line; a section
    /// shaped like a chest has 0.1225 at its deepest and four fifths of
    /// that out where the leg is. The leg stood a quarter of the
    /// garment's depth outside it, from the hem up to a third of the
    /// way to the belt, and had done since long before any of this
    /// week's reshaping.
    #[test]
    fn the_coat_holds_a_swinging_leg() {
        for seed in 0..100usize {
            let build = built(seed);

            for n in 0..=60 {
                let walked = n as f32 / 60.0 * STEP * 2.0;
                let angle = hip(walked, 0);
                let (sin, cos) = angle.sin_cos();

                // down the bone, and round it
                for k in 0..=20 {
                    let (down, wide) = thigh_profile(k as f32 / 20.0);
                    let round = wide * 0.5 * build.wide;

                    for m in 0..32 {
                        let about = m as f32 / 32.0 * std::f32::consts::TAU;
                        let (x, y0, z0) = (
                            LEGS_APART * build.wide + round * about.cos(),
                            down * build.tall,
                            round * about.sin(),
                        );
                        // the hip the draw hangs it from, which is a
                        // share of this build's own height like every
                        // other
                        let y = LEG_TALL * build.tall + y0 * cos - z0 * sin;
                        let z = y0 * sin + z0 * cos;
                        let v = up_from(y, TORSO_FROM, TORSO_TALL, &build);

                        // below the hem there is no coat to be inside
                        if !(HEM_AT..=1.0).contains(&v) {
                            continue;
                        }

                        let coat = torso_profile(v).1 * 0.5 * build.girth;
                        let how = torso_square(v);
                        let out = (x / coat).abs().powf(how)
                            + (z / (coat * torso_deep(v))).abs().powf(how);

                        assert!(
                            out <= 1.0,
                            "build {} puts a leg {:.3} of the way out through its coat \
                             at {:.3} up, with its hip at {:.3}",
                            seed,
                            out.powf(1.0 / how),
                            y,
                            angle
                        );
                    }
                }
            }
        }
    }

    /// Spec 0335: and the shoulder stands proud of the chest.
    ///
    /// **Because nothing held the arm from the other side.**
    /// `an_arm_hangs_against_the_body` caps how far out a shoulder may
    /// sit so that it touches, and that was the only thing with an
    /// opinion: an arm fully buried in the chest passed it, which for
    /// a year is what every figure here had. The torso was 0.45 across
    /// at the arm and the arm reached 0.2275, so three millimetres of
    /// it was outside the body.
    #[test]
    fn a_shoulder_stands_proud_of_the_chest() {
        for seed in 0..400usize {
            let build = built(seed);
            let (out, _, round, y) = arm_at(0.0, &build);
            let v = up_from(y, TORSO_FROM, TORSO_TALL, &build).clamp(0.0, 1.0);
            let chest = torso_profile(v).1 * 0.5 * build.girth;

            // a centimetre and a half, which is a shoulder you can see
            // at the distance the village is walked past at
            assert!(
                out + round > chest + 0.015,
                "build {} reaches {:.4} out at the shoulder on a chest of {:.4}",
                seed,
                out + round,
                chest
            );
        }
    }

    /// Spec 0335: and the hand it ends in is clear of the thigh.
    ///
    /// **An arm that leans the wrong way ends in somebody's leg.** The
    /// wrist came in to 0.142 of the middle with a hand 0.085 across,
    /// so its inner edge was at 0.0995 and the thigh's outer at 0.153:
    /// four and a half centimetres of hand inside the trousers, which
    /// is half of it. Jake, 2026-12-27, off a clip.
    #[test]
    fn a_hand_hangs_clear_of_the_thigh() {
        for seed in 0..400usize {
            let build = built(seed);
            let (out, ..) = arm_at(1.0, &build);
            let hand = out - HAND_WIDE * 0.5 * build.wide;
            let thigh = (LEGS_APART + thigh_profile(1.0).1 * 0.5) * build.wide;

            assert!(
                hand > thigh,
                "build {} brings its hand in to {:.4} and its thigh out to {:.4}",
                seed,
                hand,
                thigh
            );
        }
    }

    /// Spec 0335: an arm stands clear of the body behind it.
    ///
    /// **Out of plumb was not the fault and nearly fixed the wrong
    /// thing.** The arm did stand two and a half centimetres proud of
    /// the coat across, which looked like enough until the arms were
    /// painted magenta and shot from behind: two thin crescents
    /// hugging the silhouette, with the coat drawn over all the rest.
    /// The torso is `TORSO_DEEP` as deep as it is wide, so at the
    /// arm's own distance from the middle the coat still reaches
    /// further back than the arm did, and from behind there was
    /// nothing to see.
    #[test]
    fn an_arm_hangs_behind_the_chest() {
        for seed in 0..400usize {
            let build = built(seed);

            // from a tenth of the way down, the shoulder itself being
            // the one part meant to be buried: that is the deltoid,
            // and `an_arm_hangs_against_the_body` holds it there
            for n in 1..=10 {
                let f = n as f32 / 10.0;
                let (out, back, round, y) = arm_at(f, &build);
                let v = up_from(y, TORSO_FROM, TORSO_TALL, &build).clamp(0.0, 1.0);
                let coat = torso_back(out, torso_profile(v).1 * build.girth);

                assert!(
                    back + round > coat + 0.01,
                    "build {} has its arm reaching {:.4} back at {:.1} down it and \
                     the coat {:.4}, so there is nothing of it to see from behind",
                    seed,
                    back + round,
                    f,
                    coat
                );
            }
        }
    }

    /// Spec 0335: and there is daylight between the two below the elbow.
    #[test]
    fn an_arm_clears_the_waist_below_the_elbow() {
        for seed in 0..400usize {
            let build = built(seed);

            for n in 6..=10 {
                let f = n as f32 / 10.0;
                let (out, _, round, y) = arm_at(f, &build);
                let v = up_from(y, TORSO_FROM, TORSO_TALL, &build).clamp(0.0, 1.0);
                let body = torso_profile(v).1 * 0.5 * build.girth;

                assert!(
                    out - round > body,
                    "build {} has its arm starting {:.4} out at {:.1} down it and \
                     the body reaching {:.4}, so the two are one shape",
                    seed,
                    out - round,
                    f,
                    body
                );
            }
        }
    }

    /// Spec 0075: an arm hangs against the body rather than beside it.
    ///
    /// **The one number that made the figures look pinned together.** The
    /// shoulder hung from the top of the torso, which is where the lathe
    /// has already come in to let a neck through, so there was daylight
    /// between every arm and the body it belonged to.
    #[test]
    fn an_arm_hangs_against_the_body() {
        // where on the torso the shoulder is, as a share of its height
        let v = (ARM_FROM - TORSO_FROM) / TORSO_TALL;
        let torso = torso_profile(v).1 * 0.5;
        // an arm is the limb table scaled thin, and the joint is its top
        let arm = limb_wide(1.0) * ARM_THIN * 0.5;

        assert!(
            ARMS_APART <= torso + arm,
            "a shoulder sits {:.3} out and the body reaches {:.3} there, so \
             the arm hangs {:.3} clear of it",
            ARMS_APART,
            torso + arm,
            ARMS_APART - torso - arm
        );

        // and it is where the body is widest, not merely wide enough
        let widest = (0..=100)
            .map(|step| torso_profile(step as f32 / 100.0).1)
            .fold(0.0f32, f32::max);

        assert!(
            torso_profile(v).1 > widest * 0.98,
            "the body is {:.3} at the shoulder and {:.3} at its widest",
            torso_profile(v).1,
            widest
        );
    }

    /// Spec 0076: a neck fills the hole in the top of the shoulders.
    ///
    /// **The hole is what a lathe's open end is**, and what shows through
    /// it is the inside of the far wall of the torso. Every figure in this
    /// building wore a pale disc on its shoulders for want of this.
    #[test]
    fn a_neck_fills_the_hole_in_the_shoulders() {
        let hole = torso_profile(1.0).1;
        let base = (0..=100)
            .map(|step| neck_profile(step as f32 / 100.0).1)
            .fold(0.0f32, f32::max);

        assert!(
            base > hole,
            "the shoulders open {:.3} across and the neck is {:.3} at its \
             widest, so you see into the body round it",
            hole,
            base
        );
    }

    /// Spec 0076: and it runs into both of the things it joins.
    ///
    /// **Which it did not, by four centimetres.** Its height was handed to
    /// a scale, which multiplied it by the `TORSO_TALL` the mesh already
    /// was, so the neck came out 0.08 instead of 0.13 and started above
    /// the shoulders rather than inside them.
    #[test]
    fn a_neck_reaches_the_shoulders_and_the_head() {
        let foot = NECK_FROM - NECK_SUNK;
        // asked of the mesh rather than of the sum, because the mesh is
        // what gets drawn
        let head = foot + neck_profile(1.0).0;

        assert!(
            foot < NECK_FROM,
            "the neck starts at {:.3} and the shoulders end at {:.3}",
            foot,
            NECK_FROM
        );
        assert!(
            head > HEAD_FROM,
            "the neck ends at {:.3} and the head starts at {:.3}, so there \
             is {:.3} of nothing between them",
            head,
            HEAD_FROM,
            HEAD_FROM - head
        );
    }

    /// Spec 0075: and the torso shuts at the bottom rather than tapering
    /// to a point.
    ///
    /// **Because what it closes to is not out of sight.** The line that
    /// said so assumed the legs hid it, and the legs stand `LEGS_APART`
    /// either side with a clear view up between them.
    #[test]
    fn a_torso_is_not_a_cone_at_the_bottom() {
        let hips = torso_profile(0.10).1;

        assert!(
            torso_profile(0.03).1 > hips * 0.85,
            "a thirtieth of the way up the torso is {:.3} of {:.3} wide, \
             which is a point between the legs",
            torso_profile(0.03).1,
            hips
        );
    }

    /// Spec 0033: a head is about a seventh of somebody, and it is domed.
    ///
    /// **Both of these made it read as a mannequin.** The head ran from 0.66
    /// of the way up to the crown, which is a fifth of the figure and a
    /// doll's proportion, and it closed to a point over the last twentieth,
    /// which is a hood rather than a skull. Jake walked up to one and said
    /// so twice.
    #[test]
    fn a_head_is_a_seventh_of_somebody_and_it_is_domed() {
        // read off the profiles rather than the constants, which is what is
        // actually drawn and is also the only way to ask a question whose
        // answer is not already in the source
        let head = HEAD_FROM + head_profile(1.0).0;
        let skull = head_profile(1.0).0;
        let torso = TORSO_FROM + torso_profile(1.0).0;
        let leg = -(thigh_profile(0.0).0 + shin_profile(0.0).0);

        assert!(
            (head / skull) > 6.0 && (head / skull) < 9.0,
            "a head is one {:.1}th of the figure",
            head / skull
        );

        // domed: near the crown it is still carrying width, where a cone
        // would have run out of it
        let widest = (0..=40)
            .map(|step| head_profile(step as f32 / 40.0).1)
            .fold(0.0f32, f32::max);

        assert!(
            head_profile(0.9).1 > widest * 0.4,
            "the top of the head is a point: {:.3} against {:.3} at its widest",
            head_profile(0.9).1,
            widest
        );

        // and the parts stack into one body rather than leaving a gap
        assert!(
            TORSO_FROM < leg,
            "the torso starts above the top of the legs"
        );
        // **The head used to have to overlap the torso, because there was
        // nothing between them.** It sat three centimetres into the
        // shoulders and this line said so. Putting the shoulder where a
        // shoulder goes opened a gap, so there is a neck now and what has to
        // hold is that the neck closes it at both ends.
        // consts, so this is a compile-time truth stated where a reader of
        // this test looks for it
        const _: () = assert!(NECK_TALL > 0.02);
        assert!(
            (NECK_FROM - torso).abs() < 1e-5,
            "the neck starts at {:.3} and the torso ends at {:.3}, so there \
             is a gap at the collar",
            NECK_FROM,
            torso
        );
        assert!(
            (HEAD_FROM - (NECK_FROM + NECK_TALL)).abs() < 1e-5,
            "the head starts at {:.3} and the neck ends at {:.3}, so the head \
             floats",
            HEAD_FROM,
            NECK_FROM + NECK_TALL
        );
        const _: () = assert!(NECK_WIDE < HEAD_WIDE);
        assert!(
            (head - TALL).abs() < 1e-5,
            "the figure comes out {:.3} tall rather than {:.3}",
            head,
            TALL
        );
    }

    /// Spec 0033: a coat, trousers and a head, and no two the same.
    ///
    /// One colour from crown to toe is a mannequin by definition: a single
    /// material in the shape of a person is what a shop window dresses.
    #[test]
    fn nobody_is_one_colour_from_crown_to_toe() {
        // **Every pair, not every index.** The three lists were read
        // side by side and asked whether entry `n` of one matched entry
        // `n` of the next, which only ever held because one remainder
        // picked all three. They are seven, six and eight now and each
        // comes off its own hash, so any coat can meet any trousers.
        for coat in crate::aim::COATS {
            for trousers in crate::aim::TROUSERS {
                assert_ne!(coat, trousers, "somebody is one colour below the neck");
            }

            for head in crate::aim::HEADS {
                assert_ne!(coat, head, "somebody's head is the colour of their coat");
            }
        }

        // and a corridor of them is not one person repeated
        for list in [
            &crate::aim::COATS[..],
            &crate::aim::TROUSERS[..],
            &crate::aim::HEADS[..],
        ] {
            for (n, one) in list.iter().enumerate() {
                for other in list.iter().skip(n + 1) {
                    assert_ne!(one, other, "two of one list are the same colour");
                }
            }
        }
    }

    /// And a foot only leaves the floor while it is swinging forward.
    ///
    /// A foot up at the back of its swing is somebody being dragged.
    #[test]
    fn a_foot_lifts_only_on_the_way_forward() {
        for leg in 0..2 {
            for step in 0..=400 {
                let walked = step as f32 / 400.0 * STEP * 2.0;
                let (_, up) = ankle(walked, leg);

                assert!(up > -1e-4, "a foot is {:.4} under the floor", up);

                // a centimetre, which is clear of the floor rather than
                // the heel settling back onto it at the plant
                if up > 0.01 {
                    let then = foot_fore(walked + 1e-4, leg);
                    let now = foot_fore(walked, leg);

                    assert!(
                        then >= now - 1e-6,
                        "a foot is up while it is going backwards"
                    );
                }
            }
        }
    }

    /// Spec 0046: a leg is not a log.
    ///
    /// **Twice from Jake at a metre**, 2026-12-20 and again 2026-12-27:
    /// *the legs look like logs.* A log is what a turned profile makes
    /// unless the profile says otherwise, and this one barely did: the
    /// ankle narrowed over the bottom twentieth of the leg, which
    /// `lidded` then rounded off into the dome that sat on the plank
    /// the foot was.
    ///
    /// Three things are a leg and not a trunk, and this holds all
    /// three: the ankle is far narrower than the calf, the narrowing
    /// takes a stretch you can see rather than a chamfer, and the whole
    /// limb is deeper than it is across.
    #[test]
    fn a_leg_is_not_a_log() {
        let along = |v: f32| shin_profile(v);
        let (mut calf, mut at) = (0.0f32, 0.0f32);

        for n in 0..=100 {
            let v = n as f32 / 100.0;

            if along(v).1 > calf {
                (calf, at) = (along(v).1, v);
            }
        }

        let ankle = along(0.0).1;

        assert!(
            ankle < calf * 0.5,
            "the ankle is {:.3} against a calf of {:.3}, which is a pipe",
            ankle,
            calf
        );
        // halfway between the two, a third of the way up the shin or
        // higher: a chamfer at the very bottom is not an ankle
        let half = (ankle + calf) * 0.5;
        let where_half = (0..=100)
            .map(|n| n as f32 / 100.0)
            .find(|v| along(*v).1 >= half)
            .expect("the shin reaches its own middle width somewhere");

        assert!(
            where_half > 0.25,
            "the shin is already half way to its calf {:.0} per cent up, so \
             the ankle is a chamfer and not an ankle",
            where_half * 100.0
        );
        assert!(
            at > 0.35 && at < 0.85,
            "the calf is widest {:.0} per cent up the shin",
            at * 100.0
        );
        // and the section it is cut in, since a round one is a lathe's
        // and a leg's is not
        let (across, through) = (calf * 0.5, calf * 0.5 * LEGS_DEEP);

        assert!(
            through > across * 1.15,
            "the calf is {:.3} across and {:.3} through, which is turned",
            across,
            through
        );
    }

    /// Spec 0046: and the foot under it is a foot.
    ///
    /// **What was there was one box**, flat on top and the same
    /// thickness from heel to toe. Nothing at the bottom of the leg
    /// said which end of it was the end.
    #[test]
    fn a_foot_stands_on_its_sole_and_falls_away_to_a_toe() {
        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);

        for n in 0..=40 {
            for m in 0..=40 {
                let at = foot_point(n as f32 / 40.0, m as f32 / 40.0);

                lowest = lowest.min(at.y);
                highest = highest.max(at.y);
            }
        }

        assert!(
            lowest.abs() < 1e-5,
            "the sole is {:.4} off the ground all the way along",
            lowest
        );

        // the ankle, where the shin comes down, and the two ends
        let ankle = FOOT_BACK / FOOT_LONG;
        let (_, wide, instep) = foot_profile(ankle);
        let toe = foot_profile(0.88).2;
        let heel = foot_profile(0.05).2;

        assert!(
            (instep - highest).abs() < 0.01,
            "the foot is highest at {:.3} and the instep is {:.3}, so the \
             top of it is not where the leg comes down",
            highest,
            instep
        );
        assert!(
            toe < instep * 0.55,
            "the toe stands {:.3} against an instep of {:.3}, which is a plank",
            toe,
            instep
        );
        assert!(
            heel > toe * 1.5,
            "the heel stands {:.3} and the toe {:.3}",
            heel,
            toe
        );
        assert!(
            FOOT_LONG > wide * 2.5,
            "a foot {:.3} long and {:.3} wide is not a foot",
            FOOT_LONG,
            wide
        );

        // and the shin comes down inside it rather than resting on it
        let shin = shin_profile(0.0).1 * 0.5;

        assert!(
            shin * 2.0 < wide,
            "the ankle is {:.3} across and the foot is {:.3} where it meets \
             it, so the leg stands on the foot rather than in it",
            shin * 2.0,
            wide
        );
        assert!(
            instep > shin * LEGS_DEEP,
            "the instep is {:.3} high and the shin comes down {:.3} deep, so \
             the end of the leg shows below the foot's top",
            instep,
            shin * LEGS_DEEP
        );
    }

    /// Spec 0046: a planted foot does not move.
    ///
    /// **The one the old gait could not pass.** A foot slid by a sine is
    /// only ever momentarily still, so every figure in this building skated.
    /// Through the stance the body travels a step and the foot travels a
    /// step backwards against it, at the same rate, so the ground it stands
    /// on never changes.
    #[test]
    fn a_planted_foot_does_not_slide() {
        let mut worst: f32 = 0.0;
        let was = 0.2 * STEP + foot_fore(0.2 * STEP, 0);

        for step in 0..=200 {
            // inside one stance, away from the handover at either end
            let walked = (0.2 + 0.6 * step as f32 / 200.0) * STEP;

            assert!(planted(walked, 0), "leg nought is not in its stance");

            worst = worst.max((walked + foot_fore(walked, 0) - was).abs());
        }

        assert!(worst < 1e-4, "a planted foot moved {:.4} metres", worst);
    }

    /// **Its control:** the sine this replaces does slide, and by a lot.
    #[test]
    fn a_slid_foot_does_not_stay_put() {
        // what the old one did: a foot swung 0.34 either side on a sine,
        // a whole cycle to the step rather than to the pair of them
        let slid = |walked: f32| walked + (walked / STEP * std::f32::consts::TAU).sin() * 0.34;

        let was = slid(0.2 * STEP);
        let mut worst: f32 = 0.0;

        for step in 0..=200 {
            let walked = (0.2 + 0.6 * step as f32 / 200.0) * STEP;

            worst = worst.max((slid(walked) - was).abs());
        }

        assert!(
            worst > 0.1,
            "the slide only moved a foot {:.3} metres, so this proves nothing",
            worst
        );
    }

    /// Spec 0046: a limb hangs from its joint, so turning it leaves the
    /// joint where it is.
    #[test]
    fn a_limb_never_leaves_its_joint() {
        for (what, profile) in [
            ("a thigh", thigh_profile as fn(f32) -> (f32, f32)),
            ("a shin", shin_profile as fn(f32) -> (f32, f32)),
        ] {
            assert!(
                profile(1.0).0.abs() < 1e-6,
                "{} tops out {:.3} off its own origin",
                what,
                profile(1.0).0
            );

            // and the whole of it hangs below, so nothing of it is above
            // the joint to swing out of the body
            for step in 0..=40 {
                let v = step as f32 / 40.0;

                assert!(
                    profile(v).0 <= 1e-6,
                    "{} reaches {:.3} above its joint",
                    what,
                    profile(v).0
                );
            }
        }
    }

    /// **Its control:** the lathe this replaces stood on its own foot, so
    /// turning it about its origin took the hip with it.
    #[test]
    fn a_limb_stood_on_its_foot_comes_away_from_the_body() {
        // the profile as it was: nought at the foot, the whole length up,
        // turned by the widest a straight leg gets, which is half a step
        // under a leg this long
        let was = |v: f32| v * LEG_TALL;
        let swung = (STEP * 0.5 / LEG_TALL).asin();
        let moved = was(1.0) * swung.sin();

        assert!(
            moved > 0.2,
            "turning the old leg by {:.3} moved its hip {:.3} metres, which is not enough to see",
            swung,
            moved
        );
    }

    /// Spec 0046: a knee bends through the swing and an elbow through the
    /// stance, and neither of them ever goes past straight.
    ///
    /// They are the same pair of meshes at two sizes, so which half of the
    /// cycle each bends in, and which way, is the whole of what tells an arm
    /// from a leg.
    #[test]
    fn a_knee_and_an_elbow_bend_in_opposite_halves() {
        for leg in 0..2 {
            for step in 0..=400 {
                let walked = step as f32 / 400.0 * STEP * 2.0;
                let (knee, elbow) = (knee(walked, leg), elbow(walked, leg));

                assert!(knee >= 0.0, "a knee bent {:.3} past straight", knee);
                assert!(elbow >= 0.0, "an elbow bent {:.3} past straight", elbow);

                if planted(walked, leg) {
                    assert!(knee < 1e-6, "a knee is bent while the foot is down");
                } else {
                    assert!(elbow < 1e-6, "an elbow is bent while the leg swings");
                }
            }

            // and both of them do bend, which the three above would pass
            // just as happily if neither ever did
            let swinging = STEP * (1.5 - leg as f32);
            let standing = STEP * (0.5 - leg as f32);

            assert!(
                knee(swinging.rem_euclid(STEP * 2.0), leg) > 0.5,
                "the knee never bends"
            );
            assert!(
                elbow(standing.rem_euclid(STEP * 2.0), leg) > 0.25,
                "the elbow never bends"
            );
        }
    }

    /// Spec 0046: the hips rise and fall twice a stride.
    ///
    /// Highest when the leg under them is upright, lowest at either end of
    /// its stance. The second assertion is the control: a body held at one
    /// height passes the first and fails this.
    #[test]
    fn the_hips_rise_twice_a_stride() {
        let high = hips(STEP * 0.5);
        let low = hips(0.0);

        assert!(
            (high - LEG_TALL).abs() < 1e-5,
            "the hips are {:.4} at mid stance rather than a leg's length",
            high
        );
        assert!(
            high - low > 0.03,
            "the hips only move {:.4} metres, which nobody can see",
            high - low
        );

        // twice over a stride of two steps, which is once a step
        for step in 0..=100 {
            let walked = step as f32 / 100.0 * STEP;

            assert!(
                (hips(walked) - hips(walked + STEP)).abs() < 1e-5,
                "the two steps of a stride are not the same height"
            );
            assert!(
                hips(walked) <= high + 1e-5 && hips(walked) >= low - 1e-5,
                "the hips went outside their own swing"
            );
        }
    }

    /// Spec 0033: and the legs swap rather than hold still.
    #[test]
    fn the_legs_swap() {
        let mut swapped = 0;
        let mut was = hip(0.0, 0) - hip(0.0, 1);

        for step in 1..=200 {
            // five strides of walking, so there are swaps to count
            let walked = step as f32 / 200.0 * STEP * 10.0;
            let now = hip(walked, 0) - hip(walked, 1);

            if now.signum() != was.signum() && now.abs() > 1e-6 {
                swapped += 1;
            }

            was = now;
        }

        assert!(
            swapped > 4,
            "the legs swapped {} times in five strides",
            swapped
        );
    }

    /// The chin that shows is where the head comes out of the neck.
    ///
    /// **Which is a fifth of the way up it and not the bottom.** The
    /// lathe's section is circular, so everything below the height where
    /// the head is as wide as the neck is a cone inside the neck's
    /// cylinder, and none of it is ever drawn. Measuring the face from
    /// the bottom of the mesh put the base of the nose at the throat.
    #[test]
    fn the_chin_that_shows_is_where_the_head_comes_out_of_the_neck() {
        let jaw = super::head_profile(super::CHIN_AT).1;

        assert!(
            (jaw - super::NECK_WIDE).abs() < 0.004,
            "the head is {:.4} across at the chin and the neck is {:.4}",
            jaw,
            super::NECK_WIDE
        );
    }

    /// And the face is laid out on the part of the head that shows.
    ///
    /// **The canon's thirds, give or take.** The eye line is halfway up a
    /// head, the base of the nose halfway again to the chin, and the
    /// mouth halfway again to that. None of the three is exact on a face
    /// with a moustache to leave room for, so each is held to a tolerance
    /// rather than written as a sum.
    #[test]
    fn the_face_is_laid_out_on_the_part_of_the_head_that_shows() {
        for (what, at, canon, slack) in [
            (
                "the base of the nose",
                super::NOSE_FROM,
                (super::CHIN_AT + super::EYE_UP) * 0.5,
                0.03,
            ),
            (
                "the mouth",
                super::MOUTH_UP,
                (super::CHIN_AT + super::NOSE_FROM) * 0.5,
                0.03,
            ),
            ("the root of the nose", super::NOSE_TO, super::BROW_UP, 0.03),
        ] {
            assert!(
                (at - canon).abs() < slack,
                "{} is at {:.3} where the canon puts it at {:.3}",
                what,
                at,
                canon
            );
        }
    }

    /// A brow shows along its whole length.
    ///
    /// **Thicker than the face bulges past its own chord.** The bar lies
    /// on the chord between its two ends, so the cheek in the middle of
    /// it stands a little in front of that line; anything thinner than
    /// twice the bulge and the middle of the brow is inside the head,
    /// which is a brow in two halves.
    #[test]
    fn a_brow_shows_along_its_whole_length() {
        let face = super::head_profile(super::BROW_UP).1;
        let (near, far) = (
            super::BROW_APART * 0.5 * face,
            super::BROW_WIDE * 0.5 * face,
        );
        let (chord, _) = super::laid_across(super::BROW_UP, near, far);
        let bulge = super::face_at(super::BROW_UP, (near + far) * 0.5) - chord;

        assert!(
            super::BROW_OUT * 0.5 > bulge,
            "a brow stands {:.4} off its chord and the cheek bulges {:.4} past it",
            super::BROW_OUT * 0.5,
            bulge
        );
    }

    /// The carved skull is the lathe's own egg.
    ///
    /// **Which is the whole of why the rest of the face lands.** Every
    /// brow, eye and lip is laid at a depth `skull_at` works out off
    /// `head_profile`, and that is only where the head is if the thing
    /// drawn agrees. The first carve took the ellipse at full
    /// `HEAD_WIDE` and left the jaw taper out of it, so the skull was
    /// two and a half millimetres fatter than the lathe all the way
    /// round: the hair scalloped, and every chip on the face sank into
    /// it. Nothing in the picture said two and a half millimetres; what
    /// it said was that a carved head looks worse.
    #[test]
    fn the_carved_skull_is_the_lathes_own_egg() {
        for step in 1..20 {
            let up = step as f32 / 20.0;
            let y = up * super::HEAD_TALL;
            // across, where the lathe says the rim is
            let rim = super::head_profile(up).1 * 0.5;
            // and through, where `skull_at` says the face is
            let deep = super::skull_at(up, 0.0);

            for (which, at) in [
                ("across", glam::vec3(rim, y, 0.0)),
                ("through", glam::vec3(0.0, y, -deep)),
            ] {
                let off = super::skull_field(at);

                assert!(
                    off.abs() < 0.0015,
                    "{} the way up, {which}, the lathe's surface is {:.4} from the carved one",
                    up,
                    off
                );
            }
        }
    }

    /// `face_at` answers about the head and not about the skull.
    ///
    /// **The two differ by the features and nothing else, and that is
    /// the point.** Off them a march into the field has to give the
    /// ellipse back, or everything laid on a face moves for no reason.
    /// On the nose the ellipse is wrong by two centimetres, which is the
    /// one place on a head where a thing laid at the wrong depth ends up
    /// inside it.
    ///
    /// **Asked over the whole face rather than at named places.** A list
    /// of points that are off every feature is a list that goes stale
    /// the next time one moves, and it went stale twice while this spec
    /// was being written. What is actually true is the shape: nothing is
    /// cut into the skull, a good deal of the face still is the skull,
    /// and the furthest thing out is the nose.
    #[test]
    fn face_at_asks_the_head_and_not_the_skull() {
        let loose = super::TOUCHING * 3.0;
        let (mut flat, mut all, mut most) = (0, 0, (0.0f32, 0.0f32));

        for up in 1..40 {
            let up = 0.18 + (0.88 - 0.18) * up as f32 / 40.0;

            for across in 0..6 {
                let across = super::head_profile(up).1 * 0.5 * across as f32 / 7.0;
                let (face, skull) = (super::face_at(up, across), super::skull_at(up, across));

                assert!(
                    face > skull - loose,
                    "at {:.3} by {:.3} the face is {:.4}, cut into a skull at {:.4}",
                    up,
                    across,
                    face,
                    skull
                );

                all += 1;
                flat += u32::from(face - skull < loose);

                if across == 0.0 && face - skull > most.1 {
                    most = (up, face - skull);
                }
            }
        }

        assert!(
            flat * 3 > all,
            "only {} of {} places on this face are the skull's own surface",
            flat,
            all
        );
        assert!(
            (most.0 - super::NOSE_FROM).abs() < 0.05 && most.1 > 0.015,
            "the furthest the midline reaches is {:.4} at {:.3}, and the nose is at {:.3}",
            most.1,
            most.0,
            super::NOSE_FROM
        );
    }

    /// And the nose stops level at the nostrils.
    ///
    /// **Because a rod has a round end and a nose does not.** The ridge
    /// is a tapered rod, whose lower cap is a half-egg `NOSE_WIDE`
    /// across hanging below its own base: it reached `MOUST_UP`, so a
    /// moustache laid on the face came out two centimetres clear of it,
    /// off the side of the nose.
    #[test]
    fn the_nose_stops_level_at_the_nostrils() {
        // the lip of face between the upper lip and the middle of the
        // moustache, which is the band the rod's round end hung into
        let under =
            super::MOUTH_UP + (super::MOUTH_TALL * 0.5 + super::LIP_TALL) / super::HEAD_TALL;

        for step in 0..=8 {
            let up = under + (super::MOUST_UP - under) * step as f32 / 8.0;
            let proud = super::face_at(up, 0.0) - super::skull_at(up, 0.0);

            assert!(
                proud < 0.002,
                "{:.3} up the head, under the nostrils at {:.3}, the face stands {:.4} off \
                 the skull",
                up,
                super::NOSE_FROM,
                proud
            );
        }
    }

    /// A cap of hair covers the skull between its own facets.
    ///
    /// **A radius is not a cover.** `the_hair_sits_outside_the_head_all_the_way_round`
    /// compares the two profiles, which is true of the circles and not
    /// of the polygons turned from them: a cap's facet runs the chord
    /// between its corners, so its middle is `cos(pi / sides)` of the
    /// radius. Against a lathe of the same count that never showed,
    /// because the skull's facets fell in the same places. Against a
    /// carved skull, which is the true ellipse, every facet midpoint is
    /// a notch of skin through the hairline.
    #[test]
    fn a_cap_covers_the_skull_between_its_own_facets() {
        let middle = (std::f32::consts::PI / super::HAIR_SIDES as f32).cos();

        for (cut, (from, _)) in super::CUTS.iter().enumerate() {
            for step in 0..=20 {
                let v = step as f32 / 20.0;
                let up = from + v * (1.0 - from);
                let skull = super::head_profile(up).1;
                let hair = super::hair_profile(cut, v).1;

                assert!(
                    hair * middle >= skull,
                    "cut {} at {:.2}: a cap {:.4} across runs {:.4} at its facets, over a \
                     skull {:.4} across",
                    cut,
                    up,
                    hair,
                    hair * middle,
                    skull
                );
            }
        }
    }

    /// And the head is carved inside its own box.
    ///
    /// **Or the nose is clipped off flat by the edge of the grid**,
    /// which is a thing that leaves no error behind it and looks like a
    /// decision somebody made.
    #[test]
    fn the_head_is_carved_inside_its_own_box() {
        let (low, high) = super::head_box();
        let cut = blitzkit::mesh::MeshData::carved(low, high, super::HEAD_APART, super::head_field);
        let (mut least, mut most) = (glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));

        for vertex in &cut.vertices {
            let at = glam::Vec3::from(vertex.position);

            least = least.min(at);
            most = most.max(at);
        }

        let clear = super::HEAD_APART;

        assert!(
            least.cmpgt(low + clear).all() && most.cmplt(high - clear).all(),
            "a head carved in {:?} .. {:?} reaches {:?} .. {:?}",
            low,
            high,
            least,
            most
        );
    }

    /// How far off the skull a thing has to stand to be a feature.
    ///
    /// Two millimetres, which is what the carve can hold at
    /// [`HEAD_APART`] and what reads at the one place anybody is close
    /// enough to look.
    const SHOWS: f32 = 0.002;

    /// A ridge stands over each eye, and the forehead over it does not.
    ///
    /// **Both halves, because either alone is met by a fatter head.** A
    /// brow ridge is a shelf, and a shelf is a thing that stops.
    #[test]
    fn a_brow_ridge_stands_over_each_eye_and_stops() {
        let wide = super::head_profile(super::BROW_UP).1;
        let along = (super::BROW_APART + super::BROW_WIDE) * 0.25 * wide;

        for hand in [-1.0f32, 1.0] {
            let on = super::face_at(super::BROW_UP, hand * along)
                - super::skull_at(super::BROW_UP, hand * along);

            assert!(
                on > SHOWS,
                "over the eye the brow stands {:.4} off the skull",
                on
            );

            let over = super::face_at(super::BROW_UP + 0.14, hand * along)
                - super::skull_at(super::BROW_UP + 0.14, hand * along);

            assert!(
                over < SHOWS,
                "the forehead over it stands {:.4} off the skull as well",
                over
            );
        }
    }

    /// A cheekbone runs out and up across the face.
    ///
    /// **And what it does is divide one**, so the test is that the face
    /// under it falls back. Everything over a cheekbone takes the light
    /// and everything under it goes away, which is why a face without
    /// one reads as a balloon however many parts are stuck on it.
    #[test]
    fn a_cheekbone_runs_out_across_the_face_and_the_cheek_under_it_falls_back() {
        let out = super::head_profile(super::CHEEK_TO).1 * 0.5 * 0.86;

        for hand in [-1.0f32, 1.0] {
            let at = hand * out * 0.75;
            let up = super::CHEEK_FROM + (super::CHEEK_TO - super::CHEEK_FROM) * 0.75;
            let on = super::face_at(up, at) - super::skull_at(up, at);

            assert!(on > SHOWS, "the cheekbone stands {:.4} off the skull", on);

            let under = super::face_at(super::CHEEK_FROM - 0.09, at)
                - super::skull_at(super::CHEEK_FROM - 0.09, at);

            assert!(
                under < SHOWS,
                "and the cheek under it stands {:.4} off it too",
                under
            );
        }
    }

    /// A chin stands off the jaw.
    ///
    /// At `CHIN_AT`, which is where the jaw comes out of the neck and
    /// the one place this file says a chin is.
    #[test]
    fn a_chin_stands_off_the_jaw() {
        // **At `CHIN_AT` and not at the chin's own middle.** There are
        // fourteen millimetres of face between the mouth and the bottom
        // of this head, and a lower lip takes most of them: a point
        // picked where the chin is thickest is a point the lip's own
        // fillet reaches, and the test passed with the chin taken out
        // of the field altogether.
        let on = super::face_at(super::CHIN_AT, 0.0) - super::skull_at(super::CHIN_AT, 0.0);

        assert!(on > SHOWS, "the chin stands {:.4} off the jaw", on);
    }

    /// A mouth has a lip over it and a lip under it, and nothing
    /// between them.
    ///
    /// **The gap is the mouth.** What is drawn at `MOUTH_UP` is two
    /// dark bars, and a bar on a flat face is a sticker. Two rolls with
    /// the skull between them leaves it sitting in the one place a
    /// mouth is.
    #[test]
    fn a_mouth_has_a_lip_over_it_and_under_it() {
        let across = super::MOUTH_WIDE * 0.25;
        let off = |up: f32| super::face_at(up, across) - super::skull_at(up, across);
        // each lip's own middle, by the height the field puts it at
        let middle = |lip: f32, full: f32| {
            super::MOUTH_UP
                + lip * (super::MOUTH_TALL * 0.5 + super::LIP_TALL * 0.5 * full) / super::HEAD_TALL
        };
        let (upper, lower) = (middle(1.0, 1.0), middle(-1.0, super::LIP_LOWER));

        for (which, up) in [("upper", upper), ("lower", lower)] {
            let on = off(up);

            assert!(on > SHOWS, "the {which} lip stands {:.4} off the face", on);
        }

        let between = off(super::MOUTH_UP);

        assert!(
            between < off(upper).min(off(lower)) * 0.5,
            "the gap between the lips stands {:.4} off the face against lips at {:.4} and \
             {:.4}, which is not a gap",
            between,
            off(upper),
            off(lower)
        );
    }

    /// And nothing laid flat on the face ended up inside what grew
    /// under it.
    ///
    /// **Which is the whole risk of giving a face any shape at all.**
    /// Every bar on it is laid at the depth `face_at` gives for its own
    /// place, so a feature welded in under one carries it forward with
    /// it; a feature welded in *beside* one leaves it where it was and
    /// puts a wall next to it. The moustache is the one with a nose
    /// over it and a lip under it, two centimetres apart.
    #[test]
    fn the_flat_things_on_the_face_are_still_on_it() {
        for (which, up, wide) in [
            ("the mouth", super::MOUTH_UP, super::MOUTH_WIDE),
            ("a moustache", super::MOUST_UP, super::MOUST_WIDE),
        ] {
            for step in 0..=4 {
                let across = wide * 0.5 * step as f32 / 4.0;
                let (middle, _) = super::laid_across(up, 0.0, wide * 0.5);
                let face = super::face_at(up, across);

                assert!(
                    face - middle < super::MOUTH_DEEP * 0.5,
                    "{which} lies at {:.4} and the face at {:.4}, {:.3} out from the midline",
                    middle,
                    face,
                    across
                );
            }
        }
    }

    /// The nose stands clear of the brow above it.
    ///
    /// **Which is the whole of what a nose does.** A ridge that reaches
    /// only as far forward as the forehead is a crease, and from the side
    /// it is nothing at all.
    ///
    /// **Asked of the face and not of the parts it was made from.**
    /// This used to add the lathe's own stand-off to the widest ring of
    /// its profile, which was arithmetic about two numbers rather than
    /// a question about a surface. `face_at` walks in to the field now,
    /// so what it answers is where the head actually is. Spec 0388.
    #[test]
    fn the_nose_stands_clear_of_the_brow_above_it() {
        let tip = super::face_at(super::NOSE_FROM, 0.0);
        let brow = super::face_at(super::BROW_UP, 0.0);

        assert!(
            tip - brow > 0.010,
            "the nose reaches {:.4} and the brow {:.4}",
            tip,
            brow
        );
    }

    /// Nothing on the lower face lands on anything else.
    ///
    /// **Three things in two centimetres.** The mouth, the moustache over
    /// it and the base of the nose over that, each of them a bar standing
    /// a few millimetres off the face, and the first go had all three in
    /// one black mass with no skin between them.
    #[test]
    fn nothing_on_the_lower_face_lands_on_anything_else() {
        let mouth = super::MOUTH_UP + super::MOUTH_TALL * 0.5 / super::HEAD_TALL;
        let whisker = super::MOUST_UP - super::MOUST_TALL * 0.5 / super::HEAD_TALL;
        let over = super::MOUST_UP + super::MOUST_TALL * 0.5 / super::HEAD_TALL;

        assert!(
            whisker - mouth > 0.03,
            "the mouth tops out at {:.3} and the moustache starts at {:.3}",
            mouth,
            whisker
        );
        assert!(
            over > super::NOSE_FROM - 0.03 && over < super::NOSE_FROM + 0.03,
            "the moustache tops out at {:.3} and the nose starts at {:.3}",
            over,
            super::NOSE_FROM
        );
    }

    /// A beard takes in the mouth and stops under the nose.
    ///
    /// Asked of the mesh rather than of the constant, because the mesh
    /// is what gets drawn and because an assertion between two constants
    /// is one clippy folds away to nothing.
    #[test]
    fn a_beard_takes_in_the_mouth_and_stops_under_the_nose() {
        let top = super::beard_profile(1.0).0 / super::HEAD_TALL;

        assert!(
            top > super::MOUTH_UP && top < super::NOSE_FROM,
            "the beard reaches {:.3}, the mouth is at {:.3} and the nose starts at {:.3}",
            top,
            super::MOUTH_UP,
            super::NOSE_FROM
        );
    }

    /// And it sits outside the head all the way up, rather than being the
    /// same surface as the jaw twice over.
    #[test]
    fn the_beard_sits_outside_the_jaw_it_grows_on() {
        for n in 1..=20 {
            let v = n as f32 / 20.0;
            let (up, round) = super::beard_profile(v);
            let jaw = super::head_profile(up / super::HEAD_TALL).1;

            assert!(
                round > jaw + 0.001,
                "a fifth {:.2} up, the beard is {:.4} across and the jaw {:.4}",
                v,
                round,
                jaw
            );
        }
    }

    /// The figure of you is clean shaven.
    ///
    /// **The same argument as the bald one.** Seed 0 is the figure in the
    /// mirrors, which is the one head in this building anybody walks up to
    /// and studies. Whether Jake has a beard is not something this file
    /// knows, and guessing it on the one face he looks at is the wrong way
    /// round.
    #[test]
    fn the_figure_of_you_is_clean_shaven() {
        assert!(matches!(super::whiskers(0), super::Whiskers::Shaven));
    }

    /// And whiskers cross with the hair rather than following it.
    #[test]
    fn whiskers_cross_with_the_hair_rather_than_following_it() {
        let mut seen = std::collections::BTreeSet::new();

        for seed in 0..40 {
            seen.insert((
                super::hair(seed, 6),
                match super::whiskers(seed) {
                    super::Whiskers::Shaven => 0,
                    super::Whiskers::Moustache => 1,
                    super::Whiskers::Beard => 2,
                },
            ));
        }

        assert!(
            seen.len() > 12,
            "forty people wear {} heads between them",
            seen.len()
        );
    }
}
