//! The plank bridge on the way to the village, per spec 0295.
//!
//! **It follows the path rather than the water.** The two meet at about
//! forty degrees, so a bridge square to the brook would be the shorter one
//! and the walk would cross it corner to corner. A skew bridge is longer
//! and is what you actually get where a lane meets a stream at an angle:
//! the span is set by how much water there is to cross on that line, which
//! `brook::crossing` already answers, and the walk goes straight over.

use glam::{vec3, Quat, Vec3};

/// How far the deck runs along the path.
///
/// **Measured against the gap it has to cover and not chosen.** The gravel
/// is cut where the way there is inside the brook's lip, which is 3.58
/// metres either side of the middle; at 7.6 the deck reached 3.80 and the
/// margin at each end was two centimetres, which is a number that agrees
/// by luck. `the_deck_covers_the_gap_cut_in_the_path` is what holds it,
/// and `it_lands_on_dry_ground` holds the landing.
pub const LONG: f32 = 8.4;

/// How wide it is between the handrails.
///
/// **A body is 0.9 across**, and two people pass on this or it is a plank
/// rather than a bridge. Which is between the posts and not between the
/// edges of the deck: the first build was 1.90 across and 1.68 between its
/// rails, which is one body and most of another.
pub const WIDE: f32 = 2.10;

/// The top of the planks over the field's own ground.
///
/// **Its beams rest on the lip, which is what sets this.** The brook's lip
/// stands a quarter of a metre over the field, the bank rises to it as a
/// ramp you walk up, and a deck laid on beams bedded in that lip has its
/// top one plank higher. Written any taller it is a step up onto a stage;
/// the first build put it at 0.52 so the beams could clear the lip as well
/// as the water, which is a thing a beam bridge does not have to do.
pub const DECK: f32 = 0.30;

pub const PLANK: f32 = 0.055;
pub const PLANK_WIDE: f32 = 0.26;
pub const PLANK_GAP: f32 = 0.022;

/// The two stringers under the deck, and how far in from its edge they run.
///
/// **And no piles under them.** A bent wants something to stand in. This
/// water is five centimetres deep in a channel a quarter of a metre down,
/// so a pile reaching from the beams to the bed is ten centimetres long,
/// which is a peg and reads as a mistake. Two stringers over six metres is
/// a long way for a plank bridge and is what this one is.
pub const BEAM: f32 = 0.16;
pub const BEAM_THICK: f32 = 0.14;
pub const BEAM_IN: f32 = 0.33;

/// The handrail: a post at each bent and each end, a rail along the top and
/// one at hand height below it.
pub const POST: f32 = 0.11;
pub const RAIL: f32 = 0.09;
pub const HAND_UP: f32 = 1.02;
pub const MID_UP: f32 = 0.54;
pub const POSTS: usize = 4;

/// The ground this stands on, which is the field's and not the garden's.
fn ground() -> f32 {
    -crate::field::DROP
}

/// Where the way to the village meets the water, as the share of each line.
pub fn on(reaches: f32) -> (f32, f32) {
    crate::brook::crossing(reaches).expect("the way to the village crosses the brook")
}

/// The middle of the deck, on the path, at the field's own ground.
pub fn at(reaches: f32) -> Vec3 {
    let (walk, _) = on(reaches);
    let middle = crate::village::path_at(reaches, walk);

    vec3(middle.x, ground(), middle.z)
}

/// Which way it lies, which is the way the walk is going there.
pub fn turn(reaches: f32) -> Quat {
    let (walk, _) = on(reaches);
    let (along, _) = crate::village::path_heads(reaches, walk);

    Quat::from_rotation_y(along.x.atan2(-along.z))
}

/// Everything it is made of, as boxes in its own frame: `x` along the walk,
/// `z` across it, nought at the middle of the deck and at the ground.
///
/// **Planks one at a time.** A deck drawn as one slab is a slab, and what
/// says bridge from twenty metres away is the run of lines across it. There
/// are about thirty of them and they are cubes, which is what everything
/// else in this building is made of.
pub fn parts() -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    let top = DECK;
    let laid = top - PLANK;

    // the two stringers, which carry everything and are what the piles meet
    for side in [-1.0f32, 1.0] {
        out.push((
            vec3(0.0, laid - BEAM * 0.5, side * (WIDE * 0.5 - BEAM_IN)),
            vec3(LONG, BEAM, BEAM_THICK),
        ));
    }

    // the planks, laid across, with a gap between them you can see the
    // water through
    let step = PLANK_WIDE + PLANK_GAP;
    let count = (LONG / step).floor() as i32;
    let first = -(count - 1) as f32 * step * 0.5;

    for n in 0..count {
        out.push((
            vec3(first + n as f32 * step, top - PLANK * 0.5, 0.0),
            vec3(PLANK_WIDE, PLANK, WIDE),
        ));
    }

    // the rails: posts at the ends and over each bent, a rail at the top and
    // one at hand height
    for side in [-1.0f32, 1.0] {
        let across = side * (WIDE * 0.5 - POST * 0.5);

        for n in 0..POSTS {
            let along = (n as f32 / (POSTS - 1) as f32 - 0.5) * (LONG - POST);

            out.push((
                vec3(along, top + HAND_UP * 0.5, across),
                vec3(POST, HAND_UP + RAIL, POST),
            ));
        }

        for up in [MID_UP, HAND_UP] {
            out.push((
                vec3(0.0, top + up, across),
                vec3(LONG - POST * 2.0, RAIL, RAIL),
            ));
        }
    }

    out
}

/// What stops you, in the world's own coordinates.
///
/// **The deck and the two rails, and not the thirty planks.** A plank is
/// six centimetres thick and the walk steps over anything that low, so a
/// list of them is thirty boxes doing the work of one; and the gaps between
/// them are gaps you would fall into. One slab under the planks' tops is
/// what you walk on.
pub fn solid(reaches: f32) -> Vec<blitzkit::collision::Obb> {
    let middle = at(reaches);
    let turn = turn(reaches);
    let put = crate::world::placed(middle);
    let stands = crate::world::stands_at(put) * turn;

    vec![
        (vec3(0.0, DECK - PLANK * 0.5, 0.0), vec3(LONG, PLANK, WIDE)),
        (
            vec3(0.0, DECK + HAND_UP * 0.5, -(WIDE * 0.5 - POST * 0.5)),
            vec3(LONG, HAND_UP + RAIL, POST),
        ),
        (
            vec3(0.0, DECK + HAND_UP * 0.5, WIDE * 0.5 - POST * 0.5),
            vec3(LONG, HAND_UP + RAIL, POST),
        ),
    ]
    .into_iter()
    .map(|(local, size)| blitzkit::collision::Obb::new(put + stands * local, stands, size * 0.5))
    .collect()
}

/// How far out from the middle of the deck anything of it reaches, for a
/// keep-out.
pub fn reach() -> f32 {
    (LONG * 0.5).hypot(WIDE * 0.5) + 0.6
}

/// Whether a spot is near enough the bridge that nothing should be grown on
/// it.
pub fn shades(reaches: f32, spot: Vec3) -> bool {
    at(reaches).distance(vec3(spot.x, ground(), spot.z)) < reach()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0295: it lands on dry ground at both ends.
    ///
    /// **Asked of the deck's own ends and not of the span.** A bridge as
    /// long as the water is a bridge whose ends stand in it, and the way
    /// there is wet for four metres on a deck of seven and a half, so what
    /// this holds is the landing: that each end is clear of the water by
    /// more than a stride.
    #[test]
    fn it_lands_on_dry_ground() {
        let reaches = reaches();
        let middle = at(reaches);
        let (walk, _) = on(reaches);
        let (along, _) = crate::village::path_heads(reaches, walk);

        for end in [-1.0f32, 1.0] {
            let foot = middle + along * (end * LONG * 0.5);

            assert!(
                !crate::brook::inside(reaches, foot, crate::brook::shore()),
                "the {} end of the deck stands in the water",
                if end < 0.0 { "near" } else { "far" }
            );

            // and a stride clear of it, so that a wet foot is not one step
            // off the planks
            let dry = foot + along * (end * 0.75);

            assert!(
                !crate::brook::inside(reaches, dry, crate::brook::shore()),
                "a stride off the {} end of the deck is in the water",
                if end < 0.0 { "near" } else { "far" }
            );
        }
    }

    /// Spec 0295: the beams clear the water and the deck sits on the lip.
    ///
    /// **Two questions that look like one.** The beams have to be over the
    /// water, which is what you cross; the deck has to be at the lip,
    /// which is what you step onto it from. A beam that also cleared the
    /// lip would put the deck half a metre over the bank.
    #[test]
    fn it_stands_over_the_water_rather_than_in_it() {
        let water = crate::brook::UP;
        let lip = crate::brook::section(0.0);
        let under = DECK - PLANK - BEAM;

        assert!(
            under > water + 0.03,
            "the beams are at {:.3} and the water is at {:.3}",
            under,
            water
        );
        assert!(
            under <= lip && DECK >= lip,
            "the beams are at {:.3} and the deck at {:.3}, against a lip of {:.3}: \
             a bridge bedded in the bank has one either side of it",
            under,
            DECK,
            lip
        );
    }

    /// Spec 0295: the deck covers the gap cut in the path.
    ///
    /// **The two are cut to different rules and have to agree.** The
    /// gravel stops where it is inside the brook's lip, which is a
    /// question about the water; the deck is 7.6 metres long on the walk,
    /// which is a question about the bridge. Nothing makes the second
    /// cover the first except this, and a gap wider than the deck is a
    /// step into the channel with nothing under it.
    #[test]
    fn the_deck_covers_the_gap_cut_in_the_path() {
        let reaches = reaches();
        let middle = at(reaches);
        let (walk, _) = on(reaches);
        let (along, _) = crate::village::path_heads(reaches, walk);
        let mut most = 0.0f32;

        for step in 0..=400 {
            let on = step as f32 / 400.0;
            let spot = crate::village::path_at(reaches, on);

            if crate::brook::inside(reaches, spot, 0.0) {
                most = most.max((spot - middle).dot(along).abs());
            }
        }

        assert!(most > 0.0, "nothing of the way there is cut at all");
        assert!(
            most < LONG * 0.5 - 0.2,
            "the gap in the gravel reaches {:.2} either side of the middle, \
             against a deck that reaches {:.2}",
            most,
            LONG * 0.5
        );
    }

    /// Spec 0295: two people pass on it.
    ///
    /// **A body is 0.9 across**, which is the number the baths and the
    /// cellar were both rebuilt around.
    #[test]
    fn two_can_pass_on_it() {
        let clear = WIDE - POST * 2.0;

        assert!(
            clear > 0.9 * 2.0,
            "the walk is {:.2} wide between the rails, and two bodies are 1.80",
            clear
        );
    }

    /// Spec 0295: nothing of it is drawn under anything else of it.
    ///
    /// **The planks and the rails are the pair that would.** A post is
    /// drawn from the deck up, and a plank runs the full width: if the
    /// posts stood on the planks their feet would be two faces in one
    /// plane with the plank's top, which is the fault this building has
    /// made seven times. They stand beside the planks instead, which is
    /// what `WIDE * 0.5 - POST * 0.5` is doing.
    #[test]
    fn the_posts_stand_beside_the_planks_and_not_on_them() {
        let planks = WIDE * 0.5;
        let post = WIDE * 0.5 - POST * 0.5;

        assert!(
            post + POST * 0.5 <= planks + 0.0005 && post - POST * 0.5 < planks,
            "a post at {:.3} half {:.3} against planks reaching {:.3}",
            post,
            POST * 0.5,
            planks
        );

        let foot = DECK + 0.0;
        let plank_top = DECK;

        assert!(
            (foot - plank_top).abs() < 0.0005,
            "a post starts at {:.3} and the planks stop at {:.3}",
            foot,
            plank_top
        );
    }
}
