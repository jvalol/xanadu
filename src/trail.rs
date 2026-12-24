//! What the building has given up to you, room by room. Spec 0036.
//!
//! **This is the plumbing and not the trail.** Spec 0036 is a trail through
//! every room, and it is waiting on which room is at the end of it. What it
//! says can be built first is the part underneath: the building has eleven
//! rooms and no idea what you have already done in any of them. Four refer
//! to each other and the other seven are sealed.
//!
//! So this records, and nothing more. Nothing here is drawn, nothing is
//! counted at you, and a run that never finds the trail is a run where this
//! fills up and is never read. That is deliberate: spec 0036's rule is that
//! somebody who never finds the trail should not be able to tell it is
//! there.
//!
//! **A room gives up its answer, it does not get a tick.** The register
//! already does the whole pattern and is the reason this has the shape it
//! has: you walk the diagonal, you come away carrying a guest the hotel
//! cannot house, and the desk takes it out of your hand. The clue is the
//! receipt for doing the room properly, so what is recorded is that the
//! room gave something up, in the order the rooms gave.
//!
//! **Why not `noise::Room`.** That enum says which room you are standing
//! in, worked out from where your feet are, for deciding what you can hear.
//! It has a stair and a field, which ask you nothing, and it has no hotel,
//! no register and no gallery, which ask you the three hardest questions in
//! the building. The two lists overlap and answer different questions, so
//! each says its own, and this one is named for the asking rather than for
//! the standing.

/// A room that asks you something, named by what it asks.
///
/// **Only the rooms whose question is already in the code.** Spec 0036 is
/// plain that a room needing an object planted in it to join the trail is a
/// room the trail is wrong about, so nothing is listed here on the strength
/// of a room being nice to visit. The rest arrive as their rooms grow a
/// moment worth recording, and `Trail` does not care how many there are.
///
/// **And the tesseract came off and went back on.** It came off on
/// 2026-11-18. Jake, trying to write the stone's line for it: it is too
/// complicated for a layperson, and if even he does not understand it then
/// it stays in the building and comes out of the requirements. What put it
/// back on 2026-12-17 is spec 0301 asking a different thing of it: not the
/// room's puzzle, which is what he threw out, but one step through its
/// door, the room being the plainest endless thing in the building and the
/// story now being about endless things. That reason is on
/// `SteppedIntoTheTesseract` itself.
///
/// **Five, where there were six.** The field went on 2026-11-18, the day it
/// arrived. It was written first on the grounds that it was free, spec
/// 0118's stone standing out in the field, so anybody who could read the
/// stone had answered it already and it was never the line the stone named.
/// Jake, looking at it in the game: by the time you'd see it you've already
/// gotten there. A rung everybody is standing on before they can learn the
/// ladder is there is not a rung, and the count it padded was the only thing
/// it did.
///
/// **Six, where there were seven, where there were five, where there were
/// eight.** Jake,
/// 2026-11-18, asked what the trail actually is and whether it is the most
/// interesting way to unlock the bridge. It was not, and the plainest
/// reason was arithmetic: the five covered four rooms out of eleven, two of
/// them the same room, and two of the five fired on walking into a place
/// rather than on doing anything there. The baths and the nook each already
/// ask something with a test behind it, so they join and nothing is
/// planted, which is this spec's own rule.
///
/// **And the order they are written in is the order they are asked for.**
/// Spec 0118's stone names the first one not yet given, so this list stops
/// being a set the moment anything reads it in order. Two of the seven are
/// fixed by the building rather than by taste, and both are checked by
/// `tests::nothing_is_asked_for_before_its_room_can_be_reached`:
///
/// - The case before the pool. `room::open` is the case over the way down,
///   the cellar is at the foot of that stair, and the baths' doorway is cut
///   in the wall the baths share with the cellar.
/// - The wall before the sun. The ride runs past `beyond::at`, which is
///   inside `behind::inside`.
///
/// Nothing else in the building is ever shut: `room::open`, `sauna_open`,
/// `baths_open` and `mirror_open` are the whole list of things that are one
/// way or the other, and the way in behind the hall's end wall is an
/// opening rather than a door.
///
/// The rest is a curve, easiest first, and the tail is the argument worth
/// keeping: the cube is the hardest thing in the building and is fifth
/// rather than last, so what stands between you and a finished bridge at
/// the end is the ride out at true scale rather than a Rubik's cube. Jake
/// settled this on 2026-11-18.
///
/// **Five, where there were eight.** Spec 0063 parked the hotel, the
/// register and the imaginarium, which between them asked three of them:
/// walking the diagonal, handing what it left you to the desk, and working
/// one of the imaginarium's hatches. That makes the bridge easier to reach,
/// which is a real change and is probably the right one: eight was a
/// checklist of a length nobody had measured against how long this building
/// takes to walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asked {
    /// Diving into the set on the gallery's back wall, past `mandel::DIVED`
    /// of the view it opens on. Spec 0039.
    ///
    /// The easiest of the five and the one that teaches what the other
    /// four are about: the picture has no bottom, and the readout on the
    /// panel is counting how far in you have gone.
    DivedIntoTheSet,
    /// Stepping into the room behind the gallery's sixth display, which is
    /// eight rooms that are one room. Spec 0021.
    ///
    /// **Stepping in and not finding the way out.** Jake took this room
    /// off the trail on 2026-11-18, on the grounds that it is too
    /// complicated for a layperson and that nothing that hard belongs
    /// between somebody and the end of the trail. What is asked here is
    /// one step through a door, which is not that room's puzzle: you are
    /// inside, the station is given, and whether you ever work out where
    /// you are is your own business.
    SteppedIntoTheTesseract,
    /// Walking the mirrored corridor as far as its far end. Spec 0061.
    ///
    /// **The far end and not the doorway**, because the room is the walk:
    /// it is the only place in the building that shows you yourself, and
    /// it only shows you anything while you are moving down it.
    WalkedTheMirrors,
    /// Walking through the glass over the nook and coming out in the copy
    /// of that room on the other side. Spec 0133, and `went_through` is
    /// the moment the fold turns over.
    CrossedTheGlass,
    /// Walking in to the sun at the middle of spec 0015's room, the one
    /// with the planets and the moons going round it.
    ///
    /// **The first sun and not the far one.** It was the ride arriving at
    /// spec 0018's sun, which is thirty metres past a door, and then where
    /// you stand out there, which is four metres past the same door. Jake,
    /// 2026-11-21: the first sun in the other room is the far more
    /// impressive place to register having arrived at the sun. It is
    /// eighty metres in from the way in, through the whole model, and what
    /// you arrive at is a sun with the planets turning round it rather
    /// than a ball on a slab.
    ///
    /// **Last, and it has to be.** It is the deepest thing in the
    /// building: eighty metres in through a model, in a room reached by
    /// walking through a wall that nothing marks.
    ReachedTheSun,
}

impl Asked {
    /// Every question the building asks, in the order they are written.
    ///
    /// **One list, so that a room which starts asking joins what reads
    /// this without the reader being touched.** Spec 0054's bridge is
    /// there once all of these have been given, and the alternative was a
    /// number written down in that file, which goes stale the first time
    /// this enum grows.
    ///
    /// Nothing in Rust counts an enum's variants, so what keeps this
    /// honest is `tests::every_one_of_them_is_in_every`, whose match is
    /// exhaustive: a new variant stops that test compiling, and the test
    /// then says this list is short.
    /// What this station is called when it is written down. Spec 0120.
    ///
    /// **A name and not a number.** The file is a list of what somebody
    /// did and is meant to be readable, which is the only register this
    /// building has; and a number would be an index into `every`, which
    /// has been reordered twice in a fortnight and would silently turn an
    /// old file into a different trail.
    ///
    /// **A match and not a table**, so a station added to this enum stops
    /// it compiling rather than being quietly unwritable.
    pub fn named(self) -> &'static str {
        match self {
            Asked::DivedIntoTheSet => "dived-into-the-set",
            Asked::CrossedTheGlass => "crossed-the-glass",
            Asked::SteppedIntoTheTesseract => "stepped-into-the-tesseract",
            Asked::WalkedTheMirrors => "walked-the-mirrors",
            Asked::ReachedTheSun => "reached-the-sun",
        }
    }

    /// The station of that name, or nothing.
    ///
    /// **Nothing rather than an error, and that is the whole of what this
    /// is for.** `Asked` has changed three times in a fortnight: the
    /// tesseract came out of it, the field came out of it, and the order
    /// became a curve. A file written by an arcade of a fortnight ago has
    /// to open, and a name this one no longer knows is a room that no
    /// longer asks rather than a broken save.
    ///
    /// Read off `every` rather than matched, so there is one list of the
    /// names and it is `named`.
    pub fn of_name(name: &str) -> Option<Asked> {
        Asked::every()
            .iter()
            .find(|one| one.named() == name)
            .copied()
    }

    pub fn every() -> &'static [Asked] {
        &[
            Asked::DivedIntoTheSet,
            Asked::SteppedIntoTheTesseract,
            Asked::WalkedTheMirrors,
            Asked::CrossedTheGlass,
            Asked::ReachedTheSun,
        ]
    }
}

/// Where the building asks this one, as a spot on the floor to point at.
///
/// **A match and not a table**, the idiom `bridge::room_colour` already
/// uses here: a station added to [`Asked`] stops the build on this line
/// rather than quietly having nowhere to be.
///
/// **Each answer comes from its own room's code.** The set asks
/// `mandel::panel`, the glass asks `glass::ball`, the tesseract asks
/// `display::stands`, the mirrors ask `mirrors::far_end` and the sun asks
/// `behind::sun_at`. A second list of coordinates is the fault this
/// building has written down under ten other names, and the shape it would
/// take here is a marker standing on an empty patch of floor.
///
/// `None` where the room has not built the thing yet, which is a bench that
/// is not there and a bookcase with no leaf in it.
pub fn stands_at(what: Asked, room: &crate::room::Room) -> Option<glam::Vec3> {
    let reaches = room.reaches;

    Some(match what {
        Asked::DivedIntoTheSet => crate::mandel::panel(reaches).0,
        Asked::CrossedTheGlass => crate::glass::ball(reaches).0,
        Asked::SteppedIntoTheTesseract => {
            crate::display::stands(reaches, crate::display::tesseract())
        }
        Asked::WalkedTheMirrors => crate::mirrors::far_end(),
        Asked::ReachedTheSun => crate::behind::sun_at(reaches),
    })
}

/// What the building has given up, in the order it gave.
///
/// A list rather than a set of flags, because the order is the only thing
/// here that could ever mean anything: two rooms answered is not the same
/// as two rooms answered in that order, and a flag per room throws that
/// away. It is also what stops this becoming the checklist spec 0036 says
/// it must not be, since a list of what happened is not a list of what has
/// not.
/// The word that marks a laid span in the trail's file. Spec 0314.
pub const LAID: &str = "laid";

#[derive(Clone, Debug, Default)]
pub struct Trail {
    given: Vec<Asked>,
    /// And which of them the crane has laid. Spec 0314.
    ///
    /// **A subset of `given` and never anything else.** Answering a room
    /// earns a span; laying it is a thing you do at the head of the work,
    /// and until you have gone up and done it the span is owed. Nothing
    /// can be laid that was not first given, which `lay_one` is the only
    /// way in.
    laid: Vec<Asked>,
}

impl Trail {
    pub fn new() -> Self {
        Self {
            given: Vec::new(),
            laid: Vec::new(),
        }
    }

    /// A room gave up its answer.
    ///
    /// **Saying it twice is not two answers.** You can walk the diagonal
    /// again, and spec 0032 says so in as many words: walk it again and it
    /// will have found somebody else. The building wants to know that the
    /// room has been done, not how many times, and a count here would be a
    /// score.
    pub fn gave(&mut self, what: Asked) {
        if !self.given.contains(&what) {
            self.given.push(what);
        }
    }

    /// In the order they were given.
    pub fn given(&self) -> &[Asked] {
        &self.given
    }

    /// And those of them whose span is standing. Spec 0314.
    pub fn laid(&self) -> &[Asked] {
        &self.laid
    }

    /// How many spans have been earned and not yet laid.
    pub fn owes(&self) -> usize {
        self.given.len() - self.laid.len()
    }

    /// Lay the next one, which is the earliest given that is not laid.
    ///
    /// **In the order they were given and not the order you ask.** The
    /// crane lays road, and road is laid from the end of the road: which
    /// room you answered has nothing to say about which metre of deck
    /// comes next.
    pub fn lay_one(&mut self) -> Option<Asked> {
        let next = *self.given.iter().find(|one| !self.laid.contains(one))?;

        self.laid.push(next);

        Some(next)
    }

    /// What this trail looks like written down. Spec 0120.
    ///
    /// One station per line, by name, in the order they were given, which
    /// is the only thing in here that means anything. A trailing newline,
    /// so the file is a file rather than a line.
    pub fn written(&self) -> String {
        self.given
            .iter()
            .map(|one| match self.laid.contains(one) {
                // **A mark and not a count.** Spec 0314 needed the file to
                // remember which spans are standing, and a number of them
                // at the top would be the one thing spec 0036 says this
                // file must never grow into. A word after the name says
                // the same without counting anything.
                true => format!("{} laid\n", one.named()),
                false => format!("{}\n", one.named()),
            })
            .collect()
    }

    /// And a trail read back out of that. Spec 0120.
    ///
    /// **Nothing in here can fail.** A name nothing answers to is
    /// skipped, a blank line is skipped, surrounding space is ignored,
    /// and a station written twice is given once, which `gave` already
    /// does. What a file cannot do is stop the building opening, so there
    /// is no error to return and nothing to decide at the call.
    pub fn read_back(text: &str) -> Self {
        let mut out = Self::new();

        for line in text.lines() {
            let mut words = line.split_whitespace();
            let Some(one) = words.next().and_then(Asked::of_name) else {
                continue;
            };

            out.gave(one);

            // and anything else on the line that is not the mark is
            // ignored, the way an unknown name is
            if words.any(|word| word == LAID) {
                out.laid.push(one);
            }
        }

        out
    }

    /// A trail with every question answered and every span laid, which is
    /// what a finished bridge is. Spec 0314.
    ///
    /// **One of these and not one per module.** Since the crane, a
    /// finished bridge is two things rather than one, and the loop that
    /// says so was written out in six places: five of them answered every
    /// room and laid nothing, which is a bridge nobody has built, and the
    /// tests that read them went looking for Valhalla over a stub.
    #[cfg(test)]
    pub fn done() -> Self {
        let mut out = Self::new();

        for one in Asked::every() {
            out.gave(*one);
            out.lay_one();
        }

        out
    }

    /// Whether the building has given up anything at all.
    ///
    /// **There is no `len` and no `has`.** A room that wants either can
    /// read `given`, and writing them before anything asked would be two
    /// more ways to say what one list already says. Spec 0036 is also
    /// plain about what a count must never become: no panel of ticks, no
    /// "3 of 8 found".
    pub fn is_empty(&self) -> bool {
        self.given.is_empty()
    }
}

#[cfg(test)]
mod tests {
    /// Spec 0314: a span is laid once, in the order the rooms gave them.
    #[test]
    fn spans_are_laid_in_the_order_they_were_given() {
        let every = Asked::every();
        let mut trail = Trail::new();

        for one in every.iter().take(3).rev() {
            trail.gave(*one);
        }

        assert_eq!(trail.owes(), 3, "three given and none laid");
        assert_eq!(
            trail.lay_one(),
            Some(every[2]),
            "the first given is laid first"
        );
        assert_eq!(trail.lay_one(), Some(every[1]));
        assert_eq!(trail.lay_one(), Some(every[0]));
        assert_eq!(
            trail.lay_one(),
            None,
            "a fourth span out of three questions"
        );
        assert_eq!(trail.owes(), 0, "all three laid and still owing");
    }

    /// Spec 0314: and the file remembers which of them are standing.
    ///
    /// **Because the deck is read off them.** A run that laid two spans
    /// and was reopened with the mark lost would hand the player a bridge
    /// shorter than the one they walked, with the crane holding stones
    /// they had already laid.
    #[test]
    fn a_laid_span_comes_back_laid() {
        let every = Asked::every();
        let mut trail = Trail::new();

        trail.gave(every[0]);
        trail.gave(every[1]);
        trail.lay_one();

        let back = Trail::read_back(&trail.written());

        assert_eq!(back.given(), trail.given(), "the given came back wrong");
        assert_eq!(back.laid(), trail.laid(), "the laid came back wrong");
        assert_eq!(
            back.owes(),
            1,
            "one of two laid and it owes {}",
            back.owes()
        );
    }

    use super::*;

    /// Where each one sits in `Asked::every`, by a match the compiler
    /// makes you finish.
    ///
    /// **Two halves, and neither is enough alone.** Adding a variant to
    /// the enum stops this compiling, which is what sends you here. Adding
    /// it here and not to `every` gives it an index past the end of that
    /// list, which is what `every_one_of_them_is_in_every` catches. The
    /// first version of this was a match that returned its own argument,
    /// which clippy is right to call needless: it forced an edit and
    /// checked nothing.
    fn sits_at(what: Asked) -> usize {
        match what {
            Asked::DivedIntoTheSet => 0,
            Asked::SteppedIntoTheTesseract => 1,
            Asked::WalkedTheMirrors => 2,
            Asked::CrossedTheGlass => 3,
            Asked::ReachedTheSun => 4,
        }
    }

    /// Spec 0118: the stone never names a room there is no way into.
    ///
    /// **It used to be an order and is now a place.** Two of the five were
    /// behind doors another station opened, the case before the pool and
    /// the wall before the sun, and what this test held was the pair's
    /// order in `every`. Spec 0301's five are not behind each other at
    /// all: every one of them can be walked to from the door on a run
    /// that has answered nothing, so there is no order left to hold and
    /// the stone may name any of them first.
    ///
    /// What is worth holding instead is the thing that would make that
    /// false. The building shuts four things, and two of them, the
    /// cellar's case and the baths' leaf, are the way into rooms nothing
    /// else reaches: a station down there is a station behind a door
    /// again. So this says none of them is down there, and a sixth that
    /// went into the cellar would arrive here rather than in a run.
    #[test]
    fn nothing_is_asked_for_in_a_room_that_is_shut() {
        let room = crate::room::Room::of(crate::games());

        for what in Asked::every() {
            let Some(at) = stands_at(*what, &room) else {
                continue;
            };
            let where_ = crate::noise::room_at(room.reaches, at);

            assert!(
                !matches!(
                    where_,
                    crate::noise::Room::Cellar
                        | crate::noise::Room::Baths
                        | crate::noise::Room::Stair
                ),
                "{:?} is asked for in the {:?}, which is behind the one door \
                 nothing else in the trail opens",
                what,
                where_
            );
        }
    }

    /// Spec 0054. What it is guarding is a bridge that would quietly open
    /// one room early.
    #[test]
    fn every_one_of_them_is_in_every() {
        let listed = Asked::every();

        for (at, one) in listed.iter().enumerate() {
            assert_eq!(
                sits_at(*one),
                at,
                "{:?} is listed at {} and belongs at {}",
                one,
                at,
                sits_at(*one)
            );
        }

        // and a variant that was given an index and never listed sits off
        // the end of it
        for one in listed {
            assert!(sits_at(*one) < listed.len(), "{:?} is not in every", one);
        }

        let mut sorted = listed.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), listed.len(), "something is in it twice");
    }

    #[test]
    fn it_starts_with_nothing() {
        let trail = Trail::new();

        assert!(trail.is_empty());
        assert!(trail.given().is_empty());
    }

    #[test]
    fn a_room_that_answers_twice_answered_once() {
        let mut trail = Trail::new();

        trail.gave(Asked::DivedIntoTheSet);
        trail.gave(Asked::DivedIntoTheSet);

        assert_eq!(
            trail.given().len(),
            1,
            "diving into the set again scored again"
        );
    }

    /// Spec 0120: what is written comes back in the order it went.
    ///
    /// **Not in `every` order**, which is what a set of flags would give
    /// back and is the one thing the record is not: the kerbs and the
    /// ledger both read the order, so a round trip that sorted would
    /// repaint somebody's bridge.
    #[test]
    fn what_is_written_comes_back_in_the_order_it_went() {
        let mut trail = Trail::new();

        trail.gave(Asked::ReachedTheSun);
        trail.gave(Asked::DivedIntoTheSet);
        trail.gave(Asked::SteppedIntoTheTesseract);

        let back = Trail::read_back(&trail.written());

        assert_eq!(
            back.given(),
            trail.given(),
            "a trail written out and read back is a different trail"
        );
        assert_ne!(
            back.given(),
            &[
                Asked::DivedIntoTheSet,
                Asked::SteppedIntoTheTesseract,
                Asked::ReachedTheSun
            ],
            "it came back in `every` order, so the order was not kept and \
             the one thing in the record that means anything is gone"
        );
    }

    /// Spec 0120: a file from an older arcade still opens.
    ///
    /// **Which is a thing that has already happened four times.** The
    /// tesseract came out of `Asked` on 2026-11-18, the field came out the
    /// same day, the order became a curve, and spec 0301 replaced four of
    /// the five outright. A save written before any of those names a
    /// station this arcade no longer has, and both of the unknown names
    /// here are real ones: one from each of those two days.
    #[test]
    fn a_file_from_an_older_arcade_still_opens() {
        let older =
            "reached-the-sun\nturned-the-sixth-display\nopened-the-case\ndived-into-the-set\n";
        let back = Trail::read_back(older);

        assert_eq!(
            back.given(),
            &[Asked::ReachedTheSun, Asked::DivedIntoTheSet],
            "a name this arcade does not know took the rest of the file \
             with it"
        );
    }

    /// Spec 0120: nothing in a file can stop the building opening.
    ///
    /// Blank lines, space round a name, a name twice, and a file that is
    /// not a trail at all.
    #[test]
    fn nothing_written_in_it_can_break_it() {
        for (text, wants) in [
            ("", 0),
            ("\n\n\n", 0),
            ("  dived-into-the-set  \n", 1),
            ("dived-into-the-set\ndived-into-the-set\n", 1),
            ("{\"given\": [1, 2, 3]}", 0),
            ("\u{0}\u{1}\u{2}", 0),
        ] {
            assert_eq!(
                Trail::read_back(text).given().len(),
                wants,
                "{:?} read back as {} stations",
                text,
                Trail::read_back(text).given().len()
            );
        }
    }

    /// Spec 0120: every station can be written down and read back.
    ///
    /// **The names are their own list and this is what holds it.**
    /// `named` is an exhaustive match, so a station added to the enum
    /// stops that compiling; what nothing else catches is two stations
    /// given the same name, which would make one of them unreadable.
    #[test]
    fn every_station_has_a_name_of_its_own() {
        let mut names: Vec<&'static str> = Asked::every().iter().map(|one| one.named()).collect();
        let many = names.len();

        names.sort_unstable();
        names.dedup();

        assert_eq!(many, names.len(), "two stations share a name");

        for one in Asked::every() {
            assert_eq!(
                Asked::of_name(one.named()),
                Some(*one),
                "{:?} does not come back from its own name",
                one
            );
            assert!(
                !one.named().trim().is_empty(),
                "{:?} has no name to write down",
                one
            );
        }
    }

    #[test]
    fn it_keeps_the_order_they_came_in() {
        let mut one = Trail::new();
        one.gave(Asked::DivedIntoTheSet);
        one.gave(Asked::ReachedTheSun);

        let mut other = Trail::new();
        other.gave(Asked::ReachedTheSun);
        other.gave(Asked::DivedIntoTheSet);

        assert_ne!(
            one.given(),
            other.given(),
            "the same two rooms in either order came out the same, so the \
             order is not kept and a trail cannot be walked backwards"
        );
    }

    /// Spec 0036: every station the building asks has somewhere to be
    /// pointed at.
    ///
    /// **Which is the one thing a marker cannot be wrong about quietly.** A
    /// station with no place draws nothing and reads as a station already
    /// given, which sends somebody looking for a bridge that will not come.
    #[test]
    fn every_station_has_a_place() {
        let room = crate::room::Room::of(crate::games());

        for what in Asked::every() {
            assert!(
                stands_at(*what, &room).is_some(),
                "{:?} is asked for and has nowhere to be",
                what
            );
        }
    }

    /// Spec 0036: no two stations stand in the same place, because the map
    /// points at one at a time and two in one spot is one of them lost.
    #[test]
    fn no_two_stations_stand_in_one_place() {
        let room = crate::room::Room::of(crate::games());
        let places: Vec<(Asked, glam::Vec3)> = Asked::every()
            .iter()
            .filter_map(|what| stands_at(*what, &room).map(|at| (*what, at)))
            .collect();

        for (n, (what, at)) in places.iter().enumerate() {
            for (other, far) in places.iter().skip(n + 1) {
                assert!(
                    at.distance(*far) > 1.0,
                    "{:?} and {:?} are both at {:?}",
                    what,
                    other,
                    at
                );
            }
        }
    }

    /// Spec 0036: the place for a station is one the station's own test
    /// would fire at.
    ///
    /// **Asked of the room's own answer and not of a number in here.**
    /// The sun and the far end of the mirrors are each recorded by a
    /// function that reads where your feet are, and those two are the
    /// ones that can say yes or no about a spot: the other three are a
    /// picture's depth, a layer and a room you are inside, none of which
    /// a point on the floor answers. A marker standing where
    /// the thing that records the station would not fire is a marker
    /// pointing at the wrong floor, which is the whole failure this guards.
    ///
    /// **The sun's is the room and no longer the sun.** Since 2026-12-23
    /// the station is given at the way through the hall's end wall, so
    /// what this asks of its marker is that the marker stands in that
    /// room. It stands at the sun itself, eighty metres further in,
    /// which is where you are going rather than where the building stops
    /// watching.
    #[test]
    fn a_station_stands_where_its_own_room_would_record_it() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;

        let sun = stands_at(Asked::ReachedTheSun, &room).expect("the sun has a place");
        assert!(
            crate::behind::in_the_room(reaches, sun),
            "the sun's marker stands at {:?}, which is not in the room \
             behind the wall",
            sun
        );

        let end = stands_at(Asked::WalkedTheMirrors, &room).expect("the mirrors have a place");
        assert!(
            crate::mirrors::walked_it(end),
            "the mirrors' marker stands at {:?}, which is not the end of them",
            end
        );
    }
}
