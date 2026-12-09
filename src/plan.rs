//! A relief plan of the building, cut from the building. Spec 0115.
//!
//! **On the cellar's south wall**, between the wine racks. It hung in the
//! nook first and Jake took that wall back for pictures: ten metres is a
//! mural's wall and a plan is a diagram, which is most of why it never sat
//! right there. Down here it is the same panelled mahogany, the stretch
//! between the racks is clear because the pool table stands against it, and
//! the two wall lamps are at either end of that stretch rather than over
//! the middle of it, which is the raking light a relief wants.
//!
//! **Nothing here draws a plan. It cuts one.** `Room::solid` is every box a
//! body walks into, which is the building's own account of where its walls
//! are, and a plan is a horizontal cut through walls at about waist height.
//! So each storey is that list kept to what the cut passes through, laid
//! flat and stood on a wall.
//!
//! Drawn by hand it would be a second account of the layout, which is the
//! fault the engine's spec 0107 spent itself deleting one floor up. A wall
//! that moves and a plan that does not is that fault again, and the only
//! thing that would ever notice is a person in the nook comparing a carving
//! against a memory of a room.

use crate::room::Room;
use blitzkit::collision::Aabb;
use glam::{vec3, Vec3};

/// How far above a storey's floor the cut is taken.
///
/// **A plan is cut at a body's waist**, which is what puts a doorway in it
/// as a gap rather than as a line: a door's head is above this and its
/// threshold below, so the cut passes through the opening and finds nothing.
pub const WAIST: f32 = 1.2;

/// How far the relief stands off the wall it is on.
///
/// The panelling's own `PROUD` is 0.02 and the rail twice that. This is less
/// than either, so the plan reads as cut into the wall's face rather than as
/// something hung on it.
pub const RELIEF: f32 = 0.012;

/// The gap between one storey's plan and the next, as a share of a plan's
/// own width.
pub const BETWEEN: f32 = 0.22;

/// Which of the cellar's long walls it is cut into, which way that wall
/// faces, and which way the drawing's east runs along it.
///
/// **Three signs that are one fact, so they are written as one.** Stood in
/// the cellar facing this wall you are facing south, where in the nook you
/// faced north, and both of those decide the same two things: the relief
/// stands out of the face toward the room rather than into the plaster, and
/// a page is read with east to the reader's right. Facing south your right
/// hand points east, so east is the wall's own plus x here where it was the
/// minus x there. Moving the plan flipped both at once, and getting one and
/// not the other is a drawing with its back to you or a mirrored one.
pub const SIDE: f32 = -1.0;
pub const OUT: f32 = 1.0;
pub const EAST: f32 = 1.0;

/// How high the middle of the drawing hangs over the cellar's floor, how
/// much of the wall's own height is left clear at each end of the band, and
/// how much of the clear run is left as margin at either end of it.
///
/// **Hung rather than fitted.** In the nook the band between a dado and a
/// cornice was the whole of what the wall offered and the scale came off
/// the height. Here the wall is clear from the skirting to the cornice,
/// which is two metres, and what binds is the width between the racks. So
/// the band is still everything the wall offers, but centred where a
/// drawing hangs rather than halfway up the plaster: a hand under eye
/// height, which is where a thing you read standing goes.
pub const HANGS: f32 = 1.45;
pub const OFF_THE_TRIM: f32 = 0.06;
pub const CLEAR: f32 = 0.20;

/// The floor each of the three storeys stands on, lowest first.
///
/// **Three and not one, because the building is three.** Each is the floor
/// itself rather than the cut, so `WAIST` is added in one place.
/// **Four since spec 0201.** The baths used to share the cellar's floor and
/// a plan of the cellar's storey showed both. That spec dug its floor 4.6
/// under the cellar's so an Olympic pool would fit under the garden, and a
/// cut at the cellar's waist now passes four metres over the baths' ceiling:
/// the room went off the plan entirely, and `tests::every_room_is_named_once_and_on_itself`
/// said so. It is a storey of its own now because it is one.
pub fn floors() -> [f32; 4] {
    [
        crate::spa::floor(),
        -crate::cellar::DOWN,
        0.0,
        crate::glass::UP,
    ]
}

/// Whether a room of the building belongs in a plan of it.
///
/// **The space behind the hall's end wall does not, and that is a statement
/// about scale.** It is the solar system at true scale: measured 2026-11-17,
/// the ground floor's cut gives 463 boxes and 360 of them are that one room,
/// running 156 metres east and 168 north against a building 35 by 46. A plan
/// cannot hold a corridor and an astronomical unit at one scale. The field
/// goes with it for the same reason, the ground out there not stopping.
pub fn drawn(which: crate::noise::Room) -> bool {
    !matches!(
        which,
        crate::noise::Room::Behind | crate::noise::Room::Field
    )
}

/// One storey's plan, in the building's own coordinates: every wall the cut
/// at `floor + WAIST` passes through.
pub fn cut(room: &Room, floor: f32) -> Vec<Aabb> {
    let at = floor + WAIST;

    room.solid()
        .into_iter()
        .filter(|box_| box_.min.y <= at && box_.max.y >= at)
        .filter(|box_| drawn(crate::noise::room_at(room.reaches, box_.center())))
        .collect()
}

/// The footprint all three storeys share, which is what makes them one
/// scale and what says where the building stops.
///
/// **The two storeys that bound themselves are what bound the third.** The
/// cellar and the floor above are each a handful of rooms and go no further;
/// the ground floor does not stop, because `room_at` calls the long way out
/// to the village and the bridge the hall, and asked without this the plan
/// came out at 1:115 with every wall of it two and a half millimetres wide.
///
/// **The lids are in it for the east side only**, which is measured rather
/// than argued: taking them out moves this footprint from x 10.4 to x -2.7
/// and moves nothing north or south at all. They are the building's own
/// answer to where it ends, which is the answer `Room::outside` builds the
/// skin from, and here they are the half of it the other two do not cover.
pub fn footprint(room: &Room) -> Aabb {
    let mut least = Vec3::splat(f32::MAX);
    let mut most = Vec3::splat(f32::MIN);
    let mut hold = |box_: Aabb| {
        least = least.min(box_.min);
        most = most.max(box_.max);
    };

    for lid in room.lids() {
        hold(lid);
    }

    for floor in [floors()[0], floors()[floors().len() - 1]] {
        for box_ in cut(room, floor) {
            hold(box_);
        }
    }

    Aabb::new(vec3(least.x, 0.0, least.z), vec3(most.x, 0.0, most.z))
}

/// Whether a bar of a storey's cut is inside the building at all.
fn within(whole: &Aabb, box_: &Aabb) -> bool {
    let at = box_.center();

    at.x >= whole.min.x && at.x <= whole.max.x && at.z >= whole.min.z && at.z <= whole.max.z
}

/// How finely the floor is sampled when the rooms are filled in.
///
/// **Fifteen centimetres, which is three millimetres on the wall.** Half a
/// metre was the first go and its stepped edges were the thing you noticed
/// about the drawing. What makes this affordable is not the sampling, which
/// is tens of milliseconds at startup, but the merging under it: a row of
/// cells becomes one bar and a bar the same width as the one before it is
/// joined to it, so a hall is a handful of boxes however fine the grid.
///
/// A plan drawn as
/// the walls alone reads as scratches: Jake, looking at the first build, it
/// reads abstract, like ancient cave wall art, hard to tell it has anything
/// to do with the building. What a plan is read by is the shape of its
/// rooms, so the rooms are filled and the walls are what is left between
/// them.
pub const GRID: f32 = 0.15;

/// The open floor of one storey, as runs of cells that are not inside
/// anything solid.
///
/// **Asked of the colliders, like everything else here.** A cell is floor
/// if a body standing on it would be standing in air, which is the same
/// question `walk` asks and is the building's own account of its rooms.
pub fn filled(room: &Room, floor: f32) -> Vec<Aabb> {
    let whole = footprint(room);
    let at = floor + WAIST;
    let solid: Vec<Aabb> = room
        .solid()
        .into_iter()
        .filter(|box_| box_.min.y <= at && box_.max.y >= at)
        .collect();
    // **And what counts as a room is what has something over it.** The
    // first fill asked only whether a cell was clear of the colliders,
    // which is true of the whole county: outside the building there is
    // nothing in the way either, so all three storeys came out as solid
    // rectangles with a scratch of detail in them. A plan is of the inside.
    //
    // The garden has nothing over it and so is a hole in the fill, which is
    // what a plan does with a courtyard.
    let over: Vec<Aabb> = room
        .solid()
        .into_iter()
        .chain(room.lids())
        .filter(|box_| box_.min.y > at)
        .collect();
    // **And something under it to stand on.** A roof over your head is not
    // enough: below the hall's floor there is no collider at all, so the
    // cellar filled the whole footprint and was drawn 45 metres across
    // where the cellar is 22. What tells a room from earth is the slab it
    // stands on, which is a box whose top is this storey's floor.
    let under: Vec<Aabb> = room
        .solid()
        .into_iter()
        .chain(room.lids())
        .filter(|box_| (box_.max.y - floor).abs() < 0.05)
        .collect();
    let mut out = Vec::new();
    let mut z = whole.min.z;

    while z < whole.max.z {
        let mut run: Option<f32> = None;
        let mut x = whole.min.x;

        while x < whole.max.x {
            let here = vec3(x + GRID * 0.5, at, z + GRID * 0.5);
            let covers = |box_: &Aabb| {
                box_.min.x <= here.x
                    && box_.max.x >= here.x
                    && box_.min.z <= here.z
                    && box_.max.z >= here.z
            };
            let open = !solid.iter().any(covers)
                && over.iter().any(covers)
                && under.iter().any(covers)
                && drawn(crate::noise::room_at(room.reaches, here));

            match (open, run) {
                (true, None) => run = Some(x),
                (false, Some(from)) => {
                    out.push(Aabb::new(vec3(from, 0.0, z), vec3(x, 0.0, z + GRID)));
                    run = None;
                }
                _ => (),
            }

            x += GRID;
        }

        if let Some(from) = run {
            out.push(Aabb::new(
                vec3(from, 0.0, z),
                vec3(whole.max.x, 0.0, z + GRID),
            ));
        }

        z += GRID;
    }

    merged(out)
}

/// Runs joined to the run before them where the two are the same width,
/// which is what keeps a fine grid from costing a box a cell.
///
/// **A room's own shape does the work.** A straight wall gives the same run
/// row after row, so a hall forty rows deep is one box rather than forty,
/// and what is left a box a row is the stepped edge of something round.
fn merged(runs: Vec<Aabb>) -> Vec<Aabb> {
    let mut out: Vec<Aabb> = Vec::new();

    for run in runs {
        let joined = out.iter_mut().find(|held| {
            (held.min.x - run.min.x).abs() < 1e-4
                && (held.max.x - run.max.x).abs() < 1e-4
                && (held.max.z - run.min.z).abs() < 1e-4
        });

        match joined {
            Some(held) => held.max.z = run.max.z,
            None => out.push(run),
        }
    }

    out
}

/// The clear stretch of that wall: the panelling between the wine racks.
///
/// **Asked of the racks rather than measured.** They are skipped where the
/// pool table stands, which is what leaves the stretch clear in the first
/// place, so the gap is theirs to report. Written down instead, moving the
/// table would move the racks and leave the plan half behind a rack.
pub fn clear_run(reaches: f32) -> (f32, f32) {
    let mut edges: Vec<f32> = crate::cellar::racks(reaches)
        .into_iter()
        .filter(|(_, side)| *side == SIDE)
        .map(|(at, _)| at.x)
        .collect();

    edges.sort_by(|a, b| a.partial_cmp(b).expect("a rack somewhere"));

    let half = crate::cellar::RACK.z * 0.5;
    let mut run = (0.0, 0.0);

    for pair in edges.windows(2) {
        let (west, east) = (pair[0] + half, pair[1] - half);

        if east - west > run.1 - run.0 {
            run = (west, east);
        }
    }

    run
}

/// The face the plan is cut into: the panelling's, not the wall's.
///
/// **The boards stand five centimetres off the structural wall**, which is
/// a lot more than the relief does, so a plan laid on the wall is a plan
/// inside the panelling. Cut once, it was there: faint lines showing
/// through the timber and nothing else. What a thing hung on a panelled
/// wall is hung on is the panelling.
pub fn face(reaches: f32) -> f32 {
    crate::cellar::long_wall(reaches, SIDE) + OUT * crate::cellar::BOARD_OUT
}

/// The band of that wall the relief is allowed, as a box with no thickness.
pub fn board(reaches: f32) -> Aabb {
    let face = face(reaches);
    let (west, east) = clear_run(reaches);
    let floor = -crate::cellar::DOWN;
    let low = floor + crate::cellar::SKIRTING + OFF_THE_TRIM;
    let high = floor + crate::cellar::TALL - crate::cellar::CORNICE - OFF_THE_TRIM;
    // centred on where it hangs, which is nearer the skirting than the
    // cornice, so the half that reaches the cornice first is the one that
    // sets how tall the band can be
    let half = (floor + HANGS - low).min(high - (floor + HANGS));

    Aabb::new(
        vec3(west + CLEAR, floor + HANGS - half, face),
        vec3(east - CLEAR, floor + HANGS + half, face),
    )
}

/// How big one storey's plan is on that board, and where the first one
/// starts.
///
/// **Scaled to the height and then checked against the width**, because the
/// band between a dado and a cornice is the tighter of the two: the
/// building is 46 metres north to south and the band is about one and a
/// half, where the wall is ten across.
fn laid_out(room: &Room, reaches: f32) -> (f32, f32, Vec3) {
    let board = board(reaches);
    let whole = footprint(room);
    let (across, along) = (whole.max.x - whole.min.x, whole.max.z - whole.min.z);
    let band = board.max.y - board.min.y;
    let wide = board.max.x - board.min.x;
    // as many plans as there are storeys, and a gap between each pair.
    //
    // **Counted and not written as three.** It was three and two until spec
    // 0201 dug the baths into a storey of its own, and a fourth sheet laid
    // out for three runs off the end of the board, which is what
    // `tests::it_fits_the_wall_it_is_on` said.
    let sheets = floors().len() as f32;
    let room_for_one = wide / (sheets + BETWEEN * (sheets - 1.0));
    let scale = (band / along).min(room_for_one / across);
    // **Lowest storey leftmost as it is read**, which is whichever way round
    // `EAST` says: the sheets run the way the page does, so the stride and
    // the bars inside each plan turn together and there is one fact to get
    // wrong rather than two.
    let step = EAST * across * scale * (1.0 + BETWEEN);
    let first = board.center().x - step * (sheets - 1.0) * 0.5;

    (scale, step, vec3(first, board.center().y, board.min.z))
}

/// What a place in the building is called, in the building's own words.
///
/// **Taken off the specs rather than written.** Every one of these is what
/// xanadu calls that room and has called it for as long as it has had
/// one: the nook 216 times, the cellar 82, the gallery 68, the baths 66,
/// the imaginarium 61, the hall 43, and that is the form they take here,
/// article and all. The sign over the aisle says NOOK and these do not
/// follow it: a sign shouts across a room and a plan is read at arm's
/// length. Jake chose the prose form, asked.
///
/// **`room_at` cannot tell the glass room from the nook**, having no
/// variant for either, so the floor above is named by where the glass room
/// stands.
///
/// **And the floor above is the glass room and nothing else, 2026-11-29.**
/// It said the imaginarium for anything outside `glass::inside`, which was
/// true until spec 0063 took that room out of the building on 2026-11-10.
/// What was left of it is the quarter metre the open floor runs past the
/// glass room's own rectangle: two square metres in fourteen crumbs, and a
/// name as long as the room is wide drawn across the one storey it was no
/// longer on. A plan cut from the building cannot name a room the building
/// does not have.
pub fn called(reaches: f32, storey: usize, at: Vec3) -> Option<&'static str> {
    use crate::noise::Room as Which;

    if storey == floors().len() - 1 {
        return Some("the glass room");
    }

    match crate::noise::room_at(reaches, vec3(at.x, floors()[storey] + WAIST, at.z)) {
        Which::Hall => Some("the hall"),
        Which::Nook => Some("the nook"),
        Which::Gallery => Some("the gallery"),
        Which::Cellar => Some("the cellar"),
        Which::Baths => Some("the baths"),
        _ => None,
    }
}

/// The tallest a label is on the wall, and how wide a letter is for its
/// height.
///
/// **A drawing's lettering, which is read by leaning in.** The plans are two
/// metres across for a building forty-six wide, so anything a room's own
/// width could carry would be a word taller than the room it names.
///
/// Three fifths, which is the one number the width of a word is worked out
/// from. It was in the game's own draw code and the label's size was worked
/// out there too, so a plan that knew where a name went did not know how
/// big it was, and the two could not be held against each other.
pub const LETTERS: f32 = 0.042;
pub const NARROW: f32 = 0.62;

/// A room's name, where it is drawn, and how big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Label {
    pub name: &'static str,
    pub at: Vec3,
    pub wide: f32,
    pub tall: f32,
}

/// Where each room's name goes and how big it is drawn: on the room, and
/// no wider than the room.
///
/// **The largest piece and not the middle of the whole.** A weighted middle
/// is outside its own room whenever that room is an L or has a hole in it,
/// and the baths have both: the pool is a hole and the middle of the baths
/// landed in the water, which on the wall is bare plaster.
///
/// **Sized to the room, 2026-11-29.** Every name but the baths' was drawn
/// wider than the room it named, so it ran off its own room onto the sheet
/// and the last letters of it were a dark word on a dark ground. A plan's
/// lettering is sized to what it labels, so a name takes the room's own
/// width when that is smaller than [`LETTERS`]: the glass room is fourteen
/// letters across a room a fifth of the sheet wide and comes out at
/// 24 millimetres, which is a word you lean in for rather than a word that
/// crosses two rooms.
///
/// **And slid to lie inside the room rather than centred on a piece of
/// it.** The anchor is still the largest piece, which is what keeps it off
/// the wall and out of the pool. A word as wide as the room has one place
/// to be and the slide puts it there.
pub fn labels(room: &Room, reaches: f32) -> Vec<Label> {
    let mut held: Vec<(&'static str, Vec<Aabb>)> = Vec::new();

    for (n, floor) in floors().iter().copied().enumerate() {
        for bar in filled(room, floor) {
            let Some(name) = called(reaches, n, bar.center()) else {
                continue;
            };
            let drawn = Aabb::new(
                onto(room, reaches, n, bar.min).min(onto(room, reaches, n, bar.max)),
                onto(room, reaches, n, bar.min).max(onto(room, reaches, n, bar.max)),
            );

            match held.iter_mut().find(|(said, _)| *said == name) {
                Some((_, pieces)) => pieces.push(drawn),
                None => held.push((name, vec![drawn])),
            }
        }
    }

    held.into_iter()
        .map(|(name, pieces)| fitted(name, &pieces))
        .collect()
}

/// The widest band of a room a name fits in, and the name written across
/// it.
///
/// **A room is a stack of rows and not one rectangle.** `filled` joins a
/// row to the one before it when the two are the same width, which a room
/// with a straight edge is and a room with pillars down it is not: the
/// glass room came back as fifty six single rows, so the biggest piece of
/// it was one row deep and a name sized to that was half the height of
/// every other name on the wall. What a word wants is not a piece but a
/// band across the room deep enough to hold it.
///
/// **Unbroken, because the baths have a pool in them.** A line straight
/// across the widest part of the baths runs over the water, which on the
/// wall is bare plaster, so the runs are merged where they touch and the
/// longest of them is the one the name goes on.
///
/// **And deep, because asked on one line the baths read along a band one
/// row deep that reaches the edge of the sheet**, and a word drawn at its
/// own height across a row a sixth as tall hangs off the drawing either
/// side of it. The band is asked at [`LETTERS`] whatever the name comes
/// out at, which is the tallest it could be and so is never a band the
/// word would spill out of.
///
/// Where two bands are as wide, the one nearer the middle of the room,
/// since a name on the last row of a room sits on the edge of the sheet.
fn fitted(name: &'static str, pieces: &[Aabb]) -> Label {
    let letters = name.chars().count() as f32;
    let middle = pieces
        .iter()
        .fold(f32::MAX, |low, one| low.min(one.min.y))
        .midpoint(
            pieces
                .iter()
                .fold(f32::MIN, |high, one| high.max(one.max.y)),
        );
    let mut best: Option<(f32, f32, Label)> = None;

    for row in pieces.iter().map(|one| one.center().y) {
        let tall = biggest_at(pieces, row, letters);
        let (from, to) = widest_over(pieces, row, tall);
        let one = Label {
            name,
            at: vec3(from.midpoint(to), row, pieces[0].min.z),
            wide: tall * NARROW * letters,
            tall,
        };
        let near = (row - middle).abs();

        if best.is_none_or(|(most, away, _)| tall > most || (tall == most && near < away)) {
            best = Some((tall, near, one));
        }
    }

    best.expect("a room with no pieces is not a room").2
}

/// The biggest a name goes on one line across a room.
///
/// **A word's band is its own height and not [`LETTERS`].** A deeper band
/// is a narrower run, since more of the room's rows have to agree, so a
/// name asked over the tallest band it could want comes out smaller than
/// it needs to be and then sits in a band far deeper than itself. The
/// glass room came out at fifteen millimetres that way against the
/// twenty three it has room for.
///
/// So what is wanted is the largest height whose own band still carries
/// the word, and the run narrows as the band deepens, which makes that one
/// crossing and a dozen halvings enough to find it.
fn biggest_at(pieces: &[Aabb], row: f32, letters: f32) -> f32 {
    let carries = |tall: f32| {
        let (from, to) = widest_over(pieces, row, tall);

        (to - from) / (NARROW * letters) >= tall
    };

    if carries(LETTERS) {
        return LETTERS;
    }

    let (mut low, mut high) = (0.0f32, LETTERS);

    for _ in 0..12 {
        let middle = low.midpoint(high);

        if carries(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }

    low
}

/// The longest span of a room that is room all the way down a band this
/// deep about a line.
///
/// **Asked at every line where the answer can change, and not at three of
/// them.** The first go sampled the band's two edges and its middle, which
/// is wrong wherever the room's edge is ragged: the glass room has a pillar
/// every few rows down each side, and a band whose three lines all happen
/// to fall on pillars reads as wider than the room is, so the last letter
/// of its name sat out on the sheet. A union of rectangles only changes
/// where one of them starts or stops, so the lines to ask on are those, and
/// between two of them the answer holds.
fn widest_over(pieces: &[Aabb], row: f32, deep: f32) -> (f32, f32) {
    let half = deep * 0.5;
    let (low, high) = (row - half, row + half);
    let mut cuts: Vec<f32> = pieces
        .iter()
        .flat_map(|one| [one.min.y, one.max.y])
        .filter(|edge| *edge > low && *edge < high)
        .chain([low, high])
        .collect();

    cuts.sort_by(f32::total_cmp);

    let mut common: Option<Vec<(f32, f32)>> = None;

    for pair in cuts.windows(2) {
        let here = spans_at(pieces, pair[0].midpoint(pair[1]));

        common = Some(match common {
            Some(was) => shared(&was, &here),
            None => here,
        });
    }

    common
        .unwrap_or_default()
        .into_iter()
        .fold((0.0, 0.0), |best, one| {
            if one.1 - one.0 > best.1 - best.0 {
                one
            } else {
                best
            }
        })
}

/// Where a line across the room is room, as runs with the gaps left out.
fn spans_at(pieces: &[Aabb], line: f32) -> Vec<(f32, f32)> {
    let mut spans: Vec<(f32, f32)> = pieces
        .iter()
        .filter(|one| one.min.y <= line && one.max.y >= line)
        .map(|one| (one.min.x, one.max.x))
        .collect();

    spans.sort_by(|one, other| one.0.total_cmp(&other.0));

    let mut out: Vec<(f32, f32)> = Vec::new();

    for (from, to) in spans {
        match out.last_mut() {
            Some((_, reached)) if from <= *reached + f32::EPSILON => *reached = reached.max(to),
            _ => out.push((from, to)),
        }
    }

    out
}

/// What two such readings have in common.
fn shared(one: &[(f32, f32)], other: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::new();

    for (from, to) in one {
        for (theirs, their_to) in other {
            let (from, to) = (from.max(*theirs), to.min(*their_to));

            if to > from {
                out.push((from, to));
            }
        }
    }

    out
}

/// Which storey a height belongs to: the lowest floor at or under it.
pub fn storey_at(y: f32) -> usize {
    floors()
        .iter()
        .rposition(|floor| y >= *floor - 0.6)
        .unwrap_or(0)
}

/// Where a place in the building lands on the wall.
///
/// **One mapping, used by the drawing and by whatever reads it.** The plan
/// and the mark that says where you are standing have to agree about where
/// a metre goes, and the way to be sure of that is for there to be one
/// answer rather than two.
pub fn onto(room: &Room, reaches: f32, storey: usize, at: Vec3) -> Vec3 {
    let (scale, step, first) = laid_out(room, reaches);
    let middle = footprint(room).center();

    vec3(
        first.x + step * storey as f32 + EAST * (at.x - middle.x) * scale,
        first.y + (at.z - middle.z) * scale,
        first.z,
    )
}

/// How big the mark that says where you are standing is, on the wall, how
/// big its nose is beside it, and how far round the nose is turned.
///
/// **A fifth of a room and not half of one.** This was 0.055, which is a
/// half extent, so the dot was 0.11 across against a cellar drawn 0.217
/// wide: standing in a room, the mark covered half of it. It was sized
/// against the first build, where the storeys floated at their own sizes
/// and the question was whether you could find it at all, and spec 0115's
/// sheets made the rooms smaller than it. Jake, 2026-11-29, asking what
/// the thing on the plan was: a mark you have to ask about is a mark that
/// is not answering.
///
/// A sixth of the area it had, and the nose set so that it touches rather
/// than floating a third of a dot's width off it, which is what made the
/// two read as two things and not as one arrow.
///
/// **And the nose is turned a quarter, which is the whole of why it
/// points.** Two squares say nothing about direction. A square turned
/// forty five degrees has a corner leading, so turned to the way you are
/// facing it is an arrowhead, and the plan already had the heading in
/// hand.
pub const MARK: f32 = 0.022;
pub const NOSE: f32 = 0.62;

/// That mark: where you are, and which way you are facing.
///
/// **Two boxes and not one.** Jake, looking at the plan: how do I know
/// where I am or what I am looking at. A dot answers the first and a nose
/// out in front of it answers the second, and a plan with neither is a
/// drawing of a building you have no way into.
pub struct Mark {
    pub at: Vec3,
    pub turn: glam::Quat,
    pub size: Vec3,
}

pub fn here(room: &Room, reaches: f32, at: Vec3, facing: Vec3) -> Vec<Mark> {
    let storey = storey_at(at.y);
    let on = onto(room, reaches, storey, at);
    let way = glam::vec2(facing.x, facing.z);
    let way = if way.length_squared() > 1e-6 {
        way.normalize()
    } else {
        glam::vec2(0.0, 1.0)
    };
    // the mapping turns x round and leaves z alone, so the heading does too
    let way = glam::vec2(-way.x, way.y);
    // far enough out that the two touch at their nearest corners, the nose
    // standing on one of its own
    let out = MARK + MARK * NOSE * std::f32::consts::SQRT_2;
    let deep = vec3(0.0, 0.0, OUT * RELIEF * 2.0);
    let square = |middle: Vec3, half: f32, turn: glam::Quat| Mark {
        at: middle + deep * 0.5,
        turn,
        size: vec3(half * 2.0, half * 2.0, deep.z.abs()),
    };

    vec![
        square(on, MARK, glam::Quat::IDENTITY),
        square(
            vec3(on.x + way.x * out, on.y + way.y * out, on.z),
            MARK * NOSE,
            // a corner leading rather than a face, which is the quarter
            // turn, and that corner put on the way you are facing
            glam::Quat::from_rotation_z(way.y.atan2(way.x) - std::f32::consts::FRAC_PI_4),
        ),
    ]
}

/// How deep the sheet a storey is drawn on stands off the wall, as a share
/// of the relief.
///
/// **Under one, so the rooms stand proud of their own sheet** and nothing
/// of the sheet is in a plane with anything: its face is nearer the wall
/// than theirs, and wherever a room stands the sheet is buried inside it.
pub const SHEET: f32 = 0.45;

/// The sheet each storey is drawn on: the whole building's footprint at the
/// plan's own scale, whatever that storey happens to fill of it.
///
/// **The same rectangle three times, which is the whole of it.** Jake,
/// looking at the wall: the map doesn't quite land and it's hard to read.
/// Every storey was cut at one scale and then left floating wherever its
/// own rooms sat, so the upper floor hung high and small, the cellar low
/// and small, and the ground floor filled the middle: three pale shapes at
/// three heights with bare panelling between them and nothing saying they
/// were of one building. A sheet apiece puts them on one line and keeps
/// each storey in its own true place inside it, which is also the thing a
/// reader learns from it, that the floor above covers a corner of what is
/// under it.
///
/// And it gives the drawing a ground. A cut plan is pale stone, the wall
/// behind it is lit timber of much the same brightness, and a shape only
/// reads where its edge does.
pub fn sheet(room: &Room, reaches: f32) -> Vec<Aabb> {
    let whole = footprint(room);

    (0..floors().len())
        .map(|storey| {
            let one = onto(room, reaches, storey, whole.min);
            let two = onto(room, reaches, storey, whole.max);

            Aabb::new(
                vec3(
                    one.x.min(two.x),
                    one.y.min(two.y),
                    one.z.min(one.z + OUT * RELIEF * SHEET),
                ),
                vec3(
                    one.x.max(two.x),
                    one.y.max(two.y),
                    one.z.max(one.z + OUT * RELIEF * SHEET),
                ),
            )
        })
        .collect()
}

/// How wide the lip round a sheet is, and how far off the wall it stands as
/// a share of the relief.
///
/// **A sheet with no lip is a hole in the panelling.** Three grey
/// rectangles cut into a timber wall read as three rectangles; what says
/// a drawing is hung there is a rim catching the light off the lamps either
/// side of it.
///
/// It lies on the sheet's own border rather than outside it, because the
/// band between the dado and the cornice is what set the scale and there is
/// no room over the top of it. A centimetre is about the building's own
/// outer wall at this scale, so what it covers is the wall it is standing
/// for.
pub const LIP: f32 = 0.011;
pub const LIP_OUT: f32 = 1.5;

/// That lip: four bars round each sheet.
pub fn lips(room: &Room, reaches: f32) -> Vec<Aabb> {
    sheet(room, reaches)
        .into_iter()
        .flat_map(|sheet| {
            let (low, high) = (sheet.min, sheet.max);
            // the face it is cut into, whichever end of the sheet's own
            // depth that is, and the lip standing out of it
            let face = if OUT > 0.0 { low.z } else { high.z };
            let front = face + OUT * RELIEF * LIP_OUT;
            let bar = |a: Vec3, b: Vec3| {
                Aabb::new(
                    vec3(a.x, a.y, face.min(front)),
                    vec3(b.x, b.y, face.max(front)),
                )
            };

            [
                bar(low, vec3(high.x, low.y + LIP, 0.0)),
                bar(vec3(low.x, high.y - LIP, 0.0), high),
                bar(low, vec3(low.x + LIP, high.y, 0.0)),
                bar(vec3(high.x - LIP, low.y, 0.0), high),
            ]
        })
        .collect()
}

/// The whole relief, as boxes in the world, with the storey each came from.
///
/// **The rooms are raised and the walls are the grooves between them.** The
/// first build raised the walls instead, which is a plan drawn as its own
/// strokes, and Jake read it off the wall as ancient cave art with nothing
/// of the building in it. What a person reads a plan by is the shape of a
/// room, so the room is the thing with a surface and a wall is where the
/// surface stops.
///
/// **Built once and kept**, because this walks every collider in the
/// building against a grid: 463 runs in five milliseconds, which is nothing
/// at startup and sixty times a second of nothing worth having.
///
/// **North is up and east is to the right**, which is how a drawing is read
/// rather than how the room lies behind it: stood in the nook facing this
/// wall, east is on your left. A plan is a page, not a window.
pub fn relief(room: &Room, reaches: f32) -> Vec<(Aabb, usize)> {
    let whole = footprint(room);
    let mut out = Vec::new();

    for (n, floor) in floors().iter().copied().enumerate() {
        for box_ in filled(room, floor)
            .into_iter()
            .filter(|box_| within(&whole, box_))
        {
            // **Cut off at the edge of the sheet.** `within` asks about a
            // box's middle, so a wall that starts inside the building and
            // runs out of it is kept and its far end was drawn past the
            // board: the first build put a bar a centimetre over the
            // cornice. A drawing stops where the paper does.
            let box_ = Aabb::new(
                vec3(
                    box_.min.x.max(whole.min.x),
                    box_.min.y,
                    box_.min.z.max(whole.min.z),
                ),
                vec3(
                    box_.max.x.min(whole.max.x),
                    box_.max.y,
                    box_.max.z.min(whole.max.z),
                ),
            );

            // **East to the viewer's right, which is the wall's own minus
            // x.** Stood in the nook facing this wall you are facing north,
            // and facing north your right hand points west. A plan is read
            // as a page, north up and east right, so the building's x runs
            // backwards along the wall and the two together are the plan
            // the right way round in the frame of whoever is reading it.
            //
            // **And it stands proud of the face, not into it.** The wall's
            // inner face is the board's z and the room is on the near side
            // of that, which is the smaller z: the first build put the
            // relief inside the plaster, where it was drawn and invisible.
            let one = onto(room, reaches, n, box_.min);
            let two = onto(room, reaches, n, box_.max);
            let low = vec3(
                one.x.min(two.x),
                one.y.min(two.y),
                one.z.min(one.z + OUT * RELIEF),
            );
            let high = vec3(
                one.x.max(two.x),
                one.y.max(two.y),
                one.z.max(one.z + OUT * RELIEF),
            );

            out.push((Aabb::new(low, high), n));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn building() -> Room {
        Room::of(crate::games())
    }

    /// Spec 0115: each storey's plan holds a bar for every wall the cut
    /// passes through, and none for a wall it does not.
    #[test]
    fn each_storey_cuts_its_own_walls() {
        let room = building();
        let whole = footprint(&room);

        for floor in floors() {
            let bars = cut(&room, floor);
            let at = floor + WAIST;

            assert!(
                !bars.is_empty(),
                "the storey at {:.1} cuts nothing at all",
                floor
            );

            for bar in bars.iter() {
                assert!(
                    bar.min.y <= at && bar.max.y >= at,
                    "a bar from {:.2} to {:.2} is not on the cut at {:.2}",
                    bar.min.y,
                    bar.max.y,
                    at
                );
            }

            // **And no floor is in it**, which is the thing a cut at waist
            // height is for: the slab a storey stands on lies under the cut
            // and a plan that held them would be a plan of three solid
            // rectangles. Asked of the footprint rather than of a bar's
            // height, because a bar thirty centimetres tall is a rail or a
            // shelf and the spec says in as many words that those are in
            // it.
            for bar in bars.iter() {
                let covers = (bar.max.x - bar.min.x) > (whole.max.x - whole.min.x) * 0.9
                    && (bar.max.z - bar.min.z) > (whole.max.z - whole.min.z) * 0.9;

                assert!(!covers, "a slab the size of the building is in the cut");
            }
        }
    }

    /// Spec 0115: the three are one scale, so a room above a room is above
    /// it on the wall.
    ///
    /// **Measured off the building rather than off the drawing.** Two walls
    /// a known distance apart in the world have to be that distance times
    /// one number apart on the wall, whichever storey each is on.
    #[test]
    fn the_three_are_one_scale() {
        let room = building();
        let bars = relief(&room, room.reaches);
        let mut widest = vec![0.0f32; floors().len()];

        for (bar, storey) in bars.iter() {
            widest[*storey] = widest[*storey].max(bar.max.x - bar.min.x);
        }

        // the same wall drawn on two storeys would be the same width, and
        // what this can hold without naming a wall is that no storey is
        // drawn at a scale of its own: the whole building is 45.9 across and
        // a storey drawn to its own width would put the cellar, 22.6 across,
        // at twice the scale of the ground floor
        // **Measured off what is drawn, which is the fill.** This asked the
        // cut for the denominator while the relief was the walls, and went
        // on asking it when the rooms were filled instead: the two then
        // disagreed about a storey's width and the test failed over a thing
        // that had not changed.
        let one = filled(&room, floors()[0]);
        let two = filled(&room, floors()[1]);
        let across = |of: &[Aabb]| {
            let (mut least, mut most) = (f32::MAX, f32::MIN);

            for box_ in of {
                least = least.min(box_.min.x);
                most = most.max(box_.max.x);
            }

            most - least
        };
        let drawn_across = |storey: usize| {
            let (mut least, mut most) = (f32::MAX, f32::MIN);

            for (bar, which) in bars.iter() {
                if *which == storey {
                    least = least.min(bar.min.x);
                    most = most.max(bar.max.x);
                }
            }

            most - least
        };
        let first = drawn_across(0) / across(&one);
        let second = drawn_across(1) / across(&two);

        assert!(
            (first - second).abs() < 1e-3,
            "the cellar is drawn at {:.4} to the metre and the ground floor at {:.4}",
            first,
            second
        );
    }

    /// Spec 0115: the whole relief fits between the rail and the cornice and
    /// inside the wall's width, with nothing of it through the wall.
    #[test]
    fn it_fits_the_wall_it_is_on() {
        let room = building();
        let board = board(room.reaches);
        let face = face(room.reaches);
        let floor = -crate::cellar::DOWN;

        assert!(
            board.min.y > floor + crate::cellar::SKIRTING
                && board.max.y < floor + crate::cellar::TALL - crate::cellar::CORNICE,
            "the board runs {:.2} to {:.2}, which is into the skirting or the cornice",
            board.min.y,
            board.max.y
        );

        // and clear of the racks either side of it, which is the whole of
        // why this stretch of wall is free
        for (at, side) in crate::cellar::racks(room.reaches) {
            if side != SIDE {
                continue;
            }

            let half = crate::cellar::RACK.z * 0.5;

            assert!(
                at.x + half <= board.min.x + 1e-4 || at.x - half >= board.max.x - 1e-4,
                "a rack runs {:.2}..{:.2} and the board is {:.2}..{:.2}",
                at.x - half,
                at.x + half,
                board.min.x,
                board.max.x
            );
        }

        for (bar, _) in relief(&room, room.reaches) {
            assert!(
                bar.min.x >= board.min.x - 1e-3 && bar.max.x <= board.max.x + 1e-3,
                "a bar runs {:.2}..{:.2} and the board is {:.2}..{:.2}",
                bar.min.x,
                bar.max.x,
                board.min.x,
                board.max.x
            );
            assert!(
                bar.min.y >= board.min.y - 1e-3 && bar.max.y <= board.max.y + 1e-3,
                "a bar runs {:.2}..{:.2} up and the board is {:.2}..{:.2}",
                bar.min.y,
                bar.max.y,
                board.min.y,
                board.max.y
            );
            // **On the room's side of the plaster.** The first build put the
            // relief from the face northwards, which is inside the wall, and
            // it was drawn every frame where nobody could see it.
            let (back, front) = if OUT > 0.0 {
                (bar.min.z, bar.max.z)
            } else {
                (bar.max.z, bar.min.z)
            };

            assert!(
                (back - face).abs() < 1e-4 && (front - face).abs() <= RELIEF + 1e-4,
                "a bar at z {:.3}..{:.3} is not standing on the face at {:.3}",
                bar.min.z,
                bar.max.z,
                face
            );
        }
    }

    /// Spec 0115: each storey is drawn on a sheet of its own, and the three
    /// sheets are one rectangle three times.
    ///
    /// **What this holds is that they are the same.** Cut at one scale and
    /// then left to float wherever its own rooms sat, each storey hung at
    /// its own height and its own size and the wall read as three unrelated
    /// shapes. Three equal sheets in a row put every storey in its true
    /// place inside the building's own footprint, which is the thing a
    /// reader learns from a set of plans.
    #[test]
    fn each_storey_is_drawn_on_a_sheet_the_size_of_the_building() {
        let room = building();
        let board = board(room.reaches);
        let sheets = sheet(&room, room.reaches);
        let face = face(room.reaches);
        let front = |box_: &Aabb| if OUT > 0.0 { box_.max.z } else { box_.min.z };

        assert_eq!(sheets.len(), floors().len());

        for (n, sheet) in sheets.iter().enumerate() {
            assert!(
                (sheet.size().x - sheets[0].size().x).abs() < 1e-4
                    && (sheet.size().y - sheets[0].size().y).abs() < 1e-4,
                "sheet {} is {:?} and the first is {:?}",
                n,
                sheet.size(),
                sheets[0].size()
            );
            assert!(
                sheet.min.x >= board.min.x - 1e-3
                    && sheet.max.x <= board.max.x + 1e-3
                    && sheet.min.y >= board.min.y - 1e-3
                    && sheet.max.y <= board.max.y + 1e-3,
                "sheet {} runs {:?}..{:?} and the board is {:?}..{:?}",
                n,
                sheet.min,
                sheet.max,
                board.min,
                board.max
            );

            for other in sheets.iter().skip(n + 1) {
                assert!(
                    sheet.max.x <= other.min.x + 1e-4 || other.max.x <= sheet.min.x + 1e-4,
                    "two sheets overlap"
                );
            }
        }

        // **Behind the rooms and in a plane with nothing.** The sheet's own
        // face has to stand nearer the wall than anything drawn on it, or
        // the two fight where they are flush, which this building has paid
        // for seven times under other names.
        for (bar, n) in relief(&room, room.reaches) {
            let sheet = &sheets[n];

            assert!(
                bar.min.x >= sheet.min.x - 1e-3
                    && bar.max.x <= sheet.max.x + 1e-3
                    && bar.min.y >= sheet.min.y - 1e-3
                    && bar.max.y <= sheet.max.y + 1e-3,
                "a bar of storey {} runs {:?}..{:?} off a sheet of {:?}..{:?}",
                n,
                bar.min,
                bar.max,
                sheet.min,
                sheet.max
            );
            assert!(
                OUT * (front(&bar) - front(sheet)) > 1e-5,
                "storey {}'s sheet faces {:.4} and a room on it faces {:.4}",
                n,
                front(sheet),
                front(&bar)
            );
        }

        // and the lip lies on its own sheet's border, standing proud of
        // everything drawn inside it
        for (n, lip) in lips(&room, room.reaches).iter().enumerate() {
            let sheet = &sheets[n / 4];

            assert!(
                lip.min.x >= sheet.min.x - 1e-4
                    && lip.max.x <= sheet.max.x + 1e-4
                    && lip.min.y >= sheet.min.y - 1e-4
                    && lip.max.y <= sheet.max.y + 1e-4,
                "lip {} runs {:?}..{:?} off its sheet {:?}..{:?}",
                n,
                lip.min,
                lip.max,
                sheet.min,
                sheet.max
            );
            assert!(
                OUT * (front(lip) - face) > RELIEF + 1e-5
                    && ((if OUT > 0.0 { lip.min.z } else { lip.max.z }) - face).abs() < 1e-4,
                "lip {} runs {:.4}..{:.4} and the rooms reach {:.4}",
                n,
                lip.min.z,
                lip.max.z,
                face + OUT * RELIEF
            );
        }
    }

    /// Spec 0115: the three fill the wall they are given, and the building
    /// fills the sheet it is drawn on.
    ///
    /// **This is the one that holds the bound.** Without something saying
    /// where the building stops, `room_at` calls the long way out to the
    /// village and the bridge the hall, the footprint comes out 194 metres
    /// along, and the whole building is drawn at 1:115 as a smudge with
    /// every wall of it two and a half millimetres wide. Every other test
    /// here passed in that state, which is what this one is for.
    ///
    /// **Of the sheet and not of the board, which is what the sheets
    /// changed.** Three sheets tile the board by construction now, so a
    /// claim about how much of the board they cover is one the layout
    /// cannot break. What a blown footprint does is shrink the building
    /// inside its own sheet, so that is the thing to ask about.
    ///
    /// **And of the three together.** The footprint is the union of what is
    /// drawn, so the union has to fill the sheet; one storey need not, and
    /// the floor above fills a fifth of its width, which is the true thing
    /// the shared sheet is there to say.
    #[test]
    fn the_building_fills_its_sheet_and_the_three_fill_the_wall() {
        let room = building();
        let board = board(room.reaches);
        let sheets = sheet(&room, room.reaches);
        let wide = board.max.x - board.min.x;
        let (mut west, mut east) = (f32::MAX, f32::MIN);

        for sheet in sheets.iter() {
            west = west.min(sheet.min.x);
            east = east.max(sheet.max.x);
        }

        assert!(
            east - west > wide * 0.95,
            "the three fill {:.2} of a wall {:.2} wide",
            east - west,
            wide
        );

        let (mut low, mut high) = (f32::MAX, f32::MIN);
        let (mut left, mut right) = (f32::MAX, f32::MIN);

        for (bar, storey) in relief(&room, room.reaches) {
            let sheet = &sheets[storey];

            low = low.min(bar.min.y - sheet.min.y);
            high = high.max(bar.max.y - sheet.min.y);
            left = left.min(bar.min.x - sheet.min.x);
            right = right.max(bar.max.x - sheet.min.x);
        }

        let (across, along) = (sheets[0].size().x, sheets[0].size().y);

        assert!(
            high - low > along * 0.8 && right - left > across * 0.8,
            "the building fills {:.2} by {:.2} of a sheet {:.2} by {:.2}, \
             so it is a smudge on it",
            right - left,
            high - low,
            across,
            along
        );
    }

    /// Spec 0115: east is on the right as the wall is read.
    ///
    /// **Nothing else here can catch a mirrored plan.** The drawing and the
    /// mark both go through `onto`, so turning its x round turns both and
    /// every other test still passes: the mark lands on the same room, the
    /// three keep one scale, the board still holds it. What a mirror breaks
    /// is the one thing none of those ask, which is whether the drawing
    /// agrees with the building it is in.
    ///
    /// Facing this wall you are facing south, so your right hand points
    /// east, and the right-hand side of anything hung on it is the wall's
    /// own larger x. A plan is read east on the right, so east belongs
    /// there.
    ///
    /// **Written backwards first, in the nook, and it turned round when the
    /// plan moved.** The assertion there said west, on the thought that west
    /// is what is physically to your right, which is a map held up to the
    /// room rather than a drawing read as a page. That wall faced the other
    /// way, so the right answer there is the wrong one here, and `EAST` is
    /// where the two meet.
    #[test]
    fn east_is_on_the_right_as_it_is_read() {
        let room = building();
        let middle = footprint(&room).center();
        let west = onto(&room, room.reaches, 1, vec3(middle.x - 10.0, 0.0, middle.z));
        let east = onto(&room, room.reaches, 1, vec3(middle.x + 10.0, 0.0, middle.z));

        assert!(
            east.x > west.x,
            "east draws at {:.2} and west at {:.2}, so the plan is mirrored: \
             facing south your right hand points east, so the side of this \
             wall a reader calls the right is its larger x",
            east.x,
            west.x
        );

        // and north is up, which is the half of it that needs no turning
        let north = onto(&room, room.reaches, 1, vec3(middle.x, 0.0, middle.z + 10.0));
        let south = onto(&room, room.reaches, 1, vec3(middle.x, 0.0, middle.z - 10.0));

        assert!(
            north.y > south.y,
            "north draws at {:.2} and south at {:.2}, so the plan is upside down",
            north.y,
            south.y
        );
    }

    /// Spec 0115: every room the building can name is named once, on
    /// itself, and no room it does not have is named at all.
    #[test]
    fn every_room_is_named_once_and_on_itself() {
        let room = building();
        let labels = labels(&room, room.reaches);
        let mut names: Vec<&str> = labels.iter().map(|said| said.name).collect();

        names.sort_unstable();

        let mut once = names.clone();

        once.dedup();

        assert_eq!(names, once, "a room is named twice: {:?}", names);

        for want in [
            "the hall",
            "the nook",
            "the gallery",
            "the cellar",
            "the baths",
            "the glass room",
        ] {
            assert!(names.contains(&want), "{} is on no plan", want);
        }

        // and nothing spec 0063 took out of the building, which this named
        // for nineteen days after the room went: `called` had everything
        // upstairs outside the glass room's own rectangle down as the
        // imaginarium, and what that left was two square metres of crumb
        assert!(
            !names.contains(&"the imaginarium"),
            "the plan names a room the building does not have: {:?}",
            names
        );

        // and each sits on what it names rather than out on the wall beside
        // it, which is the fault a weighted middle has when a room is an L.
        // Asked at all four corners of the word and not along its middle
        // line: Jake, on 2026-11-29, that the names still run out of the
        // room. They did, by a letter, where the room's edge is a row of
        // pillars and the line through the middle of the word happened to
        // cross one.
        let drawn = relief(&room, room.reaches);

        for said in labels.iter() {
            // a hair inside each corner, because a name sized to its own
            // room ends exactly on that room's edge and asking on the line
            // is asking two floats to agree
            let (wide, tall) = (said.wide * 0.499, said.tall * 0.499);

            for (which, x, y) in [
                ("starts over", said.at.x - wide, said.at.y + tall),
                ("starts under", said.at.x - wide, said.at.y - tall),
                ("sits", said.at.x, said.at.y),
                ("ends over", said.at.x + wide, said.at.y + tall),
                ("ends under", said.at.x + wide, said.at.y - tall),
            ] {
                let on = drawn.iter().any(|(bar, _)| {
                    bar.min.x <= x && bar.max.x >= x && bar.min.y <= y && bar.max.y >= y
                });

                assert!(
                    on,
                    "{} {} on bare wall at {:.3}, {:.3}",
                    said.name, which, x, y
                );
            }
        }
    }

    /// Spec 0115: no name is drawn over another.
    ///
    /// **Because two were.** The glass room and the imaginarium were both
    /// written into the bottom corner of the upper storey, overlapping by
    /// three quarters of a word, which is the thing Jake saw from across
    /// the cellar on 2026-11-29. One of the two should not have been there
    /// at all and the other was wider than its room, and this holds the
    /// shape of the fault rather than either cause.
    #[test]
    fn no_name_is_written_over_another() {
        let room = building();
        let labels = labels(&room, room.reaches);

        for (n, one) in labels.iter().enumerate() {
            for other in labels.iter().skip(n + 1) {
                let apart = (one.at.x - other.at.x).abs() >= (one.wide + other.wide) * 0.5
                    || (one.at.y - other.at.y).abs() >= (one.tall + other.tall) * 0.5;

                assert!(
                    apart,
                    "{} at {:.3},{:.3} is written over {} at {:.3},{:.3}",
                    one.name, one.at.x, one.at.y, other.name, other.at.x, other.at.y
                );
            }
        }
    }

    /// Spec 0115: a name is no wider than the room it names.
    ///
    /// **The letters are sized to the room and not the room to the
    /// letters.** Before this every name but the baths' overhung its own
    /// room, which puts half a dark word on a dark sheet.
    #[test]
    fn no_name_is_wider_than_its_own_room() {
        let room = building();

        for said in labels(&room, room.reaches) {
            let whole = whole_of(&room, said.name);

            assert!(
                said.wide <= whole + 1e-4,
                "{} is drawn {:.3} wide across a room {:.3} wide",
                said.name,
                said.wide,
                whole
            );
            assert!(
                said.tall <= LETTERS,
                "{} is drawn {:.3} tall, over the {:.3} a label may be",
                said.name,
                said.tall,
                LETTERS
            );
        }
    }

    /// How wide a room is drawn, over every piece of it.
    fn whole_of(room: &Room, name: &str) -> f32 {
        let (mut west, mut east) = (f32::MAX, f32::MIN);

        for (n, floor) in floors().iter().copied().enumerate() {
            for bar in filled(room, floor) {
                if called(room.reaches, n, bar.center()) != Some(name) {
                    continue;
                }

                for corner in [bar.min, bar.max] {
                    let at = onto(room, room.reaches, n, corner).x;

                    west = west.min(at);
                    east = east.max(at);
                }
            }
        }

        east - west
    }

    /// Spec 0115: the mark lands on the room you are standing in.
    ///
    /// **Which is the whole of what a you-are-here is for.** The mapping
    /// turns the building's x round, because facing this wall you face
    /// north and your right hand points west, and a sign wrong anywhere in
    /// that puts the mark in the room opposite the one you are in. Nothing
    /// you could see from a screenshot would tell you which.
    #[test]
    fn the_mark_lands_on_the_room_you_are_in() {
        let room = building();
        let standing = [
            ("the nook", vec3(-7.7, 1.0, 1.0)),
            ("the nook's south end", vec3(-7.7, 1.0, -8.0)),
            ("the hall", vec3(0.0, 1.0, 0.0)),
        ];

        for (name, at) in standing.iter() {
            let storey = storey_at(at.y);
            let floor = filled(&room, floors()[storey]);

            assert!(
                floor.iter().any(|bar| {
                    bar.min.x <= at.x && bar.max.x >= at.x && bar.min.z <= at.z && bar.max.z >= at.z
                }),
                "{} is not open floor, so this tests nothing",
                name
            );

            let mark = here(&room, room.reaches, *at, glam::Vec3::Z);
            let dot = mark[0].at;
            let under = relief(&room, room.reaches).into_iter().any(|(bar, which)| {
                which == storey
                    && bar.min.x <= dot.x
                    && bar.max.x >= dot.x
                    && bar.min.y <= dot.y
                    && bar.max.y >= dot.y
            });

            assert!(
                under,
                "standing in {} the mark lands at {:.2}, {:.2}, which is on no room of that storey",
                name, dot.x, dot.y
            );
        }
    }

    /// Spec 0115: the nose is one shape with the dot and points where you
    /// are looking.
    ///
    /// **Because Jake had to ask what the mark was.** It was two squares
    /// with a third of a dot's width of air between them, and a square
    /// says nothing about direction, so what it read as was two blocks.
    /// Asked of the nose's own corners: the one nearest the dot is inside
    /// it, so the two are one shape, and the one furthest from it lies the
    /// way you are facing, which is what makes it a nose rather than a
    /// second dot.
    #[test]
    fn the_nose_points_the_way_you_are_facing() {
        let room = building();
        let at = vec3(-7.7, 1.0, 1.0);

        for facing in [
            glam::Vec3::Z,
            glam::Vec3::NEG_Z,
            glam::Vec3::X,
            glam::Vec3::NEG_X,
            vec3(1.0, 0.0, 1.0).normalize(),
        ] {
            let mark = here(&room, room.reaches, at, facing);
            let (dot, nose) = (&mark[0], &mark[1]);
            // the plan turns x round, so the heading on the wall does too
            let way = glam::vec2(-facing.x, facing.z).normalize();
            let corners: Vec<glam::Vec2> = [
                vec3(1.0, 1.0, 0.0),
                vec3(1.0, -1.0, 0.0),
                vec3(-1.0, 1.0, 0.0),
                vec3(-1.0, -1.0, 0.0),
            ]
            .iter()
            .map(|corner| {
                let out = nose.turn * (*corner * nose.size * 0.5);

                glam::vec2(nose.at.x + out.x, nose.at.y + out.y)
            })
            .collect();
            let middle = glam::vec2(dot.at.x, dot.at.y);
            let near = corners
                .iter()
                .min_by(|one, other| one.distance(middle).total_cmp(&other.distance(middle)))
                .expect("four corners");
            let far = corners
                .iter()
                .max_by(|one, other| one.distance(middle).total_cmp(&other.distance(middle)))
                .expect("four corners");

            assert!(
                (near.x - middle.x).abs() <= dot.size.x * 0.5 + 1e-5
                    && (near.y - middle.y).abs() <= dot.size.y * 0.5 + 1e-5,
                "facing {:?} the nose's nearest corner is {:?} away from a dot {} across, \
                 so the two are not one shape",
                facing,
                *near - middle,
                dot.size.x
            );
            assert!(
                (*far - middle).normalize().dot(way) > 0.999,
                "facing {:?} the nose's point is {:?} where the heading is {:?}",
                facing,
                (*far - middle).normalize(),
                way
            );
        }
    }

    /// Spec 0115: a wall that moves moves the plan, which is the whole claim.
    ///
    /// **The building cannot be rebuilt in a test, so the room is.** A
    /// `Room` built for a different number of games has a different
    /// `reaches` and so different walls, and a plan cut from it is a
    /// different plan. A plan drawn by hand would not notice.
    #[test]
    fn a_wall_that_moves_moves_the_plan() {
        let room = building();
        let mut shorter = crate::games();

        shorter.truncate(shorter.len() - 6);

        let fewer = Room::of(shorter);

        assert!(
            (fewer.reaches - room.reaches).abs() > 0.1,
            "the two rooms are the same size, so this tests nothing"
        );

        let one = cut(&room, 0.0);
        let two = cut(&fewer, 0.0);

        assert_ne!(
            one.len(),
            two.len(),
            "a room {:.1} shorter cut the same number of walls",
            room.reaches - fewer.reaches
        );
    }
}
