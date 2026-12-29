//! What the building tells you about the thing under your sight.
//!
//! **One file, because a signature is only worth what it covers.** Spec
//! 0216. Every line here used to be a literal in `main.rs`, which is the
//! file that changes most in this repo: twelve thousand lines of camera,
//! layout and frame work with the player's sentences scattered through it.
//!
//! A copy marker guards a string until Jake strikes it and then stops,
//! and `check-voice` guards a whole file by its hash, so a file has to
//! hold still to be guarded that way. `main.rs` does not, and
//! putting it under the signature would unsign twelve thousand lines of
//! Rust on every edit and hold the push until somebody sat through the
//! ceremony for prose nobody touched. A signature works because it means
//! the bytes were read; over bytes that move daily it is a key you press
//! to get past. So the sentences come out instead and this file goes
//! under the signature, where it holds still by construction.
//!
//! **Sentences and not logic.** Which line is shown is still decided
//! where it was, next to the state that decides it. What moved is the
//! words, so that reading this file is reading everything the arcade says
//! to you and nothing else.
//!
//! Elsewhere by choice: `says.rs` is what `--help` prints, `keys.rs` is
//! the list behind H, `aim.rs` is the help plate, and `tesseract.rs` is
//! what the hypercube tells you when you are lost in it. All four are
//! signed. `kociemba::says` reads a state this file would have to be
//! handed whole, and stays with it.
//!
//! `mandel::says` was on that list until 2026-12-22 and should not have
//! been. What its two lines need is a count and a ceiling, not a
//! `View`, and the test is the words rather than the argument: left in
//! `mandel.rs` they were the one piece of copy in this building guarded
//! by a marker and nothing behind it, since that file is outside
//! `.copy-files`. The branch that picks which of the two to show is
//! still in `mandel.rs`, where the state is.
//!
//! `display::knob_says` was the third name on that list and went the same
//! way on 2026-12-29, spec 0377, for the same reason twice over: what the
//! line needs is a knob, a ceiling and which of three readings to use, and
//! `display.rs` is outside `.copy-files` too.

/// The weight, going and still.
///
/// About, because what the arithmetic works out and what the rods do are
/// a few percent apart. Once it is going this says what it counted.
pub fn metronome_going(rate: f32) -> String {
    format!(
        "{:.0} beats a minute. Up and down move the weight. Higher is slower.",
        rate
    )
}

pub fn metronome_still(notch: usize, of: usize, about: f32) -> String {
    format!(
        "Click or press enter to start. The weight is on notch {} of {}, about {:.0} beats a minute.",
        notch, of, about
    )
}

/// The globe.
///
/// Verb first, like every other line under the sight. These two named the
/// key and left you to work out what to do with it, which reads as a
/// description of the toy rather than as an offer to work it.
pub const GLOBE_GOING: &str = "Spinning. Press the arrows to spin it faster, or click to stop it.";
pub const GLOBE_STILL: &str = "Press left or right to spin it.";

/// The rotor: which dial it is set to, and what that does.
pub fn gyro_dial(spin: usize, of: usize) -> String {
    format!("Spin {} of {}", spin, of)
}

pub fn gyro_still(dial: &str) -> String {
    format!(
        "Click or press enter to spin it up. {}, shift with up or down changes it.",
        dial
    )
}

pub fn gyro_moving(rate: f32, dial: &str) -> String {
    format!(
        "The axis is moving {:.1} a second, sideways to your push. {}.",
        rate, dial
    )
}

pub fn gyro_steady(dial: &str, walks: f32) -> String {
    format!(
        "{}. Hold an arrow to lean on the spindle and the axis walks {:.1} a second, sideways.",
        dial, walks
    )
}

/// The ball and the wall it swings at.
///
/// The rebuild is only offered when there is something to rebuild.
/// `rebuild_wall` returns early on a whole wall, so a standing wall read
/// as a toy that ignores you: the prompt was promising a click that could
/// not do anything.
pub fn wrecker(standing: usize, of: usize, whole: bool) -> String {
    format!(
        "{} of {} standing. Swing the ball with arrow keys. Use shift with up and down keys to wind the chain up or down.{}",
        standing,
        of,
        if whole {
            ""
        } else {
            " Click or press enter to rebuild the wall."
        }
    )
}

/// The two cabinets that open a window of their own.
pub const POOLHALL: &str = "Pool, more or less. Click or press enter to play in its own window.";
pub const CASCADA: &str = "Dominoes. Click or press enter to play in its own window.";
pub const CABINET_PLAY: &str = "Click or press enter to play";
pub const PLAYING: &str = "is playing. Quit to come back.";

/// The rig in the back room, per spec 0024.
///
/// It says the count and the two numbers that count costs, because a dial
/// with no reading on it is a dial nobody has a reason to turn.
///
/// **And what the key does, rather than the category it belongs to.**
/// Jake, reading it: *"changes how they are drawn"? what does that mean
/// and can we make it clearer.* It meant the one thing the rig exists to
/// show, which is what sharing a mesh is worth, and it said none of it:
/// a reader is left to work out that the drawing in question is the
/// sentence's own first clause.
///
/// So the key says what it will do next, and the state it would leave
/// is the state named at the front. Press it and the two swap, and the
/// draws and the milliseconds after them are the answer.
pub fn rig(count: u32, a_mesh_each: bool, draws: u32, work: Option<f32>) -> String {
    format!(
        "{} cubes, {}. Up and down change how many. Enter {}. {} draws, {} of work.",
        count,
        if a_mesh_each {
            "a mesh each"
        } else {
            "one mesh between them"
        },
        if a_mesh_each {
            "puts them all back on one mesh"
        } else {
            "gives each one a mesh of its own"
        },
        draws,
        match work {
            Some(ms) => format!("{:.2} ms", ms),
            None => String::from("--"),
        }
    )
}

/// The cradle, and one of its balls.
pub const CRADLE_AGAIN: &str = "Click or press enter to set it going again";
pub const CRADLE_STILL: &str = "Click or press enter to set it going";
pub const CRADLE_BALL: &str = "Click or press enter to pull it back. Arrows to shove it along";

/// A facelet of the cube: what the keys do here, and what the solver
/// would do next from this position.
///
/// In the middle column the roll is left out because there is no layer to
/// roll. Spec 0107, and the same rule the reach went in under: a key is
/// named where it works.
pub const CUBE_FACE_AND_COLUMN: &str = "Left or right turns this face. Up or down rolls the column";
pub const CUBE_FACE: &str = "Left or right turns this face";

pub fn cube_hint(keys: &str, next: &str) -> String {
    format!("{}. Shift and up plays the next move, {}", keys, next)
}

pub fn cube_scramble(keys: &str) -> String {
    format!("{}. Enter scrambles it", keys)
}

/// The window on the gallery wall, and how far into it you have dived.
///
/// **Counted against the thousand rather than on its own.** Spec 0039
/// gave the panel a readout and nothing to read it against: it printed
/// "140 times in" while `mandel::DIVED` sat at a thousand, so the one
/// station whose end is a number was the one station you could not tell
/// you were near. Jake, 2026-12-21: *without numbers how would anyone
/// know if they're close.* The other four end somewhere you can see.
///
/// **And it lives here now**, 2026-12-22. The module doc above used to
/// name `mandel::says` as one of three that read a state this file
/// would have to be handed whole, and that was true of the state and
/// not of the words: what these two need is a count and a ceiling.
/// Left where it was, the panel's only copy sat in a 600-line file
/// outside `.copy-files`, which `sign-copy` never offers and
/// `check-voice` never reads, so it was guarded by a marker and nothing
/// after that. Jake, asked to sign `mandel.rs` itself: *move them to
/// tells.rs instead.*
/// **And once you are holding it, the plaque is a plaque.** Spec 0376.
/// The card over the corner lists what the arrows and Shift do while
/// you are in the dive, so this listing them too put the keys on
/// screen twice in one frame, in two wordings, with Enter in one and
/// Return in the other. Jake, looking at the pair: *you're right, it
/// should go back to being a plaque.* What is left is the thing only
/// the plaque knows, which is how far in you are.
pub const WINDOW_KEYS: &str = "Enter to take hold of it";

pub fn window_diving(keys: &str, deep: f64, of: f64) -> String {
    match keys.is_empty() {
        true => format!("{:.0} of {:.0} times in.", deep, of),
        false => format!("{}. {:.0} of {:.0} times in.", keys, deep, of),
    }
}

pub fn window_dived(keys: &str, deep: f64) -> String {
    match keys.is_empty() {
        true => format!("{:.0} times in. The bridge has its piece.", deep),
        false => format!("{}. {:.0} times in. The bridge has its piece.", keys, deep),
    }
}

/// The four-cube on the plinth in ana, under the sight. Spec 0378.
///
/// **Its name and not its shape.** Jake, looking at it from inside the
/// room it is the way out of: *it would read better when looking at the
/// tesseract inside the tesseract if it said something like "The way
/// out".* A four-dimensional cube inside a four-dimensional cube is a
/// joke the room has already made; what a person standing in front of
/// this one needs is the door.
pub const WAY_OUT: &str = "The way out";
pub const WAY_OUT_TAKE: &str = "Click or press enter to leave";

/// The watchman, who keeps the threshold and lets you through.
pub const WATCHMAN: &str = "The watchman";

/// A block in the stack on the landing, per spec 0333.
pub const WAITING: &str = "A piece of the bridge";

/// The gantry at the head of the work, per spec 0314.
pub const GANTRY: &str = "The gantry";

/// The shapes on their plinths, per spec 0093.
///
/// It read "to turn it" whether or not you were holding it and said
/// nothing about the arrows, the shift pair or the knob, so the one plate
/// in this room that did say its keys was the panel, and Jake read the
/// difference off the screen. The sixth is the way into spec 0021's room
/// rather than a thing you take hold of, which is spec 0090.
///
/// **And once it is in your hands, the plate is a plate.** Spec 0377, the
/// same turn the window's plaque took in 0376. What it said while you held
/// one was the arrows, the shift pair and Enter in a sentence, which the
/// card over the corner now says in rows, so the plate says the one thing
/// only it knows.
pub const DISPLAY_ENTER: &str = "Click or press enter to enter it";
pub const DISPLAY_TAKE_HOLD: &str = "Click or press enter to take hold";

/// Where a shape's knob stands, in that knob's own words. Spec 0377.
pub fn display_held(kind: crate::display::Knob, knob: i32, most: i32) -> String {
    match kind {
        crate::display::Knob::SeeThrough => String::from(match knob > 0 {
            true => "Drawn see-through.",
            false => "Drawn solid.",
        }),
        crate::display::Knob::Depth => format!("Depth {} of {}.", knob, most),
        crate::display::Knob::Thickness => format!("Thickness {} of {}.", knob, most),
    }
}

/// What each shape on its plinth is called, said once for the three places
/// that name one. Spec 0377.
///
/// **The tesseract's names.** Its plinths have called these the Klein
/// bottle, the Sierpinski tetrahedron, the Menger sponge and the Hilbert
/// curve since spec 0021, while the plate out here read `klein`, which is
/// the string the row's layout is keyed on rather than a name for a reader.
/// Jake: *I would say go with the names used in the tesseract, but yeah
/// name them in one place.* The plate's title, the card's heading and K's
/// row all read this, so the three cannot disagree, and
/// `tesseract::tests::the_plinths_and_the_gallery_call_a_shape_one_thing`
/// holds the four sentences in there against it.
///
/// A tetrahedron and not a triangle. `blitzkit_shapes::sierpinski` builds
/// four copies of a tetrahedron, each half the size, and says so in its own
/// module doc.
pub fn shape_called(shape: &'static str) -> &'static str {
    match shape {
        crate::display::TEAPOT => "teapot",
        crate::display::KLEIN => "Klein bottle",
        crate::display::SIERPINSKI => "Sierpinski tetrahedron",
        crate::display::MENGER => "Menger sponge",
        crate::display::HILBERT => "Hilbert curve",
        crate::display::TESSERACT => "tesseract",
        // a shape added to the row without a name here draws the string the
        // layout is keyed on, which is what the plate drew for all six until
        // spec 0377 and is a name a reader can at least see is wrong
        other => other,
    }
}

/// The two doors you can work.
pub const BATHS_DOOR: &str = "the door to the baths";
pub const SAUNA_DOOR: &str = "the sauna door";
pub const DOOR_CLOSE: &str = "Click or press enter to close it.";
pub const DOOR_OPEN: &str = "Click or press enter to open it.";

/// The bookcases that are not bookcases.
///
/// Shut, the only thing you can point at is the one book, so that is what
/// it is called. Open, the whole leaf is the thing, and calling a
/// bookcase a book is the sentence the secret was built on used
/// backwards.
pub const CASE_OPEN: &str = "the bookcase";
pub const CASE_SHUT: &str = "a bookcase";
pub const CASE_PUSH_BACK: &str = "Click or press enter to push it back.";
pub const CASE_HINT: &str = "one of these is not a book, pull it";
pub const MIRROR_CASE_HINT: &str = "another of these is not a book";

/// And the same pair read from inside the hall of mirrors, where there are
/// no books to be one of.
///
/// **Shut, from the corridor, it still said "another of these is not a
/// book".** What you are looking at there is the back of a bookcase with no
/// book anywhere in the frame, and that sentence is written for somebody
/// standing in the nook hunting the catch. Jake, 2026-12-21. From inside
/// there is no catch left to hunt: you came through it, so it is a door and
/// says what the building's other doors say.
pub const CASE_BACK: &str = "the back of the bookcase";
pub const CASE_PUSH_OPEN: &str = "Click or press enter to push it open.";

/// What the pair in the hall of mirrors is called and what to do with it,
/// given whether it stands open and whether you are the side of it that has
/// no books on.
///
/// **Here rather than in the match that draws it**, so the three states are
/// one sentence apiece in the file the words live in, and so a test can ask
/// what each one says. Spec 0216.
pub fn mirror_case_says(open: bool, behind: bool) -> (&'static str, &'static str) {
    match (open, behind) {
        (true, _) => (CASE_OPEN, CASE_PUSH_BACK),
        (false, true) => (CASE_BACK, CASE_PUSH_OPEN),
        (false, false) => (CASE_SHUT, MIRROR_CASE_HINT),
    }
}

/// The chess board, per spec 0360.
///
/// **Five lines and a formatter, because the rest is notation.**
/// Chess has its own account of itself and a move list is what a real
/// game has beside the board, so what is written here is only the
/// part notation cannot say: whose turn it is, that the set is
/// waiting for you, and that the game is over.
pub const CHESS_YOURS: &str = "Your move.";

/// With a piece in your hand. The squares it can go to are marked on
/// the board, so this says what to do rather than what is possible.
pub const CHESS_LIFTED: &str = "Press enter to make your move.";

/// While the other side is working out its reply.
///
/// **Not on a thread, though this said so.** It thinks one root move
/// a frame and keeps a whole depth or throws it away, per spec 0360,
/// because `bands` is the only module here allowed to spawn anything
/// and the reason is that `thread::scope` panics the moment it
/// spawns under wasm. The first draft of the opponent was threaded,
/// the gate refused it, and this comment outlived the design it
/// described by a day.
pub const CHESS_THINKING: &str = "Thinking it over.";

/// Your move, with your king attacked.
pub const CHESS_CHECK: &str = "Check. Your move.";

/// After the last move of a game, whichever way it went. The result
/// itself is said in notation beside it.
pub const CHESS_AGAIN: &str = "R resets the pieces.";

/// What a finished game is called, which is a chess word rather than
/// a sentence and is kept beside the sentences anyway.
pub const CHESS_MATE: &str = "Checkmate.";
pub const CHESS_STALEMATE: &str = "Stalemate.";
pub const CHESS_DRAWN: &str = "A draw.";

/// The last move played, then whatever is to be said about the
/// position after it. The move is notation and the rest is above.
pub fn chess_after(last: Option<&str>, line: &str) -> String {
    match last {
        Some(last) => format!("{last}. {line}"),
        None => String::from(line),
    }
}

#[cfg(test)]
mod tests {
    /// Spec 0216: what the arcade says is in a file that is signed.
    ///
    /// **The point of moving them was the signature**, so the thing to
    /// hold is that the signature reaches here. `check-voice` reads
    /// `.copy-files` for which files it guards, and a file that is not
    /// named there is guarded by nothing once its marker is struck,
    /// which is how the help plate stood until 2026-12-09.
    ///
    /// Two sided on purpose. `main.rs` is named as staying out, because
    /// it is the file that changes most and a signature over bytes that
    /// move daily is a key you press to get past.
    /// Spec 0061. Shut, the case only looks for a book from the side that
    /// has books on it.
    ///
    /// **The hint was written for somebody in the nook.** From inside the
    /// corridor what faces you is the back of a bookcase with no book
    /// anywhere in the frame, and it still said *another of these is not a
    /// book*. Jake, 2026-12-21.
    #[test]
    fn the_shut_case_looks_for_a_book_only_from_the_side_with_books_on() {
        let (_, from_the_nook) = super::mirror_case_says(false, false);
        let (_, from_inside) = super::mirror_case_says(false, true);

        assert!(
            from_the_nook.contains("book"),
            "the hint from the nook no longer names a book: {}",
            from_the_nook
        );
        assert!(
            !from_inside.contains("book"),
            "the hint from inside the corridor still looks for a book: {}",
            from_inside
        );
    }

    /// Spec 0061. Open, the case reads the same whichever side you are on.
    ///
    /// **Because open it is a leaf and not a puzzle**, and what to do with
    /// it is the same either way: push it back.
    #[test]
    fn the_open_case_reads_the_same_from_both_sides() {
        assert_eq!(
            super::mirror_case_says(true, false),
            super::mirror_case_says(true, true)
        );
    }

    /// Spec 0377: the plate says where the knob stands, in that knob's own
    /// words, and the three are not each other's.
    ///
    /// **Because the words are the whole of the distinction.** A depth and
    /// a thickness are different questions about a shape and spec 0093 was
    /// written because the plate called both of them depth. The numbers
    /// come straight off the caller, so what can go wrong here is a reading
    /// that says the wrong thing about the right number.
    #[test]
    fn a_knob_says_what_kind_of_knob_it_is() {
        use crate::display::Knob;

        assert_eq!(super::display_held(Knob::Depth, 2, 4), "Depth 2 of 4.");
        assert_eq!(
            super::display_held(Knob::Thickness, 2, 4),
            "Thickness 2 of 4."
        );

        // the pair with no number to say, where the knob is which of two
        // ways it is drawn
        assert_eq!(
            super::display_held(Knob::SeeThrough, 1, 1),
            "Drawn see-through."
        );
        assert_eq!(super::display_held(Knob::SeeThrough, 0, 1), "Drawn solid.");

        for kind in [Knob::SeeThrough, Knob::Depth, Knob::Thickness] {
            let said = super::display_held(kind, 1, 4);

            assert!(
                !said.to_lowercase().contains("enter")
                    && !said.to_lowercase().contains("arrow")
                    && !said.to_lowercase().contains("shift"),
                "{:?} names a key, which the card over the corner says now: {:?}",
                kind,
                said
            );
        }
    }

    #[test]
    fn what_the_arcade_says_is_in_a_file_that_is_signed() {
        const LISTED: &str = include_str!("../.copy-files");

        let named: Vec<&str> = LISTED
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();

        assert!(
            named.contains(&"src/tells.rs"),
            "the file every line the arcade says lives in is not in .copy-files, \
             so nothing checks that Jake has read them: {:?}",
            named
        );
        assert!(
            !named.contains(&"src/main.rs"),
            "main.rs is under the signature, so every edit to any of its twelve \
             thousand lines unsigns it and holds the push"
        );
    }
}
