//! What the room's surfaces are made of, woven here rather than loaded.
//! Spec 0005.
//!
//! The room was thirteen flat boxes in a flat corridor, and no amount of
//! colouring them fixed that: a box is a box at any hue. Every surface was one
//! colour across its whole face, which is the thing an eye has nothing to land
//! on.
//!
//! An arcade's floor is the loudest thing in it, and this is that: a dark
//! ground with bright shapes thrown over it, the pattern that exists so the
//! carpet does not show what gets spilled on it.
//!
//! Procedural and deterministic, the way cairn weaves its wood grain and
//! cascada draws its pips. Nothing is loaded and the same tile comes out every
//! time.

use blitzkit::texture::TextureData;
use glam::Vec3;

/// How many texels across one tile of it is.
pub const WOVEN: u32 = 160;

/// How many times it repeats across the floor.
///
/// The engine's sampler repeats, so this is the floor quad's own u and v rather
/// than anything baked into the tile. Eight across thirty units is a tile a
/// little under four units wide, which is about a stride and a half.
pub const TILES: f32 = 8.0;

/// The ground it is woven on, and the threads thrown over it.
///
/// Dark, because the room is dim on purpose and a bright floor would be the
/// brightest thing in it. The shapes are the arcade colours, the ones a cabinet
/// band already burns in.
const GROUND: [u8; 3] = [16, 15, 34];
const THREADS: [[u8; 3]; 5] = [
    [220, 44, 120],
    [38, 190, 210],
    [240, 190, 60],
    [120, 70, 200],
    [60, 200, 120],
];

/// How many shapes are thrown over one tile.
const THROWN: u32 = 52;

/// The arcade carpet's pile, per [`pile`]. Eight tiles across thirty units is
/// a little over two centimetres a texel, which is about a tuft of the cut
/// pile a floor like this is laid in.
///
/// Deeper than the nook's rug, because a broadloom carpet walked on by a few
/// thousand people is not an even surface and a hand knotted rug very nearly
/// is. It is also what makes the thrown shapes read as woven into the floor
/// rather than printed on it, which is most of what the two carpets differ by.
///
/// **Jake, 2026-11-09: the arcade floor could be more carpet like too.**
const WOVEN_PILE: i32 = 24;
const WOVEN_ROW: i32 = 9;
pub const WOVEN_SEED: u32 = 0x5EED_0008;

/// The ground it is woven on, as a colour.
///
/// Only the checks ask: the floor's darkness used to live in a constant they
/// could read, and it moved in here when the floor became a texture. Nothing
/// the room draws needs it, because the weave carries it.
#[cfg(test)]
pub fn ground() -> glam::Vec3 {
    glam::vec3(
        GROUND[0] as f32 / 255.0,
        GROUND[1] as f32 / 255.0,
        GROUND[2] as f32 / 255.0,
    )
}

/// The brightest thread thrown over it, as a colour.
///
/// Only the checks ask, the same way only they ask for the ground. `aim`
/// counts what the wear of spec 0020 does to both, and a wash that mutes the
/// loudest thing on this floor mutes the rest of it too.
#[cfg(test)]
pub fn thread() -> glam::Vec3 {
    let brightest = THREADS
        .iter()
        .copied()
        .max_by_key(|thread| thread.iter().map(|shade| *shade as u32).sum::<u32>())
        .unwrap_or([255, 255, 255]);

    glam::vec3(
        brightest[0] as f32 / 255.0,
        brightest[1] as f32 / 255.0,
        brightest[2] as f32 / 255.0,
    )
}

/// The rug in the nook, which is not the arcade's carpet.
///
/// The room out there is a dim neon hall and its floor is confetti on black,
/// which is right for it. The nook is a study off it, and a study's floor is a
/// rug: a dark ground, a border, and a figure repeated across it. The whole
/// point of the nook is that it is not the arcade, and the floor is the largest
/// single thing in anybody's view of it.
/// One rug and not a tiled floor, which is the whole difference between a rug
/// and lino. Laid three times over it came out as three stretched lozenges in a
/// row, because a tile count stretches with the quad and the nook is twice as
/// long as it is deep.
/// A boarded floor for the nook: how big the picture is, how much floor one
/// tile of it covers, and how many planks lie across that tile.
///
/// The nook had the arcade's carpet under it, which is confetti on black, and a
/// rug wall to wall was hiding that rather than fixing it. Shrink the rug to
/// something a room would actually have and the confetti comes back out round
/// the edges of it, which is worse than before: a study with a neon floor
/// showing at the skirting.
pub const BOARDS: u32 = 192;
pub const BOARD_TILE: f32 = 2.4;
pub const PLANKS: u32 = 6;
pub const BOARD_SEED: u32 = 0x5EED_0003;
const BOARD_PALE: i32 = 206;
const BOARD_JOINT: i32 = 96;

/// A floor of boards: planks down the long way, a dark line between them, and a
/// butt joint across each one at a place of its own.
///
/// The joints are staggered rather than in a line. Boards laid end to end in a
/// row is not a floor, it is a grid, and a grid is the one thing the eye reads
/// as a texture rather than as a thing.
pub fn boards(seed: u32) -> TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // one tone and one joint per plank, decided before any pixel is laid, so a
    // plank is one colour the whole way down rather than noise in a strip
    let planks: Vec<(i32, u32)> = (0..PLANKS)
        .map(|_| (BOARD_PALE + (next() % 29) as i32 - 14, next() % BOARDS))
        .collect();

    let wide = BOARDS / PLANKS;
    let mut pixels = Vec::with_capacity((BOARDS * BOARDS * 4) as usize);
    for y in 0..BOARDS {
        for x in 0..BOARDS {
            let (tone, joint) = planks[(x / wide) as usize % planks.len()];
            // the grain, which runs down the plank and not across it
            let grain = ((next() % 11) as i32 - 5) / 2;
            let edge = x % wide == 0 || x % wide == wide - 1;
            let butt = y == joint || y == (joint + 1) % BOARDS;
            let shade = if edge || butt {
                BOARD_JOINT
            } else {
                (tone + grain).clamp(0, 255)
            } as u8;

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(BOARDS, BOARDS, pixels)
}

/// A barrel's skin: staves down it, a seam between each pair, and the grain
/// running the way the wood does.
///
/// A barrel the colour of wood is not a barrel made of wood. What a cask
/// actually looks like is a ring of separate boards, each one a slightly
/// different timber, with a dark line where two meet, and that is all this is.
pub const STAVE_WIDE: u32 = 256;
pub const STAVE_TALL: u32 = 96;
pub const STAVE_SEED: u32 = 0x5EED_0004;
const STAVE_PALE: i32 = 214;
const STAVE_SEAM: i32 = 92;

pub fn staves(seed: u32, count: u32) -> TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // one tone per stave, settled before any pixel is laid, so a board is a
    // board all the way down rather than noise in a strip
    let wide = STAVE_WIDE / count.max(1);
    let tones: Vec<i32> = (0..count.max(1))
        .map(|_| STAVE_PALE + (next() % 37) as i32 - 18)
        .collect();

    // the grain, which is long streaks down the board and not speckle. Settled
    // per column so a streak runs the whole height of a stave, because that is
    // what the grain in a sawn board does and a per pixel wobble is sand.
    //
    // It was a wobble, of plus or minus two parts in 255, which against a stave
    // tone that varies by eighteen is nothing at all. What the eye reads as
    // wood is a handful of dark lines down the length of each board.
    let streaks: Vec<i32> = (0..STAVE_WIDE)
        .map(|_| {
            let roll = next() % 100;

            if roll < 14 {
                -(26 + (next() % 16) as i32)
            } else if roll < 26 {
                -(9 + (next() % 8) as i32)
            } else {
                (next() % 7) as i32 - 3
            }
        })
        .collect();

    let mut pixels = Vec::with_capacity((STAVE_WIDE * STAVE_TALL * 4) as usize);
    for y in 0..STAVE_TALL {
        for x in 0..STAVE_WIDE {
            let stave = (x / wide.max(1)) as usize % tones.len();
            let into = x % wide.max(1);
            // the grain wanders a little down the board rather than ruling a
            // straight line, so it reads as timber and not as a pinstripe
            let drift = ((y as f32 / STAVE_TALL as f32 * 9.0 + stave as f32).sin() * 2.0) as i32;
            let grain = streaks[((x as i32 + drift).rem_euclid(STAVE_WIDE as i32)) as usize];
            // and the barrel's own shading round its belly, so a stave reads as
            // round before a light touches it
            let round = (x as f32 / STAVE_WIDE as f32 * std::f32::consts::TAU).cos();
            let lit = (round * 16.0) as i32;
            let seam = into == 0 || into == wide.max(1) - 1;

            let shade = if seam {
                STAVE_SEAM
            } else {
                (tones[stave] + grain + lit).clamp(0, 255)
            } as u8;

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(STAVE_WIDE, STAVE_TALL, pixels)
}

/// The rug in the cellar, which is a different animal from the nook's.
///
/// The nook's is a plain band and a medallion, which is what a reading room has
/// on its floor. This one is an afghan: a dark madder ground, a row of guls
/// down the middle, and four borders rather than one. What makes a rug from
/// that part of the world read at a glance is that the pattern repeats across
/// it in a grid rather than resolving into one shape in the middle.
/// A panel of grained timber: quartered so the figure runs out from the middle
/// of each board, with a sapwood edge either side.
///
/// A board is not a brown rectangle. What makes a panelled room read as a
/// panelled room rather than as painted hardboard is that each board has its
/// own figure, the figure runs the length of it, and it is lighter at the edges
/// where the sawn face catches the light.
pub const GRAIN_WIDE: u32 = 128;
pub const GRAIN_TALL: u32 = 384;
pub const GRAIN_SEED: u32 = 0x5EED_0005;

/// How many boards are cut, so a wall is not one tree in one place repeated.
pub const GRAINS: u32 = 5;
const GRAIN_PALE: i32 = 218;

/// How a board was cut out of the log, which is the whole difference between
/// the two kinds of wood in this building.
///
/// Flat sawn takes the cut off the side of the log, so the saw crosses the
/// rings and they come out as the long nested arches everybody calls
/// cathedral figure. Quarter sawn splits the log to the heart first, so the
/// rings stand on end and run the length of the board as straight stripes.
///
/// Spec 0068 says the steading is staved where the village is boarded. This
/// is what that is: the hall's staves are riven off a block with an axe,
/// which is quarter sawn by another name, and the village's boards come off
/// a saw bench.
#[derive(Copy, Clone, PartialEq)]
pub enum Sawn {
    Flat,
    Quartered,
}

/// The xorshift this file's bakes are seeded from.
fn rolling(seed: u32) -> impl FnMut() -> u32 {
    let mut rng = seed | 1;

    move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    }
}

/// One board's rings, worked out before any of it is drawn.
///
/// **In texels and not in metres**, because what it is told is the size of
/// the picture. Two bakes of one board at different sizes are two different
/// boards, which is right: they are two boards.
struct Figure {
    pith: (f32, f32),
    year: f32,
    late: f32,
    wobble: Vec<f32>,
    across: f32,
    along: f32,
    sawn: Sawn,
    /// The pale wood between the dark bands, which decides how much of the
    /// colour multiplied by this survives.
    ///
    /// **The cellar's is dark on purpose and the field's cannot be.** A
    /// texture multiplies the colour it is drawn in, so a bake that averages
    /// four fifths of white takes a fifth off every wall wearing it.
    /// `aim::COFFER` was chosen with that already in it, which is why the
    /// panelling is mahogany at 218. `aim::VILLAGE_WALL` was chosen for a
    /// bare board, so a bake for the village has to come back near white or
    /// the boards go grey against their own gable.
    pale: f32,
}

/// A board cut from a seed, `across` by `along` texels.
///
/// **The order it asks the rolling for things is load bearing.** Two of the
/// bakes below are the same arithmetic written out at different sizes and in
/// different directions, and what keeps the cellar's panelling the bytes it
/// has always been is that this takes its numbers in the order the one
/// function used to.
fn figure(
    next: &mut impl FnMut() -> u32,
    across: u32,
    along: u32,
    sawn: Sawn,
    pale: i32,
) -> Figure {
    // Where the tree's heart was, relative to this board. Outside it across
    // the width and somewhere along its length.
    let pith = (
        -(across as f32) * (0.35 + (next() % 500) as f32 / 1000.0),
        along as f32 * ((next() % 1000) as f32 / 1000.0 - 0.25),
    );

    // a year's growth, and how much of each year is the dark band at the end
    // of it. Years are not all the same width, so the spacing wanders.
    let year = 7.0 + (next() % 1000) as f32 / 1000.0 * 5.0;
    let late = 0.26 + (next() % 1000) as f32 / 1000.0 * 0.12;
    let wobble: Vec<f32> = (0..64)
        .map(|_| (next() % 1000) as f32 / 1000.0 - 0.5)
        .collect();

    Figure {
        pith,
        year,
        late,
        wobble,
        across: across as f32,
        along: along as f32,
        sawn,
        pale: pale as f32,
    }
}

impl Figure {
    /// The shade at one point of the board, in texels from its corner.
    fn at(&self, across: f32, along: f32, next: &mut impl FnMut() -> u32) -> u8 {
        // how far this point is from the heart, which is what decides which
        // year's wood it is.
        //
        // **Across alone when the board is quartered**, which is the rings
        // standing on end: the saw is going along them rather than through
        // them, so there are no arches to see and what is left is stripes.
        let reach = match self.sawn {
            Sawn::Flat => ((across - self.pith.0).powi(2) + (along - self.pith.1).powi(2)).sqrt(),
            Sawn::Quartered => (across - self.pith.0).abs(),
        };

        // The rings are not true circles: a tree grows unevenly and the saw
        // is not exactly flat, so the distance wanders a little.
        //
        // **And the wander goes the way the cut does.** On a flat sawn board
        // it runs along the length, which is what makes the arches lean and
        // breathe. On a riven stave it cannot: the split follows the grain,
        // so a stripe that wandered along the stave would be a stripe the
        // axe would have cut through. The wander there is across the stave
        // instead, which makes the stripes uneven in width and dead straight
        // down the length, which is what riven timber is.
        let wanders = match self.sawn {
            Sawn::Flat => along / self.along,
            Sawn::Quartered => across / self.across,
        };
        let n = (wanders * self.wobble.len() as f32) as usize;
        let drift = self.wobble[n.min(self.wobble.len() - 1)] * 3.2
            + match self.sawn {
                Sawn::Flat => (along * 0.04 + across * 0.02).sin() * 2.1,
                Sawn::Quartered => (across * 0.06).sin() * 2.1,
            };
        let into = ((reach + drift) / self.year).fract().abs();

        // the dark band at the end of a year, which is the grain you see,
        // and it is darkest at its outer edge rather than evenly dark
        let mut shade = self.pale;
        if into > 1.0 - self.late {
            let depth = (into - (1.0 - self.late)) / self.late;

            shade -= 16.0 + 46.0 * depth * depth;
        } else {
            // and the pale wood between bands, which is not flat either
            shade -= into * 7.0;
        }

        // the figure crowds together towards the edges of a flat sawn
        // board, where the saw is cutting across the rings rather than
        // along them
        let edge = (across / self.across - 0.5).abs() * 2.0;
        shade += edge * edge * 13.0;
        shade += ((next() % 11) as f32 - 5.0) * 0.5;

        shade.clamp(0.0, 255.0) as u8
    }
}

pub fn grained(seed: u32) -> TextureData {
    let mut next = rolling(seed);
    let board = figure(&mut next, GRAIN_WIDE, GRAIN_TALL, Sawn::Flat, GRAIN_PALE);
    let mut pixels = Vec::with_capacity((GRAIN_WIDE * GRAIN_TALL * 4) as usize);

    for y in 0..GRAIN_TALL {
        for x in 0..GRAIN_WIDE {
            let shade = board.at(x as f32, y as f32, &mut next);

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(GRAIN_WIDE, GRAIN_TALL, pixels)
}

/// Which of the cut boards a thing takes, off the seed it already has for
/// its tone.
///
/// **One account of the choosing**, because the village and the steading
/// both make it and a board that picks its figure one way and its shade
/// another is two boards.
pub fn pick(seed: f32) -> usize {
    (seed.abs() * 13.0) as usize % GRAINS as usize
}

/// A weatherboard off the side of a cabin: flat sawn, and lying down.
///
/// **The long axis is `u` here and `v` in [`grained`]**, which is not a
/// choice about wood. A cube's face runs its `u` along the face's own
/// horizontal and its `v` down it, so a board nailed up horizontally has its
/// length on `u`. Baked the other way round the figure runs across the board
/// instead of along it, which is a plank with the grain in the wrong
/// direction and reads immediately as wrong.
/// Near white, so what a board shows is its own colour with the figure
/// taken out of it rather than a colour dimmed by a quarter.
const FIELD_PALE: i32 = 252;

pub const SIDING_ACROSS: u32 = 128;
pub const SIDING_LONG: u32 = 1024;
pub const SIDING_SEED: u32 = 0x5EED_0009;

pub fn siding(seed: u32) -> TextureData {
    let mut next = rolling(seed);
    let board = figure(
        &mut next,
        SIDING_ACROSS,
        SIDING_LONG,
        Sawn::Flat,
        FIELD_PALE,
    );
    let mut pixels = Vec::with_capacity((SIDING_ACROSS * SIDING_LONG * 4) as usize);

    for across in 0..SIDING_ACROSS {
        for along in 0..SIDING_LONG {
            let shade = board.at(across as f32, along as f32, &mut next);

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(SIDING_LONG, SIDING_ACROSS, pixels)
}

/// A stave split off a block with an axe, standing on end.
///
/// Quarter sawn, so it is stripes rather than arches, and upright, so the
/// stripes run down `v` the way [`grained`]'s figure does. That is the whole
/// of what tells the steading from the village at a glance: the same colour,
/// the same courses, and the grain running the other way.
pub const RIVEN_SEED: u32 = 0x5EED_000A;

pub fn riven(seed: u32) -> TextureData {
    let mut next = rolling(seed);
    let stave = figure(
        &mut next,
        GRAIN_WIDE,
        GRAIN_TALL,
        Sawn::Quartered,
        FIELD_PALE,
    );
    let mut pixels = Vec::with_capacity((GRAIN_WIDE * GRAIN_TALL * 4) as usize);

    for along in 0..GRAIN_TALL {
        for across in 0..GRAIN_WIDE {
            let shade = stave.at(across as f32, along as f32, &mut next);

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(GRAIN_WIDE, GRAIN_TALL, pixels)
}

pub const STONE: u32 = 256;
pub const STONE_SEED: u32 = 0x5EED_0006;
const STONE_PALE: i32 = 206;
const STONE_JOINT: i32 = 128;

/// How many courses [`stonework`] lays to one tile of itself, and how many
/// metres of wall that tile covers.
///
/// **Here and not in the wall that wears it**, which is where they started.
/// A course is 1.9 over six, 0.317, and a block in it is about half a metre
/// by a third: a stone two people lift. That is a fact about this picture
/// and about how big it is drawn, so it is one fact however many walls are
/// built out of it. The ruined hall had it, and when Asgard's wall wanted
/// the same course it would have had to read the ruin's, which is a wall
/// taking its masonry from another building rather than from the stone.
pub const STONE_COURSES: u32 = 6;
pub const STONE_TILE: f32 = 1.9;
pub const COURSE: f32 = STONE_TILE / STONE_COURSES as f32;

/// One box, as six faces with the stone laid on them at its own size.
///
/// **And not a scaled cube.** A cube's picture runs nought to one on every
/// face however big that face is, so one of these stretched over a twelve
/// metre wall is six courses twelve metres long: blocks you can count from
/// across the field. Here each face counts its own tiles out of its own
/// size, so the picture is the same size on a wall and on a stone that came
/// off it.
///
/// `turn` is about y, since everything built out of this stands up.
pub fn stone_box(out: &mut blitzkit::mesh::MeshData, box_: blitzkit::collision::Aabb, turn: f32) {
    let middle = box_.center();
    let half = box_.size() * 0.5;
    let spin = glam::Quat::from_rotation_y(turn);

    for (way, up) in [
        (Vec3::X, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_Z, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::NEG_Y, Vec3::Z),
    ] {
        let across = up.cross(way);
        let deep = (half * way.abs()).length();
        let wide = (half * across.abs()).length();
        let high = (half * up.abs()).length();
        let face = middle + spin * (way * deep);
        let (u, v) = (spin * across, spin * up);
        let normal = (spin * way).to_array();
        let first = out.vertices.len() as u32;

        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            out.vertices.push(blitzkit::mesh::Vertex::new(
                (face + u * (wide * x) + v * (high * y)).to_array(),
                normal,
                [(x + 1.0) * wide / STONE_TILE, (y + 1.0) * high / STONE_TILE],
            ));
        }

        out.indices
            .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }
}

pub fn stonework(seed: u32) -> TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // where each course sits and where the joints in it fall, decided before
    // any pixel is laid so a block is one block all the way across
    let courses = STONE_COURSES;
    let deep = STONE / courses;
    let laid: Vec<(i32, Vec<u32>)> = (0..courses)
        .map(|_| {
            let shove = next() % deep;
            let mut joints = Vec::new();
            let mut at = shove;
            while at < STONE {
                joints.push(at);
                at += deep + next() % (deep * 2);
            }

            (STONE_PALE + (next() % 23) as i32 - 11, joints)
        })
        .collect();

    let mut pixels = Vec::with_capacity((STONE * STONE * 4) as usize);
    for y in 0..STONE {
        let course = (y / deep.max(1)) as usize % laid.len();
        let (tone, joints) = &laid[course];
        let bed = y % deep.max(1);

        for x in 0..STONE {
            let on_a_joint = joints.iter().any(|at| x.abs_diff(*at) < 2);
            let on_a_bed = bed < 2;
            // one block's own tone, so two side by side are not the same stone
            let block = joints.iter().filter(|at| **at <= x).count() as i32;
            let speckle = (next() % 23) as i32 - 11;

            let shade = if on_a_joint || on_a_bed {
                STONE_JOINT
            } else {
                (tone + (block * 37) % 19 - 9 + speckle).clamp(0, 255)
            } as u8;

            pixels.extend_from_slice(&[shade, shade, shade, 255]);
        }
    }

    TextureData::from_pixels(STONE, STONE, pixels)
}

pub const AFGHAN: u32 = 512;
/// **Brighter than it was, and no lighter in what it is.** 86 of red read as
/// black in a room this dim, and a floor that reads as black is a hole: the
/// nook is lit by sconces at head height and almost nothing reaches its
/// floor, so whatever the ground is has to carry its own colour down into
/// the dark. Jake, 2026-11-09, it looks accurate, the floor is dark it just
/// doesn't have a lot of colour.
///
/// Still a dark red. The hue is where it was and only the value moved, so
/// the gul and the ivory still sit above it by the same distance.
const AFGHAN_GROUND: [u8; 3] = [122, 34, 30];
const AFGHAN_DARK: [u8; 3] = [38, 14, 16];
const AFGHAN_GUL: [u8; 3] = [150, 74, 40];
const AFGHAN_IVORY: [u8; 3] = [196, 170, 128];

pub fn afghan(long: f32) -> TextureData {
    let (wide, tall) = (AFGHAN, (AFGHAN as f32 * long).round() as u32);
    let mut pixels = Vec::with_capacity((wide * tall * 4) as usize);
    for _ in 0..wide * tall {
        pixels.extend_from_slice(&[AFGHAN_GROUND[0], AFGHAN_GROUND[1], AFGHAN_GROUND[2], 255]);
    }

    let mut ink = |x: i32, y: i32, colour: [u8; 3]| {
        if x < 0 || y < 0 || x >= wide as i32 || y >= tall as i32 {
            return;
        }
        let n = ((y as u32 * wide + x as u32) * 4) as usize;
        pixels[n] = colour[0];
        pixels[n + 1] = colour[1];
        pixels[n + 2] = colour[2];
    };

    // the borders: a main one with a guard stripe either side of it, which is
    // how every rug of this kind is put together and is most of what separates
    // one from a printed mat. Inset in pixels, so they do not stretch.
    for (inset, thick, colour) in [
        (6i32, 4i32, AFGHAN_DARK),
        (14, 5, AFGHAN_IVORY),
        (21, 3, AFGHAN_DARK),
        (26, 30, AFGHAN_GUL),
        (58, 3, AFGHAN_DARK),
        (63, 5, AFGHAN_IVORY),
        (70, 4, AFGHAN_DARK),
    ] {
        for step in 0..thick {
            let at = inset + step;
            for x in 0..wide as i32 {
                ink(x, at, colour);
                ink(x, tall as i32 - 1 - at, colour);
            }
            for y in 0..tall as i32 {
                ink(at, y, colour);
                ink(wide as i32 - 1 - at, y, colour);
            }
        }
    }

    // a running figure in the main border, which is the band that carries the
    // work. A plain stripe reads as a frame; this reads as weaving.
    let band = (26, 56);
    let every = 34;
    for step in 0..(wide as i32 / every + 2) {
        for (along, across) in [(step * every, true), (step * every, false)] {
            for n in 0i32..10 {
                let bite: i32 = n - 5;
                let deep = band.0 + 7 + (bite.abs()) * 2;

                for thick in 0..3 {
                    if across {
                        ink(along + n * 3, deep + thick, AFGHAN_IVORY);
                        ink(along + n * 3, tall as i32 - 1 - deep - thick, AFGHAN_IVORY);
                    } else {
                        ink(deep + thick, along + n * 3, AFGHAN_IVORY);
                        ink(wide as i32 - 1 - deep - thick, along + n * 3, AFGHAN_IVORY);
                    }
                }
            }
        }
    }

    // and the field: guls in a grid, each an octagon inside an octagon with a
    // hooked cross at its heart, and a small star between every four of them.
    let edge = 84;
    let field = (edge, wide as i32 - edge, edge, tall as i32 - edge);
    let across = 2;
    let step_x = (field.1 - field.0) / across;
    let down = ((field.3 - field.2) / step_x).max(1);
    let step_y = (field.3 - field.2) / down;

    for row in 0..down {
        for col in 0..across {
            let middle = (
                field.0 + step_x * col + step_x / 2,
                field.2 + step_y * row + step_y / 2,
            );
            let reach = step_x.min(step_y) / 2 - 6;

            for (ring, colour) in [
                (reach, AFGHAN_DARK),
                (reach - 6, AFGHAN_IVORY),
                (reach - 11, AFGHAN_DARK),
            ] {
                let cut = (ring as f32 * 0.42) as i32;
                for step in -ring..=ring {
                    let side = (ring - step.abs()).min(ring - cut);

                    for thick in 0..3 {
                        ink(middle.0 + step, middle.1 + side + thick, colour);
                        ink(middle.0 + step, middle.1 - side - thick, colour);
                        ink(middle.0 + side + thick, middle.1 + step, colour);
                        ink(middle.0 - side - thick, middle.1 + step, colour);
                    }
                }
            }

            // the hooked cross in the middle of it
            let arm = reach / 3;
            for step in -arm..=arm {
                for thick in 0..3 {
                    ink(middle.0 + step, middle.1 + thick, AFGHAN_GUL);
                    ink(middle.0 + thick, middle.1 + step, AFGHAN_GUL);
                }
            }
            for side in [-1i32, 1] {
                for hook in 0..(arm / 2) {
                    for thick in 0..3 {
                        ink(
                            middle.0 + side * arm + thick,
                            middle.1 + side * hook,
                            AFGHAN_GUL,
                        );
                        ink(
                            middle.0 + side * hook,
                            middle.1 + side * arm + thick,
                            AFGHAN_GUL,
                        );
                    }
                }
            }

            // and a star in the corner between every four guls
            if row + 1 < down {
                let star = (middle.0, middle.1 + step_y / 2);
                for step in -7i32..=7 {
                    let side = 7 - step.abs();
                    for thick in 0..2 {
                        ink(star.0 + step, star.1 + side + thick, AFGHAN_IVORY);
                        ink(star.0 + step, star.1 - side - thick, AFGHAN_IVORY);
                    }
                }
            }
        }
    }

    TextureData::from_pixels(wide, tall, pixels)
}

pub const RUG: u32 = 512;
pub const RUG_TILES: f32 = 1.0;
const RUG_GROUND: [u8; 3] = [52, 20, 24];

/// The nook rug's pile, per [`pile`]. 512 across a rug of seven and three
/// quarter metres is about a centimetre and a half a texel, which is one knot
/// of a rug this kind.
///
/// **Jake, 2026-11-09: the floor could have texture like a real carpet.**
const RUG_PILE: i32 = 18;
const RUG_ROW: i32 = 8;
pub const RUG_SEED: u32 = 0x5EED_0007;
const RUG_FIGURE: [u8; 3] = [122, 48, 44];
const RUG_THREAD: [u8; 3] = [168, 132, 72];

pub fn rug(long: f32) -> TextureData {
    let (wide, tall) = (RUG, (RUG as f32 * long).round() as u32);
    let mut pixels = Vec::with_capacity((wide * tall * 4) as usize);
    for _ in 0..wide * tall {
        pixels.extend_from_slice(&[RUG_GROUND[0], RUG_GROUND[1], RUG_GROUND[2], 255]);
    }

    // row major, which for a square rug it did not have to be: the old one
    // indexed x before y, which on a square is a transpose nobody can see in a
    // design symmetric about both axes. On a rug twice as long as it is wide it
    // is the picture sideways.
    let mut ink = |x: i32, y: i32, colour: [u8; 3]| {
        if x < 0 || y < 0 || x >= wide as i32 || y >= tall as i32 {
            return;
        }
        let n = ((y as u32 * wide + x as u32) * 4) as usize;
        pixels[n] = colour[0];
        pixels[n + 1] = colour[1];
        pixels[n + 2] = colour[2];
    };

    // a band round the outside, and a pair of threads inside it. Inset the same
    // number of pixels from every edge rather than the same fraction, which is
    // the whole reason this takes a shape: a square rug stretched over a room
    // twice as long as it is wide has a border twice as thick across the ends as
    // it is down the sides, and nothing else in the picture gives it away.
    const BANDS: [i32; 5] = [10, 11, 12, 20, 24];
    for &inset in &BANDS {
        for x in 0..wide as i32 {
            ink(x, inset, RUG_THREAD);
            ink(x, tall as i32 - 1 - inset, RUG_THREAD);
        }
        for y in 0..tall as i32 {
            ink(inset, y, RUG_THREAD);
            ink(wide as i32 - 1 - inset, y, RUG_THREAD);
        }
    }
    for inset in 13..20 {
        for x in 13..wide as i32 - 13 {
            ink(x, inset, RUG_FIGURE);
            ink(x, tall as i32 - 1 - inset, RUG_FIGURE);
        }
        for y in 13..tall as i32 - 13 {
            ink(inset, y, RUG_FIGURE);
            ink(wide as i32 - 1 - inset, y, RUG_FIGURE);
        }
    }

    // and one lozenge in the middle of it, which is what a rug has: a medallion
    // drawn three times over, each a little inside the last. It stretches with
    // the rug where the border does not, because a long rug has a long medallion
    // and a long border is just a mistake.
    let (mx, my) = (wide as i32 / 2, tall as i32 / 2);
    for (reach, colour) in [
        (wide as i32 * 7 / 20, RUG_THREAD),
        (wide as i32 * 6 / 20, RUG_FIGURE),
        (wide as i32 / 8, RUG_THREAD),
    ] {
        let (rx, ry) = (reach, (reach as f32 * long).round() as i32);
        let steps = rx.max(ry).max(1);
        for step in 0..=steps {
            let part = step as f32 / steps as f32;
            let (dx, dy) = ((rx as f32 * part) as i32, (ry as f32 * (1.0 - part)) as i32);

            for (x, y) in [
                (mx + dx, my + dy),
                (mx + dx, my - dy),
                (mx - dx, my + dy),
                (mx - dx, my - dy),
            ] {
                for thick in 0..3 {
                    ink(x, y + thick, colour);
                    ink(x + thick, y, colour);
                }
            }
        }
    }

    // and the pile over the whole of it, pattern included
    pile(&mut pixels, wide, tall, RUG_SEED, RUG_PILE, RUG_ROW);

    TextureData::from_pixels(wide, tall, pixels)
}

/// The nap, laid over a carpet that is otherwise drawn in flat colours.
///
/// **A carpet of one colour is a painted floor.** Both of this building's have
/// been one: every texel of the arcade's ground was the same three bytes and so
/// was every texel of the nook's, and it does not show until the room is lit
/// well enough to see the floor at all.
///
/// A knot rather than a cloud of noise: `deep` is how far a knot may stand off
/// the shade it is woven in, as a percentage, and `row` is how much darker the
/// line between two rows of knots is. Knots sit in rows, and that line is what
/// a carpet has that a field of random numbers has not.
///
/// A shade and not a colour, so the hue stays the pattern's and the pile only
/// says how the light catches it. It goes over the pattern as well as the
/// ground, because a carpet's pattern is woven in the same pile.
fn pile(pixels: &mut [u8], wide: u32, tall: u32, seed: u32, deep: i32, row: i32) {
    let mut rng = seed | 1;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    for y in 0..tall {
        for x in 0..wide {
            let n = ((y * wide + x) * 4) as usize;
            let knot = (next() % (deep as u32 * 2 + 1)) as i32 - deep;
            let between = if y % 3 == 0 { -row } else { 0 };

            for channel in 0..3 {
                let was = pixels[n + channel] as i32;
                pixels[n + channel] = (was * (100 + knot + between) / 100).clamp(0, 255) as u8;
            }
        }
    }
}

/// A number from a number, so the same tile is woven every time.
///
/// `pub(crate)` since spec 0332, which wants the same jitter for the
/// billows down the bridge's flanks and had no reason to write a
/// second hash.
pub(crate) fn from(seed: u32) -> u32 {
    let mut n = seed.wrapping_mul(0x9E37_79B9);
    n ^= n >> 15;
    n = n.wrapping_mul(0x85EB_CA6B);
    n ^= n >> 13;
    n
}

/// Where a texel lands when a shape runs off the edge.
///
/// A tile that does not wrap has a seam every few strides, and a floor made of
/// seams is worse than a floor of one colour.
fn wrapped(at: i32) -> u32 {
    at.rem_euclid(WOVEN as i32) as u32
}

/// The carpet.
pub fn woven() -> TextureData {
    let mut pixels = Vec::with_capacity((WOVEN * WOVEN * 4) as usize);
    for _ in 0..WOVEN * WOVEN {
        pixels.extend_from_slice(&[GROUND[0], GROUND[1], GROUND[2], 255]);
    }

    let mut ink = |x: i32, y: i32, colour: [u8; 3]| {
        let n = ((wrapped(y) * WOVEN + wrapped(x)) * 4) as usize;
        pixels[n] = colour[0];
        pixels[n + 1] = colour[1];
        pixels[n + 2] = colour[2];
    };

    for shape in 0..THROWN {
        let roll = from(shape);
        let x = (roll % WOVEN) as i32;
        let y = ((roll >> 8) % WOVEN) as i32;
        let colour = THREADS[(roll >> 16) as usize % THREADS.len()];
        let size = 4 + (roll >> 20) % 7;

        match (roll >> 24) % 3 {
            // a triangle
            0 => {
                for row in 0..size {
                    for across in 0..=row {
                        ink(x + across as i32 - row as i32 / 2, y + row as i32, colour);
                    }
                }
            }
            // a chevron
            1 => {
                for step in 0..size {
                    let step = step as i32;
                    for thick in 0..2 {
                        ink(x + step, y + step + thick, colour);
                        ink(x - step, y + step + thick, colour);
                    }
                }
            }
            // and a square
            _ => {
                let small = (size / 2).max(2) as i32;
                for row in 0..small {
                    for across in 0..small {
                        ink(x + across, y + row, colour);
                    }
                }
            }
        }
    }

    // and the pile over it, shapes included
    pile(&mut pixels, WOVEN, WOVEN, WOVEN_SEED, WOVEN_PILE, WOVEN_ROW);

    TextureData::from_pixels(WOVEN, WOVEN, pixels)
}

/// How many texels across the worn track is, how finely its curve is measured
/// on the way in, and how much of it the speck takes off.
///
/// 256 over a quad a little under four units across is a texel every centimetre
/// and a half, which is finer than anything a wash with no edge in it needs.
pub const WORN: u32 = 256;
const WORN_STEPS: u32 = 48;
const WORN_SPECK: f32 = 0.2;
const WORN_SEED: u32 = 0x5EED_0009;

/// Where the track's two control points sit, as shares of the way from the
/// aisle to the wall.
///
/// The curve is a cubic and an S, and it has to be both. A Bezier leaves and
/// arrives along the line to its nearer control point, so a point out at the
/// aisle's own x holds the lane straight up the aisle before it turns, and a
/// point in at the wall's own x brings it to the hole face on. Somebody goes
/// through a doorway square, and a lane meeting the wall at an angle reads as
/// passing by rather than as going in.
///
/// It was a quadratic, with the one control point in at the wall's x. One
/// point cannot do both jobs, and the one it did was the arrival: a quadratic
/// moves most of the way across in its first third, so by the time the wear
/// had come up out of nothing the lane was already over at the wall and the
/// whole thing read as a rug laid straight at the skirting. With two points
/// the across is a smoothstep, which is to say it happens in the middle,
/// which is where somebody walking actually turns.
const WORN_LEAVES: f32 = 0.4;
const WORN_ARRIVES: f32 = 0.75;

/// How much of the track the wear comes up over, as a share of its length.
///
/// Wear is heaviest where the traffic converges, so it has to come up from
/// nothing somewhere, and a lane with a start you can see is a painted line.
/// Over the whole length, which is what this was, it is half strength at the
/// half way point and the track reads as a stain at the wall with a smear
/// behind it. Over the first two fifths it comes up while it is still out in
/// the aisle and is a lane for the rest of the way.
const WORN_TAPER: f32 = 0.3;

/// Nought below nought, one above one, and an S between them.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

/// The track itself, as a line of points and how far down it each one is.
///
/// Measured once into a line rather than solved for each of sixty-five
/// thousand texels. A Bezier lies inside the hull of its points, and all four
/// of these sit at one end's u or the other and between the two ends' v, so
/// the curve never leaves the box the two ends make. `behind` leans on that:
/// it keeps its quad clear of the two ends and so takes the whole track with
/// it.
fn curve(aisle: glam::Vec2, wall: glam::Vec2) -> Vec<(glam::Vec2, f32)> {
    let down = wall.y - aisle.y;
    let leaves = glam::vec2(aisle.x, aisle.y + down * WORN_LEAVES);
    let arrives = glam::vec2(wall.x, aisle.y + down * WORN_ARRIVES);

    (0..=WORN_STEPS)
        .map(|n| {
            let t = n as f32 / WORN_STEPS as f32;
            let rest = 1.0 - t;

            (
                aisle * (rest * rest * rest)
                    + leaves * (3.0 * rest * rest * t)
                    + arrives * (3.0 * rest * t * t)
                    + wall * (t * t * t),
                t,
            )
        })
        .collect()
}

/// The wear in the carpet where feet have gone: white, with the shape of it in
/// the alpha. Spec 0020.
///
/// White on purpose. What colour wear is belongs with every other colour in
/// `aim`, and `aim::WORN` is what this is multiplied by, so the alpha here is
/// a mask running nought to one and nothing else.
///
/// The two ends and the two widths come in rather than being worked out here,
/// because where the track runs is `behind`'s to say and this only weaves it.
/// They are in the quad's own units, which is why that quad is square: a band
/// of one width on a quad half as wide as it is long comes out twice as wide
/// across the turn as it is along the straight.
///
/// The band is full inside its own width and gone by the end of the fade, and
/// the fade is a few centimetres rather than a metre: a wash falling off over
/// a metre is a glow, and a glow on a floor reads as a lamp rather than as
/// wear.
///
/// **It does have one straight edge, at the outside, and that is the engine
/// rather than the drawing.** A texture's alpha here is a stencil and not a
/// blend, so the fade can run down to a third of itself and then has to stop.
/// See the mapping below.
pub fn worn(aisle: glam::Vec2, wall: glam::Vec2, wide: f32, fade: f32, shape: f32) -> TextureData {
    let along = curve(aisle, wall);

    let mut pixels = Vec::with_capacity((WORN * WORN * 4) as usize);
    for y in 0..WORN {
        for x in 0..WORN {
            let at = glam::vec2(
                (x as f32 + 0.5) / WORN as f32,
                (y as f32 + 0.5) / WORN as f32,
            );
            // how far off the track this texel is, and how far down the track
            // the nearest part of it lies
            let (off, down) = along
                .iter()
                .map(|(point, t)| {
                    // across the quad in the quad's own length rather than in
                    // its width, so a lane of one width is that width
                    // wherever the curve has got to
                    let off = (at - *point) * glam::vec2(shape, 1.0);

                    (off.length(), *t)
                })
                .min_by(|one, other| one.0.total_cmp(&other.0))
                .unwrap_or((f32::MAX, 0.0));

            // across the lane: full inside it, nothing past the fade, soft
            // between the two. And down it: nothing where it leaves the aisle,
            // full by `WORN_TAPER` of the way along.
            let worn = smooth((wide + fade - off) / fade) * smooth(down / WORN_TAPER);
            // and specked, so it is pile rather than an airbrush
            let roll = (from((y * WORN + x) ^ WORN_SEED) % 1000) as f32 / 1000.0;
            let speck = 1.0 - WORN_SPECK * roll;
            // lifted clear of the shader's cutout, which is the thing this got
            // wrong first time. A texture's alpha in this engine is a stencil
            // and not a fade: `blitzkit::text::CUTOUT` throws away every texel
            // under 0.35 before anything is lit. Written as a plain nought to
            // one ramp, the whole outer third of this lane's fade was being
            // discarded and the lane came out narrower than it was drawn, with
            // its edge at whatever contour happened to be 0.35.
            //
            // Mapped into what survives, the fade is real over the whole of
            // its own width and what is left is one step at the outer edge,
            // from a tenth of the wash to nothing. That step cannot be removed
            // on this engine at all: it is `CUTOUT` times the alpha `aim::WORN`
            // carries, which is six values of 255 against a wash of eighteen.
            // The speck goes in before the lift and not after. After it, a
            // texel at the thin end of the fade comes out at 0.35 times 0.8,
            // which is back under the cutout and thrown away again.
            let worn = worn * speck;
            let shade = if worn > 0.0 {
                blitzkit::text::CUTOUT + (1.0 - blitzkit::text::CUTOUT) * worn
            } else {
                0.0
            };

            // rounded up and not down, because the cutout is a threshold and
            // eight bits do not land on it: 0.35 of 255 is 89.25, and 89 back
            // out is 0.349, which is under the threshold by a rounding and
            // thrown away by it.
            let shade = (shade * 255.0).ceil().clamp(0.0, 255.0) as u8;

            pixels.extend_from_slice(&[255, 255, 255, shade]);
        }
    }

    TextureData::from_pixels(WORN, WORN, pixels)
}

/// A surface with something on it rather than nothing: a base colour with a
/// fine speck through it.
///
/// Not a pattern, a texture. The walls and the cabinets are big flat faces and
/// what they need is for the eye to find something when it lands, not another
/// thing to look at. Deliberately quiet: the carpet is the loud one and the
/// marquees are the bright one.
///
/// Non directional on purpose. `MeshData::cube` carries its uvs whichever way
/// round each face pleases, which is why the screens are their own quad, so a
/// speck is safe on a cube where a stripe would come out sideways on half of
/// it.
/// How big a picture of the village's flooring is, how many planks lie
/// across one, and how many of them are made.
///
/// **Not [`boards`], which is the nook's.** Spec 0286 gave the village its
/// own tile size for the same reason and this follows it: the nook is one
/// small floor seen from a chair, and out here the same picture lies on
/// every floor and every ceiling in eight buildings. At the village's tile
/// the nook's six planks come out a shade over half a metre wide, which is
/// a barn door; sixteen is a floorboard.
///
/// Four pictures rather than one, picked by where a patch lies, because
/// one picture laid over a whole floor puts every butt joint on a grid at
/// the tile's pitch, and a grid is the one thing the eye reads as a
/// pattern rather than as a floor. The same answer spec 0068 took for the
/// barn's siding.
/// **768 and not 384.** A tile is 3.6 metres, so 384 is nine millimetres
/// a texel and a growth ring is two or three. Given a figure at that
/// scale the arches came out as rows of dashes, which is the street's own
/// fault of spec 0123 in another room: the detail fell under a texel. 768
/// is four and a half millimetres and the rings hold together. Four
/// pictures and four bumps at 768 is nineteen megabytes against five,
/// built once.
pub const FLOOR_TEXELS: u32 = 768;
pub const FLOOR_PLANKS: u32 = 16;
pub const FLOORS: u32 = 4;
pub const FLOOR_SEED: u32 = 0x5EED_000D;

const FLOOR_PALE: f32 = 0.86;

/// How much of a plank's tone is its figure rather than its own shade.
///
/// Short of the whole of it, because a floor is swept and walked and what
/// a board shows underfoot is its grain through a finish rather than a
/// freshly planed face.
const FLOOR_FIGURE: f32 = 0.62;
const FLOOR_GROOVE: f32 = 0.0022;

/// How high the village's flooring stands at each point of a tile, and how
/// pale the plank there is.
///
/// A plank is crowned a little and the gap at its edge is a groove, so the
/// light runs along the joint rather than the joint being a dark line
/// somebody painted on. The butt joints are a groove too, each at a place
/// of its own down its plank: boards laid end to end in a row is not a
/// floor, it is a grid.
fn flooring_field(seed: u32) -> (Vec<f32>, Vec<f32>) {
    let many = FLOOR_TEXELS as usize;
    let wide = FLOOR_TEXELS / FLOOR_PLANKS;
    let roll = |n: u32| (from(seed ^ n.wrapping_mul(0x9E37_79B9)) % 4096) as f32 / 4096.0;
    let mut next = rolling(seed ^ 0xF100_0000);
    // **Its own figure a plank, cut from the same board the joinery is.**
    // Jake, 2026-12-13: *add detail, texture.* The floor was a flat tone a
    // plank with a groove either side of it, which at any distance is a
    // painted stripe. `figure` is already here and already makes a
    // flat-sawn board; it is baked at the board's own shape and read
    // stretched onto the plank, so the arches keep a board's proportions
    // whatever the plank's own texels work out to be.
    let planks: Vec<(f32, u32, u32, Figure)> = (0..FLOOR_PLANKS)
        .map(|n| {
            (
                FLOOR_PALE + roll(n * 3) * 0.14 - 0.07,
                (roll(n * 3 + 1) * FLOOR_TEXELS as f32) as u32,
                (roll(n * 3 + 2) * FLOOR_TEXELS as f32) as u32,
                figure(&mut next, GRAIN_WIDE, GRAIN_TALL, Sawn::Flat, GRAIN_PALE),
            )
        })
        .collect();
    let mut high = vec![0.0f32; many * many];
    let mut tone = vec![0.0f32; many * many];

    for y in 0..FLOOR_TEXELS {
        for x in 0..FLOOR_TEXELS {
            let plank = &planks[(x / wide) as usize];
            let (pale, one, two) = (plank.0, plank.1, plank.2);
            let across = (x % wide) as f32 / (wide - 1) as f32 * 2.0 - 1.0;
            // the crown, which is nothing much, and then the grooves cut
            // through it
            let crown = FLOOR_GROOVE * 0.22 * (1.0 - across * across);
            let edge = x % wide == 0 || x % wide == wide - 1;
            let butt = y == one || y == two;
            let n = (y * FLOOR_TEXELS + x) as usize;

            high[n] = if edge || butt {
                0.0
            } else {
                FLOOR_GROOVE + crown
            };
            let grain = plank.3.at(
                (x % wide) as f32 / wide as f32 * GRAIN_WIDE as f32,
                y as f32 / FLOOR_TEXELS as f32 * GRAIN_TALL as f32,
                &mut next,
            ) as f32
                / GRAIN_PALE as f32;

            tone[n] = pale
                * (1.0 - FLOOR_FIGURE + FLOOR_FIGURE * grain)
                * if edge || butt { 0.72 } else { 1.0 };
        }
    }

    (high, tone)
}

/// The village's flooring: boards down the long way of a patch, grooved
/// between them, and a butt joint across each plank at a place of its own.
pub fn flooring(seed: u32) -> TextureData {
    let (_, tone) = flooring_field(seed);
    let mut pixels = Vec::with_capacity((FLOOR_TEXELS * FLOOR_TEXELS * 4) as usize);

    for (n, pale) in tone.iter().copied().enumerate() {
        // the grain, which runs down the plank and not across it
        let grain = (from(seed.wrapping_mul(0x27D4_EB2D) ^ n as u32) % 256) as f32 / 256.0 - 0.5;

        for channel in [255.0, 250.0, 242.0] {
            pixels.push((channel * (pale + grain * 0.035)).clamp(0.0, 255.0) as u8);
        }

        pixels.push(255);
    }

    TextureData::from_pixels(FLOOR_TEXELS, FLOOR_TEXELS, pixels)
}

/// And the same field as a slope at every point, so a plank has an edge
/// the light catches rather than a line drawn where its edge would be.
///
/// `metres` is how much floor one tile covers, which decides how steep the
/// grooves come out and is the village's number rather than this module's.
pub fn flooring_bumps(seed: u32, metres: f32) -> TextureData {
    let (high, _) = flooring_field(seed);
    let many = FLOOR_TEXELS as usize;
    let per = metres / FLOOR_TEXELS as f32;

    TextureData::from_pixels(
        FLOOR_TEXELS,
        FLOOR_TEXELS,
        blitzkit::texture::normals_of(many, many, &high, per, per, true),
    )
}

/// How big a picture of straw is, how much hay one tile of it covers, how
/// many stems are in one, and the seed the barn's is made from.
///
/// Half a metre a tile, which puts a stem at a hand long and a couple of
/// millimetres across: the size a stem actually is, so the heap it lies on
/// has to be about four tiles round and one up to come out life size.
pub const STRAW: u32 = 256;
pub const STRAW_METRES: f32 = 0.55;
pub const STRAWS: usize = 1100;
pub const STRAW_SEED: u32 = 0x5EED_000C;

const STEM_LONG: f32 = 0.085;
const STEM_WIDE: f32 = 0.0028;

/// How far a stem stands off the ones under it.
///
/// **Flatter than a stem is round**, and that is the whole of what makes
/// this read as hay rather than as wire wool. At the two millimetres a
/// stem actually is, over a width of two, every slope in the map is past
/// sixty degrees: half the stems turn away from the lantern altogether
/// and the heap comes back in black patches with lit ones between them.
/// What a bump map is for is the light catching along a stem, not the
/// stem's own round.
const STEM_HIGH: f32 = 0.0013;

/// How high the straw stands at each point of a tile, and how pale the
/// stem standing there is.
///
/// **The stems take the higher of the two and not the sum.** Added, a
/// thousand of them pile into a dome and the picture is a hill with a few
/// scratches on it; taken as a maximum they lie over one another, which is
/// what a heap of stems does and what gives the field its edges.
///
/// The tone is carried along with the height rather than worked out from
/// it, so a stem is one shade down its whole length. Worked out from the
/// height, every stem is pale in the middle and dark at both edges, which
/// is a picture of tubes and not of straw.
fn straw_field(seed: u32, long: f32, stems: usize) -> (Vec<f32>, Vec<f32>) {
    let many = STRAW as usize;
    let per = STRAW_METRES / STRAW as f32;
    let mut high = vec![0.0f32; many * many];
    let mut tone = vec![0.5f32; many * many];
    let roll = |n: u32| (from(seed ^ n.wrapping_mul(0x9E37_79B9)) % 4096) as f32 / 4096.0;

    for stem in 0..stems {
        let n = stem as u32 * 7;
        let at = glam::vec2(roll(n) * STRAW_METRES, roll(n + 1) * STRAW_METRES);
        let turn = roll(n + 2) * std::f32::consts::TAU;
        let long = long * (0.55 + roll(n + 3) * 0.9);
        let along = glam::vec2(turn.cos(), turn.sin()) * long * 0.5;
        let shade = 0.26 + roll(n + 4) * 0.74;
        let tall = STEM_HIGH * (0.5 + roll(n + 5));
        let reach = (long * 0.5 + STEM_WIDE) / per;
        let middle = at / per;

        for dy in -(reach as i32)..=(reach as i32) {
            for dx in -(reach as i32)..=(reach as i32) {
                let x = middle.x as i32 + dx;
                let y = middle.y as i32 + dy;
                let here = glam::vec2(x as f32 * per, y as f32 * per) - at;
                // how far off the stem's own line this point is, and how
                // far along it, so the ends are round rather than cut
                let t = (here.dot(along) / along.length_squared().max(1e-9)).clamp(-1.0, 1.0);
                let off = (here - along * t).length();

                if off > STEM_WIDE {
                    continue;
                }

                let across = 1.0 - (off / STEM_WIDE).powi(2);
                let put = tall * across;
                let n = (y.rem_euclid(many as i32) as usize) * many
                    + x.rem_euclid(many as i32) as usize;

                if put > high[n] {
                    high[n] = put;
                    tone[n] = shade;
                }
            }
        }
    }

    (high, tone)
}

/// The straw itself: what the barn's hay is painted with.
/// A field of stems as a picture: the gaps between them are the shade
/// down inside the hay and a stem standing in one is lit.
fn lay(high: &[f32], tone: &[f32], floor: f32, gain: f32, shade: f32) -> TextureData {
    let mut pixels = Vec::with_capacity((STRAW * STRAW * 4) as usize);

    for n in 0..high.len() {
        let deep = (high[n] / STEM_HIGH).clamp(0.0, 1.0);
        let lit = floor + deep * gain + tone[n] * shade * deep;

        for channel in [255.0, 243.0, 206.0] {
            pixels.push((channel * lit).clamp(0.0, 255.0) as u8);
        }

        pixels.push(255);
    }

    TextureData::from_pixels(STRAW, STRAW, pixels)
}

fn bumps_of(high: &[f32]) -> TextureData {
    let many = STRAW as usize;
    let per = STRAW_METRES / STRAW as f32;

    TextureData::from_pixels(
        STRAW,
        STRAW,
        blitzkit::texture::normals_of(many, many, high, per, per, true),
    )
}

/// Loose hay: long stems lying every way, for the heaps.
pub fn straw(seed: u32) -> TextureData {
    let (high, tone) = straw_field(seed, STEM_LONG, STRAWS);

    lay(&high, &tone, 0.56, 0.34, 0.24)
}

/// And the same field as a slope at every point, so the stems catch the
/// lantern one at a time rather than the heap catching it in facets.
pub fn straw_bumps(seed: u32) -> TextureData {
    bumps_of(&straw_field(seed, STEM_LONG, STRAWS).0)
}

/// How a pressed bale differs from loose hay: shorter stems, and enough
/// more of them to fill the same ground.
///
/// **A bale's face is not a heap's.** Loose hay is long stems lying every
/// way and that is what a heap shows. What a bale shows is a cut face, a
/// dense mat of stem ends packed tight, and the loose picture on it came
/// out as a dark tangle of whips: wallpaper on a flat face rather than a
/// surface. Short and tight is a cut face at a glance and still pressed
/// hay on the bale's top, which is as near as one picture gets to both.
///
/// It is paler for the same reason. The gaps a long stem leaves are
/// shade down inside loose hay, and in a bale there is nothing like that
/// depth to be in shade.
const PRESSED_LONG: f32 = 0.034;
const PRESSED_STRAWS: usize = 3400;

pub fn pressed(seed: u32) -> TextureData {
    let (high, tone) = straw_field(seed, PRESSED_LONG, PRESSED_STRAWS);

    lay(&high, &tone, 0.68, 0.24, 0.15)
}

pub fn pressed_bumps(seed: u32) -> TextureData {
    bumps_of(&straw_field(seed, PRESSED_LONG, PRESSED_STRAWS).0)
}

/// How big a picture of limewash is, and the seed the village's is made
/// from.
pub const WASH: u32 = 128;
pub const WASH_SEED: u32 = 0x5EED_000B;

/// Limewash on plaster: the inside of every house and the chapel.
///
/// **Not [`mottled`], which is masonry at this size.** The mottle's broad
/// term is a roll per seven pixels across and one pixel down, so it comes
/// out as rows of little bricks. On a tile the size of the garden's wall
/// panel that is grain; over a metre and a bit of a bedroom wall it is
/// coursed stonework, and the first pass of the village's walls looked
/// rendered on the inside.
///
/// What a wall of lime actually has is cloud: broad soft patches where the
/// brush loaded and lifted, nothing with an edge, and a faint vertical
/// drag over it. So this is two lattices of smooth noise and a little
/// grain, and the lattices wrap, so the picture tiles.
pub fn limewash(seed: u32) -> TextureData {
    let at = |lattice: u32, x: u32, y: u32, salt: u32| {
        let (x, y) = (x % lattice, y % lattice);

        (from(
            seed ^ salt
                ^ y.wrapping_mul(0x9E37_79B9)
                    .wrapping_add(x.wrapping_mul(0x85EB_CA6B)),
        ) % 1024) as f32
            / 1024.0
    };
    // smoothstep between the four corners of the cell a pixel falls in
    let cloud = |lattice: u32, x: u32, y: u32, salt: u32| {
        let step = WASH as f32 / lattice as f32;
        let (u, v) = (x as f32 / step, y as f32 / step);
        let (i, j) = (u.floor() as u32, v.floor() as u32);
        let (fu, fv) = (u - u.floor(), v - v.floor());
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (eu, ev) = (ease(fu), ease(fv));
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;

        mix(
            mix(at(lattice, i, j, salt), at(lattice, i + 1, j, salt), eu),
            mix(
                at(lattice, i, j + 1, salt),
                at(lattice, i + 1, j + 1, salt),
                eu,
            ),
            ev,
        )
    };
    let mut pixels = Vec::with_capacity((WASH * WASH * 4) as usize);

    for y in 0..WASH {
        for x in 0..WASH {
            // broad patches, a finer cloud over them, and the drag of the
            // brush, which runs down the wall and is the only part of this
            // that is not the same in both directions
            let broad = cloud(4, x, y, 0x11) - 0.5;
            let fine = cloud(16, x, y, 0x97) - 0.5;
            let drag = cloud(32, x, y / 8, 0x3D) - 0.5;
            let grain =
                (from(seed.wrapping_mul(0x27D4_EB2D) ^ (y * WASH + x)) % 256) as f32 / 256.0 - 0.5;
            let shift = broad * 11.0 + fine * 6.0 + drag * 3.5 + grain * 2.5;

            for channel in [238.0, 236.0, 231.0] {
                pixels.push((channel + shift).clamp(0.0, 255.0) as u8);
            }

            pixels.push(255);
        }
    }

    TextureData::from_pixels(WASH, WASH, pixels)
}

pub fn mottled(seed: u32, base: [u8; 3], depth: i32) -> TextureData {
    let mut pixels = Vec::with_capacity((MOTTLE * MOTTLE * 4) as usize);

    for n in 0..MOTTLE * MOTTLE {
        let roll = from(n ^ seed.wrapping_mul(0x27D4_EB2D));
        // two rolls at different scales, so it is grain rather than static
        let fine = (roll % 256) as i32 - 128;
        let broad = (from(n / MOTTLE * 31 + n % MOTTLE / 7) % 256) as i32 - 128;
        let shift = (fine * depth / 400) + (broad * depth / 260);

        for channel in base {
            pixels.push((channel as i32 + shift).clamp(0, 255) as u8);
        }
        pixels.push(255);
    }

    TextureData::from_pixels(MOTTLE, MOTTLE, pixels)
}

/// How many texels across a mottled tile is, and how many times it repeats.
pub const MOTTLE: u32 = 128;

/// The seeds the room's two mottled surfaces are made with, so neither is the
/// other's pattern at a different colour.
pub const WALL_SEED: u32 = 0x5EED_0001;
pub const CABINET_SEED: u32 = 0x5EED_0002;

/// The glazed tile a pool is lined with: how big the sheet is, how many tiles
/// across it, and the seed the variation comes from.
///
/// Small tiles and a lot of them. What gives a pool its depth is not the water:
/// it is seeing something of a known size through the water and watching it get
/// smaller. A flat colour on the bottom is a flat colour at any depth.
pub const TILE: u32 = 256;
pub const TILE_COUNT: u32 = 8;
pub const TILE_SEED: u32 = 0x5EED_0008;
const TILE_GROUT: i32 = 150;

pub fn tiled(seed: u32) -> TextureData {
    let mut rng = seed | 1;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };

    // one tone per tile, settled before any pixel is laid, so a tile is one
    // tile the whole way across rather than noise that happens to be square
    let tones: Vec<i32> = (0..TILE_COUNT * TILE_COUNT)
        .map(|_| (next() % 27) as i32 - 13)
        .collect();
    let across = TILE / TILE_COUNT;
    let mut pixels = Vec::with_capacity((TILE * TILE * 4) as usize);

    for y in 0..TILE {
        for x in 0..TILE {
            let (ax, ay) = (x % across, y % across);
            let joint = ax < 2 || ay < 2;
            let tile = (y / across * TILE_COUNT + x / across) as usize;
            let tone = tones[tile.min(tones.len() - 1)];

            // the glaze catches the light at the top of each tile and loses it
            // at the bottom, which is what makes a tile read as glazed rather
            // than as a painted square
            let glaze = 14 - (ay as i32 * 28 / across as i32);
            let shade = if joint {
                TILE_GROUT
            } else {
                (190 + tone + glaze).clamp(0, 255)
            } as u8;

            // a touch green, which is what a bath house tile is
            pixels.extend_from_slice(&[
                (shade as f32 * 0.86) as u8,
                shade,
                (shade as f32 * 0.97) as u8,
                255,
            ]);
        }
    }

    TextureData::from_pixels(TILE, TILE, pixels)
}

#[cfg(test)]
mod tests {
    /// The claim pressed hay makes: shorter stems, and enough more of
    /// them to fill the same ground. Shortening them alone would open the
    /// face up rather than pack it.
    #[test]
    fn a_pressed_bale_is_packed_tighter_than_loose_hay() {
        use super::*;

        let covered = |high: Vec<f32>| high.iter().filter(|it| **it > 0.0).count();
        let loose = covered(straw_field(STRAW_SEED, STEM_LONG, STRAWS).0);
        let bale = covered(straw_field(STRAW_SEED, PRESSED_LONG, PRESSED_STRAWS).0);

        assert!(
            bale > loose,
            "a bale covers {} of its face and loose hay {}",
            bale,
            loose
        );
    }

    use super::*;

    /// How much the shade moves from one texel to the next along a line
    /// through a bake, averaged over a good many lines.
    ///
    /// **Movement rather than band crossings**, which is the second measure
    /// this test had. Counting crossings of a threshold says nothing useful
    /// about a line that never leaves one ring: it has only its own
    /// per-pixel speckle to cross with, so a dead straight stripe came out
    /// as 176 bands, which is the opposite of what it is.
    fn wander(made: &TextureData, down_a_column: bool) -> f32 {
        let level = &made.levels[0];
        let (wide, tall) = (level.width, level.height);
        let (lines, many) = if down_a_column {
            (wide, tall)
        } else {
            (tall, wide)
        };
        let shade = |x: u32, y: u32| level.pixels[((y * wide + x) * 4) as usize] as f32;
        let mut moved = 0.0;
        let mut counted = 0.0;

        for line in (0..lines).step_by(8) {
            for n in 1..many {
                let (was, now) = if down_a_column {
                    (shade(line, n - 1), shade(line, n))
                } else {
                    (shade(n - 1, line), shade(n, line))
                };

                moved += (now - was).abs();
                counted += 1.0;
            }
        }

        moved / counted
    }

    /// Spec 0068: the steading is staved where the village is boarded, and
    /// what tells the two apart is which way the saw went.
    ///
    /// Same size, same seed, only [`Sawn`] different, so what this measures
    /// is the cut and nothing else. A quarter sawn board's rings stand on
    /// end and run its length, so a line down it stays in one ring for a
    /// long way. A flat sawn one is nested arches, so the same line crosses
    /// band after band.
    #[test]
    fn a_quartered_stave_is_stripes_where_a_sawn_board_is_arches() {
        for n in 0..GRAINS {
            let seed = GRAIN_SEED.wrapping_add(n * 7919);
            let stave = riven(seed);
            let board = grained(seed);
            let (down, across) = (wander(&stave, true), wander(&stave, false));
            let (board_down, board_across) = (wander(&board, true), wander(&board, false));

            assert!(
                down * 3.0 < across,
                "a quartered stave moves {:.2} a texel down its length against {:.2} across it, \
                 which is not a stripe running the length of anything",
                down,
                across
            );
            assert!(
                board_down > across * 0.25,
                "a flat sawn board moves {:.2} a texel down its length against the stave's \
                 {:.2}, so the two cuts are not telling themselves apart",
                board_down,
                board_across
            );
        }
    }

    /// And each bake is the way round the wall it goes on needs.
    ///
    /// **The fault this is here for.** A cube's face runs `u` along its own
    /// horizontal and `v` down it, so a board nailed up lying down has its
    /// length on `u` and a stave standing on end has its length on `v`.
    /// Bake either one the other way round and the grain runs across the
    /// timber rather than along it, which is the mistake the village's
    /// horses made standing broadside to the rail they were tied to.
    #[test]
    fn a_board_is_baked_the_way_round_it_is_nailed_up() {
        let lying = siding(SIDING_SEED);
        let standing = riven(RIVEN_SEED);

        assert!(
            lying.levels[0].width > lying.levels[0].height,
            "a weatherboard lies down, so its length is the picture's width"
        );
        assert!(
            standing.levels[0].height > standing.levels[0].width,
            "a stave stands on end, so its length is the picture's height"
        );
    }

    /// The track as it is actually laid, so these read the picture the room
    /// gets rather than one made up for the test.
    fn track() -> (crate::behind::Track, TextureData) {
        let track = crate::behind::track(9.0);
        let picture = worn(track.aisle, track.wall, track.wide, track.fade, track.shape);

        (track, picture)
    }

    /// How worn a texel is, nought to one.
    fn wear(picture: &TextureData, at: glam::Vec2) -> f32 {
        let on = |v: f32| ((v * WORN as f32) as u32).min(WORN - 1);
        let n = ((on(at.y) * WORN + on(at.x)) * 4 + 3) as usize;

        picture.levels[0].pixels[n] as f32 / 255.0
    }

    /// Spec 0020: the curve stays inside the box its two ends make.
    ///
    /// `behind::tests::the_worn_track_fades_out_before_the_edge_of_its_quad`
    /// measures the two ends and says the whole track is clear of the edge of
    /// the picture. This is the half of that claim the ends cannot carry: a
    /// bend that swung wide would put the track out past them and nothing over
    /// there would know.
    #[test]
    fn the_wear_keeps_between_its_two_ends() {
        let (track, _) = track();
        let low = track.aisle.min(track.wall);
        let high = track.aisle.max(track.wall);

        for (at, t) in curve(track.aisle, track.wall) {
            assert!(
                at.x >= low.x - 1e-4
                    && at.x <= high.x + 1e-4
                    && at.y >= low.y - 1e-4
                    && at.y <= high.y + 1e-4,
                "{:.3} of the way down, the track is at {:?} and its ends box {:?} to {:?}",
                t,
                at,
                low,
                high
            );
        }
    }

    /// Spec 0020: the wear is heaviest where the track meets the wall, nothing
    /// where it leaves the aisle, and nothing a stride to either side of it.
    ///
    /// The last of those is the one that matters. A wash that reached a stride
    /// off the lane would be a glow on the floor, and a glow on a floor reads
    /// as a lamp rather than as something feet did.
    #[test]
    fn the_wear_is_heaviest_at_the_wall_and_gone_a_stride_off_it() {
        let (track, picture) = track();
        let (at_wall, at_aisle) = (wear(&picture, track.wall), wear(&picture, track.aisle));

        assert!(
            at_wall > 0.75,
            "the wear at the wall is {:.3} of itself",
            at_wall
        );
        assert!(
            at_aisle < 0.05,
            "the wear where it leaves the aisle is {:.3} of itself",
            at_aisle
        );

        // a stride is 0.75, and across the picture is measured in shares of
        // the quad's own width
        let stride = 0.75 / track.size.x;
        for off in [-stride, stride].iter().copied() {
            let beside = wear(&picture, track.wall + glam::vec2(off, 0.0));

            assert!(
                beside < 0.02,
                "a stride off the lane the wear is {:.3} of itself",
                beside
            );
        }
    }

    /// Spec 0020: no texel of the wear lands where the shader would throw it
    /// away.
    ///
    /// A texture's alpha in this engine is a stencil and not a fade: every
    /// texel under `blitzkit::text::CUTOUT` is discarded before anything is
    /// lit. Written as a plain ramp, the outer third of this lane's fade went
    /// into that gap and was never drawn, so the lane came out narrower than
    /// it was drawn with its edge at whatever contour happened to be 0.35.
    ///
    /// So every texel is either nothing at all or something the shader keeps,
    /// and the fade lives entirely in what it keeps.
    #[test]
    fn no_wear_is_drawn_at_a_strength_the_shader_throws_away() {
        let (_, picture) = track();
        let cut = blitzkit::text::CUTOUT;

        for (n, texel) in picture.levels[0].pixels.chunks(4).enumerate() {
            let alpha = texel[3] as f32 / 255.0;

            assert!(
                alpha == 0.0 || alpha >= cut,
                "texel {} is {:.3} of an alpha, which is under {:.2} and over nothing",
                n,
                alpha,
                cut
            );
        }
    }

    /// Spec 0020: there is no wear at the edge of the picture but the edge the
    /// wall stands on.
    ///
    /// Which is what makes the quad invisible. Wear with a corner on it is a
    /// rug, and the one straight edge this has is at the wall, where the wall
    /// is standing on it.
    #[test]
    fn the_wear_runs_out_before_the_edge_of_its_picture() {
        let (_, picture) = track();

        for step in 0..WORN {
            let on = (step as f32 + 0.5) / WORN as f32;

            for (side, at) in [
                ("the west edge", glam::vec2(0.0, on)),
                ("the east edge", glam::vec2(1.0, on)),
                ("down the room", glam::vec2(on, 0.0)),
            ]
            .iter()
            .copied()
            {
                let found = wear(&picture, at);

                assert_eq!(
                    found, 0.0,
                    "there is {:.3} of wear on {} at {:.3}",
                    found, side, on
                );
            }
        }
    }

    /// Spec 0006: the boards run one way and are the same width all the way.
    #[test]
    fn the_boards_are_planks_and_not_a_grid() {
        let floor = boards(BOARD_SEED);
        let woven = &floor.levels[0].pixels;
        let at = |x: u32, y: u32| woven[((y * BOARDS + x) * 4) as usize];

        assert_eq!((floor.width(), floor.height()), (BOARDS, BOARDS));

        // a plank is a column, so the edge between two of them is a line of
        // constant x and shows up on every row
        let wide = BOARDS / PLANKS;
        for y in 0..BOARDS {
            for plank in 0..PLANKS {
                assert_eq!(
                    at(plank * wide, y) as i32,
                    BOARD_JOINT,
                    "the edge of plank {} breaks at row {}",
                    plank,
                    y
                );
            }
        }

        // and the butt joints are staggered, not laid in a row across the floor
        let joints: Vec<u32> = (0..PLANKS)
            .map(|plank| {
                let x = plank * wide + wide / 2;
                (0..BOARDS)
                    .find(|&y| at(x, y) as i32 == BOARD_JOINT)
                    .expect("a joint in every plank")
            })
            .collect();
        let same = joints.iter().filter(|&&y| y == joints[0]).count();

        assert!(
            same < joints.len(),
            "every plank joints at {}, which is a grid",
            joints[0]
        );
    }

    /// Spec 0006: a long rug has an even border, not a border that stretches.
    ///
    /// Drawn square and scaled onto a quad twice as long as it is wide, the band
    /// round the outside came out twice as thick across the ends as down the
    /// sides. Nothing else in the picture says which way it was stretched, so it
    /// reads as a badly made rug rather than as a bug.
    #[test]
    fn the_rug_keeps_its_border_even() {
        let long = 2.0;
        let rug = rug(long);
        let (wide, tall) = (RUG, (RUG as f32 * long) as u32);

        assert_eq!((rug.width(), rug.height()), (wide, tall));

        let woven = &rug.levels[0].pixels;
        let at = |x: u32, y: u32| {
            let n = ((y * wide + x) * 4) as usize;
            [woven[n], woven[n + 1], woven[n + 2]]
        };
        // in from each edge along the middle of that edge, to the first thread
        // within the pile's own swing, because every knot stands off the shade
        // it is woven in and nothing on this rug is its palette's exact bytes
        let woven_in = |texel: [u8; 3], colour: [u8; 3]| {
            (0..3).all(|n| {
                let off = colour[n] as i32 * (RUG_PILE + RUG_ROW) / 100 + 1;

                (texel[n] as i32 - colour[n] as i32).abs() <= off
            })
        };
        let from_left = (0..wide).find(|&x| woven_in(at(x, tall / 2), RUG_THREAD));
        let from_top = (0..tall).find(|&y| woven_in(at(wide / 2, y), RUG_THREAD));

        assert_eq!(from_left, Some(10), "the border down the side");
        assert_eq!(from_top, Some(10), "the border across the end");
        assert_eq!(from_left, from_top, "the border stretches with the rug");

        // and the far edges the same way in
        assert_eq!(
            (0..wide).find(|&x| woven_in(at(wide - 1 - x, tall / 2), RUG_THREAD)),
            Some(10)
        );
        assert_eq!(
            (0..tall).find(|&y| woven_in(at(wide / 2, tall - 1 - y), RUG_THREAD)),
            Some(10)
        );
    }

    /// Spec 0006: the rug has a pile rather than one flat colour.
    ///
    /// **The fault is a field of identical texels**, which is what it was: a
    /// painted floor rather than a woven one. So the thing asked is that no
    /// patch of the ground is one shade, and that what varies is the shade and
    /// not the hue, because a rug mottled in colour is a stain.
    #[test]
    fn the_rug_has_a_pile_rather_than_one_flat_colour() {
        let long = 2.0;
        let rug = rug(long);
        let wide = RUG;
        let woven = &rug.levels[0].pixels;
        let at = |x: u32, y: u32| {
            let n = ((y * wide + x) * 4) as usize;
            [woven[n], woven[n + 1], woven[n + 2]]
        };

        // a patch of plain ground, well inside the border and off the medallion
        let (from, span) = (RUG / 20, RUG / 10);
        let (mut darkest, mut lightest) = (255u8, 0u8);

        for y in from..from + span {
            for x in from..from + span {
                let texel = at(x, y);

                darkest = darkest.min(texel[0]);
                lightest = lightest.max(texel[0]);

                let hue = |n: usize| texel[n] as f32 / texel[0].max(1) as f32;
                let was = |n: usize| RUG_GROUND[n] as f32 / RUG_GROUND[0] as f32;

                for n in 1..3 {
                    assert!(
                        (hue(n) - was(n)).abs() < 0.12,
                        "a knot at {},{} is {:?}, which is off the ground's own \
                         colour and not just its shade",
                        x,
                        y,
                        texel
                    );
                }
            }
        }

        let spread = (lightest - darkest) as f32 / RUG_GROUND[0] as f32;

        assert!(
            spread > 0.2,
            "the knots in a patch of the rug's ground run from {} to {}, a \
             spread of {:.0}% of its own shade, which is a painted floor \
             rather than a woven one",
            darkest,
            lightest,
            spread * 100.0
        );
    }

    /// How much of a tile is not the ground it is woven on.
    ///
    /// **Within the pile's own swing**, because every tuft stands off the shade
    /// it is woven in and nothing on the floor is the palette's exact bytes any
    /// more. Asked for the exact colour this reads as a floor that is all
    /// pattern and no ground.
    fn thread(carpet: &TextureData) -> f32 {
        let swing = |colour: u8| colour as i32 * (WOVEN_PILE + WOVEN_ROW) / 100 + 1;
        let level = &carpet.levels[0];
        let lit = level
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|texel| {
                (0..3).any(|n| (texel[n] as i32 - GROUND[n] as i32).abs() > swing(GROUND[n]))
            })
            .count();

        lit as f32 / (level.pixels.len() / 4) as f32
    }

    /// Spec 0005: there is a pattern on it, and it is mostly ground.
    ///
    /// A floor of one colour is what this exists to stop. A floor that is all
    /// pattern is the brightest thing in a room that is dim on purpose.
    #[test]
    fn it_has_a_pattern_and_is_still_dark() {
        let carpet = woven();
        let on_it = thread(&carpet);

        assert!(on_it > 0.02, "only {:.3} of it is pattern", on_it);
        assert!(
            on_it < 0.30,
            "{:.3} of it is pattern, which is not a ground",
            on_it
        );
    }

    /// Spec 0005: the arcade's floor is woven rather than painted.
    ///
    /// The same fault the nook's rug had and the same answer, in the room
    /// where it matters more: this floor is the largest single thing in every
    /// view of the arcade. What is asked is that the ground has a spread of
    /// shades in it rather than one, since one is what it was.
    #[test]
    fn the_arcade_floor_has_a_pile() {
        let carpet = woven();
        let level = &carpet.levels[0];
        let swing = |colour: u8| colour as i32 * (WOVEN_PILE + WOVEN_ROW) / 100 + 1;
        let (mut darkest, mut lightest) = (255u8, 0u8);

        for texel in level.pixels.as_chunks::<4>().0 {
            // the ground only: a spread taken over the thrown shapes as well
            // would pass on a floor whose ground was flat
            if (0..3).any(|n| (texel[n] as i32 - GROUND[n] as i32).abs() > swing(GROUND[n])) {
                continue;
            }

            darkest = darkest.min(texel[2]);
            lightest = lightest.max(texel[2]);
        }

        let spread = (lightest - darkest) as f32 / GROUND[2] as f32;

        assert!(
            spread > 0.2,
            "the tufts of the arcade's ground run from {} to {}, a spread of \
             {:.0}% of its own shade, which is a painted floor rather than a \
             woven one",
            darkest,
            lightest,
            spread * 100.0
        );
    }

    /// Spec 0005: and it wraps, so a floor of them has no seams.
    #[test]
    fn it_wraps_rather_than_seaming() {
        for at in [
            -3i32,
            -1,
            0,
            1,
            WOVEN as i32 - 1,
            WOVEN as i32,
            WOVEN as i32 + 5,
        ] {
            let put = wrapped(at);

            assert!(put < WOVEN, "{} landed at {}, off the tile", at, put);
        }

        assert_eq!(wrapped(-1), WOVEN - 1, "one off the left is not the right");
        assert_eq!(
            wrapped(WOVEN as i32),
            0,
            "one off the right is not the left"
        );
    }

    /// Spec 0005: the same tile is woven every time.
    #[test]
    fn it_is_woven_the_same_every_time() {
        assert_eq!(woven().levels[0], woven().levels[0]);
    }

    /// Spec 0005: a mottled surface has grain in it and stays near its base.
    ///
    /// The point is for the eye to find something when it lands on a wall, not
    /// for the wall to become a thing to look at.
    #[test]
    fn a_mottle_is_quiet_but_not_nothing() {
        let base = [60u8, 40, 30];
        let wall = mottled(WALL_SEED, base, 40);
        let level = &wall.levels[0];

        let mut lowest = 255i32;
        let mut highest = 0i32;
        let mut flat = true;
        for texel in level.pixels.as_chunks::<4>().0 {
            lowest = lowest.min(texel[0] as i32);
            highest = highest.max(texel[0] as i32);
            if texel[0] != base[0] {
                flat = false;
            }
        }

        assert!(!flat, "every texel is the base, which is a flat colour");
        assert!(
            highest - lowest > 8,
            "it only varies by {}, which nothing will see",
            highest - lowest
        );
        assert!(
            highest - lowest < 120,
            "it varies by {}, which is a pattern rather than a grain",
            highest - lowest
        );
    }

    /// Spec 0005: and the two mottled surfaces are not the same grain.
    #[test]
    fn the_wall_and_the_cabinet_differ() {
        let base = [60u8, 40, 30];

        assert_ne!(
            mottled(WALL_SEED, base, 40).levels[0],
            mottled(CABINET_SEED, base, 40).levels[0],
            "the cabinets wear the wall's own grain"
        );
    }

    /// Spec 0005: and it is the shape the texture wants.
    #[test]
    fn it_is_square_and_opaque() {
        let carpet = woven();

        assert_eq!(carpet.width(), WOVEN);
        assert_eq!(carpet.height(), WOVEN);
        for texel in carpet.levels[0].pixels.as_chunks::<4>().0 {
            assert_eq!(texel[3], 255, "a texel is not opaque");
        }
    }
}
