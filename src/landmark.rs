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

use crate::{rooms, spa, tesseract, village};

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

/// Every one of them, rooms first and then the things inside a room.
pub fn all(reaches: f32) -> Vec<Landmark> {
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

        out.push(Landmark {
            slug: shot.slug,
            at,
            looking,
            at_the_end: shot.at_the_end,
        });
    }

    // **The hall, which has no staged pose of its own**, its picture
    // being `media/screenshot.png` and worked out from a cabinet. Where
    // this one starts you is where the game starts you, which is the one
    // account of that: `room::Room::doorway`.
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
pub fn of(reaches: f32, slug: &str) -> Option<Landmark> {
    all(reaches).into_iter().find(|one| one.slug == slug)
}

/// Every word, in the order they are listed, for a message that has to say
/// what it would have taken.
pub fn slugs(reaches: f32) -> Vec<&'static str> {
    all(reaches).into_iter().map(|one| one.slug).collect()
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
        let mut said = slugs(reaches());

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
        let said = slugs(reaches);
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
    #[test]
    fn an_unknown_word_names_nothing() {
        assert!(of(reaches(), "the-moon").is_none());
        assert!(of(reaches(), "pool").is_some());
    }
}
