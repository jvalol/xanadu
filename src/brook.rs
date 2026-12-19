//! The brook, which runs across the way to the village. Spec 0294.
//!
//! Jake wanted a bridge in the village. A bridge wants water under it, and
//! there was none out here at all: the pond is spec 0139's and it is a
//! hundred and twenty metres north, inside the garden's own reach.
//!
//! **It crosses the way there rather than the street.** The street is one
//! baked face seventy-two metres long with its ruts and its kerbs painted
//! into it, and a gap cut through that is a day's work in the wrong place.
//! The way there is a ribbon already, built the same way this one is, and a
//! brook across it is a thing you walk over on your way in with the village
//! ahead of you, which is what a crossing is for.
//!
//! **Where it crosses is asked of the path**, so the two cannot come apart.
//! The ruts carry that lesson and so does `village::path_at`: one account of
//! the line, and everything that wants to know about it asks.
//!
//! **A pond is set below the ground round it**, which is spec 0139's third
//! finding and holds here word for word: the field's ground is a slab that
//! follows you and there is no hole in it to sink water into, so what goes
//! down is the water and what comes up is the land. The section is read as a
//! height at a distance either side of the lip, the same shape the pond's
//! is, with its own numbers, because a brook is cut narrower and shallower
//! than a pond and the two would want different ones the first time either
//! was looked at.

use blitzkit::collision::Aabb;
use glam::{vec2, vec3, Vec3};

/// Where it rises and where it sinks, as metres west of the garden's west
/// wall and metres north of the building's own middle line.
///
/// **Both ends are where it goes into the ground, not where it was cut
/// off.** A brook that stops in the middle of a field is a fault you can see
/// from the field, and there is nowhere out here for it to go: the pond is a
/// hundred and twenty metres north with spec 0139's closed rim round it, and
/// joining the two means cutting that rim. So the water tapers to nothing at
/// both ends and the banks close over it, which is a winterbourne and is a
/// real thing rather than a dodge.
///
/// **And the ends are what the field leaves room for.** This strip is
/// bracketed: `field::starts` is the garden's west wall and the bank reaches
/// [`SPREADS`] past the middle of the water, so the east side is fixed;
/// `village::around` reaches x -40.8 and `bridge::shades` holds the ground
/// at the foot of Heimdall's bridge, which runs west along z 15.15, so the
/// west and the north are fixed too. What is left is this diagonal.
pub const RISES: glam::Vec2 = vec2(-6.15, -34.0);
pub const SINKS: glam::Vec2 = vec2(-14.15, 4.0);

/// How many steps the ribbon is built in, along and across.
pub const ALONG: usize = 96;
pub const ACROSS: usize = 10;

/// The section, from the bed to the field at the far side of the verge.
///
/// Nought is the lip; inside it is negative. The same shape as the pond's
/// and none of the same numbers: this is a brook, cut a third as deep and a
/// quarter as wide, with a berm you walk down rather than a bank you
/// scramble.
pub const BED: f32 = 0.0;
pub const UP: f32 = 0.055;
pub const RIM_UP: f32 = 0.26;
pub const BANK_IN: f32 = 1.1;
pub const VERGE: f32 = 0.3;
pub const BERM: f32 = 2.4;

/// How wide the water lies, from the middle of the run to each lip, and how
/// much that wanders along the run.
///
/// **It wanders**, for the reason the ruts and the path both wander: a line
/// of water the same width for seventy metres is a ditch somebody dug.
pub const HALF: f32 = 1.15;
pub const HALF_WANDER: f32 = 0.30;

/// How far off the straight line between its ends the run bows and wanders.
pub const BOW: f32 = 3.2;

/// How deep the engine simulates it and how fast a wave runs.
///
/// **Calmer and slower than the pond's.** A brook two metres wide seen from
/// the bank is mostly its own bed; what a rough surface does at that size is
/// take the sky and hand back a white strip.
pub const DEEP: f32 = 0.22;
pub const SETTLES: f32 = 0.6;
pub const RUNS: f32 = 1.4;
pub const CALM: f32 = 0.3;

/// How hard the run stirs the water, and how wide a push of it is.
///
/// **Because nothing else touches this water.** The pond is stirred by its
/// ducks and its koi, which is spec 0129's note that what stops a pond
/// being a mirror is the thing crossing it. Nothing crosses a brook. What
/// moves here is the brook itself, so the stir is the current: a row of
/// pushes walked down the line at `RUNS`, wrapping at the end.
pub const STIRS: f32 = 0.30;
pub const STIR_WIDE: f32 = 0.55;
pub const STIR_ROWS: usize = 18;

/// How many cells across the longer side of the water is simulated.
pub const CELLS: u32 = 160;

/// How high the ground stands at `d` metres out from the lip.
pub fn section(d: f32) -> f32 {
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);

        t * t * (3.0 - 2.0 * t)
    };

    if d <= -BANK_IN {
        BED
    } else if d < 0.0 {
        BED + (RIM_UP - BED) * smooth((d + BANK_IN) / BANK_IN)
    } else if d <= VERGE {
        RIM_UP
    } else {
        RIM_UP * (1.0 - smooth((d - VERGE) / BERM))
    }
}

/// How far in from the lip the water's own edge lies, which is where the
/// bank passes through [`UP`].
///
/// Asked of the section rather than written down, per spec 0139: a second
/// number for it is the water and the ground disagreeing about where the
/// shore is.
pub fn shore() -> f32 {
    let (mut low, mut high) = (-BANK_IN, 0.0);

    for _ in 0..24 {
        let middle = (low + high) * 0.5;

        if section(middle) < UP {
            low = middle;
        } else {
            high = middle;
        }
    }

    (low + high) * 0.5
}

/// The two ends of the run, in the field's own coordinates.
pub fn runs(reaches: f32) -> (Vec3, Vec3) {
    let wall = crate::field::starts(reaches);
    let put = |end: glam::Vec2| vec3(wall + end.x, 0.0, end.y);

    (put(RISES), put(SINKS))
}

/// A point on the middle of the brook, from nought where it rises to one
/// where it sinks.
///
/// **One account of the line.** The water is cut to this, the banks are
/// built from this, the trees are kept off it by this and the crossing
/// stands on this.
///
/// The bow and the two waves on it fade to nothing at both ends, because
/// both ends are pinned by what is either side of this strip and a line that
/// arrives at its own end already leaning is a line that was cut off.
pub fn at(reaches: f32, on: f32) -> Vec3 {
    let (from, to) = runs(reaches);
    let way = to - from;
    let long = way.length();
    let along = way / long;
    let across = vec3(-along.z, 0.0, along.x);
    let down = on * long;

    from + along * down
        + across
            * (on * std::f32::consts::PI).sin()
            * (BOW + (down * 0.17).sin() * 1.3 + (down * 0.41).sin() * 0.6)
}

/// How long it runs, along its own straight line.
pub fn long(reaches: f32) -> f32 {
    let (from, to) = runs(reaches);

    from.distance(to)
}

/// Where the way to the village crosses it: the share of the path's run and
/// the share of the brook's at which the two meet.
///
/// **Found rather than chosen, and that is the point.** The first build
/// picked a share of the path and hung the brook off it, which puts the
/// crossing wherever the brook's own line is told to go and leaves nothing
/// to check. Asking where two lines actually meet is a question with an
/// answer, and `the_way_to_the_village_goes_through_it` is what reads it.
///
/// **The one account of where the bridge goes**, per spec 0295. Written as
/// a pair of numbers it would be a second reckoning of where two wandering
/// lines meet, and both of them wander.
///
/// **And worked out once and kept.** This walks four hundred samples of the
/// path and asks `along_it` of each, which is sixty four samples of the
/// brook apiece: twenty five thousand evaluations of a line that cannot
/// move while the game is running. Spec 0295's bridge reads it from its own
/// `at`, which the field asks of every tuft and every tree it is deciding
/// whether to sow, so the unremembered form put a quarter of a second into
/// every frame and the frame rate was somewhere around one.
pub fn crossing(reaches: f32) -> Option<(f32, f32)> {
    static FOUND: std::sync::OnceLock<(f32, Option<(f32, f32)>)> = std::sync::OnceLock::new();

    let (asked, found) = FOUND.get_or_init(|| (reaches, walked_to_the_crossing(reaches)));

    if (*asked - reaches).abs() < 1e-6 {
        return *found;
    }

    walked_to_the_crossing(reaches)
}

fn walked_to_the_crossing(reaches: f32) -> Option<(f32, f32)> {
    let mut best: Option<(f32, f32, f32)> = None;

    for n in 0..=400 {
        let on = n as f32 / 400.0;
        let walked = crate::village::path_at(reaches, on);
        let (mine, off) = along_it(reaches, walked);

        if best.map(|(_, _, so_far)| off < so_far).unwrap_or(true) {
            best = Some((on, mine, off));
        }
    }

    best.filter(|(_, _, off)| *off < HALF)
        .map(|(a, b, _)| (a, b))
}

/// How wide the water lies either side of the middle, at a share of the run.
pub fn half(reaches: f32, on: f32) -> f32 {
    let down = on * long(reaches);
    let wide = HALF + HALF_WANDER * ((down * 0.23).sin() * 0.6 + (down * 0.61).sin() * 0.4);

    wide * closes(on)
}

/// How much of its width the brook has at a share of its run.
///
/// One at the middle and nought at both ends, over [`SOAK`] of the run at
/// each. The ends are where it comes out of the ground and goes back into
/// it, so the water narrows to a point and the banks close with it rather
/// than stopping at a wall of nothing.
pub fn closes(on: f32) -> f32 {
    let t = (on.min(1.0 - on) / SOAK).clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

/// What share of the run at each end is the soak it rises and sinks in.
pub const SOAK: f32 = 0.14;

/// Which way the brook is heading at a point on it, and which way is across
/// it there.
pub fn heads(reaches: f32, on: f32) -> (Vec3, Vec3) {
    let by = 0.5 / ALONG as f32;
    let along = (at(reaches, (on + by).min(1.0)) - at(reaches, (on - by).max(0.0))).normalize();

    (along, vec3(-along.z, 0.0, along.x))
}

/// The nearest point on the run to a spot, as the share of the run it is at
/// and how far off the middle it lies.
///
/// **Walked rather than solved**, the way `village::along_the_path` is: the
/// line has a bow and two waves on it and there is no closed form for the
/// nearest point on that. A coarse pass and then a fine one either side of
/// the winner, which is enough for a question asked about trees and grass.
pub fn along_it(reaches: f32, spot: Vec3) -> (f32, f32) {
    let flat = |a: Vec3| vec2(a.x, a.z);
    let me = flat(spot);
    let nearest = |steps: usize, from: f32, to: f32| {
        let mut best = (from, f32::MAX);

        for n in 0..=steps {
            let on = from + (to - from) * n as f32 / steps as f32;
            let off = flat(at(reaches, on.clamp(0.0, 1.0))).distance(me);

            if off < best.1 {
                best = (on, off);
            }
        }

        best
    };

    let (coarse, _) = nearest(48, 0.0, 1.0);
    let step = 1.0 / 48.0;

    nearest(16, (coarse - step).max(0.0), (coarse + step).min(1.0))
}

/// What the water wears.
///
/// **Nearly solid, where the pond's own is not.** `aim::FIELD_WATER` is
/// 0.86 through, which over the pond's bed is a hint of silt a foot down
/// and over this one is the silt itself: the brook is five centimetres
/// deep and its bed is right under the surface, so at that alpha the whole
/// run reads as mud with a few patches of sky on it. The colour is the
/// pond's; only how much of the bottom comes through is not.
pub fn paint() -> glam::Vec4 {
    let water = crate::aim::FIELD_WATER;

    glam::vec4(water.x, water.y, water.z, 0.97)
}

/// How high the brook's own ground stands at a spot, for something laid
/// across it to ride over.
///
/// **Held at the lip rather than carried down into the channel.** What
/// reads this is the way to the village, which rides up the berm, stops at
/// the lip and is carried the rest by spec 0295's bridge. Carried on down
/// it would be a gravel bed under the water.
pub fn rides(reaches: f32, spot: Vec3) -> f32 {
    let (on, off) = along_it(reaches, spot);

    if on <= 0.0 || on >= 1.0 {
        return 0.0;
    }

    section((off - lip(reaches, on)).max(0.0))
}

/// Where the run is pushing the water at a moment, as spots on it.
///
/// **Walked down the line rather than dropped at random.** A push in a
/// different place each frame is rain on a pond; a push that moves is a
/// current, and it is the moving that the eye reads as a direction. They
/// are spread evenly down the run and all step together, so the chop
/// leaves the head of the brook and arrives at its foot.
pub fn stirs(reaches: f32, since: f32) -> Vec<Vec3> {
    let walked = since * RUNS / long(reaches);

    (0..STIR_ROWS)
        .map(|n| {
            let on = (walked + n as f32 / STIR_ROWS as f32).rem_euclid(1.0);

            at(reaches, on)
        })
        .collect()
}

/// Whether a spot is on the water or the bank it is cut into, which is
/// everything inside the lip.
///
/// **The bank and not the berm**, which is where the ground is already on
/// its way back to the field and where grass on it is what makes that true.
/// This is the rule the pond's `holds` is: its own stone and water, and not
/// the margin that keeps trees from leaning over it.
pub fn wets(reaches: f32, spot: Vec3) -> bool {
    inside(reaches, spot, VERGE)
}

/// Whether a spot is near enough the brook that nothing should be grown on
/// it.
///
/// The bank, its verge and its berm, which is where the ground is still
/// leaning. A tree rooted on a berm stands at an angle to everything round
/// it, and grass drawn over the lip hangs in the air over the water.
pub fn shades(reaches: f32, spot: Vec3) -> bool {
    inside(reaches, spot, SPREADS)
}

/// How far past the water's own edge the ground is still the brook's.
pub const SPREADS: f32 = VERGE + BERM;

/// Everything the brook touches, for the things that ask in boxes.
pub fn footprint(reaches: f32) -> Aabb {
    let mut box_: Option<Aabb> = None;
    let out = HALF + HALF_WANDER + SPREADS;

    for n in 0..=ALONG {
        let at = at(reaches, n as f32 / ALONG as f32);
        let one = Aabb::from_center_size(at, vec3(out * 2.0, 4.0, out * 2.0));

        box_ = Some(match box_ {
            Some(so_far) => Aabb::new(so_far.min.min(one.min), so_far.max.max(one.max)),
            None => one,
        });
    }

    box_.expect("the brook runs somewhere")
}

/// Whether a spot is within `over` of the middle of the water, where `over`
/// is measured from the water's own edge and is negative inside it.
pub fn inside(reaches: f32, spot: Vec3, over: f32) -> bool {
    let (on, off) = along_it(reaches, spot);

    on > 0.0 && on < 1.0 && off < lip(reaches, on) + over
}

/// How far out from the middle the lip stands at a share of the run.
///
/// **The one place the section's nought is tied to the plan.** `half` is the
/// water's own half-width and `shore` is how far inside the lip the water
/// meets the bank, so the lip is the two of them added. Written out at each
/// of the four places that wanted it, the water came out three quarters of a
/// metre narrower than the silt it was laid on at both edges.
pub fn lip(reaches: f32, on: f32) -> f32 {
    half(reaches, on) + shore().abs()
}

/// The middle of the water and how far it spreads, as the engine's
/// rectangle wants it.
pub fn tank(reaches: f32) -> (Vec3, glam::Vec2) {
    let box_ = footprint(reaches);
    let middle = box_.center();

    (
        vec3(middle.x, UP, middle.z),
        vec2(box_.size().x, box_.size().z),
    )
}

/// The water itself, as the engine simulates it.
///
/// **One account of it**, like the pond's: the drawing uploads this and a
/// test asking where the surface is asks this.
pub fn water(reaches: f32) -> blitzkit::water::Water {
    let (middle, size) = tank(reaches);
    let mut water = blitzkit::water::Water::new(middle, size, DEEP, CELLS);

    water.damping = SETTLES;
    water.speed = RUNS;
    water.chop = CALM;
    water.rises_to = RIM_UP - UP;

    water
}

/// The water's own surface, cut to the run.
///
/// The pond's own method, per spec 0139: the engine hands back a rectangle
/// and what is drawn is the faces of it that are in the water.
pub fn cut(reaches: f32, water: &blitzkit::water::Water) -> Vec<u32> {
    let whole = water.surface();
    // **Cut at the lip and not at the waterline.** The grid is cut cell by
    // cell, so an edge laid exactly where the bank begins is a staircase of
    // forty centimetre steps along the one line in the brook where a dark
    // surface meets a pale one. Carried on to the lip the last two cells
    // are under the bank, which rises from the water to a quarter of a
    // metre over it: the stair is still there and nothing can see it.
    let edge = 0.0;
    let mut indices = Vec::with_capacity(whole.indices.len());

    for face in whole.indices.as_chunks::<3>().0 {
        if face.iter().all(|n| {
            whole
                .vertices
                .get(*n as usize)
                .map(|vertex| {
                    inside(
                        reaches,
                        vec3(vertex.position[0], 0.0, vertex.position[2]),
                        edge,
                    )
                })
                .unwrap_or(false)
        }) {
            indices.extend_from_slice(face);
        }
    }

    indices
}

/// The water's own surface, with the cut already worked out.
///
/// **The cut is kept and this is not.** Which faces are inside the run is a
/// question about the plan and the plan does not move; where the surface
/// stands is a question about the water and it moves every frame. Asking
/// the first one again each time is seventy thousand faces put through
/// `along_it` sixty four samples apiece, which is what the first build did
/// and is most of why a frame took a second.
pub fn water_mesh(water: &blitzkit::water::Water, cut: &[u32]) -> blitzkit::mesh::MeshData {
    let whole = water.surface();
    let mut out = blitzkit::mesh::MeshData::new(whole.vertices, cut.to_vec());

    // **Dropped onto the field's own ground and left flat**, which is what
    // `ribboned` does and what `village::path_mesh` does with the path. The
    // pond carries its water onto the ball because it sits a few metres
    // from the middle of the field, where the ball has barely fallen away;
    // this runs out to thirty four and the fall there is seventeen
    // centimetres, which is three times the depth of the water.
    for vertex in &mut out.vertices {
        vertex.position[1] -= crate::field::DROP;
    }

    out
}

/// The banks, as one ribbon running from the bed up through the waterline to
/// the far side of the verge, on both sides at once.
///
/// **One mesh and not two.** The two banks are one surface with the water
/// laid in the middle of it, and built as two they would meet at the bed
/// along a seam that no amount of care keeps closed.
///
/// `d` runs from the far side of one verge, through the bed, to the far side
/// of the other, so the section is walked out and back. The bed itself is
/// where the two meet and is one row of vertices, not two.
pub fn bank_mesh(reaches: f32) -> blitzkit::mesh::MeshData {
    ribboned(reaches, (shore(), VERGE), ACROSS)
}

/// The silt under the water, from the middle of the bed out to the
/// waterline.
///
/// **Its own mesh, and the first build did without it.** The argument was
/// that a brook this size has no bowl to put a bed in, so the bank could be
/// one surface and one picture. What that gave was a channel whose floor was
/// the field's own grass, and `aim::FIELD_WATER` is 0.86 through: five
/// centimetres of translucent water over grass is grass. The pond's own
/// water is six centimetres deep over its bed and reads as water because
/// what is under it is silt. Depth was never what made it read.
pub fn bed_mesh(reaches: f32) -> blitzkit::mesh::MeshData {
    ribboned(reaches, (-BANK_IN - 2.0, shore()), 3)
}

/// The berm either side, which is the ground falling back to the field.
///
/// Its own mesh because it wears the field's own grass and the bank wears
/// stone and silt, and a mesh takes one picture.
pub fn berm_mesh(reaches: f32) -> blitzkit::mesh::MeshData {
    ribboned(reaches, (VERGE, VERGE + BERM), 4)
}

/// The ribbon, as rows across the brook laid along its run.
///
/// **One strip across the whole width, and `d` read off the distance out
/// rather than the other way about.** The first build stepped `d` from the
/// bed to the verge and worked out where that stood, which put the bed at
/// the outside of the ribbon and the verge down the middle: a grassy ridge
/// along the line with the water buried under it. Out is the thing that
/// runs evenly across a strip; the section is a function of it.
///
/// `sides` is how far out in `d` the strip goes, as a pair: the bank runs
/// from the middle of the bed out to the verge, and the berm picks up at the
/// verge and runs to the far side.
fn ribboned(reaches: f32, sides: (f32, f32), steps: usize) -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::Vertex;

    let (inner, outer) = sides;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // **One side at a time, each laid from the middle outward, and the
    // winding turned over for the one that runs the other way.** Laid as a
    // single strip across both banks it comes out inside out on one of
    // them, because the two halves walk opposite ways across the run and
    // the same order of corners is a different facing on each. That is the
    // fault that had the whole brook drawn and none of it visible, and it
    // reads as nothing at all rather than as half of something.
    for side in [-1.0f32, 1.0] {
        let first = vertices.len() as u32;

        for n in 0..=ALONG {
            let on = n as f32 / ALONG as f32;
            let middle = at(reaches, on);
            let (_, across) = heads(reaches, on);
            let edge = lip(reaches, on);

            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                // how far out from the middle of the water this row lies,
                // and where that is on the section, whose nought is the lip
                let d = inner + (outer - inner) * t;
                let out = (edge + d.max(-edge)) * side;
                let by = 0.05;
                let rise = (section(d + by) - section(d - by)) / (by * 2.0) * -side;
                // **Flat, the way `village::path_mesh` lays the path.** The
                // ball is drawn curved and a mesh is bent onto it where it
                // is drawn, so a mesh that curves itself as well is sunk
                // twice: at the far end of this run that is seventeen
                // centimetres down, which is three times the depth of the
                // water and buried the whole brook in the field with only
                // the tops of its banks showing.
                let spot = middle + across * out + Vec3::Y * (section(d) - crate::field::DROP);
                let normal = (across * -rise + Vec3::Y).normalize();

                vertices.push(Vertex::new(
                    [spot.x, spot.y, spot.z],
                    [normal.x, normal.y, normal.z],
                    [spot.x / crate::field::TILE, spot.z / crate::field::TILE],
                ));
            }
        }

        let wide = steps + 1;

        for n in 0..ALONG {
            for step in 0..steps {
                let (near, far) = (n * wide, (n + 1) * wide);
                let (a, b, c, d) = (
                    first + (near + step) as u32,
                    first + (near + step + 1) as u32,
                    first + (far + step + 1) as u32,
                    first + (far + step) as u32,
                );

                // **The pond's order with its two axes swapped back.** Its
                // ring runs round before it runs outward and this one runs
                // along before it runs across, so copying its corners
                // straight over turns every face away from the sky and the
                // whole ribbon is drawn nowhere at all.
                if side < 0.0 {
                    indices.extend_from_slice(&[a, c, b, a, d, c]);
                } else {
                    indices.extend_from_slice(&[a, b, c, a, c, d]);
                }
            }
        }
    }

    blitzkit::mesh::MeshData::new(vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0294: the way to the village goes through it, once.
    ///
    /// **Asked as the path getting wet, and as getting wet once**, which is
    /// the only form of the question a brook lying alongside the path
    /// cannot pass. A run parallel to the path and a metre off it clears
    /// every test about distance and is a towpath.
    #[test]
    fn the_way_to_the_village_goes_through_it() {
        let reaches = reaches();
        let wet: Vec<f32> = (0..=400)
            .map(|n| n as f32 / 400.0)
            .filter(|on| inside(reaches, crate::village::path_at(reaches, *on), shore()))
            .collect();

        assert!(!wet.is_empty(), "the way there never gets into the water");

        let (first, last) = (wet[0], wet[wet.len() - 1]);
        let walked = (last - first)
            * crate::village::path_at(reaches, 0.0).distance(crate::village::path_at(reaches, 1.0));

        println!(
            "the way there is wet from {:.3} to {:.3} of its run, which is \
             {:.1} metres",
            first, last, walked
        );
        assert!(
            walked < 12.0,
            "the way there is in the water for {:.1} metres, which is a \
             towpath and not a crossing",
            walked
        );
        assert!(
            crossing(reaches).is_some(),
            "the two lines never meet, so there is nowhere to stand a bridge"
        );
    }

    /// Spec 0294: it runs in open field the whole way.
    ///
    /// **Asked of the whole width it disturbs and at every step**, not of
    /// the middle line: a brook whose middle misses a cabin by a metre still
    /// has its far bank under the floor. Four things bracket this strip and
    /// all four are asked, because a run that clears one by swinging wide
    /// fouls the next.
    #[test]
    fn it_runs_in_open_field_the_whole_way() {
        let reaches = reaches();
        let wall = crate::field::starts(reaches);

        for n in 0..=ALONG {
            let on = n as f32 / ALONG as f32;
            let at = at(reaches, on);
            let out = half(reaches, on) + SPREADS;

            for turn in 0..8 {
                let about = turn as f32 / 8.0 * std::f32::consts::TAU;
                let edge = at + vec3(about.cos(), 0.0, about.sin()) * out;
                let named = |what: &str| {
                    format!(
                        "at {:.2} of its run the brook reaches {:?}, which is {}",
                        on, edge, what
                    )
                };

                assert!(
                    !crate::village::shades(reaches, edge),
                    "{}",
                    named("in the village")
                );
                assert!(
                    !crate::bridge::shades(reaches, edge, 1.0),
                    "{}",
                    named("under Heimdall's bridge")
                );
                assert!(
                    !crate::pond::crowds(reaches, edge, 1.0),
                    "{}",
                    named("in the pond")
                );
                assert!(
                    edge.x < wall,
                    "{}",
                    named(&format!(
                        "under the building, whose west wall is at {:.2}",
                        wall
                    ))
                );
            }
        }
    }

    /// Spec 0294: the water closes at both ends rather than stopping.
    #[test]
    fn it_rises_and_sinks_rather_than_being_cut_off() {
        let reaches = reaches();

        assert_eq!(half(reaches, 0.0), 0.0);
        assert_eq!(half(reaches, 1.0), 0.0);
        assert!(
            half(reaches, 0.5) > HALF - HALF_WANDER,
            "the brook is only {:.2} wide at its middle",
            half(reaches, 0.5)
        );

        // **Asked of `closes` and not of `half`**, which carries the
        // width's own wander on top of it: the wander is what stops the
        // brook being a ditch and it is not monotone, so a monotone claim
        // about the two of them together is a claim about the wrong one.
        let mut was = 0.0;

        for n in 0..=60 {
            let on = n as f32 / 60.0 * SOAK;
            let now = closes(on);

            assert!(
                now >= was - 1e-6,
                "the soak goes {:.3} to {:.3} between here and {:.3} of the run",
                was,
                now,
                on
            );
            was = now;
        }

        for n in 0..=20 {
            let on = SOAK + (1.0 - SOAK * 2.0) * n as f32 / 20.0;

            assert!(
                (closes(on) - 1.0).abs() < 1e-6,
                "the brook is still closing at {:.2} of its run, which is \
                 past the soak",
                on
            );
        }
    }

    /// Spec 0294: the water's edge is where the bank is as high as the
    /// water, and nothing says it twice.    /// Spec 0294: the brook is laid flat, the way the path is.
    ///
    /// **The fault this holds shut cost the whole first build.** Every
    /// surface here went through `world::placed`, which carries a point
    /// onto the ball. The drawn ground is the ball, and a mesh is already
    /// bent onto it where it is drawn, so carrying it in the builder as
    /// well sinks it twice: at the far end of this run that is seventeen
    /// centimetres, against water five centimetres deep. The whole brook
    /// was buried in the field with the tops of its banks showing, and
    /// every render looked like a stripe of different grass.
    ///
    /// Asked as the lip standing the same height at both ends, which is
    /// what a doubly carried mesh cannot do: the fall is nought in the
    /// middle of the field and grows with the square of the distance out.
    #[test]
    fn it_is_laid_flat_the_way_the_path_is() {
        let reaches = reaches();
        let bank = bank_mesh(reaches);
        let lip = section(0.0) - crate::field::DROP;
        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);

        for vertex in &bank.vertices {
            lowest = lowest.min(vertex.position[1]);
            highest = highest.max(vertex.position[1]);
        }

        assert!(
            (highest - lip).abs() < 0.001,
            "the top of the bank is {:.3} where the lip is {:.3}, so the ribbon is carried \
             onto the ball as well as drawn on it",
            highest,
            lip
        );
        assert!(
            (lowest - (section(shore()) - crate::field::DROP)).abs() < 0.001,
            "the foot of the bank is {:.3} where the waterline is {:.3}",
            lowest,
            section(shore()) - crate::field::DROP
        );
    }

    #[test]
    fn the_shore_is_where_the_bank_meets_the_water() {
        let edge = shore();

        assert!(
            (section(edge) - UP).abs() < 0.002,
            "the bank is {:.3} high at the shore and the water stands at {:.3}",
            section(edge),
            UP
        );
        assert!(
            edge > -BANK_IN && edge < 0.0,
            "the shore is at {:.2}, which is not on the bank at all",
            edge
        );
    }

    /// Spec 0294: the ground stands higher at the lip than out in the field,
    /// and is back to the field by the far side of the berm.
    ///
    /// Spec 0139's own finding, held here because this is the second thing
    /// built on it and the first one's test does not cover this one.
    #[test]
    fn what_goes_down_is_the_water_and_what_comes_up_is_the_land() {
        assert!(section(0.0) > section(-BANK_IN), "the lip is not raised");
        assert_eq!(section(0.0), RIM_UP);
        assert!(
            section(VERGE + BERM) < 0.001,
            "the berm is still {:.3} high where the field starts again",
            section(VERGE + BERM)
        );
    }
}
