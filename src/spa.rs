//! The spa behind the cellar: a pool you can walk into, a hot tub and a sauna.
//! Spec 0008.
//!
//! The building has had nothing you could be in rather than look at. Water is
//! the first thing in it that answers back, which is why this room is where the
//! engine's spec 0043 arrived.
//!
//! One room holding three things, not three rooms. Everything here is laid out
//! from `cellar::stair_foot` and `cellar::opening`, so the spa moves when the
//! cellar does and the door between them cannot come apart.
//!
//! Nothing here draws or reads a key. Where the pool is, how deep it is and
//! whether you can get out of it are arithmetic.

use crate::cellar;
use crate::room::THICK;
use blitzkit::collision::Aabb;
use blitzkit::mesh::MeshData;
use glam::{vec2, vec3, Vec2, Vec3};

/// How far the room runs along the cellar, how far across, and how high.
///
/// Higher than the cellar. Steam wants somewhere to go, and a low ceiling over
/// water reads as a cellar with a puddle in it.
///
/// **Sized by the pool rather than by the room.** Spec 0201 put a competition
/// pool in here, and a competition pool is fifty by twenty five whatever the
/// building would prefer. The room is now the sum of what stands in it: four
/// of deck, the tub, four more, the pool, three more. Eighteen by twelve was
/// a room somebody drew; thirty three by seventy nine is what the two basins
/// and a deck you can walk add up to.
///
/// **Long across the cellar's wall rather than away from it, and the engine
/// decided that.** The pool's fifty wants to lie somewhere, and laid along
/// `DEEP` it takes the room to x -95, which is fifty nine further west than
/// the building had ever gone. `Arcade::reachable` fills one box round the
/// whole building at a quarter metre, and that box went from 32.4 million
/// cells to 45.4 against a cap of 40: the engine refused the fill, returned
/// nothing, and every picture in the building changed because nothing was
/// lit. Laid along `SPAN` the room grows into z, where the space behind the
/// wall already reaches 170, so the fill's box barely moves and lands at
/// 37.5 million. The orientation is not taste. It is the only one that fits.
pub const DEEP: f32 = 33.0;
pub const SPAN: f32 = 84.0;
///
/// Not three, which is what it was and is exactly how far down the cellar
/// goes. The room's ceiling landed at nought, the slab over it stood from
/// nought up to a third of a unit, and spec 0010 then put a garden on that
/// ground: the baths' roof came up through the garden's gravel as a ledge you
/// could not see, could walk up, and could then step off into the koi pond.
///
/// Two thirds and not a third, so the slab's top lands below the garden's
/// ground rather than level with it. Level, the two are coplanar and the
/// roof's own end face stands in the middle of the garden's floor: a body
/// resting exactly on a surface counts as touching it, the sweep against that
/// face is a degenerate one, and what it does is let you most of the way
/// through and then jam. Walking west across the garden stuck on nothing, at
/// the line where the baths below happen to end.
///
/// **Four now, and the room is dug under the cellar rather than beside it.**
/// Spec 0201. At 2.4 off the cellar's own floor the ceiling stood at -0.60
/// and its slab topped out at -0.30, and spec 0129's pond, whose bed is at
/// -0.24, had grown to stand on it: six centimetres apart, the slab won the
/// depth fight and the view from the pond's rim was a dry cream bowl with
/// this room's ceiling ribs across it.
///
/// The slab could not simply go deeper while the way in was a doorway. A
/// doorway stands on the cellar's floor and its lintel is 2.2 over that, so
/// the ceiling could never be under -0.80 and the slab never under -0.50,
/// whatever this number was and however far the floor was dug. Digging and
/// raising cancel exactly. So the way in stopped being a doorway: see `DUG`.
pub const TALL: f32 = 4.0;

/// How far this room's own floor is dug below the cellar's, and the well
/// that carries you down.
///
/// **The way in is a stairwell now, not a doorway.** The cellar's wall
/// still carries the opening at the cellar's own floor, and behind it a
/// shaft drops through this room's roof to its floor. That is what frees
/// the ceiling: nothing about the room's height is pinned to a lintel any
/// more, so the roof can go as deep as the ground above it needs.
///
/// 4.6 puts the floor at -7.6 and the ceiling at -3.6, which is below the
/// cellar's own floor slab and three metres clear of the pond's bed.
/// `tests::the_hall_is_under_the_cellars_floor` holds that, because the
/// ceiling is `DUG` and `TALL` together and neither says it alone.
///
/// The flight is 0.23 by 0.30, which is steep for a stair and is a stair:
/// `walk::STEP` is 0.42, so every rise is walkable, and 20 of them is six
/// metres of the room's seventy nine.
pub const DUG: f32 = 4.6;

/// How far the first tread's top sits under the cellar's own floor, so
/// that the two are not in one plane where they overlap.
///
/// **Five millimetres, which is a step nobody can see and a depth the
/// buffer can tell apart.** The two tops were equal to the bit and the
/// overlap is 0.15 deep, so which one a pixel got was a coin flip: the
/// threshold came back striped. Small enough that the flight still starts
/// at the cellar's floor by eye, large enough that it is not a rounding
/// difference at the two metres anybody stands at.
pub const UNDER_THE_CELLAR: f32 = 0.005;

/// How wide the well is, which is [`DOOR`] and not a number of its own.
///
/// **A flight has to be no wider than the way out of it.** This was 3.4
/// against a door of 1.8, so the cellar's wall stood 0.8 over the stair
/// at each side and its jambs hung over the top tread. Walk up either of
/// those 0.8 and the flight is a dead end: the step onto the tread below
/// the threshold needs a body's room where the jamb is, `over_a_step`
/// finds the carry refused and gives the climb back, and you are left
/// three treads down with no way to tell why. The middle 1.7 of the
/// flight got out and the outer 1.7 did not.
///
/// Jake, 2026-12-16, from a clip: *something makes it a struggle to get
/// back up*. His run came up the east side three times and slid back
/// each time, and the readout has him at x -20.90, which is a hand's
/// width off that wall.
///
/// **Narrowed rather than the door widened.** 1.5 is a generous flight,
/// a body is 0.9, and the thing on the other side of this wall is a door
/// with a leaf and a sign over it. A way through as wide as the shaft
/// was would be a gate.
///
/// **And [`room::THICK`] under the door and not equal to it**, which is
/// where this went first. Flush, the shaft's own wall and the jamb of
/// the door are one plane with both faces on show, and the pair came
/// back as two brown spikes up the blue: Jake, 2026-12-16, one word,
/// *stippling*, with a picture of the open doorway. A wall's thickness
/// under puts the jamb's face in the middle of the shaft's wall rather
/// than in its surface, which is this building's own rule for two
/// surfaces that meet, and leaves a reveal of half that at each side.
pub const WELL: f32 = DOOR - crate::room::THICK;
pub const WELL_RISE: f32 = 0.23;
pub const WELL_GOING: f32 = 0.30;

/// This room's own floor, which is not the cellar's any more.
pub fn floor() -> f32 {
    -cellar::DOWN - DUG
}

/// How many risers the well takes, and how far it runs into the room.
///
/// Said here rather than at each use: the flight's own treads, the hole in
/// the roof the shaft comes through, and where the tub may start are three
/// questions with one answer, and the first two would still agree if the
/// third changed.
pub fn well_steps() -> usize {
    (DUG / WELL_RISE).ceil() as usize
}

pub fn well_runs() -> f32 {
    well_steps() as f32 * WELL_GOING
}

/// The way through from the cellar: how wide, how high, and how far along the
/// cellar's wall it is cut.
///
/// In a long wall and not the far one. The far wall is the fireplace, and a
/// door through a chimney breast is a door into a fire.
pub const DOOR: f32 = 1.8;
pub const LINTEL: f32 = 2.2;
pub const DOOR_AT: f32 = 5.0;

/// The pool: how long, how wide, how deep, and where its corner sits from the
/// foot of the stair and the shared wall.
///
/// Fifty by twenty five by two, which is what the word Olympic means and is
/// the whole of spec 0201.
///
/// **This reverses spec 0008 and says so.** That spec chose shallow on
/// purpose, so that you could stand up anywhere and the room stayed about
/// water rather than about swimming. Two metres is over your head. The trade
/// was made knowingly: the pool was asked for at competition size, and
/// competition size carries the depth with it. The flight of steps grew to
/// suit, because a rise you cannot climb is how spec 0008's pool trapped
/// people the first time.
pub const POOL: Vec2 = vec2(25.0, 50.0);
pub const POOL_DEEP: f32 = 2.07;

/// How far the water sits below the coping.
///
/// Every pool has it, and this one needs it for a second reason: at exactly
/// floor level the surface is coplanar with the tiles it meets, and two
/// surfaces in one plane fight for the same pixels. The near edge of this pool
/// came out as a sheet of stripes lying across the floor.
pub const FREEBOARD: f32 = 0.07;

/// How far a floating body's eye rides over the water.
///
/// **Because two metres is over your head and nobody here can swim.** Spec
/// 0008 kept the pool shallow so that you stood on its floor and your eye
/// stayed in the air; spec 0201 took the depth to competition size and that
/// stopped being true. Walked on the basin at 2.07 your eye is 0.45 under the
/// surface, which is a camera in the water for as long as you are in the pool.
///
/// What holds you up is `afloat`, a plane across the basin at the depth a
/// floating body's feet hang. It is in `solid` and not in `built`, so it
/// stops you and draws nothing. In a game with no avatar that is the whole of
/// floating: the surface is at your chin, the tiles are a long way down and
/// visible through the water, and you cannot see the feet that are standing
/// on nothing.
pub const AFLOAT: f32 = 0.10;
pub const POOL_AT: Vec2 = vec2(16.5, 54.0);

/// The steps down into it: how many, and how far each one reaches out into the
/// water.
pub const STEPS: usize = 7;
pub const TREAD: f32 = 0.42;

/// How fine a grid the water is stepped on.
///
/// **A quarter of a metre, not the tenth it used to be.** Eighty cells across
/// an eight unit pool was a tenth each. Left at eighty over a fifty unit pool
/// a cell is nearly two thirds of a metre and a ring crossing it reads as a
/// staircase. Two hundred puts it back to a quarter, which is twenty thousand
/// nodes stepped and uploaded each frame against four thousand before. A
/// tenth would be a hundred and twenty five thousand, and that is not a
/// detail you can see on water this big.
pub const CELLS: u32 = 200;

/// How quickly the pool goes back to still.
///
/// Slower than the engine's default. A pool is a big body of water in a hard
/// box: a ring crosses it and comes back, and the engine's number is sized for
/// something that settles while you watch.
pub const SETTLES: f32 = 0.3;

/// The hot tub: how far across, how high it stands above the floor, how deep
/// the water in it is, and where it sits.
///
/// Square, and cedar. A heightfield is a rectangle, so a round shell round one
/// is a lie at four corners: either the water runs through the staves or the
/// tub has a rectangle of water floating inside it. A square cedar tub is a
/// thing that exists.
///
/// **Three across, and back against the end wall.** It was 2.2 standing
/// free, and what stood behind it was 0.67 of floor between its cap and
/// that wall: a gap you can see and not get to, which is the measure this
/// building already uses for a walkway nobody can take. The other side is
/// the way past the pool and is 1.17, which is barely over the 1.05 a body
/// needs, so the growth is all into the dead strip and none of it out of
/// the walkway. The cap now runs three centimetres into the wall, buried
/// rather than meeting it.
/// **Eighteen across, and the depth left alone.** Nothing sizes a hot tub, so
/// spec 0201 took the pool's own growth and applied it: three became eighteen
/// because eight became fifty. The water stays a hand over half a metre up and
/// four tenths deep, which is what a hot tub is. Scaled with the footprint it
/// would stand 3.3 above a floor with 2.4 of air over it, so the tub would be
/// a tank you could not see into and could not get out of.
pub const TUB: f32 = 18.0;
pub const TUB_DEEP: f32 = 0.95;
pub const TUB_AT: Vec2 = vec2(16.5, 17.0);

/// How far under the floor the still water sits.
///
/// **One number, because the engine already named it.** `Water::rises_to`
/// asks for exactly this: *how far the still surface sits below the lip*,
/// so that a wave laps against the wall instead of climbing over it. This
/// was briefly written as two constants, a freeboard and a rim, on the
/// reasoning that how a sunk bath looks and whether the floor stays dry
/// are different questions. They are not. There is one lip and the water
/// is one distance below it.
///
/// It has to clear the foam as well as the water: the crust piles about
/// nine centimetres over the surface, and a lip under that is a crust
/// standing out on the tiles. `the_crust_never_stands_higher_than_the_rim_it_sits_in`
/// is what holds the two together.
pub const TUB_FREEBOARD: f32 = 0.12;

/// How high the seat round the basin stands off its floor.
///
/// A hot tub is a thing you sit in up to the shoulders rather than stand
/// in up to the knees. Sunk, the basin is `TUB_DEEP` and the seat is the
/// difference between those two.
pub const TUB_SEAT: f32 = 0.45;
/// How fine a grid the tub's own water is stepped on.
///
/// Raised with the tub, so a cell stays about twelve centimetres rather
/// than growing with it.
pub const TUB_CELLS: u32 = 150;

/// How much of your pace the water takes, and how hard you push the surface as
/// you go through it.
///
/// The ripples following you about are the whole of why this room exists, so
/// the number that makes them is not a detail.
pub const WADE: f32 = 0.42;

/// How hard you push the water as you go through it.
///
/// It was 2.6 over a radius of three bodies, every frame, which is eighty times
/// what the idle stirring puts in and more than the damping can take out: two
/// seconds of wading and the surface was half a unit off still, which is a wall
/// of streaks from inside it. A wake is body sized and it is a push, not a
/// shove.
///
/// It was then 0.3, which is a push you cannot see: two seconds of wading left
/// the surface a hundredth off still in a pool a unit deep, where one ball
/// dropped into `ripple` leaves a seventh of its depth. The room was built for
/// the ripples following you about and they were below the threshold of being
/// there at all. At 2.0 five minutes of walking up and down holds a seventh of
/// the depth, which is the same share of the pool that a ball makes of its own,
/// and a third of what reads as a wall of streaks.
///
/// How wide is not a number here. A wake is a ring round your own body, inner
/// radius yours and outer radius the engine's `SPLASH` times it, because the
/// water you are standing in is where you are: a disc centred on you holds down
/// the one patch of surface you can never see move, and spends the wake doing
/// it. The pool read as a sheet with a dent following it about.
pub const WAKE: f32 = 2.0;

/// The most of it there can be, per second rather than per frame.
///
/// Per frame it was, and per frame is a cap that is not a cap: twice the frame
/// rate is twice the pushes and so twice the energy, and the pool on a machine
/// drawing at a hundred and twenty was taking in double what it was tested
/// with. It blew up on Jake's screen and not on mine, which is the whole
/// signature of a number that should have been a rate.
///
/// There is a cap at all because stepping up carries you most of a stride in
/// one frame, per `walk`, and `went` is a distance over a time: on that frame
/// it reads as thirty units a second. Without this the first step out of the
/// pool is also the biggest wave in it.
///
/// A multiple of the wading rate and not a number of its own, which is about
/// two and a half times `SPEED · WADE · WAKE`. Set as an absolute it sat just
/// above ordinary wading, so raising `WAKE` moved nothing but the spike: the
/// cap was doing the steering and the number meant to do it was not.
pub const WAKE_MOST: f32 = 8.8;

/// How often the tub blows, and how hard. Not simulated: a hot tub bubbles, and
/// a push in the middle of it is what that looks like from outside.
///
/// Upwards, which is to say a negative push. A jet of bubbles is air on its way
/// out and it carries the water with it, so the middle of a hot tub stands
/// above its own rim and spills. Pushed down instead, the tub dented on the
/// beat like something heavy landing in it, every three and a third seconds,
/// for ever.
///
/// A disc and not a ring, unlike the wake: there is nothing sitting in the
/// middle of a plume.
pub const BLOWS: f32 = 0.35;
pub const BLOWN: f32 = 0.5;

/// The sauna: how big the box is, how tall, and where its middle sits.
///
/// **2.1 rather than 2.3, so the ceiling's ribs pass over it.** A rib hangs
/// `RIB_DOWN` under the lid and reaches y -0.825; at 2.3 the sauna's roof
/// stood at -0.700 and every rib crossing it would have been buried 0.125
/// deep in it. That is why `ceiling` used to stop the whole dressing short
/// of the sauna's `x`, which took it off the aisle as well. Lowered, the
/// roof is at -0.900 and the ribs clear it by 0.075.
///
/// It loses nothing. A sauna wants a low ceiling and the bench and the
/// stove are unchanged.
///
/// **Grown along z and up, because those are the ways that are free.**
/// Jake, 2026-12-09: *the sauna could be bigger.* It cannot get wider:
/// spec 0220 cut it to 2.7 to fit between the stairwell's side wall and
/// the room's end wall, and that slot is 3.0. Length and height are not
/// pinned by anything, so it went from 8.1 square metres of floor to 13,
/// and from 2.1 of headroom to 2.4.
///
/// **And 7.2 the day after, with bench down both long walls.** Jake,
/// 2026-12-10: *the sauna could still be bigger*, which is the same note
/// twice, and the first answer had been length on its own. That is what
/// was wrong with it. A bench 2.4 m long across the end of a box 4.8 deep
/// leaves three and a half metres of bare floor to cross to reach it, so
/// the room got longer and emptier at once and read as a corridor with
/// somewhere to sit at the end. The length is only worth having if it is
/// seating, so the sides carry bench now too: 2.4 m of it before, 13.6 a
/// tier now, over 19 square metres of floor.
///
/// Height stayed at 2.4 and that is not an oversight. The room is 4.0 and
/// the roof has 1.6 of air over it, so this one is free as well, and a
/// sauna wants a low ceiling: the heat is at the top and a tall one puts
/// it out of reach of anybody sitting down.
pub const SAUNA: Vec3 = vec3(2.7, 2.4, 7.2);
/// In the corner, where a timber box belongs. Stood out in the floor it was an
/// object in a room; in the corner it is part of the building.
///
/// **Neither number here is a free one.** Spec 0220 and 0221. The x is
/// whatever puts the box's far face on the room's end wall and the z is
/// whatever puts its near wall's outer face on the room's near end, so
/// both are written as the thing they have to equal rather than as a
/// figure that happens to equal it. Written as 1.7 and 2.0 they both did,
/// until the box stopped being 3.4 by 3.0.
pub const SAUNA_AT: Vec2 = vec2(SAUNA.x * 0.5, SAUNA.z * 0.5 + crate::room::THICK * 0.5);
/// Wide enough to walk through. It was 0.85 for somebody 0.9 across, which is
/// a door you can see and not use, and is the fault the nook's own way in had
/// before anybody measured it.
pub const SAUNA_DOOR: f32 = 1.1;

/// Its two tiers of bench, and the stove.
pub const BENCH: f32 = 0.6;
/// How far the side benches stop short of the stove. Enough to see that
/// they have stopped, and not so much that it reads as a missing piece.
pub const BENCH_CLEARS: f32 = 0.18;
pub const BENCH_LOW: f32 = 0.45;
pub const BENCH_HIGH: f32 = 0.95;
/// How thick a seat is. It was the literal 0.09 in one place and is named
/// because the legs are cut from the same stock, which is what makes them
/// look like one piece of furniture rather than a slab and some sticks.
pub const BENCH_SLAB: f32 = 0.09;
/// The legs: how square a post is, how far the seat oversails it, how far
/// apart they stand and how far in from the end of a run.
///
/// **A post under the open edge, not under the middle.** Jake, 2026-12-10:
/// *give the benches legs.* The weight is at the front of a seat and so is
/// the eye, and a post set back under the middle of one is a post you
/// cannot see holding anything up. The 5 cm of oversail is the whole of
/// why it reads: it puts a shadow line under the front edge, which is what
/// tells you the top is a board and not a painted face.
///
/// The high tier's posts stand on the low tier rather than carrying on to
/// the floor. Both tiers have the same footprint, so a post to the floor
/// would run through the low seat; standing it on that seat is how the
/// thing is actually built, and it lines the two up into one upright with
/// a bench through the middle of it.
pub const LEG: f32 = 0.09;
pub const LEG_SET: f32 = 0.05;
pub const LEG_EVERY: f32 = 1.5;
pub const LEG_END: f32 = 0.22;
pub const STOVE: Vec3 = vec3(0.55, 0.8, 0.55);
pub const STONE: f32 = 0.09;

/// The tiling: how high the dado runs, the border course over it, the cornice
/// under the ceiling, and the piers down the long walls.
///
/// A bath house is not a plastered box. Glazed tile to shoulder height with a
/// border over it, plaster above, a cornice, and piers breaking the run: that
/// is what every one of these has ever looked like, and it is four bands and a
/// row of boxes.
pub const DADO: f32 = 1.5;
pub const BAND: f32 = 0.13;
pub const CORNICE: f32 = 0.17;
/// How thick this room's own face on the cellar's wall is.
///
/// Named because the tiling has to start outside it. Taken from the wall behind
/// instead, the dado and the skin fill the same slab and fight for every pixel:
/// a dissolving chequerboard down one side of the room.
pub const SKIN: f32 = 0.05;

pub const PIER: f32 = 0.36;
pub const PIER_OUT: f32 = 0.1;
/// **How far apart they stand, not how many there are.** Five a wall was
/// right for walls of twelve and eighteen. On spec 0201's seventy nine it is
/// a pier every sixteen metres, which is a long wall reading as one slab
/// with five marks on it, which is the thing piers are for.
pub const PIER_STEP: f32 = 4.2;

/// The border laid into the floor, and how far in from the walls it runs.
pub const INLAY: f32 = 0.22;
pub const INLAY_IN: f32 = 0.55;

/// The ceiling: how far its ribs hang below the lid, how wide one is, and
/// how far apart they stand. Spec 0012.
///
/// Ribs and not tile. Tiling the lid was the first answer, because every
/// other surface in this room is tiled, and it came back as noise: you see a
/// ceiling at a glancing angle, the picture compresses to nothing along the
/// way you are looking, and what is left is a grid beating against the
/// pixels. The cellar's lid works because it is built and not painted, and
/// so is this one.
///
/// Across the room rather than along it. The room is eighteen by twelve and
/// you walk the eighteen, so ribs across are a thing you pass under and ribs
/// along are two lines going nowhere.
pub const RIB: f32 = 0.28;
pub const RIB_DOWN: f32 = 0.15;
pub const RIB_STEP: f32 = 1.6;

/// The fittings: how big a sconce is, how far up it sits, and the urns.
pub const SCONCE: Vec3 = vec3(0.26, 0.4, 0.16);
pub const SCONCE_UP: f32 = 2.0;
pub const URN: f32 = 0.46;
pub const URN_TALL: f32 = 0.72;
pub const PLINTH: f32 = 0.5;

/// The fountain on the far wall: the basin, how far it stands out, and the
/// spout over it.
pub const BASIN: Vec3 = vec3(1.5, 0.3, 0.5);
pub const BASIN_UP: f32 = 0.95;
pub const SPOUT: f32 = 0.09;

/// The seat along the wall, which is where you sit between one thing and the
/// next and is the one piece of furniture a bath house actually needs.
///
/// **Its length is not a constant and cannot be.** Spec 0222. It was 2.6,
/// written when it ran from the doorway to an empty corner. The sauna
/// stands in that corner, and 1.46 metres of stone bench was inside it,
/// legs and moulding and all, which is what Jake saw lying through the
/// sauna's own timber bench. Written as a figure it was right once and was
/// never asked again: spec 0221 made the sauna longer and nothing noticed.
///
/// So the run is the gap, read from the two things that bound it, and
/// neither of them can be moved into the other again.
pub const SEAT_THICK: f32 = 0.12;
pub const SEAT_DEEP: f32 = 0.6;
pub const SEAT_UP: f32 = 0.46;

/// How far the seat keeps off the doorway at one end and the sauna at the
/// other. Stone against timber reads as a join rather than a gap under
/// about five centimetres, and this is a hand's width.
pub const SEAT_CLEARS: f32 = 0.08;

/// Where the seat stands and how big it is: against the near wall, between
/// the doorway and the sauna. See [`SEAT_THICK`] for why the length is here
/// rather than beside the other two.
pub fn seat(reaches: f32) -> (Vec3, Vec3) {
    let door = doorway(reaches);
    let from = door.x + DOOR * 0.5 + SEAT_CLEARS;
    let to = sauna(reaches).center().x - SAUNA.x * 0.5 - crate::room::THICK * 0.5 - SEAT_CLEARS;

    (
        vec3(
            (from + to) * 0.5,
            floor() + SEAT_UP,
            near(reaches) + SEAT_DEEP * 0.5 + PIER_OUT,
        ),
        vec3((to - from).max(0.0), SEAT_THICK, SEAT_DEEP),
    )
}

/// What a box in this room is, so the drawing can tell a tiled floor from a
/// basin from a timber wall without keeping a second list of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Made {
    /// The tiled floor of the room, and the coping round the pool.
    Tile,
    /// Plastered wall and ceiling.
    Wall,
    /// The inside of the pool: its floor and the four sides of the hole.
    Basin,
    /// A step down into it.
    Step,
    /// The tub's own shell.
    Tub,
    /// The sauna's timber.
    Timber,
    /// A bench in the sauna.
    Bench,
    /// The stove.
    Stove,
    /// Glazed tile up the walls to shoulder height.
    Dado,
    /// The border course over it, and the cornice under the ceiling.
    Band,
    /// A pier breaking the run of a long wall.
    Pier,
    /// The border laid into the floor.
    Inlay,
    /// The ceiling's ribs and the border course they land on.
    Rib,
    /// A fitting in brass: a sconce's bracket, the fountain's spout.
    Brass,
    /// Cut stone: the plinths, the seat, the fountain's basin.
    Cut,
}

/// The spa's own side of the wall it shares with the cellar, which is the wall
/// the way through is cut in.
///
/// Everything in this room is measured from here and from the foot of the
/// stair, so the spa moves when the cellar does.
pub fn near(reaches: f32) -> f32 {
    cellar::opening(reaches) + cellar::SPAN * 0.5 + THICK * 0.5
}

/// Where the way through stands, in the middle of the doorway.
pub fn doorway(reaches: f32) -> Vec3 {
    vec3(
        cellar::stair_foot() - DOOR_AT,
        -cellar::DOWN,
        near(reaches) - THICK * 0.5,
    )
}

/// The room itself, as the box its air fills.
///
/// **Public since spec 0201**, where the field needed to know this room's
/// footprint: the world is round, the ground falls away over a room now
/// seventy nine metres long, and grass sown out there was sown under this
/// room's ceiling. It was a test's own helper before that.
pub fn room(reaches: f32) -> Aabb {
    let middle = at(reaches);

    Aabb::from_center_size(middle + Vec3::Y * TALL * 0.5, vec3(DEEP, TALL, SPAN))
}

/// The hole the well takes out of this room's roof, as a footprint.
///
/// The shaft's inside, not the shaft and its walls. Those are two questions
/// that happen to have close answers: the hole is what the roof is missing
/// and the walls are what stands in the gap, and a change to either one
/// would be wrong applied to the other.
pub fn well(reaches: f32) -> Aabb {
    let door = doorway(reaches);
    let side = near(reaches);

    Aabb::new(
        vec3(door.x - WELL * 0.5, floor(), side - THICK),
        vec3(
            door.x + WELL * 0.5,
            -cellar::DOWN + LINTEL,
            side + well_runs(),
        ),
    )
}

/// The flight down from the cellar's floor to this room's, and the shaft
/// round it.
///
/// Each tread is its own box standing on the floor rather than a step
/// nested in the one above: spec 0008's pool was a single block with one
/// rise of two steps because its treads nested, and it is the same
/// arithmetic here.
fn stairwell(reaches: f32) -> Vec<(Aabb, Made)> {
    let shaft = well(reaches);
    let steps = well_steps();
    let rise = DUG / steps as f32;
    let mut out = Vec::new();

    // **The first tread's top is a hair under the cellar's floor**, and
    // not level with it. Spec 0201 runs that room's slab south to the
    // middle of the wall the two share, so that there is ground under the
    // doorway, and this flight is cut through the last 0.15 of it: two
    // tops in one plane, both drawn, which is this building's oldest
    // fault. Jake, 2026-12-16, standing at the open door: stippling
    // across the threshold, the navy and the boards swapping in bands of
    // thirty pixels as the angle got flatter. Which of the two wins is a
    // coin flip the depth buffer tosses per pixel, so it shows at one
    // size of window and not another.
    //
    // **Under and not over.** Either one ends the fight, and what you
    // cross on the way in is then a drop of five millimetres rather than
    // a face five millimetres tall. A face at the walking surface is the
    // thing that has stopped a body dead three times in this building,
    // and `walk` reports it as nothing at all.
    for n in 0..steps {
        let top = -cellar::DOWN
            - n as f32 * rise
            - match n {
                0 => UNDER_THE_CELLAR,
                _ => 0.0,
            };
        let from_z = shaft.min.z + n as f32 * WELL_GOING;

        out.push((
            Aabb::new(
                vec3(shaft.min.x, floor(), from_z),
                vec3(shaft.max.x, top, (from_z + WELL_GOING).min(shaft.max.z)),
            ),
            Made::Step,
        ));
    }

    // **Where the shaft's own walls stop, coming back toward the cellar.**
    //
    // `shaft.min.z` is the cellar wall's near face, so a wall that starts
    // there puts its end face in that face: two surfaces in one plane, both
    // on show. From behind the billiards table, twelve metres off, the pair
    // read as a brown sawtooth up the blue down each side of the opening.
    // Jake, 2026-12-29, stippling from the billiards room. It is clean from
    // four metres, which is why it took a picture from across the room to
    // see at all.
    //
    // Half the wall's thickness puts the end face in the middle of the
    // cellar's wall rather than in its surface, which is this building's own
    // rule for two walls that meet. Nothing opens up: the cellar's wall is
    // what lines the opening over that 15 cm, and it always was.
    let mouth = shaft.min.z + THICK * 0.5;

    // the shaft's two sides, floor to top, and its far end, which is closed
    // only over this room's ceiling: under that it is the way out into the
    // room.
    for side_ in [-1.0f32, 1.0] {
        let x = if side_ < 0.0 {
            shaft.min.x
        } else {
            shaft.max.x
        };

        out.push((
            Aabb::new(
                vec3(x.min(x + side_ * THICK), floor(), mouth),
                vec3(x.max(x + side_ * THICK), shaft.max.y, shaft.max.z),
            ),
            Made::Wall,
        ));
    }
    out.push((
        Aabb::new(
            vec3(shaft.min.x - THICK, floor() + TALL, shaft.max.z),
            vec3(shaft.max.x + THICK, shaft.max.y, shaft.max.z + THICK),
        ),
        Made::Wall,
    ));
    // and its lid, which is what keeps the earth out of the top of it.
    //
    // **Clear of the cellar's wall rather than half inside it**, which is
    // where the sides stop. The lid's soffit is the shaft's ceiling and sits
    // at `LINTEL` over the cellar's floor, which is the height the cellar's
    // own lintel soffit is: run back under that lintel, the two soffits are
    // one plane over the door and fight across it. Over the wall there is
    // nothing to keep the earth out, because over the wall there is the
    // wall.
    out.push((
        Aabb::new(
            vec3(shaft.min.x - THICK, shaft.max.y, shaft.min.z + THICK),
            vec3(
                shaft.max.x + THICK,
                shaft.max.y + THICK,
                shaft.max.z + THICK,
            ),
        ),
        Made::Wall,
    ));

    out
}

/// The middle of the room's floor.
pub fn at(reaches: f32) -> Vec3 {
    vec3(
        cellar::stair_foot() - DEEP * 0.5,
        floor(),
        near(reaches) + SPAN * 0.5,
    )
}

/// The still surface of the pool: its middle, how far it reaches, and how deep
/// it stands. This is what the engine's `Water` is built from.
pub fn pool(reaches: f32) -> (Vec3, Vec2, f32) {
    (
        vec3(
            cellar::stair_foot() - POOL_AT.x,
            floor() - FREEBOARD,
            near(reaches) + POOL_AT.y,
        ),
        POOL,
        POOL_DEEP - FREEBOARD,
    )
}

/// What holds a body up in the pool, per [`AFLOAT`].
///
/// Across the whole basin and not only the deep part, because the whole
/// basin is the deep part: a competition pool has one depth.
pub fn afloat(reaches: f32) -> Aabb {
    let (middle, size, _) = pool(reaches);
    let top = middle.y - (crate::EYE - AFLOAT);
    let floor = floor() - POOL_DEEP;

    Aabb::from_center_size(
        vec3(middle.x, (floor + top) * 0.5, middle.z),
        vec3(size.x, (top - floor).max(1e-3), size.y),
    )
}

/// The still surface of the tub: its middle, how far across, and how deep.
pub fn tub(reaches: f32) -> (Vec3, f32, f32) {
    (
        vec3(
            cellar::stair_foot() - TUB_AT.x,
            floor() - TUB_FREEBOARD,
            near(reaches) + TUB_AT.y,
        ),
        TUB,
        TUB_DEEP,
    )
}

/// The sauna's box, which is where its timber stands.
pub fn sauna(reaches: f32) -> Aabb {
    Aabb::from_center_size(
        vec3(
            cellar::stair_foot() - SAUNA_AT.x,
            floor() + SAUNA.y * 0.5,
            near(reaches) + SAUNA_AT.y,
        ),
        SAUNA,
    )
}

/// The rectangle the pool's hole takes out of the floor.
fn hole(reaches: f32) -> (f32, f32, f32, f32) {
    let (middle, size, _) = pool(reaches);

    (
        middle.x - size.x * 0.5,
        middle.x + size.x * 0.5,
        middle.z - size.y * 0.5,
        middle.z + size.y * 0.5,
    )
}

/// What is left of a rectangle when a rectangle is taken out of it.
///
/// Up to four pieces, in the order left, right, near, far, and nothing at
/// all when the two do not meet. A piece thinner than a tenth of a
/// millimetre is dropped rather than returned, since a slab of no width
/// is a surface nobody can see and a collider nobody can stand on.
///
/// **Written out because the floor now has two holes in it.** Spec 0219.
/// The pool's four slabs were spelled out where they were used, which is
/// a thing that works exactly once: a second hole either repeats the
/// spelling or cuts the first hole's slabs, and both of those are the
/// same arithmetic said twice.
fn cut_out(whole: (f32, f32, f32, f32), hole: (f32, f32, f32, f32)) -> Vec<(f32, f32, f32, f32)> {
    let (from_x, to_x, from_z, to_z) = whole;
    let (cut_from_x, cut_to_x, cut_from_z, cut_to_z) = hole;

    if cut_to_x <= from_x || cut_from_x >= to_x || cut_to_z <= from_z || cut_from_z >= to_z {
        return vec![whole];
    }

    let (bit_from_x, bit_to_x) = (cut_from_x.max(from_x), cut_to_x.min(to_x));

    [
        (from_x, bit_from_x, from_z, to_z),
        (bit_to_x, to_x, from_z, to_z),
        (bit_from_x, bit_to_x, from_z, cut_from_z),
        (bit_from_x, bit_to_x, cut_to_z, to_z),
    ]
    .iter()
    .copied()
    .filter(|&(one, two, three, four)| two - one > 1e-4 && four - three > 1e-4)
    .collect()
}

/// Where the tub takes its own bite out of the floor.
fn tub_hole(reaches: f32) -> (f32, f32, f32, f32) {
    let (middle, wide, _) = tub(reaches);
    let half = wide * 0.5;

    (
        middle.x - half,
        middle.x + half,
        middle.z - half,
        middle.z + half,
    )
}

/// The floor, in slabs round the two holes the baths take out of it.
///
/// One slab with a hole in it is not a thing a box can be, and pieces are
/// what the nook's back wall already does round the way down.
/// `room::Room::grounds` gathers these with every other room's.
pub fn floors(reaches: f32) -> Vec<Aabb> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let floor = floor();
    let back = foot - DEEP;
    let far_side = side + SPAN;
    // The floor runs south under the wall it shares with the cellar, to meet
    // that room's slab rather than stopping at the wall's own face. `near` is
    // the wall's face and the cellar's slab stops at the wall's middle, so
    // stopped there this left half a wall's width with no ground under it at
    // all, across the whole of the doorway. `garden::ground` carries the same
    // sentence for the same fault in the garden's door.
    let south = side - THICK * 0.5;
    let mut pieces = cut_out((back, foot, south, far_side), hole(reaches));

    // and again for the tub, on what the pool left. Spec 0219 sank it, so
    // there are two baths in this floor and not one.
    pieces = pieces
        .into_iter()
        .flat_map(|piece| cut_out(piece, tub_hole(reaches)))
        .collect();

    pieces
        .into_iter()
        .map(|(one, two, three, four)| {
            Aabb::from_center_size(
                vec3((one + two) * 0.5, floor - THICK * 0.5, (three + four) * 0.5),
                vec3(two - one, THICK, four - three),
            )
        })
        .collect()
}

/// Every box the room is built of, and what each one is.
///
/// The wall it shares with the cellar is the cellar's own, cut round the way
/// through by `cellar::shell`. Built here as well it would be two walls in one
/// place, which is the stippled grey rectangle this building has already drawn
/// twice.
/// The legs under one bench, standing on `stands_on`, with `front` the way
/// its open edge faces.
///
/// See `LEG`. The run is whichever way the seat is long, which is the axis
/// `front` is not.
fn bench_legs(top: &Aabb, stands_on: f32, front: Vec3) -> Vec<(Aabb, Made)> {
    let middle = top.center();
    let size = top.size();
    // the horizontal axis `front` is not, as a mask
    let along = vec3(front.z.abs(), 0.0, front.x.abs());
    let run = (size * along).max_element();
    let deep = (size * front.abs()).max_element();
    let span = run - LEG_END * 2.0;
    let many = (span / LEG_EVERY).round().max(1.0) as usize + 1;
    let under = middle + front * (deep * 0.5 - LEG * 0.5 - LEG_SET);
    let mut out = Vec::new();

    for n in 0..many {
        let at = under + along * (span * (n as f32 / (many - 1) as f32 - 0.5));

        out.push((
            Aabb::from_center_size(
                vec3(at.x, (stands_on + top.min.y) * 0.5, at.z),
                vec3(LEG, top.min.y - stands_on, LEG),
            ),
            Made::Bench,
        ));
    }

    out
}

pub fn built(reaches: f32) -> Vec<(Aabb, Made)> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let floor = floor();
    let back = foot - DEEP;
    let far_side = side + SPAN;
    let (from_x, to_x, from_z, to_z) = hole(reaches);
    let mut out = Vec::new();

    out.extend(floors(reaches).into_iter().map(|slab| (slab, Made::Tile)));

    // the basin: its floor, and the four sides of the hole, which are what you
    // see of the pool from anywhere in the room
    out.push((
        Aabb::from_center_size(
            vec3(
                (from_x + to_x) * 0.5,
                floor - POOL_DEEP - THICK * 0.5,
                (from_z + to_z) * 0.5,
            ),
            vec3(to_x - from_x, THICK, to_z - from_z),
        ),
        Made::Basin,
    ));
    // the sides stop at the underside of the floor rather than level with its
    // top. Level with it they are coplanar with every tile they meet, and two
    // opaque surfaces in one plane are the stripes that ran round this pool.
    let wall = POOL_DEEP - THICK;
    let middle_y = floor - THICK - wall * 0.5;
    for (middle, size) in [
        (
            vec3(from_x - THICK * 0.5, middle_y, (from_z + to_z) * 0.5),
            vec3(THICK, wall, to_z - from_z),
        ),
        (
            vec3(to_x + THICK * 0.5, middle_y, (from_z + to_z) * 0.5),
            vec3(THICK, wall, to_z - from_z),
        ),
        (
            vec3((from_x + to_x) * 0.5, middle_y, from_z - THICK * 0.5),
            vec3(to_x - from_x, wall, THICK),
        ),
        (
            vec3((from_x + to_x) * 0.5, middle_y, to_z + THICK * 0.5),
            vec3(to_x - from_x, wall, THICK),
        ),
    ] {
        out.push((Aabb::from_center_size(middle, size), Made::Basin));
    }

    // the steps down into it, on the side you arrive at. Each one reaches
    // further out into the water than the one above it, which is the way round
    // a flight is: written the other way the treads nest inside each other and
    // the whole thing is one block with a single rise of two steps, which is
    // what you cannot climb out of.
    //
    // One more riser than there are treads, because the basin's own floor is
    // the bottom of the flight. Counted as one tread per riser the lowest tread
    // sat exactly on the floor and was a box of no height at all.
    //
    // **A flight at each end rather than one.** Five by eight, the far corner
    // was four metres from the steps. Fifty by twenty five, it is twenty five
    // metres of swimming at `WADE` pace, which is fourteen seconds of holding
    // a key down to get out of a pool. Two flights halve the worst of it to a
    // length of the short way, and a bath with a way out at each end is what
    // the building would have had anyway.
    let riser = POOL_DEEP / (STEPS + 1) as f32;
    for side in [-1.0f32, 1.0] {
        let edge = if side < 0.0 { from_z } else { to_z };

        for n in 0..STEPS {
            let top = floor - (n as f32 + 1.0) * riser;
            let reach = (n as f32 + 1.0) * TREAD;

            out.push((
                Aabb::from_center_size(
                    vec3(
                        (from_x + to_x) * 0.5,
                        (top + floor - POOL_DEEP) * 0.5,
                        edge - side * reach * 0.5,
                    ),
                    vec3(to_x - from_x, top - (floor - POOL_DEEP), reach),
                ),
                Made::Step,
            ));
        }
    }

    // the near side, where the cellar is. A plain wall, back to foot, with
    // nothing cut in it.
    //
    // **It used to carry the way through and does not any more.** Spec 0201
    // dug this room's floor 4.6 under the cellar's, so its ceiling is at
    // -3.6 and the cellar's floor is at -3.0: the doorway is above this
    // wall's top, not in it. What the wall has to close is everything from
    // this room's floor up to its own ceiling, and above that is the roof
    // and then earth. The cellar's own wall, which used to close the ten of
    // eighteen the cellar reached, closes nothing of this room now.
    //
    // **In two pieces round the foot of the well, which it was one slab
    // over until 2026-12-16.** The flight comes down through this wall's
    // last 0.3, so the wall's top ran under the first tread for the whole
    // 3.4 of the shaft: a floor at -3.6 buried inside a solid that reaches
    // -3.005, which nothing can see and nothing can stand on.
    //
    // `walk` found it. The ground is looked for a step below your feet,
    // and a body on the second tread has its feet at -3.23: the tread
    // above tops out at -3.005, which is over its head and out of that
    // window, and this wall's top at -3.6 is in it. So a body that slid a
    // finger's width onto the top tread's lip was set down 0.37 inside it,
    // on a surface that is not a surface, with the way out 0.6 over its
    // head and `over_a_step` refusing anything past 0.42. Stuck for good,
    // two treads from the cellar.
    //
    // Jake, 2026-12-16, from a clip: *something makes it a struggle to get
    // back up*. His run reached the top tread three times and slid back
    // each time. What hid it from the suite is that `walked` climbed
    // without the budget `walk::CLIMBS` paces the real stair by, and a
    // body free to climb every frame takes the step before it can fall
    // into this.
    let shaft = well(reaches);

    for (one, two) in [(back, shaft.min.x), (shaft.max.x, foot)] {
        if two - one <= 1e-4 {
            continue;
        }

        out.push((
            Aabb::new(
                vec3(one, floor, side - THICK),
                vec3(two, floor + TALL, side),
            ),
            Made::Wall,
        ));
    }

    // three walls and a ceiling. The fourth is the cellar's.
    for (middle, size) in [
        (
            vec3(
                back - THICK * 0.5,
                floor + TALL * 0.5,
                (side + far_side) * 0.5,
            ),
            vec3(THICK, TALL, SPAN + THICK * 2.0),
        ),
        (
            vec3(
                foot + THICK * 0.5,
                floor + TALL * 0.5,
                (side + far_side) * 0.5,
            ),
            vec3(THICK, TALL, SPAN + THICK * 2.0),
        ),
        (
            vec3(
                (back + foot) * 0.5,
                floor + TALL * 0.5,
                far_side + THICK * 0.5,
            ),
            vec3(DEEP, TALL, THICK),
        ),
    ] {
        out.push((Aabb::from_center_size(middle, size), Made::Wall));
    }

    // the roof, in four pieces round the hole the well comes down through.
    //
    // One slab with a hole in it is not a thing a box can be, which is what
    // `floors` already says of the pool.
    for (one, two, three, four) in [
        (back, shaft.min.x, side, far_side),
        (shaft.max.x, foot, side, far_side),
        (shaft.min.x, shaft.max.x, side, shaft.min.z),
        (shaft.min.x, shaft.max.x, shaft.max.z, far_side),
    ] {
        if two - one <= 1e-4 || four - three <= 1e-4 {
            continue;
        }

        out.push((
            Aabb::new(
                vec3(one, floor + TALL, three),
                vec3(two, floor + TALL + THICK, four),
            ),
            Made::Wall,
        ));
    }

    out.extend(stairwell(reaches));
    out.extend(cedar(reaches));
    out.extend(timber(reaches));
    out
}

/// How far inside the tub's footprint a place stands, in metres.
///
/// **One answer and not two**, because where the tub stops is asked about
/// by the wall built on it, by the foam that has to end at it and by the
/// water that has to be held inside it. Negative outside.
///
/// Square since spec 0219 sank it. It was a rounded box while the tub was
/// a turned cedar shell, and the arc is in the history rather than here.
pub fn inside_tub(at: Vec3, wide: f32, x: f32, z: f32) -> f32 {
    let off = vec2((x - at.x).abs(), (z - at.z).abs()) - Vec2::splat(wide * 0.5);

    -(off.max(Vec2::ZERO).length() + off.x.max(off.y).min(0.0))
}

/// How far in from the wall the seat round the basin reaches, how wide
/// the tiled border round the lip is, how proud of the floor it stands and
/// how far back from the lip it starts.
///
/// **Spec 0248: the last one is the inner face, and it is a separate
/// question from the top.** Lifting the border by `TUB_BORDER_UP` took its
/// top out of the floor's plane and the two stopped fighting there, which
/// is what spec 0219 was after. Its inner face was still flush with the
/// floor slab's cut face at the lip, 29 cm of it over 18.8 m on each side,
/// and that speckled instead.
pub const TUB_LEDGE: f32 = 0.55;
pub const TUB_BORDER: f32 = 0.42;
pub const TUB_BORDER_UP: f32 = 0.012;
pub const TUB_BORDER_BACK: f32 = 0.06;

/// How many risers the way in has, and how much further in each tread
/// reaches than the one above it.
///
/// **Five, because a body steps a quarter of a metre.**
/// `blitzkit::reach::STEP` is 0.25 and the basin is a metre deep, so four
/// risers is 0.255 and is a wall. Written with one tread and the seat for
/// the rest, which is what this had first, the climb out was 0.45 in one
/// go and the walking test sat on the bottom for twelve seconds.
///
/// Each tread reaches further in than the one above, because written the
/// other way they nest and the whole flight is a single block with one
/// rise, which is what the pool's steps were.
pub const TUB_WAY_IN: usize = 5;
pub const TUB_TREAD_IN: f32 = 0.40;

/// The tub's basin: the hole it is sunk into, the seat round it, the way
/// in, and the border round its lip.
///
/// **It used to be a vessel standing on the floor.** Spec 0219. Jake,
/// 2026-12-09: *it might be easier for a lot of reasons if the tub was
/// below ground like the pool.* It was. What stood there was a cedar
/// shell three metres of wall from any angle you looked at the room, lit
/// from outside by nineteen lamps of its own, and the engine's water had
/// to be held inside its turned corners by hand. Sunk, the wall is a hole,
/// the nineteen lamps are nothing, and the room has two baths in one floor
/// rather than a pool and a tank.
///
/// **Square, where the shell was turned.** Spec 0206 turned the corners
/// on a radius of 4.2 and this drops them: the floor is built of boxes, a
/// rounded hole in one is a collar mesh over a square cut with a staircase
/// of boxes to stand on, and Jake, asked, chose to sink it square and
/// decide about the turn once he has walked it.
fn cedar(reaches: f32) -> Vec<(Aabb, Made)> {
    let (surface, wide, deep) = tub(reaches);
    let floor = floor();
    let half = wide * 0.5;
    let bottom = surface.y - deep;
    let sides = [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
    let mut out = Vec::new();

    // the basin's floor, run out under the walls so that its own edges are
    // buried in them rather than showing at the foot of each one
    out.push((
        Aabb::from_center_size(
            vec3(surface.x, bottom - THICK * 0.5, surface.z),
            vec3(wide + THICK * 2.0, THICK, wide + THICK * 2.0),
        ),
        Made::Tub,
    ));

    // the four sides of the hole, stopping at the underside of the floor
    // rather than level with its top. Level with it they are coplanar with
    // every tile they meet, and two opaque faces in one plane are the
    // stripes that ran round the pool.
    let wall = floor - THICK - bottom;
    for (along, across) in sides {
        out.push((
            Aabb::from_center_size(
                vec3(
                    surface.x + along * (half + THICK * 0.5),
                    floor - THICK - wall * 0.5,
                    surface.z + across * (half + THICK * 0.5),
                ),
                vec3(
                    if along == 0.0 { wide } else { THICK },
                    wall,
                    if along == 0.0 { THICK } else { wide },
                ),
            ),
            Made::Tub,
        ));
    }

    // the seat, a ledge round all four sides. It is what makes this a hot
    // tub rather than a plunge pool: stood in it the water is at your
    // waist, and sat on this it is at your shoulder. The four runs lap at
    // the corners, which is a face inside a solid and hidden.
    for (along, across) in sides {
        out.push((
            Aabb::from_center_size(
                vec3(
                    surface.x + along * (half - TUB_LEDGE * 0.5),
                    bottom + TUB_SEAT * 0.5,
                    surface.z + across * (half - TUB_LEDGE * 0.5),
                ),
                vec3(
                    if along == 0.0 { wide } else { TUB_LEDGE },
                    TUB_SEAT,
                    if along == 0.0 { TUB_LEDGE } else { wide },
                ),
            ),
            Made::Tub,
        ));
    }

    // the way in, on the side the pool is
    for n in 0..TUB_WAY_IN {
        let top = bottom + (floor - bottom) * (n + 1) as f32 / TUB_WAY_IN as f32;
        let reach = TUB_TREAD_IN * (TUB_WAY_IN - n) as f32;

        out.push((
            Aabb::from_center_size(
                vec3(
                    surface.x,
                    (bottom + top) * 0.5,
                    surface.z - half + reach * 0.5,
                ),
                vec3(wide * 0.4, top - bottom, reach),
            ),
            Made::Step,
        ));
    }

    // and the border round the lip, laid on the floor rather than in it
    // and standing back from the lip rather than running to it. Sunk into
    // the floor the two tops are one plane; run to the lip the two inner
    // faces are one plane. Both speckle, and this border has now done
    // each of them once.
    for (along, across) in sides {
        let from_lip = TUB_BORDER_BACK + TUB_BORDER * 0.5;
        let out_to = wide + (TUB_BORDER + TUB_BORDER_BACK) * 2.0;

        out.push((
            Aabb::from_center_size(
                vec3(
                    surface.x + along * (half + from_lip),
                    floor - THICK * 0.5 + TUB_BORDER_UP,
                    surface.z + across * (half + from_lip),
                ),
                vec3(
                    if along == 0.0 { out_to } else { TUB_BORDER },
                    THICK,
                    if along == 0.0 { TUB_BORDER } else { out_to },
                ),
            ),
            Made::Band,
        ));
    }

    out
}

/// How fat the handrail's tube is.
pub const RAIL_FAT: f32 = 0.055;

/// How high the grip stands over the deck it is bolted to.
pub const RAIL_UP: f32 = 1.25;

/// How far over the tub the rail leans, which is twice the arc's radius.
///
/// **Far enough to land in the water**, which is what the thing is for.
/// The foot stands clear of the bottom step and the rim is a metre from
/// there, so an arc shorter than that comes down on the deck it started
/// from and is a croquet hoop.
pub const RAIL_OVER: f32 = 1.85;

/// How far under the water the far end goes.
///
/// **Measured from the water and not from the deck the foot is on.** Read
/// as a drop from the foot it put the end half a metre below the floor,
/// which is through the tub's own base.
pub const RAIL_UNDER: f32 = 0.30;

/// How far apart the two rails stand, which is the way in they mark.
pub const RAIL_APART: f32 = 2.2;

/// How far in front of the bottom step the rail's foot is planted.
pub const RAIL_CLEAR: f32 = 0.35;

/// How many steps round the handrail's tube, and how many along it.
pub const RAIL_ROUND: u32 = 12;

/// How many steps along the handrail's tube.
pub const RAIL_ALONG: u32 = 48;

/// Where the handrail's foot stands, one each side of the steps.
///
/// **Beside the steps and not anywhere**, because a rail is the thing you
/// hold while using them. Jake, 2026-12-08, with a photograph of a tub:
/// one arcs out of the water, over the rim and down to the deck.
pub fn rails(reaches: f32) -> Vec<Vec3> {
    let (surface, wide, _) = tub(reaches);
    // the deck outside the border, on the side the pool is. Clear of the
    // lip rather than on it: planted on the tread, the post rises out of
    // the step it is meant to help you down.
    let foot = surface.z - wide * 0.5 - TUB_BORDER - RAIL_CLEAR;

    [-1.0f32, 1.0]
        .iter()
        .map(|across| vec3(surface.x + across * RAIL_APART * 0.5, floor(), foot))
        .collect()
}

/// The centreline of a handrail, in its own frame: up out of the deck,
/// over in a half turn, and down into the water.
///
/// Three runs rather than one curve, because that is what a bent tube is:
/// a straight length, a bend, and another straight length. `t` runs nought
/// to one, by length rather than by part, so the sweep's steps land evenly
/// along it instead of crowding into the bend.
///
/// **It leans towards `+z`**, which is where the tub is from the steps.
/// Leaning the other way it came down three metres out on the open floor,
/// and the test below reads the end's place rather than its shape for
/// exactly that reason: the arc was the right arc, pointed backwards.
pub fn rail_along(t: f32) -> Vec3 {
    let round = RAIL_OVER * 0.5;
    let rise = RAIL_UP - round;
    let bend = std::f32::consts::PI * round;
    // the far end, under the water. Sunk, the water is below the deck the
    // post stands on rather than above it, so this is negative and the
    // rail's second straight run is the longer of the two.
    let ends_at = -TUB_FREEBOARD - RAIL_UNDER;
    let down = rise - ends_at;
    let gone = t.clamp(0.0, 1.0) * (rise + bend + down);

    if gone < rise {
        vec3(0.0, gone, 0.0)
    } else if gone < rise + bend {
        let turn = (gone - rise) / round;

        vec3(0.0, rise + round * turn.sin(), round * (1.0 - turn.cos()))
    } else {
        vec3(0.0, rise - (gone - rise - bend), RAIL_OVER)
    }
}

/// One handrail, swept round [`rail_along`], standing at the origin.
pub fn rail_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::surface(RAIL_ROUND, RAIL_ALONG, |u, v| {
        let step = 0.5 / RAIL_ALONG as f32;
        let on = rail_along(v);
        // read off the path rather than worked out from it, so a bend and
        // a straight are framed the same way and the tube does not kink
        // where they meet
        let way = (rail_along((v + step).min(1.0)) - rail_along((v - step).max(0.0))).normalize();
        // the rail runs in one upright plane, so the circle it sweeps is
        // spanned by the room's own x and whatever is across the path in
        // that plane
        let across = vec3(1.0, 0.0, 0.0);
        let other = way.cross(across).normalize();
        let round = -u * std::f32::consts::TAU;

        on + (across * round.cos() + other * round.sin()) * RAIL_FAT
    });
    mesh.compute_normals();

    mesh
}

/// The boxes that make the handrails solid, which the room does not draw:
/// [`rail_mesh`] is what you see there.
///
/// **Because a rail you walk through is not one.** Sampled along the tube
/// rather than written out, so the boxes follow whatever [`rail_along`]
/// does and cannot come apart from it.
pub fn rail_boxes(reaches: f32) -> Vec<Aabb> {
    let mut out = Vec::new();

    for foot in rails(reaches) {
        for n in 0..RAIL_ALONG {
            let one = foot + rail_along(n as f32 / RAIL_ALONG as f32);
            let two = foot + rail_along((n + 1) as f32 / RAIL_ALONG as f32);

            out.push(Aabb::new(
                one.min(two) - Vec3::splat(RAIL_FAT),
                one.max(two) + Vec3::splat(RAIL_FAT),
            ));
        }
    }

    out
}

/// The sauna: four walls round a doorway, a roof, two benches and a stove.
fn timber(reaches: f32) -> Vec<(Aabb, Made)> {
    let box_ = sauna(reaches);
    let middle = box_.center();
    let (lo, hi) = (middle - box_.size() * 0.5, middle + box_.size() * 0.5);
    let wall = THICK * 0.5;
    let mut out = Vec::new();

    // two walls whole, and the roof over them.
    //
    // **No timber on the far side.** Spec 0220. The box's far face is the
    // room's end wall, so a wall built there is a second wall in one place,
    // which is the stippled grey rectangle this building has drawn twice.
    for (at, size) in [
        (
            vec3(lo.x - wall * 0.5, middle.y, middle.z),
            vec3(wall, SAUNA.y, SAUNA.z),
        ),
        (
            vec3(middle.x, middle.y, lo.z - wall * 0.5),
            vec3(SAUNA.x, SAUNA.y, wall),
        ),
    ] {
        out.push((Aabb::from_center_size(at, size), Made::Timber));
    }

    // the roof, oversailing the three sides it has and stopping dead at the
    // room's wall on the fourth, which it used to carry on 15 cm into
    out.push((
        Aabb::new(
            vec3(lo.x - wall, hi.y, lo.z - wall),
            vec3(hi.x, hi.y + wall, hi.z + wall),
        ),
        Made::Timber,
    ));

    // and the fourth side, in two pieces with the way in between them.
    //
    // **The only side it can be.** Spec 0220. The far side is the room's
    // end wall, and the near side is 15 cm off the stairwell's, so a door
    // on either opens onto masonry. Built on the far side, which is where
    // it was, the two jambs stood inside the room's wall and the sauna was
    // sealed: a walk at it from four metres away stopped dead outside.
    // `the_sauna_has_a_door_you_fit_through` passed throughout, because it
    // measured the gap and never asked what was on the other side of it.
    let rest = (SAUNA.x - SAUNA_DOOR) * 0.5;
    for across in [-1.0f32, 1.0] {
        out.push((
            Aabb::from_center_size(
                vec3(
                    middle.x + across * (SAUNA_DOOR + rest) * 0.5,
                    middle.y,
                    hi.z + wall * 0.5,
                ),
                vec3(rest, SAUNA.y, wall),
            ),
            Made::Timber,
        ));
    }

    // two tiers of bench along the back, and down both long walls with
    // them.
    //
    // **The sides are what the length is for.** See `SAUNA`. Across the
    // back on its own, a longer sauna was a longer walk to the only seat
    // in it.
    //
    // The back one runs wall to wall rather than stopping `wall` short of
    // each side, which is what it used to do and which left a 15 cm slot
    // behind nothing. The sides start where it ends, so no two of them
    // share a top: two bench tops in one plane is the speckle this
    // building has drawn seven times.
    let starts = lo.z + wall + BENCH;
    let ends = stove_at(reaches).z - STOVE.z * 0.5 - BENCH_CLEARS;

    for (tier, up) in [BENCH_LOW, BENCH_HIGH].iter().copied().enumerate() {
        // what this tier's legs stand on: the floor for the low one, the
        // low one's own seat for the high one. See `LEG`.
        let stands_on = match tier {
            0 => lo.y,
            _ => lo.y + BENCH_LOW + BENCH_SLAB * 0.5,
        };

        let back = Aabb::from_center_size(
            vec3(middle.x, lo.y + up, lo.z + BENCH * 0.5 + wall),
            vec3(SAUNA.x, BENCH_SLAB, BENCH),
        );

        out.extend(bench_legs(&back, stands_on, Vec3::Z));
        out.push((back, Made::Bench));

        // **Both sides the same length, and only one of them has the stove
        // on it.** The other could run on to the door and does not: two
        // benches facing each other across a gangway are one bench, and
        // one of them stopping a metre short of the other is a thing you
        // would notice sitting on it.
        for across in [-1.0f32, 1.0] {
            let side = Aabb::from_center_size(
                vec3(
                    middle.x + across * (SAUNA.x - BENCH) * 0.5,
                    lo.y + up,
                    (starts + ends) * 0.5,
                ),
                vec3(BENCH, BENCH_SLAB, ends - starts),
            );

            out.extend(bench_legs(&side, stands_on, Vec3::X * -across));
            out.push((side, Made::Bench));
        }
    }

    // and the stove in the corner by the door
    out.push((
        Aabb::from_center_size(stove_at(reaches), STOVE),
        Made::Stove,
    ));

    // and a shaded lamp in the corner over the benches, which is where a
    // sauna's light actually is. See `lantern_at` for why the stove alone
    // could not be it.
    let shade = lantern_at(reaches);
    out.push((Aabb::from_center_size(shade, LANTERN), Made::Timber));
    out.push((
        Aabb::from_center_size(
            shade - Vec3::Y * LANTERN.y * 0.46,
            vec3(LANTERN.x * 0.72, LANTERN.y * 0.12, LANTERN.z * 0.72),
        ),
        Made::Brass,
    ));

    out
}

/// The sauna's lamp, in the corner over the benches, and the slatted shade
/// it sits behind.
///
/// **Because the stove is at the wrong height to be a room's only light.**
/// Spec 0223 gave it the range to reach the far end, and the far end lit
/// up, but every upward face stayed black: the stove's lamp sits 0.89 above
/// the floor and the upper bench's top is at 1.0, so the one surface you
/// actually sit on was lit edge-on at best and from underneath at worst.
/// Jake sent the picture of it, 2026-12-09, with two benches drawn as
/// voids.
///
/// A real sauna's light is high in a corner behind a wooden shade, so that
/// is what this is, and [`lantern_lamp`] comes off it rather than being
/// listed beside it.
pub const LANTERN: Vec3 = vec3(0.26, 0.30, 0.26);
pub const LANTERN_LIT: f32 = 0.28;
pub const LANTERN_RANGE: f32 = 5.2;

pub fn lantern_at(reaches: f32) -> Vec3 {
    let box_ = sauna(reaches);
    let (lo, hi) = (
        box_.center() - box_.size() * 0.5,
        box_.center() + box_.size() * 0.5,
    );
    let wall = crate::room::THICK * 0.5;

    vec3(
        hi.x - LANTERN.x * 0.5 - wall,
        hi.y - LANTERN.y * 0.5 - wall,
        lo.z + LANTERN.z * 0.5 + wall,
    )
}

/// Where its light comes from, which is the open underside of the shade.
pub fn lantern_lamp(reaches: f32) -> Vec3 {
    lantern_at(reaches) - Vec3::Y * LANTERN.y * 0.5
}

/// How many sconces run down each long wall, what they throw, and how far.
///
/// Every lamp in this room sits in one. A light with no fitting is a bright
/// patch on a wall and no reason for it, which the cellar was told off for, and
/// this room had it worse: the lamps hung along the ceiling and the sconces
/// stood on a wall, so the ceiling glowed at nothing and the sconces were dark.
///
/// **The reach came down on 2026-11-28 and the brightness did not.** Making
/// the room photo-dark wanted the sconces to stop being room lighting, and
/// the first pass took `LAMP_LIT` to 0.20 to do it.
/// `behind::tests::its_lamps_are_the_faintest_and_coolest_in_the_building`
/// said no: spec 0011 makes the space behind the wall the faintest light in
/// this building on purpose, at 0.42, and that is what the room is for.
///
/// Shortening the reach from 3.2 to 1.5 gets the same picture honestly. A
/// sconce is a bright fitting with a small pool under it, which is what the
/// photograph's deck lamps are, rather than a dim thing washing a wall.
/// **How far apart they stand, and on all four walls.** This was four a
/// wall, on the two walls that run along `DEEP`, which was the room's long
/// axis until spec 0201 swapped them. Left alone, eight sconces lit a room
/// of two and a half thousand square metres and the two seventy nine metre
/// walls had no fitting on them at all: the picture came back a dark hall
/// with four lamps at one end of it.
pub const SCONCE_STEP: f32 = 5.5;
///
/// **Spec 0252 put the strength up and left the reach alone.** A reach of
/// 2.9 against a `SCONCE_STEP` of 5.5 is a bubble that does not meet its
/// neighbour, so the wall between two sconces had nothing on it and a
/// shininess-32 highlight was standing in for the room's light. Nine
/// metres lights the wall properly and is wrong: a lamp here casts no
/// shadow, only two in the building may, so past the thickness of a wall
/// it lights the next room through it. At nine the bridge, the cellar,
/// the field, the garden, the pond and the skies all moved, and the
/// picture tests are what said so. 2.9 is how far a lamp in this room can
/// reach and stay in it.
///
/// The light the wall needed came from `DIM` instead, which is the room's
/// own share of the fill and goes nowhere.
pub const LAMP_LIT: f32 = 1.2;
pub const LAMP_RANGE: f32 = 2.9;

/// How the baths' stonework takes a highlight.
///
/// **Glazed tile and not a mirror.** One and 32 is what every push in the
/// engine hands out, and 32 is a wide enough lobe to smear across a whole
/// wall at a grazing angle: looking down the length of this room, that
/// smear was most of what lit it, and Jake read it off twice as the walls
/// being highly reflective. 110 is a defined highlight rather than a
/// sheen, and 0.22 is tile rather than glass.
///
/// This is not the whole of what he was seeing. With the strength at
/// exactly nought the wall still read as polish, because a wall of one
/// flat colour does. The tiling in `facing` is the other half.
pub const STONE_SHINE: f32 = 110.0;
pub const STONE_GLOSS: f32 = 0.22;

/// And the sauna's own, which is the opposite: close, low and orange, so that
/// stepping into it is stepping into a different warmth.
pub const SAUNA_LIT: f32 = 0.55;
/// **Far enough to reach the other end of its own room.** Spec 0223. It
/// was 3.2 in a room whose furthest corner from the stove is 5.2 away, so
/// the half of the sauna away
/// from the stove had no light on it at all and read a mean of 15 of 255
/// with a spread of 2: a black card. Every puff of steam in it was
/// therefore the only lit thing in the picture, which is why they read as
/// balls however they were shaped.
///
/// **7.6 since the room went to 7.2 long.** The furthest corner from the
/// stove is 7.3 away now. This number is the one that has to follow the
/// box: it is written as a reach and the test is what holds it to the
/// diagonal, since a reach and a diagonal are two questions that happen
/// to have close answers.
pub const SAUNA_RANGE: f32 = 7.6;

/// How far apart the sconces down the well stand, measured along its run.
///
/// **Its own number and not [`SCONCE_STEP`].** That one is 5.5 across a
/// flat floor with a ceiling four metres over it. This is a flight that
/// drops [`DUG`] in [`well_runs`], so each lamp here stands lower than the
/// one above it as well as further along, and a bubble of [`LAMP_RANGE`]
/// covers less of a way down than it does of a floor. The two numbers
/// would not stay equal if either room changed shape, which is the test
/// for whether a thing is said once or twice.
pub const WELL_SCONCE_STEP: f32 = 2.0;

/// Where the sconces hang: down both long walls, down the well, and clear
/// of the way through.
pub fn sconces(reaches: f32) -> Vec<Vec3> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let far_side = side + SPAN;
    let floor = floor();
    let door = doorway(reaches);
    let mut out = Vec::new();

    let back = foot - DEEP;
    let count = |run: f32| ((run / SCONCE_STEP).round() as usize).max(1);

    // the two walls that run along the room's depth, which is the way the
    // cellar's wall runs
    for (face, into) in [(side + SKIN, 1.0f32), (far_side, -1.0)] {
        let many = count(DEEP);

        for n in 0..many {
            let along = foot - DEEP * (n as f32 + 0.5) / many as f32;

            // never in the doorway, which is the one piece of wall that has to
            // stay empty
            if into > 0.0 && (along - door.x).abs() < DOOR * 0.5 + SCONCE.x {
                continue;
            }

            out.push(vec3(
                along,
                floor + SCONCE_UP,
                face + into * (SCONCE.z * 0.5 + PIER_OUT),
            ));
        }
    }

    // and the two that run the room's span, which are the long ones now
    for (face, into) in [(foot, -1.0f32), (back, 1.0)] {
        let many = count(SPAN);

        for n in 0..many {
            let along = side + SPAN * (n as f32 + 0.5) / many as f32;

            out.push(vec3(
                face + into * (SCONCE.z * 0.5 + PIER_OUT),
                floor + SCONCE_UP,
                along,
            ));
        }
    }

    // and down the well, which had none.
    //
    // Jake, 2026-12-16, standing in the cellar with the door open: a flat
    // navy field where the way down should be. Measured off the frame,
    // every face in the shaft came back 29,32,94 and so did the floor and
    // the treads, which is one ambient and no lamp. The only lit thing in
    // the picture was the tub's foam glowing up through the way out at the
    // bottom, and from the doorway that reads as a hole in the building
    // with a patch of sky in it.
    //
    // This is `glass::stair_sconces`' fault again in another stair: a
    // flight that borrows its light from the room it leaves is dark
    // halfway down whatever is done to either room. The cellar's lamps
    // stop at its wall and the room's own stop at the far end of the
    // shaft, so the six metres between them had nothing.
    //
    // **Staggered, one wall then the other**, which is how a flight is
    // lit and is what makes three lamps enough: a facing pair lights one
    // tread twice and the ones below it not at all.
    let shaft = well(reaches);
    let run = well_runs();
    let many = ((run / WELL_SCONCE_STEP).round() as usize).max(1);

    for n in 0..many {
        let along = run * (n as f32 + 0.5) / many as f32;
        let (face, into) = match n % 2 {
            0 => (shaft.min.x, 1.0f32),
            _ => (shaft.max.x, -1.0),
        };

        out.push(vec3(
            face + into * (SCONCE.z * 0.5 + PIER_OUT),
            // over the tread under it, and not over either floor. The
            // flight's slope is `DUG` over `run`: measured from this
            // room's floor the first lamp would be buried in the cellar's
            // slab, and from the cellar's the last would be four metres
            // up in the dark.
            -cellar::DOWN - along * DUG / run + SCONCE_UP,
            shaft.min.z + along,
        ));
    }

    // **and none of them inside the sauna.** Spec 0222. The sauna is built
    // against the room's end wall and has no timber of its own on that
    // side, so a sconce on that wall is a brass bracket and a lit bowl
    // standing in the steam. `lamps` comes off this list, so a sconce left
    // out here takes its light with it and there is nothing to remember.
    let box_ = sauna(reaches);
    let (lo, hi) = (
        box_.center() - box_.size() * 0.5,
        box_.center() + box_.size() * 0.5,
    );

    out.retain(|at| {
        let bowl = Aabb::from_center_size(*at, SCONCE + Vec3::splat(PIER_OUT));

        (bowl.max.min(hi) - bowl.min.max(lo)).min_element() <= 1e-3
    });

    out
}

/// Where every lamp in the room hangs, which is in a sconce and nowhere else.
///
/// Derived rather than listed. Two lists of where the light comes from is two
/// lists that drift, and these two did: the lamps were along the ceiling and
/// the fittings were on the walls.
pub fn lamps(reaches: f32) -> Vec<Vec3> {
    sconces(reaches)
        .into_iter()
        .map(|at| at + Vec3::Y * SCONCE.y * 0.55)
        .collect()
}

/// The lights set into the pool's own walls, under the water. Spec 0082.
///
/// **How far down.** Far enough that the surface is between you and the
/// lens from anywhere in the room, which is what makes it light coming up
/// through the water rather than a lamp at the waterline. Shallow enough
/// that the lens itself is still something you can see.
///
/// **0.20 and not 0.40.** At 0.40 the sight line from the room ran two and
/// a half metres through water and Beer's law took the disc out entirely,
/// so the only thing that read was the pool of light it threw on the wall.
/// Jake, 2026-11-15, once the surface was lit over each one: the lens at
/// 0.20. Half as far down is a quarter of the water in the way at the
/// angle anybody looks from.
///
/// It wants the lens under it, which [`POOL_LENS`] is what settles: half
/// of a dome 0.44 across stands higher than this.
pub const POOL_LIGHT_DOWN: f32 = 0.20;

/// How wide the lens is, as a radius, and how far it stands proud of the
/// wall.
///
/// **Proud, and not flush.** A lens level with the lining is two surfaces
/// in one plane, which is the fault this room has already had twice: the
/// stripes round the pool and the chequerboard down its wall.
///
/// **A radius, which is the thing that caught this out.** The dome is
/// twice it across, so at 0.22 it stood 0.44 wide and its top broke the
/// water 0.02 above still once [`POOL_LIGHT_DOWN`] came up to 0.20. 0.16
/// keeps the whole of it four centimetres under at that depth, and a pool
/// light is a small fitting anyway: 0.44 across was always generous for
/// one.
///
/// **0.12 and not 0.16.** Clearing the still surface is not enough: the
/// surface moves, and `tests::every_pool_light_is_under_the_water` asks
/// for [`FREEBOARD`] of margin because that is the one number here saying
/// how far it stands from where it is held. At 0.16 the lens was four
/// centimetres under and an ordinary trough uncovered it.
pub const POOL_LENS: f32 = 0.12;
pub const POOL_BEZEL: f32 = 0.11;

/// How bright one is, how far it carries, and how many to a side.
///
/// **Short and bright rather than long and soft.** The first build gave
/// each of them three metres, which over a pool eight by five is six lamps
/// washing the whole basin evenly: the water came up a shade paler and
/// nothing in the room read as a light.
pub const POOL_LIT: f32 = 3.2;
pub const POOL_RANGE: f32 = 2.1;
pub const POOL_LIGHTS: usize = 3;

/// The light a basin itself throws into the room: how bright the pool's
/// are, how far either basin's carry, and how far apart they sit.
///
/// **One step and one reach for both basins.** Jake, 2026-12-09: *the
/// ceiling above the hottub looks good but the pool should have the same
/// treatment.* They were two sets of numbers answering one question and
/// they had drifted exactly as far apart as the two basins' histories.
/// The pool's six lamps reaching three metres were fitted when it was
/// eight by five; spec 0201 made it twenty-five by fifty and the six
/// stayed. That is the same fault spec 0214 found on the tub and fixed
/// there, left sitting on the pool.
///
/// **And the reach is set by the ceiling.** `TALL` is 4 m over a floor
/// these sit half a metre above, so three never touched it and seven
/// does. How far a lamp over water has to carry to light the ceiling is
/// one question whatever it is floating on.
pub const GLOW_LIT: f32 = 0.40;
pub const GLOW_RANGE: f32 = 7.0;
pub const GLOW_STEP: f32 = 9.0;
/// How far over the water they sit.
pub const GLOW_UP: f32 = 0.60;

/// How rough the two waters shade, against the engine's 0.45.
///
/// **Calmer than the default, because the floor is the picture.** The
/// reference Jake gave on 2026-11-28 is a pool whose strongest feature is
/// the tiled floor read through the water, bright under each lamp. The
/// engine's chop bends the normal hard enough that at 0.45, lit only from
/// below, the surface came back as dark marbled swirls with the floor lost
/// under them. It is still water rather than glass: nought is a sheet of
/// cloth, which is what the engine says the default is there to stop.
///
/// The tub keeps more of it, since it is small, hot and blown.
pub const RIPPLE: f32 = 0.14;
pub const TUB_RIPPLE: f32 = 0.30;

/// How much of the building's indoor fill this room keeps.
///
/// **Its own, because the fill is one number for every windowless room.**
/// A pool reads as the light in the room only when the room is darker than
/// the pool, and the cellar and the gallery want the fill they have.
///
/// **Spec 0252 took it to 0.30 and spec 0253 put it back.** The room barely
/// answers this number: at 0.11, at 0.30 and at 0.60 the same frame comes
/// out the same to look at, and only switching the fill off outright
/// blacks the room. So the lift bought nothing, and a number that does
/// nothing is one more thing to explain. Why the room is so deaf to it is
/// written up in 0253 and is not yet understood.
pub const DIM: f32 = 0.11;

/// What the baths do to the colour of the light in them.
///
/// **Spec 0255: a pool hall's light has been off the water.** The building
/// hands every indoor room one fill and that fill is blue, so a neutral
/// surface under it comes out royal blue and a teal one comes out navy:
/// at `DIM` of 1.0 the whole room is plainly blue, floor, piers, ribs and
/// all, and the only green in it is where the caustic net falls. Jake,
/// who had been looking at it longer than anyone: there used to be more
/// green.
///
/// So the room casts its own. Green leads, red and blue fall back, and
/// the three are set so the room is no brighter than it was: this is a
/// colour and not a dimmer, and the brightness is a separate question
/// that has not been answered.
pub const POOL_CAST: Vec3 = vec3(0.9, 1.8, 0.75);

/// The rays each pool light throws up through the surface.
///
/// **What they are for.** Jake's reference on 2026-11-28 is a photograph of
/// a pool at night, and the thing it has that this room did not is a
/// starburst standing over every lamp: a bright core at the waterline with
/// spikes running up, out and diagonally, fading as they go. Without them
/// the lamps are three discs and the room is a lit rectangle.
///
/// **Built rather than reached for.** The engine has no flare, no
/// billboard, no sprite and no bloom, so this is geometry and a picture
/// with alpha in it, the way the bridge's rainbow is. What draws is a
/// cross of two quads, each two sided, so that a star is broadside to you
/// from anywhere round the pool: flat on from the long walls, edge on from
/// the ends, where the other one takes over. One quad alone vanishes when
/// you stand at the deep end, which is half the room.
///
/// **How big.** The lamps sit 2.67 apart along a pool five across. At 0.78
/// out, two neighbours' spikes stop a long way short of touching, and the
/// star still reads as a sixth of the water's width, which is what the
/// photograph has.
pub const RAY_UP: f32 = 0.85;
pub const RAY_OUT: f32 = 0.90;

/// How the star is drawn: how wide its picture is, how wide the core
/// burns, how thin a spike is, and how far the diagonal spikes reach
/// against the straight ones.
///
/// **The diagonals are shorter on purpose.** A star with eight spikes of
/// one length is a snowflake. The photograph has two long ones and the
/// rest falling away, which is what a lens does.
/// How much of its own colour a ray gives off before anything shines on
/// it, per the engine's spec 0105.
///
/// **One and not less.** A ray is light and nothing in this room lights
/// it: the lamp it stands on is inside it, so every face of it points away
/// from its own source and the three nearest the camera drew black until
/// this was a glow rather than a surface.
pub const RAY_GLOW: f32 = 1.0;

pub const RAY_TEXELS: u32 = 256;
pub const RAY_CORE: f32 = 0.075;
pub const RAY_STROKE: f32 = 0.042;
/// How much of itself each spike carries, straight and diagonal.
///
/// **Well under one, so that a spike is a gradient.** At one the alpha
/// saturates along the whole of every arm and the star draws as a solid
/// white cross with an edge you can trace. A ray is something you see
/// through.
pub const RAY_STRAIGHT: f32 = 0.50;
pub const RAY_DIAGONAL: f32 = 0.22;
pub const RAY_CORNER: f32 = 0.46;

/// The soft disc round the core, how bright and how wide.
///
/// **Because spikes alone are a snowflake.** The first build was the core
/// and eight spikes and nothing between them, which read as an ornament
/// sitting on the water rather than as a lamp burning under it. What makes
/// the photograph's lamps look like lamps is that each one sits in a round
/// bloom a good deal wider than the spikes are thick.
pub const RAY_HALO: f32 = 0.12;
pub const RAY_HALO_WIDE: f32 = 0.20;

/// How much of a ray survives being seen from the side.
///
/// **Jake, 2026-11-28, off the reference again: the rays decrease from
/// right to left based on angle.** They do, and it is the one thing in
/// that photograph that is not a property of the lamp. A lamp in a wall
/// throws its light across the pool, so the star is at its biggest when
/// you are standing where it is pointing and shrinks as you move round to
/// its side. The three in the photograph are one fitting repeated: what
/// differs between them is where the camera is.
///
/// Nought would be a flare that disappears entirely edge on, which is
/// wrong: there is still a lamp burning down there and the water over it
/// is still lit. This is what is left at ninety degrees.
pub const RAY_EDGE_ON: f32 = 0.30;

/// What a ray is scaled by, given which way its lamp faces and where the
/// eye is.
///
/// **Squared, because a gentle falloff reads as no falloff.** Straight
/// `dot` leaves a lamp forty five degrees off at seven tenths, which
/// against the one beside it at nine tenths is a difference nobody sees.
/// The photograph's leftmost star is a third of its rightmost.
pub fn ray_faces(facing: Vec3, at: Vec3, eye: Vec3, edge_on: f32) -> f32 {
    let toward = (eye - at).normalize_or_zero();
    let head_on = facing.dot(toward).max(0.0);

    edge_on + (1.0 - edge_on) * head_on * head_on
}

/// A cross of two quads, each two sided, with the star's picture on it.
///
/// It is built about its own middle and a unit across, so that pushing it
/// is a position and a scale rather than arithmetic at every call.
pub fn ray_mesh() -> blitzkit::mesh::MeshData {
    let mut mesh = blitzkit::mesh::MeshData::new(Vec::new(), Vec::new());

    for across in [false, true] {
        let one = blitzkit::mesh::MeshData::surface(1, 1, |u, v| {
            let (along, up) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);

            if across {
                vec3(0.0, up, along)
            } else {
                vec3(along, up, 0.0)
            }
        });

        mesh.extend(&one.two_sided());
    }

    mesh
}

/// The star itself, drawn into a picture whose alpha is the shape of it.
///
/// **Alpha and not colour.** The ray is one colour throughout, which
/// `aim::POOL_RAY` says; what varies over the picture is how much of it is
/// there. Putting the shape in the colour instead leaves a black square
/// round every star wherever the blend does not reach.
pub fn ray_picture() -> blitzkit::texture::TextureData {
    let wide = RAY_TEXELS;
    let mut pixels = vec![0u8; (wide * wide * 4) as usize];
    let half = std::f32::consts::FRAC_1_SQRT_2;

    // one spike, as a line of light that thins to nothing by the time the
    // fade it is given has run out
    let spike = |off: f32, fades: f32| -> f32 {
        if fades <= 0.0 {
            0.0
        } else {
            (-(off / RAY_STROKE).powi(2)).exp() * fades * fades
        }
    };

    for row in 0..wide {
        for column in 0..wide {
            let x = (column as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
            let y = (row as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
            let out = (x * x + y * y).sqrt();

            let straight = (1.0 - out).max(0.0);
            let corner = (1.0 - out / RAY_CORNER).max(0.0);

            let lit = ((-(out / RAY_CORE).powi(2)).exp()
                + RAY_HALO * (-(out / RAY_HALO_WIDE).powi(2)).exp()
                + RAY_STRAIGHT * spike(x, straight)
                + RAY_STRAIGHT * spike(y, straight)
                + RAY_DIAGONAL * spike((x - y) * half, corner)
                + RAY_DIAGONAL * spike((x + y) * half, corner))
            .clamp(0.0, 1.0);

            let at = ((row * wide + column) * 4) as usize;

            // near white, with the blue left to the material, so that one
            // picture would serve a lamp of another colour
            pixels[at] = 222;
            pixels[at + 1] = 238;
            pixels[at + 2] = 255;
            pixels[at + 3] = (lit * 255.0).round() as u8;
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, wide, pixels)
}

/// Where they sit: spread over the surface, derived from the pool rather
/// than listed, the way [`lamps`] comes off [`sconces`].
pub fn glow(reaches: f32) -> Vec<Vec3> {
    let (middle, size, _) = pool(reaches);

    glow_grid(middle, size)
}

/// Lamps on a [`GLOW_STEP`] grid over a basin, [`GLOW_UP`] above its
/// water.
///
/// **Written once because both basins ask it.** Two accounts of this came
/// apart over three specs: the tub's was fixed by spec 0214 and the
/// pool's was not, and nothing could see that they disagreed.
fn glow_grid(middle: Vec3, size: glam::Vec2) -> Vec<Vec3> {
    grid_over(middle, size, GLOW_STEP, GLOW_UP)
}

/// A grid of lamps over a sheet of water, evenly spaced and inset half a
/// step from its edges so none of them sits in a wall.
///
/// **Its step and its height are asked for rather than read from here.**
/// The pool's throw-back and the tub's own lighting both want a grid and
/// want it at different spacings for different reasons: one is what the
/// water gives the room and the other is what lights the water. They
/// happen to share a shape, not a number.
fn grid_over(middle: Vec3, size: glam::Vec2, step: f32, up: f32) -> Vec<Vec3> {
    let across = (size.x / step).round().max(1.0) as usize;
    let along = (size.y / step).round().max(1.0) as usize;
    let mut out = Vec::new();

    for a in 0..across {
        for b in 0..along {
            let one = (a as f32 + 0.5) / across as f32 - 0.5;
            let two = (b as f32 + 0.5) / along as f32 - 0.5;

            out.push(vec3(
                middle.x + one * size.x,
                middle.y + up,
                middle.z + two * size.y,
            ));
        }
    }

    out
}

/// The tub's own lights, and the rays over them.
///
/// **Because a dark tub beside a lit pool reads as a crate.** Jake's
/// reference on 2026-11-28 is a pool lit from inside its own walls, and he
/// asked for the tub as well. Until this the tub had no light of its own at
/// all: once the room went dark round it, the thing you climb into was a
/// black box with black water in it.
///
/// **Two and not six.** The pool is eight metres long and takes three a
/// side. This is 2.2 square, so one in each of the two walls you are not
/// getting in over is a light every metre, which is the same spacing.
///
/// **Measured from the rim and not from the water.** `tub` gives the top of
/// the shell, and the water stands `TUB_FREEBOARD` under that, which is what
/// `rises_to` is set to. Read as a depth below the water, the first build
/// of this stood every lens 0.12 proud of the surface and
/// `tests::every_tub_light_is_under_the_water_and_inside_the_shell` said
/// so. The pool's own number is measured the same way, which is why 0.20
/// there puts a lens 0.13 under.
///
/// **And as deep as 0.30 of water allows.** The tub holds 0.42 to the rim
/// and 0.30 to the water, against the pool's 1.08, so there is no room to
/// keep the pool's share of the depth: a lens at twelve per cent of 0.30
/// would stand out of it. This puts the lens 0.08 under a surface that is
/// blown, with 0.16 still under it to the floor.
pub const TUB_LIGHT_DOWN: f32 = 0.26;
pub const TUB_LENS: f32 = 0.06;
pub const TUB_LIT: f32 = 1.4;
pub const TUB_RANGE: f32 = 4.0;

/// How far the tub's rays reach, against the pool's.
///
/// **Smaller, in the same proportion the tubs are.** A star of the pool's
/// size over a tub 2.2 across stands taller than the thing it is lit by,
/// which reads as a flare dropped on it rather than a lamp under it.
/// How far the tub's lamps are tilted up out of their own wall.
///
/// **Because a tub is looked down into.** The pool is 1.08 deep over eight
/// metres and you meet its lamps across the water. This holds 0.30 over
/// 2.2, so every view of it is from above, and lamps facing flat across
/// put both rays at `RAY_EDGE_ON` from anywhere in the room.
pub const TUB_LAMPS_TILT: f32 = 2.5;

/// And how much of a tub ray survives, which is a good deal more.
///
/// **Because you never meet a tub lamp head on.** The water is 0.30 deep
/// in a tub 2.2 across, so from standing height anywhere in this room the
/// eye is under twenty degrees above it. At the pool's 0.30 floor both of
/// the tub's rays sat at their minimum from every view of the room there
/// is, which is a falloff that only ever subtracts. The pool's lamps face
/// across two and a half metres of water and are met properly.
pub const TUB_EDGE_ON: f32 = 0.72;

pub const TUB_RAY_UP: f32 = 0.46;
pub const TUB_RAY_OUT: f32 = 0.50;

/// How far apart the lamps stand along a wall, in metres.
///
/// **A spacing and not a count.** Spec 0214. Two lamps, one in each of
/// two facing walls, was right for a tub 2.2 metres across. Spec 0201
/// took the tub to eighteen and left them where they were, so a tub of
/// 324 square metres was lit by two lamps reaching 1.3 metres each. The
/// shell was the one thing in the room with nothing on it at all, which
/// is the fault this function's own doc warned about when there was one
/// lamp fewer.
///
/// 3.2 because that is a lamp every three metres or so along the straight
/// of a wall, which on this tub is three a side.
pub const TUB_LAMP_STEP: f32 = 3.2;

/// Where they sit: in two facing walls, under the water, derived from the
/// tub rather than listed.
///
/// Along the straight of a wall and not the whole of it, so that no lamp
/// stands in the corner where two walls meet.
pub fn tub_lights(reaches: f32) -> Vec<(Vec3, f32)> {
    let (at, wide, _) = tub(reaches);
    let run = (wide - TUB_LEDGE * 2.0).max(0.0);
    let many = (run / TUB_LAMP_STEP).round().max(1.0) as usize;
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        for n in 0..many {
            let along = ((n as f32 + 0.5) / many as f32 - 0.5) * run;

            out.push((
                vec3(
                    at.x + side * (wide * 0.5 - TUB_FREEBOARD),
                    at.y - TUB_LIGHT_DOWN,
                    at.z + along,
                ),
                side,
            ));
        }
    }

    out
}

/// What the tub throws back into the room, as [`glow`] does for the pool:
/// how bright, how far, and how far apart they sit.
///
/// **A grid and not one over the middle.** Spec 0214. The pool takes six
/// because one lamp over the middle of a long one lights the middle and
/// leaves both ends; the tub took one because it was 2.2 square, and when
/// spec 0201 made it eighteen the one stayed. A single lamp reaching 2.4
/// metres in a tub nine metres from the middle to any wall lit no part of
/// the shell, which is exactly what this doc said would happen without
/// it: its own lamps are inside it, facing in, so nothing else can.
///
/// **And a grid rather than one.** The pool takes six because one lamp
/// over the middle of a long one lights the middle and leaves both ends;
/// the tub took one because it was 2.2 square, and when spec 0201 made it
/// eighteen the one stayed, reaching 2.4 metres in a tub that is nine
/// from the middle to any wall.
/// The tub's own brightness. Its step and its reach are [`GLOW_STEP`] and
/// [`GLOW_RANGE`], which it shares with the pool.
pub const TUB_GLOW_LIT: f32 = 0.34;

/// Lamps under the tub's water, so that its surface is lit rather than
/// lighting itself. Spec 0386.
///
/// **Two rows down the long walls could not do this.** `tub_lights` puts
/// its lamps at the freeboard on either side with a reach of 4 metres, in
/// a tub that spec 0201 made 18 across: the middle of the water is nearly
/// nine from either wall and gets nothing at all. That is why the water
/// was given a glow of its own, and a glow is light that answers to
/// nothing in the room.
pub fn tub_water_lamps(reaches: f32) -> Vec<Vec3> {
    let (at, wide, _) = tub(reaches);

    grid_over(at, glam::vec2(wide, wide), TUB_WATER_STEP, -TUB_WATER_DOWN)
}

/// How far apart those lamps sit, how far each reaches, how bright it is,
/// and how far under the surface it hangs. Spec 0386.
///
/// **The reach is over twice half the step's diagonal**, 4.5 against 2.1,
/// so every part of the surface is inside several of them at once. At the
/// first spacing tried, 4.5 apart and 22 cm down, each lamp was ten times
/// nearer the water over it than the water half a step away and the grid
/// read as a row of spots on the surface. Hanging them 80 cm down, which
/// is most of the tub's 95, is what flattened that.
pub const TUB_WATER_STEP: f32 = 3.0;
pub const TUB_WATER_RANGE: f32 = 4.5;
pub const TUB_WATER_LIT: f32 = 0.40;
pub const TUB_WATER_DOWN: f32 = 0.80;

pub fn tub_glow(reaches: f32) -> Vec<Vec3> {
    let (at, wide, _) = tub(reaches);

    glow_grid(at, glam::vec2(wide, wide))
}

/// Where the lights sit: in the two long walls of the basin, facing each
/// other across the water, with which wall each is in.
///
/// The long walls and not the short ones, because the short ones are two
/// and a half metres apart and one of them is the flight of steps.
pub fn pool_lights(reaches: f32) -> Vec<(Vec3, f32)> {
    let (middle, size, _) = pool(reaches);
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        for n in 0..POOL_LIGHTS {
            let along = (n as f32 + 0.5) / POOL_LIGHTS as f32 - 0.5;

            out.push((
                vec3(
                    middle.x + along * size.x,
                    middle.y - POOL_LIGHT_DOWN,
                    middle.z + side * (size.y * 0.5 - POOL_BEZEL),
                ),
                side,
            ));
        }
    }

    out
}

/// Where the lamp inside each one burns, which is in a lens and nowhere
/// else.
///
/// Derived rather than listed, the same as [`lamps`] is from [`sconces`]
/// and for the same reason: this room has already had its lamps on the
/// ceiling and its fittings on the wall.
pub fn pool_lamps(reaches: f32) -> Vec<Vec3> {
    pool_lights(reaches)
        .into_iter()
        .map(|(at, side)| vec3(at.x, at.y, at.z - side * POOL_BEZEL))
        .collect()
}

/// How wide the picture of the water's light on the wall is, in texels.
pub const CAUSTIC_TEXELS: u32 = 256;

/// How far up the wall it reaches, and how far it stands off it.
///
/// **Off the wall and not on it.** Two faces in one plane fight, and this
/// room has lost that argument four times. Three centimetres is under the
/// skirting's own relief, so nothing can be seen edge on.
pub const CAUSTIC_UP: f32 = 3.6;
pub const CAUSTIC_OFF: f32 = 0.03;

/// How many metres of wall one turn of the picture covers.
///
/// **Not the piers' own step, nor near it.** Jake, 2026-12-09, on the
/// first build: *each wall panel seems to have its own.* The piers stand
/// every `PIER_STEP` and jut `PIER_OUT`, which is three times this
/// sheet's standoff, so they cut the net into panels. At 3.4 m a turn
/// against their 4.2 each panel showed the same turn and a quarter of one
/// small picture, so every panel on a fifty metre wall carried the same
/// net with a slight lean on it.
///
/// These are two questions that only happen to have similar answers, so
/// each says its own: this is the length of the picture and that is the
/// spacing of the stonework. At 9.7 a turn runs across two and a third
/// panels and the wall takes five turns rather than fifteen.
pub const CAUSTIC_TILE: f32 = 9.7;

pub const CAUSTIC_RUN: f32 = 0.42;

/// How coarse the net is, and how thin its lines are.
///
/// **Thin, because a caustic is the edges and not the middle.** Light
/// through a rippled surface piles up along the folds of it, so what
/// lands on a wall is bright curved threads with dark between them. A
/// soft blotchy field read as damp.
pub const CAUSTIC_GRAIN: f32 = 18.0;
pub const CAUSTIC_SHARP: f32 = 6.5;

/// How fast it dies away going up the wall.
pub const CAUSTIC_FADE: f32 = 1.5;

/// How much of the band is a plain wash of light, under the threads.
///
/// **Because a lit pool lights the wall, and then ripples it.** Jake,
/// 2026-12-09, on the second build: *not quite as simply elegant as the
/// reference picture, the walls are doing too much.* The net alone is all
/// structure and no light: thread, dark wall, thread, which reads as
/// something written on the wall rather than something shining on it. His
/// photograph is a soft wash with a little movement riding on it, and
/// most of what it does is simply be bright near the water.
pub const CAUSTIC_WASH: f32 = 0.42;

/// How near a wall has to be to a basin to carry its light.
///
/// **A rule and not a list of walls.** Jake, 2026-12-09: *only two walls
/// are affected.* The first build named the two long walls, and said in
/// its spec that the ends were too far off to matter, which was not
/// true of either: the pool stops 5 m from the far end wall and the tub
/// 7.95 from the near one, against the 4 m from each long wall. Nine
/// metres takes all four and leaves the far end of the room alone.
pub const CAUSTIC_REACH: f32 = 9.0;

/// How much of its own light it gives off, and how see-through it is.
///
/// **Glowing, because it is light and not paint.** It stands in front of
/// a wall the room's own lamps have already lit, and what it adds has to
/// arrive whether or not a sconce is near.
pub const CAUSTIC_GLOW: f32 = 0.95;

/// How much the second field crosses the first.
///
/// **A hint and not an equal.** Two fields at equal weight make a net,
/// which is a lattice, which is the thing every round of this work has
/// been about not having.
pub const CAUSTIC_CROSS: f32 = 0.30;
pub const CAUSTIC_THROUGH: f32 = 0.62;

/// The light the water throws on the walls around it.
///
/// **Because a lit pool lights the room and this one lit nothing.** Jake,
/// 2026-12-09, with a photograph of an indoor pool at night: *the walls
/// should have lighting from water reflections like this.* The baths run
/// 33 by 84 metres and the pool is 25 by 50 of that, standing 4 m off each
/// long wall, so there is 50 m of wall at arm's length from lit water with
/// nothing on it.
///
/// The engine has no light that carries a picture, so this is drawn: a
/// sheet standing just off each wall, painted with the net and given light
/// of its own.
pub fn caustic_face(since: f32) -> blitzkit::texture::TextureData {
    let many = CAUSTIC_TEXELS as usize;
    // **In rows on as many threads as there are**, the way [`foam_face`]
    // is painted and the crust is cut. Timed on this machine it was
    // 1.83 ms on one, which at ten a second is a wall that stands
    // perfectly still for five frames and then moves on the sixth: 0.000
    // levels a pixel five times over and then 1.47. Jake, 2026-12-11, on
    // a clip of the tiled wall: *the movement is jerky.*
    let crew_count = crews();
    let deep_rows = many.div_ceil(crew_count);
    let mut bands: Vec<Vec<u8>> = Vec::with_capacity(crew_count);

    bands.extend(crate::bands::done(
        (0..crew_count)
            .map(|run| {
                let first = (run * deep_rows).min(many);
                let last = ((run + 1) * deep_rows).min(many);

                move || {
                    let mut out = Vec::with_capacity((last - first) * many * 4);

                    for y in first..last {
                        for x in 0..many {
                            let (lit, reach) =
                                caustic_at(x as f32 / many as f32, y as f32 / many as f32, since);
                            let shade = (lit * 255.0) as u8;

                            out.extend_from_slice(&[
                                shade,
                                shade,
                                shade,
                                (lit * reach * 255.0) as u8,
                            ]);
                        }
                    }

                    out
                }
            })
            .collect(),
    ));

    blitzkit::texture::TextureData::from_pixels(CAUSTIC_TEXELS, CAUSTIC_TEXELS, bands.concat())
}

/// One texel of the net: how bright it is, and how much of it reaches the
/// wall there.
///
/// **Its own function because the tests cannot read a texture.**
/// `TextureData` hands out its width and its height and nothing else, so
/// a test of what was painted has to paint it again. Written once here
/// and called from both, rather than a second account of it in the tests
/// that would agree until somebody changed one.
pub fn caustic_at(u: f32, v: f32, since: f32) -> (f32, f32) {
    let turn = since * CAUSTIC_RUN;
    // the folds of a rippled surface, which is where the light piles up
    let ridge = |n: f32| (1.0 - (2.0 * n - 1.0).abs()).powf(CAUSTIC_SHARP);

    let one = ridge(churning(u * CAUSTIC_GRAIN, v * CAUSTIC_GRAIN, turn));
    let two = ridge(churning(
        u * CAUSTIC_GRAIN * 1.7 + 5.1,
        v * CAUSTIC_GRAIN * 1.7 + 2.3,
        turn * 1.3 + 7.0,
    ));

    // and weaker the further up the wall it is thrown. The picture's
    // first row is the sheet's top, so the sheet's foot is the last one.
    // the wash first, and the threads on it: a pool lights a wall before
    // it ripples it
    let threads = (one + two * CAUSTIC_CROSS).min(1.0);

    (
        CAUSTIC_WASH + (1.0 - CAUSTIC_WASH) * threads,
        v.powf(CAUSTIC_FADE),
    )
}

/// The colour of it, which is the water's own.
pub fn caustic_tint() -> glam::Vec4 {
    (crate::aim::SPA_GLOW * CAUSTIC_GLOW).extend(CAUSTIC_THROUGH)
}

/// One sheet of it, standing off a wall.
///
/// **Its corner of the wall's net is handed in**, rather than started
/// afresh at nought. Spec 0268 cuts a wall's sheet into pieces round the
/// sauna, and a piece that begins its own pattern begins it with a seam:
/// the net would restart at the sauna's far wall and run out of step with
/// the band over its roof. `uv` is where this piece sits in the whole
/// wall's net, as `(u at from, u at the far end, v at from, v at the
/// top)`.
fn caustic_sheet(
    from: Vec3,
    along: Vec3,
    up: Vec3,
    looks: Vec3,
    uv: (f32, f32, f32, f32),
) -> MeshData {
    let (near_u, far_u, foot_v, top_v) = uv;
    let face = [looks.x, looks.y, looks.z];
    let corners = [
        (from, [near_u, foot_v]),
        (from + along, [far_u, foot_v]),
        (from + along + up, [far_u, top_v]),
        (from + up, [near_u, top_v]),
    ];

    // **Wound to match its own normal.** Winding and normals are decided
    // by the same choice and are not the same thing, and a triangle wound
    // away from you is drawn nowhere at all. With two walls facing one
    // way this was a fifty-fifty guess that happened to come up right;
    // with four it would not have.
    let wound = match along.cross(up).dot(looks) > 0.0 {
        true => vec![0, 1, 2, 0, 2, 3],
        false => vec![0, 2, 1, 0, 3, 2],
    };

    MeshData::new(
        corners
            .iter()
            .map(|(at, uv)| blitzkit::mesh::Vertex::new([at.x, at.y, at.z], face, *uv))
            .collect(),
        wound,
    )
}

/// Every sheet of it: one for each wall that any basin's light reaches.
///
/// **One a wall, since spec 0264, and not one a basin.** The first build
/// cut each sheet to its own basin's length, so the west wall carried the
/// tub's net from 15.5 to 33.5 and the pool's from 36.5 to 86.5 with three
/// metres of bare tile between them, ending in a hard vertical line at
/// each side. Rendered with the sheets off the same wall is a smooth wash
/// from the sconces, so the edge was the sheet's and nothing else's; it
/// had been there since the first build and only showed once spec 0263
/// raised the net onto the tile at strength.
///
/// A basin's light reaching a wall is a question about the wall, and the
/// answer is already [`CAUSTIC_REACH`]: every stretch of every wall in
/// this room is within nine metres of one basin or the other, the eight
/// metres beside the sauna included, which is 7.95 from the tub. So a
/// wall either carries the net for its whole length or carries none, and
/// there is nowhere left for an edge to be.
///
/// **The short walls only when something is near them.** The pool stops
/// 5 m from the far end wall and the tub 7.95 from the near one, and each
/// is far from the other: 28.95 and 58. Both short walls carry a sheet,
/// each for the one basin that reaches it.
pub fn caustic_sheets(reaches: f32) -> Vec<MeshData> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let (pool_at, pool_size, _) = pool(reaches);
    let (tub_at, tub_wide, _) = tub(reaches);
    let basins = [
        (pool_at, pool_size),
        (tub_at, glam::vec2(tub_wide, tub_wide)),
    ];

    // **From the floor and not from the water.** The water stands a
    // freeboard below the coping, and the coping, the dado and the piers
    // all stand proud of the wall, so a sheet based on the surface spends
    // its brightest band behind them: the first build put the lit end out
    // of sight and read as a strip hung along the sconces.
    let up = floor();
    let hut = sauna(reaches);
    let mut out = Vec::new();

    // every wall of the room, as the plane it stands on and the way it
    // faces inward
    for (plane, looks, runs_along_x) in [
        (foot, -1.0f32, false),
        (foot - DEEP, 1.0, false),
        (side + SKIN, 1.0, true),
        (side + SPAN, -1.0, true),
    ] {
        let reached = basins.iter().any(|(middle, size)| {
            let away = match runs_along_x {
                false => (middle.x - plane).abs() - size.x * 0.5,
                true => (middle.z - plane).abs() - size.y * 0.5,
            };

            away <= CAUSTIC_REACH
        });

        if !reached {
            continue;
        }

        // the wall's own length, which is the room's, so the sheet ends
        // where the wall does and an end is a corner rather than a line
        // drawn across lit tile
        let stands_at = plane + looks * CAUSTIC_OFF;
        let (from_along, to_along) = match runs_along_x {
            false => (side + SKIN, side + SPAN),
            true => (foot - DEEP, foot),
        };

        // and the sauna taken out of it, where the sheet would otherwise
        // run through the sauna. Spec 0268.
        let through_the_hut = match runs_along_x {
            false => hut.min.x <= stands_at && stands_at <= hut.max.x,
            true => hut.min.z <= stands_at && stands_at <= hut.max.z,
        };
        let hole = match (through_the_hut, runs_along_x) {
            (false, _) => (0.0, 0.0, 0.0, 0.0),
            (true, false) => (hut.min.z, hut.max.z, 0.0, hut.max.y - up),
            (true, true) => (hut.min.x, hut.max.x, 0.0, hut.max.y - up),
        };

        for (near_along, far_along, low, high) in
            cut_out((from_along, to_along, 0.0, CAUSTIC_UP), hole)
        {
            let (corner, along, face) = match runs_along_x {
                false => (
                    vec3(stands_at, up + low, near_along),
                    vec3(0.0, 0.0, far_along - near_along),
                    vec3(looks, 0.0, 0.0),
                ),
                true => (
                    vec3(near_along, up + low, stands_at),
                    vec3(far_along - near_along, 0.0, 0.0),
                    vec3(0.0, 0.0, looks),
                ),
            };

            out.push(caustic_sheet(
                corner,
                along,
                vec3(0.0, high - low, 0.0),
                face,
                (
                    (near_along - from_along) / CAUSTIC_TILE,
                    (far_along - from_along) / CAUSTIC_TILE,
                    1.0 - low / CAUSTIC_UP,
                    1.0 - high / CAUSTIC_UP,
                ),
            ));
        }
    }

    out
}

/// Where the fountain's stream leaves the spout, and how far it falls.
///
/// A fountain that does not run is a stone shelf. The water is drawn and not
/// simulated: a spout's stream is a thread of water a centimetre across, and
/// the engine's heightfield carries nothing of the kind.
pub const STREAM: f32 = 0.045;

pub fn stream(reaches: f32) -> (Vec3, f32) {
    let at = fountain(reaches);
    let from = vec3(at.x, at.y + 0.5, at.z - SPOUT * 1.6);

    (from, 0.5 - BASIN.y * 0.3)
}

/// Where the sauna's own lamp sits: over the stove, which is where the light in
/// one of these comes from.
/// Where the stove stands, which is the corner by the door.
///
/// **Named once.** Spec 0220. The stove's place was written where it is
/// built and again in `stove_lamp`, so moving it to the door's own corner
/// would have left its fire burning in the opposite corner of the sauna.
pub fn stove_at(reaches: f32) -> Vec3 {
    let box_ = sauna(reaches);
    let middle = box_.center();
    let (lo, hi) = (middle - box_.size() * 0.5, middle + box_.size() * 0.5);
    let wall = THICK * 0.5;

    vec3(
        lo.x + STOVE.x * 0.5 + wall,
        lo.y + STOVE.y * 0.5,
        hi.z - STOVE.z * 0.5 - wall,
    )
}

pub fn stove_lamp(reaches: f32) -> Vec3 {
    let on = stove_at(reaches);

    vec3(on.x, on.y + STOVE.y * 0.5 + STONE, on.z)
}

/// The sauna's door: how thick the glass is, how wide a frame it carries, how
/// far it stands clear of the floor and the lintel, and how long it takes.
///
/// Glass, because a sauna door is glass. It is also the one thing that makes
/// the room read as a room you are inside rather than a box you are in: shut
/// behind you, the rest of the spa is still there and is on the other side of
/// something.
pub const PANE: f32 = 0.045;
pub const FRAME: f32 = 0.08;
pub const SAUNA_CLEARS: f32 = 0.06;
pub const SAUNA_SWINGS: f32 = 0.8;

/// Where the door's leaf stands and how it is turned, part way through its
/// swing, as a middle, a turn and its half extents.
///
/// Hinged on one edge of the opening and opening out into the room, which is
/// the same arithmetic the bookcases use and for the same reason: a leaf that
/// slides is a lift door.
pub fn sauna_leaf(reaches: f32, swing: f32) -> (Vec3, glam::Quat, Vec3) {
    let box_ = sauna(reaches);
    let middle = box_.center();
    let hi = middle + box_.size() * 0.5;
    let lo = middle - box_.size() * 0.5;

    let tall = SAUNA.y - SAUNA_CLEARS * 2.0;
    let half = vec3(SAUNA_DOOR * 0.5, tall * 0.5, PANE * 0.5);
    let shut = vec3(
        middle.x,
        lo.y + SAUNA_CLEARS + tall * 0.5,
        hi.z + PANE * 0.5,
    );
    let hinge = vec3(middle.x - SAUNA_DOOR * 0.5, shut.y, shut.z);
    let turn = glam::Quat::from_rotation_y(swing * std::f32::consts::FRAC_PI_2);

    (hinge + turn * (shut - hinge), turn, half)
}

/// The box that leaf fills, part way through its swing.
pub fn sauna_leaf_box(reaches: f32, swing: f32) -> Aabb {
    let (middle, turn, half) = sauna_leaf(reaches, swing);
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));

    for across in [-1.0f32, 1.0] {
        for along in [-1.0f32, 1.0] {
            let corner = middle + turn * vec3(across * half.x, 0.0, along * half.z);
            lo = lo.min(corner);
            hi = hi.max(corner);
        }
    }

    Aabb::from_center_size(
        vec3((lo.x + hi.x) * 0.5, middle.y, (lo.z + hi.z) * 0.5),
        vec3(hi.x - lo.x, half.y * 2.0, hi.z - lo.z),
    )
}

/// How long one puff of steam lives and how far over the water it is
/// born.
///
/// **Not at nought.** Steam rising off a tub starts at the surface, which
/// was right until there was foam on it: a puff at the water line lies in
/// among the clumps, and a grey ball among white foam reads as soot rather
/// than as steam. It leaves from over the foam instead, which is where
/// steam off a blown tub comes from anyway.
pub const PUFF_LIVES: f32 = 7.0;
pub const PUFF_FROM: f32 = 0.16;

/// How far a puff leans by the end of its life.
///
/// The whole column goes one way at once and the way swings slowly, which
/// is what reads as air moving rather than as a fountain.
pub const PUFF_LEANS: f32 = 0.55;

/// How the climb is weighted, how flat a puff is when it is born, and how
/// far it can tilt by the time it is going.
///
/// **Because steam over hot water is thickest where it leaves it.** Jake,
/// 2026-12-10: *thicker near the surface of the water, and wafting through
/// the air like a smear.* A puff rises at `life` to this power, so above
/// one the column crowds the water and thins upward without anything
/// having to count it. Flat at the bottom and standing up as it goes is
/// the other half of the same picture: what lies on hot water is a sheet,
/// and what leaves it is a wisp.
pub const PUFF_CLIMB: f32 = 1.9;
pub const PUFF_FLAT: f32 = 0.26;
pub const PUFF_TILT: f32 = 1.1;

/// How fast a puff gives out, against its life.
///
/// Over one, so it is thickest for the first part of the climb and spends
/// the rest going. The fade in at birth is a twentieth of a life and is
/// there only so nothing arrives at full strength.
pub const PUFF_THINS: f32 = 2.1;

/// Which layer the steam is drawn in, per blitzkit's spec 0146: over the
/// water, over the crust and over the bubbles standing in it.
pub const STEAM_OVER: u8 = 3;

/// How much light the steam has of its own.
///
/// **Because lit alone it is the room's own grey.** The baths are a dim
/// room and steam is nearly white, so a puff taking only what the sconces
/// give it comes out the colour of the water behind it and reads as
/// nothing at all: at a thick of 0.95, which is ten times what it is
/// drawn at, 18% of the frame moved and none of it was visible. Beside
/// [`SKIN_GLOW`] and [`LUMP_GLOW`], which are the same question asked of
/// the foam.
pub const STEAM_GLOW: f32 = 0.95;

/// What one surface's steam is: how many puffs it carries, how wide one is
/// when it is born, and how far it gets before it is gone.
///
/// **Four numbers and not one scale.** The tub is eighteen metres across
/// and the sauna's stove is a metre, so a puff off one is nothing like a
/// puff off the other; but how high steam climbs is about how hot the
/// water is and not about how much of it there is, so the rise cannot
/// come off the width either, and nor can how much of it there is to see.
/// Each surface says its own.
///
/// [`STEAM_GLOW`] is not among them, because the light steam has of its
/// own is a fact about steam rather than about the water under it.
pub struct Steam {
    pub many: usize,
    pub fat: f32,
    pub rises: f32,
    /// the most one puff of it ever is
    pub thick: f32,
}

/// **Because the tub had no steam you could see.** 110 puffs 15 cm across
/// at a fiftieth each, over a surface eighteen metres wide: rendered at
/// Jake's own pose on 2026-12-10 there was not one visible pixel of it.
/// The numbers were written when the tub was a tub.
pub const TUB_STEAM: Steam = Steam {
    many: 180,
    fat: 2.6,
    rises: 2.9,
    thick: 0.16,
};

/// The stove's: a column off the stones and not a bank over them.
///
/// **It was a wisp against an empty room and the room is not empty any
/// more.** Spec 0247. 34 puffs at a twentieth each were set by arithmetic
/// when spec 0241 rewrote this and never looked at; spec 0244 then put
/// 210 puffs at 0.068 of fug standing in the same air. Measured off the
/// stove on 2026-12-10, the plume was 34 against 210 and thinner per puff
/// than the fug it stood in, which is a wisp inside a cloud: a camera a
/// metre and a half from the stones showed nothing at all over them.
///
/// **And 1.10 of rise, which is what the roof leaves.** A puff starts
/// `PUFF_FROM` over the stones and is up to 21 cm tall at the top of its
/// climb, and the stones sit 1.51 under the ceiling. At 1.25 two of the
/// 72 stood through the roof, which is the thing thickening a plume makes
/// visible: at a twentieth nobody would have seen them.
///
/// So it is thicker than the fug rather than thinner, and it is narrow.
/// What tells you a stove is hot is a column going up off it, and a
/// column is only a column if it is tighter than the room. Its footprint
/// is the stove's own width now, not twice it, which held the base of the
/// plume wider than the thing it was rising from.
pub const STOVE_STEAM: Steam = Steam {
    many: 72,
    fat: 0.26,
    rises: 1.10,
    thick: 0.45,
};

/// How many pictures the steam is drawn with and how wide one is.
///
/// Four, so no two neighbouring puffs wear the same outline. One would be
/// a stamp, and a stamp repeated is the thing that reads as objects.
pub const STEAM_FACES: usize = 4;
pub const STEAM_FACE: u32 = 128;

/// How much flatter the grain of a puff's picture is than it is tall.
///
/// The quad is stretched flat as well, so this is the smear the picture
/// has of its own: stretching a round grain draws streaks that all run the
/// same way, where a grain that is already flat keeps some structure
/// across the smear.
pub const STEAM_GRAIN: f32 = 0.38;

/// One puff's own picture: a flat wisp with no edge to it.
///
/// **A quad with a soft picture and not a ball.** Jake, 2026-12-10: *not
/// blobs of steam, not spheroids.* They were ellipsoids pushed at one flat
/// alpha, and a solid of constant alpha is a disc: the blend is the same
/// all the way out to the silhouette and then stops, so every puff had an
/// outline however faint it was. What takes the outline away is the alpha
/// falling off inside the shape, which a picture can do and a solid
/// cannot.
///
/// White, since the tint carries the colour, and unshaded: steam has no
/// side facing the light.
pub fn steam_face(seed: u32) -> blitzkit::texture::TextureData {
    let wide = STEAM_FACE;
    let salt = seed.wrapping_mul(0x9e37_79b9) | 1;
    let mut pixels = Vec::with_capacity((wide * wide * 4) as usize);

    for y in 0..wide {
        for x in 0..wide {
            // nought to one across the picture, and minus one to one off
            // its middle, which is what the window is measured in
            let (u, v) = (
                (x as f32 + 0.5) / wide as f32,
                (y as f32 + 0.5) / wide as f32,
            );
            let out =
                ((u * 2.0 - 1.0) * (u * 2.0 - 1.0) + (v * 2.0 - 1.0) * (v * 2.0 - 1.0)).sqrt();

            let grain: f32 = [(2.0f32, 0.44f32), (4.3, 0.28), (9.1, 0.18), (19.0, 0.10)]
                .iter()
                .map(|(cells, weight)| {
                    lumpy_salted(
                        u * cells * STEAM_GRAIN,
                        v * cells,
                        salt.wrapping_add((*cells * 97.0) as u32),
                    ) * weight
                })
                .sum();

            // **The window reaches in a long way.** A falloff that only
            // softens the last tenth is a disc with a blurred rim, which
            // is the thing this is here to stop: it is full only at the
            // very middle and nothing at all by the quad's own edge.
            let along = ((1.0 - out) / 0.9).clamp(0.0, 1.0);
            let window = along * along * (3.0 - 2.0 * along);
            let shape = ((grain - 0.30) / 0.45).clamp(0.0, 1.0);

            pixels.extend_from_slice(&[255, 255, 255, (shape * window * 255.0) as u8]);
        }
    }

    blitzkit::texture::TextureData::from_pixels(wide, wide, pixels)
}

/// Where the steam over a surface is now: each puff as its middle, the way
/// it is turned, how big it is, how much of it there is, and which of
/// [`STEAM_FACES`] it wears.
///
/// A pure function of the time and the eye, so there is nothing to keep,
/// nothing to seed and nothing to reset. Each puff is on its own clock,
/// offset by the golden ratio so they neither pulse together nor ever line
/// up.
///
/// **Turned to face the eye, which is why the eye is an argument.** Every
/// puff is one quad, and a quad has a side: left in the world it is a
/// sheet of paper you can walk round the edge of. Kept square to the eye
/// it is the smear it is painted as from anywhere in the room, and its
/// long axis stays level, which is what the low ones want. The roll comes
/// off the puff's own seed and grows with the climb, so the sheet on the
/// water lies flat and the wisps leaving it tilt.
///
/// Not particles. The engine has no particle system and this does not need
/// one: steam over a tub is a lot of soft things going up slowly.
pub fn steam(
    over: Vec3,
    wide: f32,
    since: f32,
    eye: Vec3,
    how: &Steam,
) -> Vec<(Vec3, glam::Quat, Vec3, f32, usize)> {
    const GOLDEN: f32 = 0.618_034;

    (0..how.many)
        .map(|n| {
            let seed = (n as f32 + 1.0) * GOLDEN;
            let life = ((since / PUFF_LIVES) + seed).fract();
            let up = life.powf(PUFF_CLIMB);

            // where it started, which does not move with the clock, and the
            // drift it picks up as it goes. Steam spreads as it rises, so the
            // drift is on the climb and the start is not.
            //
            // The root on the start, so the puffs are spread evenly over the
            // water rather than crowded into the middle of it: a share of a
            // disc's area goes as the square of how far out it is.
            let turn = seed * std::f32::consts::TAU;
            let away = wide * 0.42 * (seed * 7.0).fract().sqrt();
            let drift = up * wide * 0.09;

            // and a lean, the same way for all of them. A column that only
            // spreads outwards is a fountain: the thing that reads as air
            // moving is every puff going the same way at once, and the slow
            // swing of it is what stops that being a conveyor belt.
            let lean = (since * 0.07 + seed * 0.3).sin() * up * PUFF_LEANS;

            let at = over
                + vec3(
                    turn.cos() * (away + drift) + lean,
                    PUFF_FROM + up * how.rises,
                    turn.sin() * (away + drift) + lean * 0.6,
                );

            // flat and wide where it leaves the water, taller and wider as
            // it goes: what lies on hot water is a sheet and what rises off
            // it is a wisp
            let fat = how.fat * (0.65 + (seed * 13.0).fract() * 0.8);
            let across = fat * (1.0 + up * 1.1);
            let tall = fat * (PUFF_FLAT + up * 0.85);

            let look = eye - at;
            // straight overhead there is no level direction across the
            // view, so the quad keeps the room's own
            let look = look.normalize_or(Vec3::Z);
            let right = Vec3::Y.cross(look);
            let right = match right.length_squared() < 1e-6 {
                true => Vec3::X,
                false => right.normalize(),
            };
            // `-right` and `look.cross(right)`, which is the right handed
            // basis of the two: the other pairing mirrors the picture top
            // to bottom, and on a grain with no up in it that would not
            // show, which is exactly why it is worth writing down.
            let facing =
                glam::Quat::from_mat3(&glam::Mat3::from_cols(-right, look, look.cross(right)));
            let roll = ((seed * 23.0).fract() - 0.5) * PUFF_TILT * up;

            let fade = (life / 0.05).min(1.0);

            (
                at,
                glam::Quat::from_axis_angle(look, roll) * facing,
                vec3(across, 1.0, tall),
                how.thick * fade * (1.0 - life).powf(PUFF_THINS),
                ((seed * 19.0).fract() * STEAM_FACES as f32) as usize % STEAM_FACES,
            )
        })
        .collect()
}

/// Where the jets come up, how far apart they are, how wide one push is,
/// and how far in from the rim the outermost sits.
///
/// **More than one, because one push made a tub that breathed.** The whole
/// surface rose and fell together, which is a bellows rather than a boil.
/// Jake's photograph is a field of foam with standing peaks in it, and a
/// peak is a place the water is being pushed that the water beside it is
/// not.
///
/// **Counted from the tub rather than written down, and sized in metres
/// rather than in tubs.** Four jets and a push of `TUB * 0.16` were both
/// written for a tub three metres across. At spec 0201's eighteen the four
/// were lost in it and each push was a disc 2.88 across: the tub came out
/// heaving at 0.378 off still, which is a sea rather than a hot tub, and
/// it broke the one test that holds the foam over the chop. A jet is a
/// jet whatever it is set in, so `JET_WIDE` is what one is, `JET_STEP` is
/// how far the next one is, and how many there are is however many of
/// those fit.
///
/// Half a cell in from each edge of the grid, so no jet sits at the tub's
/// middle and none lines up with another across it. Two at least each way,
/// so a tub small enough to hold one row still gets the four it had.
pub const JET_STEP: f32 = 2.2;
pub const JET_WIDE: f32 = 0.48;
pub const JETS_IN: f32 = 0.14;

pub fn jets(at: Vec3, wide: f32) -> Vec<Vec3> {
    let span = wide * (1.0 - 2.0 * JETS_IN);
    let rows = ((span / JET_STEP).round() as usize).max(2);
    let step = span / rows as f32;
    let mut out = Vec::with_capacity(rows * rows);

    for i in 0..rows {
        for j in 0..rows {
            out.push(
                at + vec3(
                    (i as f32 + 0.5) * step - span * 0.5,
                    0.0,
                    (j as f32 + 0.5) * step - span * 0.5,
                ),
            );
        }
    }

    out
}

/// And how much the crust has, which is less. Spec 0205.
///
/// **Less, because on a sheet the shading is all there is.** A ball has an
/// outline and the light only has to say which ball; a crust is one surface
/// and the only thing that says a ridge is a ridge is how it is lit. At the
/// ball's share the whole tub came out one flat white with nothing in it.
///
/// **And less again since spec 0233**, which took the crust's colour below
/// one through [`FOAM_LIT`] so it stops giving off light of its own. This
/// is the other half of the same number: the glow is added to the ambient
/// before the colour multiplies it, so leaving it where it was would have
/// put most of the brightness back.
pub const SKIN_GLOW: f32 = 0.40;

/// How much of its own light the tub's water gives off.
///
/// **Beside `SKIN_GLOW` because it is the same question**, which is why
/// the tub looked the way it did. The foam carried a glow and the water
/// did not, so in a room whose lamps are ten metres off and under the
/// water the crust came out white and everything it did not cover came
/// out black: pack ice with leads through it, which is what Jake said
/// looked terrible. Painting the water paler did nothing at all, because
/// nothing was lighting it.
///
/// Under the foam's own, so the crust still reads as the brighter of the
/// two, which is what a tub full of air looks like from outside it.
pub const TUB_GLOW: f32 = 0.0;

/// How thick the foam lies, how fine its pattern is, and how it moves.
///
/// **A skin and not a bag of balls.** Spec 0205. Jake, 2026-12-08, with
/// three photographs of a tub being blown: what is on the water is a
/// continuous white crust with sinuous clear channels cut through it,
/// ridged where it is thick and thinning to a film at its edges, and the
/// only bubbles you can count are the ones lying one deep where the crust
/// has run out.
///
/// Spec 0204's bubbles cannot be that, and the reason is the tub's size
/// rather than the bubbles. Spec 0201 took it to eighteen metres, which is
/// 324 square metres of water. Foam at the size in the photographs, five to
/// ten millimetres, needs four to sixteen million bubbles to cover that
/// once; fifteen thousand of them at 37 mm cover five per cent of it. So
/// what a ball can be here is a marble on open water, which is what it
/// looked like.
///
/// `FOAM_THICK` is how far the crust stands over the water at its very
/// deepest, and `FOAM_FILM` is what share of that is left where the crust
/// has thinned to a film.
///
/// **The deepest, and it used to be the base of a multiply.** Jake,
/// 2026-12-09: *this is unreadable as a hot tub.* It was 0.165 with a
/// ridge term over it that ran from a tenth to 2.7, so what the crust
/// actually stood was 0.35 where it piled. The tub's own rim stands 0.12
/// over the water. The foam was nearly three times the height of the
/// thing it sits in, so from anywhere at the rim it hid the far wall, the
/// far rim and every bit of water past it: a white relief landscape with
/// grey holes in it, which is not a vessel holding anything.
///
/// Three numbers said this one fact and all three disagreed. The comment
/// here said two centimetres, the constant said 16.5, and the crust drew
/// 35. The ridge term is normalised now, so `FOAM_THICK` is the number
/// the crust reaches and nothing multiplies it afterwards.
///
/// Under the rim rather than derived from it. How deep foam lies and how
/// high a tub's shell stands are two questions, so each says its own
/// number and `the_crust_never_stands_higher_than_the_rim_it_sits_in`
/// holds them together.
pub const FOAM_THICK: f32 = 0.12;
pub const FOAM_FILM: f32 = 0.037;

/// How fine the crust's pattern is, in lumps to the metre.
pub const FOAM_GRAIN: f32 = 1.05;

/// How fine the ridges in the crust are, in ridges to the metre.
///
/// Its own number and not `FOAM_GRAIN`, which is the pattern that cuts the
/// crust's outline and is a metre across. A ridge is a hand across, which
/// is what makes it a ridge you can see rather than a swell you cannot.
/// **Coarse enough for the grid to carry it.** Jake, 2026-12-08: *the
/// texture reads a little gravelly.* Part of that was the relief and not
/// the paint. At 2.6 the swell's features were 38 cm and its second
/// octave's were 17, on a grid whose cells are 13: the finer one was
/// smaller than a cell, so it could not be drawn as a shape at all and
/// came out as a spike on whichever cell happened to catch it. A sawtooth
/// silhouette, which is what gravel is. The crust's shape is coarser than
/// its grid now, and the fine detail is the painted face's job.
///
/// **And as fine as the grid will actually carry.** Spec 0225. Jake,
/// 2026-12-09: *bubbles still look like texture on the water without their
/// own volume.* They are: the painted face's bubbles are 2.6 cm and the
/// crust's cells are 12.9, so nothing in the geometry is within a factor
/// of five of a bubble. Bubble-scale relief would need a grid of about
/// 1800 across, and the repo has already measured 240: fifteen frames a
/// second against fifty four.
///
/// What the grid can carry is about two and a half cells, so 2.4 lumps to
/// the metre is 42 cm of feature over 3.2 cells. The second octave is the
/// part that gave gravel at 2.6, because at 1.7 times it was finer than a
/// cell; at 1.25 it is 33 cm and still a shape.
pub const FOAM_RIDGE_GRAIN: f32 = 2.4;

/// How far the pattern is dragged out of shape by a second one.
///
/// **This is what makes it foam rather than cloud.** Plain lumpy noise cut
/// at a threshold gives rounded islands, which is a map of the Hebrides.
/// Foam curls: its channels are drawn out and folded over by whatever the
/// water under them is doing, the way cream is in coffee. Warping where the
/// pattern is read, by a second pattern, is what draws them out.
pub const FOAM_WARP: f32 = 1.45;

/// Where in the pattern the crust begins and over how much it comes in.
///
/// **Low, because most of the tub is covered.** Jake's photographs have
/// clear water in channels through the foam rather than foam in rafts on
/// clear water, which is the other way up from what this had.
///
/// **And lower again, because two changes to the crust's depth took
/// coverage with them.** Spec 0212. The edge is cut at an absolute 4 mm,
/// so spec 0211 thinning the crust shrank its footprint from 65 per cent
/// of the tub to 43, and the shore ramp here took it to 40, which is the
/// floor `the_crust_covers_much_of_the_tub_and_not_all_of_it` sets and
/// is rafts on open water. Neither change was about coverage. At 0.36 it
/// is back to 65 and 58 over the churn.
/// How high the field has to stand before there is any foam at all.
///
/// **Raised to leave the melt somewhere to happen.** Jake, 2026-12-09:
/// *maybe the percentage of the water covered with bubbles is too much to
/// give room for the melt to be realistic.* At 0.36 the crust covered 62%
/// of the tub, measured 2026-12-09, and what that leaves between one drift
/// and the next is a channel, not open water: a melt a hand's width across
/// has nothing to melt into and reads as a slightly ragged join. At 0.42
/// it covers 47%, the drifts still run into one another, and every edge
/// has clear water beside it to come apart over.
pub const FOAM_FROM: f32 = 0.42;
pub const FOAM_SOFT: f32 = 0.38;

/// How fast the crust goes round and how fast it churns, in metres and in
/// turns a second.
///
/// **Both were a tenth of what they are, and the foam read as still.**
/// Jake, 2026-12-08: *the bubbles look static.* Three and a half
/// centimetres a second across a tub eighteen metres wide is nothing you
/// can see: the pattern was moving and the distance it moved in the time
/// anybody watches it was under the width of one of its own channels.
/// A blown tub boils.
pub const FOAM_DRIFT: f32 = 0.16;
pub const FOAM_CHURN: f32 = 0.55;

/// How many times a second the lumps turn over where they stand.
///
/// **This is the motion, and the drift is only a current under it.**
/// Spec 0207 made the whole field slide at 0.60 m/s to answer *static*,
/// and Jake, 2026-12-08: *it looks like a field of gravel moving
/// transversally.* He is right and sliding was the wrong answer: a field
/// that translates is the one motion in which no clump ever changes. The
/// drift is a sixth of what it was, enough to read as a current, and the
/// boiling does the work.
pub const FOAM_BOIL: f32 = 0.85;

/// How fine the crust is cut, in cells across the tub.
///
/// Its own and not `TUB_CELLS`, which is a water simulation's grid and is
/// paid for every frame whether or not anything is drawn on it.
///
/// **And paid for twice, which is what holds it down.** Spec 0205. The
/// crust is cut fresh and sent to the card whole, so a cell costs a build
/// and an upload: at 240 across it came to 180,000 corners and 5.8 MB a
/// frame, and the tub ran at fifteen frames a second against the fifty
/// four it had. At 150 it is a cell of twelve centimetres, which is still
/// finer than the crust's own ridges, and its slot pays for it fewer
/// times a second.
pub const FOAM_CELLS: usize = 140;

/// How thin the crust gets before it is nothing at all, in metres.
///
/// The line a cell is cut on. Not nought: a wedge a tenth of a millimetre
/// thick draws as solidly as the thick of the crust, since nothing here
/// carries alpha, so the edge has to be cut somewhere it has a thickness
/// worth drawing.
pub const FOAM_EDGE: f32 = 0.010;

/// How far in from the tub's wall the foam is still banked against it.
///
/// **Because a blown tub rings itself.** The water has nowhere further to
/// go at the wall, so the crust piles there and is at its thinnest out in
/// the middle, which is what Jake's photograph from outside the rim
/// shows. Two metres on a tub of eighteen, so the bank is a border rather
/// than a crust with a dent in it.
pub const FOAM_BANKS: f32 = 2.0;

/// How much thicker the foam reads right against the wall.
pub const FOAM_BANK_UP: f32 = 0.30;

/// How far either side of the wall the crust's depth is still being read
/// as a slope, in metres.
///
/// **Wider than a cell, because a cell is what reads it.** Spec 0212.
/// `FOAM_BANKS` above is the ring of thicker foam and is two metres; this
/// is the few centimetres about the wall over which the depth runs from
/// full down through nothing and out the other side. Set from the grid
/// and not from the look of it: the crust's edge is found by walking
/// between two grid corners, a cell is `TUB` over `FOAM_CELLS` at 12.9
/// cm, and a ramp narrower than the cell reading it puts the crossing
/// wherever the two corners happen to fall rather than on the wall.
///
/// Swept rather than derived, because the two corners being walked
/// between carry different noise as well as different depths, so the
/// crossing is only as true as the ramp is wide against that difference.
/// Over the whole churn the furthest any corner of the crust lands past
/// the wall is 15 cm with no ramp, 2.1 cm at 0.22, 4 mm at 0.35 and
/// nothing at all from 0.50. This is 0.55.
pub const FOAM_SHORE: f32 = 0.55;

pub const CUT_CRUST: usize = 0;
pub const CUT_LUMPS: usize = 1;
pub const CUT_FACE: usize = 2;
pub const CUT_CAUSTIC: usize = 3;

/// Which rebuild this frame does, and the tick to mark it done at.
///
/// **The one furthest behind, rather than the first in the list.** Fixed
/// order starves nothing at these rates, but it lets the last in the list
/// sit two frames behind whenever the two above it both come due, and a
/// thing that falls behind by one and then by two is the drift that is
/// hard to see and harder to find later. Furthest-behind self-corrects:
/// a clock that misses twice outranks one that has missed once.
///
/// `done` starts at `u32::MAX`, which is not a tick anybody reached, so a
/// clock that has never run counts as one behind rather than as four
/// billion ahead.
/// How many frames apart each of the four clocks cuts, and which frame of
/// that run it takes.
///
/// **Spec 0254: a rule applied each frame cannot space a whole second.**
/// Two were tried. Picking whichever clock was furthest behind starved the
/// slow ones, and picking whichever fell due first left the caustic's gaps
/// running 3 to 8 frames against a nominal 5. By the time two clocks both
/// want the same frame the spacing is already lost, and no tie-break
/// recovers it: the choice is made one frame at a time and the thing being
/// spaced is sixty of them.
///
/// So each clock gets a period that divides the second's sixty frames and
/// an offset no
/// other clock lands on, and the gaps are its period, always. Four and
/// four take every even frame between them; six and six take every fourth
/// odd one. **Which is why the caustic is ten a second and not eleven or
/// twelve**: a period of five or six frames with an odd length alternates
/// parity and walks into the fast pair, and an even gap at ten beats a
/// ragged one at twelve.
///
/// **And the crust every frame, per spec 0262.** Jake, 2026-12-11, on a
/// clip taken standing in the tub: *the steam is smooth but the bubbles
/// move jerkily.* Filmed at his own position and measured frame against
/// frame, the foam changed by 1.2 levels a pixel on three frames in four
/// and by 22 on the fourth, while the steam ran a steady 1.8 every frame.
/// A surface that moves once in four frames inside a picture of sixty is
/// a surface that steps, and four frames is what this said.
///
/// Freezing each clock in turn says which one it is: with the lumps held
/// still the spike is 22.3 where it was 22.4, and with the crust held
/// still it is gone and the foam runs a flat 1.1 to 3.0. So the thing
/// stepping is the sheet, and the bubbles standing on it only ride.
///
/// 0261 split the cut over threads, which took it from 3.5 ms to 1.9,
/// and spent that on thirty a second. Filmed again it ran 17.5, 2.5,
/// 17.5, 2.5: half as often and still a step, because what a rebuild
/// changes is mostly the cut itself rather than the ground it has
/// covered, and that does not shrink with the gap. At sixty it runs a
/// flat 12.1 to 13.0.
///
/// So the crust has a period of one and the other three keep the rates
/// they had before 0261. Two clocks can now fall on one frame, which
/// nothing in this building allowed since 0251, and the number that rule
/// was written against is 6.28 ms. The crust beside the lumps, which is
/// the dearest pair there is, now measures 1.9 and 2.5.
///
/// **And the caustic every frame too, per spec 0263.** Jake, 2026-12-11,
/// on a clip of the tiled wall: *the movement is jerky.* Filmed at his
/// own position and read once the room had settled, the wall changed by
/// exactly 0.000 levels a pixel on five frames in six and then by 1.47 on
/// the sixth, and nothing else in that view moved at all. Painting it
/// over threads took it from 1.83 ms to a quarter of one, so it joins the
/// crust outside the rotation.
///
/// Two clocks are every frame now and the other two share what is left:
/// the lumps on even frames and the face on odd ones, so no more than
/// three cut together and the dearest three are 4.7 ms against the 6.28
/// that put the one-a-frame rule in.
pub const CUT_EVERY: [usize; 4] = [1, 4, 6, 1];
pub const CUT_ON: [usize; 4] = [0, 0, 1, 0];

/// Which clocks cut on this frame.
///
/// **All of them that are due, and not the first.** Until spec 0262 this
/// returned one, because 0251 measured the crust and the lumps together
/// at 6.28 ms and a frame is 16.7. The crust is 1.9 ms now, so the rule
/// it was protecting costs more than it saves: holding the crust to one
/// frame in two is the step Jake was looking at.
///
/// At most two land together, and the crust is always one of them: the
/// lumps take even frames and the face and the caustic odd ones, so no
/// two of the slow three ever share.
///
/// **A counted frame and not a time**, because the two are not the same
/// thing and this wants the one that steps exactly once. Worked out from
/// `since` the gaps came out 4, 4, 4 and then a 1 and a 16: a second of
/// game time is not sixty exact sixtieths, so some frames landed on the
/// slot their neighbour had and some on none.
pub fn what_to_cut(frame: usize) -> [bool; CUT_EVERY.len()] {
    let mut due = [false; CUT_EVERY.len()];

    for (n, is) in due.iter_mut().enumerate() {
        *is = frame % CUT_EVERY[n] == CUT_ON[n];
    }

    due
}

/// A number between nought and one off a whole one, with nothing in the
/// run of it to spot.
///
/// **A hash and not a sequence**, which is the whole of spec 0204. The
/// plastic number and the golden angle cover a square evenly and they do it
/// by stepping, so they are only even along the step they were built for. A
/// hash has no step and so nothing to resonate with, and it is what a
/// scatter wants anyway: foam clumps.
///
/// This is the integer hash out of PCG, which is three multiplies and three
/// shifts and is as good as it needs to be for where a bubble sits.
fn scattered(of: u32) -> f32 {
    let state = of.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);

    ((word >> 22) ^ word) as f32 / u32::MAX as f32
}

/// Lumps between nought and one over a flat patch, smooth between them.
///
/// Value noise off [`scattered`], which is all this wants: the crust is cut
/// out of it at a threshold, so what matters is that it is smooth and has
/// no grain of its own, and the hash already has no grain.
fn lumpy(x: f32, z: f32) -> f32 {
    lumpy_salted(x, z, 0)
}

/// The same lumps, off a different draw of the hash.
fn lumpy_salted(x: f32, z: f32, salt: u32) -> f32 {
    let (ix, iz) = (x.floor(), z.floor());
    let (fx, fz) = (x - ix, z - iz);
    // the smoothstep, so neighbouring cells meet with no crease along the
    // line between them
    let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let corner = |i: f32, j: f32| {
        scattered(
            (i as i32 as u32)
                .wrapping_mul(73_856_093)
                .wrapping_add((j as i32 as u32).wrapping_mul(19_349_663))
                .wrapping_add(salt),
        )
    };
    let near = corner(ix, iz) + (corner(ix + 1.0, iz) - corner(ix, iz)) * sx;
    let far = corner(ix, iz + 1.0) + (corner(ix + 1.0, iz + 1.0) - corner(ix, iz + 1.0)) * sx;

    near + (far - near) * sz
}

/// Lumps that change where they stand, rather than sliding past.
///
/// **Because a pattern that only slides is a conveyor belt.** Jake,
/// 2026-12-08: *it looks like a field of gravel moving transversally.*
/// Spec 0207 answered *static* by moving the whole field sideways, which
/// is the one kind of motion that leaves every clump exactly as it was:
/// nothing forms, nothing breaks up, the sheet just travels. Read at a
/// slice of time and eased to the next one, the same lumps swell and go
/// where they stand, which is what a blown tub does.
fn churning(x: f32, z: f32, t: f32) -> f32 {
    let slice = t.floor();
    let along = t - slice;
    let ease = along * along * (3.0 - 2.0 * along);
    let draw = |n: f32| (n as i32 as u32).wrapping_mul(83_492_791);
    let now = lumpy_salted(x, z, draw(slice));
    let next = lumpy_salted(x, z, draw(slice + 1.0));

    now + (next - now) * ease
}

/// Three sizes of churning lump, the fine ones turning over the faster.
fn churnier(x: f32, z: f32, t: f32) -> f32 {
    (churning(x, z, t) * 4.0
        + churning(x * 2.1, z * 2.1, t * 1.7 + 11.3) * 2.0
        + churning(x * 4.3, z * 4.3, t * 2.8 + 4.9))
        / 7.0
}

/// How thick the crust of foam lies at a place, in metres, and nought
/// where the water is clear. Spec 0205.
///
/// **Warped, which is the whole of why it reads as foam.** A threshold cut
/// through plain lumps gives rounded islands with clean coasts, which is a
/// map rather than a surface. Reading the pattern at a place the pattern
/// itself has moved draws the channels out into curls and folds them over,
/// which is what the water under a crust of foam does to it.
///
/// **Thickest over a jet**, where the air comes up, which is the one thing
/// spec 0200 had right about the shape of it.
pub fn foam_at(over: Vec3, wide: f32, at: Vec3, since: f32) -> f32 {
    let gone = foam_adrift(since);
    let (x, z) = (
        (at.x - over.x) * FOAM_GRAIN + gone.x,
        (at.z - over.z) * FOAM_GRAIN + gone.y,
    );
    let warp = vec2(
        lumpy(x * 0.5 + since * FOAM_CHURN, z * 0.5),
        lumpy(x * 0.5 + 5.2, z * 0.5 + 1.3 - since * FOAM_CHURN),
    ) - Vec2::splat(0.5);
    let raw = churnier(
        x + warp.x * FOAM_WARP,
        z + warp.y * FOAM_WARP,
        since * FOAM_BOIL,
    );

    // and more of it where the air comes up, which is where foam is made
    let near = jets(over, wide)
        .iter()
        .map(|jet| (*jet - at).length())
        .fold(f32::INFINITY, f32::min);
    let blown = (-(near / (JET_STEP * 0.45)).powi(2)).exp();

    // **And it heaps against the wall, and stops at it.** Jake, 2026-12-08,
    // with a photograph of a tub from outside: the foam in it rings the
    // rim, thickest where the water has nowhere further to go, and the
    // wall it stops at is turned rather than square. Both halves are the
    // one reading, so there is one of them.
    let in_by = inside_tub(over, wide, at.x, at.z);

    let banked = (1.0 - (in_by.max(0.0) / FOAM_BANKS).min(1.0)).powi(2);
    let thick = crate::sky::smoothstep(
        FOAM_FROM,
        FOAM_FROM + FOAM_SOFT,
        raw + blown * 0.09 + banked * FOAM_BANK_UP,
    )
        // **And it is signed through the wall.** Spec 0212. The crust is
        // cut where its thickness crosses `FOAM_EDGE`, found by reading
        // the thickness at two grid corners and walking between them. A
        // corner outside the tub used to return nothing at all, so the
        // walk ran from a corner at full depth to one at zero and landed
        // wherever that arithmetic put it, which was up to 15 cm past a
        // shell whose rim stands 12. Returning how far out a corner is,
        // and not just that it is out, puts the crossing on the wall.
        //
        // Linear and not a smoothstep, because what reads this is a
        // straight line between two corners and only a straight ramp is
        // reproduced by one exactly.
        * (in_by / FOAM_SHORE).clamp(-1.0, 1.0);

    // **And it goes on getting thicker past the threshold.** Cut at one, a
    // crust is the same depth everywhere it exists, which is a sheet of
    // paper laid on the water: no ridge in it anywhere, nothing for the
    // light to find, and the whole tub one flat white. What the
    // photographs have is a crust that is a film at its edges and stands
    // in ridges where it has piled, so the pattern keeps being read after
    // it has said there is foam here.
    // **And a ridge term of its own, at its own size.** The pattern that
    // cuts the outline is a metre across and three octaves averaged, so it
    // only ever strays a sixth from the middle of its range: read as a
    // depth as well, it gave the crust eight millimetres of relief over a
    // metre, which is a slope of one in sixty and is a flat grey plate.
    // Foam stands in ridges a hand across, so the ridges are their own
    // pattern at their own size.
    let ridge = lumpy(x * FOAM_RIDGE_GRAIN, z * FOAM_RIDGE_GRAIN) * 0.72
        + lumpy(
            x * FOAM_RIDGE_GRAIN * 1.25 + 9.1,
            z * FOAM_RIDGE_GRAIN * 1.25,
        ) * 0.28;

    // **Squared, where this was cubed, and the cube was wrong.** It was
    // put there to push the ridge to the ends of its range so the crust
    // would be mounds with valleys between them rather than one depth
    // with a roll on it. A cube on nought to one does not do that. It
    // pushes towards nought and nothing else, and the measurement says so:
    // with it, the median point of the crust stood 5.3 mm of a possible
    // 95, and climbed 1.9 mm across a cell 129 mm wide, which is a slope
    // of one in seventy. That is not a mound with a valley. That is a
    // film.
    //
    // Jake's night photograph of 2026-12-09 is the one that matches these
    // baths, lamp-lit and close to the water, and it is a landscape: banks
    // and hollows deep enough to shadow themselves. Squared, at the same
    // coverage, the median stands 25 mm and climbs 8 mm a cell.
    thick * FOAM_THICK * (FOAM_FILM + (1.0 - FOAM_FILM) * ridge * ridge)
}

/// How thick the crust has to be to go in each band, and how much of its
/// own picture that band keeps.
///
/// **Because a sheet of foam does not end, it melts.** Spec 0227. Jake,
/// 2026-12-09: *the bubbles should melt into the water, they are a part of
/// and made from it. there should be froth, not balls.* The crust's
/// outline cannot do that on its own. It is cut where the thickness
/// crosses `FOAM_EDGE`, walked between corners 12.9 cm apart, and the
/// field's finest octave has a 23 cm wavelength against that grid's
/// Nyquist of 26, so there is no finer line to be had there: a finer
/// octave aliases rather than draws, and a finer grid is what spec 0205
/// measured at fifteen frames a second against fifty four.
///
/// What is wanted is the paint eaten away a little more the thinner the
/// foam is, and no fragment can be told how thick the foam under it is:
/// [`blitzkit::mesh::Vertex`] carries a place, a normal and a uv, and
/// there is no fourth thing to put it in. So the sheet is drawn in bands
/// instead, each band its own draw with its own cut, and which draw a
/// triangle went in is the only thing that knows. Within a band the
/// dissolve is at the texel, which is 2.6 cm, so what the eye is given is
/// a fine lace thickening inwards rather than a line.
///
/// Thickest first, and the last one has to begin at nought or the
/// shoreline itself has no band to go in.
/// Set off the crust's own spread and not off its deepest point.
/// Measured 2026-12-09 over a tub: half of the wet grid is under 1.07 cm
/// thick, a quarter under 0.68, a twentieth under 0.45, and the deepest
/// drift is 9.0. The sheet is thin nearly everywhere, because its depth
/// goes as the cube of a ridge pattern, so bands set off its deepest point
/// put three quarters of it in the band that is eaten hardest and
/// dissolved the whole thing.
pub const FOAM_BANDS: [(f32, f32); 4] = [
    (0.0249, 0.00),
    (0.0180, 0.30),
    (0.0128, 0.56),
    (0.0000, 0.80),
];

/// How wide the melt is at each band's own cut, in the picture's alpha.
///
/// Soft rather than a step, so a band eats the rim of a bubble before its
/// middle and one on the way out looks like it is going rather than gone.
///
/// **Narrowed to a step for a day, and widened again by spec 0240.** A
/// part-way texel used to draw as a black chip: the crust was opaque, so
/// it took the cutout path in `mesh.wgsl`, where a fragment over `CUTOUT`
/// writes depth like a solid one, hides the water behind it, and then
/// puts back only its own share of the colour. [`SKIN_SOLID`] takes the
/// crust out of that path, and with it out the whole range is drawn the
/// way it reads.
pub const FOAM_MELT: f32 = 0.26;

/// What the band at `which` cuts its picture at.
pub fn foam_cut(which: usize) -> blitzkit::renderer::scene::Cut {
    blitzkit::renderer::scene::Cut {
        at: FOAM_BANDS[which.min(FOAM_BANDS.len() - 1)].1,
        over: FOAM_MELT,
    }
}

/// How far from the eye bubbles are still stood on the crust.
pub const LUMP_NEAR: f32 = 9.0;

/// How many are tried for each cell of the crust's grid.
pub const LUMP_PER_CELL: usize = 7;

/// The smallest and largest of them.
///
/// **Centimetres and not millimetres.** The paint draws the foam at 8.8
/// mm, which is the size foam is, and nothing that size standing on a
/// sheet is visible from across a room. These are the few big ones that
/// sit on top of any mass of foam, and their whole job is to be in the
/// outline of it.
pub const LUMP_SMALL: f32 = 0.020;
pub const LUMP_BIG: f32 = 0.052;

/// How many clumps of them there are to a metre.
pub const LUMP_CLUMP: f32 = 1.3;

/// How thick the crust has to be before any stand on it.
///
/// **On the mass and not on the water.** Spec 0227 tried these loose on
/// the open water and Jake called them balls floating on it, which they
/// were: a ball by itself on a flat surface is an object, where the same
/// ball among a thousand others on a heap of foam is the heap's own
/// lumpiness.
pub const LUMP_FROM: f32 = 0.0296;
/// How far out of its own cell a bubble may be thrown, in cells.
///
/// **Because half a cell is a lattice.** Spec 0246. Seven bubbles jittered
/// inside a square and never leaving it is a stratified sample, and a
/// stratified sample has the grid in it: every cell holds about the same
/// number and none of them reaches its neighbour, so the field reads as
/// rows 12.8 cm apart however well each cell is shuffled. Jake, on a clip,
/// 2026-12-10: *the bubbles have weird angular structure to their
/// clumping.* Thrown a whole cell, nine cells reach any given point and
/// there is no row left to see.
pub const LUMP_THROW: f32 = 1.0;

/// How see-through one bubble is.
///
/// **Because one bubble is nearly clear and a heap of them is not.** Jake,
/// 2026-12-09, with two photographs of his own tub: *see the way the
/// bubbles merge and blend with the water they're made from? And how
/// translucent they are alone but when together in clumps the transparency
/// thickens?* They were opaque white balls, so a single one standing off
/// the mass was as solid as the middle of a bank, which is the thing he
/// rejected in spec 0227 by another road.
///
/// The engine wants no more than the alpha: any instance short of full
/// goes in its see-through pass, far side then near with the depth write
/// off (blitzkit's spec 0018). So one of these is a clear dome with a
/// highlight on it, and six of them piled up come out nearly solid,
/// without anything having to count them.
///
/// **Was 0.46, and is the same stack.** Spec 0240. A bubble was a ball
/// and went down twice, its far half in one pass and its near half in
/// the other, so what the eye got for one bubble was two coats of 0.46.
/// It is a dome now, per [`lump_mesh`], and the crust is drawn between
/// the two passes, so the far half is painted over where it used to
/// show: one coat where there were two. Two coats of 0.46 is one of
/// 0.708, and n bubbles come to the same number either way, `1 - 0.54 ^
/// 2n` being `1 - 0.292 ^ n`, so the pile thickens exactly as it did.
pub const LUMP_THROUGH: f32 = 0.71;

/// How much of its own light one gives off, matched to the crust.
///
/// **Lower than `SKIN_GLOW`,** which is that glow times a picture
/// averaging about three quarters: a plain ball carrying the crust's own
/// number comes out brighter than the sheet it is standing on.
pub const LUMP_GLOW: f32 = 0.35;

/// How much of `aim::FOAM` the foam is actually drawn in.
///
/// **Down from the whole of it, because the crust was a lamp.** Colour is
/// an unclamped multiplier in this engine, so `aim::FOAM` at 1.55 was foam
/// brighter than white before any light reached it, and a lamp lying on
/// water is paint. Measured against Jake's close daylit photograph of
/// 2026-12-09, his foam sits at 0.60 of the open water beside it in the
/// same frame, where this tub's sat at 1.20 of its own.
///
/// **Three quarters and not the half that measurement asked for** (Jake,
/// 2026-12-09). Spec 0233 took it to a half on that photograph and spec
/// 0235 put it back up, because the photograph was the wrong one: it is a
/// daylit pool whose surface is a mirror, and these baths are dim and
/// lamp-lit. Jake's night photograph of the same evening is the matching
/// reference and the foam in it is the brightest thing in the frame. At a
/// half, seen from low down, the new relief read as wet gravel.
///
/// So this is still past white and the crust still gives off a little
/// light of its own, which is Jake's call on a thing that is his: the
/// measurement was sound and the reference was wrong, and no measurement
/// of a pool at noon says what a tub under lamps should look like.
///
/// **Here and not in `aim`,** which holds the hue and is under the voice
/// signature, where a colour constant would cost Jake a reading of the
/// whole file to change a number that is not copy. `aim::FOAM` is drawn
/// by nothing but the two tints below, so there is still one place that
/// says how bright the foam is.
pub const FOAM_LIT: f32 = 0.75;

/// How solid the crust is drawn where its paint is whole.
///
/// **Short of full, which is what puts it in the see-through pass.** Spec
/// 0240. An instance at full alpha takes the cutout path in `mesh.wgsl`,
/// where a fragment over `CUTOUT` writes depth like a solid one, hides the
/// water behind it, and then puts back only its own share of the colour.
/// Everything the band cuts part way came out black, so the crust had to
/// be painted to land either side of that range and never in it, which
/// cost it its soft edge.
///
/// **And no shorter, because foam is not see-through.** This is the one
/// hundredth that moves the draw into the other pass and nothing more: at
/// a hundredth the water under a whole texel of crust is worth a tenth of
/// a level of eight-bit colour.
pub const SKIN_SOLID: f32 = 0.99;

/// Which layer each of the baths' see-through things is drawn in, per
/// blitzkit's spec 0146.
///
/// **Because the order they have otherwise is the order their meshes were
/// made in.** The water's mesh is made after the crust's, in the same
/// function, so with the crust see-through the water painted over it and
/// the tub read as having no foam at all. Both of these are off
/// [`blitzkit::renderer::OVER_ALL`]'s nought, which is where the water
/// stays.
pub const SKIN_OVER: u8 = 1;
pub const LUMP_OVER: u8 = 2;

/// The crust's own colour.
pub fn skin_tint() -> glam::Vec4 {
    (crate::aim::FOAM * FOAM_LIT).truncate().extend(SKIN_SOLID)
}

/// One bubble: the half of a ball that stands above the crust.
///
/// **A dome and not a ball, because the other half is inside the foam.**
/// Spec 0240. A bubble is pushed sunk to its middle in the sheet, per
/// [`lumps`], and until the crust was drawn see-through the crust's own
/// depth cut the ball there: what was under the surface failed the test
/// and was never drawn. A see-through crust writes no depth, so the
/// sunk half came back, and at a low angle it reads as a pale streak
/// hanging below every bubble.
///
/// Cutting it in the mesh is the same picture and needs no depth at all.
/// Ten round and three up, which is spec 0231's ball with the rings below
/// its equator left off.
///
/// **`surface` and not `cellar::turned`**, which is the other wheel in
/// this building: `turned` finishes by averaging the normals of the
/// faces round each corner, which is what a barrel's creases want, and a
/// bubble wants the ball's own normals instead or it reads as a cut gem.
pub fn lump_mesh() -> blitzkit::mesh::MeshData {
    blitzkit::mesh::MeshData::surface(10, 3, |round, up| {
        // negated, so the triangles come out wound outwards: `surface`
        // winds them counter-clockwise about u crossed into v
        let round = -round * std::f32::consts::TAU;
        let up = up * std::f32::consts::FRAC_PI_2;

        vec3(
            round.cos() * up.cos() * 0.5,
            up.sin() * 0.5,
            round.sin() * up.cos() * 0.5,
        )
    })
}

/// The colour one bubble is drawn in, the crust's at [`LUMP_THROUGH`].
///
/// **Here and not where it is pushed,** so there is one place that says
/// how see-through a bubble is and the test can ask the same place the
/// game does.
pub fn lump_tint() -> glam::Vec4 {
    skin_tint().truncate().extend(LUMP_THROUGH)
}

/// The big bubbles that stand on the crust and break its outline.
///
/// **Because a sheet with a picture on it is a picture.** Jake,
/// 2026-12-09: *still looks formulaic, repetitive. like wallpaper*, and
/// asked which scale it reads at, *all of it at once*, which is his first
/// complaint of the day unchanged: foam that is a texture laid on water
/// rather than a substance sitting in it. Three things were ruled out by
/// building each without it and finding the picture unchanged: the jets'
/// own grid feeding the field, the field having nothing in it bigger than
/// a metre, and the tile repeating every 28 cm. What is left is that the
/// crust is smooth. Its edge against the water is a lace with no
/// thickness, its top is flat, and nothing anywhere stands up off it, so
/// whatever is painted on it is wallpaper by construction.
pub fn lumps(
    over: Vec3,
    wide: f32,
    since: f32,
    eye: Vec3,
    water: &dyn Fn(f32, f32) -> f32,
) -> Vec<(Vec3, f32)> {
    let step = wide / FOAM_CELLS as f32;
    let from = vec2(over.x - wide * 0.5, over.z - wide * 0.5);
    let near = LUMP_NEAR * LUMP_NEAR;
    let gone = foam_adrift(since);
    let mut out = Vec::new();

    for i in 0..FOAM_CELLS {
        for j in 0..FOAM_CELLS {
            let (x, z) = (from.x + i as f32 * step, from.y + j as f32 * step);
            let away = (x - eye.x) * (x - eye.x) + (z - eye.z) * (z - eye.z);

            if away > near {
                continue;
            }

            let deep = foam_at(over, wide, vec3(x, over.y, z), since);

            if deep < LUMP_FROM {
                continue;
            }

            for n in 0..LUMP_PER_CELL {
                let seed = (i as u32)
                    .wrapping_mul(73_856_093)
                    .wrapping_add((j as u32).wrapping_mul(19_349_663))
                    .wrapping_add((n as u32).wrapping_mul(83_492_791))
                    .wrapping_add((since / FACE_LIVES) as u32);
                let (one, two, three, four) = (
                    scattered(seed),
                    scattered(seed ^ 0x9e37_79b9),
                    scattered(seed ^ 0x85eb_ca6b),
                    scattered(seed ^ 0xc2b2_ae35),
                );

                let fat = LUMP_SMALL + (LUMP_BIG - LUMP_SMALL) * three * three * three;
                let (bx, bz) = (
                    x + (one - 0.5) * step * LUMP_THROW * 2.0,
                    z + (two - 0.5) * step * LUMP_THROW * 2.0,
                );

                // gathered, so the top of the mass is lumpy in places and
                // smooth in others rather than evenly pebbled.
                //
                // **Asked where the bubble stands, not where its cell
                // starts.** Spec 0246. One reading at the corner decided
                // all seven of a cell's bubbles, and a cell is 12.8 cm
                // against a clump field whose own lumps are 77, so what
                // came out was that smooth field in square steps: blocks
                // of crowded foam with straight edges between them and
                // square clearings round the big bubbles. Jake, on a
                // clip, 2026-12-10: *the bubbles have weird angular
                // structure to their clumping.*
                let clump = lumpy(
                    (bx - over.x) * LUMP_CLUMP + gone.x,
                    (bz - over.z) * LUMP_CLUMP + gone.y,
                );

                if four > clump {
                    continue;
                }

                // **Asked where it actually stands, every time.** The
                // cell's own corner is tested first, which is what skips
                // the open water cheaply, but the bubble is thrown a
                // whole cell off that corner now and a cell from the
                // shoreline is the pool. The old shortcut let the corner
                // answer for the cell once the crust was deep enough
                // there, which was true while the throw was half a cell
                // and is not true at twice that.
                let stood = foam_at(over, wide, vec3(bx, over.y, bz), since);

                if stood < LUMP_FROM {
                    continue;
                }

                // sunk to its middle in the sheet it stands on, so it is a
                // lump of the mass and not a ball laid on it
                out.push((vec3(bx, water(bx, bz) + stood, bz), fat));
            }
        }
    }

    out
}

/// The crust itself, in a mesh for each of [`FOAM_BANDS`], standing on the
/// water.
///
/// **One mesh and not a field of cutouts.** Spec 0200 tried foam as
/// pictures on quads and found what every cutout finds: an outline you can
/// follow, a seam round every piece, and no body, since they all lie in one
/// plane. A single sheet laid over the water has none of those. It has no
/// outline because its edge is where its own thickness runs out, no seams
/// because there is one of it, and body because it is raised and lit off
/// its own slope.
///
/// Cells where the crust has run out everywhere are left out, so the water
/// shows through in channels rather than being covered by a sheet of
/// nothing lying in the same plane as it, which is this building's
/// oldest fault.
/// Where the painted grain has drifted to by now, in metres.
///
/// **Because the grain was nailed to the room.** Jake, 2026-12-08: *the
/// bubbles look static*, and they were. The crust's own pattern drifts,
/// but the face laid on it was read off world position alone, so the
/// bubbles stayed exactly where they were while the foam slid over them.
/// One answer, read by [`foam_at`] and by the sweep's corners alike, so
/// the grain and the crust it is painted on cannot come apart.
pub fn foam_adrift(since: f32) -> Vec2 {
    vec2(since * FOAM_DRIFT, -since * FOAM_DRIFT * 0.7)
}

/// How much of the tub one tile of [`foam_face`] covers, in metres.
///
/// **Six hundred millimetres over 256 texels**, so a texel is 2.3 mm and
/// the smallest bubble the face can draw is about 7 mm across. Jake's
/// low-angle photographs have bubbles from about five millimetres to five
/// centimetres, which is the range this fits.
pub const FOAM_TILE: f32 = 0.28;

/// How many times a metre the field that swims the face about turns over.
///
/// **A few metres across, between the tile and the tub.** Faster than this
/// and it stretches a bubble inside its own cap, which is a smear. Slower
/// and whole stretches of the tub share one offset, which is the wallpaper
/// again with the paper hung crooked.
pub const FOAM_SWIRL: f32 = 0.33;

/// How far that field pushes the face about, in tiles.
///
/// **Over one, so the offset itself tiles nothing.** Under a whole tile
/// the same part of the picture would still fall in roughly the same
/// place everywhere; past one, two places a few metres apart are reading
/// opposite ends of it, and the slope of the field between them changes
/// the spacing as well as the offset.
pub const FOAM_SWIM: f32 = 1.6;

/// How many texels across one tile of [`foam_face`] is.
pub const FACE_TEXELS: u32 = 256;

/// How many texels the top layer's cell of the lattice is.
///
/// Its own name and not a number written inside the loop that reads it,
/// since [`Bubbles`] builds the lattice and [`Bubbles::looking`] walks it
/// and the two have to agree about how big a cell is. Each layer's own
/// cell is in [`FACE_LAYERS`], and how many cells a layer holds each way
/// follows from the tile, so there is one place a cell size is written
/// and no second list to drift from it.
pub const FACE_CELL: i64 = 8;

/// How many texels a cell is on each layer of the lattice, and how much of
/// its own light that layer keeps.
///
/// **Because foam is a mass and this was one layer.** Spec 0226. Jake,
/// 2026-12-09: *reads like texture on a fluid surface, not volumes of air
/// created by the turbulence of jets in water creating bubbles.* Magnified,
/// the near crust was flat topped lozenges laid edge to edge in a single
/// layer, with the lit water plane showing in the gaps between them.
/// Nothing in foam shows the water between its bubbles. What is between two
/// bubbles is more bubbles, further down and darker, and that darkening
/// downwards is the whole of what says the stuff has a depth to it.
///
/// So where the top layer's film has run out the next is read instead, half
/// the size and dimmer, and under that a third. The water shows only where
/// all three have run out, which is the crust's own edge.
///
/// **Each divides 256**, so every layer wraps on the tile the way the first
/// one does. A layer whose cells do not divide the tile puts a seam of its
/// own across the crust, and the crust carries this face thirty times.
pub const FACE_LAYERS: [(i64, f32); 3] = [(FACE_CELL, 1.0), (4, 0.80), (2, 0.62)];

/// How much film a layer needs before it is the thing you see.
///
/// Below this the layer is lace rather than bubble, and the layer under it
/// shows through: that gap is what the lower layers were added to fill.
pub const FACE_SHOWS: f32 = 0.5;

/// How wide a bubble's cap is, as a share of its cell times its weight.
///
/// **Enough to overlap and not enough to close.** Caps that always meet
/// are a tessellation again; caps that rarely meet are a sprinkle of peas.
pub const FACE_WIDE: f32 = 0.62;

/// How far across its own cell a bubble may wander, as a share of the cell.
///
/// **Over one, so it leaves the cell.** At one it would fill its square
/// and still never cross a line; what takes the grid out of the picture is
/// bubbles sitting on top of the lines and in each other's squares.
pub const FACE_WANDER: f32 = 1.7;

/// How much of the lattice holds no bubble at all.
pub const FACE_EMPTY: f32 = 0.17;

/// What a gap between bubbles comes to, with no bubble of any layer in it.
///
/// **Dark, because that is what a hole in foam is.** Dumped to a file and
/// magnified, the old paint ran from 0.8 to 1.0 and had no dark in it
/// anywhere, which is why a photograph of foam and this did not look alike:
/// foam is white, and a photograph of it is full of shadow.
pub const FACE_DEEP: f32 = 0.30;

/// How sharply the bright rim of a bubble gathers at its edge.
///
/// **Because a bubble is a shell and this was drawing a pebble.** Spec
/// 0226. Magnified, the near crust was domes: bright in the middle, dark
/// at the rim, each one shaded like a wet stone, which is what a solid
/// hemisphere lit from above looks like and is the opposite of a bubble.
///
/// A soap bubble is a film a few hundred nanometres thick. Looked at
/// through the middle you are looking through two thicknesses of it at
/// whatever is under, which is more foam and darker. Looked at near the
/// rim the film is edge-on, so the path through it is long and it goes
/// bright, and the border where three bubbles meet holds the most water
/// and is the brightest thing in a photograph of foam.
///
/// So the middle of a bubble shows what is beneath it and the edge shows
/// the film, and the higher this is the tighter the bright edge.
pub const FACE_RIM: f32 = 2.4;

/// How much of what is under a bubble comes through its middle.
///
/// **A quarter and not all of it.** Read as a straight mix between what is
/// under and the film, the crust goes dark: the rim is a small part of a
/// bubble's area, so most of the sheet becomes the dim layer below and the
/// brightest thing in this room stops being bright. The foam nearly
/// vanished, measured 2026-12-09. What a bubble does is let a little of
/// what is under it through, not replace itself with it.
pub const FACE_CLEAR: f32 = 0.22;

/// How much the film brightens as it turns edge-on.
pub const FACE_EDGE_LIT: f32 = 0.45;

/// What is left of a bubble's own shading at its very middle.
pub const FACE_THIN: f32 = 0.90;

/// How much of a bubble's own shell is flat light rather than the side it
/// happens to be lit on.
///
/// **Nearly all of it.** A film has no inside for light to fall off
/// across: what shades it is the angle you see it at, which is the rim,
/// not the angle the lamp is at. Shaded like a solid it comes out a
/// pebble, which is what Jake saw.
pub const FACE_FLAT: f32 = 0.30;

/// How bright the one sharp highlight on a bubble is.
///
/// **A pinpoint and a bright one.** It is the other half of what says
/// film: a wet curved surface throws back one small hard spot, where a
/// stone of the same shape throws back a soft wide one.
pub const FACE_GLINT: f32 = 0.90;

/// How the film's own brightness becomes how solid it is, as a power.
///
/// **Because the lace cannot come from the crust.** Spec 0217. Jake,
/// 2026-12-09, with a photograph of his own tub: *still far off the
/// reference picture i sent you.* What the photograph has and the crust
/// did not is that foam and water interleave. There is almost no open
/// water in it at all: what looks like water is tendrils and seams
/// threaded through foam, one to five centimetres across, and the foam
/// ends in a fringe rather than on a line.
///
/// The crust cannot draw that and never could. It is a grid of 150 over
/// eighteen metres, so one cell is 12 cm and the finest thing its outline
/// can hold is two of them. The painted face is 1.6 mm a texel, which is
/// thirty times finer, so the lace is cut there: the film's own value
/// goes into the face's alpha and the engine cuts every texel of it under
/// `blitzkit::text::CUTOUT`, which is spec 0119 of the engine and was
/// already there.
///
/// Raised, because the value is a brightness and this is a thickness. Read
/// straight, the thin places are not thin enough to go and nothing is cut
/// at all; the power is how far down the film has to be before the water
/// comes through it. Jake picked 2.2 off two pictures.
///
/// **And not as translucency**, which is a different question and was
/// confused with this one for a day. An alpha below one moves the whole
/// draw into the pass that blends, and the crust went from the tub
/// altogether: not because blending loses to the water, but because the
/// water's mesh is made later and was therefore drawn later. Spec 0240
/// says which is over which and the crust is see-through now. This
/// number is still a thickness and still 2.2.
pub const FACE_THROUGH: f32 = 2.2;

/// Paints the grain of the foam: packed bubbles of mixed sizes, tiling.
///
/// **Because the stipple cannot be spheres and never could have been.**
/// Spec 0205. At eighteen metres the tub is 324 square metres, and the
/// bubbles in Jake's photographs are five to fifty millimetres: covering
/// that once takes millions of them, where the whole budget is fifteen
/// thousand. Painted into the crust's own face they cost one texture and
/// nothing a frame, and they are there over every square metre of it
/// rather than over five per cent.
///
/// Three sizes on jittered grids, each wrapped, so the tile repeats with
/// no seam and no row you can follow. A bubble is shaded as a little dome
/// with a dark ring at its rim, which is what the photographs have: the
/// light comes off the top of each one and the rims between them are the
/// dark that gives a crust its texture.
/// How long a bubble on the face lasts, what share of that it spends
/// swelling, and what share going, and how small it is at either end.
///
/// **Because a sheet whose grain never changes is a sheet.** Spec 0215.
/// Jake, 2026-12-09: *it moves as though it's just a sheet, real bubbles
/// grow and pop into and over each other.* The face was baked once at
/// start-up and never again, so every bubble in the tub was the same
/// bubble for as long as the game ran. All the motion there was came
/// from the crust's shape boiling under it and the grain's uv sliding
/// over the water, which is a printed cloth being pulled about.
///
/// A bubble is a weight in a lattice and its weight is how much of the
/// sheet it holds, so a life is a weight that swells and then goes. What
/// a neighbour does when one goes needs nothing written: the lattice
/// hands its ground to whoever is nearest, which is bubbles growing into
/// each other and over each other, said once.
pub const FACE_LIVES: f32 = 4.0;
pub const FACE_GROWS: f32 = 0.35;
pub const FACE_POPS: f32 = 0.10;
pub const FACE_SMALLEST: f32 = 0.05;

/// What a bubble's weight is worth at this point in its life.
///
/// Cubed on the way out and eased on the way in, because a bubble swells
/// and then goes rather than breathing: what a pop looks like is the
/// ground leaving it all at once.
pub fn swelling(age: f32) -> f32 {
    if age < FACE_GROWS {
        let along = age / FACE_GROWS;

        FACE_SMALLEST + (1.0 - FACE_SMALLEST) * along * along * (3.0 - 2.0 * along)
    } else if age < 1.0 - FACE_POPS {
        1.0
    } else {
        let gone = (age - (1.0 - FACE_POPS)) / FACE_POPS;

        (1.0 - gone) * (1.0 - gone) * (1.0 - gone)
    }
}

/// How solid the skin between the caps is, where it has not broken, how
/// coarse its own pattern is in cells across the picture, and how fast it
/// works.
///
/// **Because calm foam is a film and not a bed of bubbles.** Jake,
/// 2026-12-09, with two clips of his own tub: *in calmer areas it should
/// look like this*, and what they show is a smooth milky sheet carrying a
/// few beads, where the paint was caps and holes at every depth. Spec
/// 0231 put twelve thousand real bubbles on the churned parts, which is
/// where a tub is actually blown, so the paint no longer has to be the
/// bubbles. It is the cream they sit in.
///
/// Thin enough that the shoreline band takes nearly all of it: where the
/// crust is at its thinnest it is caps standing in a sheen, and the skin
/// is a thing the crust has properly only once it has some depth.
pub const FACE_SKIN: f32 = 0.86;
pub const FACE_SKIN_GRAIN: f32 = 34.0;
pub const FACE_SKIN_RATE: f32 = 0.30;

/// How pale the skin is where no cap is lighting it, and how dark the
/// deepest crease in it can get.
///
/// **Because foam has no holes in it, only shadows.** The paint's dark
/// was nought: where caps overlap, a texel is fully covered and
/// completely unlit, so it drew black at full opacity. Named by its
/// colour on 2026-12-09, rgb 0,0,0 and perfectly neutral, which is
/// neither the water nor anything else in this room.
pub const FACE_CREAM_LIT: f32 = 0.62;
pub const FACE_SHADOW: f32 = 0.30;

/// One texel of the crust's paint: how lit it is, and how much of it is
/// there.
///
/// **Its own function because two accounts of it drift.** The dumper
/// `faces::the_faces_as_pictures` worked this out a second time to write
/// a picture of it, which is a picture of the dumper rather than of the
/// paint the moment either changes.
fn face_at(bubbles: &Bubbles, x: usize, y: usize) -> (u8, u8) {
    let (shade, solid) = bubbles.looking(x as i64, y as i64);
    let film = solid.clamp(0.0, 1.0);

    // how much of this texel a cap covers, per `FACE_THROUGH`: a texel the
    // film barely covers is one the water comes through
    let caps = film.powf(FACE_THROUGH);

    // the skin under the caps, where it has not broken through to the
    // water. Whichever of the two is there is what the band cuts.
    let there = caps.max(bubbles.skin(x, y));

    // the colour mixed by how much of the texel a cap covers, since the
    // skin is under the cap and what you see is whichever is there
    let creamed = shade.clamp(0.0, 1.0) * caps + FACE_CREAM_LIT * (1.0 - caps);
    let creamed = FACE_SHADOW + (1.0 - FACE_SHADOW) * creamed;

    ((creamed * 255.0) as u8, (there * 255.0).round() as u8)
}

/// The face, painted for one moment of the churn.
///
/// **In bands on as many threads as there are.** One painting is 65,536
/// texels each reading 25 bubbles, which is 4.9 ms on one thread: at ten
/// a second that is a hitch you can see on a frame of 18. The bands are
/// rows, so each writes its own run of the picture and they go together
/// in order with nothing to merge.
/// How many threads a cut is split over.
///
/// **Named, because two cuts now split.** [`foam_face`] worked this out
/// for itself and [`foam_skin`] wanted the same answer, which is the two
/// lists of one thing this building keeps writing down.
pub fn crews() -> usize {
    crate::bands::hands()
}

pub fn foam_face(since: f32) -> blitzkit::texture::TextureData {
    let many = FACE_TEXELS as usize;
    let crews = crews();
    let deep = many.div_ceil(crews);
    let bubbles = Bubbles::at_moment(since);
    let mut bands: Vec<Vec<u8>> = Vec::with_capacity(crews);

    bands.extend(crate::bands::done(
        (0..crews)
            .map(|band| {
                let from = (band * deep).min(many);
                let to = ((band + 1) * deep).min(many);
                let bubbles = &bubbles;

                move || {
                    let mut out = Vec::with_capacity((to - from) * many * 4);

                    for y in from..to {
                        for x in 0..many {
                            let (one, through) = face_at(bubbles, x, y);

                            out.extend_from_slice(&[one, one, one, through]);
                        }
                    }

                    out
                }
            })
            .collect(),
    ));

    blitzkit::texture::TextureData::from_pixels(FACE_TEXELS, FACE_TEXELS, bands.concat())
}

/// Every bubble of one tile, as it stands at one moment of the churn.
///
/// **Because the lattice is 256 bubbles and the picture is 65,536
/// texels.** Spec 0215. Read straight, each texel works out the middle,
/// the size and the age of the 25 bubbles round it, so every bubble is
/// worked out 256 times over and a painting took 8.1 ms on one thread.
/// Built once and read, the same painting is the lattice plus a lookup.
///
/// One definition and not two: [`face_at`] is this, built for a single
/// texel, so a test asking it a question is asking the picture's own
/// arithmetic rather than a copy of it that can drift.
pub struct Bubbles {
    /// Where in its own cell each middle sits, nought to one, and how
    /// heavy it is. Kept per cell rather than per place, so a middle in
    /// unbounded space is this plus the cell it is in: wrapping the
    /// middles instead puts a seam through the pattern at the tile's edge.
    /// One lattice per layer of [`FACE_LAYERS`], coarsest first.
    seeded: Vec<Vec<(Vec2, f32)>>,
    /// When this is, so the skin's own pattern works with the caps.
    moment: f32,
}

impl Bubbles {
    pub fn at_moment(since: f32) -> Self {
        Self {
            seeded: FACE_LAYERS
                .iter()
                .enumerate()
                .map(|(layer, (cell, _))| Self::lattice(since, layer as u32, *cell))
                .collect(),
            moment: since,
        }
    }

    /// How much of the skin is still here, nought where it has broken
    /// through to the water and [`FACE_SKIN`] where it is whole.
    pub fn skin(&self, x: usize, y: usize) -> f32 {
        let across = FACE_TEXELS as f32;

        churning(
            x as f32 / across * FACE_SKIN_GRAIN,
            y as f32 / across * FACE_SKIN_GRAIN,
            self.moment * FACE_SKIN_RATE,
        )
        .clamp(0.0, 1.0)
            * FACE_SKIN
    }

    /// One layer's worth of bubbles.
    ///
    /// **The layer goes into every hash.** Otherwise the three are the
    /// same foam at three sizes: their middles land on each other and
    /// every gap holds a bubble inside a bubble inside a bubble, which is
    /// a target rather than froth.
    fn lattice(since: f32, layer: u32, cell: i64) -> Vec<(Vec2, f32)> {
        let cells = (FACE_TEXELS as i64 / cell) as usize;
        let mut seeded = Vec::with_capacity(cells * cells);

        for seed in 0..cells * cells {
            let seed = seed as u32 ^ layer.wrapping_mul(0x9e37_79b9);
            // **Which bubble this is, and not only which place.** A place
            // keeps its middle and its size for ever, so a bubble that
            // pops would be replaced by the very bubble that just went.
            // The turn it is on goes into the hash, so the one that grows
            // where the last one was is somewhere else and some other
            // size. It moves at the moment both are nothing, which is the
            // only moment nobody can see it move.
            let turn = since / FACE_LIVES + scattered(seed.wrapping_mul(5).wrapping_add(3));
            let roll = seed
                .wrapping_mul(3)
                .wrapping_add((turn as i64 as u32).wrapping_mul(2_654_435_761));
            // a weight, so they come in sizes: a heavier bubble holds its
            // neighbours off and takes more of the sheet.
            // **Cubed and over a tenfold range.** Jake, 2026-12-08:
            // *now it looks like cobblestone.* One lattice with weights
            // spanning three to one gives cells all much of a size laid
            // edge to edge, which is a paved street. Foam has a few fat
            // bubbles with masses of small ones crowded round them.
            let draw = scattered(roll.wrapping_add(2));
            // **And some places hold nothing at all.** Jake, 2026-12-09:
            // *it looks too regular, formulaic, crystal. there should be
            // chaos in the bubbles themselves.* A bubble in every cell is
            // a density that never varies, which is a crystal however the
            // sizes are drawn: what breaks it is that some of the grid is
            // simply empty and the layer below shows through there.
            let fat = match draw < FACE_EMPTY {
                true => 0.0,
                false => ((0.22 + 2.60 * draw * draw * draw) * swelling(turn.fract())).max(0.02),
            };

            seeded.push((
                vec2(
                    // **Right across its cell and out the other side.**
                    // This ran 0.15 to 0.85, so every bubble sat in the
                    // middle of its own square and none ever crossed a
                    // line between two, which draws the grid as surely as
                    // ruling it would: the eye is given a lattice of
                    // bubble, gap, bubble, gap at a fixed pitch. Running
                    // past the cell lets them crowd and leave holes, and
                    // `on` already looks two cells out for an owner, so a
                    // bubble that has wandered is still found.
                    FACE_WANDER * (scattered(roll) - 0.5) + 0.5,
                    FACE_WANDER * (scattered(roll.wrapping_add(1)) - 0.5) + 0.5,
                ),
                fat,
            ));
        }

        seeded
    }

    /// What one texel of [`foam_face`] comes to, at any coordinate at all.
    ///
    /// **Taking coordinates off the end of the tile on purpose**, so that
    /// the tiling is a thing a test can ask about rather than infer. A
    /// seam is not one line here but a grid of them, the face being laid
    /// on the crust thirty times across, and reading the painted picture
    /// for one is weak: a wrap broken two ways over passed a reading of
    /// the join against the columns beside it, because a handful of
    /// bubbles averaged over 256 rows is nothing. Asked of the arithmetic
    /// instead it is an equality.
    /// What a texel comes to, and how much of it is foam at all.
    ///
    /// **Two answers, because they used to be one.** Spec 0226. The face
    /// carried its own cut in its alpha, taken from the brightness: a dark
    /// texel was a thin one and the crust was cut away there. That held
    /// while the paint ran from 0.8 to 1.0 and its only darks were the
    /// hairlines between cells. It stops holding the moment the paint has
    /// a dark in it on purpose, because the shadow down a gap between two
    /// bubbles is the one place the foam is deepest, and reading it as
    /// thin punches the crust full of holes exactly where it is thickest.
    ///
    /// So brightness says how lit a texel is and this says whether there
    /// is a bubble over it at all, on any layer.
    pub fn looking(&self, x: i64, y: i64) -> (f32, f32) {
        let last = FACE_LAYERS.len() - 1;
        let mut solid = 0.0f32;

        for layer in 0..=last {
            let (shade, film) = self.on(layer, x, y);

            solid = solid.max(film);

            if film >= FACE_SHOWS || layer == last {
                return (shade, solid);
            }
        }

        unreachable!("FACE_LAYERS is never empty")
    }

    /// One layer of it, lit as though it were the only one, and how much
    /// film that layer has over this texel.
    fn on(&self, layer: usize, x: i64, y: i64) -> (f32, f32) {
        let cell = FACE_LAYERS[layer].0;
        let cells = FACE_TEXELS as i64 / cell;
        let seeded = &self.seeded[layer];
        let here = vec2(x as f32 + 0.5, y as f32 + 0.5);

        // **The topmost cap that covers this texel, and nothing where
        // none does.** Spec 0226. What was here was a Voronoi: every
        // texel belongs to the nearest middle, so the bubbles tile the
        // plane as polygons with no gap anywhere, which dumped to a file
        // and magnified is crumpled paper. Dense foam is polygonal at its
        // own surface, but what Jake is looking at is a heap of air, and
        // a heap has holes in it you can see down into.
        //
        // So a bubble is a disc of its own size, bubbles overlap, and
        // where no disc reaches you are looking into the mass.
        let mut best = 0.0f32;
        let mut own = 0u32;
        let mut own_mid = Vec2::ZERO;
        let mut own_wide = 1.0f32;

        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let ci = x.div_euclid(cell) + dx;
                let cj = y.div_euclid(cell) + dy;
                // **Only the hash wraps**, as before: the middles stay in
                // unbounded space where they are continuous, and wrapping
                // those puts a seam through the pattern at the tile's edge.
                let seed = cj.rem_euclid(cells) as u32 * 131 + ci.rem_euclid(cells) as u32;
                let spot = cj.rem_euclid(cells) * cells + ci.rem_euclid(cells);
                let (jitter, fat) = seeded[spot as usize];
                let mid = vec2(
                    (ci as f32 + jitter.x) * cell as f32,
                    (cj as f32 + jitter.y) * cell as f32,
                );
                let wide = fat * cell as f32 * FACE_WIDE;
                let far = (here - mid).length() / wide.max(1e-3);

                if far >= 1.0 {
                    continue;
                }

                // how high this cap stands here, in texels, so the one
                // that wins is the one whose shoulder is over the others
                let stands = (1.0 - far * far).max(0.0).sqrt() * wide;

                if stands > best {
                    best = stands;
                    own = seed;
                    own_mid = mid;
                    own_wide = wide;
                }
            }
        }

        if best <= 0.0 {
            // **The bottom layer is the mass, and the mass is solid.**
            // Under the smallest bubbles there is still foam, so a texel
            // no cap of any size reaches is a deep gap between bubbles
            // and not a hole through the crust. Returning nothing there
            // let the cut take it, which came out as blue water specked
            // through the foam at exactly the places it is thickest.
            return match layer + 1 < FACE_LAYERS.len() {
                true => (0.0, 0.0),
                false => (FACE_DEEP, 0.0),
            };
        }

        let across = ((here - own_mid).length() / own_wide).min(1.0);
        // soft only at the very edge, where a cap is almost edge-on
        let film = crate::sky::smoothstep(1.0, 0.50, across);
        let tint = 0.975 + 0.05 * scattered(own.wrapping_mul(7).wrapping_add(11));

        // **What is under this cap**, which is what shows through it and
        // what fills the gaps between caps. The last layer has foam under
        // it too and no lattice left to draw it with, so it ends on the
        // dark of the mass rather than on the water.
        let under = match layer + 1 < FACE_LAYERS.len() {
            true => self.on(layer + 1, x, y).0,
            false => FACE_DEEP,
        };

        // **Each cap lit as its own little sphere**, which is what says
        // sphere rather than paving: every one catches the light in its
        // own place.
        let dir = (here - own_mid).normalize_or_zero();
        let up = (1.0 - across * across).max(0.0).sqrt();
        let skin = glam::vec3(dir.x * across, up, dir.y * across);
        let sun = glam::vec3(-0.48, 0.74, -0.47).normalize();
        let half = (sun + glam::vec3(0.0, 1.0, 0.0)).normalize();
        let lit = skin.dot(sun).max(0.0);
        let glint = skin.dot(half).max(0.0).powi(160);

        // **A shell and not a pebble.** A soap bubble is a film: through
        // the middle you see what is under it, and near the rim the film
        // is edge-on, so the way through it is long and it goes bright.
        let rim = across.powf(FACE_RIM);
        // **Barely shaded across itself.** Jake, 2026-12-09: *they look
        // like floating stones not bubbles.* This ran 0.40 to 1.0 on
        // `lit`, which is a solid ball lit from one side, and a solid ball
        // lit from one side is a pebble however round it is. What tells a
        // bubble from a stone is not its shading, it is that you can see
        // through it, so nearly all of this is flat now and the shape
        // comes from the rim and the glint instead.
        let shell = tint * (FACE_FLAT + (1.0 - FACE_FLAT) * lit);
        let seen = shell * (FACE_THIN + FACE_EDGE_LIT * rim) + under * FACE_CLEAR * (1.0 - rim);

        (
            FACE_LAYERS[layer].1 * seen * film + under * (1.0 - film) + FACE_GLINT * glint * film,
            film,
        )
    }
}

/// How far inside the shell the water's own edge is held.
///
/// Two centimetres, so the sheet and the stave it stops against are not
/// two faces in one plane, which is the fault this building has hit seven
/// times.
pub const TUB_WATER_IN: f32 = 0.02;

/// Pulls a water mesh in to the tub's wall, corners and all.
///
/// **Because the water is a rectangle and the tub is not.** Spec 0218.
/// Jake, 2026-12-09, off a clip: *the water seems to not be clipped by the
/// tub's walls.* The engine's `Water` is a box: its size is a `Vec2`, its
/// `holds` is two comparisons, and its mesh is a grid with a skirt hung
/// off the rim. Spec 0206 turned the tub's corners and nothing told the
/// water, so each of the four corners of an eighteen metre square hung
/// 1.74 m past a wall whose arc is 4.2, with the skirt and the whole depth
/// of the body showing out in the room.
///
/// **A pull and not a cut.** Dropping the triangles that fall outside
/// leaves the water ending on the grid rather than on the wall, in steps
/// of 12 cm, and changes how many indices the mesh has, which costs the
/// engine a new range every frame. Moving the vertices instead keeps the
/// mesh exactly the size it was: [`inside_tub`] is an exact signed
/// distance to the turned wall, so a vertex outside walks straight in
/// along its gradient and lands on it in one step.
///
/// Every vertex and not only the sheet's, because the skirt's nodes stand
/// at the same places and would otherwise be left hanging where the
/// corners used to be.
pub fn hold_water_in_the_tub(mesh: &mut MeshData, at: Vec3, wide: f32) {
    const STEP: f32 = 0.01;

    for vertex in mesh.vertices.iter_mut() {
        let (x, z) = (vertex.position[0], vertex.position[2]);
        let in_by = inside_tub(at, wide, x, z);

        if in_by >= TUB_WATER_IN {
            continue;
        }

        let toward = vec2(
            inside_tub(at, wide, x + STEP, z) - inside_tub(at, wide, x - STEP, z),
            inside_tub(at, wide, x, z + STEP) - inside_tub(at, wide, x, z - STEP),
        )
        .normalize_or_zero();
        let walk = toward * (TUB_WATER_IN - in_by);

        vertex.position[0] += walk.x;
        vertex.position[2] += walk.y;
    }
}

pub fn foam_skin(
    over: Vec3,
    wide: f32,
    since: f32,
    water: &(dyn Fn(f32, f32) -> f32 + Sync),
) -> Vec<MeshData> {
    let step = wide / FOAM_CELLS as f32;
    let from = vec2(over.x - wide * 0.5, over.z - wide * 0.5);
    let nodes = FOAM_CELLS + 1;
    // **In rows on as many threads as there are**, the way [`foam_face`]
    // is painted, and for the same reason. Timed on this machine with the
    // cut split into its parts, reading the field was 1.70 ms of a cut
    // that ran 3.5: a grid of 141 by 141 asking `foam_at` at every node,
    // and nothing in it reads anything another node wrote. The rows are
    // whole, so each thread fills its own run of the two columns and they
    // go together in order with nothing to merge.
    //
    // **And `Sync` on the water, which is what this costs.** The height
    // under a node comes from the caller, so the closure is read from
    // every thread at once. Nothing passed one here holds a lock or a
    // cell, and a caller that wanted to would now be told at the compiler
    // rather than on a frame.
    let crew_count = crews();
    let deep_rows = nodes.div_ceil(crew_count);
    let mut parts: Vec<(Vec<f32>, Vec<f32>)> = Vec::with_capacity(crew_count);

    parts.extend(crate::bands::done(
        (0..crew_count)
            .map(|run| {
                let first = (run * deep_rows).min(nodes);
                let last = ((run + 1) * deep_rows).min(nodes);

                move || {
                    let mut thick = Vec::with_capacity((last - first) * nodes);
                    let mut up = Vec::with_capacity((last - first) * nodes);

                    for i in first..last {
                        for j in 0..nodes {
                            let (x, z) = (from.x + i as f32 * step, from.y + j as f32 * step);
                            let deep = foam_at(over, wide, vec3(x, over.y, z), since);

                            thick.push(deep);
                            // the depth is signed past the wall so the edge
                            // lands on it, but no corner stands below the
                            // water it floats on
                            up.push(water(x, z) + deep.max(0.0));
                        }
                    }

                    (thick, up)
                }
            })
            .collect(),
    ));

    let mut thick = Vec::with_capacity(nodes * nodes);
    let mut up = Vec::with_capacity(nodes * nodes);

    for (rows_thick, rows_up) in parts {
        thick.extend_from_slice(&rows_thick);
        up.extend_from_slice(&rows_up);
    }

    let at = |i: usize, j: usize| i * nodes + j;
    let mut corners = Vec::with_capacity(nodes * nodes);

    for i in 0..nodes {
        for j in 0..nodes {
            let (x, z) = (from.x + i as f32 * step, from.y + j as f32 * step);
            // off the sheet's own slope, so a ridge of it is lit as a ridge
            let along_x =
                (up[at((i + 1).min(nodes - 1), j)] - up[at(i.saturating_sub(1), j)]) / (2.0 * step);
            let along_z =
                (up[at(i, (j + 1).min(nodes - 1))] - up[at(i, j.saturating_sub(1))]) / (2.0 * step);

            corners.push((
                vec3(x, up[at(i, j)], z),
                vec3(-along_x, 1.0, -along_z).normalize(),
                thick[at(i, j)],
            ));
        }
    }

    let mut vertices: Vec<blitzkit::mesh::Vertex> = Vec::new();
    let mut banded: Vec<Vec<u32>> = vec![Vec::new(); FOAM_BANDS.len()];
    let gone = foam_adrift(since);
    // **The grid's own corners are shared and only the cuts are fresh.**
    // Every triangle used to carry three brand new corners, so a grid of
    // 140 sent 118,000 of them where it has 20,000: the crust cost 4.3 ms
    // of frame time against a pose with it turned off, and only half a
    // millisecond of that was work. The rest was sending it. Jake noticed
    // it as a slower picture before any of this was measured.
    let mut shared = vec![u32::MAX; nodes * nodes];
    let mut want = |spot: Option<usize>, at: Vec3, normal: Vec3| {
        if let Some(spot) = spot {
            if shared[spot] != u32::MAX {
                return shared[spot];
            }
        }

        let swum = vec2(
            lumpy(at.x * FOAM_SWIRL, at.z * FOAM_SWIRL),
            lumpy(at.x * FOAM_SWIRL + 7.3, at.z * FOAM_SWIRL + 2.1),
        ) * FOAM_SWIM;

        vertices.push(blitzkit::mesh::Vertex {
            position: at.to_array(),
            normal: normal.to_array(),
            // **Off the world and not off the grid.** The crust is cut
            // rather than laid out, so a corner has no row and column to
            // take a uv from: the ones on the clipped edges are between
            // two of them. Read off where the corner stands, every corner
            // gets one the same way and the face tiles at a real size.
            //
            // **And off the drift, so the grain travels with the crust.**
            // Pinned to the room alone, the bubbles stayed where they
            // were while the foam slid over them, which is what Jake saw
            // when he said they look static.
            //
            // **And swum about, so the tile does not draw as wallpaper.**
            // Jake, 2026-12-09, standing over the tub: *the bubbles/foam
            // look like repeated patterns, like a carpet or wallpaper.* A
            // tile of 28 cm goes into an 18 m tub sixty four times, and
            // from up there you see all of them at once: however chaotic
            // one tile is, sixty four of it in rows is a pattern. The uv
            // is pushed about by a slow field a few metres across, so no
            // two places in the tub read the same part of the tile at the
            // same spacing. It is anchored to the room and not to the
            // drift, so the foam swims through a distortion that stays
            // put, which is what moving water does to what floats on it.
            uv: [
                (at.x - gone.x / FOAM_GRAIN) / FOAM_TILE + swum.x,
                (at.z - gone.y / FOAM_GRAIN) / FOAM_TILE + swum.y,
            ],
        });

        let made = vertices.len() as u32 - 1;

        if let Some(spot) = spot {
            shared[spot] = made;
        }

        made
    };

    // **Clipped to the crust's own edge and not to the grid's.** The first
    // build dropped a whole cell where the crust had run out of all four of
    // its corners, which draws the edge as a staircase of eight centimetre
    // steps: an outline you can follow, which is the fault spec 0200 found
    // in cutouts, arriving by another road. A triangle with some corners
    // dry is cut on the line where the crust actually ends, and the corners
    // that go are replaced by points on that line.
    for i in 0..FOAM_CELLS {
        for j in 0..FOAM_CELLS {
            for three in [
                [at(i, j), at(i, j + 1), at(i + 1, j)],
                [at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)],
            ] {
                let mut wet: Vec<u32> = Vec::with_capacity(4);

                for n in 0..3 {
                    let (here, next) = (corners[three[n]], corners[three[(n + 1) % 3]]);

                    if here.2 >= FOAM_EDGE {
                        wet.push(want(Some(three[n]), here.0, here.1));
                    }

                    // and the point on this side where the crust ends, if it
                    // ends between these two corners. This one is its own
                    // every time: it belongs to the edge rather than to a
                    // corner, and two cells meeting there cut at the same
                    // place but are not the same triangle.
                    if (here.2 >= FOAM_EDGE) != (next.2 >= FOAM_EDGE) {
                        let how = ((FOAM_EDGE - here.2) / (next.2 - here.2)).clamp(0.0, 1.0);

                        wet.push(want(
                            None,
                            here.0 + (next.0 - here.0) * how,
                            (here.1 + (next.1 - here.1) * how).normalize(),
                        ));
                    }
                }

                if wet.len() < 3 {
                    continue;
                }

                // **Which band by the triangle's own corners**, so every
                // triangle goes in exactly one of them and the bands tile
                // the sheet rather than lying over one another. A triangle
                // with dry corners reads thin and lands in the outermost
                // band, which is where the shoreline wants it.
                let mean = (corners[three[0]].2 + corners[three[1]].2 + corners[three[2]].2) / 3.0;
                let band = FOAM_BANDS
                    .iter()
                    .position(|(from, _)| mean >= *from)
                    .unwrap_or(FOAM_BANDS.len() - 1);

                for n in 1..wet.len() - 1 {
                    banded[band].extend_from_slice(&[wet[0], wet[n], wet[n + 1]]);
                }
            }
        }
    }

    // and each band given only the corners it actually uses, since they
    // were numbered across the whole sheet
    //
    // **A thread a band**, which is the second half of what the field
    // above gained. Timed in its parts, this was 0.8 ms of the 3.5 the
    // cut ran, and a band walks its own indices into its own two vectors
    // with nothing shared but the sheet's corners, which are only read.
    // Four bands, so this is the one split in here whose width is set by
    // the work rather than by the machine.
    let vertices = &vertices;

    crate::bands::done(
        banded
            .into_iter()
            .map(|was| {
                move || {
                    let mut moved = vec![u32::MAX; vertices.len()];
                    let mut kept: Vec<blitzkit::mesh::Vertex> = Vec::new();
                    let mut now = Vec::with_capacity(was.len());

                    for one in was {
                        if moved[one as usize] == u32::MAX {
                            moved[one as usize] = kept.len() as u32;
                            kept.push(vertices[one as usize]);
                        }

                        now.push(moved[one as usize]);
                    }

                    MeshData::new(kept, now)
                }
            })
            .collect(),
    )
}

/// Pad a rebuilt crust out to a fixed size, so it is written in place.
///
/// **Because a mesh that grows takes a new range every time.** The
/// engine's `update_mesh` writes over a mesh's own range only while the
/// new one is no bigger than the last, and the crust's size changes with
/// every cut as the foam moves. So every rebuild that came out larger
/// than the one before took a fresh allocation and abandoned its old
/// range: eighteen times a second, half of them growing. That is why the
/// crust cost 4.3 ms of frame time when its own work was half of one and
/// its drawing half of another, and why Jake saw a slower picture.
///
/// The spare corners are the last one over again and the spare triangles
/// name one corner three times, which draws nothing at all.
pub fn pad_crust(crust: &mut MeshData, corners: usize, points: usize) {
    let Some(last) = crust.vertices.last().copied() else {
        return;
    };

    while crust.vertices.len() < corners {
        crust.vertices.push(last);
    }

    let spare = crust.vertices.len() as u32 - 1;

    while crust.indices.len() + 3 <= points {
        crust.indices.extend_from_slice(&[spare, spare, spare]);
    }
}

/// How full of steam a sauna whose door is in this state ends up.
///
/// **Named once because two places want it and they drifted.** The clock
/// walks `steamy` toward this every frame, and the building has to start
/// at it: a sauna that has been standing with its door shut is full, and
/// one that opens at nought and takes `FILLS` to get there is a sauna
/// nobody sees. Jake looked at it twice on 2026-12-10, both times within
/// twelve seconds of launch and both times at a room four fifths empty,
/// and the second time the answer was *this is not thicker steam.* It
/// was; he had never seen it.
///
/// Every other state in this room is already a pure function of the
/// clock. This one is integrated, because filling has to be watchable, so
/// it is the one that needs saying where it starts.
pub fn steamy(open: bool) -> f32 {
    match open {
        true => 0.0,
        false => 1.0,
    }
}

/// How long the sauna takes to fill with steam, and how long to clear.
///
/// Shut, it fills; open, it empties, and much faster. A door is a hole and
/// steam is lighter than air, so a sauna left open is a sauna that is cold.
pub const FILLS: f32 = 30.0;
pub const CLEARS: f32 = 6.0;

/// The fug: how much of it there is in a cubic metre, how wide a puff of it
/// is and how thick any one of them gets.
///
/// **Far fewer and far fainter than it was.** Spec 0223. 44 puffs at 0.075,
/// each up to three quarters of a metre across, is a bag of soft balls in a
/// room 2.7 metres wide, and you stand inside this one rather than looking
/// at it from across a pool. Jake sent a picture of it from the bench on
/// 2026-12-09: the whole view was blobs.
///
/// Engine spec 0140's haze was tried here first and taken back out: in a
/// room this dark it is a grey card, costing a third of the picture's
/// contrast and lifting the blacks by half. The measurements are in spec
/// 0223. What the room wanted was its own light.
///
/// **And far more of it again since it stopped being balls.** Spec 0244.
/// Jake, 2026-12-10: *the steam in the sauna should be denser, thicker.*
/// Fewer and fainter was the only way out of the blobs while a puff was a
/// squashed sphere, because a sphere has an edge and more of them is more
/// edges. On spec 0241's soft faces there is no edge to count, so the way
/// to thicken it is the way the tub's was thickened: many more, each of
/// them still almost not there.
///
/// **A count per cubic metre and not a count.** The room went from 4.8
/// long to 7.2 this morning and a flat 56 puffs thinned by a third
/// without anybody touching the fug. Volume is what it is made of.
pub const FUG_PER: f32 = 4.5;
pub const FUG_FAT: f32 = 1.05;
pub const FUG_MOST: f32 = 0.068;

/// The steam standing in the sauna: each puff as its middle, its size and how
/// much of it there is.
///
/// It fills from the ceiling down. Steam rises, so a room fills like a glass
/// held upside down under a tap: the top goes first and the floor last, and
/// that is why you sit on the high bench.
///
/// A pure function of the clock and of how full the room is, so there is
/// nothing kept here either.
pub fn fug(
    room: Aabb,
    since: f32,
    full: f32,
    eye: Vec3,
) -> Vec<(Vec3, glam::Quat, Vec3, f32, usize)> {
    const GOLDEN: f32 = 0.618_034;
    let full = full.clamp(0.0, 1.0);
    if full <= 0.0 {
        return Vec::new();
    }

    let middle = room.center();
    let half = room.size() * 0.5;
    let many = (room.size().x * room.size().y * room.size().z * FUG_PER).round() as usize;

    (0..many)
        .filter_map(|n| {
            let seed = (n as f32 + 1.0) * GOLDEN;
            let up = (seed * 3.0).fract();

            // the top fills first, so a puff is there only once the fug has
            // reached down as far as it sits
            if up < 1.0 - full {
                return None;
            }

            let drift = (since * 0.11 + seed * 7.0).sin() * 0.3;
            let at = middle
                + vec3(
                    ((seed * 11.0).fract() - 0.5) * 2.0 * half.x * 0.78 + drift * half.x * 0.2,
                    (up - 0.5) * 2.0 * half.y * 0.82,
                    ((seed * 17.0).fract() - 0.5) * 2.0 * half.z * 0.78 - drift * half.z * 0.2,
                );
            let (one, two) = ((seed * 23.0).fract(), (seed * 31.0).fract());
            let wide = FUG_FAT * (0.7 + one * 0.7);

            // thickest where it has stood longest, which is the top, and
            // thinning at the edge of where it has reached
            let reached = ((up - (1.0 - full)) / full.max(1e-3)).min(1.0);

            // **Square to the eye, like spec 0241's.** A puff that is a
            // shape in the world is a shape you can walk round, and in a
            // room this size you walk round all of them. Square to the
            // eye there is nothing to walk round: what is left is how
            // much of it is in the way, which is what steam is.
            let look = (eye - at).normalize_or(Vec3::Z);
            let right = Vec3::Y.cross(look).normalize_or(Vec3::X);
            let facing =
                glam::Quat::from_mat3(&glam::Mat3::from_cols(-right, look, look.cross(right)));
            let roll = (two - 0.5) * std::f32::consts::TAU;

            Some((
                at,
                glam::Quat::from_axis_angle(look, roll) * facing,
                // wider than it is high, which is what a layer of standing
                // steam is. The middle one is the quad's own thickness and
                // a quad has none.
                vec3(wide, 1.0, wide * 0.62),
                FUG_MOST * reached * full,
                ((seed * 19.0).fract() * STEAM_FACES as f32) as usize % STEAM_FACES,
            ))
        })
        .collect()
}

/// How often the water is stirred by nothing in particular, and how hard.
///
/// Still water in a heightfield is perfectly flat, and perfectly flat water is
/// a sheet of tinted glass. Real water in a room is never still: the pump, the
/// air, somebody two rooms away. This is that, and it is the difference between
/// a pool and a blue rectangle.
/// Often, small and weak. It was one push a second over a radius of a unit and
/// a half, which is a wavelength the size of the pool: the surface came out as
/// a slow waved blanket rather than water. A ripple is short, and a short
/// ripple needs a small source.
pub const STIRS: f32 = 0.22;
pub const STIRRED: f32 = 0.055;
pub const STIR_WIDE: f32 = 0.34;

/// How fast a wave crosses this pool, which is quicker than the engine's own
/// number. Slow waves on a big surface read as cloth.
pub const RUNS: f32 = 3.4;

/// Where the next idle stir lands, which wanders rather than repeating.
pub fn stirred(middle: Vec3, size: Vec2, since: f32) -> Vec3 {
    let turn = since * 0.7;
    let away = (since * 0.31).sin() * 0.5 + 0.5;

    middle
        + vec3(
            turn.cos() * size.x * 0.42 * away,
            0.0,
            (turn * 1.37).sin() * size.y * 0.42,
        )
}

/// What the sign over the door says. Spec 0008.
///
/// Not "spa", which is what the thing behind the door is and not what anybody
/// would have written on it. A basement with a pool, a hot tub and a steam room
/// in it is the baths, and that is a word you can cut into a tile.
pub const SAYS: &str = "THE BATHS";

/// The sign: how big the panel is, how far it stands off the wall, how tall the
/// lettering is drawn and how much of the panel it crosses.
///
/// A tiled panel and not neon and not a painted plank. The hall is neon because
/// the hall is a hall of neon cabinets; the nook is a plank on chains because
/// the nook is a study. This door leads to a tiled room full of steam, so the
/// sign is what a bath house has always had: glazed tile, a border round it,
/// and the name cut into it dark.
/// Sized to the wall it is on. Between the lintel at 2.2 and the cellar's own
/// ceiling at 2.7 there is half a unit, and the first panel was 0.52 tall
/// hung 0.3 clear: it sat inside the ceiling, where nobody has ever read a
/// sign.
pub const SIGN: Vec2 = vec2(2.0, 0.34);
pub const SIGN_OUT: f32 = 0.04;
pub const SIGN_EDGE: f32 = 0.05;
pub const SIGN_UP: f32 = 0.06;
pub const TEXELS: f32 = 64.0;
pub const LETTERS: f32 = 0.17;

/// The door's own joinery: the stiles up its sides, the rails across it, and
/// how far down the middle rail sits.
pub const STILE: f32 = 0.13;
pub const DOOR_RAIL: f32 = 0.15;
pub const MID_RAIL: f32 = 0.12;
pub const MID_AT: f32 = 0.36;

/// The door itself: how thick, how far it clears the floor and the lintel, and
/// how long it takes to swing.
///
/// Heavier than the sauna's glass and lighter than a bookcase with four hundred
/// books in it, which is what a door between two rooms is.
pub const LEAF: f32 = 0.07;
pub const LEAF_CLEARS: f32 = 0.04;
pub const SWINGS: f32 = 1.0;

/// Where the sign hangs: on the cellar's side of the wall, over the doorway.
///
/// On the cellar's side because that is where it is read. A sign inside the
/// room it names is read only by somebody already standing in it, which is the
/// thing the nook's own sign was placed to avoid.
pub fn sign(reaches: f32) -> Vec3 {
    let door = doorway(reaches);

    vec3(
        door.x,
        -cellar::DOWN + LINTEL + SIGN_UP + SIGN.y * 0.5,
        // clear of the panelling and not merely clear of the wall. The boards
        // stand 0.05 off the stone and the first sign stood 0.02 off it, so the
        // panelling was in front of the sign and ate the bottom half of it.
        door.z - THICK * 0.5 - cellar::BOARD_OUT - SIGN_OUT * 0.5,
    )
}

/// The architrave round the door on the cellar's side, as boards: a middle and
/// a size each.
///
/// The panelling is cut away for the opening, which left the cellar's own
/// stone showing round it: a grey frame in a mahogany room. Every panelled room
/// ever built lines its openings, for exactly this reason.
pub const ARCH: f32 = 0.17;
pub const ARCH_OUT: f32 = 0.07;

pub fn architrave(reaches: f32) -> Vec<(Vec3, Vec3)> {
    let door = doorway(reaches);
    // the cellar's floor and not this room's, which since spec 0201 is 4.6
    // further down. What this frames is the opening, and the opening stands
    // where the cellar stands.
    let floor = door.y;
    let face = door.z - THICK * 0.5 - cellar::BOARD_OUT - ARCH_OUT * 0.5;
    let head = floor + LINTEL;
    let mut out = Vec::new();

    for side in [-1.0f32, 1.0] {
        out.push((
            vec3(
                door.x + side * (DOOR + ARCH) * 0.5,
                floor + (head + ARCH) * 0.5,
                face,
            ),
            vec3(ARCH, head + ARCH, ARCH_OUT),
        ));
    }
    out.push((
        vec3(door.x, head + ARCH * 0.5, face),
        vec3(DOOR + ARCH * 2.0, ARCH, ARCH_OUT),
    ));

    // and the reveal, which is the stone you see edge on walking through
    for side in [-1.0f32, 1.0] {
        out.push((
            vec3(door.x + side * DOOR * 0.5, floor + head * 0.5, door.z),
            vec3(0.03, head, THICK),
        ));
    }
    out.push((vec3(door.x, head - 0.015, door.z), vec3(DOOR, 0.03, THICK)));

    out
}

/// Where the door's leaf stands and how it is turned, part way through its
/// swing, as a middle, a turn and its half extents.
///
/// Hinged on one edge of the opening and opening into the spa, so it never
/// swings into the cellar where the barrels are.
pub fn leaf(reaches: f32, swing: f32) -> (Vec3, glam::Quat, Vec3) {
    let door = doorway(reaches);
    let tall = LINTEL - LEAF_CLEARS * 2.0;
    let half = vec3(DOOR * 0.5, tall * 0.5, LEAF * 0.5);
    let shut = vec3(
        door.x,
        door.y + LEAF_CLEARS + tall * 0.5,
        door.z + THICK * 0.5 + LEAF * 0.5,
    );
    let hinge = vec3(shut.x - DOOR * 0.5, shut.y, shut.z);
    let turn = glam::Quat::from_rotation_y(-swing * std::f32::consts::FRAC_PI_2);

    (hinge + turn * (shut - hinge), turn, half)
}

/// The box that leaf fills, part way through its swing.
pub fn leaf_box(reaches: f32, swing: f32) -> Aabb {
    let (middle, turn, half) = leaf(reaches, swing);
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));

    for across in [-1.0f32, 1.0] {
        for along in [-1.0f32, 1.0] {
            let corner = middle + turn * vec3(across * half.x, 0.0, along * half.z);
            lo = lo.min(corner);
            hi = hi.max(corner);
        }
    }

    Aabb::from_center_size(
        vec3((lo.x + hi.x) * 0.5, middle.y, (lo.z + hi.z) * 0.5),
        vec3(hi.x - lo.x, half.y * 2.0, hi.z - lo.z),
    )
}

/// Whether somebody standing here is in the pool.
///
/// Over it and under its surface. Over it alone is standing on the coping
/// looking down, which is not wading. Taken from the still surface rather than
/// from the water itself: the difference is a centimetre or two of wave, and a
/// pace that flickers with the swell is worse than one that does not.
pub fn wading(reaches: f32, at: Vec3) -> bool {
    let (middle, size, _) = pool(reaches);

    (at.x - middle.x).abs() <= size.x * 0.5
        && (at.z - middle.z).abs() <= size.y * 0.5
        && at.y < middle.y - 0.05
}

/// How fast you get about from here.
pub fn pace(reaches: f32, at: Vec3, walking: f32) -> f32 {
    if wading(reaches, at) {
        walking * WADE
    } else {
        walking
    }
}

/// How big a tile in the basin is, which is the whole of where the depth comes
/// from.
///
/// Not the water. What tells your eye how far down the bottom is, is seeing
/// something of a known size through it and watching that something get
/// smaller. A flat colour on the bottom of a pool is a flat colour at any
/// depth, which is why this one read as a blanket however well the surface
/// moved.
pub const TILE: f32 = 0.25;

/// The ceiling: a border course round it and the ribs spanning between.
///
/// The border takes the same two numbers as the one laid into the floor,
/// called rather than written again, but it does not stop where that one
/// stops.
///
/// **The floor's border frames the open floor and this one frames the lid,
/// and those are not the same shape.** The sauna stands on the floor, so
/// there is no floor under it to border. The lid runs over it unbroken and
/// only the part directly above it is hidden. Both took `one` past the
/// sauna's `x`, which is a rectangle tested as though it were a half-plane:
/// the sauna covers z -0.68 to 2.32 of a room running -1.15 to 11.00, so
/// clamping `x` stripped the ribs off the whole 18 metres of that band and
/// not the three the sauna is under. Jake walked west past it and found a
/// flat lid where the beams stopped.
///
/// It runs the full width now, and `SAUNA` carries the 0.2 that lets it.
///
/// The ribs stop at the border rather than crossing it. Crossing, the two
/// overlap and their undersides are one plane over every square they share,
/// which is the fault this building has fought seven times. Stopped, their
/// ends are buried in the border's own side and a rib reads as landing on
/// it, which is what a rib does.
///
/// Nothing is laid over the lid itself. The plaster is already there and
/// already the right colour; what it wanted was something hanging under it.
pub fn ceiling(reaches: f32) -> Vec<(Aabb, Made)> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let back = foot - DEEP;
    let far_side = side + SPAN;
    let hung = floor() + TALL - RIB_DOWN * 0.5;

    let (one, two) = (back + INLAY_IN, foot - INLAY_IN);
    // and clear of the well, which comes down through this lid. A rib hangs
    // `RIB_DOWN` under the ceiling and the well's top tread is 0.6 above it,
    // so a border run the room's whole length ran straight through the
    // flight you walk in on.
    let (three, four) = (
        (side + INLAY_IN).max(well(reaches).max.z + INLAY_IN),
        far_side - INLAY_IN,
    );
    let mut out = Vec::new();

    // four runs that abut rather than cross. Run to their full length each
    // way and the two meet twice over at every corner, which is two
    // undersides in one plane four times round the room.
    let (from, to) = (three + INLAY * 0.5, four - INLAY * 0.5);

    for (at_, size) in [
        (
            vec3((one + two) * 0.5, hung, three),
            vec3(two - one, RIB_DOWN, INLAY),
        ),
        (
            vec3((one + two) * 0.5, hung, four),
            vec3(two - one, RIB_DOWN, INLAY),
        ),
        (
            vec3(one, hung, (from + to) * 0.5),
            vec3(INLAY, RIB_DOWN, to - from),
        ),
        (
            vec3(two, hung, (from + to) * 0.5),
            vec3(INLAY, RIB_DOWN, to - from),
        ),
    ] {
        out.push((Aabb::from_center_size(at_, size), Made::Rib));
    }

    // and the ribs between the two long runs of it, evenly over what the
    // border frames rather than over the room: the frame is what they land
    // on, so it is the frame they divide
    let run = two - one;
    let bays = (run / RIB_STEP).round().max(2.0);

    for n in 1..(bays as usize) {
        let on = one + run * n as f32 / bays;

        out.push((
            Aabb::from_center_size(
                vec3(on, hung, (from + to) * 0.5),
                vec3(RIB, RIB_DOWN, to - from),
            ),
            Made::Rib,
        ));
    }

    out
}

/// The basin's inner faces, each as a middle, how far it reaches across and
/// down, and which way it looks.
///
/// Laid as quads and not as the boxes behind them: a cube's texture runs nought
/// to one on every face however big the face is, so a tiled texture on the
/// basin would be one tile four units across. A quad can be given its own
/// count.
pub fn lining(reaches: f32) -> Vec<(Vec3, Vec2, Vec3)> {
    let (middle, size, deep) = pool(reaches);
    let floor = middle.y + FREEBOARD;
    let (half_x, half_z) = (size.x * 0.5, size.y * 0.5);
    let down = deep + FREEBOARD;
    let proud = 0.006;

    vec![
        // the bottom, looking up
        (
            vec3(middle.x, floor - down + proud, middle.z),
            size,
            Vec3::Y,
        ),
        // and the four sides, each looking in across the water
        (
            vec3(middle.x - half_x + proud, floor - down * 0.5, middle.z),
            vec2(size.y, down),
            Vec3::X,
        ),
        (
            vec3(middle.x + half_x - proud, floor - down * 0.5, middle.z),
            vec2(size.y, down),
            Vec3::NEG_X,
        ),
        (
            vec3(middle.x, floor - down * 0.5, middle.z - half_z + proud),
            vec2(size.x, down),
            Vec3::Z,
        ),
        (
            vec3(middle.x, floor - down * 0.5, middle.z + half_z - proud),
            vec2(size.x, down),
            Vec3::NEG_Z,
        ),
    ]
}

/// Where the urns stand, where the sconces hang and where the fountain is.
///
/// Apart from the boxes, because these are thrown on a wheel rather than sawn.
/// Boxes are what the cellar's barrels and bottles were before anybody turned
/// them, and Jake read them off as placeholders both times.
pub fn urns(reaches: f32) -> Vec<Vec3> {
    let middle = at(reaches);
    let far_side = near(reaches) + SPAN;
    let floor = floor();

    [-1.0f32, 1.0]
        .iter()
        .map(|across| {
            vec3(
                middle.x + across * (DEEP * 0.5 - PLINTH * 1.3),
                floor + PLINTH + URN_TALL * 0.5,
                far_side - PLINTH * 1.1,
            )
        })
        .collect()
}

pub fn fountain(reaches: f32) -> Vec3 {
    vec3(
        at(reaches).x,
        floor() + BASIN_UP,
        near(reaches) + SPAN - PIER_OUT - BASIN.z * 0.5,
    )
}

/// An urn: a foot, a belly, a neck and a lip, turned about its own axis.
///
/// Two sided, because an urn is open at the top and the inside of the far wall
/// is what you see looking into one. Culled it is a hole with nothing in it.
pub fn urn_mesh() -> blitzkit::mesh::MeshData {
    cellar::turned(26, 28, |v| {
        let wide = if v < 0.07 {
            // the foot, tapering in to the stem
            0.56 - v / 0.07 * 0.16
        } else if v < 0.74 {
            let t = (v - 0.07) / 0.67;

            // the belly, fullest a third of the way up and closing to the neck
            0.4 + (t * std::f32::consts::PI).sin() * 0.6 - t * 0.36
        } else {
            let t = (v - 0.74) / 0.26;

            // and the lip, which flares
            0.44 + t * t * 0.3
        };

        (v - 0.5, wide)
    })
    .two_sided()
}

/// A sconce: a bowl that opens upward, which is what throws light at a ceiling.
/// A pool light: a short bezel with a lens doming out of it. Spec 0082.
///
/// **Turned, like everything else round in this building.** A disc stood on
/// a wall is a sticker; what says a light is set into something is the ring
/// of shadow round the rim of the thing it is set into.
///
/// Built along its own y like every profile here and stood on its side
/// where it is drawn, because the wall it goes in is vertical. Two-sided
/// for the reason the sconce is: it is an open shell, and the far wall of
/// one is a triangle wound away from you.
pub fn pool_lens_mesh() -> blitzkit::mesh::MeshData {
    cellar::turned(18, 10, |v| {
        let out = if v < 0.34 {
            1.0
        } else {
            let t = (v - 0.34) / 0.66;

            (1.0 - t * t).max(0.0).sqrt()
        };

        (v - 0.5, out)
    })
    .two_sided()
}

pub fn sconce_mesh() -> blitzkit::mesh::MeshData {
    cellar::turned(20, 12, |v| {
        let wide = 0.3 + (v * std::f32::consts::FRAC_PI_2).sin() * 0.7;

        (v - 0.5, wide)
    })
    .two_sided()
}

/// The stream from the spout: a tube open at both ends, necking in as it goes.
///
/// Its own mesh because the nearest one to hand was the candles', and that is
/// `lidded`: it spends the first and last tenth of itself closing to a point,
/// so the fountain poured a pencil. Water falling necks in as it speeds up,
/// which is what makes a thread of it read as falling rather than hanging.
/// How fast the ripples run down it, how far apart they are, and how deep.
///
/// A thread of water wavering from side to side is a wobbly rod: nothing about
/// it moves the way it is pointing. What says flowing is motion along the
/// thread, so the ripples travel down it, and the mesh is rebuilt every frame
/// to carry them. Spec 0042 of the engine is what makes that cost nothing.
pub const RUNS_DOWN: f32 = 2.6;
pub const BEADS: f32 = 13.0;
pub const BEADED: f32 = 0.16;

pub fn stream_mesh(since: f32) -> blitzkit::mesh::MeshData {
    cellar::turned(12, 36, |v| {
        // necking in as it speeds up, with the beads a falling thread breaks
        // into running down it
        let thin = 1.0 - v * 0.42;
        let bead = ((v * BEADS - since * RUNS_DOWN) * std::f32::consts::TAU).sin();

        (0.5 - v, thin * (1.0 + bead * BEADED * v))
    })
    .two_sided()
}

/// The splash where it lands: how wide the ring is and how it beats.
pub const SPLASH: f32 = 0.19;
pub const SPLASHES: f32 = 3.1;

/// How wide the splash ring is now, which pulses rather than holding still.
pub fn splash(since: f32) -> f32 {
    let beat = (since * SPLASHES).fract();

    SPLASH * (0.45 + beat * 0.9)
}

/// And how much of it there is, which fades as it spreads.
pub fn splashed(since: f32) -> f32 {
    let beat = (since * SPLASHES).fract();

    (1.0 - beat) * 0.5
}

/// The water standing in the basin, which is round because the basin is.
pub fn dish_mesh() -> blitzkit::mesh::MeshData {
    cellar::turned(24, 3, |v| (0.0, v))
}

/// The fountain's basin, a half bowl against the wall.
pub fn basin_mesh() -> blitzkit::mesh::MeshData {
    cellar::turned(24, 14, |v| {
        let wide = (v * std::f32::consts::FRAC_PI_2).sin() * 0.94 + 0.06;

        (v - 0.5, wide)
    })
    .two_sided()
}

/// The tiling and the fittings: everything that makes this a bath house rather
/// than a plastered box with water in it.
///
/// None of it is solid. A dado a hand's depth proud of a wall you cannot walk
/// into anyway is a collider for nothing, and every one of these boxes would be
/// another thing for somebody to get wedged behind.
/// Whether a piece of the walls' dressing stands in the sauna rather than
/// behind it.
///
/// **Its outside, not the air it holds.** Spec 0223. Asked of the inner
/// air, a pier standing `PIER_OUT` proud of the stairwell's wall has its
/// face in exactly the plane of the sauna's back timber, overlaps it by
/// nothing at all, and passes: two exposed faces in one plane, which showed
/// as a pale strip hanging the full height of the back wall in the picture
/// Jake sent on 2026-12-09. Grown by the sauna's own wall, the dressing
/// stops at its outside and the question does not arise.
pub fn in_the_sauna(reaches: f32, piece: &Aabb) -> bool {
    let box_ = sauna(reaches);
    let grown = box_.size() * 0.5 + Vec3::splat(crate::room::THICK);
    let round = Aabb::new(box_.center() - grown, box_.center() + grown);

    (piece.max.min(round.max) - piece.min.max(round.min)).min_element() > 1e-3
}

/// A run of wall dressing, in the pieces the sauna leaves of it.
///
/// A pier is short enough to leave out. A dado, its band, the cornice and
/// the tiling run the whole wall, so they are cut instead and carry on past.
pub fn cut_round_the_sauna(reaches: f32, at: Vec3, size: Vec3, along: bool) -> Vec<(Vec3, Vec3)> {
    let piece = Aabb::from_center_size(at, size);

    if !in_the_sauna(reaches, &piece) {
        return vec![(at, size)];
    }

    let box_ = sauna(reaches);
    let grown = box_.size() * 0.5 + Vec3::splat(crate::room::THICK);
    let round = Aabb::new(box_.center() - grown, box_.center() + grown);
    let (lo, hi) = (piece.min, piece.max);
    let (ends, blocked) = match along {
        true => ((lo.x, hi.x), (round.min.x, round.max.x)),
        false => ((lo.z, hi.z), (round.min.z, round.max.z)),
    };

    [
        (ends.0, blocked.0.clamp(ends.0, ends.1)),
        (blocked.1.clamp(ends.0, ends.1), ends.1),
    ]
    .iter()
    .copied()
    .filter(|(from, to)| to - from > 1e-3)
    .map(|(from, to)| {
        let middle = (from + to) * 0.5;

        match along {
            true => (vec3(middle, at.y, at.z), vec3(to - from, size.y, size.z)),
            false => (vec3(at.x, at.y, middle), vec3(size.x, size.y, to - from)),
        }
    })
    .collect()
}

/// The four walls of the baths, each as its face, which way it looks, and
/// the run along it. The near one is in two pieces because the way through
/// is in it.
///
/// **Said once**, because the dressing and the tiling are both laid on
/// these and two lists of one wall would come apart the first time a door
/// moved.
pub fn wall_runs(reaches: f32) -> Vec<(Vec3, Vec3, f32, f32)> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let back = foot - DEEP;
    let far_side = side + SPAN;
    let door = doorway(reaches);

    vec![
        // the runs along z start at the near wall's own face and not at the
        // wall behind it, so a dado stops in the corner rather than running
        // into the skin it meets there
        (vec3(back, 0.0, 0.0), Vec3::X, side + SKIN, far_side),
        (vec3(foot, 0.0, 0.0), Vec3::NEG_X, side + SKIN, far_side),
        (vec3(0.0, 0.0, far_side), Vec3::NEG_Z, back, foot),
        // the near wall's face is this room's own skin over the cellar's
        // stone, so the tiling starts outside that and not on the stone
        (
            vec3(0.0, 0.0, side + SKIN),
            Vec3::Z,
            back,
            door.x - DOOR * 0.5,
        ),
        (
            vec3(0.0, 0.0, side + SKIN),
            Vec3::Z,
            door.x + DOOR * 0.5,
            foot,
        ),
    ]
}

/// How far the tiling stands off the wall it is laid on.
///
/// **Laid on it and not in it**, the same rule the floor's border and the
/// tub's border are both under, and for the same reason: a quad in the
/// plane of the wall is two faces in one plane and speckles. Well under
/// `PIER_OUT`, so the piers and the dado still stand in front of it.
pub const FACING_PROUD: f32 = 0.006;

/// Where the wall tiling goes: a quad on each run of wall, between the band
/// over the dado and the cornice, as a middle, a size along and up, and the
/// axis the wall lies on.
///
/// **The axis it lies on, not the way it faces**, which is the convention
/// `lining` is already read with and is the opposite of what it sounds
/// like: the turn built from it in `main` takes a plane looking up and
/// lands its face on the far side. Written the way it sounds, all five
/// quads drew and none of them was visible, with no complaint from
/// anywhere, because what was on screen was their backs.
///
/// **Because a wall of one flat colour reads as polish.** Jake, twice, on
/// 2026-12-10: the walls look highly reflective. The first read was the
/// specular, and it was wrong; rendered with the specular at exactly nought
/// the wall looked the same. What says tile is the tile, and the only tiled
/// surface in this room was the pool's own lining.
pub fn facing(reaches: f32) -> Vec<(Vec3, Vec2, Vec3)> {
    let floor = floor();
    let from = floor + DADO + BAND;
    let to = floor + TALL - CORNICE;
    let tall = to - from;
    let mut out = Vec::new();

    if tall <= 1e-3 {
        return out;
    }

    for (face, looks, starts, ends) in wall_runs(reaches) {
        if ends - starts <= 1e-3 {
            continue;
        }

        let along = looks.z.abs() > 0.5;
        let middle = (starts + ends) * 0.5;
        let run = ends - starts;
        let at = match along {
            true => vec3(middle, (from + to) * 0.5, face.z + looks.z * FACING_PROUD),
            false => vec3(face.x + looks.x * FACING_PROUD, (from + to) * 0.5, middle),
        };
        // a flat box standing in for the quad, so the sauna cuts it the way
        // it cuts everything else on these walls
        let size = match along {
            true => vec3(run, tall, FACING_PROUD),
            false => vec3(FACING_PROUD, tall, run),
        };

        for (at, size) in cut_round_the_sauna(reaches, at, size, along) {
            let run = match along {
                true => size.x,
                false => size.z,
            };

            out.push((at, vec2(run, tall), -looks));
        }
    }

    out
}

pub fn fittings(reaches: f32) -> Vec<(Aabb, Made)> {
    let foot = cellar::stair_foot();
    let side = near(reaches);
    let floor = floor();
    let back = foot - DEEP;
    let far_side = side + SPAN;
    let mut out = Vec::new();
    let walls = wall_runs(reaches);

    // **Nothing of the wall's articulation where the sauna stands.** A pier
    // is ten centimetres of stone proud of the wall, and the sauna's far
    // side has no timber of its own: spec 0220 built it against the room's
    // end wall to fit the slot at all. So a pier on that wall stands inside
    // the sauna rather than behind it, and being the room's full height it
    // runs on up through the roof. Jake, 2026-12-09: *clipping in the
    // sauna.* The floor's border below already steps round it for exactly
    // this reason.
    // **Its outside, not the air it holds.** Spec 0223. Asked of the inner
    // air, a pier standing `PIER_OUT` proud of the stairwell's wall has its
    // face in exactly the plane of the sauna's back timber, overlaps it by
    // nothing at all, and passes: two exposed faces in one plane, which
    // showed as a pale strip hanging the full height of the back wall in
    // the picture Jake sent on 2026-12-09. Grown by the sauna's own wall,
    // the dressing stops at its outside and the question does not arise.
    //
    // Safe to grow here and nowhere else: this box is asked only of the
    // dado, the band, the cornice and the piers below. The room's own walls
    // touch the sauna by design and are not built in this loop.
    let stands_inside = |piece: &Aabb| in_the_sauna(reaches, piece);
    let cut_short =
        |at: Vec3, size: Vec3, along: bool| cut_round_the_sauna(reaches, at, size, along);

    for (face, looks, from, to) in walls {
        if to - from <= 1e-3 {
            continue;
        }
        let along = looks.z.abs() > 0.5;
        let middle = (from + to) * 0.5;
        let run = to - from;

        // the dado, the border over it, and the cornice under the ceiling
        for (up, deep, out_by, made) in [
            (DADO * 0.5, DADO, PIER_OUT * 0.5, Made::Dado),
            (DADO + BAND * 0.5, BAND, PIER_OUT * 0.75, Made::Band),
            (TALL - CORNICE * 0.5, CORNICE, PIER_OUT, Made::Band),
        ] {
            let at = if along {
                vec3(middle, floor + up, face.z + looks.z * out_by * 0.5)
            } else {
                vec3(face.x + looks.x * out_by * 0.5, floor + up, middle)
            };
            let size = if along {
                vec3(run, deep, out_by)
            } else {
                vec3(out_by, deep, run)
            };

            for (at, size) in cut_short(at, size, along) {
                out.push((Aabb::from_center_size(at, size), made));
            }
        }

        // and the piers, which are what stops a long wall reading as one slab
        let piers = ((run / PIER_STEP).round() as usize).max(1);

        for n in 0..piers {
            let step = (n as f32 + 0.5) / piers as f32;
            let on = from + run * step;
            if run < PIER * 3.0 {
                break;
            }

            let at = if along {
                vec3(
                    on,
                    floor + (TALL - CORNICE) * 0.5,
                    face.z + looks.z * PIER_OUT * 0.5,
                )
            } else {
                vec3(
                    face.x + looks.x * PIER_OUT * 0.5,
                    floor + (TALL - CORNICE) * 0.5,
                    on,
                )
            };
            let size = if along {
                vec3(PIER, TALL - CORNICE, PIER_OUT)
            } else {
                vec3(PIER_OUT, TALL - CORNICE, PIER)
            };

            let piece = Aabb::from_center_size(at, size);

            if stands_inside(&piece) {
                continue;
            }

            out.push((piece, Made::Pier));
        }
    }

    // the border laid into the floor, as four runs round the room
    // laid on the floor and not half into it: centred on the floor's own top
    // the border sinks half its thickness into the tiles, and the two fight
    let laid = floor + 0.01;
    // the border frames the open floor, so it starts past the sauna rather than
    // running under it: laid to the room alone it crossed the timber and the
    // two fought along three units of it
    //
    // **On whichever end the sauna stands, which used to be assumed.** This
    // read `(back + INLAY_IN).max(box_.max.x + INLAY_IN)`, which pulls the
    // run clear of a sauna at the back of the room and does nothing at all
    // for one at the front. Spec 0201 moved the sauna to the corner by the
    // cellar door, and the border's run started half a metre outside the
    // east wall and ran backwards.
    let box_ = sauna(reaches);
    let (mut one, mut two) = (back + INLAY_IN, foot - INLAY_IN);

    if box_.center().x < (back + foot) * 0.5 {
        one = one.max(box_.max.x + INLAY_IN);
    } else {
        two = two.min(box_.min.x - INLAY_IN);
    }
    let (three, four) = (side + INLAY_IN, far_side - INLAY_IN);
    // the runs across stop between the runs along rather than crossing them.
    // Crossing, the border meets itself twice over at every corner and lays
    // two tops in one plane four times round the room, which is the same
    // fault the ceiling's own border was caught with by test.
    let (ends, far_end) = (three + INLAY * 0.5, four - INLAY * 0.5);
    for (at, size) in [
        (
            vec3((one + two) * 0.5, laid, three),
            vec3(two - one, 0.02, INLAY),
        ),
        (
            vec3((one + two) * 0.5, laid, four),
            vec3(two - one, 0.02, INLAY),
        ),
        (
            vec3(one, laid, (ends + far_end) * 0.5),
            vec3(INLAY, 0.02, far_end - ends),
        ),
        (
            vec3(two, laid, (ends + far_end) * 0.5),
            vec3(INLAY, 0.02, far_end - ends),
        ),
    ] {
        out.push((Aabb::from_center_size(at, size), Made::Inlay));
    }

    // the brackets the sconces sit on, and the spout over the fountain. The
    // bowls themselves are turned and drawn from `sconces` and `fountain`: a
    // bowl is not a box, and a box is what a placeholder looks like.
    for at in sconces(reaches) {
        out.push((
            Aabb::from_center_size(
                vec3(at.x, at.y - SCONCE.y * 0.6, at.z),
                vec3(0.06, 0.26, 0.06),
            ),
            Made::Brass,
        ));
    }

    let fountain = fountain(reaches);
    out.push((
        Aabb::from_center_size(
            vec3(fountain.x, fountain.y + 0.5, fountain.z - SPOUT * 0.5),
            vec3(SPOUT, SPOUT, SPOUT * 4.0),
        ),
        Made::Brass,
    ));
    out.push((
        Aabb::from_center_size(
            vec3(fountain.x, fountain.y + 0.78, fountain.z + 0.04),
            vec3(0.5, 0.56, 0.12),
        ),
        Made::Cut,
    ));

    // the plinths the urns stand on
    for urn in urns(reaches) {
        out.push((
            Aabb::from_center_size(
                vec3(urn.x, floor + PLINTH * 0.5, urn.z),
                vec3(PLINTH, PLINTH, PLINTH),
            ),
            Made::Cut,
        ));
    }

    // and a seat along the near wall, between the door and the sauna
    let (seat, long) = seat(reaches);

    // a slab with a moulding under its edge, which is what stone furniture is
    out.push((Aabb::from_center_size(seat, long), Made::Cut));
    out.push((
        Aabb::from_center_size(
            seat - Vec3::Y * SEAT_THICK,
            vec3(long.x - 0.14, SEAT_THICK * 0.7, SEAT_DEEP - 0.1),
        ),
        Made::Band,
    ));
    for across in [-1.0f32, 1.0] {
        out.push((
            Aabb::from_center_size(
                vec3(
                    seat.x + across * (long.x * 0.5 - 0.12),
                    floor + SEAT_UP * 0.5,
                    seat.z,
                ),
                vec3(0.16, SEAT_UP, SEAT_DEEP * 0.8),
            ),
            Made::Cut,
        ));
    }

    out
}

/// Everything in the room you can walk into.
pub fn solid(reaches: f32) -> Vec<Aabb> {
    let mut out: Vec<Aabb> = built(reaches).into_iter().map(|(box_, _)| box_).collect();

    // and the thing that holds a body up in the water, which is solid and is
    // not built: `built` is what the room draws.
    out.push(afloat(reaches));
    out.extend(rail_boxes(reaches));
    out
}

/// Writes a square of greys to `path` as a BMP, for looking at.
///
/// **Because the only way to see what a painter paints is to look at
/// it.** Four rounds of foam work guessed at `foam_face` from the frames
/// it ended up in, and the last two guesses were wrong in a way one
/// glance would have settled. Each of those rounds added a scaffold test
/// to dump it and deleted it again, so the next round started blind.
///
/// **A BMP and not a PNG.** `image` is a build dependency here, for
/// shrinking the cabinet screenshots, and is not linked into the binary
/// or the tests. A BMP is a 54 byte header and the rows backwards, so it
/// costs a dependency of nothing. `sips` converts it.
#[cfg(test)]
fn dump_greys(path: &str, wide: usize, greys: &[u8]) {
    let line = wide * 3;
    let pad = (4 - line % 4) % 4;
    let body = (line + pad) * wide;
    let mut out: Vec<u8> = Vec::with_capacity(54 + body);

    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + body) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(wide as i32).to_le_bytes());
    out.extend_from_slice(&(wide as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());

    for one in [0u32, body as u32, 2835, 2835, 0, 0] {
        out.extend_from_slice(&one.to_le_bytes());
    }

    // backwards, because a BMP of a positive height starts at the bottom
    for y in (0..wide).rev() {
        for x in 0..wide {
            let one = greys[y * wide + x];

            out.extend_from_slice(&[one, one, one]);
        }

        out.extend(std::iter::repeat_n(0, pad));
    }

    std::fs::write(path, out).unwrap_or_else(|e| panic!("could not write {}: {}", path, e));
}

#[cfg(test)]
mod shaped {
    use super::*;

    /// Spec 0240: the crust is drawn see-through, so a texel its band
    /// catches part way is blended and not thrown at the cutout.
    ///
    /// **Asked of the engine and not of the number.** What decides is
    /// `Instance::is_translucent`, which is any alpha short of full, so
    /// this builds the instance the game builds and asks it.
    #[test]
    fn the_crust_is_drawn_see_through() {
        let drawn = blitzkit::renderer::scene::Instance::new(
            &blitzkit::mesh::Transform::default(),
            skin_tint(),
            crate::aim::DULL,
        );

        assert!(
            drawn.is_translucent(),
            "the crust is pushed at alpha {}, which the engine draws as a \
             cutout: every texel a band catches part way comes out black",
            skin_tint().w
        );
        assert!(
            skin_tint().w > 0.95,
            "the crust is only {} solid, and foam is not see-through",
            skin_tint().w
        );
    }

    /// And the thinnest band leaves the skin as a sheen with the caps
    /// standing in it, rather than as a sheet.
    ///
    /// The negative control is [`FACE_SKIN`] raised past the band's whole
    /// cut, at and over, where the skin comes through at its full
    /// thickness and the shoreline is a sheet again.
    #[test]
    fn the_shoreline_is_caps_in_a_sheen() {
        let cut = foam_cut(FOAM_BANDS.len() - 1);
        let through = |alpha: f32| ((alpha - cut.at) / cut.over).clamp(0.0, 1.0);

        assert!(
            through(FACE_SKIN) < 0.35,
            "the skin alone comes through the thinnest band at {:.2}, which \
             is a sheet and not a sheen",
            through(FACE_SKIN)
        );
        assert!(
            through(1.0) > 0.5,
            "a whole cap comes through the thinnest band at only {:.2}, so \
             there is nothing standing in the sheen",
            through(1.0)
        );
    }
}

#[cfg(test)]
mod faces {
    use super::*;

    /// Writes the crust's paint and the net on the walls where `FACES_TO`
    /// says, as `<there>/foam-lit.bmp`, `foam-alpha.bmp` and
    /// `caustic-lit.bmp`.
    ///
    /// Ignored, because it writes files and answers no question on its
    /// own:
    ///
    /// ```text
    /// FACES_TO=/tmp cargo test --release --bin xanadu the_faces -- --ignored --nocapture
    /// ```
    ///
    /// **`--nocapture` and not without it.** The harness eats both of a
    /// test's streams otherwise, so the line below saying where the files
    /// went never reaches anybody and the run reads as having done
    /// nothing. Jake ran the command as it was first written down on
    /// 2026-12-09 and got a passing test and no word of three files.
    #[test]
    #[ignore]
    fn the_faces_as_pictures() {
        let Ok(there) = std::env::var("FACES_TO") else {
            eprintln!("set FACES_TO to a folder to write them");
            return;
        };

        let many = FACE_TEXELS as usize;
        let bubbles = Bubbles::at_moment(12.0);
        let mut lit = Vec::with_capacity(many * many);
        let mut through = Vec::with_capacity(many * many);

        for y in 0..many {
            for x in 0..many {
                let (one, solid) = face_at(&bubbles, x, y);

                lit.push(one);
                through.push(solid);
            }
        }

        dump_greys(&format!("{}/foam-lit.bmp", there), many, &lit);
        dump_greys(&format!("{}/foam-alpha.bmp", there), many, &through);

        let wide = CAUSTIC_TEXELS as usize;
        let mut net = Vec::with_capacity(wide * wide);

        for y in 0..wide {
            for x in 0..wide {
                let (one, _) = caustic_at(x as f32 / wide as f32, y as f32 / wide as f32, 12.0);

                net.push((one * 255.0) as u8);
            }
        }

        dump_greys(&format!("{}/caustic-lit.bmp", there), wide, &net);

        eprintln!("wrote three faces to {}", there);
    }
}

#[cfg(test)]
mod basin_glow {
    use super::*;

    /// **The discs they throw on the ceiling have to overlap.**
    ///
    /// The pool's lamps reached 3 m and sat half a metre over a floor
    /// with a 4 m ceiling, so they never touched it at all: Jake,
    /// 2026-12-09, *the ceiling above the hottub looks good but the pool
    /// should have the same treatment.* The pool's numbers were fitted
    /// when it was eight by five, spec 0201 made it twenty-five by fifty,
    /// and the tub's half of the same question was fixed by spec 0214
    /// without the pool's.
    ///
    /// Negative control: `GLOW_RANGE` back to 3.0 and both basins fail on
    /// the reach; `GLOW_STEP` to 14.0 and both fail on the gap.
    #[test]
    fn a_lamp_over_either_basin_lights_the_ceiling_without_leaving_a_gap() {
        let up = TALL - FREEBOARD - GLOW_UP;

        assert!(
            GLOW_RANGE > up,
            "a lamp reaches {:.1} m and the ceiling is {:.2} over it, so it never touches it",
            GLOW_RANGE,
            up
        );

        // the disc one throws up there, which is the circle its sphere of
        // light cuts out of the ceiling
        let disc = (GLOW_RANGE * GLOW_RANGE - up * up).sqrt();

        assert!(
            GLOW_STEP < disc * 2.0,
            "they stand {:.1} m apart and each lights {:.2} m of ceiling across, so there is dark between them",
            GLOW_STEP,
            disc * 2.0
        );
    }

    /// **And both basins are on it.** Two accounts of one grid came apart
    /// over three specs without anything being able to see it.
    #[test]
    fn both_basins_take_the_same_grid() {
        let (_, size, _) = pool(9.0);
        let (_, wide, _) = tub(9.0);

        let wanted = |x: f32, y: f32| {
            (x / GLOW_STEP).round().max(1.0) as usize * (y / GLOW_STEP).round().max(1.0) as usize
        };

        assert_eq!(glow(9.0).len(), wanted(size.x, size.y), "the pool's grid");
        assert_eq!(tub_glow(9.0).len(), wanted(wide, wide), "the tub's grid");
    }
}

#[cfg(test)]
mod caustics {
    use super::*;

    /// The light of one row of the net, averaged, as it lands on the wall.
    fn row(v: f32, since: f32) -> f32 {
        let many = CAUSTIC_TEXELS as usize;
        let sum: f32 = (0..many)
            .map(|x| {
                let (lit, reach) = caustic_at(x as f32 / many as f32, v, since);
                lit * reach
            })
            .sum();

        sum / many as f32
    }

    /// Got backwards twice on 2026-12-09, each time costing a render to
    /// see, because the picture's first row is the sheet's top and reads
    /// like its bottom. Negative control: `v.powf` back to
    /// `(1.0 - v).powf` and this fails on the first assert.
    #[test]
    fn the_net_is_brightest_at_its_foot() {
        let foot = row(1.0, 12.0);
        let head = row(0.0, 12.0);

        assert!(
            foot > head * 8.0,
            "the foot of the net is {:.3} and its head {:.3}, which is not a wash dying as it climbs",
            foot,
            head
        );
        assert!(
            foot > 0.08,
            "the foot of the net averages {:.3} of one, which is nothing at all",
            foot
        );
    }

    /// **The threads stand clear of the wash, and most of the band is
    /// the wash.**
    ///
    /// This asked the opposite until 2026-12-09: that most of the wall be
    /// dark and a little of it bright, which is true of a caustic alone
    /// and false of a wall. Jake, on the net with nothing under it: *the
    /// walls are doing too much.* A pool lights a wall and then ripples
    /// it, so the band is a wash with movement riding on it, and what is
    /// worth holding is no longer the share that is bright but that the
    /// movement is still visible over the wash it rides on.
    ///
    /// The bound is 0.20 over the wash because the band as built measures
    /// 0.135 over it: `ridge` is a continuous field, so even the dark
    /// between two threads carries a little light and the middle of the
    /// band never sits at the wash exactly.
    ///
    /// Negative control: `CAUSTIC_WASH` to 0.95 and the second assert
    /// fails; `CAUSTIC_SHARP` to 0.4 and the first does.
    #[test]
    fn the_threads_stand_clear_of_the_wash() {
        let many = CAUSTIC_TEXELS as usize;
        let mut all: Vec<f32> = Vec::with_capacity(many * many);

        for y in 0..many {
            for x in 0..many {
                all.push(caustic_at(x as f32 / many as f32, y as f32 / many as f32, 12.0).0);
            }
        }

        all.sort_by(f32::total_cmp);
        let middle = all[all.len() / 2];
        let top = all[all.len() * 95 / 100];

        assert!(
            middle < CAUSTIC_WASH + 0.20,
            "the middle of the band sits at {:.3} against a wash of {:.3}, so the threads have spread into a stain",
            middle,
            CAUSTIC_WASH
        );
        assert!(
            top > CAUSTIC_WASH + 0.35,
            "the brightest twentieth reaches {:.3} against a wash of {:.3}, so nothing rides on it",
            top,
            CAUSTIC_WASH
        );
    }

    /// Spec 0264, and spec 0268 for the sauna taken out of it.
    ///
    /// **Sampled rather than counted.** The first version of this counted
    /// the sheets on a wall and allowed one, which is what 0264 built and
    /// what 0268 had to stop being true: the wall the sauna stands against
    /// carries three now, round the sauna and over its roof. A count says
    /// nothing about where the net actually is, so this asks the wall
    /// itself, point by point: lit everywhere a bather can see, dark
    /// everywhere the sauna stands.
    ///
    /// Its control is either half on its own. Painting the sauna fails the
    /// second half, which is the fault Jake reported, and cutting the
    /// whole height out fails the first, on the band over the roof.
    #[test]
    fn a_wall_is_netted_everywhere_but_behind_the_sauna() {
        let foot = cellar::stair_foot();
        let side = near(9.0);
        let sheets = caustic_sheets(9.0);
        let up = floor();
        let hut = sauna(9.0);
        let mut bare = Vec::new();
        let mut painted = Vec::new();

        for (plane, runs_along_x, from_along, to_along) in [
            (foot, false, side + SKIN, side + SPAN),
            (foot - DEEP, false, side + SKIN, side + SPAN),
            (side + SKIN, true, foot - DEEP, foot),
            (side + SPAN, true, foot - DEEP, foot),
        ] {
            // the sheets on this wall, each as the rectangle it covers
            let here: Vec<(f32, f32, f32, f32)> = sheets
                .iter()
                .filter(|sheet| {
                    sheet.vertices.iter().all(|one| {
                        let at = match runs_along_x {
                            false => one.position[0],
                            true => one.position[2],
                        };

                        (at - plane).abs() <= CAUSTIC_OFF + 1e-4
                    })
                })
                .map(|sheet| {
                    let along: Vec<f32> = sheet
                        .vertices
                        .iter()
                        .map(|one| match runs_along_x {
                            false => one.position[2],
                            true => one.position[0],
                        })
                        .collect();
                    let high: Vec<f32> = sheet.vertices.iter().map(|one| one.position[1]).collect();
                    let lo = |v: &Vec<f32>| v.iter().copied().fold(f32::INFINITY, f32::min);
                    let hi = |v: &Vec<f32>| v.iter().copied().fold(f32::NEG_INFINITY, f32::max);

                    (lo(&along), hi(&along), lo(&high), hi(&high))
                })
                .collect();

            // a hundred and one points along the wall by twenty-one up it,
            // nudged off every edge so a sample never lands on a seam
            for step in 0..=100 {
                for rise in 0..=20 {
                    let along = from_along + (to_along - from_along) * (step as f32 + 0.5) / 101.0;
                    let high = up + CAUSTIC_UP * (rise as f32 + 0.5) / 21.0;
                    let lit = here.iter().any(|&(lo, hi, foot_, top)| {
                        lo <= along && along <= hi && foot_ <= high && high <= top
                    });
                    let in_the_hut = hut.min.y <= high
                        && high <= hut.max.y
                        && match runs_along_x {
                            false => {
                                hut.min.x <= plane
                                    && plane <= hut.max.x
                                    && hut.min.z <= along
                                    && along <= hut.max.z
                            }
                            true => {
                                hut.min.z <= plane
                                    && plane <= hut.max.z
                                    && hut.min.x <= along
                                    && along <= hut.max.x
                            }
                        };

                    match (lit, in_the_hut) {
                        (false, false) => bare.push((plane, along, high)),
                        (true, true) => painted.push((plane, along, high)),
                        _ => {}
                    }
                }
            }
        }

        assert!(
            bare.is_empty(),
            "{}",
            format_args!(
                "{} points of wall a bather can see carry no net, the first \
                 at {:?}, so the net ends in a line drawn across lit tile",
                bare.len(),
                bare.first()
            )
        );
        assert!(
            painted.is_empty(),
            "{}",
            format_args!(
                "{} points inside the sauna carry the pool's net, the first \
                 at {:?}, and the sauna is a different room with no water \
                 in it",
                painted.len(),
                painted.first()
            )
        );
    }

    /// **Off the wall, on the room's side of it.** Two faces in one
    /// plane fight, and this room has lost that argument four times.
    ///
    /// Every wall a basin reaches, which is all four: both long walls
    /// take both basins, and each end wall takes the basin at its own
    /// end. Negative control, measured: `CAUSTIC_REACH` to 4.5 and the
    /// two end walls drop out, leaving the net on two.
    #[test]
    fn every_sheet_stands_clear_of_its_wall_and_inside_the_room() {
        let foot = cellar::stair_foot();
        let side = near(9.0);
        let sheets = caustic_sheets(9.0);

        // every wall a basin reaches carries net, in one piece or in
        // several: spec 0268 cuts the sauna out of the one it stands
        // against. Which stretches are covered is
        // `a_wall_is_netted_everywhere_but_behind_the_sauna`'s question.
        //
        // **Keyed on the plane the sheet lies in**, which is the one of x
        // and z that every corner of it shares. Keyed on a corner's x and
        // z together, three pieces of one wall read as three walls, and
        // the count passed at a reach that had dropped two of them.
        let walls: std::collections::BTreeSet<String> = sheets
            .iter()
            .map(|sheet| {
                let xs: Vec<f32> = sheet.vertices.iter().map(|one| one.position[0]).collect();
                let flat_in_x = xs.iter().all(|one| (one - xs[0]).abs() < 1e-3);

                match flat_in_x {
                    true => format!("x {:.2}", xs[0]),
                    false => format!("z {:.2}", sheet.vertices[0].position[2]),
                }
            })
            .collect();

        assert_eq!(
            walls.len(),
            4,
            "{}",
            format_args!(
                "the net is on {} walls rather than the four a basin \
                 reaches, in {} pieces: {:?}",
                walls.len(),
                sheets.len(),
                walls
            )
        );

        for (n, sheet) in sheets.iter().enumerate() {
            // **Its own wall and not the nearest one, since spec 0264.** A
            // sheet runs its wall end to end now, so two of its corners sit
            // exactly on the plane of the wall it runs into. Measured
            // against whichever plane is nearest, that corner stands
            // nothing off a wall and the check fails on a sheet that is
            // exactly where it should be.
            //
            // A sheet is flat, so one of its two level axes does not vary,
            // and that one names the wall it is on.
            let x: Vec<f32> = sheet.vertices.iter().map(|one| one.position[0]).collect();
            let flat_in_x = x.iter().all(|one| (one - x[0]).abs() < 1e-4);

            let (mine, planes) = match flat_in_x {
                true => (x[0], [foot, foot - DEEP]),
                false => (sheet.vertices[0].position[2], [side + SKIN, side + SPAN]),
            };

            let off = planes
                .iter()
                .map(|one| (mine - one).abs())
                .fold(f32::INFINITY, f32::min);

            assert!(
                (off - CAUSTIC_OFF).abs() < 1e-4,
                "sheet {} stands {:.4} m off its own wall rather than {:.4}",
                n,
                off,
                CAUSTIC_OFF
            );

            for one in &sheet.vertices {
                let (x, z) = (one.position[0], one.position[2]);
                // a tenth of a millimetre is the rounding on a room 33 by
                // 84, not a sheet poking out of it
                let slack = 1e-4;

                assert!(
                    x > foot - DEEP - slack
                        && x < foot + slack
                        && z > side + SKIN - slack
                        && z < side + SPAN + slack,
                    "sheet {} is at {:.2} {:.2}, which is outside the room",
                    n,
                    x,
                    z
                );
            }
        }
    }

    /// **And each one faces the room.** A triangle wound away from you is
    /// drawn nowhere at all, and with two walls both facing across the
    /// same axis the winding was a guess that happened to come up right.
    #[test]
    fn every_sheet_is_wound_the_way_it_faces() {
        for (n, sheet) in caustic_sheets(9.0).iter().enumerate() {
            let at = |i: usize| {
                let one = sheet.vertices[sheet.indices[i] as usize].position;
                vec3(one[0], one[1], one[2])
            };
            let face = sheet.vertices[0].normal;
            let looks = vec3(face[0], face[1], face[2]);
            let wound = (at(1) - at(0)).cross(at(2) - at(0));

            assert!(
                wound.dot(looks) > 0.0,
                "sheet {} is wound away from the room it faces",
                n
            );
        }
    }

    /// **And the picture is not in step with the stonework.** Jake,
    /// 2026-12-09: *each wall panel seems to have its own.* The piers jut
    /// three times the sheet's standoff, so they cut the net into panels,
    /// and at 3.4 m a turn against their 4.2 every panel on a fifty metre
    /// wall carried the same turn and a quarter of the same small
    /// picture. Negative control: `CAUSTIC_TILE` back to 3.4 and both
    /// asserts fail.
    #[test]
    fn the_picture_is_not_in_step_with_the_piers() {
        // through a black box, both of them, because clippy will not have
        // an assert whose answer it can work out without running it
        let (turn, panel) = (
            std::hint::black_box(CAUSTIC_TILE),
            std::hint::black_box(PIER_STEP),
        );

        assert!(
            turn > panel * 1.5,
            "a turn of the picture covers {:.1} m against a panel's {:.1}, so a panel is the unit the eye sees",
            turn,
            panel
        );

        // how far the picture has moved on by the time the next pier
        // comes round, counted from whichever whole turn is nearest
        let step = panel / turn;
        let drift = (step - step.round()).abs();

        assert!(
            drift > 0.25,
            "each panel starts {:.3} of a turn from a whole one, so every panel shows nearly the same piece",
            drift
        );
    }

    /// **And it moves.** A caustic that holds still is wallpaper, which is
    /// the fault spec 0230 and spec 0231 were both about.
    ///
    /// **Over a quarter second and not over a cut, since spec 0263.** It
    /// used to look a cut ahead, which was a sixth of a second while the
    /// caustic was painted ten times a second and is a sixtieth now that
    /// it is painted sixty. Nothing of a net moves a tenth of its texels
    /// by three hundredths in a sixtieth of a second, and nothing should:
    /// that is what smooth means. What the test is for is the picture
    /// being alive at all, which is a question about time rather than
    /// about the schedule, so it asks over a span a person can watch.
    #[test]
    fn the_net_is_never_the_same_twice() {
        let many = CAUSTIC_TEXELS as usize;
        let later = 12.0 + 0.25;
        let mut moved = 0usize;

        for y in 0..many {
            for x in 0..many {
                let (u, v) = (x as f32 / many as f32, y as f32 / many as f32);

                if (caustic_at(u, v, 12.0).0 - caustic_at(u, v, later).0).abs() > 0.03 {
                    moved += 1;
                }
            }
        }

        let share = moved as f32 / (many * many) as f32;

        assert!(
            share > 0.10,
            "only {:.1}% of the net moved in a tick of it, which is a still picture",
            share * 100.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0382: no face of this room's walls lies in a face of the
    /// cellar's.
    ///
    /// The two rooms share the wall the door is cut through, so the shaft
    /// that goes down from the cellar runs inside the cellar's own wall for
    /// its first `THICK`. Starting it at `well().min.z`, which is that
    /// wall's near face, put the shaft's end face in the cellar's surface:
    /// two surfaces in one plane and both on show, which this engine
    /// resolves per pixel and per frame. Jake saw it as a sawtooth up the
    /// blue from behind the billiards table.
    ///
    /// Faces only where the boxes actually overlap in the other two axes.
    /// Two boxes meeting corner to corner share a plane and nothing else,
    /// and a rule that counted those would hold half the building.
    ///
    /// **And only faces that look the same way.** A floor that stops where
    /// a wall starts puts its far face against that wall's near face, and
    /// those two look away from each other: whichever you are standing on
    /// the side of, the other one is behind it. That is a joint, and this
    /// building is made of them. Two faces fight when they are both the
    /// near face or both the far one, which is the case the shaft's walls
    /// were.
    #[test]
    fn no_wall_of_this_room_lies_in_a_wall_of_the_cellar() {
        fn faces(b: &Aabb, axis: usize) -> [f32; 2] {
            match axis {
                0 => [b.min.x, b.max.x],
                1 => [b.min.y, b.max.y],
                _ => [b.min.z, b.max.z],
            }
        }

        fn laps(a: &Aabb, b: &Aabb, axis: usize) -> bool {
            let (x, y) = (faces(a, axis), faces(b, axis));

            x[0] < y[1] - 1e-3 && y[0] < x[1] - 1e-3
        }

        let reaches = 0.0;
        let stone: Vec<Aabb> = crate::cellar::built(reaches)
            .into_iter()
            .filter(|(_, made)| *made == crate::cellar::Made::Stone)
            .map(|(box_, _)| box_)
            .collect();
        let walls: Vec<Aabb> = built(reaches)
            .into_iter()
            .filter(|(_, made)| *made == Made::Wall)
            .map(|(box_, _)| box_)
            .collect();

        assert!(
            !stone.is_empty() && !walls.is_empty(),
            "nothing to compare: {} stone and {} walls",
            stone.len(),
            walls.len()
        );

        let mut shared = Vec::new();

        for one in &stone {
            for other in &walls {
                for axis in 0..3 {
                    let (across, along) = ((axis + 1) % 3, (axis + 2) % 3);

                    if !laps(one, other, across) || !laps(one, other, along) {
                        continue;
                    }

                    for which in 0..2 {
                        let (near, far) = (faces(one, axis)[which], faces(other, axis)[which]);

                        if (near - far).abs() < 1e-3 {
                            shared.push((axis, near, *one, *other));
                        }
                    }
                }
            }
        }

        assert!(
            shared.is_empty(),
            "{} faces of the baths lie in a face of the cellar's stone: {:?}",
            shared.len(),
            shared
        );
    }

    /// Spec 0082: every pool light is wholly under the water, and far
    /// enough under to still be under it when the water moves.
    ///
    /// **Because the lens is given a radius and sunk by a depth, and
    /// nothing made the two agree.** Raising the lights from 0.40 to 0.20
    /// put the top of a dome 0.44 across two centimetres above the still
    /// surface: a pool light standing out of the water. The fix was to
    /// narrow the lens, and this is what stops the next change to either
    /// number doing it again.
    ///
    /// **Under by a margin, not merely under.** The surface moves: the
    /// pool was measured reaching 0.082 above still before engine spec
    /// 0103 held it at the coping, and it drops about as far the other
    /// way. A lens four centimetres under is uncovered by an ordinary
    /// trough. `FREEBOARD` is the one number in this file that says how
    /// far the surface stands from where it is held, so it is the margin
    /// here too, and the engine bounds the rise rather than the fall so
    /// there is nothing tighter to ask.
    #[test]
    fn every_pool_light_is_under_the_water() {
        let (middle, _, _) = pool(REACHES);

        for (at, _) in pool_lights(REACHES) {
            let top = at.y + POOL_LENS;

            assert!(
                top < middle.y,
                "a pool light's lens reaches {:.3} and the still surface is at {:.3}, \
                 so it stands out of the water",
                top,
                middle.y
            );
            assert!(
                top < middle.y - FREEBOARD,
                "a pool light's lens reaches {:.3} and the still surface is at {:.3}, \
                 which is under it by {:.3} against a surface that moves {:.3}, so a \
                 trough uncovers it",
                top,
                middle.y,
                middle.y - top,
                FREEBOARD
            );
        }
    }

    /// Spec 0082: the tub's lights are under its water and inside its
    /// shell, which is the same question `every_pool_light_is_under_the_water`
    /// asks of the pool.
    ///
    /// **Both halves, because they fail differently.** A lens standing out
    /// of the water is a lamp on a shelf. A lens outside the shell is a
    /// lamp in the air beside the tub, lighting the room through a wall.
    #[test]
    fn every_tub_light_is_under_the_water_and_inside_the_shell() {
        let (at, wide, deep) = tub(REACHES);
        let lights = tub_lights(REACHES);

        // **A run and not two.** Spec 0214. Two was right for a tub 2.2
        // across and stayed when spec 0201 made it eighteen, so this
        // asks that the run is derived from the tub rather than listed.
        let want = ((wide - TUB_LEDGE * 2.0) / TUB_LAMP_STEP).round() as usize * 2;

        assert_eq!(
            lights.len(),
            want,
            "{} lights in a tub {} across, where its own straight runs at \
             one every {} come to {}",
            lights.len(),
            wide,
            TUB_LAMP_STEP,
            want
        );
        assert!(
            lights.len() > 2,
            "a tub {} across is lit by {} lamps, which is what a tub of 2.2 had",
            wide,
            lights.len()
        );

        for (light, _) in &lights {
            assert!(
                (light.z - at.z).abs() <= (wide - TUB_LEDGE * 2.0) * 0.5 + 1e-3,
                "a lamp stands {:.2} along a wall whose straight run is {:.2} \
                 either way, so it is in the corner where two walls meet",
                (light.z - at.z).abs(),
                (wide - TUB_LEDGE * 2.0) * 0.5
            );
        }

        for (light, side) in lights.iter().copied() {
            let top = light.y + TUB_LENS;
            let water = at.y - TUB_FREEBOARD;

            assert!(
                top < water,
                "a tub light's lens reaches {:.3} and the water stands at {:.3}, so the lens is out of it",
                top,
                water
            );
            assert!(
                top < water - TUB_FREEBOARD * 0.5,
                "a tub light's lens is only {:.3} under a surface that is blown, so a trough uncovers it",
                water - top
            );
            assert!(
                light.y > at.y - deep,
                "a tub light sits at {:.3} and the floor of the tub is {:.3}",
                light.y,
                at.y - deep
            );

            let out = (light.x - at.x).abs();

            assert!(
                out < wide * 0.5,
                "a tub light stands {:.3} from the middle of a tub {:.3} across,                  which is outside it",
                out,
                wide
            );
            assert!(
                side.abs() == 1.0,
                "a tub light says it is in the {} wall, which is neither",
                side
            );
        }
    }

    /// Spec 0082: the two waters are the same blue, and the blown one is
    /// paler.
    ///
    /// **What this is really holding.** The tub and the pool sit six
    /// metres apart in one room and are both lit from inside their own
    /// walls. Their colours were one number until 2026-11-28 and are two
    /// on purpose, which is exactly the arrangement that drifts: this
    /// fails when one of them is moved and the other is not.
    ///
    /// **Read as a hue since 2026-12-08, and not channel by channel.**
    /// Spec 0205 put a crust on the tub and the two together read as pack
    /// ice: white sheet, black leads. Clear water is not what is in a
    /// blown tub, which is full of air all the way down, and Jake's own
    /// photograph has it both ways in one frame, the tub pale and the
    /// pool behind it dark. So the tub is allowed to be the paler, and
    /// what is held is that it is the same blue while being so.
    ///
    /// **The band is 0.40 since 2026-12-30, and it was 0.20.** Spec 0386
    /// lit the tub's basin and let its colour come back, and the colour
    /// Jake picked off a ladder of four, with the pool in the same frame
    /// beside it, sits at 0.69 against the pool's 0.36. The old band
    /// refused it. The band was always a stand-in for him looking at the
    /// two together, which is the thing he did here, so it moved rather
    /// than the pick.
    ///
    /// **It still catches what it was for.** A green tub reads 1.00
    /// against the pool's 0.36 and so does a cyan one, and both are
    /// outside 0.40. What is admitted is a tub greener than the pool and
    /// not a tub that is green.
    /// Spec 0386: every part of the tub's water is inside some lamp's
    /// reach, which is what the two rows down its long walls could not do.
    #[test]
    fn no_part_of_the_tubs_water_is_out_of_reach_of_a_lamp() {
        let reaches = 0.0;
        let (at, wide, _) = tub(reaches);
        let lamps = tub_water_lamps(reaches);
        let steps = 21;

        for a in 0..=steps {
            for b in 0..=steps {
                let on = vec3(
                    at.x + ((a as f32 / steps as f32) - 0.5) * wide,
                    at.y,
                    at.z + ((b as f32 / steps as f32) - 0.5) * wide,
                );
                let near = lamps
                    .iter()
                    .map(|lamp| lamp.distance(on))
                    .fold(f32::INFINITY, f32::min);

                assert!(
                    near < TUB_WATER_RANGE,
                    "the water at {:.2},{:.2} is {:.2} from the nearest lamp and nothing reaches past {:.2}, so it is lit by nothing",
                    on.x,
                    on.z,
                    near,
                    TUB_WATER_RANGE
                );
            }
        }
    }

    /// Spec 0386: the tub's water is lit rather than lighting itself.
    ///
    /// **The two halves in one test**, because either alone is wrong: a
    /// glow of nought with no lamps is the black crate of 2026-11-28, and
    /// lamps with a glow still on is the wash that started this.
    #[test]
    fn the_tubs_water_makes_no_light_of_its_own() {
        assert_eq!(
            TUB_GLOW, 0.0,
            "the tub's water still glows at {}, which answers to nothing in the room",
            TUB_GLOW
        );
        assert!(
            !tub_water_lamps(0.0).is_empty(),
            "nothing lights the tub's water and it makes no light of its own"
        );
    }

    /// Spec 0386: those lamps hang in the water rather than over it or
    /// under the basin.
    #[test]
    fn every_lamp_of_the_tub_hangs_in_its_water() {
        let (at, _, _) = tub(0.0);

        for lamp in tub_water_lamps(0.0) {
            assert!(
                lamp.y < at.y,
                "a lamp sits at {:.3} and the water's top is {:.3}, so it is above the surface",
                lamp.y,
                at.y
            );
            assert!(
                lamp.y > at.y - TUB_DEEP,
                "a lamp sits at {:.3} in a tub whose floor is {:.3}, so it is under the basin",
                lamp.y,
                at.y - TUB_DEEP
            );
        }
    }

    /// Spec 0386: widening the hue band did not throw the guard away.
    #[test]
    fn a_green_tub_is_still_two_liquids() {
        let pool = crate::aim::POOL_WATER;
        let hue = |one: glam::Vec4| {
            let lo = one.x.min(one.y).min(one.z);
            let spread = (one.x.max(one.y).max(one.z) - lo).max(1e-4);

            (glam::vec3(one.x, one.y, one.z) - glam::Vec3::splat(lo)) / spread
        };

        for (what, wrong) in [
            ("green", glam::vec4(0.10, 0.70, 0.10, 0.88)),
            ("cyan", glam::vec4(0.10, 0.70, 0.70, 0.88)),
            ("red", glam::vec4(0.70, 0.10, 0.10, 0.88)),
        ] {
            let apart = (hue(pool) - hue(wrong)).abs().max_element();

            assert!(
                apart >= SAME_WATER,
                "a {} tub reads {:.2} from the pool and the band admits anything under {:.2}",
                what,
                apart,
                SAME_WATER
            );
        }
    }

    /// How far apart the two waters' hues may read before they are two
    /// liquids rather than one in two states. Spec 0386.
    const SAME_WATER: f32 = 0.40;

    #[test]
    fn the_tub_and_the_pool_hold_the_same_water() {
        let (pool, tub) = (crate::aim::POOL_WATER, crate::aim::WATER_HOT);
        // **The white taken out before the comparison**, because milky is
        // white added to a colour and nothing else: read straight, a pale
        // blue and a deep one differ in every channel and the reading
        // says they are different liquids when what it has found is that
        // one of them is full of air.
        let hue = |one: glam::Vec4| {
            let lo = one.x.min(one.y).min(one.z);
            let spread = (one.x.max(one.y).max(one.z) - lo).max(1e-4);

            (glam::vec3(one.x, one.y, one.z) - glam::Vec3::splat(lo)) / spread
        };

        for (n, (one, other)) in [
            (hue(pool).x, hue(tub).x),
            (hue(pool).y, hue(tub).y),
            (hue(pool).z, hue(tub).z),
        ]
        .iter()
        .enumerate()
        {
            assert!(
                (one - other).abs() < SAME_WATER,
                "channel {} of the pool reads {:.2} of its brightest and of \
                 the tub {:.2}, which is two different liquids in one room",
                n,
                one,
                other
            );
        }

        // and the blown one is the paler and the more opaque of the two,
        // which is the thing that stopped it reading as a hole in the foam
        assert!(
            tub.x > pool.x && tub.w > pool.w,
            "the tub reads {:?} against the pool's {:?}, so the water in a \
             tub full of air is no paler than still water",
            tub,
            pool
        );

        assert!(
            pool.z > pool.y && pool.y > pool.x,
            "the pool's water is {:?}, which is not blue",
            pool
        );
        assert!(
            tub.z > tub.y && tub.y > tub.x,
            "the tub's water is {:?}, which is not blue",
            tub
        );
    }

    /// Spec 0082: a ray is biggest from where its lamp is pointing.
    ///
    /// **Jake read this off the reference: they decrease right to left
    /// based on angle.** Three lamps in one wall, one camera, and the
    /// stars get smaller the further round from head on each one is. That
    /// is the whole of what this holds, measured the way the picture is
    /// taken rather than by asserting the formula back at itself.
    #[test]
    fn a_ray_shrinks_as_you_walk_round_its_lamp() {
        let (middle, size, _) = pool(REACHES);
        let lights: Vec<(Vec3, f32)> = pool_lights(REACHES)
            .into_iter()
            .filter(|(_, side)| *side < 0.0)
            .collect();

        assert_eq!(
            lights.len(),
            POOL_LIGHTS,
            "a wall of {} lamps",
            lights.len()
        );

        // **Off the corner the lamps are in, measured from the pool rather
        // than written down.** This was `middle + (3.6, 1.5, 4.2)`, two
        // literals that put the eye near one end of a row of three lamps
        // eight metres long. Spec 0201 made the row twenty five metres long
        // and those numbers landed in the middle of it, where all three lamps
        // are the same way round and there is no slope to find.
        let lights_at = middle.z - size.y * 0.5 + POOL_BEZEL;
        let eye = vec3(middle.x + size.x * 0.45, middle.y + 1.5, lights_at + 6.6);
        let facing = vec3(0.0, 0.0, 1.0);

        let shares: Vec<f32> = lights
            .iter()
            .map(|(at, _)| ray_faces(facing, *at, eye, RAY_EDGE_ON))
            .collect();

        // the lamps come out in order along the wall, so the shares
        // should climb toward the one the eye is nearest to square with
        assert!(
            shares.windows(2).all(|two| two[0] < two[1]),
            "from one corner the three lamps give {:?}, which is not a slope",
            shares
        );
        assert!(
            shares[POOL_LIGHTS - 1] - shares[0] > 0.12,
            "the slope across the wall is only {:.3}, which nobody sees",
            shares[POOL_LIGHTS - 1] - shares[0]
        );

        // and the floor holds: a lamp facing straight away is not gone
        let behind = ray_faces(
            facing,
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 0.0, -5.0),
            RAY_EDGE_ON,
        );

        assert!(
            (behind - RAY_EDGE_ON).abs() < 1e-5,
            "a lamp facing away gives {:.3} rather than the floor {:.3}",
            behind,
            RAY_EDGE_ON
        );

        // head on is the whole of it
        let square = ray_faces(
            facing,
            vec3(0.0, 0.0, 0.0),
            vec3(0.0, 0.0, 5.0),
            RAY_EDGE_ON,
        );

        assert!(
            (square - 1.0).abs() < 1e-5,
            "a lamp pointing at the eye gives {:.3} rather than all of it",
            square
        );
    }

    /// A reaches the room is laid out for, which is what the arcade runs with.
    const REACHES: f32 = 8.3;

    /// A moment of the churn to read the painted face at.
    ///
    /// Not nought, which is every bubble at the same point of its life
    /// and is the one arrangement the face never actually wears.
    const WHEN: f32 = 6.7;

    /// Whether two boxes share any room at all.
    fn overlap(one: &Aabb, other: &Aabb) -> bool {
        one.min.x < other.max.x - 1e-4
            && other.min.x < one.max.x - 1e-4
            && one.min.y < other.max.y - 1e-4
            && other.min.y < one.max.y - 1e-4
            && one.min.z < other.max.z - 1e-4
            && other.min.z < one.max.z - 1e-4
    }

    /// Spec 0012: nothing hung from the ceiling runs into anything else.
    ///
    /// Three ways it could. A rib crossing the border it lands on overlaps
    /// it, and two overlapping boxes put their undersides in one plane,
    /// which is the fault this building has fought seven times. A rib over
    /// the sauna meets its roof, which stands a hand's breadth under this
    /// ceiling. And a border course a hand in from the wall meets a sconce
    /// if a sconce reaches that far out.
    #[test]
    fn nothing_hung_from_the_ceiling_runs_into_anything() {
        let hung = ceiling(REACHES);

        for (n, (one, made)) in hung.iter().enumerate() {
            for (other, too) in hung.iter().skip(n + 1) {
                assert!(
                    !overlap(one, other),
                    "a {made:?} of the ceiling at {:?} runs into a {too:?} at {:?}",
                    one.center(),
                    other.center()
                );
            }

            for (other, too) in built(REACHES).into_iter().chain(fittings(REACHES)) {
                assert!(
                    !overlap(one, &other),
                    "a {made:?} of the ceiling at {:?} runs into a {too:?} at {:?}",
                    one.center(),
                    other.center()
                );
            }
        }
    }

    /// The whole room, as one box, floor to ceiling.
    /// The pool, as the box the water fills.
    fn pool_box(reaches: f32) -> Aabb {
        let (middle, size, deep) = pool(reaches);

        Aabb::from_center_size(middle - Vec3::Y * deep * 0.5, vec3(size.x, deep, size.y))
    }

    /// Spec 0008: the way through is in a long wall of the cellar, and the two
    /// rooms meet at it.
    ///
    /// Not the far wall, which is the fireplace. A door through a chimney
    /// breast is a door into a fire, and the first layout of this room had one.
    #[test]
    fn the_way_through_is_in_a_long_wall() {
        let door = doorway(REACHES);
        let along = cellar::opening(REACHES);

        // it is in the cellar's +z wall
        assert!(
            (door.z - (along + cellar::SPAN * 0.5)).abs() < THICK,
            "the door is at {} and the wall at {}",
            door.z,
            along + cellar::SPAN * 0.5
        );
        // and along the cellar rather than off the end of it
        assert!(
            door.x < cellar::stair_foot() && door.x > cellar::stair_foot() - cellar::DEEP,
            "the door is at {}, outside a cellar from {} to {}",
            door.x,
            cellar::stair_foot() - cellar::DEEP,
            cellar::stair_foot()
        );
        // and clear of the fireplace, which is on the far wall
        assert!(door.x > cellar::stair_foot() - cellar::DEEP + 1.0);
    }

    /// Spec 0008: and you can walk through it.
    ///
    /// Measured as the room measures everything else: a body your size, put in
    /// the opening, meeting nothing. The nook's first doorway was 0.74 wide for
    /// somebody 0.9 across, which looked like a door and was a wall.
    #[test]
    fn you_can_walk_in_from_the_cellar() {
        let door = doorway(REACHES);
        let solid: Vec<Aabb> = solid(REACHES)
            .into_iter()
            .chain(cellar::solid(REACHES))
            .collect();

        // standing in the opening, and a step either side of it
        for along in [-0.6f32, 0.0, 0.6] {
            let you = Aabb::from_center_size(
                vec3(door.x, door.y + crate::EYE * 0.5, door.z + along),
                vec3(crate::RADIUS * 2.0, crate::EYE, crate::RADIUS * 2.0),
            );

            for box_ in &solid {
                assert!(
                    !overlap(&you, box_),
                    "{} through the door you are inside {:?}",
                    along,
                    box_
                );
            }
        }
    }

    /// Spec 0008: the pool is sunk into the floor rather than standing on it.
    #[test]
    fn the_pool_is_sunk_into_the_floor() {
        let (middle, _, deep) = pool(REACHES);
        let floor = at(REACHES).y;

        // under the coping rather than level with it, by the freeboard every
        // pool has and this one needs twice over
        assert!(
            (floor - middle.y - FREEBOARD).abs() < 1e-5,
            "the water is {} under a coping it should be {} under",
            floor - middle.y,
            FREEBOARD
        );
        assert!(middle.y < floor, "the water stands above the floor");
        assert!(deep > 0.5, "a pool {} deep is a puddle", deep);

        // and nothing the floor is made of shares a plane with the basin's
        // sides, which is what put a sheet of stripes round this pool
        let sides: Vec<Aabb> = built(REACHES)
            .into_iter()
            .filter(|(_, made)| *made == Made::Basin)
            .map(|(box_, _)| box_)
            .collect();
        for (tile, made) in built(REACHES) {
            if made != Made::Tile {
                continue;
            }
            for wall in &sides {
                assert!(
                    (tile.max.y - wall.max.y).abs() > 1e-4 || wall.max.y < tile.min.y + 1e-4,
                    "a tile topping at {} meets a basin wall topping at {}",
                    tile.max.y,
                    wall.max.y
                );
            }
        }

        // and the floor has a hole in it exactly where the water is
        let standing = pool_box(REACHES);
        for (box_, made) in built(REACHES) {
            if made != Made::Tile {
                continue;
            }
            assert!(
                !overlap(&box_, &standing),
                "the floor is laid across the pool at {:?}",
                box_
            );
        }
    }

    /// Spec 0008: its steps are a flight you can climb, by the same rule the
    /// stair down to the cellar is.
    #[test]
    fn the_steps_are_steps_you_can_take() {
        // the pool's own flights and not the well's, which is also made of
        // steps and is a different question: spec 0201's `the_well_is_a_stair_you_can_walk`
        // asks that one.
        let (from_x, to_x, from_z, to_z) = hole(REACHES);
        let steps: Vec<Aabb> = built(REACHES)
            .into_iter()
            .filter(|(box_, made)| {
                *made == Made::Step
                    && box_.center().x > from_x - TREAD * STEPS as f32
                    && box_.center().x < to_x + TREAD * STEPS as f32
                    && box_.center().z > from_z - TREAD * STEPS as f32 - 1.0
                    && box_.center().z < to_z + TREAD * STEPS as f32 + 1.0
            })
            .map(|(box_, _)| box_)
            .collect();

        assert_eq!(steps.len(), STEPS * 2, "a flight at each end of the pool");

        // from the basin floor up, each top is a step above the one under it
        let mut tops: Vec<f32> = steps.iter().map(|box_| box_.max.y).collect();
        tops.sort_by(f32::total_cmp);
        tops.push(at(REACHES).y);

        let mut under = at(REACHES).y - POOL_DEEP;
        for top in tops {
            assert!(
                top - under <= crate::walk::STEP + 1e-4,
                "a rise of {} where you can take {}",
                top - under,
                crate::walk::STEP
            );
            under = top;
        }
    }

    /// Spec 0201: the pool is fifty by twenty five by two.
    ///
    /// **Measured off the hole in the floor and the basin under it**, not
    /// read back off `POOL`. A test that asserts a constant against itself
    /// passes whatever the room does with it, and this file has shipped two
    /// of those.
    #[test]
    fn the_pool_is_olympic() {
        let basin = built(REACHES)
            .into_iter()
            .filter(|(_, made)| *made == Made::Basin)
            .map(|(box_, _)| box_)
            .min_by(|one, two| one.center().y.total_cmp(&two.center().y))
            .expect("a basin floor");
        let size = basin.size();
        let surface = at(REACHES).y - FREEBOARD;

        assert!(
            (size.x - 25.0).abs() < 1e-3 && (size.z - 50.0).abs() < 1e-3,
            "the basin is {:.3} by {:.3} where a competition pool is 25 by 50",
            size.x,
            size.z
        );
        assert!(
            (surface - basin.max.y - 2.0).abs() < 1e-3,
            "the water stands {:.3} over the basin where a competition pool is 2",
            surface - basin.max.y
        );
    }

    /// Spec 0201: you float in the pool, and your eye stays in the air.
    ///
    /// **This replaces spec 0008's `you_can_stand_up_anywhere_in_it`**, which
    /// held that the pool was shallower than your eye. It is not any more: a
    /// competition pool is two metres and your eye is at 1.55. The thing
    /// that spec was protecting was never the depth, it was the camera, and
    /// the camera is what this holds instead. `afloat` is what holds it.
    ///
    /// The tub is still the shallow one, which is the half of spec 0008 that
    /// survived unchanged.
    #[test]
    fn you_float_rather_than_stand_in_the_pool() {
        let (middle, _, deep) = pool(REACHES);
        let (_, _, hot) = tub(REACHES);

        assert!(
            deep > crate::EYE,
            "the pool is {} deep, which you can stand up in, so nothing here is needed",
            deep
        );

        let held = afloat(REACHES).max.y;

        assert!(
            held + crate::EYE > middle.y,
            "afloat holds you at {} and your eye comes out {} under the surface at {}",
            held,
            middle.y - (held + crate::EYE),
            middle.y
        );
        assert!(
            held + crate::EYE - middle.y < 0.5,
            "afloat holds your eye {} over the water, which is standing on it",
            held + crate::EYE - middle.y
        );
        assert!(
            hot < deep,
            "the tub is {} deep against the pool's {}, which is backwards",
            hot,
            deep
        );
    }

    /// Walks somebody from `from` toward `to`, the way the game does, and says
    /// where they end up.
    ///
    /// The only honest way to ask whether you can get out of a hole. Measuring
    /// the rises says every step is climbable; it does not say the steps are
    /// anywhere you will meet them, or that you are not held off them by your
    /// own width.
    fn walked(from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        // both rooms. The wall along this room's near side is the cellar's, so
        // a walk that only knows the spa's own boxes walks through it.
        let solid: Vec<Aabb> = solid(REACHES)
            .into_iter()
            .chain(cellar::solid(REACHES))
            .collect();
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        // **Paced, which it was not.** A step costs its own height out of a
        // budget that fills at `walk::CLIMBS`, and until the budget covers
        // the next riser the game simply walks you into it. Handing `true`
        // here let a test climb on every frame, which is a body no player
        // has: it takes the step in the frame it is stopped, and a fault
        // that needs a body to sit against a riser for a moment cannot
        // happen to it. The well's first tread hid behind that for as long
        // as the well has been there, and what found it was Jake walking
        // it. The arithmetic is `Arcade::aimed_and_moved`'s, named there.
        let mut climbs = 0.0f32;

        for _ in 0..(seconds / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * pace(REACHES, at, crate::SPEED)
            } else {
                Vec3::ZERO
            };

            let (next, fell) = crate::walk::walk(
                at,
                wish,
                falling,
                crate::RADIUS,
                step,
                &solid,
                climbs <= 0.0,
            );
            let went = next - at;
            let along = (went - Vec3::Y * went.y).length();

            climbs = (climbs - crate::walk::CLIMBS * step).max(0.0)
                + crate::walk::climbed(went.y.max(0.0), along);
            at = next;
            falling = fell;
        }

        at
    }

    /// The same walk with the space bar held down. Spec 0203.
    ///
    /// **Pressed whenever `falling` is nothing**, which is what the game
    /// does with the key: `Arcade::process_keyboard` jumps on a press and
    /// only from the ground, and `falling` at nothing is its one account of
    /// being on the ground. Held down, that is a jump every time you land,
    /// which is what somebody trying to get out of a pool actually does.
    fn jumped(from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let solid: Vec<Aabb> = solid(REACHES)
            .into_iter()
            .chain(cellar::solid(REACHES))
            .collect();
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            if falling == 0.0 {
                falling = -crate::walk::JUMP;
            }

            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * pace(REACHES, at, crate::SPEED)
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

    /// Spec 0203: you can jump out of the pool.
    ///
    /// **And cannot walk out of it**, which is the second half and is the
    /// reason the first half exists. Jake, 2026-12-08, on the Olympic
    /// basin: *hard to get in and out of. the space key should be a jump
    /// that can get you out.*
    ///
    /// Two metres of water with `AFLOAT` floating you at the surface puts
    /// your feet 1.52 under the deck, and `walk::STEP` is 0.42 of that. The
    /// steps are at one end of a basin fifty long, so from the middle of it
    /// the only way out is up.
    ///
    /// Walked from the middle and across the width, which is the short way
    /// to an edge and the one somebody in the water actually takes.
    #[test]
    fn you_can_jump_out_of_the_pool() {
        let (middle, size, _) = pool(REACHES);
        let afloat = afloat(REACHES).max.y;
        let from = vec3(middle.x, afloat, middle.z);
        // the deck off the long side, well clear of the coping
        let out = vec3(middle.x - size.x * 0.5 - 1.5, floor(), middle.z);

        let swum = walked(from, out, 8.0);
        assert!(
            swum.y < floor() - 1.0,
            "a walk alone got you out of the water, to {:.2}, which leaves \
             nothing for the jump to be for",
            swum.y
        );

        let sprung = jumped(from, out, 8.0);
        assert!(
            sprung.y > floor() - crate::walk::STEP * 0.5,
            "jumping from {:.2} in the water left you at {:.2}, where the \
             deck is {:.2}",
            afloat,
            sprung.y,
            floor()
        );
    }

    /// Spec 0201. The ceiling is `DUG` and `TALL` together and neither of
    /// them says it alone, so what has to hold is written where it can be
    /// checked: this room's roof tops out under the cellar's own floor slab.
    ///
    /// Above that line the way in goes back to being a doorway, and a
    /// doorway pins the ceiling to a lintel 2.2 over the cellar's floor,
    /// which is the whole reason this room was dug.
    #[test]
    fn the_hall_is_under_the_cellars_floor() {
        let roof = floor() + TALL + THICK;
        let slab = -cellar::DOWN - THICK;

        assert!(
            roof <= slab + 1e-4,
            "this room's roof tops out at {:.2} and the cellar's floor slab bottoms out at {:.2}",
            roof,
            slab
        );
    }

    /// Spec 0201, and the fault that cost the rebuild.
    ///
    /// Spec 0129's pond is a basin dug into the field, and this room grew
    /// until it stood underneath it. At 33 by 12 the roof topped out at
    /// -0.30 against a pond bed at -0.24: six centimetres, the roof won the
    /// depth fight, and the view from the pond's rim was a dry cream bowl
    /// with this room's ceiling ribs across it.
    #[test]
    fn nothing_of_this_room_reaches_the_ponds_bed() {
        let pond = crate::pond::footprint(REACHES);
        let bed = pond.min.y;
        let mut under = 0;
        let mut highest = f32::MIN;

        for box_ in solid(REACHES) {
            let apart = box_.min.x > pond.max.x
                || box_.max.x < pond.min.x
                || box_.min.z > pond.max.z
                || box_.max.z < pond.min.z;

            if apart {
                continue;
            }

            under += 1;
            highest = highest.max(box_.max.y);
        }

        // the control: a room that has moved out from under the pond
        // entirely would pass the assertion below while asking nothing.
        assert!(
            under > 0,
            "nothing of this room is under the pond at all, so this is asking nothing"
        );
        assert!(
            highest < bed - 1.0,
            "something of this room reaches {:.2} under a pond whose bed is at {:.2}",
            highest,
            bed
        );
    }

    /// Spec 0201: the door is clear of the flight at both jambs.
    ///
    /// Two ways for it not to be, and this room has had both in a day.
    /// Wider than the door, the wall hangs over the stair and the outer
    /// strip of the flight is a dead end nobody can climb out of. Exactly
    /// the door's width, the jamb's face and the shaft's own wall are one
    /// plane with both faces on show, and the pair stripes.
    ///
    /// So the face is asked to be buried inside the shaft's wall: past it
    /// by more than nothing and short of its far side. The controls are
    /// `WELL = DOOR` for the first and `WELL = DOOR + anything` for the
    /// second.
    ///
    /// **Read off the cellar's own boxes and not off `DOOR`.** What hangs
    /// over the stair is a wall in another room, and the two numbers are
    /// a relation between rooms rather than a number this one holds.
    #[test]
    fn the_door_is_clear_of_the_well_at_both_jambs() {
        let shaft = well(REACHES);
        let sill = -cellar::DOWN;
        let mut jambs = 0;

        for box_ in cellar::solid(REACHES) {
            // the wall the way through is cut in: a slab no thicker than a
            // wall, standing on that room's floor, across the head of the
            // flight
            let thin = box_.max.z - box_.min.z <= crate::room::THICK + 1e-3;
            let stands = box_.min.y < sill + 0.1 && box_.max.y > sill + 0.1;
            let crosses = box_.min.z < shaft.min.z + WELL_GOING && box_.max.z > shaft.min.z;

            if !thin || !stands || !crosses {
                continue;
            }

            jambs += 1;

            assert!(
                box_.max.x <= shaft.min.x || box_.min.x >= shaft.max.x,
                "a wall from x {:.3} to {:.3} hangs over a flight from {:.3} \
                 to {:.3}",
                box_.min.x,
                box_.max.x,
                shaft.min.x,
                shaft.max.x
            );

            let buried = match box_.max.x <= shaft.min.x {
                true => shaft.min.x - box_.max.x,
                false => box_.min.x - shaft.max.x,
            };

            assert!(
                buried > crate::room::THICK * 0.25 && buried < crate::room::THICK,
                "a jamb's face stands {:.3} off the flight, and the wall it \
                 has to be buried in is {} thick",
                buried,
                crate::room::THICK
            );
        }

        assert_eq!(
            jambs, 2,
            "a doorway has two jambs, and this found {jambs} walls across \
             the head of the flight"
        );
    }

    /// Spec 0201: the way in is a stair now, and you can walk it both ways.
    ///
    /// Walked and not measured, for the reason spec 0008's pool already
    /// gives: every rise of that flight was legal and the thing was still
    /// one block you could not climb out of.
    #[test]
    fn the_well_is_a_stair_you_can_walk() {
        let door = doorway(REACHES);
        let shaft = well(REACHES);

        let down = walked(door + Vec3::Y * 0.3, at(REACHES), 20.0);
        assert!(
            down.y < floor() + 0.6,
            "walking in from the door left you at {:.2} and the floor is at {:.2}",
            down.y,
            floor()
        );

        // **Out and not nearly out, and from the sides as well as the
        // middle.** This walked one column and read `door.y - 0.6`, which
        // is two and a half of this flight's treads, so a body stuck on
        // the second one passed it. One did stick, from the day the well
        // was dug until 2026-12-16, and it stuck everywhere but the
        // middle: the wall over the stair hung 0.8 over each side of it
        // and the step onto the threshold wanted the room the jamb was
        // in. One way out is not a way out.
        for off in [-1.0f32, 0.0, 1.0] {
            let x = shaft.center().x + off * (WELL * 0.5 - crate::RADIUS);
            let from = vec3(x, floor() + 0.3, shaft.max.z - 0.5);
            let up = walked(from, vec3(x, door.y, door.z), 30.0);

            assert!(
                up.y > door.y - WELL_RISE * 0.5,
                "walking back to the door {:.2} off the middle left you at \
                 {:.2}, and the cellar's floor is at {:.2}",
                x - shaft.center().x,
                up.y,
                door.y
            );
        }
    }

    /// Spec 0008: you can get out of the pool.
    ///
    /// Walked rather than measured. Every rise in this flight was under a step
    /// from the first build, and the steps were still a shelf you could swim
    /// under and not climb.
    #[test]
    fn you_can_climb_out_of_the_pool() {
        let (middle, size, _) = pool(REACHES);
        let floor = at(REACHES).y;

        // from everywhere in it, not from one spot. One path out is not a way
        // out: you are in the water where you are, not where a test put you.
        for across in [-0.42f32, 0.0, 0.42] {
            for along in [-0.42f32, 0.0, 0.42] {
                let end = if along < 0.0 { -1.0 } else { 1.0 };
                // dropped in from the waterline rather than placed on the
                // basin floor: a point on the floor can be inside the flight,
                // which is not a place anybody can stand and not a fair thing
                // to ask them to walk out of
                let from = vec3(
                    middle.x + size.x * across,
                    floor - 0.05,
                    middle.z + size.y * along,
                );
                // straight out, which is what anybody in a pool does: a
                // flight runs the whole width at each end, so the nearer end
                // is the steps from wherever you are standing
                let steps = vec3(from.x, floor, middle.z + end * (size.y * 0.5 + 1.0));
                // **Thirty seconds and not fourteen.** The worst start is a
                // length of the short way from its flight, which at `WADE`
                // pace is most of twenty seconds of swimming before the first
                // tread. Fourteen was the whole pool when the pool was five
                // metres across.
                let out = walked(from, steps, 30.0);

                assert!(
                    out.y > floor - 0.05,
                    "from {:?} you are still at {} after thirty seconds, with the floor at {}",
                    from,
                    out.y,
                    floor
                );
            }
        }
    }

    /// Spec 0008: there is somewhere to stand all round the pool.
    ///
    /// The thing that made the pool a trap, and no test saw it: the sauna's
    /// wall stood 0.33 from the pool's near edge, and a body is 0.9 across. You
    /// climbed out, had nowhere to be, and were pushed back in. Every rise was
    /// legal and every step was climbable and none of that was the question.
    #[test]
    fn there_is_somewhere_to_stand_round_the_pool() {
        let (middle, size, _) = pool(REACHES);
        let floor = at(REACHES).y;
        let solid = solid(REACHES);
        let out = crate::RADIUS + 0.15;

        for (way, along) in [
            (vec3(0.0, 0.0, -1.0), vec3(1.0, 0.0, 0.0)),
            (vec3(0.0, 0.0, 1.0), vec3(1.0, 0.0, 0.0)),
            (vec3(-1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0)),
            (vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0)),
        ] {
            let edge = vec3(size.x, 0.0, size.y) * 0.5;
            let reach = (along * vec3(size.x, 0.0, size.y)).length() * 0.5;

            for step in [-0.6f32, 0.0, 0.6] {
                let stand =
                    middle + way * (edge * way.abs()).length() + way * out + along * reach * step;
                let you = Aabb::from_center_size(
                    vec3(stand.x, floor + crate::EYE * 0.5, stand.z),
                    vec3(crate::RADIUS * 2.0, crate::EYE, crate::RADIUS * 2.0),
                );

                for box_ in &solid {
                    assert!(
                        !overlap(&you, box_),
                        "standing at {:?} off the pool you are inside something {:?} to {:?}",
                        stand,
                        box_.min,
                        box_.max
                    );
                }
            }
        }
    }

    /// Spec 0008: and you can get into the tub, and out of it again.
    ///
    /// **Both ways since spec 0219 sank it.** Raised, this asked that you
    /// ended up higher than the floor, which was the whole claim: the way
    /// in was a step outside. Sunk, in is down, and the way that matters
    /// is out. The pool's own steps passed every rise and were one solid
    /// block you could not climb, which is why this walks rather than
    /// measures.
    #[test]
    fn you_can_climb_into_the_tub() {
        let (surface, wide, deep) = tub(REACHES);
        let floor = at(REACHES).y;

        // from the floor beside it, on the side the pool is
        let from = vec3(surface.x, floor, surface.z - wide * 0.5 - 1.2);
        let inside = vec3(surface.x, surface.y - deep, surface.z);
        let got = walked(from, inside, 10.0);

        assert!(
            got.y < floor - 0.05,
            "after ten seconds you stand at {:.2} and the floor is at {:.2}, \
             so you never got down into it",
            got.y,
            floor
        );

        let out = walked(got, from, 12.0);

        assert!(
            out.y > floor - 0.05,
            "you got in at {:.2} and twelve seconds of walking at the way out \
             left you at {:.2}, so the tub is a hole you cannot climb",
            got.y,
            out.y
        );
        assert!(
            (got.x - surface.x).abs() < wide * 0.5 && (got.z - surface.z).abs() < wide * 0.5,
            "you are at {:?} and the tub is at {:?}",
            got,
            surface
        );
    }

    /// Spec 0008: nothing in the room stands in the water or in the sauna.
    #[test]
    fn nothing_stands_where_the_water_is() {
        let water = pool_box(REACHES);
        let (tub_at, tub_wide, tub_deep) = tub(REACHES);
        let hot = Aabb::from_center_size(
            tub_at - Vec3::Y * tub_deep * 0.5,
            vec3(tub_wide, tub_deep, tub_wide),
        );
        let box_ = sauna(REACHES);

        assert!(!overlap(&water, &hot), "the tub is standing in the pool");
        assert!(!overlap(&water, &box_), "the sauna is standing in the pool");
        assert!(!overlap(&hot, &box_), "the sauna is standing in the tub");

        // nothing at all stands in the pool
        for (built, made) in built(REACHES) {
            if !matches!(made, Made::Timber | Made::Bench | Made::Stove | Made::Tub) {
                continue;
            }
            assert!(!overlap(&built, &water), "something stands in the pool");
        }

        // and nothing but the tub's own fittings stands in the tub. Its seat is
        // under its water on purpose: that is what a seat in a tub is.
        for (built, made) in built(REACHES) {
            if !matches!(made, Made::Timber | Made::Bench | Made::Stove) {
                continue;
            }
            assert!(!overlap(&built, &hot), "something stands in the tub");
        }
    }

    /// Spec 0008: the tub holds its own water, clear of the pool's.
    ///
    /// **It used to say the tub stood higher.** Spec 0219 sank it, so the
    /// two surfaces are near enough one level and what keeps them separate
    /// is that they are two holes in one floor with tiles between them.
    /// Read as a step up, this test would now be asking for the wooden
    /// tank back.
    #[test]
    fn the_tub_is_its_own_pool() {
        let (tub_at, tub_wide, tub_deep) = tub(REACHES);
        let (pool_at, pool_size, pool_deep) = pool(REACHES);
        let gap_x = (tub_at.x - pool_at.x).abs() - (tub_wide + pool_size.x) * 0.5;
        let gap_z = (tub_at.z - pool_at.z).abs() - (tub_wide + pool_size.y) * 0.5;

        assert!(
            gap_x.max(gap_z) > 1.0,
            "the tub's footprint comes within {:.2} of the pool's, so the two \
             baths run into one another",
            gap_x.max(gap_z)
        );
        assert!(
            tub_deep < pool_deep,
            "the tub is {:.2} deep and the pool {:.2}, so the tub is the \
             deeper of the two and is not a tub",
            tub_deep,
            pool_deep
        );
    }

    /// Spec 0008: the sauna is a room with a way in you fit through.
    #[test]
    fn the_sauna_has_a_door_you_fit_through() {
        // read off the box the timber actually stands in rather than off the
        // constants, so a sauna that is built differently from how it is
        // described fails here too
        let box_ = sauna(REACHES);
        let gap = box_.size().z - (box_.size().z - SAUNA_DOOR);

        assert!(
            gap > crate::RADIUS * 2.0,
            "a door {} wide for somebody {} across",
            gap,
            crate::RADIUS * 2.0
        );
        assert!(
            box_.size().y > crate::EYE + 0.2,
            "a sauna {} tall for an eye at {}",
            box_.size().y,
            crate::EYE
        );
    }

    /// Spec 0220: nothing of the sauna stands inside a wall.
    ///
    /// **Because it stood inside three of them.** Jake saw it from across
    /// the room on 2026-12-09: *this box is clipping through.* The sauna
    /// was 3.4 across in a slot 3.0 wide, between the stairwell's side and
    /// the room's end wall, so its two long walls were driven 15 cm into
    /// the stairwell, its roof 15 cm into both, and even its benches 9 cm
    /// into one. Eight overlaps, every one of them exactly one timber
    /// thick.
    ///
    /// Asked of the walls and not of the sauna's own pieces, which lap
    /// each other on purpose: a roof sits on the walls it covers.
    #[test]
    fn nothing_of_the_sauna_stands_in_a_wall() {
        let built = built(REACHES);
        let mut worst = (0.0f32, String::new());

        for (one, made) in &built {
            if !matches!(made, Made::Timber | Made::Bench | Made::Stove) {
                continue;
            }
            for (two, other) in &built {
                if !matches!(other, Made::Wall) {
                    continue;
                }
                let over = (one.max.min(two.max) - one.min.max(two.min)).min_element();

                if over > worst.0 {
                    worst = (
                        over,
                        format!(
                            "{:?} {:.2?}..{:.2?} in a wall {:.2?}..{:.2?}",
                            made, one.min, one.max, two.min, two.max
                        ),
                    );
                }
            }
        }

        assert!(
            worst.0 < 1e-3,
            "{:.3} m of the sauna stands inside a wall: {}",
            worst.0,
            worst.1
        );
    }

    /// Spec 0220: and you can walk into it.
    ///
    /// **The measuring test passed the whole time.**
    /// `the_sauna_has_a_door_you_fit_through` reads the gap between the
    /// jambs and never asks what is on the other side of it, so it was
    /// green while the doorway opened onto the room's end wall and the
    /// sauna could not be entered at all. The same shape as the pool's
    /// steps, which passed every rise and were one block you could not
    /// climb, and the reason the tests in this room walk.
    ///
    /// The control walks on through, at a point three metres out the far
    /// side. The back wall has to stop it, or this is reading a body that
    /// goes through timber and the first reading means nothing. It is put
    /// that way round because the sauna is in a corner: there is nowhere
    /// to stand against a closed side of it, the stairwell being 15 cm off
    /// one and the room's end wall being another.
    #[test]
    fn you_can_walk_into_the_sauna() {
        let box_ = sauna(REACHES);
        let middle = box_.center();
        let floor = at(REACHES).y;
        let inside = vec3(middle.x, floor, middle.z);
        let got = walked(vec3(middle.x, floor, box_.max.z + 4.0), inside, 14.0);

        assert!(
            box_.min.x < got.x && got.x < box_.max.x && box_.min.z < got.z && got.z < box_.max.z,
            "fourteen seconds of walking at the sauna's door left you at \
             {:.2?}, outside a box {:.2?} to {:.2?}",
            got,
            box_.min,
            box_.max
        );

        let through = walked(
            vec3(middle.x, floor, box_.max.z + 4.0),
            vec3(middle.x, floor, box_.min.z - 3.0),
            14.0,
        );

        assert!(
            through.z > box_.min.z,
            "you walked out the sauna's back wall to {:.2?}, so this test \
             walks a body that goes through timber",
            through
        );
    }

    /// Spec 0242: you can walk the length of the sauna to the back bench.
    ///
    /// **The thing the side benches could take away.** `SAUNA` is 7.2 long
    /// now because the length is seating, and the seating is 0.6 deep down
    /// each of two walls 2.7 apart. That leaves 1.5 of gangway for a body
    /// 0.9 across, which is enough and is not obviously enough: another
    /// 0.3 of bench either side would read fine in a picture and would
    /// close the room.
    ///
    /// It walks rather than subtracting, because the stove stands in the
    /// gangway's mouth and arithmetic on `BENCH` would not know.
    #[test]
    fn you_can_walk_the_length_of_the_sauna() {
        let box_ = sauna(REACHES);
        let middle = box_.center();
        let floor = at(REACHES).y;
        let wall = crate::room::THICK * 0.5;
        // where you stand to sit down on the back bench
        let seat = vec3(middle.x, floor, box_.min.z + wall + BENCH + 0.55);
        let got = walked(vec3(middle.x, floor, box_.max.z + 4.0), seat, 20.0);

        assert!(
            got.distance(seat) < 0.45,
            "twenty seconds of walking from the sauna's door to the back              bench left you at {:.2?}, which is {:.2} m short of {:.2?}:              the gangway between the side benches is blocked",
            got,
            got.distance(seat),
            seat
        );
    }

    /// Spec 0243: every seat in the sauna has legs under it that reach
    /// something.
    ///
    /// **Reach something, not reach the floor.** The high tier stands on
    /// the low one, so a test that asked for the floor would be asking the
    /// build to run a post through a seat. What it asks instead is that
    /// each post's foot lands on the floor or on a seat, which is the same
    /// claim without the assumption.
    ///
    /// Its control is `bench_legs` returning nothing, which is where this
    /// started.
    #[test]
    fn every_bench_has_legs_under_it() {
        let box_ = sauna(REACHES);
        let floor = box_.min.y;
        let benches: Vec<Aabb> = built(REACHES)
            .into_iter()
            .filter(|(_, made)| *made == Made::Bench)
            .map(|(one, _)| one)
            .collect();
        let (seats, legs): (Vec<&Aabb>, Vec<&Aabb>) = benches
            .iter()
            .partition(|one| one.size().y < BENCH_SLAB * 1.5);

        for seat in &seats {
            let under: Vec<&&Aabb> = legs
                .iter()
                .filter(|leg| {
                    (leg.max.y - seat.min.y).abs() < 1e-3
                        && leg.min.x >= seat.min.x - 1e-3
                        && leg.max.x <= seat.max.x + 1e-3
                        && leg.min.z >= seat.min.z - 1e-3
                        && leg.max.z <= seat.max.z + 1e-3
                })
                .collect();

            assert!(
                under.len() >= 2,
                "a seat {:.2?}..{:.2?} stands on {} legs",
                seat.min,
                seat.max,
                under.len()
            );
        }

        for leg in &legs {
            let stands = (leg.min.y - floor).abs() < 1e-3
                || seats
                    .iter()
                    .any(|seat| (seat.max.y - leg.min.y).abs() < 1e-3);

            assert!(
                stands,
                "a leg {:.2?}..{:.2?} ends in mid air, with the floor at                  {:.2}",
                leg.min, leg.max, floor
            );
        }

        assert!(
            legs.len() >= seats.len() * 2,
            "{} legs under {} seats",
            legs.len(),
            seats.len()
        );
    }

    /// Spec 0008: its benches are under its ceiling and clear of its stove.
    #[test]
    fn the_benches_fit_in_the_sauna() {
        let box_ = sauna(REACHES);
        let benches: Vec<Aabb> = built(REACHES)
            .into_iter()
            .filter(|(_, made)| *made == Made::Bench)
            .map(|(one, _)| one)
            .collect();
        let stove: Vec<Aabb> = built(REACHES)
            .into_iter()
            .filter(|(_, made)| *made == Made::Stove)
            .map(|(one, _)| one)
            .collect();

        let seats = benches
            .iter()
            .filter(|one| one.size().y < BENCH_SLAB * 1.5)
            .count();

        assert_eq!(
            seats, 6,
            "a sauna has two tiers, across the back and down both sides"
        );
        for bench in &benches {
            assert!(
                bench.max.y < box_.max.y,
                "a bench at {} under a ceiling at {}",
                bench.max.y,
                box_.max.y
            );
            // you can sit on the high one without your head in the roof
            assert!(box_.max.y - bench.max.y > 1.0);

            for one in &stove {
                assert!(!overlap(bench, one), "a bench is in the stove");
            }
        }
    }

    /// Spec 0008: every lamp is in a sconce.
    ///
    /// Not merely "there are sconces and there are lamps". Those were two lists
    /// of where the light in this room comes from, and they drifted the way two
    /// lists always do: the lamps ran along the ceiling and the fittings stood
    /// on a wall, so the ceiling glowed at nothing and every sconce was dark.
    #[test]
    fn every_lamp_is_in_a_sconce() {
        let bowls = sconces(REACHES);
        let lit = lamps(REACHES);

        assert!(!bowls.is_empty(), "a room with no fittings in it");
        assert_eq!(lit.len(), bowls.len(), "a lamp that is not in a sconce");

        for lamp in &lit {
            let bowl = bowls
                .iter()
                .min_by(|one, other| {
                    one.distance_squared(*lamp)
                        .total_cmp(&other.distance_squared(*lamp))
                })
                .expect("a sconce to sit in");

            assert!(
                lamp.distance(*bowl) < SCONCE.y,
                "a lamp at {:?} is {} from the nearest sconce",
                lamp,
                lamp.distance(*bowl)
            );
            // and above it, which is where the light leaves a bowl
            assert!(lamp.y > bowl.y, "a lamp under its own sconce");
        }

        // down both long walls, so the room is lit from both sides
        let side = near(REACHES);
        let far_side = side + SPAN;
        assert!(
            bowls.iter().any(|at| at.z < side + SPAN * 0.5)
                && bowls.iter().any(|at| at.z > far_side - SPAN * 0.5),
            "every sconce is on one wall"
        );
    }

    /// Spec 0201: nothing of this room has a face in the cellar's floor.
    ///
    /// Jake, 2026-12-16, at the open door: stippling across the
    /// threshold. The cellar's slab runs south to the middle of the wall
    /// the two rooms share and the flight is cut through the last 0.15 of
    /// it, so the first tread's top and that slab's top were equal to the
    /// bit over a strip 3.4 wide, both drawn. Which one a pixel got was
    /// the depth buffer's coin flip, so it striped at one size of window
    /// and not at another, and a close look showed nothing.
    ///
    /// **Asked of every box of the room and not of the tread**, because
    /// the fault is a plane shared with a neighbour and the first tread is
    /// only where it happened. The control is taking
    /// [`UNDER_THE_CELLAR`] out, which puts the two tops 0.0 apart.
    #[test]
    fn nothing_of_this_room_is_laid_in_the_cellars_floor() {
        let ground = cellar::ground(REACHES);
        let mut over = 0;

        for box_ in solid(REACHES) {
            let laps = box_.min.x < ground.max.x
                && box_.max.x > ground.min.x
                && box_.min.z < ground.max.z
                && box_.max.z > ground.min.z;

            if !laps {
                continue;
            }

            over += 1;

            assert!(
                (box_.max.y - ground.max.y).abs() > 1e-3,
                "a box from {:?} to {:?} has its top in the cellar's floor, \
                 which is at {}",
                box_.min,
                box_.max,
                ground.max.y
            );
        }

        assert!(
            over > 0,
            "nothing of this room is under the cellar at all, so this test \
             is asking nothing"
        );
    }

    /// Spec 0201's way down is lit, which it was not.
    ///
    /// Jake, 2026-12-16, in the cellar with the door open: a flat navy
    /// field where the stair should be. The shaft runs six metres and
    /// drops 4.6, and the nearest lamp to the head of it was the cellar's,
    /// on the far side of a wall. Every face in it measured 29,32,94, the
    /// treads and the floor included, which is what one ambient and no
    /// lamp looks like.
    ///
    /// **Walked rather than counted.** That there are sconces in the shaft
    /// is not the claim; that no step of the flight is out of reach of one
    /// is. The control is taking the well's block out of [`sconces`],
    /// which leaves the head of the flight 5.13 from the nearest lamp
    /// against a reach of 2.9.
    #[test]
    fn the_way_down_to_the_baths_is_lit() {
        let lit = lamps(REACHES);
        let shaft = well(REACHES);
        let run = well_runs();
        let steps = well_steps();

        for n in 0..=steps {
            let along = run * n as f32 / steps as f32;
            // in the middle of the flight, at the height of somebody on
            // the tread under them
            let at = vec3(
                shaft.center().x,
                -cellar::DOWN - along * DUG / run + crate::EYE,
                shaft.min.z + along,
            );
            let nearest = lit
                .iter()
                .fold(f32::MAX, |so_far, lamp| so_far.min(at.distance(*lamp)));

            assert!(
                nearest < LAMP_RANGE,
                "{:.1} m down the flight the nearest lamp is {:.2} away, and \
                 one carries {:.2}",
                along,
                nearest,
                LAMP_RANGE
            );
        }
    }

    /// Spec 0008: every lamp is inside the room it lights.
    ///
    /// The nook hung a sconce in its own doorway once, from a list of walls
    /// that had stopped matching the walls.
    ///
    /// **The room or the well**, since spec 0201 made the way in a shaft
    /// and 2026-12-16 put lamps down it. The shaft is this room's own, cut
    /// through this room's roof and drawn off this room's lists, and it is
    /// outside the box the room's air fills. Both boxes rather than their
    /// union, so a lamp still has to be inside one of them: what this
    /// catches is a fitting hung in the open, and a hole between two boxes
    /// is exactly where that happens.
    #[test]
    fn every_lamp_is_in_the_room() {
        let walls = room(REACHES);
        let shaft = well(REACHES);

        for lamp in lamps(REACHES) {
            let held = |box_: Aabb| {
                lamp.x > box_.min.x
                    && lamp.x < box_.max.x
                    && lamp.z > box_.min.z
                    && lamp.z < box_.max.z
                    && lamp.y > box_.min.y
                    && lamp.y < box_.max.y
            };

            assert!(
                held(walls) || held(shaft),
                "a lamp at {:?} is in neither a room from {:?} to {:?} nor a \
                 well from {:?} to {:?}",
                lamp,
                walls.min,
                walls.max,
                shaft.min,
                shaft.max
            );
        }

        // and the sauna's is inside the sauna
        let stove = stove_lamp(REACHES);
        let box_ = sauna(REACHES);
        assert!(
            stove.x > box_.min.x
                && stove.x < box_.max.x
                && stove.z > box_.min.z
                && stove.z < box_.max.z
                && stove.y < box_.max.y,
            "the stove's lamp at {:?} is outside the sauna",
            stove
        );
    }

    /// Spec 0008: the sauna's door fills its doorway when it is shut.
    ///
    /// A pane that does not fill the hole is a hole with glass beside it, which
    /// is what the first one was: hinged at the middle of the opening rather
    /// than its edge, it covered half.
    ///
    /// **Read across x since spec 0220.** The doorway used to be in a wall
    /// facing along x and is now in one facing along z, so the width of a
    /// door and the thickness of it have swapped axes. Read the old way
    /// this came back as a pane 4.5 cm across a door 1.1 wide, which is
    /// the thickness of the glass.
    #[test]
    fn the_glass_fills_the_doorway_when_it_is_shut() {
        let shut = sauna_leaf_box(REACHES, 0.0);

        assert!(
            shut.size().x >= SAUNA_DOOR - 1e-4,
            "a pane {} across a door {} wide",
            shut.size().x,
            SAUNA_DOOR
        );
        assert!(
            shut.size().y > crate::EYE,
            "a pane {} tall for an eye at {}",
            shut.size().y,
            crate::EYE
        );
        // and it is in the opening rather than beside it
        let box_ = sauna(REACHES);
        assert!(
            (shut.center().x - box_.center().x).abs() < 1e-4,
            "the glass is at {} and the doorway at {}",
            shut.center().x,
            box_.center().x
        );
    }

    /// Spec 0008: and swings clear of it when it is open.
    #[test]
    fn the_glass_swings_out_of_the_way() {
        let box_ = sauna(REACHES);
        let open = sauna_leaf_box(REACHES, 1.0);
        let hole = Aabb::from_center_size(
            vec3(box_.center().x, box_.center().y, box_.max.z),
            vec3(
                SAUNA_DOOR - crate::RADIUS * 2.0,
                SAUNA.y - SAUNA_CLEARS * 2.0,
                THICK,
            ),
        );

        assert!(
            !overlap(&open, &hole),
            "the open door is still across the way in: {:?} against {:?}",
            open,
            hole
        );
        // and it is hinged rather than slid: it is still touching its own edge
        let shut = sauna_leaf_box(REACHES, 0.0);
        assert!(
            (open.min.x - shut.min.x).abs() < 0.2,
            "the door moved sideways from {} to {}",
            shut.min.x,
            open.min.x
        );
    }

    /// Spec 0008: steam rises, fades at both ends, and stays over the water it
    /// comes off.
    ///
    /// A pure function of the clock, so there is nothing kept and nothing to
    /// reset. The same time gives the same steam, which is what makes it
    /// Spec 0222: nothing of the baths stands inside the sauna.
    ///
    /// **The seat did, and had since the sauna was put in that corner.**
    /// `SEAT` was 2.6 long, written when the run from the doorway ended in
    /// an empty corner. 1.46 metres of it was inside the sauna, with its
    /// legs and its moulding, and spec 0221 made the sauna longer without
    /// anything noticing. Jake, 2026-12-09, standing in it: *clipping in
    /// the sauna.*
    ///
    /// Asked of everything the room draws except the pieces the sauna is
    /// built from, which lap each other on purpose, and asked of the air the sauna
    /// encloses rather than of its timber, because a thing touching the
    /// outside of the wall is furniture against a wall and a thing inside
    /// it is in the room with you.
    ///
    /// **Its control is that it failed four times writing it**, each on
    /// something different and each real: the seat at 1.46 m, a pier at
    /// 0.10, the dado's band at 0.075 and a sconce's bracket at 0.06. The
    /// room's end wall is the sauna's fourth wall, per spec 0220, so
    /// everything that stands proud of that wall stands inside the sauna.
    #[test]
    fn nothing_of_the_baths_stands_in_the_sauna() {
        let box_ = sauna(REACHES);
        let inner = Aabb::new(
            box_.center() - box_.size() * 0.5,
            box_.center() + box_.size() * 0.5,
        );
        let mut worst = (0.0f32, String::new());
        // **The sauna's own pieces, asked of the sauna rather than of their
        // material.** Spec 0223. This read `Timber | Bench | Stove`, which
        // let the sauna's own lantern through as `Brass` and would have let
        // any later fitting through too, while a stray sconce bracket in
        // the same material had to stay catchable.
        let own = timber(REACHES);

        for (one, made) in built(REACHES)
            .into_iter()
            .chain(fittings(REACHES))
            .chain(ceiling(REACHES))
        {
            if own
                .iter()
                .any(|(mine, _)| mine.min == one.min && mine.max == one.max)
            {
                continue;
            }
            let over = (one.max.min(inner.max) - one.min.max(inner.min)).min_element();

            if over > worst.0 {
                worst = (over, format!("{:?} {:.2?}..{:.2?}", made, one.min, one.max));
            }
        }

        assert!(
            worst.0 < 1e-3,
            "{:.3} m of the baths stands inside the sauna: {}",
            worst.0,
            worst.1
        );
    }

    /// Spec 0222: and the seat is still a seat.
    ///
    /// **Because the other way to pass the test above is no seat at all.**
    /// The length is a gap now, and a gap can close: move the sauna or the
    /// doorway and this is what says so, rather than the room quietly
    /// losing its only furniture.
    #[test]
    fn the_seat_is_long_enough_to_sit_on() {
        let (_, long) = seat(REACHES);

        assert!(
            long.x >= 0.9,
            "a seat {:.2} m long is a ledge, not somewhere to sit between \
             one thing and the next",
            long.x
        );
    }

    /// Spec 0245: a sauna whose door is shut is full of steam.
    ///
    /// **The weakest test in this file and it is still the right one.**
    /// What broke was not the arithmetic, it was that the start and the
    /// target were written out separately and only one of them was a
    /// settled room. There is no assertion that can say "and nobody wrote
    /// the number down a third time"; what holds that is both callers
    /// going through this function. This pins what it answers.
    #[test]
    fn a_shut_sauna_is_full_of_steam() {
        assert_eq!(steamy(false), 1.0, "a shut sauna is not full");
        assert_eq!(steamy(true), 0.0, "an open sauna holds its steam");
        assert!(
            !fug(sauna(REACHES), 40.0, steamy(false), Vec3::ZERO).is_empty(),
            "a shut sauna has nothing in it"
        );
    }

    /// Spec 0244: the fug is a density and not a count, so it follows the
    /// room it fills.
    ///
    /// **Because the room grew this morning and the fug did not.** Spec
    /// 0242 took the sauna from 4.8 long to 7.2 and the flat 56 puffs in
    /// it thinned by a third without anybody touching them. Jake, an hour
    /// later: *the steam in the sauna should be denser, thicker.* Part of
    /// that was a change nobody made.
    ///
    /// Its control is a count, which reads 1.00 here and fails.
    #[test]
    fn the_fug_follows_the_room_it_fills() {
        let eye = vec3(0.0, 0.0, 9.0);
        let how_many = |long: f32| {
            fug(
                Aabb::from_center_size(Vec3::ZERO, vec3(2.7, 2.4, long)),
                40.0,
                1.0,
                eye,
            )
            .len() as f32
        };
        let grew = how_many(7.2) / how_many(4.8);

        assert!(
            (grew - 1.5).abs() < 0.05,
            "a room half as long again holds {:.2} times the fug",
            grew
        );
    }

    /// Spec 0223, as spec 0244 rewrote it: no puff of the fug has a shape
    /// you can walk round.
    ///
    /// **Jake sent a picture of it from the bench**, 2026-12-09, and the
    /// whole view was soft spheres. In a room 2.7 metres wide your head is
    /// inside them, so what reads is the shape of each one and not the
    /// column they make. Spec 0223 answered that by flattening the sphere
    /// and this one by taking it away: a puff is a face square to the eye,
    /// which has no shape of its own from anywhere.
    ///
    /// So the claim moved with it. It was the height against the width,
    /// which a quad does not have; it is now the face's normal against the
    /// way to the eye. The control is dropping `facing` from the turn,
    /// which leaves the roll and fails at once.
    #[test]
    fn every_puff_of_the_fug_is_square_to_the_eye() {
        let eye = vec3(-18.9, -6.4, -8.0);
        let puffs = fug(sauna(REACHES), 40.0, 1.0, eye);
        let worst = puffs
            .iter()
            .map(|(at, turn, _, _, _)| (*turn * Vec3::Y).dot((eye - *at).normalize_or(Vec3::Z)))
            .fold(1.0f32, f32::min);

        assert!(
            worst > 0.999,
            "a puff whose face reads {:.3} against the way to the eye is \
             turned {:.1} degrees away from it",
            worst,
            worst.clamp(-1.0, 1.0).acos().to_degrees()
        );
        assert!(!puffs.is_empty(), "a full sauna has steam in it");
    }

    /// Spec 0223: and the stove lights the whole of its own room.
    #[test]
    fn the_stove_reaches_the_far_end_of_the_sauna() {
        let box_ = sauna(REACHES);
        let lamp = stove_lamp(REACHES);
        let (lo, hi) = (
            box_.center() - box_.size() * 0.5,
            box_.center() + box_.size() * 0.5,
        );
        let mut furthest = 0.0f32;

        for x in [lo.x, hi.x] {
            for y in [lo.y, hi.y] {
                for z in [lo.z, hi.z] {
                    furthest = furthest.max(lamp.distance(vec3(x, y, z)));
                }
            }
        }

        assert!(
            SAUNA_RANGE >= furthest,
            "a lamp reaching {:.1} m in a room {:.1} m across leaves the far \
             end black, and then the steam is the only lit thing in it",
            SAUNA_RANGE,
            furthest
        );
    }

    /// Spec 0223: no dressing of the room stands in the sauna's wall.
    ///
    /// **Flush counts.** `nothing_of_the_baths_stands_in_the_sauna` asks
    /// whether a thing is in the sauna's air, and a pier whose face lands
    /// exactly in the plane of the sauna's back timber is not: it overlaps
    /// by nothing. It still fights, because two exposed faces in one plane
    /// always do, and it showed as a pale strip hanging the full height of
    /// the back wall. So this one asks of the sauna's outside instead.
    ///
    /// Its control is a margin of zero, which is what the build used and
    /// which puts the pier back.
    #[test]
    fn no_dressing_of_the_room_stands_in_the_saunas_wall() {
        let box_ = sauna(REACHES);
        let grown = box_.size() * 0.5 + Vec3::splat(crate::room::THICK);
        let (lo, hi) = (box_.center() - grown, box_.center() + grown);
        let mut worst = (0.0f32, String::new());

        for (one, made) in fittings(REACHES) {
            if !matches!(made, Made::Pier | Made::Dado | Made::Band) {
                continue;
            }
            let over = (one.max.min(hi) - one.min.max(lo)).min_element();

            if over > worst.0 {
                worst = (over, format!("{:?} {:.2?}..{:.2?}", made, one.min, one.max));
            }
        }

        assert!(
            worst.0 < 1e-3,
            "{:.3} m of the room's wall dressing is in the sauna's own wall: {}",
            worst.0,
            worst.1
        );
    }

    /// Spec 0241: a puff is a smear, it lies down on the water, and it is
    /// square to the eye.
    ///
    /// **Because every one of them was a ball, and then a disc.** Jake,
    /// 2026-12-09: *the steam could be more realistic and less spherical*,
    /// which made them ellipsoids; and 2026-12-10: *not blobs of steam, not
    /// spheroids*, which is what an ellipsoid of one flat alpha still reads
    /// as from any angle. The half of that answer which is arithmetic is
    /// here. The other half is the picture a puff wears, which
    /// [`the_face_has_no_edge_to_it`] holds.
    ///
    /// Spec 0221's test asked of the two radii that used to be equal and of
    /// the turn. A quad has one pair of radii and its turn is no longer
    /// free, so both questions are put differently: wider than it is tall,
    /// and pointing at the eye.
    /// Spec 0246: the bubbles do not lie in rows on the crust's own grid.
    ///
    /// **Jake, on a clip, 2026-12-10:** *the bubbles have weird angular
    /// structure to their clumping.* Seven of them jittered inside a cell
    /// and never leaving it is a stratified sample: every cell holds
    /// about the same number and none reaches its neighbour, so what
    /// comes out is rows 12.8 cm apart however well each cell is
    /// shuffled.
    ///
    /// Asked of where a bubble sits inside a cell, pooled over both axes
    /// because one axis alone is too few to read. Flat is the claim. Its
    /// control is `LUMP_THROW` back at 0.5, where the middle of a cell
    /// holds a fifth more than its edge, which is the row.
    #[test]
    fn the_bubbles_do_not_lie_in_rows() {
        let (over, wide, _) = tub(REACHES);
        let eye = over + vec3(0.0, 1.4, 4.0);
        let flat = |_: f32, _: f32| over.y;
        let got = lumps(over, wide, 40.0, eye, &flat);
        let step = wide / FOAM_CELLS as f32;
        let from = vec2(over.x - wide * 0.5, over.z - wide * 0.5);
        let mut bins = [0usize; 10];

        assert!(got.len() > 2000, "only {} bubbles to read", got.len());

        for (at, _) in &got {
            for along in [(at.x - from.x) / step, (at.z - from.y) / step] {
                bins[((along + 0.5).rem_euclid(1.0) * 10.0) as usize % 10] += 1;
            }
        }

        let edge = (bins[0] + bins[9]) as f32 * 0.5;
        let middle = (bins[4] + bins[5]) as f32 * 0.5;

        assert!(
            middle / edge < 1.10,
            "the middle of a cell holds {:.2} times what its edge does, so \
             the bubbles are in rows: {:?}",
            middle / edge,
            bins
        );
    }

    /// Spec 0246: no bubble stands on open water.
    ///
    /// **The net under `LUMP_THROW`.** A bubble may be thrown a whole
    /// cell out of the one that was tested now, and a cell from the
    /// shoreline is the pool, so the reading that lets it stand has to be
    /// taken where it stands. There was never a test on this: the note in
    /// `lumps` says 44 of the first 12,217 were sitting on open water
    /// when the throw was half what it is now, and that was found by
    /// counting once and fixed without one.
    ///
    /// Its control is the old shortcut, where the cell's corner answers
    /// for everything thrown off it once the crust is deep enough there.
    #[test]
    fn no_bubble_stands_on_open_water() {
        let (over, wide, _) = tub(REACHES);
        let eye = over + vec3(0.0, 1.4, 4.0);
        let flat = |_: f32, _: f32| over.y;
        let got = lumps(over, wide, 40.0, eye, &flat);
        let mut adrift = 0;
        let mut worst = f32::INFINITY;

        for (at, _) in &got {
            let deep = foam_at(over, wide, vec3(at.x, over.y, at.z), 40.0);

            if deep < LUMP_FROM {
                adrift += 1;
                worst = worst.min(deep);
            }
        }

        assert_eq!(
            adrift,
            0,
            "{} of {} bubbles stand where the crust is under {:.4} deep, \
             the thinnest on {:.4}",
            adrift,
            got.len(),
            LUMP_FROM,
            worst
        );
    }

    /// Spec 0247: the stove's plume reads against the fug it stands in,
    /// and stays under the roof.
    ///
    /// **Thicker than the room, or it is not a plume.** The numbers were
    /// set by arithmetic when spec 0241 rewrote this steam, and nobody
    /// looked; spec 0244 then put 210 puffs of fug in the same air at
    /// 0.068 apiece against the plume's 34 at 0.05. A camera a metre and
    /// a half from the stones showed nothing over them at all. Its
    /// control is `thick` back at 0.06.
    ///
    /// The roof half is here because thickening a plume is the change
    /// that makes it poke through one: `rises` at 1.4 puts the top puff's
    /// own top 3 cm over the ceiling, and that is its control.
    #[test]
    fn the_stoves_plume_reads_against_the_fug() {
        let over = stove_lamp(REACHES);
        let eye = over + vec3(1.4, 0.3, 1.4);
        let room = sauna(REACHES);
        let plume = steam(over, STOVE.x, 40.0, eye, &STOVE_STEAM);
        let standing = fug(room, 40.0, 1.0, eye);
        let thickest = |of: &[(Vec3, glam::Quat, Vec3, f32, usize)]| {
            of.iter().map(|(_, _, _, t, _)| *t).fold(0.0f32, f32::max)
        };
        let (hot, round) = (thickest(&plume), thickest(&standing));

        assert!(
            hot > round * 2.0,
            "a plume {:.3} thick in a fug {:.3} thick is a wisp inside a \
             cloud",
            hot,
            round
        );

        let mut over_the_roof = 0;
        for (at, _, size, _, _) in &plume {
            if at.y + size.z * 0.5 > room.max.y {
                over_the_roof += 1;
            }
        }

        assert_eq!(
            over_the_roof,
            0,
            "{} of {} puffs stand through a roof at {:.2}",
            over_the_roof,
            plume.len(),
            room.max.y
        );
    }

    /// Spec 0248: no border round a bath shares a plane with the floor it
    /// is laid on.
    ///
    /// **Both faces, not just the top.** Spec 0219 lifted the tub's border
    /// out of the floor's top plane and stopped it speckling there, and
    /// left its inner face flush with the slab's cut face at the lip: 29 cm
    /// of it, 18.8 m along each of the four sides. That is the band Jake
    /// photographed. Its control is `TUB_BORDER_BACK` at 0.
    ///
    /// Written over every Tile and Band in the room rather than over the
    /// tub's four, so the pool's border is held to the same thing without
    /// anybody remembering to come back.
    #[test]
    fn no_border_shares_a_plane_with_its_floor() {
        let built: Vec<(Aabb, Made)> = built(REACHES)
            .into_iter()
            .chain(fittings(REACHES))
            .chain(ceiling(REACHES))
            .collect();
        let mut flush = Vec::new();

        for (i, (a, what)) in built.iter().enumerate() {
            for (b, other) in built.iter().skip(i + 1) {
                if !matches!(
                    (what, other),
                    (Made::Tile, Made::Band) | (Made::Band, Made::Tile)
                ) {
                    continue;
                }

                // every pairing of the two boxes' faces in one axis, near
                // and far alike: a border can be flush with the slab it is
                // laid in on either side of it
                let lap = a.max.min(b.max) - a.min.max(b.min);
                let faces = [
                    ("x", a.min.x, b.max.x, lap.y.min(lap.z)),
                    ("x", a.max.x, b.min.x, lap.y.min(lap.z)),
                    ("x", a.min.x, b.min.x, lap.y.min(lap.z)),
                    ("x", a.max.x, b.max.x, lap.y.min(lap.z)),
                    ("y", a.min.y, b.max.y, lap.x.min(lap.z)),
                    ("y", a.max.y, b.min.y, lap.x.min(lap.z)),
                    ("y", a.min.y, b.min.y, lap.x.min(lap.z)),
                    ("y", a.max.y, b.max.y, lap.x.min(lap.z)),
                    ("z", a.min.z, b.max.z, lap.x.min(lap.y)),
                    ("z", a.max.z, b.min.z, lap.x.min(lap.y)),
                    ("z", a.min.z, b.min.z, lap.x.min(lap.y)),
                    ("z", a.max.z, b.max.z, lap.x.min(lap.y)),
                ];

                for (name, pa, pb, over) in faces.iter().copied() {
                    if (pa - pb).abs() < 1e-3 && over > 1e-3 {
                        flush.push(format!(
                            "{} at {:.3}, {:.2} m of it, between {:?} and {:?}",
                            name, pa, over, what, other
                        ));
                    }
                }
            }
        }

        assert!(
            flush.is_empty(),
            "{} faces of a border lie in a face of the floor:\n  {}",
            flush.len(),
            flush.join("\n  ")
        );
    }

    /// Spec 0254: every clock's gaps are within a frame of each other, so
    /// a painted thing that moves does not run at a third speed and then
    /// at triple.
    ///
    /// **Both halves, because either alone is easy and wrong.** One cut a
    /// frame on its own is satisfied by a schedule that only ever cuts the
    /// crust, and each clock getting its count on its own is satisfied by
    /// cutting everything owed whenever it falls due, which is the chop
    /// spec 0249 was about. The control for the spacing is the chooser
    /// this replaced, whose caustic gaps ran 3, 4, 5, 7, 8 and 9 frames.
    ///
    /// **Renamed by spec 0262**, which took the crust out of the rotation:
    /// the frames are no longer one cut each and the half of this that
    /// said so has gone to `the_crust_is_cut_every_frame_and_shares_with_
    /// only_one_other`. What is left is the half 0254 was actually about.
    ///
    /// A minute at sixty frames.
    #[test]
    fn the_baths_cut_on_a_clock_and_nothing_falls_behind() {
        let frames = 3600;
        let mut ran = [0u32; 4];
        let mut last = [None; 4];
        let mut gaps: Vec<Vec<usize>> = vec![Vec::new(); 4];

        for frame in 0..frames {
            for (which, due) in what_to_cut(frame).iter().enumerate() {
                if !due {
                    continue;
                }

                ran[which] += 1;

                // from the clock's own first cut, since the gap before that
                // one is the gap to the start of the run and not to a cut
                if let Some(was) = last[which] {
                    gaps[which].push(frame - was);
                }

                last[which] = Some(frame);
            }
        }

        for n in 0..CUT_EVERY.len() {
            // the period said the other way up, which is the only place
            // a rate is wanted now
            let rate = 60.0 / CUT_EVERY[n] as f32;
            let wanted = (frames as f32 / 60.0 * rate) as u32;

            assert!(
                ran[n] + 2 >= wanted && ran[n] <= wanted + 2,
                "clock {} wanted {} cuts in the minute and got {}",
                n,
                wanted,
                ran[n]
            );

            let short = *gaps[n].iter().min().unwrap();
            let long = *gaps[n].iter().max().unwrap();

            assert_eq!(
                long,
                short,
                "{}",
                format_args!(
                    "clock {} at {} a second runs {} frames between cuts at \
                     its tightest and {} at its loosest, and anything it \
                     paints steps",
                    n, rate, short, long
                )
            );
        }
    }

    /// Specs 0262 and 0263: the crust and the caustic are cut on every
    /// frame, and never more than one of the other two lands beside them.
    ///
    /// **Both halves, because either alone is easy and wrong.** The two
    /// every frame on their own is satisfied by a schedule that cuts
    /// everything every frame, which is the chop spec 0249 was about. One
    /// clock beside them on its own is satisfied by never cutting either.
    ///
    /// What the frame costs is why the second half is here. 0251 measured
    /// the crust and the lumps together at 6.28 ms against a frame of
    /// 16.7; threaded, the crust is 1.9 ms and the caustic a quarter of
    /// one, so those two with the lumps is 4.7 at the worst. A fourth
    /// would put it back over.
    ///
    /// Its control is the schedule 0262 shipped: `[1, 4, 6, 6]` on
    /// `[0, 0, 1, 3]`, where the caustic is cut on one frame in six and
    /// the first assert fails on frame 1.
    #[test]
    fn the_crust_and_the_caustic_are_cut_every_frame() {
        for frame in 0..600 {
            let due = what_to_cut(frame);

            for (which, what) in [(CUT_CRUST, "crust"), (CUT_CAUSTIC, "caustic")] {
                assert!(
                    due[which],
                    "the {} is not cut on frame {}, so it stands still for it",
                    what, frame
                );
            }

            let beside: Vec<usize> = [CUT_LUMPS, CUT_FACE]
                .iter()
                .copied()
                .filter(|which| due[*which])
                .collect();

            assert!(
                beside.len() <= 1,
                "{}",
                format_args!(
                    "frame {} cuts the crust, the caustic and {:?} beside \
                     them, and those three are already 4.7 ms of the \
                     frame's 16.7",
                    frame, beside
                )
            );
        }
    }

    /// Spec 0261: the threaded cut reads every node of the grid exactly
    /// once.
    ///
    /// **The one thing splitting the field could get wrong.** The rows
    /// are handed out in runs and the last run is short, so an off-by-one
    /// at either end drops a band of the crust or reads it twice, and
    /// neither shows in a vertex count: a dropped band is foam that is
    /// not there and a doubled one is foam drawn over itself. Counted at
    /// the water, which the cut asks once a node.
    ///
    /// Its control is the arithmetic: `div_ceil` to `div_floor` in
    /// `foam_skin` and the last rows go unread.
    #[test]
    fn every_node_of_the_crust_is_read_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let (at, _, _) = tub(12.0);
        let asked = AtomicUsize::new(0);

        let _ = foam_skin(at, TUB, 9.0, &|_x, _z| {
            asked.fetch_add(1, Ordering::Relaxed);
            at.y
        });

        let nodes = FOAM_CELLS + 1;

        assert_eq!(
            asked.load(Ordering::Relaxed),
            nodes * nodes,
            "{}",
            format_args!(
                "the cut is split over {} threads and between them they                  should read the grid's {} nodes once each",
                crews(),
                nodes * nodes
            )
        );
    }

    /// Spec 0252: the wall tiling lies on its wall rather than in it, faces
    /// into the room, and steps round the sauna.
    ///
    /// **The middle claim is the one that bit.** All five quads drew and
    /// none was visible: `looks` is the axis the wall lies on, which reads
    /// like the way it faces, so written the way it sounds every quad
    /// showed the room its back and nothing complained anywhere. Held
    /// against `wall_runs`, which is the one place that says which side of
    /// a wall the room is on. Its control is the sign.
    ///
    /// `FACING_PROUD` at nought is the control for the first claim, and
    /// the sauna sitting against a wall is what the third is for.
    #[test]
    fn the_wall_tiling_lies_on_the_wall_and_not_in_it() {
        let runs = wall_runs(REACHES);
        let quads = facing(REACHES);

        assert!(!quads.is_empty(), "no tiling on any wall of the baths");

        for (at, size, looks) in &quads {
            // the run this quad is on: the one whose face it stands off, and
            // whose way into the room is the way this quad faces
            let on = runs.iter().find(|(face, into, _, _)| {
                *into == -*looks
                    && match looks.x.abs() > 0.5 {
                        true => (at.x - face.x).abs() < PIER_OUT,
                        false => (at.z - face.z).abs() < PIER_OUT,
                    }
            });
            let Some((face, into, _, _)) = on else {
                panic!(
                    "the tile quad at {:.2?} faces {:.1?}, which is no wall \
                     of this room: written with the sign of `looks` the way \
                     it reads, every one of them faces its own wall",
                    at, looks
                );
            };

            let off = match looks.x.abs() > 0.5 {
                true => (at.x - face.x) * into.x,
                false => (at.z - face.z) * into.z,
            };

            // off the wall by something, and by less than the dressing, so
            // the tiling is not in the wall's plane and the piers and the
            // dado still stand in front of it. Against a number of its own
            // and not against `FACING_PROUD`, which is the constant this is
            // here to hold: read off the thing it guards, nought passed.
            assert!(
                off > 1e-4 && off < PIER_OUT,
                "the tile quad at {:.2?} stands {} off its wall, which wants \
                 to be more than nothing and less than the {} a pier stands",
                at,
                off,
                PIER_OUT
            );

            // the quad as the thin slab it is, laid the way its wall runs
            let box_ = Aabb::from_center_size(
                *at,
                match looks.x.abs() > 0.5 {
                    true => vec3(FACING_PROUD, size.y, size.x),
                    false => vec3(size.x, size.y, FACING_PROUD),
                },
            );

            assert!(
                !in_the_sauna(REACHES, &box_),
                "a tile quad at {:.2?} runs through the sauna",
                at
            );
        }
    }

    /// Spec 0255: the baths' own light leans green, and casting it costs
    /// the room no brightness.
    ///
    /// **Both halves, because each alone is trivially had.** Green leading
    /// is had by multiplying green by anything, which is a brighter room
    /// and a different question; holding the brightness is had by doing
    /// nothing at all. The controls are a cast of one, which leaves the
    /// building's blue, and one of (2, 4, 2), which leans green by turning
    /// the lights up.
    #[test]
    fn the_baths_cast_their_own_green_without_turning_the_lights_up() {
        let plain = crate::sky::indoors() * DIM;
        let cast = plain * POOL_CAST;

        assert!(
            cast.y > cast.x && cast.y > cast.z,
            "the baths' light is {:.4?}, which does not lead with green",
            cast
        );

        let was = plain.element_sum();
        let now = cast.element_sum();

        assert!(
            (now / was - 1.0).abs() < 0.15,
            "casting the baths' light green took it from {:.4} to {:.4}, \
             which is a dimmer and not a colour",
            was,
            now
        );
    }

    #[test]
    fn no_puff_is_a_disc() {
        let over = vec3(0.0, 0.0, 0.0);
        let eye = vec3(5.0, 1.3, 4.0);
        let puffs = steam(over, 18.0, 3.25, eye, &TUB_STEAM);
        let mut square = 0;
        let mut askew = 0.0f32;

        for (at, turn, size, _, face) in &puffs {
            if size.x <= size.z {
                square += 1;
            }
            assert!(*face < STEAM_FACES, "a puff wearing picture {}", face);

            // the quad's own up, which the turn puts along the way to the eye
            let facing = (*turn * Vec3::Y).dot((eye - *at).normalize());

            askew = askew.max(1.0 - facing);
        }

        assert!(
            square == 0,
            "{} of {} puffs are as tall as they are wide, so they are discs \
             and not smears",
            square,
            puffs.len()
        );
        assert!(
            askew < 1e-3,
            "a puff is turned {:.4} off the eye, so you can walk round the \
             edge of it",
            askew
        );

        // and the sheet on the water is flatter than the wisps leaving it
        let flatness = |puff: &(Vec3, glam::Quat, Vec3, f32, usize)| puff.2.z / puff.2.x;
        let low: Vec<f32> = puffs
            .iter()
            .filter(|puff| puff.0.y < over.y + PUFF_FROM + TUB_STEAM.rises * 0.1)
            .map(flatness)
            .collect();
        let high: Vec<f32> = puffs
            .iter()
            .filter(|puff| puff.0.y > over.y + PUFF_FROM + TUB_STEAM.rises * 0.7)
            .map(flatness)
            .collect();
        let mean = |of: &[f32]| of.iter().sum::<f32>() / of.len() as f32;

        assert!(
            low.len() > 10 && high.len() > 10,
            "{} low puffs and {} high ones is too few to compare",
            low.len(),
            high.len()
        );
        assert!(
            mean(&low) * 1.5 < mean(&high),
            "the sheet on the water is {:.2} as tall as it is wide and the \
             wisps over it are {:.2}, which is the same shape at two sizes",
            mean(&low),
            mean(&high)
        );
    }

    /// Spec 0241: the puff's picture is soft all the way out, and holds
    /// together in the middle.
    ///
    /// **Both halves, because either one alone is wrong.** A picture that
    /// only fades at the rim is a disc with a blurred edge, which is the
    /// shape this is here to stop; and a picture thresholded until it is
    /// lace is a spatter, which was the first thing tried for the crust and
    /// came back as chips. So: nothing survives at the quad's own edge, and
    /// the middle is mostly covered.
    #[test]
    fn the_face_has_no_edge_to_it() {
        let face = steam_face(0);
        let wide = STEAM_FACE as usize;
        let alpha = |x: usize, y: usize| face.levels[0].pixels[(y * wide + x) * 4 + 3];

        let mut rim = 0u8;
        for n in 0..wide {
            for (x, y) in [(n, 0), (n, wide - 1), (0, n), (wide - 1, n)]
                .iter()
                .copied()
            {
                rim = rim.max(alpha(x, y));
            }
        }
        assert_eq!(rim, 0, "the picture reaches its own edge at {}", rim);

        // the middle quarter, which is where the body of it is
        let (from, to) = (wide * 3 / 8, wide * 5 / 8);
        let middle: Vec<u8> = (from..to)
            .flat_map(|y| (from..to).map(move |x| (x, y)))
            .map(|(x, y)| alpha(x, y))
            .collect();
        let covered = middle.iter().filter(|a| **a > 80).count();

        assert!(
            covered * 2 > middle.len(),
            "only {} of the middle {} is covered, so the puff is lace",
            covered,
            middle.len()
        );

        // and it gets there gradually: a quarter of the way out it is
        // already well short of the middle's own
        let mean = |of: &[u8]| of.iter().map(|a| *a as u32).sum::<u32>() / of.len() as u32;
        let ring: Vec<u8> = (0..wide)
            .flat_map(|y| (0..wide).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let (dx, dy) = (
                    *x as f32 / wide as f32 * 2.0 - 1.0,
                    *y as f32 / wide as f32 * 2.0 - 1.0,
                );
                let out = (dx * dx + dy * dy).sqrt();

                (0.6..0.7).contains(&out)
            })
            .map(|(x, y)| alpha(x, y))
            .collect();

        assert!(
            mean(&ring) * 2 < mean(&middle),
            "the picture is {} at the middle and still {} two thirds of the \
             way out, which is a disc",
            mean(&middle),
            mean(&ring)
        );
    }

    /// Spec 0008: the steam rises off the water and gives out as it goes,
    /// and spec 0241: it is thickest where it leaves it.
    ///
    /// Drawable without state: a pure function of the clock and the eye, so
    /// there is nothing to seed and nothing to reset.
    #[test]
    fn the_steam_rises_and_fades() {
        let over = vec3(0.0, 0.0, 0.0);
        let eye = vec3(5.0, 1.3, 4.0);
        let wide = 18.0;
        let how = &TUB_STEAM;
        let at_now = || steam(over, wide, 3.25, eye, how);

        // the same moment gives the same steam
        assert_eq!(at_now().len(), at_now().len());
        for (one, other) in at_now().iter().zip(at_now()) {
            assert_eq!(one.0, other.0);
        }

        for since in [0.0f32, 0.7, 2.4, 5.9, 11.3] {
            for (at, _, size, thick, _) in steam(over, wide, since, eye, how) {
                assert!(at.y >= over.y - 1e-5, "steam fell to {}", at.y);
                assert!(
                    at.y <= over.y + PUFF_FROM + how.rises + 1e-5,
                    "steam reached {}",
                    at.y
                );
                assert!(
                    (at.x - over.x).abs() < wide,
                    "steam drifted {} off a tub {} across",
                    at.x - over.x,
                    wide
                );
                assert!(size.min_element() > 0.0, "a puff of no size");
                assert!(
                    (0.0..=how.thick + 1e-5).contains(&thick),
                    "steam at {} thick",
                    thick
                );
            }
        }

        // and over a whole life nothing pops into being at full strength
        let every = |since: f32| steam(over, wide, since, eye, how);
        let most = (0..240)
            .map(|n| every(n as f32 * 0.05))
            .flat_map(|puffs| puffs.into_iter().map(|(_, _, _, thick, _)| thick))
            .fold(0.0f32, f32::max);
        assert!(most <= how.thick + 1e-5, "steam reached {}", most);

        // **Thicker near the surface of the water**, which is Jake's own
        // words on 2026-12-10 and the whole of why the shape of the fade
        // turned over. It used to come in over the first fifth of a life
        // and go out over the rest, so the thinnest steam in the room was
        // the steam on the water.
        let share = |low: f32, high: f32| {
            let puffs = every(3.25);
            let band: Vec<f32> = puffs
                .iter()
                .filter(|puff| {
                    let up = (puff.0.y - over.y - PUFF_FROM) / how.rises;

                    (low..high).contains(&up)
                })
                .map(|puff| puff.3)
                .collect();

            (band.iter().sum::<f32>() / band.len() as f32, band.len())
        };
        let (near, many) = share(0.0, 0.2);
        let (far, few) = share(0.6, 1.0);
        // per metre of column, since the two bands are not the same depth
        let (thick, thin) = (many as f32 / 0.2, few as f32 / 0.4);

        assert!(
            thick > thin * 2.0,
            "{:.0} puffs to the fifth of the column at the water against \
             {:.0} at the top, so the steam is not crowded onto the water",
            thick * 0.2,
            thin * 0.2
        );
        assert!(
            near > far * 2.0,
            "steam on the water is {:.3} thick and steam at the top is \
             {:.3}, so it is not thickest where it leaves the water",
            near,
            far
        );
    }

    /// Spec 0008: the water fills the hole in the floor and no more.
    ///
    /// Two descriptions of one rectangle: the hole `built` cuts, and the grid
    /// the engine lays out from the same numbers. The engine rounds its cell
    /// count, so they can come apart, and water that reaches past the coping is
    /// a sheet lying on the floor.
    #[test]
    fn the_water_fills_the_hole_and_no_more() {
        let (middle, size, deep) = pool(REACHES);
        let water = blitzkit::water::Water::new(middle, size, deep, CELLS);
        let mesh = water.surface();

        let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for vertex in &mesh.vertices {
            lo = lo.min(Vec3::from_array(vertex.position));
            hi = hi.max(Vec3::from_array(vertex.position));
        }

        let (from_x, to_x, from_z, to_z) = hole(REACHES);
        assert!(
            (lo.x - from_x).abs() < 1e-3 && (hi.x - to_x).abs() < 1e-3,
            "the water runs {} to {} across a hole {} to {}",
            lo.x,
            hi.x,
            from_x,
            to_x
        );
        assert!(
            (lo.z - from_z).abs() < 1e-3 && (hi.z - to_z).abs() < 1e-3,
            "the water runs {} to {} along a hole {} to {}",
            lo.z,
            hi.z,
            from_z,
            to_z
        );

        // and the same for the tub, which is a different shape of grid
        let (tub_at, wide, hot) = tub(REACHES);
        let its = blitzkit::water::Water::new(tub_at, glam::vec2(wide, wide), hot, TUB_CELLS);
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for vertex in &its.surface().vertices {
            lo = lo.min(vertex.position[0]);
            hi = hi.max(vertex.position[0]);
        }
        assert!(
            (hi - lo - wide).abs() < 1e-3,
            "the tub's water is {} across a tub {} wide",
            hi - lo,
            wide
        );
    }

    /// Spec 0008: the sign is on the wall, between the lintel and the ceiling.
    ///
    /// It was 0.52 tall hung 0.3 clear of a lintel with half a unit of wall
    /// over it, so it sat inside the cellar's ceiling. A sign nobody can see is
    /// not a sign, and nothing about where it hangs needs a window to check.
    #[test]
    fn the_sign_is_on_the_wall_over_the_door() {
        let at = sign(REACHES);
        let door = doorway(REACHES);
        // the cellar's floor: the sign hangs over the opening and the
        // opening is in the cellar's wall, not this room's.
        let floor = door.y;

        assert!(
            at.y - SIGN.y * 0.5 > floor + LINTEL - 1e-4,
            "the sign reaches down to {} and the lintel is at {}",
            at.y - SIGN.y * 0.5,
            floor + LINTEL
        );
        assert!(
            at.y + SIGN.y * 0.5 < floor + cellar::TALL,
            "the sign reaches up to {} and the cellar's ceiling is at {}",
            at.y + SIGN.y * 0.5,
            floor + cellar::TALL
        );

        // and in front of the panelling, not behind it. The boards stand off
        // the stone, and a sign that only clears the stone is a sign with
        // mahogany across the bottom half of it.
        assert!(
            (door.z - at.z) > THICK * 0.5 + cellar::BOARD_OUT,
            "the sign stands {} off the wall and the panelling stands {}",
            door.z - at.z - THICK * 0.5,
            cellar::BOARD_OUT
        );

        assert!(
            at.z < door.z,
            "the sign is at {} and the doorway at {}",
            at.z,
            door.z
        );
        assert!(!SAYS.is_empty(), "a sign with nothing on it");
    }

    /// Spec 0008: the room is closed. You cannot walk out of the building.
    ///
    /// The spa borrowed the cellar's wall for its near side, and the spa is
    /// eighteen long against the cellar's ten: past the cellar's far end there
    /// was no wall at all, and the floor stopped with it. You walked into a
    /// black wedge and fell out of the world.
    ///
    /// Walked at every wall rather than reasoned about, because a hole is
    /// exactly what a list of walls does not show: it is the piece that is not
    /// in the list.
    #[test]
    fn you_cannot_walk_out_of_the_room() {
        let middle = at(REACHES);
        let floor = middle.y;
        let walls = vec3(DEEP, 0.0, SPAN) * 0.5;

        for way in [
            vec3(1.0, 0.0, 0.0),
            vec3(-1.0, 0.0, 0.0),
            vec3(0.0, 0.0, 1.0),
            vec3(0.0, 0.0, -1.0),
        ] {
            // from three places along the wall it is walking at, since a hole
            // is somewhere and not everywhere
            let across = vec3(way.z, 0.0, way.x);

            for along in [-0.38f32, 0.0, 0.38] {
                let from = vec3(
                    middle.x + across.x * walls.x * along * 2.0,
                    floor,
                    middle.z + across.z * walls.z * along * 2.0,
                );
                let out = walked(from, from + way * 40.0, 12.0);

                // the pool counts as somewhere in the room: walking into it
                // drops you its own depth, which is the point of it
                assert!(
                    out.y > floor - POOL_DEEP - 0.3,
                    "walking {:?} from {:?} you fell to {}, past a basin at {}",
                    way,
                    from,
                    out.y,
                    floor - POOL_DEEP
                );
                assert!(
                    (out.x - middle.x).abs() < walls.x + 0.5
                        && (out.z - middle.z).abs() < walls.z + 0.5,
                    "walking {:?} you got to {:?}, outside a room {:?} by {:?}",
                    way,
                    out,
                    middle,
                    walls
                );
            }
        }
    }

    /// Spec 0008: the sauna fills with steam from the ceiling down.
    ///
    /// Which way up it fills is the whole of it. Steam rises, so a room fills
    /// like a glass held upside down under a tap: the top goes first and the
    /// floor last, and that is why you sit on the high bench.
    #[test]
    fn the_sauna_fills_from_the_ceiling_down() {
        let room = sauna(REACHES);

        assert!(
            fug(room, 4.0, 0.0, Vec3::ZERO).is_empty(),
            "an open sauna has steam in it"
        );

        // part full, every puff is in the top of the room
        let early = fug(room, 4.0, 0.25, Vec3::ZERO);
        assert!(
            !early.is_empty(),
            "a quarter full and there is nothing there"
        );
        for (at, _, _, _, _) in &early {
            assert!(
                at.y > room.center().y,
                "steam at {} in the bottom of a room whose middle is {}",
                at.y,
                room.center().y
            );
        }

        // and full, it reaches further down and there is more of it
        let late = fug(room, 4.0, 1.0, Vec3::ZERO);
        assert!(
            late.len() > early.len(),
            "a full room holds {} puffs and a quarter full holds {}",
            late.len(),
            early.len()
        );
        assert!(
            late.iter()
                .map(|(at, _, _, _, _)| at.y)
                .fold(f32::INFINITY, f32::min)
                < early
                    .iter()
                    .map(|(at, _, _, _, _)| at.y)
                    .fold(f32::INFINITY, f32::min),
            "filling up did not reach any lower"
        );

        // all of it inside the room, and none of it opaque
        for (at, _, _, thick, _) in &late {
            assert!(
                at.x > room.min.x && at.x < room.max.x && at.z > room.min.z && at.z < room.max.z,
                "steam at {:?} is outside the sauna",
                at
            );
            assert!(at.y > room.min.y && at.y < room.max.y, "steam at {}", at.y);
            assert!(
                (0.0..=FUG_MOST + 1e-5).contains(thick),
                "steam at {} thick",
                thick
            );
        }
    }

    /// Spec 0008: the fittings are in the room and in nobody's way.
    ///
    /// None of them is a collider, so the only way one can hurt is by being
    /// somewhere it should not be: in the pool, in the doorway, or outside the
    /// walls it hangs on.
    ///
    /// **The room or the well**, for the reason
    /// `every_lamp_is_in_the_room` says: the shaft is this room's own and
    /// is outside the box the room's air fills, so a bracket down it rises
    /// through a ceiling at -3.6 by every measure that only knows the one
    /// box. One of the two, not their union, so a fitting hung in the gap
    /// between them still fails.
    #[test]
    fn the_fittings_are_in_the_room() {
        let water = pool_box(REACHES);
        let room = room(REACHES);
        let shaft = well(REACHES);
        let door = doorway(REACHES);
        let got = fittings(REACHES);

        assert!(got.len() > 20, "a bath house of {} pieces", got.len());

        for (box_, made) in got {
            assert!(
                !overlap(&box_, &water),
                "a {:?} is standing in the pool",
                made
            );

            // inside the room, give or take the hand's depth everything stands
            // proud of its own wall by
            let held = |walls: Aabb| {
                box_.min.x > walls.min.x - PIER_OUT - 1e-3
                    && box_.max.x < walls.max.x + PIER_OUT + 1e-3
                    && box_.min.z > walls.min.z - PIER_OUT - 1e-3
                    && box_.max.z < walls.max.z + PIER_OUT + 1e-3
                    && box_.max.y < walls.max.y + 1e-3
            };

            assert!(
                held(room) || held(shaft),
                "a {:?} at {:?} to {:?} is held by neither the room, from \
                 {:?} to {:?}, nor the well, from {:?} to {:?}",
                made,
                box_.min,
                box_.max,
                room.min,
                room.max,
                shaft.min,
                shaft.max
            );

            // and clear of the way through, which is the one piece of wall that
            // has to stay empty
            let through = Aabb::from_center_size(
                vec3(door.x, door.y + LINTEL * 0.5, door.z),
                vec3(DOOR, LINTEL, THICK * 3.0),
            );
            assert!(
                !overlap(&box_, &through),
                "a {:?} is across the doorway",
                made
            );
        }
    }

    #[test]
    fn the_sauna_is_in_a_corner() {
        let box_ = sauna(REACHES);
        let room = room(REACHES);

        // against two walls, within a wall's thickness of each
        let near_x = (box_.min.x - room.min.x).min(room.max.x - box_.max.x);
        let near_z = (box_.min.z - room.min.z).min(room.max.z - box_.max.z);

        assert!(
            near_x < THICK * 2.0,
            "the sauna is {} off the nearest end wall",
            near_x
        );
        assert!(
            near_z < THICK * 2.0,
            "the sauna is {} off the nearest side wall",
            near_z
        );
    }

    /// Spec 0008: everything thrown on a wheel has a surface and a shape.
    ///
    /// The cellar's barrels taught this twice: a turned mesh built with too few
    /// steps, or with a profile that collapses, comes back as two points and no
    /// skin, and draws nothing at all. An urn that is a cylinder is a tin can,
    /// so the belly has to be wider than the neck.
    #[test]
    fn the_turned_pieces_are_turned() {
        for (what, mesh) in [
            ("urn", urn_mesh()),
            ("sconce", sconce_mesh()),
            ("basin", basin_mesh()),
            ("stream", stream_mesh(0.0)),
        ] {
            assert!(
                mesh.indices.len() > 48,
                "the {} is {} triangles",
                what,
                mesh.indices.len() / 3
            );

            let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for vertex in &mesh.vertices {
                lo = lo.min(Vec3::from_array(vertex.position));
                hi = hi.max(Vec3::from_array(vertex.position));
            }

            assert!(
                hi.x - lo.x > 0.2 && hi.y - lo.y > 0.5,
                "the {} is {:?} across and {} tall",
                what,
                hi.x - lo.x,
                hi.y - lo.y
            );

            // and open where it is meant to be open. The candles' mesh is
            // lidded, which spends the first and last tenth of itself closing
            // to a point, and that is what made the fountain pour a pencil.
            if what == "stream" {
                let at_ends: Vec<f32> = mesh
                    .vertices
                    .iter()
                    .filter(|v| v.position[1] > hi.y - 1e-3)
                    .map(|v| (v.position[0] * v.position[0] + v.position[2] * v.position[2]).sqrt())
                    .collect();

                assert!(
                    at_ends.iter().all(|wide| *wide > 0.2),
                    "the stream closes to a point at its top"
                );
            }
        }

        // and the urn is an urn: a belly wider than its neck
        let mesh = urn_mesh();
        let widest = |from: f32, to: f32| {
            mesh.vertices
                .iter()
                .filter(|v| v.position[1] >= from && v.position[1] <= to)
                .map(|v| (v.position[0] * v.position[0] + v.position[2] * v.position[2]).sqrt())
                .fold(0.0f32, f32::max)
        };
        let belly = widest(-0.3, 0.0);
        let neck = widest(0.2, 0.35);

        assert!(
            belly > neck * 1.4,
            "a belly of {} on a neck of {} is a tin can",
            belly,
            neck
        );
    }

    /// Spec 0008: the basin is lined on every face, and the tiles are the same
    /// size on all of them.
    ///
    /// The depth comes from the tiles and not from the water, so a face left
    /// bare is a face with no depth, and a face whose tiles are a different
    /// size is a face at a different distance. One mesh for all five would make
    /// the tiles on the sides as tall as the sides are.
    #[test]
    fn the_basin_is_lined_all_over() {
        let (middle, size, deep) = pool(REACHES);
        let faces = lining(REACHES);

        assert_eq!(faces.len(), 5, "a basin is a bottom and four sides");

        // one looking up and four looking in across the water
        let up = faces.iter().filter(|(_, _, looks)| looks.y > 0.5).count();
        assert_eq!(up, 1, "{} of them are the bottom", up);

        for (at, face, looks) in &faces {
            assert!(
                (looks.length() - 1.0).abs() < 1e-5,
                "a face looks {:?}",
                looks
            );
            assert!(
                face.x > 0.0 && face.y > 0.0,
                "a face {} by {}",
                face.x,
                face.y
            );

            // inside the hole it lines, give or take the hair it stands proud
            assert!(
                (at.x - middle.x).abs() <= size.x * 0.5 + 1e-3
                    && (at.z - middle.z).abs() <= size.y * 0.5 + 1e-3,
                "a face at {:?} is outside the pool",
                at
            );
            assert!(
                at.y <= middle.y + FREEBOARD + 1e-3 && at.y >= middle.y - deep - 1e-3,
                "a face at {} is outside a basin from {} to {}",
                at.y,
                middle.y - deep,
                middle.y + FREEBOARD
            );

            // and every one of them carries whole tiles of the same size
            let counts = *face / TILE;
            assert!(
                counts.x > 1.0 && counts.y > 0.9,
                "a face of {} by {} tiles",
                counts.x,
                counts.y
            );
        }

        // the bottom is the pool's own size, so the tiles on it are the scale
        // everything else is read against
        let (_, bottom, _) = faces[0];
        assert!(
            (bottom - size).length() < 1e-4,
            "the bottom is {:?} and the pool is {:?}",
            bottom,
            size
        );
    }

    /// Spec 0008: the tiling on the near wall starts outside this room's own
    /// face on it, not on the cellar's stone behind that.
    ///
    /// The wall between the two rooms is the cellar's, and this room lays a
    /// skin of its own over it. Tiling taken from the wall instead of from the
    /// skin fills the same slab, and the two then fight for every pixel: a
    /// chequerboard dissolving down one side of the room, which is the fourth
    /// time this building has drawn two surfaces in one place.
    ///
    /// Not a general rule about overlapping, which would be wrong: a pier is
    /// deeper than the dado it breaks and buries part of it, and a face inside
    /// another solid is hidden rather than fighting.
    #[test]
    fn the_tiling_starts_outside_the_skin() {
        let side = near(REACHES);
        let face = side + SKIN;
        let mut found = 0;

        for (box_, made) in fittings(REACHES) {
            if !matches!(made, Made::Dado | Made::Band | Made::Pier) {
                continue;
            }
            // only the pieces on the near wall, which are the ones that meet
            // the skin at all
            if box_.min.z > face + 1e-3 {
                continue;
            }

            found += 1;
            assert!(
                box_.min.z >= face - 1e-4,
                "a {:?} begins at {} and this room's face is at {}",
                made,
                box_.min.z,
                face
            );
        }

        assert!(found > 0, "no tiling on the near wall at all");
    }

    /// Spec 0008: the stream moves along itself, and the splash beats.
    ///
    /// A thread wavering from side to side is a wobbly rod: nothing about it
    /// moves the way it is pointing, which is what Jake read off it straight
    /// away. Flowing is the beads running down, so what has to be true is that
    /// the shape at one moment is not the shape at the next, and that the
    /// difference is along the thread rather than across it.
    #[test]
    fn the_stream_runs_rather_than_wiggles() {
        let one = stream_mesh(0.0);
        let other = stream_mesh(0.14);

        assert_eq!(one.vertices.len(), other.vertices.len());

        let mut moved = 0;
        for (a, b) in one.vertices.iter().zip(other.vertices.iter()) {
            // the thread keeps its length: a bead travels down it, the whole
            // thing does not slide
            assert!(
                (a.position[1] - b.position[1]).abs() < 1e-5,
                "the stream moved down bodily rather than beading"
            );
            if (a.position[0] - b.position[0]).abs() > 1e-4 {
                moved += 1;
            }
        }

        assert!(
            moved > one.vertices.len() / 4,
            "only {} of {} points moved, so it is the same thread",
            moved,
            one.vertices.len()
        );

        // and the splash spreads and fades together, so it reads as one ring
        // rather than a flicker
        let (early, late) = (splash(0.0), splash(0.2));
        assert!(late > early, "the ring does not spread");
        assert!(
            splashed(0.2) < splashed(0.0),
            "the ring spreads without fading"
        );
        assert!(splashed(0.0) > 0.0, "a splash nobody can see");
    }

    /// Spec 0008: the pool does not run away with itself.
    ///
    /// Left open for a couple of hours the surface blew up into streaks the
    /// height of the room. The stirring puts energy in every fifth of a second
    /// for as long as the game is running, and damping is the only thing taking
    /// it out: if the two do not balance, the pool is a slow bomb.
    #[test]
    fn the_pool_settles_rather_than_building_up() {
        let (middle, size, deep) = pool(REACHES);
        let mut water = blitzkit::water::Water::new(middle, size, deep, CELLS);
        water.damping = SETTLES;
        water.speed = RUNS;

        let step = 1.0 / 60.0;
        let mut since = 0.0f32;
        let mut owed = 0.0f32;
        let mut most = 0.0f32;

        // ten minutes of standing there watching it
        for _ in 0..36_000 {
            since += step;
            owed += step;
            if owed >= STIRS {
                owed -= STIRS;
                water.push(stirred(middle, size, since), STIR_WIDE, STIRRED);
            }
            water.step(step);

            let high = water.off_still();
            most = most.max(high);

            assert!(
                high < 0.5,
                "after {:.0} seconds the surface reached {} off still",
                since,
                high
            );
        }

        assert!(most > 0.001, "the pool never moved at all");
    }

    /// Spec 0008: nor does it when somebody is wading about in it.
    ///
    /// The stirring is a tenth of what walking puts in. The first two of these
    /// tests ran the pool for ten minutes with nobody in it, which is why they
    /// both passed while the thing Jake was looking at was a wall of streaks:
    /// he was standing in the water.
    #[test]
    fn the_pool_settles_with_somebody_in_it() {
        let (middle, size, deep) = pool(REACHES);
        let mut water = blitzkit::water::Water::new(middle, size, deep, CELLS);
        water.damping = SETTLES;
        water.speed = RUNS;

        let pace = crate::SPEED * WADE;

        // and at every frame rate anybody's screen runs at, because the wake
        // goes in once a frame: a cap per frame is not a cap at all, and the
        // pool blew up on a hundred and twenty where sixty was fine.
        for rate in [30.0f32, 60.0, 120.0, 240.0] {
            settles_at(rate, pace);
        }
    }

    /// Walks somebody up and down the pool for five minutes at a given frame
    /// rate, and says it stayed a pool.
    fn settles_at(rate: f32, pace: f32) {
        let (middle, size, deep) = pool(REACHES);
        let mut water = blitzkit::water::Water::new(middle, size, deep, CELLS);
        water.damping = SETTLES;
        water.speed = RUNS;

        let step = 1.0 / rate;
        let mut since = 0.0f32;
        let mut owed = 0.0f32;

        for _ in 0..(300.0 * rate) as u32 {
            since += step;
            owed += step;
            if owed >= STIRS {
                owed -= STIRS;
                water.push(stirred(middle, size, since), STIR_WIDE, STIRRED);
            }

            let at = vec3(
                middle.x + (since * 0.7).sin() * size.x * 0.4,
                middle.y,
                middle.z + (since * 0.5).cos() * size.y * 0.4,
            );
            water.ring(
                at,
                crate::RADIUS,
                crate::RADIUS * blitzkit::water::SPLASH,
                (pace * WAKE).min(WAKE_MOST) * step,
            );
            water.step(step);

            let high = water.off_still();

            assert!(
                high < 0.5,
                "at {} frames a second, after {:.0} seconds of wading the surface reached {} off still",
                rate,
                since,
                high
            );
        }
    }

    /// Spec 0008: and neither does the tub.
    ///
    /// Smaller water and a bigger push: the blower goes every third of a second
    /// into two units across, where the pool's stir is a tenth the size into
    /// eight. Whichever of them ran away with itself, the way to find out is to
    /// run them both for longer than anybody would stand there.
    #[test]
    fn the_tub_settles_rather_than_building_up() {
        let (surface, wide, deep) = tub(REACHES);
        let mut water =
            blitzkit::water::Water::new(surface, glam::vec2(wide, wide), deep, TUB_CELLS);

        // **Built the way the room builds it.** Spec 0219 sank the tub, and
        // a sunk bath that slops is a wet floor rather than a loud one, so
        // what this asks is no longer a round number: it is the lip.
        water.rises_to = TUB_FREEBOARD;
        water.chop = TUB_RIPPLE;

        let step = 1.0 / 60.0;
        let mut owed = 0.0f32;
        let mut since = 0.0f32;
        let mut early = 0.0f32;

        // **A trend and not a number.** Spec 0219. This read `off_still`
        // against a flat 0.4, which was most of the depth of a tub 0.42
        // deep and meant nothing once the basin became 0.95. Worse, it
        // read the wrong sign: `off_still` is an absolute, the engine
        // clamps a rise at the lip and a fall at the brim, and the 0.123
        // that failed here was a trough twelve centimetres down rather
        // than water on the tiles.
        //
        // What the name claims is that it settles rather than building
        // up, so what this asks is that ten minutes of jets is no worse
        // than the first half minute of them.
        for _ in 0..36_000 {
            since += step;
            owed += step;
            if owed >= BLOWS {
                owed -= BLOWS;
                water.push(water.at, TUB * 0.35, -BLOWN);
            }
            water.step(step);

            let high = water.off_still();

            if since <= 30.0 {
                early = early.max(high);
                continue;
            }

            assert!(
                high <= early + 1e-3,
                "after {:.0} seconds the tub stands {:.3} off still, where \
                 the first half minute of the same jets reached {:.3}",
                since,
                high,
                early
            );
        }

        assert!(
            early > 0.01,
            "the jets moved the water {:.4} in thirty seconds, so the reading \
             above is of a tub nothing is happening in",
            early
        );
    }

    /// Spec 0008: water slows you.
    #[test]
    fn wading_is_slower_than_walking() {
        let (middle, _, deep) = pool(REACHES);
        let standing = middle - Vec3::Y * deep * 0.5;
        let coping = middle + Vec3::Y * 0.01;

        assert!(
            wading(REACHES, standing),
            "standing in the pool is not wading"
        );
        assert!(!wading(REACHES, coping), "standing on the lip is wading");
        assert!(
            !wading(REACHES, standing + Vec3::X * 20.0),
            "the whole room is the pool"
        );

        assert!(
            pace(REACHES, standing, crate::SPEED) < pace(REACHES, coping, crate::SPEED),
            "the water does not slow you: {} against {}",
            pace(REACHES, standing, crate::SPEED),
            pace(REACHES, coping, crate::SPEED)
        );
    }

    /// Spec 0008: and your eye goes down with the floor under you, which is to
    /// say the basin is a floor and not a hole.
    #[test]
    fn your_eye_drops_as_you_wade() {
        let floor = at(REACHES).y;
        let basin = built(REACHES)
            .into_iter()
            .find(|(_, made)| *made == Made::Basin)
            .map(|(box_, _)| box_)
            .expect("a basin to stand on");

        assert!(
            (basin.max.y - (floor - POOL_DEEP)).abs() < 1e-4,
            "the basin's floor is at {} and the water is {} deep",
            basin.max.y,
            POOL_DEEP
        );
        // **and what you stand on is `afloat` and not the basin.** The basin
        // is 2.07 under the water since spec 0201, so an eye over its floor
        // is an eye 0.45 under the surface. The float plane is what a body
        // meets, and the test that holds its height is
        // `you_float_rather_than_stand_in_the_pool`.
        assert!(
            afloat(REACHES).max.y > basin.max.y,
            "the float plane is under the basin's own floor"
        );
        assert!(
            afloat(REACHES).max.y + crate::EYE > floor - FREEBOARD,
            "wading in the pool your eye is under the surface"
        );
    }

    /// Spec 0012: both borders are mitred, the floor's included.
    ///
    /// Four runs each at their full length meet twice over at every corner,
    /// which is two faces in one plane four times round the room and the
    /// fault this building has fought seven times. The spec says a test
    /// caught the ceiling's on its first run. No test answers to that now,
    /// and the floor's has never had one at all.
    ///
    /// Found 2026-10-14 by reading spec 0012 claim by claim: eight of them,
    /// three criteria, and this was one of the five with nothing under it.
    /// The ceiling is dressed the whole width of the room.
    ///
    /// **It was dressed over two thirds of it.** `ceiling` took its western
    /// limit past the sauna's `x`, copying the floor's border, which is right
    /// for a floor the sauna stands on and wrong for a lid it stands under.
    /// The sauna is three metres of a room eighteen long, so the clamp took
    /// the ribs off the whole western band: north of the sauna there was open
    /// floor with a flat lid over it. Jake walked west past the sauna, looked
    /// up, and said the beams stop.
    #[test]
    fn the_ceiling_is_dressed_the_whole_width() {
        let ribs: Vec<Aabb> = ceiling(REACHES)
            .into_iter()
            .filter(|(_, made)| matches!(made, Made::Rib))
            .map(|(box_, _)| box_)
            .collect();
        let west = ribs.iter().map(|b| b.min.x).fold(f32::MAX, f32::min);
        let east = ribs.iter().map(|b| b.max.x).fold(f32::MIN, f32::max);
        let floor = floors(REACHES);
        let lid_west = floor.iter().map(|b| b.min.x).fold(f32::MAX, f32::min);
        let lid_east = floor.iter().map(|b| b.max.x).fold(f32::MIN, f32::max);

        // within a bay of each end, which is as close as a rhythm of ribs
        // laid inside a border can come
        assert!(
            west - lid_west < RIB_STEP,
            "the ribs start at {:.2} in a room that starts at {:.2}, leaving {:.2} bare",
            west,
            lid_west,
            west - lid_west
        );
        assert!(
            lid_east - east < RIB_STEP,
            "the ribs stop at {:.2} in a room that ends at {:.2}, leaving {:.2} bare",
            east,
            lid_east,
            lid_east - east
        );
    }

    /// And nothing it hangs crosses into the sauna's roof.
    ///
    /// The reason the clamp existed, kept as a rule now that the clamp has
    /// gone: a rib reaches `RIB_DOWN` under the lid and the sauna stands
    /// under it, so the two are a pair of numbers that have to agree.
    #[test]
    fn the_ribs_clear_the_sauna() {
        let roof = sauna(REACHES).max.y;

        for (box_, _) in ceiling(REACHES)
            .into_iter()
            .filter(|(_, made)| matches!(made, Made::Rib))
        {
            assert!(
                box_.min.y >= roof,
                "a rib reaches {:.3} and the sauna's roof is at {:.3}",
                box_.min.y,
                roof
            );
        }
    }

    #[test]
    fn both_borders_are_mitred() {
        let overlapping = |runs: Vec<Aabb>, what: &str| {
            for (n, one) in runs.iter().enumerate() {
                for other in runs.iter().skip(n + 1) {
                    // two spans overlap when each starts before the other
                    // ends, which is the whole of it and is not what the
                    // first try at this said
                    let over = |a: f32, b: f32, c: f32, d: f32| a < d - 1e-4 && c < b - 1e-4;

                    assert!(
                        !(over(one.min.x, one.max.x, other.min.x, other.max.x)
                            && over(one.min.z, one.max.z, other.min.z, other.max.z)),
                        "two runs of {} cross at a corner, {:?} and {:?}",
                        what,
                        one,
                        other
                    );
                }
            }
        };

        overlapping(
            ceiling(REACHES)
                .into_iter()
                .filter(|(_, made)| matches!(made, Made::Rib))
                .map(|(box_, _)| box_)
                // the ribs between them are not the border
                .filter(|box_| box_.max.x - box_.min.x > RIB * 1.5)
                .collect(),
            "the ceiling's border",
        );

        overlapping(
            fittings(REACHES)
                .into_iter()
                .filter(|(_, made)| matches!(made, Made::Inlay))
                .map(|(box_, _)| box_)
                .collect(),
            "the floor's border",
        );
    }

    /// Spec 0012: this building draws no contact shadows.
    ///
    /// The bath house ceiling is thin fins lit nearly edge on, which is the
    /// one shape blitzkit's spec 0029 march cannot answer, and what it does
    /// there is ripple along every beam. Jake reported that in one form or
    /// another for most of an afternoon.
    ///
    /// One line turns it back on, which is the point of holding it: it is
    /// the sort of line somebody adds back wondering why a room looks flat.
    #[test]
    fn the_building_draws_no_contact_shadows() {
        const SOURCE: &str = include_str!("main.rs");

        assert!(
            SOURCE.contains("renderer.set_contact_shadows(false)"),
            "nothing turns the contact march off, so the bath house ceiling ripples"
        );
    }

    /// Spec 0204: nothing in `scattered` falls into step, at any stride.
    ///
    /// **This is the fault itself, stated generally.** The foam was placed
    /// off `((n + 1) * GOLDEN).fract()` and off the golden angle, which
    /// cover a square evenly and do it by stepping: they are only even
    /// along the step they were built for. The bubbles were read nine at a
    /// time, one per raft, so the stride through both was nine; the golden
    /// angle at that stride is 2.7502 radians, which is seven sixteenths of
    /// a turn, and every raft came out as sixteen spiral arms of beads with
    /// the size creeping smoothly along each one.
    ///
    /// So the thing to hold is not where the bubbles are, which is a
    /// picture, but that the number they come off has no stride that makes
    /// it periodic. A draw that is spread evenly has steps spread evenly
    /// too, which is a spread of 0.289; one that has fallen into step has
    /// the same gap every time, which is a spread of nothing.
    ///
    /// **Both ways round**, with the sequence this replaced run through the
    /// same reading: a test that only says the hash is fine passes equally
    /// well when it is testing nothing.
    #[test]
    fn the_scatter_has_no_stride_that_falls_into_step() {
        const GOLDEN: f32 = 0.618_034;

        let spread = |draws: &[f32]| {
            let steps: Vec<f32> = draws
                .windows(2)
                .map(|two| (two[1] - two[0]).rem_euclid(1.0))
                .collect();
            let mean = steps.iter().sum::<f32>() / steps.len() as f32;

            (steps.iter().map(|one| (one - mean).powi(2)).sum::<f32>() / steps.len() as f32).sqrt()
        };

        for stride in 1..=24u32 {
            let draws: Vec<f32> = (0..512).map(|k| scattered(k * stride)).collect();
            let how = spread(&draws);

            assert!(
                how > 0.20,
                "read {} at a time the scatter steps by the same amount every \
                 time, give or take {:.4}, where an even one gives 0.289",
                stride,
                how
            );
        }

        // the control, which is what the foam was placed off and what the
        // rafts read nine at a time
        let was: Vec<f32> = (0..512)
            .map(|k| ((k * 9) as f32 + 1.0) * GOLDEN)
            .map(|one| one.fract())
            .collect();

        assert!(
            spread(&was) < 0.02,
            "the sequence this replaced reads as spread by {:.4} at a stride \
             of nine, so this test cannot tell the two apart and is holding \
             nothing",
            spread(&was)
        );
    }

    /// Spec 0204: the foam is a mass and not a scatter.
    ///
    /// **Because that is the half of it a picture of the right shape still
    /// gets wrong.** Placed by a hash rather than by a sequence, the arms
    /// went and what was left was four thousand separate balls floating on
    /// water with a gap round each, which is what a glass of soda looks
    /// like from above. Foam is bubbles stuck to each other.
    ///
    /// Spec 0218: no water hangs over the tub.
    ///
    /// **Four specs guarded the crust and none guarded the water.** The
    /// crust has had `no_foam_hangs_over_the_tub` since spec 0206 and the
    /// water, which is the thing the crust floats on, had nothing: the
    /// engine's `Water` is a box, spec 0206 turned the tub's corners, and
    /// nothing told it. Jake found it off a clip.
    ///
    /// Read off the mesh that is drawn, sheet and skirt together, because
    /// the skirt's nodes stand where the rim's do and hang in the room
    /// just as far.
    ///
    /// The control is the bug: the same mesh before it is held reads a
    /// long way outside, so this fails the moment the holding stops.
    #[test]
    fn no_water_hangs_over_the_tub() {
        let (at, wide, deep) = tub(REACHES);
        let mut water = blitzkit::water::Water::new(at, glam::vec2(wide, wide), deep, TUB_CELLS);

        water.rises_to = TUB_FREEBOARD;
        water.chop = TUB_RIPPLE;
        water.step(0.4);

        let loose = water.surface();

        // **The control is a sheet made too big on purpose.** Spec 0219
        // squared the tub, so the engine's own water fits it exactly and
        // the bug this guards cannot be reached by building the tub as it
        // is built. The pull is kept because the turn is deferred rather
        // than dropped, and this is what says it still works.
        let mut over =
            blitzkit::water::Water::new(at, glam::vec2(wide + 3.0, wide + 3.0), deep, TUB_CELLS);

        over.step(0.4);

        let mut pulled = over.surface();
        let worst_loose = pulled
            .vertices
            .iter()
            .map(|one| inside_tub(at, wide, one.position[0], one.position[2]))
            .fold(f32::INFINITY, f32::min);

        assert!(
            worst_loose < -1.0,
            "the oversized control already fits the tub, so this test is \
             asking nothing: worst edge is {:.2} in",
            worst_loose
        );

        hold_water_in_the_tub(&mut pulled, at, wide);

        let worst_pulled = pulled
            .vertices
            .iter()
            .map(|one| inside_tub(at, wide, one.position[0], one.position[2]))
            .fold(f32::INFINITY, f32::min);

        assert!(
            worst_pulled >= 0.0,
            "the pull left {:.3} m of the control outside the tub",
            -worst_pulled
        );

        let mut held = water.surface();

        hold_water_in_the_tub(&mut held, at, wide);

        let worst = held
            .vertices
            .iter()
            .map(|one| inside_tub(at, wide, one.position[0], one.position[2]))
            .fold(f32::INFINITY, f32::min);

        assert!(
            worst >= 0.0,
            "water stands {:.3} m outside the tub's wall, where the shell's \
             rim is {} and the room is on the other side of it",
            -worst,
            TUB_FREEBOARD
        );
        assert_eq!(
            held.vertices.len(),
            loose.vertices.len(),
            "holding the water in changed how many vertices it has, so the \
             engine gives it a new range every frame"
        );
    }

    /// Every band of the crust as one mesh.
    ///
    /// **For the tests that ask about the sheet and not about how it is
    /// drawn.** The bands tile it, so joined up they are exactly the crust
    /// that one mesh used to be, and a test about where the crust stands
    /// or how big it is should not have to know there are four of them.
    fn sheet(
        over: Vec3,
        wide: f32,
        since: f32,
        water: &(dyn Fn(f32, f32) -> f32 + Sync),
    ) -> MeshData {
        let mut vertices: Vec<blitzkit::mesh::Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        for band in foam_skin(over, wide, since, water) {
            let was = vertices.len() as u32;

            vertices.extend_from_slice(&band.vertices);
            indices.extend(band.indices.iter().map(|one| one + was));
        }

        MeshData::new(vertices, indices)
    }

    /// Spec 0227: the crust melts into the water rather than stopping on
    /// a line.
    ///
    /// **The share is the claim, not the ordering.** Bands that each eat
    /// more than the last are easy to write and say nothing on their own:
    /// the first build had them set off the crust's deepest point, which
    /// is a drift of 8.4 cm against a median of 1.06, so nearly all of the
    /// sheet fell in the band eaten hardest and the whole thing dissolved.
    /// What has to be true is that a real share of it is in the band not
    /// eaten at all, which is the core each drift keeps.
    ///
    /// **And not that the bands get smaller further out.** They do not,
    /// and the first run of this said they should: measured 2026-12-09 the
    /// four hold 24,414, 12,756, 16,836 and 28,128 corners, the shoreline
    /// band being the largest of them, since that is where the sheet is
    /// cut between grid corners and a cut cell makes more triangles than a
    /// whole one. Run off the deepest point instead, the band that is not
    /// eaten holds 39 of 82,134, against 24,414 as it stands. Run that way
    /// the untouched band holds 201 corners of 102,318, measured
    /// 2026-12-09, against better than three fifths as it stands.
    #[test]
    fn the_crust_melts_into_the_water_rather_than_stopping() {
        let (at, wide, _) = tub(9.0);
        let bands = foam_skin(at, wide, 9.0, &|_, _| at.y);

        assert_eq!(bands.len(), FOAM_BANDS.len(), "a mesh for each band");

        // thinner further out, and eaten harder for it
        for two in FOAM_BANDS.windows(2) {
            assert!(
                two[1].0 < two[0].0 && two[1].1 > two[0].1,
                "the bands run {:?} then {:?}, which is not thinner and \
                 hungrier",
                two[0],
                two[1]
            );
        }

        assert_eq!(FOAM_BANDS[0].1, 0.0, "the body of the crust is eaten");
        assert_eq!(
            foam_cut(FOAM_BANDS.len() - 1).at,
            FOAM_BANDS[FOAM_BANDS.len() - 1].1,
            "the shoreline's band is not given its own cut"
        );

        let held: Vec<usize> = bands.iter().map(|band| band.indices.len()).collect();
        let whole: usize = held.iter().sum();
        let shore = held[held.len() - 1];

        assert!(whole > 3_000, "only {} corners of crust to look at", whole);
        assert!(
            held[0] as f32 > whole as f32 * 0.15,
            "the band that is not eaten at all holds {} of {:?}, so what \
             melts is the sheet and not its margin",
            held[0],
            held
        );
        assert!(
            shore > 0,
            "nothing is in the band that is eaten hardest, so the sheet \
             still ends wherever it ends"
        );
    }

    /// Spec 0228: a painted bubble is the size a bubble is.
    ///
    /// **Arithmetic and not a picture, because the size is arithmetic.**
    /// Three constants decide how big one painted bubble comes out in the
    /// world and nothing else does, so this reads them rather than
    /// measuring blobs: the tile is laid over `FOAM_TILE` metres,
    /// `FACE_TEXELS` texels across it, and a cap of the top layer is
    /// `FACE_CELL` of those.
    ///
    /// Jake, 2026-12-09: *they look like floating stones not bubbles.* At
    /// the time a cap came out 2.6 cm, which is a golf ball, and anything
    /// that size lying in a drift is a cobble whatever it is shaded like.
    /// Foam off a jet runs a few millimetres.
    #[test]
    fn a_painted_bubble_is_the_size_a_bubble_is() {
        let across = FOAM_TILE / FACE_TEXELS as f32 * FACE_CELL as f32;

        assert!(
            (0.003..0.012).contains(&across),
            "a painted bubble comes out {:.1} mm across, and foam off a \
             jet runs three to twelve",
            across * 1000.0
        );

        // and the smallest layer is still a texel or two, or it is noise
        let least = FOAM_TILE / FACE_TEXELS as f32 * FACE_LAYERS[FACE_LAYERS.len() - 1].0 as f32;

        assert!(
            least * 1000.0 > 1.5,
            "the finest layer paints bubbles {:.2} mm across, which is \
             grain and not foam",
            least * 1000.0
        );
    }

    /// Spec 0229: a tile holds enough bubbles that its repeat is not a
    /// pattern.
    ///
    /// **This is the one that was actually wrong.** Jake, 2026-12-09: *it
    /// looks too regular, formulaic, crystal.* Spec 0228 had just taken
    /// the tile down to 14 cm to get the bubbles to a bubble's size, which
    /// left 16 of them across a tile, and a tile of 16 laid edge to edge
    /// over a drift draws as a halftone screen at the far side of a tub.
    /// The cell went down with the tile instead, so a bubble is still 8.8
    /// mm and a tile holds 32 of them across a 28 cm square.
    ///
    /// A share of a tile and not a count of metres, because what the eye
    /// finds is the pattern repeating, and how often that happens on
    /// screen is how many bubbles are in it.
    #[test]
    fn a_tile_holds_enough_bubbles_to_not_read_as_a_screen() {
        let across = FACE_TEXELS as i64 / FACE_CELL;

        assert!(
            across >= 32,
            "a tile is {} bubbles across, and at 16 it draws as a halftone \
             screen across a tub",
            across
        );

        // and the tile still wraps, which it only does if the cells divide
        // it exactly
        for (cell, _) in FACE_LAYERS.iter() {
            assert_eq!(
                FACE_TEXELS as i64 % cell,
                0,
                "a layer of {} texel cells leaves {} over at the edge of \
                 the tile, so the face has a seam in it",
                cell,
                FACE_TEXELS as i64 % cell
            );
        }
    }

    /// Spec 0229: the bubbles are not laid out one to a cell.
    ///
    /// **Off the lattice and not off the picture.** The face's own
    /// autocorrelation was tried first and says nothing: pinned or loose
    /// it falls away smoothly from 0.77 at one texel with no peak at the
    /// cell at all, measured 2026-12-09, because the caps are many sizes
    /// and overlap. What can be read is where the bubbles were put.
    #[test]
    fn the_bubbles_are_not_laid_out_one_to_a_cell() {
        let seeded = Bubbles::lattice(1600.9, 0, FACE_CELL);
        let empty = seeded.iter().filter(|(_, fat)| *fat <= 0.0).count();
        let strayed = seeded
            .iter()
            .filter(|(mid, _)| (mid.x - 0.5).abs() > 0.5 || (mid.y - 0.5).abs() > 0.5)
            .count();

        assert!(
            empty > seeded.len() / 20,
            "only {} of {} places in the lattice are empty, so the foam is \
             one bubble a cell everywhere and its density never varies",
            empty,
            seeded.len()
        );
        assert!(
            strayed > seeded.len() / 10,
            "only {} of {} bubbles stand outside their own cell, so none of \
             them ever sits on a line between two and the grid is drawn",
            strayed,
            seeded.len()
        );
    }

    /// Spec 0235: the foam gives off little light of its own.
    ///
    /// **A bound and not a ban, which is the change from spec 0233.**
    /// That spec asked `Instance::glows`, which is any channel past one,
    /// and held the crust under it. Jake's call of 2026-12-09 put the
    /// brightness back to three quarters, which is past one, so the crust
    /// does glow a little and the engine will say so. What is still worth
    /// holding is the distance: it was more than half again past white,
    /// which is a lamp, and a quarter past is a bright wet surface.
    #[test]
    fn the_crust_is_lit_and_barely_lights_itself() {
        let tint = skin_tint();
        let most = tint.x.max(tint.y).max(tint.z);

        assert!(
            most < 1.25,
            "the crust stands {:.2} past white before the room touches it, \
             so it is a lamp lying on water and reads as pigment",
            most
        );
    }

    /// Spec 0232: and the engine draws each of them see-through.
    ///
    /// **Asked of the engine, not of the number.** What decides is
    /// `Instance::is_translucent`, which is any alpha short of full, so
    /// this builds the instance the game builds and asks it. A test that
    /// read `LUMP_THROUGH < 1.0` would be reading its own arithmetic
    /// back.
    #[test]
    fn a_bubble_is_drawn_see_through() {
        let one = blitzkit::renderer::scene::Instance::new(
            &blitzkit::mesh::Transform::at(Vec3::ZERO),
            lump_tint(),
            crate::aim::DULL,
        );

        assert!(
            one.is_translucent(),
            "the engine draws these solid, so one bubble alone is as white \
             as the middle of a bank and a clump is no thicker than one"
        );
    }

    /// Spec 0231: no bubble stands on open water.
    ///
    /// **Which is the whole difference from spec 0227.** That round put
    /// loose bubbles on the water off the crust's edge and Jake called
    /// them balls floating on it, which they were. A ball by itself on a
    /// flat surface is an object; the same ball among a thousand others
    /// on a heap of foam is the heap being lumpy.
    #[test]
    fn every_bubble_stands_on_the_mass_and_none_on_the_water() {
        let (at, wide, _) = tub(9.0);
        let stood = lumps(at, wide, 1600.9, at, &|_, _| at.y);

        assert!(!stood.is_empty(), "nothing stands on the crust at all");

        let adrift = stood
            .iter()
            .filter(|(one, _)| {
                foam_at(at, wide, vec3(one.x, at.y, one.z), 1600.9) < LUMP_FROM * 0.5
            })
            .count();

        assert_eq!(
            adrift,
            0,
            "{} of {} stand on water the crust has no mass on, which is a \
             ball floating on a pool and not foam",
            adrift,
            stood.len()
        );
    }

    /// Spec 0230: the face does not land in the same place twice.
    ///
    /// **Both halves, because each on its own passes something useless.**
    /// A warp that is big enough to break the repeat and too steep to walk
    /// over stretches a bubble inside its own cap, which is a smear, and a
    /// warp gentle enough to never smear anything can be too small to
    /// break anything either. So this measures how far the face is pushed
    /// about over the whole tub, and how fast it is pushed between two
    /// corners of the crust's own grid.
    #[test]
    fn the_face_does_not_land_in_the_same_place_twice() {
        let (at, wide, _) = tub(9.0);
        let skin = sheet(at, wide, 9.0, &|_, _| at.y);

        // how far the tile has been slid, at each corner, in tiles
        let slid: Vec<f32> = skin
            .vertices
            .iter()
            .map(|one| one.uv[0] - one.position[0] / FOAM_TILE)
            .collect();
        let low = slid.iter().copied().fold(f32::INFINITY, f32::min);
        let high = slid.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(
            high - low > 1.0,
            "the face is slid over a range of {:.2} of a tile across the \
             whole tub, so the same part of it falls in the same place \
             everywhere and sixty four tiles in rows are wallpaper",
            high - low
        );

        // and how much of that happens between one corner and the next,
        // which is what stretches a bubble rather than moving it
        let step = wide / FOAM_CELLS as f32;
        let mut worst = 0.0f32;

        for i in 0..FOAM_CELLS {
            for j in 0..FOAM_CELLS {
                let (x, z) = (
                    at.x - wide * 0.5 + i as f32 * step,
                    at.z - wide * 0.5 + j as f32 * step,
                );
                let here = lumpy(x * FOAM_SWIRL, z * FOAM_SWIRL) * FOAM_SWIM;
                let next = lumpy((x + step) * FOAM_SWIRL, z * FOAM_SWIRL) * FOAM_SWIM;

                // the face's own step over that distance is step / FOAM_TILE
                worst = worst.max((next - here).abs() / (step / FOAM_TILE));
            }
        }

        assert!(
            worst < 0.35,
            "between two corners the warp changes the face's own step by \
             {:.0}%, which stretches a bubble inside its cap rather than \
             moving the tile",
            worst * 100.0
        );
    }

    /// Spec 0217: the water comes up through the foam that is thin.
    ///
    /// **The face is the only thing fine enough to cut the lace.** The
    /// crust is a grid of 12 cm cells and the tendrils in Jake's
    /// photograph are one to five, so the outline of the mesh can never
    /// hold them; the face is 1.6 mm a texel. The thinning is in its
    /// alpha and nowhere else.
    ///
    /// Read off the baked texture and not off the curve again, so a bake
    /// that stopped writing alpha would fail this rather than passing a
    /// test that had the formula written in it twice.
    ///
    /// Two sided, because both ends are a tub with no lace in it: nothing
    /// gone is the hard shoreline this replaced, and everything gone is no
    /// foam at all.
    ///
    /// **Asked of each band and not of the paint**, since spec 0239. The
    /// paint used to be the lace, and this read its alpha straight. The
    /// paint is now the skin the caps sit in, whole wherever it has not
    /// broken, and the thinning is the band's own cut.
    ///
    /// **And asked at a half rather than at `CUTOUT`**, since spec 0240
    /// draws the crust see-through: a texel the band catches part way is
    /// blended now, so there is no value at which the engine throws one
    /// away and the question is how much of it the eye still reads.
    #[test]
    fn the_water_comes_up_through_the_foam_that_is_thin() {
        let face = foam_face(WHEN);

        assert!(
            face.has_holes(),
            "the engine does not read the crust as holed, so it is drawn in \
             the pass that fills them in and the lace never reaches the tub"
        );

        /// Half gone, which is the most of it the eye still reads as water.
        const FAINT: f32 = 0.5;

        let texels = &face.levels[0].pixels;
        let many = texels.len() / 4;
        let gone = |band: usize| {
            let cut = foam_cut(band);

            texels
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|texel| {
                    let alpha = f32::from(texel[3]) / 255.0;
                    let out = ((alpha - cut.at) / cut.over.max(1e-6)).clamp(0.0, 1.0);

                    out < FAINT
                })
                .count()
        };

        let deepest = gone(0);
        let shoreline = gone(FOAM_BANDS.len() - 1);

        assert!(
            deepest * 100 < many * 5,
            "{} of {} texels are faint where the crust is deepest, which \
             is not a film",
            deepest,
            many
        );

        assert!(
            shoreline * 100 > many * 40,
            "{} of {} texels are left at the shoreline, where the water \
             should be coming up through it",
            many - shoreline,
            many
        );
    }

    /// Spec 0215: the painted bubbles swell and go.
    ///
    /// **Because a grain that never changes is a printed cloth.** Jake,
    /// 2026-12-09: *it moves as though it's just a sheet, real bubbles
    /// grow and pop into and over each other.* The face was painted once
    /// at start-up, so every bubble in the tub was the same bubble for as
    /// long as the game ran and all the motion there was came from the
    /// crust boiling under it and the grain sliding over the water.
    ///
    /// Two halves. A weight that runs from nothing up to all of it and
    /// back, which is one bubble's life, and a face that is a different
    /// face a second later, which is that life reaching the picture. The
    /// second is paced against a span far shorter than a life, so what it
    /// shows is the lives and not noise.
    #[test]
    fn the_painted_bubbles_swell_and_go() {
        assert!(
            (swelling(FACE_GROWS) - 1.0).abs() < 1e-3,
            "a bubble is {:.3} of itself at the top of its life",
            swelling(FACE_GROWS)
        );
        assert!(
            swelling(0.0) < 0.1 && swelling(0.999) < 0.1,
            "a bubble arrives at {:.3} and leaves at {:.3}, where both have \
             to be near nothing or it does not grow and does not go",
            swelling(0.0),
            swelling(0.999)
        );

        let now = Bubbles::at_moment(WHEN);
        let soon = Bubbles::at_moment(WHEN + FACE_LIVES / 500.0);
        let later = Bubbles::at_moment(WHEN + 1.0);
        let (mut moved, mut barely, mut asked) = (0, 0, 0);

        for y in (0..FACE_TEXELS as i64).step_by(2) {
            for x in (0..FACE_TEXELS as i64).step_by(2) {
                let here = now.looking(x, y).0;

                asked += 1;

                if (here - later.looking(x, y).0).abs() > 0.08 {
                    moved += 1;
                }

                if (here - soon.looking(x, y).0).abs() > 0.08 {
                    barely += 1;
                }
            }
        }

        assert!(
            moved * 100 > asked * 15,
            "only {} of {} texels change in a second, so the grain is still \
             the one picture",
            moved,
            asked
        );
        // the control: a span a five hundredth of a life long moves
        // almost nothing, so what the reading above sees is bubbles
        // living rather than a face that differs from itself
        assert!(
            barely * 100 < asked * 3,
            "{} of {} texels change over a five hundredth of a life, against \
             {} over a second, so this reading is noise either way",
            barely,
            asked,
            moved
        );
    }

    /// Spec 0210: every bubble on the face is lit as its own sphere.
    ///
    /// **Because that is what three rounds of pattern work kept missing.**
    /// Jake, 2026-12-08: *now it looks like cobblestone. we want foam.*
    /// The face said only how bright a texel is, and every texel carried
    /// the crust's own normal, so every bubble in the tub was lit from
    /// the same angle by the same amount. Packed or scattered, round or
    /// square, a sheet lit that way is a patterned floor.
    ///
    /// Read as the step across a bubble along the light, which is nothing
    /// at all when brightness depends only on how far out from a middle a
    /// texel is, and large when each bubble has a near side and a far one.
    #[test]
    fn every_bubble_on_the_face_is_lit_as_its_own_sphere() {
        let along = glam::vec2(-0.48, -0.47).normalize() * 3.0;
        let face = Bubbles::at_moment(WHEN);
        let mut steps: Vec<f32> = Vec::new();

        for y in 0..FACE_TEXELS as i64 {
            for x in 0..FACE_TEXELS as i64 {
                let near = face.looking(x + along.x as i64, y + along.y as i64).0;
                let far = face.looking(x - along.x as i64, y - along.y as i64).0;

                steps.push((near - far).abs());
            }
        }

        steps.sort_by(|a, b| a.partial_cmp(b).expect("no texel is a nan"));

        let middling = steps[steps.len() / 2];

        // a floor, so a blank face does not pass the comparison below by
        // having nothing to compare
        assert!(middling > 0.06, "the face hardly changes at all");

        // **The same step taken across the light.** This is the whole
        // test. The absolute step alone says nothing: a face of flat
        // cells moves 0.095 either way, because its film lines are steps
        // too. What a lit sheet has and a patterned one does not is that
        // the two directions differ, and this one does, 0.152 along
        // against 0.101 across.
        let across = glam::vec2(-0.47, 0.48).normalize() * 3.0;
        let mut sideways: Vec<f32> = Vec::new();

        for y in 0..FACE_TEXELS as i64 {
            for x in 0..FACE_TEXELS as i64 {
                let one = face.looking(x + across.x as i64, y + across.y as i64).0;
                let two = face.looking(x - across.x as i64, y - across.y as i64).0;

                sideways.push((one - two).abs());
            }
        }

        sideways.sort_by(|a, b| a.partial_cmp(b).expect("no texel is a nan"));

        assert!(
            sideways[sideways.len() / 2] * 1.25 < middling,
            "a step across the light moves the face {:.4} and a step along it \
             {:.4}, so the face is not lit, it is only noisy",
            sideways[sideways.len() / 2],
            middling
        );
    }

    /// Spec 0208: a padded crust is one size and draws the same thing.
    ///
    /// **Because the padding is the whole of the fix and is invisible.**
    /// Nothing on screen changes when it works, which is how a fix like
    /// this goes in broken and stays: the spare triangles name one corner
    /// three times and have no area, so a crust padded wrongly would draw
    /// a wedge nobody is looking for.
    #[test]
    fn a_padded_crust_is_one_size_and_draws_the_same_thing() {
        let (at, wide, _) = tub(9.0);
        let mut sizes = Vec::new();

        // **A band and not the whole sheet**, because that is what is
        // padded: each band is its own mesh with its own high water mark,
        // so the sheet joined back up is not a thing the engine is ever
        // given. Spec 0227.
        for tick in 0..6 {
            let mut skin = foam_skin(at, wide, 9.0 + tick as f32 * 0.4, &|_, _| at.y).remove(0);
            let was = skin.indices.len();

            pad_crust(&mut skin, 40_000, 150_000);
            sizes.push((skin.vertices.len(), skin.indices.len()));

            let flat = skin.indices[was..]
                .chunks(3)
                .filter(|three| three[0] == three[1] && three[1] == three[2])
                .count();

            assert_eq!(
                flat * 3,
                skin.indices.len() - was,
                "at {:.1} s the padding added {} spare corners and only {} of \
                 its triangles draw nothing",
                9.0 + tick as f32 * 0.4,
                skin.indices.len() - was,
                flat * 3
            );
            assert!(
                skin.indices[was..]
                    .iter()
                    .all(|&n| n < skin.vertices.len() as u32),
                "a spare triangle names a corner the crust does not have"
            );
        }

        // the point of all of it: every cut comes out the same size, so
        // the engine writes it over itself instead of finding new room
        assert!(
            sizes.windows(2).all(|two| two[0] == two[1]),
            "the padded crust comes out at {:?}, which is more than one size",
            sizes
        );

        // the control: unpadded, they differ, or this proves nothing
        let loose: Vec<usize> = (0..6)
            .map(|tick| {
                foam_skin(at, wide, 9.0 + tick as f32 * 0.4, &|_, _| at.y)
                    .remove(0)
                    .indices
                    .len()
            })
            .collect();

        assert!(
            loose.windows(2).any(|two| two[0] != two[1]),
            "every cut is the same size before padding too, at {:?}, so this \
             test would pass with no padding at all",
            loose
        );
    }

    /// Spec 0211: the crust never stands higher than the rim it sits in.
    ///
    /// **Because a tub you cannot see is not a tub.** Jake, 2026-12-09:
    /// *this is unreadable as a hottub.* The crust's depth was the base of
    /// a multiply rather than the depth it reached: 0.165 with a ridge
    /// term over it running to 2.7, so where it piled it stood 0.35 on a
    /// shell whose rim is 0.12 above the water. Standing at the rim you
    /// saw no far rim, no far wall and no water past the first few metres,
    /// because the foam was nearly three times the height of the thing
    /// holding it. A white relief landscape with grey holes in it.
    ///
    /// Two sided, because the easy way to pass the first half is to have
    /// no crust at all. The crust has to reach `SEEN` somewhere as well as
    /// stay under the rim, so flattening it breaks this the other way.
    ///
    /// `SEEN` is its own number and not a share of `FOAM_THICK`, which
    /// would shrink with it and guard nothing. It is what relief has to
    /// stand to be relief at all from the rim of a tub this wide, and it
    /// only happens to sit near `FOAM_THICK`.
    #[test]
    fn the_crust_never_stands_higher_than_the_rim_it_sits_in() {
        let (at, wide, _) = tub(9.0);
        let mut deepest = 0.0f32;
        let steps = 260;
        for tick in 0..5 {
            let since = 7.0 + tick as f32 * 3.3;
            for i in 0..steps {
                for j in 0..steps {
                    let x = at.x + (i as f32 / steps as f32 - 0.5) * wide;
                    let z = at.z + (j as f32 / steps as f32 - 0.5) * wide;
                    deepest = deepest.max(foam_at(at, wide, vec3(x, at.y, z), since));
                }
            }
        }

        assert!(
            deepest < TUB_FREEBOARD,
            "the crust piles {:.3} m over the water and the rim stands \
             {:.3} m, so the foam is taller than the tub",
            deepest,
            TUB_FREEBOARD
        );
        const SEEN: f32 = 0.045;
        assert!(
            deepest > SEEN,
            "the crust only ever reaches {:.3} m, which is under the {:.3} \
             it takes to read as relief, so it is a sheet of paper and the \
             bar above it means nothing",
            deepest,
            SEEN
        );
    }

    /// Spec 0208: the crust's shape is coarser than the grid it is cut on.
    ///
    /// **Because relief finer than a cell is not relief, it is noise.**
    /// Jake, 2026-12-08: *the texture reads a little gravelly.* The ridge
    /// term's second octave had features 17 cm wide on a grid of 13 cm
    /// cells, so no cell could hold its shape and each one took whatever
    /// value the pattern happened to have there: a spike, next to another
    /// spike, which is a sawtooth against the dark wall and reads as a
    /// heap of gravel rather than as foam.
    ///
    /// Measured along a line of cells, because that is the line the eye
    /// follows along the silhouette.
    ///
    /// **Rows, because spec 0211 shrank the crust's footprint.** The edge
    /// is cut at an absolute 4 mm, so thinning the crust from 0.35 to
    /// 0.075 took its coverage of the tub from about 65 per cent to about
    /// 43 and the same sweep came back with 1,357 cells where the sample
    /// guard wants 1,400. More rows, not a lower guard: what moved is how
    /// much crust there is to sample, not how much of it has to be clean.
    #[test]
    fn the_crusts_shape_is_coarser_than_its_grid() {
        let (at, wide, _) = tub(9.0);
        let step = wide / FOAM_CELLS as f32;
        let mut steep = 0;
        let mut counted = 0;
        let rows = 56;

        for row in 0..rows {
            let z = at.z + (scattered(row * 7) - 0.5) * wide * 0.6;

            for n in 0..FOAM_CELLS {
                let x = at.x - wide * 0.3 + n as f32 * step;
                let here = foam_at(at, wide, vec3(x, at.y, z), 9.0);
                let next = foam_at(at, wide, vec3(x + step, at.y, z), 9.0);

                if here < FOAM_EDGE || next < FOAM_EDGE {
                    continue;
                }

                counted += 1;

                // a cell that climbs or falls by a third of the whole
                // crust's depth is a cliff, and a run of them is a saw
                if (next - here).abs() > FOAM_THICK * 0.33 {
                    steep += 1;
                }
            }
        }

        // scaled off the grid, so changing it does not quietly gut this
        assert!(
            counted > FOAM_CELLS * 10,
            "only {} cells of crust were found over {} rows of {}",
            counted,
            rows,
            FOAM_CELLS
        );
        // **Six in a hundred and not one.** Some steep cells are the
        // crust's own shoreline, where foam meets water and is supposed
        // to have an edge; those are not the fault. What Jake saw scores
        // nine, this scores four, and squaring the ridge instead of
        // cubing it moves nothing, which is how the shoreline's share
        // was told apart from the sawtooth's.
        assert!(
            steep * 100 < counted * 6,
            "{} of {} cells inside the crust climb or fall by a third of its \
             depth in one cell, so its shape is finer than the grid can cut \
             and the silhouette is a sawtooth",
            steep,
            counted
        );
    }

    /// Spec 0207: the foam moves, and its grain moves with it.
    ///
    /// **Because a still picture cannot show this and I kept judging it
    /// from one.** Jake, 2026-12-08: *the bubbles look static.* They were,
    /// twice over. The crust drifted three and a half centimetres a second
    /// across a tub eighteen metres wide, which is less than the width of
    /// one of its own channels in the time anybody looks at it; and the
    /// painted grain was read off world position alone, so every bubble
    /// stayed exactly where it was while the foam slid over it.
    ///
    /// Both halves get a bar in metres rather than a nod, because both
    /// were moving and neither was moving enough to see.
    #[test]
    fn the_foam_moves_and_its_grain_moves_with_it() {
        let (at, wide, _) = tub(9.0);
        let places = 2000;
        let where_ = |n: u32| {
            vec3(
                at.x + (scattered(n * 2) - 0.5) * wide * 0.7,
                at.y,
                at.z + (scattered(n * 2 + 1) - 0.5) * wide * 0.7,
            )
        };
        // **How much of the tub swapped between foam and water**, which
        // is the thing an eye follows. Read instead as how far the depth
        // moved, a crust that has shifted a centimetre scores almost as
        // well as one that has crossed the tub, because most of the
        // surface is saturated either way: the old drift and the new one
        // came out at one per cent against ten, where this tells them
        // apart five against thirty nine.
        let swapped = (0..places)
            .filter(|n| {
                let on = where_(*n);

                (foam_at(at, wide, on, 9.0) >= FOAM_EDGE)
                    != (foam_at(at, wide, on, 10.0) >= FOAM_EDGE)
            })
            .count() as f32
            / places as f32;

        assert!(
            swapped > 0.25,
            "in a second {:.0}% of the tub swaps between foam and water, so \
             it is a photograph of foam",
            swapped * 100.0
        );

        // **And the grain travels with it, read off the mesh's own uv.**
        // Asked of `foam_adrift` instead, this says only that the number
        // is big, and passes whether or not the sweep ever reads it,
        // which is the state the face was actually in.
        let uv_at = |since: f32| {
            let skin = sheet(at, wide, since, &|_, _| at.y);
            let want = vec2(at.x + 2.0, at.z - 1.0);

            skin.vertices
                .iter()
                .map(|one| {
                    (
                        (vec2(one.position[0], one.position[2]) - want).length(),
                        vec2(one.uv[0], one.uv[1]),
                    )
                })
                .min_by(|a, b| a.0.partial_cmp(&b.0).expect("no corner is a nan"))
                .expect("the crust has corners")
                .1
        };
        let went = (uv_at(10.0) - uv_at(9.0)).length() * FOAM_TILE;
        // **Against the drift and not against a bubble's width.** Written
        // as *further than a bubble is wide*, this said the sheet slides
        // fast, which spec 0209 is the undoing of: the foam boils where it
        // stands now and the drift is a current under it. What has to hold
        // either way is that the grain goes where the crust goes.
        let with_it = (foam_adrift(10.0) - foam_adrift(9.0)).length() / FOAM_GRAIN;

        assert!(with_it > 0.05, "the crust has no drift to travel with");
        assert!(
            (went - with_it).abs() < with_it * 0.1,
            "in a second the crust drifts {:.3} m and its grain travels \
             {:.3}, so the bubbles are not going where the foam goes",
            with_it,
            went
        );

        // the control: the crust is not simply different everywhere from
        // one moment to the next, which a hash of the time would also pass
        let near = (0..places)
            .filter(|n| {
                let on = where_(*n);

                (foam_at(at, wide, on, 9.0) - foam_at(at, wide, on, 9.02)).abs() < FOAM_THICK * 0.1
            })
            .count();

        assert!(
            near > places as usize * 9 / 10,
            "only {} of {} places are near where they were a fiftieth of a \
             second ago, so the crust is not moving, it is being redrawn",
            near,
            places
        );
    }

    /// Spec 0206: a handrail starts on the deck and lands in the water.
    ///
    /// **Both ends, because each was wrong on its own first.** Read as a
    /// drop from the foot, the far end came out half a metre below the
    /// floor, which is through the tub's own base; and planted where the
    /// steps are, the post rose out of the tread it is there to help you
    /// up. A rail that fails either is a hoop on the deck.
    #[test]
    fn a_handrail_starts_on_the_deck_and_lands_in_the_water() {
        let (at, wide, deep) = tub(9.0);
        let steps_to = at.z - wide * 0.5 - TUB_BORDER;

        for foot in rails(9.0) {
            let from = foot + rail_along(0.0);
            let to = foot + rail_along(1.0);

            assert!(
                (from.y - floor()).abs() < 1e-3 && from.z < steps_to,
                "a rail starts at {:.2} high and {:.2} along, where the deck \
                 is {:.2} and the border round the lip ends at {:.2}",
                from.y,
                from.z,
                floor(),
                steps_to
            );
            assert!(
                inside_tub(at, wide, to.x, to.z) > 0.0,
                "a rail ends {:.2} outside the tub, so it comes down on the \
                 deck it started from",
                -inside_tub(at, wide, to.x, to.z)
            );
            assert!(
                (at.y - deep..at.y).contains(&to.y),
                "a rail ends at {:.2}, where the water is {:.2} and the \
                 tub's own floor is {:.2}",
                to.y,
                at.y,
                at.y - deep
            );
        }

        // the control: the two rails are two, and apart
        let feet = rails(9.0);

        assert!(
            feet.len() == 2 && (feet[0] - feet[1]).length() > 1.0,
            "the rails are {} and {:.2} apart, so the readings above are of \
             one rail twice over",
            feet.len(),
            feet.first()
                .zip(feet.get(1))
                .map_or(0.0, |(a, b)| (*a - *b).length())
        );
    }

    /// Spec 0219: the border rings the tub at one height, on the floor.
    ///
    /// **All the way round and laid on**, which are the two things a
    /// border has to be. One height because a course that steps where two
    /// runs meet reads as four separate strips; on the floor rather than
    /// in it because a border sunk flush is two tops in one plane, which
    /// is the speckle this very floor's own border had.
    ///
    /// Spec 0206 asked this of four straight runs and four turned ones.
    /// Sunk, the tub is square and the turns are gone, so this reads the
    /// four that are left.
    #[test]
    fn the_border_rings_the_tub_at_one_height_and_stands_on_the_floor() {
        let (at, wide, _) = tub(9.0);
        let band: Vec<Aabb> = built(9.0)
            .into_iter()
            .filter(|(_, made)| *made == Made::Band)
            .map(|(box_, _)| box_)
            // **By where it is and not by how high.** A step's nose is
            // the same course in another place, so a reading by height
            // counts runs that are not this border at all, and a reading
            // that cut them would be the claim itself.
            .filter(|box_| {
                let middle = (box_.min + box_.max) * 0.5;
                let in_by = inside_tub(at, wide, middle.x, middle.z);

                in_by < 0.0 && in_by > -(TUB_BORDER * 1.5)
            })
            .collect();

        assert!(
            band.len() == 4,
            "{} runs of the border, where the tub has four sides",
            band.len()
        );

        for box_ in &band {
            assert!(
                (box_.max.y - (floor() + TUB_BORDER_UP)).abs() < 1e-3,
                "a run of the border tops out at {:.3} where the others are \
                 at {:.3}",
                box_.max.y,
                floor() + TUB_BORDER_UP
            );
            assert!(
                box_.max.y > floor() + 1e-4,
                "the border tops out at {:.4} and the floor at {:.4}, so the \
                 two are one plane and will speckle",
                box_.max.y,
                floor()
            );
        }
    }

    /// Spec 0205: the painted grain repeats exactly, so it has no seam.
    ///
    /// **Asked of the function and not of the picture.** The face is laid
    /// on the crust thirty times in each direction, so a seam is a grid of
    /// lines and not one. Read off the painted texture it hid: a wrap
    /// broken two different ways both passed a reading of the join
    /// against the columns beside it, because a handful of bubbles
    /// averaged down a column of 256 is nothing. [`Bubbles::at`] takes
    /// any coordinate at all, so the claim is an equality.
    ///
    /// [`Bubbles::at`]: super::Bubbles::at
    #[test]
    fn the_painted_grain_repeats_exactly() {
        let many = FACE_TEXELS as i64;
        let face = Bubbles::at_moment(WHEN);

        for n in 0..400 {
            let x = (scattered(n * 2) * many as f32) as i64;
            let y = (scattered(n * 2 + 1) * many as f32) as i64;

            // **The texel and not the float.** A place a whole tile over
            // is the same arithmetic on bigger numbers, so the two come
            // out a millionth apart; what the texture holds is a byte, and
            // a byte is what a seam would have to show up in. The break
            // this caught read 0.70 against 0.92, which is 57 of them.
            //
            // **And within one of it, not equal to it.** Spec 0215 built
            // the lattice once rather than at every texel, so the middle
            // is now the cell plus a jitter worked out beforehand where
            // it used to be the cell plus the jitter's two terms in a
            // row. Same number, different order, and a float adds in the
            // order it is given: one sample of 400 lands a byte apart.
            // One is not a seam and 57 still is.
            let texel = |x, y| (face.looking(x, y).0.clamp(0.0, 1.0) * 255.0) as u8;

            for (dx, dy) in [(many, 0), (0, many), (-many, many), (many * 3, -many)] {
                assert!(
                    texel(x, y).abs_diff(texel(x + dx, y + dy)) <= 1,
                    "the face reads {} at {},{} and {} a tile away at {},{}, \
                     so it does not repeat and the crust wears a grid of seams",
                    texel(x, y),
                    x,
                    y,
                    texel(x + dx, y + dy),
                    x + dx,
                    y + dy
                );
            }
        }

        // the control: a step that is not a whole tile does change it,
        // so the equality above is a property of the tiling rather than
        // of a face that reads the same everywhere
        let moved = (0..400)
            .filter(|n| {
                let x = (scattered(n * 2) * many as f32) as i64;
                let y = (scattered(n * 2 + 1) * many as f32) as i64;

                let texel = |x, y| (face.looking(x, y).0.clamp(0.0, 1.0) * 255.0) as u8;

                texel(x, y) != texel(x + many / 3, y + 7)
            })
            .count();

        assert!(
            moved > 380,
            "only {} of 400 places read differently a third of a tile away, \
             so the face is nearly flat and repeating proves nothing",
            moved
        );
    }

    /// Spec 0205: the painted grain is bright, and is grain.
    ///
    /// **Both halves, because each on its own passes something wrong.** A
    /// flat white sheet is bright and has no grain; a sheet of noise has
    /// grain and reads as dirt. What the photographs have is pale foam
    /// with bubbles in it.
    #[test]
    fn the_painted_grain_is_bright_and_is_grain() {
        let face = foam_face(WHEN);
        let reds: Vec<f32> = face.levels[0]
            .pixels
            .iter()
            .step_by(4)
            .map(|p| *p as f32)
            .collect();
        let mean = reds.iter().sum::<f32>() / reds.len() as f32;
        let spread =
            (reds.iter().map(|r| (r - mean).powi(2)).sum::<f32>() / reds.len() as f32).sqrt();

        // **The lit end, and then the whole.** This asked only that the
        // face averages over 200, which was right while it was a nearly
        // uniform sheet and wrong from spec 0210 on: a bubble lit as a
        // sphere has a far side, and a tubful of them averages 187 while
        // every one of them still has white on it. What a grey crust
        // actually looks like is one with no white anywhere.
        let mut sorted = reds.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).expect("no texel is a nan"));

        let lit = sorted[sorted.len() * 9 / 10];

        assert!(
            lit > 225.0,
            "the brightest tenth of the face reaches only {:.0} of 255, so \
             the crust is painted grey",
            lit
        );
        assert!(
            mean > 150.0,
            "the face averages {:.0} of 255, so the crust is in shadow all \
             over however white its highlights are",
            mean
        );
        assert!(
            (6.0..60.0).contains(&spread),
            "the face varies by {:.1}, where under 6 is a flat sheet with no \
             bubbles in it and over 60 is dirt",
            spread
        );
    }

    /// Spec 0205: the crust covers much of the tub and not all of it.
    ///
    /// **Both bars, because both are faults this has had.** Nine rafts on
    /// open water is what the bubbles could manage and is not what a blown
    /// tub looks like; a sheet over the whole surface was the crust's own
    /// first build and is a tablecloth. What Jake's photographs have is
    /// foam with channels of clear water cut through it.
    #[test]
    fn the_crust_covers_much_of_the_tub_and_not_all_of_it() {
        let (at, wide, _) = tub(40.0);
        let mut covered = 0;
        let mut asked = 0;

        for i in 0..90 {
            for j in 0..90 {
                let x = at.x - wide * 0.5 + wide * (i as f32 + 0.5) / 90.0;
                let z = at.z - wide * 0.5 + wide * (j as f32 + 0.5) / 90.0;

                asked += 1;

                if foam_at(at, wide, vec3(x, at.y, z), 9.0) >= FOAM_EDGE {
                    covered += 1;
                }
            }
        }

        let share = covered as f32 / asked as f32;

        assert!(
            (0.40..0.88).contains(&share),
            "the crust covers {:.2} of the tub, where under 0.40 is rafts on \
             open water and over 0.88 is a tablecloth",
            share
        );
    }

    /// Spec 0205: the crust's edge is its own and not the grid's.
    ///
    /// **This is the fault the clipping exists for.** The first build drew
    /// a cell or left it out whole, so every edge ran along grid lines and
    /// the channels had staircase banks eight centimetres to a step: an
    /// outline you can follow, which is what spec 0200 threw the cutouts
    /// out for, arriving by another road.
    ///
    /// Read as the share of the crust's corners that stand between grid
    /// lines rather than on them. Cut by cell, that share is nothing.
    ///
    /// **Both ways round**, with the same mesh read against the grid it
    /// would have been cut on.
    #[test]
    fn the_crusts_edge_is_its_own_and_not_the_grids() {
        let (at, wide, _) = tub(40.0);
        let skin = sheet(at, wide, 9.0, &|_, _| at.y);
        let step = wide / FOAM_CELLS as f32;
        let from = vec2(at.x - wide * 0.5, at.z - wide * 0.5);
        let between = |one: f32, off: f32| {
            let how = ((one - off) / step).fract().abs();

            (1e-3..1.0 - 1e-3).contains(&how)
        };
        let off_grid = skin
            .vertices
            .iter()
            .filter(|one| between(one.position[0], from.x) || between(one.position[2], from.y))
            .count();

        assert!(
            skin.vertices.len() > 1000,
            "only {} corners in the crust, which proves little",
            skin.vertices.len()
        );
        assert!(
            off_grid > skin.vertices.len() / 12,
            "{} of {} corners stand between grid lines, so the crust is cut \
             on the grid and its channels have staircase banks",
            off_grid,
            skin.vertices.len()
        );

        // the control: every corner of the grid it is cut over is on that
        // grid, so a reading that called those off it would call anything
        // off it
        let on_grid = (0..=FOAM_CELLS)
            .filter(|i| between(from.x + *i as f32 * step, from.x))
            .count();

        assert!(
            on_grid == 0,
            "{} of the grid's own lines read as off the grid, so this \
             reading cannot tell one from the other",
            on_grid
        );
    }

    /// No foam hangs over the side, at any moment of the churn.
    ///
    /// **It used to be the balls and now it is only the crust.** A ball
    /// was a middle and a radius and was checked against the tub from the
    /// day it existed; the crust was never asked, and spec 0212 found it
    /// hanging 15 cm past a shell whose rim stands 12. Spec 0213 then
    /// took the 1,600 balls off the tub, so the crust is all that is left
    /// to ask, and it is the claim specs 0200, 0201, 0204 and 0205 each
    /// made of the balls: the foam stays in the tub.
    #[test]
    fn no_foam_hangs_over_the_tub() {
        let (at, wide, _) = tub(40.0);
        let mut worst = f32::MAX;

        for tick in 0..40 {
            let since = tick as f32 * 0.17;
            let skin = sheet(at, wide, since, &|_, _| at.y);

            for one in &skin.vertices {
                worst = worst.min(inside_tub(at, wide, one.position[0], one.position[2]));
            }
        }

        assert!(
            worst >= 0.0,
            "a corner of the crust stands {:.3} m past the tub's wall",
            -worst
        );

        // the control: the crust is cut over a square grid and the tub's
        // corners are turned, so the reading has to call the grid's own
        // outer corners out, or it would call anything in
        let step = wide / FOAM_CELLS as f32;
        let outside = (0..=FOAM_CELLS)
            .flat_map(|i| (0..=FOAM_CELLS).map(move |j| (i, j)))
            .filter(|(i, j)| {
                let x = at.x - wide * 0.5 + *i as f32 * step;
                let z = at.z - wide * 0.5 + *j as f32 * step;
                inside_tub(at, wide, x, z) < 0.0
            })
            .count();

        assert!(
            outside > 0,
            "not one corner of the grid the crust is cut over reads as \
             outside the tub, so this reading cannot tell one from the other"
        );
    }

    /// The crust lies thicker over a jet, which is where foam is made.
    ///
    /// **Measured between the jets and not at a corner.** Spec 0200
    /// measured the pile against the far end of the tub and spec 0204
    /// found the same reading give nothing at all, the mound having grown
    /// wider than anywhere there was foam. The jets are on a grid, so the
    /// place with least foam is the middle of four of them, and that is a
    /// place there is always one of.
    #[test]
    fn the_foam_heaps_where_the_air_comes_up() {
        let (at, wide, _) = tub(40.0);
        let jets = jets(at, wide);
        let mut over_jet = 0.0f32;
        let mut between = 0.0f32;

        for jet in &jets {
            over_jet += foam_at(at, wide, *jet, 9.0);
            between += foam_at(
                at,
                wide,
                *jet + vec3(JET_STEP * 0.5, 0.0, JET_STEP * 0.5),
                9.0,
            );
        }

        over_jet /= jets.len() as f32;
        between /= jets.len() as f32;

        assert!(
            over_jet > between * 1.08,
            "the crust lies {:.4} over a jet and {:.4} between four of \
             them, so the air coming up makes no difference to it",
            over_jet,
            between
        );
    }

    /// The crust rides on the water rather than at a height of its own.
    ///
    /// **Which is what spec 0200's `FOAM_UP` was for and no longer has to
    /// be.** Foam that floats at a fixed height over the still surface is
    /// drowned by any crest taller than that, and a blown tub is nothing
    /// but crests: the quads at 1.4 cm had the water coming through them
    /// as smooth grey bowls. The crust reads the water under each of its
    /// corners instead, so there is no height for a crest to beat.
    #[test]
    fn the_crust_rides_on_the_water() {
        let (at, wide, _) = tub(40.0);
        let flat = sheet(at, wide, 9.0, &|_, _| at.y);
        let heaved = sheet(at, wide, 9.0, &|_, _| at.y + 1.0);

        assert!(
            flat.vertices.len() == heaved.vertices.len() && !flat.vertices.is_empty(),
            "the two crusts are cut differently, so nothing below compares \
             like with like"
        );

        for (still, risen) in flat.vertices.iter().zip(heaved.vertices.iter()) {
            assert!(
                (risen.position[1] - still.position[1] - 1.0).abs() < 1e-3,
                "the water rose a metre and the crust over it rose {:.3}",
                risen.position[1] - still.position[1]
            );
        }
    }
}
