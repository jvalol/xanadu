//! Every key this building binds, named once. Spec 0116.
//!
//! **Because the only account of them was the dispatch itself.** Twenty keys
//! were bound and the corner line named five. The rest were learned by
//! reading `process_keyboard`, and the comment on the newest of them says so
//! outright: "One more undocumented inspection key is the convention here
//! rather than an exception to it." A convention that a key is a secret is a
//! convention worth ending.
//!
//! **A table and a test, rather than a dispatch driven by the table.** Each
//! row would have to carry the thing it does, and what these do is reach into
//! `Arcade` in twenty different ways: a field toggled, a method called, a
//! value wound. Written as data that would be twenty closures over `&mut
//! self` and a worse `match` than the one there now. So the dispatch keeps
//! its arms, this holds the names, and
//! `tests::every_key_the_arcade_binds_is_in_the_list` is what stops the two
//! coming apart. That is the same shape as ./check-listings, which holds a
//! readme against the disk rather than generating it.

use blitzkit::keyboard::KeyboardKey;

/// Which half of the list a binding is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// What the building is played with.
    About,
    /// What it is looked at with. Spec 0013's outlines, spec 0056's frame,
    /// spec 0048's planes, spec 0045's pose and spec 0087's flight: five
    /// keys that were each added for one afternoon's hunt and then stayed.
    Looking,
    /// What the toy you have hold of does instead. Spec 0376. Jake,
    /// having walked into the chess room: *a user who navigated to chess
    /// knows enough about the world in which it lives, but chess and the
    /// mandelbrot exhibit change the user interface promise.* Everywhere
    /// else the arrows look around; on the board they walk a square and
    /// in the dive they swim. A row here says so, and takes the general
    /// row's place while you have it.
    ///
    /// **The toy and not the room it stands in.** Jake again: *is it this
    /// room or this object, game, or puzzle? I think it should be
    /// specific to what is targeted, not the entire room.* The chess room
    /// has a fire and two chairs in it and neither changes a key; what
    /// changes them is the board, which `aim::HELP` has called a toy
    /// since it was written.
    ///
    /// **A word for the code and not for the screen.** Jake, on seeing it
    /// written out in a row: *it's stronger conceptually in code as a
    /// short word that covers the ideas, but user facing is going to be
    /// confusing. chess is a game. the arcade is games. the gallery is
    /// exhibits, statues and a painting showing structures created by
    /// math. etc. they aren't all toys.* So the group is `Toy` and no
    /// string says so. `naming` is what the screen reads, and it names
    /// the thing rather than the category: *Playing chess*, *Exploring
    /// the mandelbrot set*.
    ///
    /// **And a toy need not take every key it changes.** Spec 0377. A
    /// shape off its plinth takes the mouse, the arrows and Enter and
    /// leaves Shift where it was, since the gallery is a room you are
    /// still walking about in and Shift still runs there. What Shift does
    /// to the shape goes in the arrows' own row, the way `+ and -` has
    /// carried two jobs in one row since spec 0269.
    Toy,
}

/// What has to be true where you are standing for a key to be worth
/// offering.
///
/// **Not what the key needs in order to work.** Every key in here is bound
/// everywhere and the dispatch never asks where you are: L swings the
/// solar system from the middle of a field, it is only that nothing you can
/// see moves. This is about the list. A row offering the solar system to
/// somebody standing in grass is a row that lies, and Jake pressed two of
/// those on 2026-11-29 before saying so.
///
/// **Where you stand, and not what the sight is on.** Return and R are
/// conditional too, on whatever the crosshair has crossed, and a row that
/// comes and goes as you glance round a room is not a list changing as you
/// walk, it is a list flickering. Those two say "what you are looking at"
/// in their own words, which is the honest way to be conditional several
/// times a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Nothing: walking, looking, quitting, and every inspection key.
    Nothing,
    /// The solar system to be in the room with you.
    TheOrrery,
    /// The map in the corner to have anything on it.
    TheMap,
    /// To be standing at the chess board. Spec 0375, and spec 0376 for
    /// moving it off the sight and onto the feet: a row that came and went
    /// as you glanced along the rank was the flicker this file warns about
    /// two paragraphs up, and I wrote it anyway.
    TheBoard,
    /// To be holding the board's view, where the keys change again.
    /// Spec 0376.
    TheBoardsView,
    /// The arrows to be the dive's, in the mandelbrot exhibit. Spec 0376.
    TheDive,
    /// A shape off a plinth to be in your hands. Spec 0377.
    TheShape,
    /// To be inside the tesseract. Spec 0378.
    TheTesseract,
    /// Anything at all in hand that changes the keys, for the row that
    /// offers the card of them. Spec 0376: with nothing in hand there is
    /// no card, so a row offering it would offer a key that does
    /// nothing.
    AnyToy,
}

/// The one toy you have hold of that changes what the keys mean.
/// Spec 0376.
///
/// **One field and not a bool each, because you work one toy.** Three
/// bools can say you are on the chess board and in the mandelbrot dive at
/// once, which is nowhere, and the first thing the test that walks every
/// combination found was that impossible place with the arrows answered
/// twice in it. A state nothing can reach is still a state somebody has
/// to rule out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changes {
    /// Standing at the chess board.
    Board,
    /// Holding the board's view, leaning over it.
    BoardsView,
    /// In the mandelbrot's dive.
    Dive,
    /// Holding one of the shapes off its plinth, which is spec 0377. It
    /// carries the two answers its rows need: what the thing is called,
    /// for the heading and for K's row, and which knob it has, for the
    /// clause saying what Shift does to this one. Answers rather than the
    /// shape's index, for the reason written over [`Here`].
    Shape(&'static str, crate::display::Knob),
    /// Inside the tesseract, which is spec 0378.
    ///
    /// **The room and not a thing standing in it**, which is not a
    /// change of mind about `Group::Toy`'s *the toy and not the room it
    /// stands in*. The chess room has a fire and two chairs in it and
    /// neither changes a key; a cell of the tesseract has four walls, a
    /// floor and a plinth, and every one of those is the puzzle.
    Tesseract,
}

/// What is true where you are standing, which is all the list needs of the
/// building to know which rows to offer. Spec 0116.
///
/// **Answers and not a borrow of `Arcade`.** Every field here is a question
/// the drawing already asks and answers, so this is the answers handed over
/// rather than a second way of working them out: see `Arcade::stood_where`,
/// which reads `behind::inside`, `Arcade::the_map` and the four things that
/// can be in hand, and works nothing out of its own. That is why
/// `Changes::Shape` carries a name and a kind of knob rather than which one
/// of the six it is: an index would be the question again rather than the
/// answer to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Here {
    pub orrery: bool,
    pub map: bool,
    pub changed: Option<Changes>,
}

impl Needs {
    /// Whether this is worth offering where you are.
    pub fn met(self, here: Here) -> bool {
        match self {
            Self::Nothing => true,
            Self::TheOrrery => here.orrery,
            Self::TheMap => here.map,
            Self::TheBoard => here.changed == Some(Changes::Board),
            Self::TheBoardsView => here.changed == Some(Changes::BoardsView),
            Self::TheDive => here.changed == Some(Changes::Dive),
            Self::TheShape => matches!(here.changed, Some(Changes::Shape(..))),
            Self::TheTesseract => here.changed == Some(Changes::Tesseract),
            Self::AnyToy => here.changed.is_some(),
        }
    }
}

/// One binding: what the screen calls it, which keys it actually is, and
/// what it does.
///
/// **`keys` is a list because a row is not always one key.** WASD is four,
/// the arrows are four, and shift is two; a table with one key a row would
/// put eight rows on screen that a person reads as two.
pub struct Bound {
    pub shown: &'static str,
    /// **Read by the test and by nothing that runs.** The screen draws
    /// `shown`, which is the reading form: "WASD" rather than four rows. This
    /// is what those letters actually are, and it exists so
    /// `tests::every_key_the_arcade_binds_is_in_the_list` can hold the list
    /// against the dispatch. Deriving `shown` from these instead would put
    /// "W A S D" on the screen, and deriving these from `shown` would make
    /// the check a check of a string it had just parsed.
    #[allow(dead_code)]
    pub keys: &'static [KeyboardKey],
    pub does: &'static str,
    pub group: Group,
    /// What has to be true where you stand for this to be shown.
    pub needs: Needs,
    /// What this row says instead of `does` when something is in hand
    /// that changes the keys. Spec 0376, and one row uses it: the key
    /// that shows a toy's own card can name that toy, and a row naming
    /// a thing reads better than a row naming the kind of thing.
    pub per_toy: Option<fn(Changes) -> String>,
}

/// The heading over each group.
///
/// **The toy's group has no heading of its own**, because a heading that
/// fits every toy says nothing about the one in front of you. Jake,
/// reading the first one: *"Here, instead" conveys no meaningful
/// information. something like "Playing Chess" but for mandelbrot
/// obviously it would be different, they're not playing.* `naming` is
/// where a toy says what you are doing with it.
pub fn heading(group: Group) -> String {
    match group {
        Group::About => String::from("Getting about"),
        Group::Looking => String::from("Looking at the building itself"),
        Group::Toy => naming(Changes::Board),
    }
}

/// What a row offering the card says, which names the thing rather than
/// the kind of thing. Spec 0376.
///
/// **Because a row that fits every toy fits none of them.** Jake:
/// *"show the keys for what you are using" could easily be "show the
/// keys to play chess" or "show the keys to navigate mandelbrot" [...]
/// in general, user facing language should be specific.* The row is only
/// offered with something in hand, so there is always a name to use.
pub fn showing(changed: Changes) -> String {
    match changed {
        Changes::Board | Changes::BoardsView => String::from("show the keys to play chess"),
        Changes::Dive => String::from("show the keys to navigate the mandelbrot set"),
        Changes::Shape(called, _) => format!("show the keys to turn the {}", called),
        Changes::Tesseract => String::from("show the keys inside the tesseract"),
    }
}

/// What a toy calls what you are doing with it, which is the heading
/// over its own keys. Spec 0376.
pub fn naming(changed: Changes) -> String {
    match changed {
        Changes::Board | Changes::BoardsView => String::from("Playing chess"),
        Changes::Dive => String::from("Exploring the mandelbrot set"),
        Changes::Shape(called, _) => format!("Turning the {}", called),
        Changes::Tesseract => String::from("Inside the tesseract"),
    }
}

/// What the arrows do with a shape in your hands, which depends on the
/// knob it has. Spec 0377.
///
/// **Two jobs in one row, like `+ and -`.** A key may be in one row only,
/// which `tests::each_key_is_named_once` holds and which is there so a
/// reader looking a key up finds one answer. Shift keeps its own row in the
/// gallery, because the gallery is a room you walk about in with a shape at
/// arm's length rather than a view you stand still in, and Shift still runs
/// there.
pub fn turning(changed: Changes) -> String {
    match changed {
        Changes::Shape(_, knob) => format!(
            "turn it, or with Shift held, press up or down to {}",
            winding(knob)
        ),
        // offered with a shape in hand and nowhere else, so these never
        // draw. True wherever it is read rather than empty, since a row
        // that says nothing is a gap in the list and a row that says this
        // much is only short
        Changes::Board | Changes::BoardsView | Changes::Dive | Changes::Tesseract => {
            String::from("turn it")
        }
    }
}

/// What Shift and the up or down pair do to this shape's knob.
fn winding(knob: crate::display::Knob) -> &'static str {
    match knob {
        crate::display::Knob::SeeThrough => "see through it, and make it solid again",
        crate::display::Knob::Depth => "cut it deeper, or back out again",
        crate::display::Knob::Thickness => "wind the tube thicker or thinner",
    }
}

use Group::{About, Looking, Toy as AtAToy};
use KeyboardKey as K;

pub const BOUND: &[Bound] = &[
    Bound {
        shown: "WASD",
        keys: &[K::W, K::S, K::A, K::D],
        does: "walk",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "Shift",
        keys: &[K::LShift, K::RShift],
        does: "run",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "Space",
        keys: &[K::Space],
        does: "jump",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "arrow keys",
        keys: &[K::Up, K::Down, K::Left, K::Right],
        does: "look around, or work the toy you are looking at",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "Enter",
        keys: &[K::Return],
        does: "use what you are looking at",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "R",
        keys: &[K::R],
        does: "put back what you are looking at, or go back to the door while flying",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "L",
        keys: &[K::L],
        does: "swing the solar system out, and line it up again",
        group: About,
        needs: Needs::TheOrrery,
        per_toy: None,
    },
    Bound {
        shown: "H",
        keys: &[K::H],
        does: "show this list",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "K",
        keys: &[K::K],
        does: "",
        group: About,
        needs: Needs::AnyToy,
        per_toy: Some(showing),
    },
    // **One row and not two, though Shift gives these two jobs.** A key
    // may be in one row only, which `tests::each_key_is_named_once`
    // holds, and the reason it holds it is that a reader looking a key up
    // should find one answer. Spec 0269 gave this pair a second job
    // rather than a second key, so the row says both.
    Bound {
        shown: "+ and -",
        keys: &[K::Equals, K::Add, K::Minus, K::Subtract],
        does: "make this writing bigger or smaller, or with Shift held, move faster or slower",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "Escape",
        keys: &[K::Escape],
        does: "quit",
        group: About,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "O",
        keys: &[K::O],
        does: "outline everything solid over what is drawn",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "F",
        keys: &[K::F],
        does: "show what a frame costs, and which pass of it is the dear one",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "P",
        keys: &[K::P],
        does: "look for drawn faces sharing a plane, and outline what it finds",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "E",
        keys: &[K::E],
        does: "trace every mesh being drawn, so you can see the \
               triangles rather than the surface on them",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "T",
        keys: &[K::T],
        does: "cut the village street's stones thicker while flying, \
                or thinner with Shift",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "B",
        keys: &[K::B],
        does: "draw the bridge brighter and more solid, \
                or dimmer with Shift",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "M",
        keys: &[K::M],
        does: "show or hide the map in the corner",
        group: Looking,
        needs: Needs::TheMap,
        per_toy: None,
    },
    Bound {
        shown: "N",
        keys: &[K::N],
        does: "say where you are standing, on the screen and in the log",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "C",
        keys: &[K::C],
        does: "mark the start of a clip, and press it again to mark the end",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    Bound {
        shown: "G",
        keys: &[K::G],
        does: "walk, fly, and fly through things",
        group: Looking,
        needs: Needs::Nothing,
        per_toy: None,
    },
    // **The toys that change the promise.** Spec 0376. A row here is
    // offered only where it applies and takes the general row's place
    // while it is, which `lines` does and `tests::a_key_has_one_answer_
    // wherever_you_stand` holds. The arrows are the case: they look
    // around everywhere, walk a board at the board, and swim in the
    // dive, and a list that said all three at once would say none of
    // them.
    Bound {
        shown: "arrow keys",
        keys: &[K::Up, K::Down, K::Left, K::Right],
        does: "step from square to square",
        group: AtAToy,
        needs: Needs::TheBoard,
        per_toy: None,
    },
    Bound {
        shown: "Enter",
        keys: &[K::Return],
        does: "lift the piece you are on, then set it down",
        group: AtAToy,
        needs: Needs::TheBoard,
        per_toy: None,
    },
    Bound {
        shown: "V",
        keys: &[K::V],
        does: "see up close",
        group: AtAToy,
        needs: Needs::TheBoard,
        per_toy: None,
    },
    Bound {
        shown: "the mouse",
        keys: &[],
        does: "turn round the set",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "WASD",
        keys: &[K::W, K::S, K::A, K::D],
        does: "slide across the board",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "Shift",
        keys: &[K::LShift, K::RShift],
        does: "slide faster",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "the wheel",
        keys: &[],
        does: "come closer, or further off",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "arrow keys",
        keys: &[K::Up, K::Down, K::Left, K::Right],
        does: "step from square to square",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "Enter",
        keys: &[K::Return],
        does: "lift the piece you are on, then set it down",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "V",
        keys: &[K::V],
        does: "stand up again",
        group: AtAToy,
        needs: Needs::TheBoardsView,
        per_toy: None,
    },
    Bound {
        shown: "arrow keys",
        keys: &[K::Up, K::Down, K::Left, K::Right],
        does: "swim about the set",
        group: AtAToy,
        needs: Needs::TheDive,
        per_toy: None,
    },
    Bound {
        shown: "Shift",
        keys: &[K::LShift, K::RShift],
        does: "press up or down to go deeper or come back up",
        group: AtAToy,
        needs: Needs::TheDive,
        per_toy: None,
    },
    Bound {
        shown: "Enter",
        keys: &[K::Return],
        does: "leave the dive",
        group: AtAToy,
        needs: Needs::TheDive,
        per_toy: None,
    },
    Bound {
        shown: "R",
        keys: &[K::R],
        does: "put the set back where it started",
        group: AtAToy,
        needs: Needs::TheDive,
        per_toy: None,
    },
    // **And a shape off its plinth.** Spec 0377. The mouse is the one
    // worth having on screen: everywhere else in the building it looks
    // around, and with a shape in your hands it turns the shape and the
    // view stops dead.
    Bound {
        shown: "the mouse",
        keys: &[],
        does: "turn it",
        group: AtAToy,
        needs: Needs::TheShape,
        per_toy: None,
    },
    Bound {
        shown: "arrow keys",
        keys: &[K::Up, K::Down, K::Left, K::Right],
        does: "turn it",
        group: AtAToy,
        needs: Needs::TheShape,
        per_toy: Some(turning),
    },
    Bound {
        shown: "Enter",
        keys: &[K::Return],
        does: "let go of it",
        group: AtAToy,
        needs: Needs::TheShape,
        per_toy: None,
    },
    // **And the eight rooms of the tesseract.** Spec 0378. A wall is a
    // door in here and nowhere else in the building, which is the one
    // thing the room owes you that no other line says.
    //
    // **One row and not two.** The first build gave Enter a row reading
    // "leave, at the plinth", offered the whole time you were in there on
    // the grounds that it named its own condition the way R does. Jake,
    // standing in north: *this is wrong, pressing enter here does nothing
    // and isn't intended to.* He is right, and the difference from R is
    // that "what you are looking at" is answered wherever you stand while
    // "at the plinth" is a place you may not be. The way out is sighted
    // now, so Enter's own general row is the true one in there.
    //
    // The arrows look around in here as they do everywhere, so they keep
    // their general row too.
    Bound {
        shown: "WASD",
        keys: &[K::W, K::S, K::A, K::D],
        does: "walk at a wall to go through it",
        group: AtAToy,
        needs: Needs::TheTesseract,
        per_toy: None,
    },
];

/// A line of the list: the words, and whether it sits under a heading or is
/// one.
///
/// **The inset is not in the string.** Leading spaces were the first way,
/// and `blitzkit::text::wrapped_in` eats them: it splits a line on spaces
/// and skips empty words while the line it is building is still empty, so
/// interior runs survive and the indent does not. That is worth fixing in
/// the engine on its own account, and it was never the right mechanism
/// here. Every line the corner draws already carries its own position, so
/// how far in a line sits is the drawing's business and this says only
/// which lines are rows.
pub struct Said {
    pub words: String,
    pub under: bool,
    /// Which keys this row is, or nothing for a heading or a blank. Read
    /// by `tests::a_key_has_one_answer_wherever_you_stand` and by nothing
    /// that draws. Spec 0376: that test has to count keys over the list
    /// as it comes out, and two rows can share a name ("arrow keys" is
    /// three rows now), so the name cannot be what it counts.
    #[allow(dead_code)]
    pub keys: &'static [KeyboardKey],
}

impl Bound {
    /// What this row says where you are standing: its own words, or the
    /// ones for the toy in hand where it has a set of those. Spec 0376.
    pub fn says(&self, here: Here) -> String {
        match (self.per_toy, here.changed) {
            (Some(per_toy), Some(changed)) => per_toy(changed),
            _ => String::from(self.does),
        }
    }
}

/// The gap between the widest key and the column of what they do.
pub const GAP: usize = 3;

/// The list as the corner draws it: a blank, a heading, then a line a
/// binding.
///
/// **Laid out rather than just listed.** The first build put the heading in
/// the same column and weight as the rows, so a reader got fourteen similar
/// lines with two odd ones among them, and the keys were ragged so the
/// second column never landed. Headings stand proud of indented rows now,
/// and the descriptions are padded into one column. The face this is drawn
/// in is Roboto Mono, so a space is a letter wide and padding lands exactly
/// where it says; see `blitzkit::text::Face::Plain`.
///
/// The width is measured off the rows rather than written down, because a
/// binding with a longer name would otherwise push its own description out
/// of the column and nothing would say so.
///
/// **Only the rows that are worth anything where you stand.** Jake, on
/// 2026-11-29, out in the field pressing keys the list had offered him:
/// *them changing as i walk is what i would expect.* See [`Needs`] for
/// which rows that is and why it is not more of them.
///
/// The column is still measured off the whole list, so it does not move
/// under a reader walking from one room to the next. The widest name is
/// the arrow keys', which is offered everywhere, so there is nothing to
/// gain by measuring the rows that are left.
/// The short list on its own: what the toy in front of you does
/// differently, and nothing else. Spec 0376.
///
/// **A card and not the whole list.** `lines` is the answer to "what can
/// I press", which is a question somebody asks once. This is the answer
/// to "what just changed", which the building owes you the moment you
/// take hold of something that changed it, so it is up by default and
/// the other is not.
pub fn here_lines(here: Here) -> Vec<Said> {
    let rows: Vec<&Bound> = BOUND
        .iter()
        .filter(|bound| bound.group == AtAToy && bound.needs.met(here))
        .collect();

    if rows.is_empty() {
        return Vec::new();
    }

    let widest = rows
        .iter()
        .map(|bound| bound.shown.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = vec![
        Said {
            words: String::new(),
            under: false,
            keys: &[],
        },
        Said {
            words: match here.changed {
                Some(changed) => naming(changed),
                None => String::new(),
            },
            under: false,
            keys: &[],
        },
    ];

    for bound in rows {
        let pad = " ".repeat(widest + GAP - bound.shown.chars().count());

        out.push(Said {
            words: format!("{}{}{}", bound.shown, pad, bound.says(here)),
            under: true,
            keys: bound.keys,
        });
    }

    out
}

/// Every key there is, in three groups, with the toy's own first.
///
/// **`carded` says the toy's group is already on screen.** Spec 0378.
/// The card and this list are two toggles and both can be up, and when
/// they were, the toy's rows were drawn twice: once by `here_lines` and
/// again at the head of this. Jake, with the full help open inside the
/// tesseract, had two *Inside the tesseract* headings a few lines apart,
/// in two different column widths. The takeover stays either way, since
/// what it is for is the general row saying a key means something it does
/// not; it is the repeat that goes.
pub fn lines(here: Here, carded: bool) -> Vec<Said> {
    let widest = BOUND
        .iter()
        .map(|bound| bound.shown.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = Vec::new();

    // what the room has taken over, so the general list does not answer
    // the same key a second way a line further down. Spec 0376.
    let taken: Vec<&KeyboardKey> = BOUND
        .iter()
        .filter(|bound| bound.group == AtAToy && bound.needs.met(here))
        .flat_map(|bound| bound.keys.iter())
        .collect();

    for group in [AtAToy, About, Looking] {
        if group == AtAToy && carded {
            continue;
        }

        let rows: Vec<&Bound> = BOUND
            .iter()
            .filter(|bound| bound.group == group && bound.needs.met(here))
            .filter(|bound| group == AtAToy || !bound.keys.iter().any(|key| taken.contains(&key)))
            .collect();

        // a heading over nothing is worse than no heading. Neither group
        // can empty as the list stands, and the next key to need somewhere
        // should not have to find that out.
        if rows.is_empty() {
            continue;
        }

        // and a blank line over each, which is what separates the second
        // group from the first and the first from the line it grows out of
        out.push(Said {
            words: String::new(),
            under: false,
            keys: &[],
        });
        out.push(Said {
            words: match (group, here.changed) {
                (AtAToy, Some(changed)) => naming(changed),
                _ => heading(group),
            },
            under: false,
            keys: &[],
        });

        for bound in rows {
            let pad = " ".repeat(widest + GAP - bound.shown.chars().count());

            out.push(Said {
                words: format!("{}{}{}", bound.shown, pad, bound.says(here)),
                under: true,
                keys: bound.keys,
            });
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every toy you can have in hand, and none. One of each knob among
    /// the shapes, since what a shape's arrow row says is the knob's and
    /// not the shape's. Spec 0377.
    const TOYS: [Option<Changes>; 8] = [
        None,
        Some(Changes::Board),
        Some(Changes::BoardsView),
        Some(Changes::Dive),
        Some(Changes::Shape(
            "Klein bottle",
            crate::display::Knob::SeeThrough,
        )),
        Some(Changes::Shape("Menger sponge", crate::display::Knob::Depth)),
        Some(Changes::Shape(
            "Hilbert curve",
            crate::display::Knob::Thickness,
        )),
        Some(Changes::Tesseract),
    ];

    /// Standing where everything this list offers is worth offering, which
    /// is nowhere: the orrery is in a sealed room and the map is of the
    /// building, so no one spot has both. It is what the list reads as when
    /// nothing is held back, which is what the layout tests want.
    fn everywhere() -> Here {
        Here {
            orrery: true,
            map: true,
            changed: None,
        }
    }

    /// What `process_keyboard` is, as text, so a test can read which keys it
    /// actually answers to.
    ///
    /// **Source rather than behaviour, because behaviour cannot be asked.**
    /// A key that does nothing and a key that is not bound look identical
    /// from outside `Arcade`: both leave every field as they found it. What
    /// can be asked is which keys the dispatch names, and that is the thing
    /// that drifts from this list.
    ///
    /// It reads `process_keyboard` alone and not the whole file. The toys
    /// match on arrows in their own code and the arrows are one row here, so
    /// a sweep of the file would say nothing this does not and would break
    /// every time a toy learned a key the keyboard already carries.
    fn the_dispatch() -> &'static str {
        let file = include_str!("main.rs");
        let from = file
            .find("fn process_keyboard")
            .expect("process_keyboard has been renamed");
        let to = file[from..]
            .find("fn process_mouse")
            .expect("process_mouse has been renamed");

        &file[from..from + to]
    }

    /// The whole of `main.rs` down to its tests, which is everything that
    /// runs.
    ///
    /// **Wider than [`the_dispatch`] on purpose.** The arrows are read where
    /// the looking is done rather than in the match, and the toys match on
    /// them in their own code, so a reading cut to the dispatch would call
    /// four live rows dead. This is the reading the other direction wants:
    /// not where a key is answered, only whether it is answered at all.
    fn what_runs() -> &'static str {
        let file = include_str!("main.rs");
        let to = file
            .find("\n#[cfg(test)]\nmod tests {")
            .expect("main.rs has no tests module any more");

        &file[..to]
    }

    /// Every key named in a slice of source, once each, in the order found.
    ///
    /// Written out rather than matched on a pattern because
    /// `KeyboardKey::R` is the front of `KeyboardKey::Return`, and a reading
    /// that goes by the front of a name says R is bound wherever Return is.
    fn keys_in(said: &str) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();

        for (at, _) in said.match_indices("KeyboardKey::") {
            let rest = &said[at + "KeyboardKey::".len()..];
            let end = rest
                .find(|one: char| !one.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            let key = String::from(&rest[..end]);

            if !key.is_empty() && !found.contains(&key) {
                found.push(key);
            }
        }

        found
    }

    /// Spec 0116: nothing is bound that the list does not name.
    ///
    /// This is the whole reason the list is allowed to be a second account
    /// of the dispatch. Without it, a key added in a hurry is a key nobody
    /// is told about, which is how twenty of them came to be bound with five
    /// named.
    #[test]
    fn every_key_the_arcade_binds_is_in_the_list() {
        let said = the_dispatch();
        let mut named: Vec<String> = Vec::new();

        for bound in BOUND {
            for key in bound.keys {
                named.push(format!("{:?}", key));
            }
        }

        let mut missing: Vec<String> = Vec::new();

        for key in keys_in(said) {
            if !named.contains(&key) && !missing.contains(&key) {
                missing.push(key);
            }
        }

        assert!(
            missing.is_empty(),
            "process_keyboard answers to {:?}, which the list does not name",
            missing
        );
    }

    /// And that the reading above finds anything at all.
    ///
    /// **Because an empty haystack passes the test above.** A rename that
    /// moved the dispatch, a slice that came back empty, a match that found
    /// no keys: every one of those reports that nothing is unnamed.
    #[test]
    fn the_dispatch_is_actually_being_read() {
        let said = the_dispatch();

        assert!(
            said.matches("KeyboardKey::").count() >= 10,
            "only {} keys were found in process_keyboard, which is too few to \
             be the real dispatch",
            said.matches("KeyboardKey::").count()
        );
    }

    /// Spec 0116 the other way about: nothing is named that is not bound.
    ///
    /// **Because the list outlived a room.** Tab listed what was out past
    /// the door. The deep was parked on 2026-11-21 in `ed2ab96` and this row
    /// stayed behind it, so the help offered a key that nothing anywhere
    /// answered to until Jake pressed it on 2026-11-29 and said so. The test
    /// above could not see it: it reads dispatch to list, and a row with
    /// nothing behind it is invisible from that side.
    ///
    /// A list that promises is worse than no list, which is the argument
    /// `the_wall_and_the_map_read_the_sign_from_one_place` makes about the
    /// tesseract's map. Both directions, or neither.
    #[test]
    fn every_key_the_list_names_is_bound_to_something() {
        let bound = keys_in(what_runs());
        let mut dead: Vec<&str> = Vec::new();

        for row in BOUND {
            for key in row.keys {
                let named = format!("{:?}", key);

                if !bound.contains(&named) && !dead.contains(&row.shown) {
                    dead.push(row.shown);
                }
            }
        }

        assert!(
            dead.is_empty(),
            "the list offers {:?}, which nothing outside the tests answers to",
            dead
        );
    }

    /// Spec 0116, and Jake out in the field on 2026-11-29: a row is offered
    /// where it is worth something and nowhere else.
    ///
    /// **Both directions for each row**, because half of this is the easy
    /// half. A gate that never opens hides a key for ever and a gate that
    /// never shuts is the list he was reading.
    ///
    /// **The field's list is written out and not read off `needs`.** The
    /// first build of this asked whether a row was offered and compared it
    /// to its own `needs`, which is the thing being tested: taking L's gate
    /// off moved the answer and the expectation together and the test went
    /// green. Found by running that control on 2026-11-29. What a list of
    /// rows costs is one edit when a key is added, and what it buys is a
    /// test that can fail.
    #[test]
    fn a_row_is_offered_where_it_is_worth_offering() {
        const OUT_THERE: &[&str] = &[
            "WASD",
            "Shift",
            "Space",
            "arrow keys",
            "Enter",
            "R",
            "H",
            "+ and -",
            "Escape",
            "O",
            "F",
            "P",
            "E",
            "T",
            "B",
            "N",
            "C",
            "G",
        ];

        let said = |here: Here| -> Vec<String> {
            lines(here, false)
                .into_iter()
                .filter(|line| line.under)
                .map(|line| line.words)
                .collect()
        };

        let out_there = said(Here::default());
        // every row somewhere, which is more than one place now that a
        // room can answer a key its own way. Spec 0376.
        let mut anywhere = said(everywhere());

        for changed in TOYS.iter().flatten() {
            anywhere.extend(said(Here {
                changed: Some(*changed),
                ..everywhere()
            }));
        }

        assert_eq!(
            out_there.len(),
            OUT_THERE.len(),
            "the field offers {} rows and this test names {}",
            out_there.len(),
            OUT_THERE.len()
        );

        for bound in BOUND {
            let shown = |rows: &[String]| rows.iter().any(|row| row.starts_with(bound.shown));

            assert!(
                shown(&anywhere),
                "{} is offered nowhere at all",
                bound.shown
            );

            assert_eq!(
                shown(&out_there),
                OUT_THERE.contains(&bound.shown),
                "out in the field {} is offered {} and should be offered {}",
                bound.shown,
                shown(&out_there),
                OUT_THERE.contains(&bound.shown)
            );
        }
    }

    /// And that a group with nothing left in it takes its heading with it.
    ///
    /// Neither group can empty as the list stands, so this asks the one
    /// question the list cannot: a heading is drawn only over rows.
    #[test]
    fn no_heading_stands_over_nothing() {
        for here in [Here::default(), everywhere()] {
            let said = lines(here, false);

            for (n, line) in said.iter().enumerate() {
                if line.under || line.words.is_empty() {
                    continue;
                }

                assert!(
                    said.get(n + 1).map(|next| next.under).unwrap_or(false),
                    "{:?} is a heading with no rows under it",
                    line.words
                );
            }
        }
    }

    /// Spec 0116: every description starts in the same column.
    ///
    /// **Because the column is the whole of why the list is readable**, and
    /// it is arithmetic over a field anybody can change: a binding given a
    /// longer name pushes its own line out and leaves the other thirteen
    /// where they were, which is the kind of fault that only shows in a
    /// screenshot somebody happens to look at.
    #[test]
    fn what_each_key_does_starts_in_one_column() {
        let said = lines(everywhere(), false);
        let rows: Vec<&Said> = said.iter().filter(|line| line.under).collect();
        // every row `everywhere` is actually offered, since it holds no
        // toy: spec 0376 made the table longer than any one list of it,
        // in the toy's own group and in the row that offers that group
        let offered = BOUND
            .iter()
            .filter(|bound| bound.group != AtAToy && bound.needs.met(everywhere()))
            .count();

        assert_eq!(rows.len(), offered, "a row went missing from the list");

        let mut at: Option<usize> = None;

        for row in rows {
            // where the description starts: past the name and past the run
            // of padding after it
            let gap = row
                .words
                .find("   ")
                .unwrap_or_else(|| panic!("{:?} has no gap after its key", row.words));
            let found = gap
                + row.words[gap..]
                    .find(|one: char| one != ' ')
                    .unwrap_or_else(|| panic!("{:?} says nothing after its key", row.words));

            match at {
                None => at = Some(found),
                Some(was) => assert_eq!(
                    found, was,
                    "{:?} starts its description at {} and the rows before it at {}",
                    row.words, found, was
                ),
            }
        }
    }

    /// Every row says something, and no key is in two rows.
    #[test]
    fn each_key_is_named_once() {
        for bound in BOUND {
            assert!(!bound.shown.is_empty(), "a row has no name");
            assert!(
                !bound.does.is_empty() || bound.per_toy.is_some(),
                "{} says nothing",
                bound.shown
            );
        }
    }

    /// **A key has one answer where you are standing, and not one answer
    /// altogether.** Spec 0376. The arrows are three rows now: they look
    /// around, they walk a board, and they swim a dive. What would be
    /// wrong is two of those on screen at once, which is what this walks
    /// every place you can stand to rule out. The old test held the
    /// table instead of the list, and a table cannot say which rows are
    /// up together.
    #[test]
    fn a_key_has_one_answer_wherever_you_stand() {
        for (bits, changed) in (0..4u8).flat_map(|bits| TOYS.iter().map(move |r| (bits, *r))) {
            let here = Here {
                orrery: bits & 1 != 0,
                map: bits & 2 != 0,
                changed,
            };
            let mut seen: Vec<String> = Vec::new();

            for said in lines(here, false) {
                for key in said.keys {
                    let key = format!("{:?}", key);

                    assert!(
                        !seen.contains(&key),
                        "{:?} is answered twice at {:?}",
                        key,
                        here
                    );
                    seen.push(key);
                }
            }
        }
    }

    /// **And every row that is up says something.** Spec 0377. `per_toy`
    /// replaces a row's words outright, so a row with one set of words for
    /// a toy it is offered at and nothing for the rest is a gap in the
    /// list wherever the match falls through. `each_key_is_named_once`
    /// cannot see it: it reads the table, and the table says the row has a
    /// `per_toy` and is therefore allowed an empty `does`.
    #[test]
    fn every_row_offered_says_something() {
        for changed in TOYS {
            let here = Here {
                changed,
                ..everywhere()
            };

            for bound in BOUND.iter().filter(|bound| bound.needs.met(here)) {
                assert!(
                    !bound.says(here).trim().is_empty(),
                    "{} says nothing at {:?}",
                    bound.shown,
                    changed
                );
            }
        }
    }
}
