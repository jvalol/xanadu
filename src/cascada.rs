//! cascada, which is a toy and had a cabinet. Spec 0006.
//!
//! Stand dominoes up on a floor wherever you like, push the first one, and the
//! number at the end is how many fell. There is nothing to win and nothing to
//! lose, which is the whole of what separates the nook from the hall. It had a
//! cabinet in the hall for the same reason everything else does, which is that
//! it is a repo under `games`, and that was the only reason.
//!
//! It is the one toy in the nook that opens a window. The other five are worked
//! where they stand because a bench is enough room for them. This one is not: a
//! domino run wants a floor and wants you to put every domino exactly where you
//! want it, and four arrow keys at a bench cannot do that. So the bench is what
//! it is and the window is where you do it, which is also the honest reading of
//! a toy that already has a repo, a spec folder and a readme of its own.
//!
//! The dominoes on the bench do nothing. They are a picture of the toy, the way
//! a cabinet's screen is a picture of the game, and the first of them is leaning
//! into the second because that is the only part of a domino run anybody needs
//! explaining.

use glam::{vec3, Vec3};

/// What the bench is called, which is what the room says when you look at it.
pub const NAME: &str = "cascada";

/// How much of the nook's length its bench takes.
pub const LONG: f32 = 1.1;

/// A domino: wide across the run, tall, and thin the way it falls, which is
/// along the run.
///
/// Which axis is the thin one is the whole of whether this is a domino run or
/// eleven dominoes in a row. Thin across the run they stand with their faces
/// to you and fall sideways into nothing, and it looks right from beside the
/// bench, because from beside a real run you see edges and not faces.
pub const DOMINO: Vec3 = vec3(0.042, 0.082, 0.016);

/// How many stand on the bench, and how far apart along the run.
///
/// Closer than a domino is tall, which is cascada's own rule and the one thing
/// its readme spends its words on: too far and a falling one lands short of the
/// next, too close and it has nowhere to swing before it meets it.
pub const STANDING: usize = 11;
pub const APART: f32 = 0.062;

/// How far the run bends off straight, and how far over the first one is.
///
/// The bend is paid for in spacing and it is not cheap. `APART` is the step
/// along the run and the gap between two dominoes is that step times the arc,
/// so a curve steep enough to look laid by hand pushes them further apart than
/// the number says. At 0.1 the gap came out 0.085 against a domino 0.082 tall,
/// which in cascada is a run that stops. At 0.06 it is 0.073.
pub const BEND: f32 = 0.06;
pub const TIPPED: f32 = 0.5;

/// How a domino standing here is turned, given its yaw and how far over it is.
///
/// The lean goes on inside the yaw, so it tips along the run rather than across
/// it. Which sign of the lean is forwards is not worth arguing about from the
/// handedness of a quaternion: [`tops_at`] says where the top of it ends up and
/// a test reads that.
pub fn stood(turn: f32, lean: f32) -> glam::Quat {
    glam::Quat::from_rotation_y(turn) * glam::Quat::from_rotation_x(lean)
}

/// Where the top of one ends up, and how far its middle drops getting there.
///
/// A domino going over pivots on an edge, so it sits lower than one standing up
/// and leans from there.
pub fn tops_at(at: Vec3, turn: f32, lean: f32) -> (Vec3, f32) {
    let drop = DOMINO.y * 0.5 * (1.0 - lean.cos());
    let middle = at - Vec3::Y * drop;

    (
        middle + stood(turn, lean) * (Vec3::Y * DOMINO.y * 0.5),
        drop,
    )
}

/// Where each domino stands on the bench top, how it is turned, and how far it
/// is over.
///
/// A curve rather than a line, because a line of dominoes is a picture of a
/// row and a curve is a picture of somebody having laid them.
pub fn laid() -> Vec<(Vec3, f32, f32)> {
    let last = (STANDING - 1) as f32;
    let spots: Vec<Vec3> = (0..STANDING)
        .map(|n| {
            let along = (n as f32 - last * 0.5) * APART;
            let across = BEND * (along / (last * APART) * std::f32::consts::TAU).sin();

            vec3(across, DOMINO.y * 0.5, along)
        })
        .collect();

    (0..STANDING)
        .map(|n| {
            // turned to face the one in front of it rather than along the curve
            // it is standing on. Those are not the same thing: the tangent where
            // a domino stands and the line to the next one are a few degrees
            // apart on any curve, and what a domino has to fall onto is the next
            // one. The last stands the way the one behind it points.
            let (from, to) = if n + 1 < STANDING {
                (n, n + 1)
            } else {
                (n - 1, n)
            };
            let way = spots[to] - spots[from];

            (
                spots[n],
                way.x.atan2(way.z),
                if n == 0 { TIPPED } else { 0.0 },
            )
        })
        .collect()
}

/// How big a drawn face is, and the blank strip under it for the four
/// narrow sides to wear.
///
/// **A picture of a tile, drawn here and not borrowed.** `pips.rs` in
/// the game draws the same thing and draws it better: all twenty-eight
/// of a double six set, at twice this, with a `worn_by` that keeps a
/// domino in the same face every time the figure is laid. None of that
/// can come over. The arcade does not link a game in, by the decision
/// its own notes open with, so what crosses from `games/cascada` to
/// here is a binary and a name. What is here is the bench's eleven, at
/// the size a four centimetre tile on a bench is ever seen at.
///
/// The blank strip is not a nicety. A cube hands every face the whole
/// texture, so without somewhere plain to point the narrow sides at,
/// the edges of a tile come out wearing stretched spots, which is this
/// building's oldest fault wearing a new hat.
pub const PIP_WIDE: u32 = 96;
pub const PIP_TALL: u32 = 192;
pub const PIP_BLANK: u32 = 12;

/// The ivory of a tile, the near black of a spot, and the bar between
/// its halves.
const IVORY: [u8; 3] = [235, 231, 219];
const SPOT: [u8; 3] = [38, 34, 30];
const BAR: [u8; 3] = [168, 162, 148];

/// How wide a spot is and how far the arrangement is held off the edge,
/// as fractions of a half.
const SPOT_ACROSS: f32 = 0.15;
const PIP_EDGE: f32 = 0.22;

/// The highest count on a half, so a set is every pair up to it.
pub const MOST: u8 = 6;

/// Which faces the eleven on the bench wear.
///
/// **Spread through the set rather than taken off the top of it.** The
/// set is counted out from the double blank up, so the first eleven of
/// it are the first eleven low tiles and the leading domino, which is
/// the one lying over and the one anybody looks at, would be blank on
/// both halves. Stepping through the whole set instead gives the run
/// doubles, sixes and a lead with something on it, for one line and no
/// list to keep.
pub fn wearing() -> Vec<(u8, u8)> {
    let set: Vec<(u8, u8)> = (0..=MOST)
        .flat_map(|high| (0..=high).map(move |low| (high, low)))
        .collect();

    (0..STANDING)
        .map(|n| set[(n * set.len() + set.len() / 2) / STANDING])
        .collect()
}

/// Where the spots of a count sit inside a half, as fractions of it.
///
/// A real tile's arrangement: the odd counts carry a middle spot and
/// the even ones do not, and the rest is corners and sides.
pub fn spots(count: u8) -> Vec<(f32, f32)> {
    let (near, far, mid) = (PIP_EDGE, 1.0 - PIP_EDGE, 0.5);
    let corners = [(near, near), (far, far), (far, near), (near, far)];

    let mut out = Vec::new();

    match count {
        0 => {}
        1 => out.push((mid, mid)),
        2 => out.extend([corners[0], corners[1]]),
        3 => out.extend([corners[0], (mid, mid), corners[1]]),
        4 => out.extend(corners),
        5 => {
            out.extend(corners);
            out.push((mid, mid));
        }
        _ => {
            out.extend(corners);
            out.extend([(near, mid), (far, mid)]);
        }
    }

    out
}

/// A tile drawn as pixels: the high half above, the low below, the bar
/// across, and the blank strip under both.
pub fn face(high: u8, low: u8) -> Vec<u8> {
    let mut pixels = vec![0u8; (PIP_WIDE * (PIP_TALL + PIP_BLANK) * 4) as usize];
    let radius = SPOT_ACROSS * PIP_WIDE as f32;
    let half = PIP_TALL / 2;

    for down in 0..PIP_TALL + PIP_BLANK {
        for across in 0..PIP_WIDE {
            let colour = if down >= PIP_TALL {
                IVORY
            } else if down.abs_diff(half) < 2 {
                BAR
            } else {
                let count = match down < half {
                    true => high,
                    false => low,
                };
                let into = match down < half {
                    true => down,
                    false => down - half,
                };
                let at = (across as f32 + 0.5, into as f32 + 0.5);
                let inked = spots(count).into_iter().any(|(u, v)| {
                    let middle = (u * PIP_WIDE as f32, v * half as f32);

                    (at.0 - middle.0).hypot(at.1 - middle.1) < radius
                });

                match inked {
                    true => SPOT,
                    false => IVORY,
                }
            };

            let at = ((down * PIP_WIDE + across) * 4) as usize;

            pixels[at..at + 3].copy_from_slice(&colour);
            pixels[at + 3] = 255;
        }
    }

    pixels
}

/// The eleven, ready for the renderer.
pub fn tiles() -> Vec<blitzkit::texture::TextureData> {
    wearing()
        .into_iter()
        .map(|(high, low)| {
            blitzkit::texture::TextureData::from_pixels(
                PIP_WIDE,
                PIP_TALL + PIP_BLANK,
                face(high, low),
            )
        })
        .collect()
}

/// A cube wearing the drawn face on its two wide sides and the blank
/// strip on the four narrow ones.
///
/// **Thin along z here, where the game's is thin along x.** [`DOMINO`]
/// is wide across the run and thin along it, and the run goes down z,
/// so the faces that carry a picture are the ones at z of a half.
pub fn tile_mesh() -> blitzkit::mesh::MeshData {
    use blitzkit::mesh::{MeshData, Vertex};

    let drawn = PIP_TALL as f32 / (PIP_TALL + PIP_BLANK) as f32;
    let blank = [
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, drawn + 0.001],
        [0.0, drawn + 0.001],
    ];
    let shown = [[0.0, drawn], [1.0, drawn], [1.0, 0.0], [0.0, 0.0]];

    let faces: [([f32; 3], [[f32; 3]; 4], bool); 6] = [
        // the two that carry a face
        (
            [0.0, 0.0, 1.0],
            [
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
            true,
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
            ],
            true,
        ),
        // and the four narrow ones
        (
            [1.0, 0.0, 0.0],
            [
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
            ],
            false,
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [-0.5, 0.5, -0.5],
            ],
            false,
        ),
        (
            [0.0, 1.0, 0.0],
            [
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
            false,
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
            ],
            false,
        ),
    ];

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for (normal, corners, shows) in faces {
        let first = vertices.len() as u32;
        let uv = match shows {
            true => shown,
            false => blank,
        };

        for (corner, at) in corners.iter().zip(uv.iter()) {
            vertices.push(Vertex::new(*corner, normal, *at));
        }

        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    MeshData::new(vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four narrow sides wear the blank strip and the two wide ones
    /// wear the face.
    ///
    /// Jake, at the table: *the cascada table should add those dots to
    /// the dominoes.* They were eleven plain pale boxes.
    ///
    /// **The fault a drawn face brings with it** is the one this
    /// building keeps finding: `MeshData::cube` hands every side the
    /// whole texture, so a tile on a plain cube wears its spots
    /// stretched down all four edges. The strip of plain ivory under
    /// the picture is where the narrow sides are pointed instead, and
    /// what could go wrong is pointing them at the picture.
    ///
    /// Read off the mesh rather than off the numbers it was built
    /// from, because the fault is in which `uv` went on which face.
    ///
    /// Its control is the two swapped.
    #[test]
    fn only_a_dominos_wide_sides_wear_the_face() {
        let mesh = tile_mesh();
        let drawn = PIP_TALL as f32 / (PIP_TALL + PIP_BLANK) as f32;
        let mut wide = 0;

        for corners in mesh.indices.chunks(6) {
            let one = &mesh.vertices[corners[0] as usize];
            let shows = one.normal[2].abs() > 0.5;
            let vs: Vec<f32> = corners
                .iter()
                .map(|at| mesh.vertices[*at as usize].uv[1])
                .collect();
            let (low, high) = vs
                .iter()
                .fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));

            match shows {
                true => {
                    wide += 1;

                    assert!(
                        low < 0.001 && (high - drawn).abs() < 0.001,
                        "a wide side wears {:.3} to {:.3} where the picture \
                         is nought to {:.3}",
                        low,
                        high,
                        drawn
                    );
                }
                false => assert!(
                    low > drawn,
                    "a narrow side with normal {:?} wears the picture from \
                     {:.3}, which is spots stretched down an edge",
                    one.normal,
                    low
                ),
            }
        }

        assert_eq!(wide, 2, "a domino has {} wide sides", wide / 2);
    }

    /// A count has that many spots, laid out the way a tile lays them.
    ///
    /// **Not a picture of the arrangement**, which is a thing only an
    /// eye can judge. What a test can hold is that nought is blank, six
    /// is six, no two sit on each other, and none of them is drawn over
    /// an edge.
    ///
    /// And that the eleven are eleven: spread through the set rather
    /// than taken off the top of it, so the one lying over is not the
    /// double blank.
    ///
    /// Its controls are the arrangement's own `match` given a count it
    /// does not cover, and `wearing` taking the first eleven.
    #[test]
    fn a_count_is_as_many_spots_as_it_says() {
        for count in 0..=MOST {
            let laid = spots(count);

            assert_eq!(
                laid.len(),
                count as usize,
                "a {} carries {} spots",
                count,
                laid.len()
            );

            for (n, (u, v)) in laid.iter().enumerate() {
                assert!(
                    *u > PIP_EDGE - 0.001
                        && *u < 1.0 - PIP_EDGE + 0.001
                        && *v > PIP_EDGE - 0.001
                        && *v < 1.0 - PIP_EDGE + 0.001,
                    "a spot of the {} sits at {:.2},{:.2}, off the face",
                    count,
                    u,
                    v
                );

                for (other, (x, z)) in laid.iter().enumerate() {
                    assert!(
                        n == other || (u - x).hypot(v - z) > SPOT_ACROSS,
                        "two spots of the {} sit on each other",
                        count
                    );
                }
            }
        }

        let worn = wearing();

        assert_eq!(worn.len(), STANDING, "the bench is not eleven faces");
        assert!(
            worn.iter().any(|(high, _)| *high == MOST),
            "no tile on the bench carries a six, so the eleven came off \
             the low end of the set"
        );
        assert!(
            worn[0].0 > 0 || worn[0].1 > 0,
            "the one lying over is the double blank"
        );
    }

    /// Spec 0006: they stand on the bench and none of them hangs off it.
    #[test]
    fn they_all_stand_on_the_bench() {
        let bench = crate::room::BENCH_WIDE;

        for (at, _, _) in laid() {
            let reach = DOMINO.x.max(DOMINO.z) * 0.5;

            assert!(
                at.x.abs() + reach < bench * 0.5,
                "a domino at {} is over the edge of a bench {} across",
                at.x,
                bench
            );
            assert!(
                at.z.abs() + reach < LONG * 0.5,
                "a domino at {} is off the end of a bench {} long",
                at.z,
                LONG
            );
            assert!(at.y > 0.0, "a domino is under the bench top");
        }
    }

    /// Spec 0006: and they are spaced the way cascada says to space them.
    ///
    /// Closer together than one is tall, or a falling domino lands short of the
    /// next and the run stops. The toy's own readme is about nothing else.
    #[test]
    fn they_are_close_enough_to_knock_each_other_over() {
        let laid = laid();

        assert_eq!(laid.len(), STANDING);
        for (n, (at, _, _)) in laid.iter().enumerate().skip(1) {
            let gap = at.distance(laid[n - 1].0);

            assert!(
                gap < DOMINO.y,
                "two are {} apart and a domino is {} tall",
                gap,
                DOMINO.y
            );
            assert!(
                gap > DOMINO.z * 2.0,
                "two are {} apart and a domino is {} thick",
                gap,
                DOMINO.z
            );
        }
    }

    /// Spec 0006: and each one falls onto the next rather than past it.
    ///
    /// The thin axis and the turn have to agree with where the run goes. They
    /// did not: a domino was thin across the run, so every one of them would
    /// have gone over sideways into nothing. From beside the bench it looked
    /// right, because from beside a real run you see edges and not faces, and
    /// this showed eleven faces and read as a curve of dominoes anyway.
    #[test]
    fn each_one_falls_onto_the_next() {
        let laid = laid();

        for (n, (at, turn, _)) in laid.iter().enumerate().take(laid.len() - 1) {
            let falls = glam::Quat::from_rotation_y(*turn) * Vec3::Z;
            let next = (laid[n + 1].0 - *at).normalize();

            assert!(
                falls.dot(next) > 0.99,
                "domino {} falls {:?} and the next one is {:?}",
                n,
                falls,
                next
            );
        }
    }

    /// Spec 0006: and it is over towards the next one, not away from it.
    #[test]
    fn the_leaning_one_leans_the_right_way() {
        let laid = laid();
        let (at, turn, lean) = laid[0];
        let (top, drop) = tops_at(at, turn, lean);

        assert!(drop > 0.0, "a domino going over does not pivot on an edge");
        assert!(
            top.distance(laid[1].0) < at.distance(laid[1].0),
            "the top is {} from the next one and the base is {}",
            top.distance(laid[1].0),
            at.distance(laid[1].0)
        );
        // and the ones behind it stand up
        let (upright, _) = tops_at(laid[4].0, laid[4].1, laid[4].2);
        assert!((upright.x - laid[4].0.x).abs() < 1e-5);
        assert!((upright.z - laid[4].0.z).abs() < 1e-5);
    }

    /// Spec 0006: the first one is over, because that is the part that needs
    /// explaining.
    #[test]
    fn the_first_one_is_leaning() {
        let laid = laid();

        assert!(laid[0].2 > 0.1, "nothing on the bench says to push it");
        assert!(
            laid[1..].iter().all(|(_, _, lean)| *lean == 0.0),
            "the run has already gone over"
        );
    }
}
