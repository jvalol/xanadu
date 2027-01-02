//! Somewhere in the building worth starting at, by name. Spec 0202.
//!
//! **Jake, 2026-12-08: a command so I can start in any notable landmark,
//! like the pool, and keep it in sync as landmarks get added.** The second
//! half is the whole of the problem. `./poses` already turns a word into a
//! frame, by keeping the seven numbers somebody read off a screenshot, and
//! seven numbers are a second account of where a thing is: spec 0201 moved
//! the pool twice in one afternoon and a kept pose would have pointed at
//! the floor both times.
//!
//! So nothing here is a coordinate. Every landmark is worked out from the
//! module that owns the thing it names, and the rooms are taken whole from
//! `rooms::shots`, which already does that and is already held to standing
//! inside the room it names. Adding a room to that list adds a landmark.
//! Moving a room moves its landmark.
//!
//! What a hand-written list is still needed for is the places inside a room
//! that have no picture of their own: the pool is in the baths and the
//! baths is the room. Those are below, and each one is one line off the
//! geometry rather than a position.

use glam::{vec3, Vec3};

use crate::{chess, rooms, spa, tesseract, village};

/// A place and which way to face from it.
pub struct Landmark {
    /// The word `--go` takes.
    pub slug: &'static str,
    /// Where your feet go, in the order `rooms::aimed` reads: the eye is
    /// added from `crate::EYE` rather than written into this.
    pub at: Vec3,
    /// A point in the world to look at.
    pub looking: Vec3,
    /// Whether the place is only there with the trail answered.
    pub at_the_end: bool,
}

/// How far in front of the runestone's face the game opens, and how far
/// aside.
///
/// Five and a half metres takes the whole of a 3.6 metre stone without
/// tipping your head back, and two and a half aside is what moves the
/// bridge's own line out from behind it.
const STANDS_OFF: f32 = 5.5;
const STANDS_ASIDE: f32 = 2.5;

/// Every one of them, rooms first and then the things inside a room.
///
/// **`far` is how much of the bridge stands**, which only the bridge's
/// own entry reads. A landmark is somewhere to go and the rest of them
/// are in a building that does not grow; Bifröst does, and a word that
/// stands you in front of it has to know how much of it there is to
/// look at.
pub fn all(reaches: f32, far: f32) -> Vec<Landmark> {
    let mut out = Vec::new();

    // **The rooms, taken off the pictures.** Not copied: `rooms::shots` is
    // the one account of where each room is worth standing, it is worked
    // out from each room's own geometry, and `rooms::tests` already holds
    // every entry of it to being inside the room it names. A room with no
    // pose of its own is one that cannot be reached by standing anywhere,
    // which is the hall, whose picture is its own staged thing, and the
    // tesseract, which is nowhere in the building's coordinates at all.
    for shot in rooms::shots(reaches) {
        let Some((at, looking)) = shot.pose else {
            continue;
        };

        if shot.slug == tesseract::SLUG {
            continue;
        }

        // **Except the bridge, which is not the same size twice.** The
        // shot is taken at the end and aims at the finished curve, 360
        // metres out and 433 up; asked at one span that is empty sky
        // with the work on the bottom edge of the frame. Jake, having
        // been stood there: *fix the bridge landmark aim.* Both poses
        // come off `bridge::seen_from`, so the picture and the word
        // cannot drift apart over where you stand.
        //
        // **And it is not a place you only reach at the end**, which is
        // the other half of the same thing. Jake, 2026-12-19: *take the
        // at_the_end flag off the bridge landmark.* The flag answers the
        // trail before the window opens, so a bare `--go bridge` built
        // the finished arc whatever the run had reached, and the word
        // could not show you the one you were actually building. The
        // foot has stood from the first minute since spec 0054 and a
        // span arrives per answer, so there is a bridge to go to on the
        // first frame of a fresh game.
        //
        // The shot keeps the flag. A photograph of a bridge that stops
        // in the air is the thing spec 0135 put it there for.
        // **And the waystation with it.** Spec 0428 stands a shelter on
        // the landing at the head of the work, which travels up the arc
        // as the work does, so its word wants the live reach for the
        // same reason the bridge's does and is there on the first span
        // for the same reason.
        let bridge = shot.slug == crate::bridge::SLUG;
        let station = shot.slug == crate::bridge::STATION_SLUG;

        let (at, looking) = if bridge {
            crate::bridge::seen_from(reaches, far)
        } else if station {
            crate::bridge::station_seen_from(reaches, far)
        } else {
            (at, looking)
        };

        out.push(Landmark {
            slug: shot.slug,
            at,
            looking,
            at_the_end: shot.at_the_end && !bridge && !station,
        });
    }

    // **The stone out in the field, which is where the game opens.**
    // Jake, 2026-12-17: *instead of starting in the arcade start in front
    // of the stone that gives clues to where the trail ends: valhalla.*
    //
    // In front of its carved face, which is the side the ledger slab lies
    // on, and a little aside so the stone does not stand in front of the
    // bridge it is about: from here the rainbow's stub is off to one side
    // and the building is behind your shoulder. Far enough back that the
    // whole stone is in the frame without looking up at it.
    //
    // Named here rather than in `main`, the same as the pool's metre and
    // a half off the coping: where the stone is belongs to `bridge`, and
    // where a person stands to read it belongs to this list.
    let (stone, size) = crate::bridge::runestone_at(reaches);

    out.push(Landmark {
        slug: "stone",
        at: vec3(stone.x + STANDS_OFF, 0.0, stone.z + STANDS_ASIDE),
        // the top of the carved band, which lifts the frame off the grass
        // and puts the bridge's own stub in the sky beside the stone. The
        // band's middle was level, and level here is a lot of lawn.
        looking: vec3(
            stone.x,
            stone.y - size.y * 0.5 + size.y * crate::bridge::FACE_TO,
            stone.z,
        ),
        at_the_end: false,
    });

    // **The hall, which has no staged pose of its own**, its picture
    // being `media/screenshot.png` and worked out from a cabinet. It
    // stands you in the doorway, which is where the game used to open and
    // is still the one account of where that is: `room::Room::doorway`,
    // which R also comes back to.
    let room = crate::room::Room::of(crate::games());
    let door = room.doorway();

    out.push(Landmark {
        slug: "hall",
        at: door,
        looking: vec3(door.x, door.y + crate::EYE, door.z + 6.0),
        at_the_end: false,
    });

    // **And the things inside a room.** A landmark is finer than a room:
    // the pool is what Jake asked for by name and the baths is the room it
    // is in. Each of these reads the geometry rather than a position.
    let (pool, pool_size, _) = spa::pool(reaches);

    // **On the deck at the shallow end, looking the length of it.** Jake,
    // 2026-12-08: *the starting point for the pool shouldn’t be in it. it
    // should on the ground facing it.* The first build put you in the
    // water, on `spa::afloat`, which is a place to be rather than a place
    // to arrive: you cannot see the room you have just been dropped into
    // with your chin at the surface of it.
    //
    // A metre and a half back from the coping, which is far enough that
    // the near lip is in the frame and not under your feet.
    // the chess table in the wing's ground storey, from the side you
    // come in by. Spec 0356.
    //
    // **Off the corner and not square on.** Stood on the board's own
    // line you are behind a chair, and a chair back fills the lower half
    // of the frame; from the corner the table, both chairs and the
    // pedestal under it are all in it.
    //
    // **White's corner and not black's**, since spec 0360: you play
    // white and white moves first, so arriving at the far end is
    // arriving to look at somebody else's game. The same corner view,
    // the other end of the table. White is the board's `-z` side.
    let board = chess::at(reaches);

    out.push(Landmark {
        slug: "chess",
        at: vec3(board.x + 1.7, 0.0, board.z - 1.7),
        looking: vec3(board.x, chess::UP, board.z),
        at_the_end: false,
    });

    out.push(Landmark {
        slug: "pool",
        at: vec3(pool.x, spa::floor(), pool.z - pool_size.y * 0.5 - 1.5),
        looking: vec3(pool.x, pool.y, pool.z + pool_size.y * 0.5),
        at_the_end: false,
    });

    let (tub, tub_wide, _) = spa::tub(reaches);

    out.push(Landmark {
        slug: "tub",
        at: vec3(tub.x, spa::floor(), tub.z - tub_wide * 0.5 - 1.4),
        looking: vec3(tub.x, tub.y, tub.z),
        at_the_end: false,
    });

    let sauna = spa::sauna(reaches);

    out.push(Landmark {
        slug: "sauna",
        at: vec3(
            sauna.center().x,
            spa::floor(),
            sauna.max.z + spa::SAUNA_SWINGS + 0.6,
        ),
        looking: vec3(sauna.center().x, sauna.center().y, sauna.center().z),
        at_the_end: false,
    });

    // the foot of the way in, looking back up it. Spec 0201 made this a
    // flight rather than a doorway and it is the one part of that room
    // nothing else is pointed at.
    let shaft = spa::well(reaches);

    out.push(Landmark {
        slug: "well",
        at: vec3(shaft.center().x, spa::floor(), shaft.max.z + 1.2),
        looking: vec3(
            shaft.center().x,
            -crate::cellar::DOWN + 1.0,
            shaft.min.z + 0.5,
        ),
        at_the_end: false,
    });

    // **Glasir, which is the one thing up there worth being sent to.**
    // Spec 0299. The hall's own landmark stands you inside it, so before
    // this the yard had no word at all: the way to look at the tree was
    // to arrive at the hall and walk out of it.
    //
    // South of the tree and twenty-two metres off, which is most of the
    // yard: at twelve the crown was the whole frame, a tree of fourteen
    // metres across needing about half as far again as it is wide to be
    // seen as one thing. Still looking up at it, the painting's own view
    // being from underneath.
    let tree = crate::valhalla::glasir(reaches);

    out.push(Landmark {
        slug: "glasir",
        at: vec3(tree.at.x - 1.5, tree.at.y, tree.at.z - 22.0),
        looking: tree.at + Vec3::Y * tree.tall * 0.58,
        // only standing once the bridge is finished, like the hall
        at_the_end: true,
    });

    // down the street rather than across it, which is the fifty eight.
    // The village is staged by `--screenshot=village` and not by
    // `rooms::shots`, so this one is written here.
    let houses = village::at(reaches);

    out.push(Landmark {
        slug: "village",
        at: vec3(houses.x - village::STREET_LONG * 0.4, houses.y, houses.z),
        looking: houses,
        at_the_end: false,
    });

    out
}

/// The one a word names, if it names one.
pub fn of(reaches: f32, far: f32, slug: &str) -> Option<Landmark> {
    all(reaches, far).into_iter().find(|one| one.slug == slug)
}

/// Every word, in the order they are listed, for a message that has to say
/// what it would have taken.
pub fn slugs(reaches: f32, far: f32) -> Vec<&'static str> {
    all(reaches, far).into_iter().map(|one| one.slug).collect()
}

/// Where a landmark's own coordinates put a body on the round world.
///
/// **Carried for Valhalla's and laid for every other**, per spec 0296. The
/// hall rides the ground rigidly from the bridge's top, so its coordinates
/// are its own frame and placing one bends it: `--go valhalla-hall` arrived
/// twenty-two metres west of the hall, in the air.
///
/// **Said once because four places ask it.** The game sets a pose from the
/// command line and again from a staged start, and the tests fly up from
/// every landmark and walk about in every landmark. Three of the four had
/// the line and the fourth did not, so flying up inside the hall flew out
/// through its roof and the test blamed the roof. Nothing said which map a
/// landmark is read through, because the answer was written out four times.
pub fn posed(reaches: f32, flat: Vec3) -> Vec3 {
    crate::valhalla::carries_pose(reaches, flat).unwrap_or_else(|| crate::world::placed(flat))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        crate::room::Room::of(crate::games()).reaches
    }

    /// Spec 0202: a word names at most one place.
    #[test]
    fn no_two_landmarks_share_a_word() {
        let mut said = slugs(reaches(), 1.0);

        said.sort_unstable();

        let mut once = said.clone();

        once.dedup();

        assert_eq!(said, once, "two landmarks answer to one word: {:?}", said);
    }

    // **And the one that walks is in `main`**, not here. Whether you can
    // stand somewhere is a question about the whole building, including
    // everything outdoors, which only `Arcade::standing_on` gathers:
    // `tests::you_can_stand_in_every_landmark`.

    /// Spec 0202: every room with a picture can be started in by name.
    ///
    /// **The sync, written as a test rather than hoped for.** `rooms::shots`
    /// is where a new room is registered, so a room added there and not
    /// here fails this. The two that carry no pose carry none on purpose
    /// and are named, so adding a third silently is not a thing either.
    #[test]
    fn every_photographed_room_can_be_started_in() {
        let reaches = reaches();
        let said = slugs(reaches, 1.0);
        let mut missing = Vec::new();

        for shot in rooms::shots(reaches) {
            if shot.pose.is_none() || shot.slug == tesseract::SLUG {
                continue;
            }

            if !said.contains(&shot.slug) {
                missing.push(shot.slug);
            }
        }

        assert!(
            missing.is_empty(),
            "a room is photographed and cannot be started in: {:?}",
            missing
        );
        // the control: a list that skipped every shot would pass the
        // assertion above and say nothing at all.
        assert!(
            said.len() > rooms::shots(reaches).len() / 2,
            "only {} landmarks against {} shots, so this is asking nothing",
            said.len(),
            rooms::shots(reaches).len()
        );
    }

    /// Spec 0202: a word that names nothing comes back as nothing rather
    /// than as the first in the list.
    /// `--go bridge` looks at the bridge that stands, not the one that
    /// will stand.
    ///
    /// **Jake, 2026-12-19:** *fix the bridge landmark aim.* The pose came
    /// off `rooms::shots`, which is a picture taken at the end and aims
    /// a third of the way along the finished curve: 360 metres west and
    /// 433 up. At one span the deck is 200 metres long and 38 high, so
    /// the word stood you facing empty sky with the whole of the work on
    /// the bottom edge of the frame.
    ///
    /// Asked of the deck itself rather than of an angle, because the
    /// deck is the thing that has to be in the picture.
    #[test]
    fn the_bridge_is_looked_at_wherever_it_has_reached() {
        let reaches = reaches();

        for span in 1..=crate::bridge::SPANS {
            let far = span as f32 / crate::bridge::SPANS as f32;
            let place = of(reaches, far, crate::bridge::SLUG).expect("the bridge landmark");

            assert!(
                crate::bridge::on_the_deck(reaches, place.looking, far).is_some(),
                "at {} of {} spans, --go bridge looks at {:.0} {:.0} {:.0}, \
                 which is not on a deck {:.0} m long and {:.0} m high",
                span,
                crate::bridge::SPANS,
                place.looking.x,
                place.looking.y,
                place.looking.z,
                crate::bridge::grown(far).0,
                crate::bridge::grown(far).1
            );
        }
    }

    /// And going to it does not answer the trail on the way.
    ///
    /// **Jake, 2026-12-19:** *take the at_the_end flag off the bridge
    /// landmark.* `done_already` reads the flag before a window opens,
    /// so a bare `--go bridge` filled the trail and built the finished
    /// arc whatever the run had reached: the word could not show you the
    /// bridge you were actually building. The foot has stood from the
    /// first minute since spec 0054.
    ///
    /// Paired with Valhalla's hall, which is a place you really do only
    /// reach at the end, so this cannot pass by the flag being off
    /// everywhere.
    #[test]
    fn the_bridge_is_somewhere_to_go_before_the_trail_is_answered() {
        let reaches = reaches();

        assert!(
            !of(reaches, 1.0, crate::bridge::SLUG)
                .expect("the bridge landmark")
                .at_the_end,
            "going to the bridge answers the trail, so it is always finished"
        );

        assert!(
            of(reaches, 1.0, "valhalla-hall")
                .expect("the hall landmark")
                .at_the_end,
            "the hall is reachable without the bridge having risen to it"
        );
    }

    #[test]
    fn an_unknown_word_names_nothing() {
        assert!(of(reaches(), 1.0, "the-moon").is_none());
        assert!(of(reaches(), 1.0, "pool").is_some());
    }
}
