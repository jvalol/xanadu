//! A roof's courses, cut into pieces. Spec 0068.
//!
//! **Because a course in one piece is a plank.** A course that runs the whole
//! length of a building has no vertical joint anywhere in it, and an unbroken
//! band is what a sawn board looks like however many of them you stack. What
//! says shingle, or sod, is the short joints between one piece and the next,
//! staggered course to course so they never line up into a seam running up
//! the pitch.
//!
//! Here rather than in either roof, because the village is shingled and the
//! steading is turfed and the cutting is the same cutting. Two copies of this
//! is two copies that drift, which is the fault this building has written
//! down under six other names.

/// One course cut across a roof, each piece as (where its middle sits along
/// the roof, how long it is).
///
/// `long` is the whole roof end to end, `piece` is about how wide one piece
/// wants to be, `gap` is the joint between two, and `course` is which course
/// up the slope this is, which is all the stagger runs on.
///
/// **The stagger leaves a sliver at the near end**, and it gets a piece of
/// its own. Dropped, it is a notch out of every other course at one gable.
pub fn coursed(long: f32, piece: f32, gap: f32, course: usize) -> Vec<(f32, f32)> {
    let across = ((long / piece).round() as usize).max(2);
    let step = long / across as f32;
    let shift = if course.is_multiple_of(2) {
        0.0
    } else {
        step * 0.5
    };
    let mut out = Vec::new();

    if shift > gap {
        out.push(((shift - long) * 0.5, shift - gap));
    }

    for n in 0..across {
        let from = (n as f32 * step + shift - long * 0.5).max(-long * 0.5);
        let to = ((n as f32 + 1.0) * step + shift - long * 0.5).min(long * 0.5);

        if to - from > gap {
            out.push(((from + to) * 0.5, to - from - gap));
        }
    }

    out
}

/// The widest hole a roof's courses leave up the pitch, in metres. A lap
/// comes back negative.
///
/// **Here, because two roofs are laid and one of them is cut by the same
/// code.** The village is shingled and the steading is turfed and both had
/// the same hole in them for the same reason, so the question of whether a
/// roof has one is asked in one place.
///
/// **Course against course and not piece against piece.** The first build
/// of this paired a piece with the piece above it at the same place across
/// the roof, and [`coursed`] staggers every other course by half a piece,
/// so there is no such piece: what it found instead was two courses apart
/// and it called a roof with no hole in it a roof with a hole half a course
/// wide. Whether a course laps the one above it is a question about the
/// slope alone, so the pieces are reduced to the courses they belong to
/// first.
///
/// Takes what `village::shingling` and `valhalla::turfing` give: where a
/// course sits, how big it is, its lean, and its tone.
///
/// **Read by tests and not by the game**, which lays the roofs rather than
/// measuring them.
#[cfg(test)]
pub fn worst_gap_up_the_pitch(courses: &[(glam::Vec3, glam::Vec3, f32, f32)]) -> f32 {
    let mut worst = f32::MIN;

    for pitch in [true, false] {
        // one entry a course, since every piece of a course sits at the
        // same place up the slope and is the same length
        let mut up: Vec<(glam::Vec3, f32)> = Vec::new();

        for (at, size, lean, _) in courses {
            if (*lean >= 0.0) != pitch {
                continue;
            }

            if !up.iter().any(|(one, _)| (one.y - at.y).abs() < 1e-4) {
                up.push((*at, size.x));
            }
        }

        up.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));

        for pair in up.windows(2) {
            let ((at, long), (next, its_long)) = (pair[0], pair[1]);
            let apart = (next.x - at.x).hypot(next.y - at.y);

            worst = worst.max(apart - (long + its_long) * 0.5);
        }
    }

    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: f32 = 9.36;
    const PIECE: f32 = 0.8;
    const GAP: f32 = 0.06;

    /// The pieces cover the roof and none of them runs off it.
    #[test]
    fn a_course_covers_its_roof_and_no_more() {
        for course in 0..6 {
            let pieces = coursed(LONG, PIECE, GAP, course);
            let ends = |(at, long): &(f32, f32)| (at - long * 0.5, at + long * 0.5);

            assert!(pieces.len() > 1, "course {} is one piece", course);

            for one in pieces.iter() {
                let (from, to) = ends(one);

                assert!(
                    from >= -LONG * 0.5 - 1e-3 && to <= LONG * 0.5 + 1e-3,
                    "a piece runs from {:.3} to {:.3} on a roof {:.3} long",
                    from,
                    to,
                    LONG
                );
            }

            // and the gaps between them are gaps rather than holes
            let mut sorted: Vec<(f32, f32)> = pieces.iter().map(ends).collect();
            sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

            // half a joint in from either gable, which is what keeps a
            // piece's end face out of the pitch's own end plane
            assert!(
                (sorted[0].0 + LONG * 0.5 - GAP * 0.5).abs() < 1e-3,
                "the first piece starts at {:.3} and the roof starts at {:.3}",
                sorted[0].0,
                -LONG * 0.5
            );
            assert!(
                (sorted[sorted.len() - 1].1 - LONG * 0.5 + GAP * 0.5).abs() < 1e-3,
                "the last piece ends at {:.3} and the roof ends at {:.3}",
                sorted[sorted.len() - 1].1,
                LONG * 0.5
            );

            for pair in sorted.windows(2) {
                assert!(
                    (pair[1].0 - pair[0].1 - GAP).abs() < 1e-3,
                    "two pieces are {:.3} apart and the joint is {:.3}",
                    pair[1].0 - pair[0].1,
                    GAP
                );
            }
        }
    }

    /// And no joint sits on the one in the course below it.
    #[test]
    fn the_joints_are_staggered_course_to_course() {
        let joints = |course: usize| -> Vec<f32> {
            coursed(LONG, PIECE, GAP, course)
                .into_iter()
                .flat_map(|(at, long)| [at - long * 0.5 - GAP * 0.5, at + long * 0.5 + GAP * 0.5])
                // the ends of the roof are its edge rather than a joint in it
                .filter(|z| (z.abs() - LONG * 0.5).abs() > GAP)
                .collect()
        };

        for course in 0..5 {
            for over in joints(course + 1).iter() {
                for under in joints(course).iter() {
                    assert!(
                        (over - under).abs() > GAP,
                        "a joint at {:.3} sits on the one at {:.3} below it",
                        over,
                        under
                    );
                }
            }
        }
    }
}
