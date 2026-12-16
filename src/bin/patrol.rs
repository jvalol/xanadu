//! Reads the frames of a walk as they are drawn and says which of them
//! are worth looking at. Spec 0049.
//!
//! Jake, 2026-12-16: *this new script could be an opportunity for you to
//! identify glitches and fix them faster than i can, things like
//! stippling in unexpected corners.* `./walk-the-trail` already drives
//! the camera through every room in the building. This reads what that
//! draws, so the walk looks for faults as well as demonstrating that it
//! works.
//!
//! **It reports a ranking and not a verdict.** Both measures below are
//! heuristics: a lit window is sky, a pool's caustics are speckle, and a
//! threshold picked before anybody had seen the numbers would be a number
//! invented to look like a standard. So it sorts the walk by each measure
//! and hands back the worst few with their pictures and the pose each was
//! taken at. Jake looks at ten frames instead of walking the building.
//! That is also why nothing here is in `check-all`.
//!
//! **A bin and not part of the arcade**, because the arcade has no
//! library to share: `src/main.rs` is a binary, so this cannot call
//! `noise::room_at` and does not try to. Everything it knows comes off
//! the `--where` line the game already prints, which is why the sky test
//! below asks about height rather than about which room you are in.

use std::io::Read;

/// Frames a second the engine draws with no window, per
/// `blitzkit::PICTURE_STEP`. Written here because a bin cannot reach it:
/// it is private to the engine, and a run whose step disagreed would put
/// the poses out by the drift between the two.
const A_SECOND: usize = 60;

/// How often the game's `--where` line is printed, in seconds. Spec
/// 0013's readout: `self.said >= 0.5`.
const SAYS_WHERE: f32 = 0.5;

/// How far apart two channels are before the pixel between them counts as
/// a spike, which is the engine's own tolerance for one pixel differing.
const CHANNEL: i32 = blitzkit::picture::CHANNEL;

/// How blue a pixel has to be over its other two channels to read as
/// sky, and how much blue it has to have at all.
///
/// The arcade indoors is browns, greys and greens, and the two things
/// that put real blue on screen are the sky and the baths. Measured off
/// the frame Jake caught on 2026-12-16 and the frame the first full walk
/// put under it: the sky through the cellar's door is 29,32,94, the strip
/// under its threshold 36,34,90 and the cloud in its pane 153,176,214,
/// while the baths' water is 13,48,78, its walls 26,29,66 and its ceiling
/// 10,21,45. Both tests are wanted: the water is teal and fails the
/// first, and the walls are navy and fail the second.
///
/// **Which is a rule fitted to six pixels at one hour of one day**, and
/// the reason nothing here is a gate. It sorts a walk; it does not
/// decide anything.
const BLUE_BY: i32 = 24;
const BLUE_AT: i32 = 85;

/// How many of the worst to hand back for each measure.
const WORST: usize = 10;

/// One frame's reading, with where the body was when it was drawn.
struct Looked {
    speckle: f32,
    sky: f32,
    pose: String,
    under: bool,
    kept: std::path::PathBuf,
}

fn main() {
    let mut size = (0usize, 0usize);
    let mut every = A_SECOND;
    let mut poses = String::new();
    let mut keep = std::path::PathBuf::from(".");
    let said: Vec<String> = std::env::args().collect();

    for at in 1..said.len() {
        let next = said.get(at + 1).cloned().unwrap_or_default();

        match said[at].as_str() {
            "--size" => {
                let mut halves = next.split('x');
                size.0 = halves.next().unwrap_or("0").parse().unwrap_or(0);
                size.1 = halves.next().unwrap_or("0").parse().unwrap_or(0);
            }
            "--every" => every = next.parse().unwrap_or(A_SECOND),
            "--poses" => poses = next,
            "--keep" => keep = std::path::PathBuf::from(next),
            _ => {}
        }
    }

    if size.0 == 0 || size.1 == 0 {
        eprintln!("patrol: --size <wide>x<tall>, as ./xanadu --film-size says");
        std::process::exit(2);
    }

    let _ = std::fs::create_dir_all(&keep);

    let mut each: Vec<Looked> = Vec::new();
    let mut pixels = vec![0u8; size.0 * size.1 * 4];
    let mut frame = 0usize;
    let mut input = std::io::stdin().lock();

    while input.read_exact(&mut pixels).is_ok() {
        if frame.is_multiple_of(every) {
            // written as it goes and thinned at the end, because which
            // frames are worth keeping is only known once the whole walk
            // has been read and holding it in hand is forty-six gigabytes
            let at = keep.join(format!("frame-{:05}.png", frame));
            let picture = blitzkit::renderer::Picture {
                width: size.0 as u32,
                height: size.1 as u32,
                pixels: pixels.clone(),
            };

            if let Err(why) = blitzkit::picture::save(&picture, &at) {
                eprintln!("patrol: {}", why);
            }

            each.push(Looked {
                speckle: speckled(&pixels, size),
                sky: blued(&pixels),
                under: false,
                pose: String::new(),
                kept: at,
            });
        }

        frame += 1;
    }

    if each.is_empty() {
        eprintln!("patrol: no frames came through. Is the game writing to the same place?");
        std::process::exit(2);
    }

    // **The readout read now and not before.** Both ends of this run at
    // the same time: the game writes the line as it walks, so a patrol
    // that opened the file first read an empty one and every picture came
    // back with no place on it.
    //
    // Each line is half a second of the same walk, so the nth stands for
    // the frame at `(n + 1) * SAYS_WHERE` seconds.
    let poses = std::fs::read_to_string(&poses).unwrap_or_default();
    let walked: Vec<&str> = poses
        .lines()
        .filter_map(|line| line.strip_prefix("WHERE "))
        .filter(|line| line.starts_with('-') || line.starts_with(|c: char| c.is_ascii_digit()))
        .collect();

    for (at, one) in each.iter_mut().enumerate() {
        one.pose = where_it_was(&walked, at * every);
        one.under = under_the_ground(&one.pose);
    }

    println!("{} frames drawn, {} of them read", frame, each.len());

    let mut worth_keeping: Vec<std::path::PathBuf> = Vec::new();

    worth_keeping.extend(worst_of("speckle", &each, |one| Some(one.speckle)));
    worth_keeping.extend(worst_of("sky under the ground", &each, |one| {
        one.under.then_some(one.sky)
    }));

    // and the rest thrown away, so what is left in the folder is the
    // shortlist rather than the walk
    for one in &each {
        if !worth_keeping.contains(&one.kept) {
            let _ = std::fs::remove_file(&one.kept);
        }
    }
}

/// The worst few by one measure, and which pictures they are, so the
/// caller knows what to keep.
///
/// Each line is the share, the picture, and the readout the frame was
/// drawn under, whose first seven numbers are what `./stand` takes.
fn worst_of<'a>(
    what: &str,
    each: &'a [Looked],
    measure: impl Fn(&Looked) -> Option<f32>,
) -> Vec<std::path::PathBuf> {
    let mut ranked: Vec<(f32, &'a Looked)> = each
        .iter()
        .filter_map(|one| measure(one).map(|share| (share, one)))
        .collect();

    ranked.sort_by(|one, two| two.0.total_cmp(&one.0));

    println!();
    println!(
        "## {}, worst {} of {}",
        what,
        WORST.min(ranked.len()),
        ranked.len()
    );

    if ranked.is_empty() {
        println!("nothing to rank: no frame was in a place this measure asks about");

        return Vec::new();
    }

    for (share, one) in ranked.iter().take(WORST) {
        println!("{:>7.3}%  {}", share * 100.0, one.kept.display());
        println!("         {}", one.pose);
    }

    ranked
        .iter()
        .take(WORST)
        .map(|(_, one)| one.kept.clone())
        .collect()
}

/// How much of this frame is a single pixel standing clear of both its
/// neighbours, which is what z-fighting and stippling look like.
///
/// **Along the row only.** A fight between two coplanar faces moves as you
/// do and shows up as speckle in every direction, so one axis finds it and
/// costs half as much. What this does miss is a horizontal band one pixel
/// tall, which is a different fault.
fn speckled(pixels: &[u8], size: (usize, usize)) -> f32 {
    let (wide, tall) = size;
    let mut spikes = 0usize;

    for y in 0..tall {
        let row = y * wide * 4;

        for x in 1..wide - 1 {
            let at = row + x * 4;
            let green = pixels[at + 1] as i32;
            let left = pixels[at - 4 + 1] as i32;
            let right = pixels[at + 4 + 1] as i32;

            if (green - left).abs() > CHANNEL
                && (green - right).abs() > CHANNEL
                && (green - left).signum() == (green - right).signum()
            {
                spikes += 1;
            }
        }
    }

    spikes as f32 / (wide * tall) as f32
}

/// How much of this frame is sky-coloured, by [`BLUE_BY`].
fn blued(pixels: &[u8]) -> f32 {
    let mut blue = 0usize;

    for pixel in pixels.as_chunks::<4>().0 {
        let (red, green) = (pixel[0] as i32, pixel[1] as i32);

        let blue_ = pixel[2] as i32;

        if blue_ >= BLUE_AT && blue_ - red.max(green) > BLUE_BY {
            blue += 1;
        }
    }

    blue as f32 / (pixels.len() / 4) as f32
}

/// Whether the body was below the ground when this was drawn, which is
/// the second number of the readout.
///
/// **Height rather than the room**, because the room is a word and the
/// answer to what it can see is `noise::Room::sees_the_sky`, which lives
/// in a binary this one cannot call. Below the ground is the half of that
/// question a number can answer on its own, and it holds the cellar, the
/// stair's foot and the baths, which is where sky has no business being.
fn under_the_ground(pose: &str) -> bool {
    pose.split_whitespace()
        .nth(1)
        .and_then(|said| said.parse::<f32>().ok())
        .is_some_and(|high| high < -0.5)
}

/// The readout line this frame was drawn under.
fn where_it_was(walked: &[&str], frame: usize) -> String {
    if walked.is_empty() {
        return String::new();
    }

    let seconds = frame as f32 / A_SECOND as f32;
    let at = (seconds / SAYS_WHERE).round().max(1.0) as usize - 1;

    walked[at.min(walked.len() - 1)].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of one colour, with `spikes` single pixels of another
    /// dropped into the middle of its first row.
    fn frame_of(wide: usize, tall: usize, spikes: usize) -> Vec<u8> {
        let mut pixels = vec![40u8; wide * tall * 4];

        for at in 0..spikes {
            let x = 2 + at * 2;

            pixels[x * 4 + 1] = 200;
        }

        pixels
    }

    /// **Both halves of an alternation count**, which is what eight
    /// spikes two apart come to: the eight are each clear of their
    /// neighbours, and so are the seven pixels of the old colour
    /// between them. A chequerboard is speckle whichever square you
    /// stand on.
    #[test]
    fn a_pixel_standing_clear_of_both_its_neighbours_is_speckle() {
        let pixels = frame_of(100, 10, 8);

        assert_eq!(speckled(&pixels, (100, 10)), 15.0 / 1000.0);
    }

    /// **Its control**, which is the half that matters: a wall with a
    /// gradient across it is every pixel differing from its neighbours
    /// and no pixel standing clear of both.
    #[test]
    fn a_gradient_is_not_speckle() {
        let (wide, tall) = (100, 10);
        let mut pixels = vec![0u8; wide * tall * 4];

        for y in 0..tall {
            for x in 0..wide {
                pixels[(y * wide + x) * 4 + 1] = (x * 2) as u8;
            }
        }

        assert_eq!(speckled(&pixels, (wide, tall)), 0.0);
    }

    #[test]
    fn sky_is_blue_over_its_other_two_channels() {
        // the strip under the baths' door and the cloud in its pane,
        // against the cellar's panelling and the door's own frosted pane
        let pixels = vec![
            36, 34, 90, 255, 153, 176, 214, 255, 94, 92, 111, 255, 120, 80, 50, 255,
        ];

        assert_eq!(blued(&pixels), 0.5);
    }

    /// **Its control, and the one that cost a ranking.** The baths are
    /// lit blue and hold a pool, so nine of the first ten frames the
    /// walk flagged were water. Teal fails the first test and navy the
    /// second.
    #[test]
    fn the_baths_are_not_sky() {
        // its water, its wall, its ceiling
        let pixels = vec![13, 48, 78, 255, 26, 29, 66, 255, 10, 21, 45, 255];

        assert_eq!(blued(&pixels), 0.0);
    }

    #[test]
    fn the_readout_says_how_high_the_body_was() {
        assert!(under_the_ground(
            "-21.96 -3.00 -2.75   -1.45   -174.1 -14.0   73.0"
        ));
        assert!(!under_the_ground(
            "-0.16 0.00 6.48   1.55   -4.7 0.0   60.5"
        ));
        assert!(!under_the_ground(""));
    }

    /// A frame is paired with the readout printed closest to it, which
    /// is the one half a second in for the frame one second in.
    #[test]
    fn a_frame_is_paired_with_where_the_body_was() {
        let walked = vec!["one 0.5", "two 1.0", "three 1.5"];

        assert_eq!(where_it_was(&walked, 0), "one 0.5");
        assert_eq!(where_it_was(&walked, 60), "two 1.0");
        assert_eq!(where_it_was(&walked, 90), "three 1.5");
        assert_eq!(where_it_was(&walked, 6000), "three 1.5");
    }
}
