//! Which rooms this building photographs, and from where. Spec 0135.
//!
//! **One pose, read twice.** A room's camera is named here and nothing
//! else names one: the picture test that holds the room against its
//! reference reads this, and so does the staged shot that goes on the
//! site. Two lists of one thing drift, and this building has written that
//! down under a dozen names; what it would mean here is a published
//! picture of a room nobody tested, taken from a spot nobody argued about.
//!
//! **Places you stand in**, which is what decides the list. What is behind
//! the wall is nearly black on purpose and the clock and the readout are
//! instrument panels: those are framed to make a test fail cheaply, which
//! is a different job. The village, the field, the horizon and the
//! steading are out of doors.
//!
//! The reasoning for each pose sits with it below, because most of them
//! cost a round or two to arrive at and the reason a camera stands where
//! it does is the part a later hand needs.

use glam::{vec3, Vec3};

use crate::{
    back, bridge, cellar, garden, glass, mandel, mirrors, pond, room, spa, tesseract, valhalla,
};

/// A room, the argument that stages it, and the file its picture lands in.
pub struct Shot {
    /// What `--screenshot` takes, and the name of the reference under
    /// `tests/rooms`.
    pub slug: &'static str,
    /// Where the picture is published, relative to this repo.
    ///
    /// The hall's is `media/screenshot.png` rather than `media/hall.png`,
    /// which is spec 0121's doing and is left alone: that file is what the
    /// site and both readmes already point at.
    pub file: &'static str,
    /// Where the camera stands and what it looks at, or `None` for a room
    /// that poses itself.
    ///
    /// The tesseract is the one of those. It is nowhere in the building's
    /// coordinates, so its slug sets a mode rather than a camera and
    /// `tesseract::posed` is read where that mode is set up.
    pub pose: Option<(Vec3, Vec3)>,
    /// The hour and the sky it is photographed under, for a room with a
    /// sky in it, or `None` for one that is lit from inside.
    ///
    /// **Because a day here is twenty seconds.** A run that stages a shot
    /// takes a few of them, so the sun moves while the photographer is
    /// standing there, and a run that names no hour opens at nought,
    /// which is dawn on day one and day one is a storm. The garden and
    /// the pond came out as two dark pictures of a wet dawn.
    pub when: Option<(f32, &'static str)>,
    /// Whether the room is only reachable with the trail answered.
    ///
    /// Valhalla is. A run staging it has to open as though `--done` were
    /// given, or the photographer stands in a hall that the bridge has not
    /// risen to yet.
    pub at_the_end: bool,
}

/// How high the eye stands over the feet, repeated from `main` so this
/// module can be read on its own.
///
/// It is `crate::EYE` and must stay it; the constant is private to the
/// binary's root and this is a module of that binary, so this is the same
/// number rather than a second one.
fn eye() -> f32 {
    crate::EYE
}

/// What hour a room with a sky in it is photographed at, and under which
/// sky.
///
/// **The village's own numbers, named once.** Spec 0071 picked them for
/// the one outdoor shot this building had, and the garden and the pond
/// are the same question asked again: the published pictures of this
/// building's outdoors should agree about what time of day it is, so
/// this is that number rather than a second one that happens to match.
/// The hour a room open to the sky is photographed at, where it has no
/// better one of its own.
///
/// **A default and not the rule.** Jake, 2026-12-21: *each probably has
/// a best version depending on the time.* `bridge::SHOT_AT` is the
/// first to differ: the pond is at its best here and goes purple by
/// dusk, and the bridge is a pale line here and the brightest thing in
/// its own frame at dusk.
pub const OUTSIDE_AT: f32 = crate::village::SHOT_AT;
pub const OUTSIDE_SKY: &str = crate::village::SHOT_SKY;

/// Where the tiles live, which is not where a published picture lives.
///
/// **A folder of its own, because they are not published one at a
/// time.** What goes on the site is the grid, and `./check-listings`
/// asks that every file in a repo's `media` be shown somewhere or it
/// will rot unseen. That rule is right and these are not an exception to
/// it: a tile is shown, inside the grid, and the grid is checked like
/// any other picture. Putting them a folder down says which kind of
/// thing they are, and the check walks past a directory.
///
/// The hall is the one that is both. Its picture is the building's own
/// `media/screenshot.png`, published on the site and in two readmes, and
/// it is the grid's first tile as well.
/// Every room photographed, in the order the grid lays them out.
pub fn shots(reaches: f32) -> Vec<Shot> {
    let plain = |slug, file, at, looking_at| Shot {
        slug,
        file,
        pose: Some((at, looking_at)),
        when: None,
        at_the_end: false,
    };
    let outdoors = |slug, file, at, looking_at| Shot {
        when: Some((OUTSIDE_AT, OUTSIDE_SKY)),
        ..plain(slug, file, at, looking_at)
    };
    let eye = eye();
    let mut out = Vec::new();

    // **The hall, which poses itself and keeps the picture it has.** Its
    // staged pose is worked out from a cabinet, a step back from one with
    // it lit and offering its key, because spec 0003 darkens a screen
    // until you are within reach of it and the view from the doorway is a
    // dark room with nothing answering. That is the picture on the site
    // and in both readmes, and this list is not the place to change it.
    //
    // Its picture test stands in the doorway instead and that is not a
    // second account of one pose: it is a second view, held for a
    // different job, and `tests/rooms/hall.png` is not published.
    out.push(Shot {
        slug: "hall",
        file: "media/screenshot.png",
        pose: None,
        when: None,
        at_the_end: false,
    });

    // **The nook, along it rather than across it.** Across it is the view
    // from the middle of the floor at the books, and the middle of the
    // floor is where the way up stands: with the parapet up that camera
    // is a hand from a grey slab. Along the room you get the benches, the
    // books, the rug and the stair between them.
    let (nook, _) = room::nook_floor(reaches);
    out.push(plain(
        "nook",
        "media/rooms/nook.png",
        vec3(nook.x, eye, -reaches + 1.4),
        vec3(nook.x, eye, nook.z),
    ));

    // **The cellar, from the foot of its stair**, which is what
    // everything down here is measured from.
    let cellar = vec3(
        cellar::stair_foot() - 2.775,
        -cellar::DOWN,
        cellar::opening(reaches),
    );
    out.push(plain(
        "cellar",
        "media/rooms/cellar.png",
        cellar,
        vec3(cellar.x - 5.0, cellar.y + eye, cellar.z),
    ));

    // **The baths, from the deck at one end, down the length of the pool.**
    //
    // It was `middle + (7.5, 0, 4.5)` looking across at the water, which was
    // a diagonal across a pool of eight by five. Spec 0201 made the pool
    // fifty by twenty five and that spot is in the middle of it, under the
    // surface: the picture came back as a wall of dark water. A competition
    // pool is a thing you look down, so the camera stands on the deck off
    // one end and looks at the other.
    let middle = spa::at(reaches);
    let (pool, pool_size, _) = spa::pool(reaches);
    let baths = vec3(pool.x, middle.y, pool.z - pool_size.y * 0.5 - 1.8);
    out.push(plain(
        "baths",
        "media/rooms/baths.png",
        baths,
        vec3(pool.x, baths.y + eye - 0.45, pool.z),
    ));

    // **The garden from its way in**, looking at the pond. `standing` and
    // not `at`, which is the middle of the ground and has been under the
    // water since the pond went in.
    let garden = garden::standing(reaches);
    let water = garden::pond(reaches).0;
    out.push(outdoors(
        "garden",
        "media/rooms/garden.png",
        garden,
        vec3(water.x, eye, water.z),
    ));

    // **And the pond itself**, from the rim at the second island, which is
    // the thing people stand and look at rather than the room it is in.
    let rim = pond::rim_at(reaches, 0.86, pond::VERGE + 1.2);
    let isle = pond::islands(reaches)[1].0;
    out.push(outdoors(
        "pond",
        "media/rooms/pond.png",
        rim,
        vec3(isle.x, eye - 0.35, isle.z),
    ));

    // **The gallery, from the way in**, with the whole room in one frame,
    // which is the point of it.
    //
    // **In the opening and not five metres down the room**, since the
    // exhibits went down the sides. Five metres back was a metre inside
    // the door while the room was 10.4 wide and read as the far wall
    // alone once it was 5.4: the picture filling the frame with bare
    // plaster either side of it and every shape behind the camera or
    // outside it. From the opening the two ranks run away down the walls,
    // which is the room.
    let (panel, _) = mandel::panel(reaches);
    out.push(plain(
        "gallery",
        "media/rooms/gallery.png",
        vec3(panel.x, eye, -reaches - 0.4),
        vec3(panel.x, panel.y - 0.1, panel.z),
    ));

    // **The back room at the rig**, which spec 0025 made the point of it.
    // Just inside the door shows the whole room and was the right picture
    // while the room was the point.
    out.push(plain(
        "back-room",
        "media/rooms/back-room.png",
        crate::posed_in_the_back_room(reaches).0,
        back::block(reaches),
    ));

    // **The hall of mirrors, with its feet on the floor.** The rooms above
    // pass `EYE` as the height and `looking_from` adds `EYE` again, which
    // stands the camera at twice eye height: a corridor whose panels stop
    // at 2.55 photographs its own ceiling that way.
    let along = (mirrors::SOUTH + mirrors::NORTH) * 0.5;
    let hall_of_mirrors = vec3(mirrors::middle(), 0.0, along);
    out.push(plain(
        "mirrors",
        "media/rooms/mirrors.png",
        hall_of_mirrors,
        vec3(mirrors::WEST, hall_of_mirrors.y + eye, along),
    ));

    // **The glass room, from the end its stair comes up at**, looking
    // down the room at the sphere and the stairwell beyond it.
    let upstairs = glass::inside(reaches);
    let (ball, _) = glass::ball(reaches);
    out.push(plain(
        "glass",
        "media/rooms/glass.png",
        vec3(ball.x, glass::UP, upstairs.min.z + 1.2),
        vec3(ball.x, ball.y, glass::well(reaches).min.z),
    ));

    // **The bridge, from the way below it**, which is the one standing
    // place that has the whole arc in it.
    //
    // **Not from on the deck**, which is where this started and where the
    // subject disappears. The deck is drawn translucent on purpose, since
    // a rainbow is light rather than paint, so from on it the road is a
    // wash over whatever is behind it and the only solid thing in frame is
    // the near kerb, three metres off and filling a corner as one flat
    // slab of one span's colour. Four takes from the deck, up the climb
    // and back down it, and none of them reads as a bridge.
    //
    // **And not off the way.** `the_horizon_is_drawn` already records why:
    // the field's scatter is full at the reach it has on foot, so every
    // ground level view out there is into a wood. Four takes from beside
    // the foot came back as trees. The way is 3.2 metres of clear ground
    // and it points at the bridge, which is what makes this shot possible
    // at all.
    //
    // **Sixteen metres back along it**, because the way is only eighteen
    // metres long: past that is the garden's wall framing the bridge
    // through a gap, and past that the building. Sixteen leaves the
    // ballast, the climb, the landing and the hall's braziers all in
    // frame, with the runestone beside it.
    //
    // **Aimed a third of the way up rather than at the top.** From the
    // ground the whole bridge subtends about twelve degrees, so where the
    // camera points decides whether it sits in the frame or under it.
    // Aimed at the landing it sat on the bottom edge under an empty sky.
    //
    // **And at the end**, since the deck is laid a span at a time as the
    // trail is answered: anything less photographs a bridge that stops in
    // the air.
    //
    // **Both numbers live in `bridge::seen_from`**, which `--go bridge`
    // reads too. They were here, written against the finished curve, and
    // the landmark took the pose off this shot: so at every stage but the
    // last the word stood you facing empty sky with the work on the
    // bottom edge. This picture is taken at the end and asks for the
    // finished arc, which is the answer it always gave.
    out.push(Shot {
        slug: bridge::SLUG,
        file: "media/rooms/bridge.png",
        pose: Some(bridge::seen_from(reaches, 1.0)),
        when: Some((bridge::SHOT_AT, OUTSIDE_SKY)),
        at_the_end: true,
    });

    // **And the head of it, which that picture has none of.** Taken
    // from the deck a little back from the top: the landing, its
    // ironwork, the way through to Valhalla and the cloud the climb
    // cuts are all one pixel in the shot above. Jake asked for it on
    // 2026-12-20, having just said of the whole arc *i like this one*,
    // so the two are a pair rather than a replacement.
    out.push(Shot {
        slug: "bridge-head",
        file: "media/rooms/bridge-head.png",
        pose: Some(bridge::head_seen_from(reaches, 1.0)),
        when: Some((bridge::SHOT_AT, OUTSIDE_SKY)),
        at_the_end: true,
    });

    // **And the waystation on its landing.** Spec 0428. The two shots
    // above are the arc from two kilometres and the head from sixteen
    // metres, and neither has anything in it a body's own size, which
    // is the fault this room was built to answer. Taken standing on the
    // landing off its open corner.
    out.push(Shot {
        slug: bridge::STATION_SLUG,
        file: "media/rooms/waystation.png",
        pose: Some(bridge::station_seen_from(reaches, 1.0)),
        when: Some((bridge::SHOT_AT, OUTSIDE_SKY)),
        at_the_end: true,
    });

    // **Valhalla's hall, from inside its door.** Only standing at all once
    // the trail is answered, which is what `at_the_end` is for.
    let hall = valhalla::hall(reaches);
    let (door, _, _) = valhalla::doorway(reaches);
    out.push(Shot {
        slug: "valhalla-hall",
        file: "media/rooms/valhalla-hall.png",
        pose: Some((
            vec3(door.x - 2.0, door.y + valhalla::FLOOR_UP, door.z),
            vec3(hall.at.x - hall.wide * 0.4, door.y + eye + 0.2, door.z),
        )),
        // **Indoors, though the way to it is not.** The hall at the top
        // of the bridge is lit by its own fire and its sky is a painted
        // ceiling, per spec 0060.
        when: None,
        at_the_end: true,
    });

    // **The tesseract, whose slug sets a mode as well as a camera.** The
    // eight cells are nowhere in the building's coordinates, so getting
    // there is through the plinth rather than by standing somewhere; what
    // is here is only where you stand once you are in, which is
    // `tesseract::posed` turned into a place and a thing to look at so
    // that it reads like every other room in this list.
    let (at, yaw, pitch) = tesseract::posed();
    out.push(plain(
        tesseract::SLUG,
        "media/rooms/tesseract.png",
        at,
        at + vec3(0.0, eye, 0.0)
            + vec3(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                -yaw.cos() * pitch.cos(),
            ),
    ));

    out
}

/// Which way a camera at `at` has to be turned and tilted to be looking
/// at `looking_at`.
///
/// **One account of it, because two would be the same fault one level
/// down.** The pose says where the camera is and what it is pointed at,
/// and turning that into a yaw and a pitch is arithmetic that the picture
/// test and the photographer both have to do. Done twice it is two
/// pictures of one room that differ by a degree, which is a diff nobody
/// can read.
///
/// The eye is `EYE` above the feet, which is what `looking_from` adds, so
/// a target at the height of a pond is looked down at rather than
/// levelled with.
pub fn aimed(reaches: f32, at: Vec3, looking_at: Vec3) -> (f32, f32) {
    // **On the ball and in your own frame, because a yaw and a pitch are
    // read in the frame they will be used in.** Spec 0136. This worked
    // the two angles out flat, which is the same answer while the ground
    // under you is level with the world's Y and is not once it is not.
    // The arcade never noticed; Valhalla is twenty and a half degrees
    // round the ball, so a shot aimed at the hall was pointed that far
    // over it and `steading.png` came back as an empty sky. Both ends go
    // through `landmark::posed`, which is the one map the rooms and the
    // landmarks already read, so a carried place is carried here too.
    let stands = crate::landmark::posed(reaches, at);
    // **And in the frame the camera will actually wear.** Spec 0298 gave
    // Valhalla a ball of its own, and `Arcade::turned` asks that ball
    // which way is up before it asks the world. Aimed in the world's
    // frame instead, a shot up there is out by the angle between the
    // two, which is the distance from the crown over the ball's radius:
    // measured, 13.63 degrees standing in the hall and 21.21 at the west
    // end of the yard.
    let up = crate::valhalla::up_at(reaches, stands).unwrap_or_else(|| crate::world::up_at(stands));
    let turn = glam::Quat::from_rotation_arc(Vec3::Y, up);
    let look =
        turn.inverse() * (crate::landmark::posed(reaches, looking_at) - (stands + up * eye()));

    (
        look.x.atan2(-look.z),
        look.y.atan2(glam::vec2(look.x, look.z).length()),
    )
}

/// The one a slug names, if it names one.
pub fn of(reaches: f32, slug: &str) -> Option<Shot> {
    shots(reaches).into_iter().find(|shot| shot.slug == slug)
}

/// Where a room's camera stands and what it looks at, for the picture
/// tests, which know their room by name and want nothing else.
#[cfg(test)]
pub fn pose(reaches: f32, slug: &str) -> (Vec3, Vec3) {
    of(reaches, slug)
        .unwrap_or_else(|| panic!("no room is photographed as {:?}", slug))
        .pose
        .unwrap_or_else(|| panic!("{:?} poses itself", slug))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reaches() -> f32 {
        room::Room::of(crate::games()).reaches
    }

    /// Spec 0135: every shot names a slug and a file of its own.
    ///
    /// **Both halves, because they fail differently.** Two shots with one
    /// slug means `--screenshot` can only ever take the first of them, and
    /// the second is a room nobody can photograph. Two shots with one file
    /// means the photographer takes both and the second lands on the
    /// first, which passes every check there is and publishes one room
    /// twice.
    #[test]
    fn no_two_shots_want_the_same_name_or_file() {
        let shots = shots(reaches());

        assert!(shots.len() >= 12, "{} rooms is not twelve", shots.len());

        for (n, one) in shots.iter().enumerate() {
            for two in shots.iter().skip(n + 1) {
                assert_ne!(one.slug, two.slug, "two rooms are staged as {:?}", one.slug);
                assert_ne!(
                    one.file, two.file,
                    "{:?} and {:?} both land in {}",
                    one.slug, two.slug, one.file
                );
            }

            assert!(
                one.file.starts_with("media/") && one.file.ends_with(".png"),
                "{:?} goes to {}, which is not a picture in media",
                one.slug,
                one.file
            );
        }
    }

    /// Spec 0135: a published room is one the tests hold.
    ///
    /// **The whole point of the list, as a check.** Every slug here names
    /// a reference under `tests/rooms` that a picture test compares
    /// against, so a room cannot go on the site from a pose nobody
    /// photographed in a test. It is the file and not the test that is
    /// asked for, because a reference exists only if a test wrote it and
    /// `BLESS` is the only thing that writes one.
    ///
    /// **Which file is asked of `tests::reference` rather than spelled
    /// again here.** Spec 0177 gave the ball a folder of its own, and a
    /// second copy of that path here would have gone on asking the flat
    /// one whichever world was running.
    #[test]
    fn the_tests_and_the_photographer_share_a_pose() {
        for shot in shots(reaches()) {
            let held = crate::tests::reference(shot.slug);

            assert!(
                held.exists(),
                "{:?} is published to {} and no test holds a picture of it \
                 at {}",
                shot.slug,
                shot.file,
                held.display()
            );
        }
    }

    /// Spec 0135: a room's camera stands in the room it is photographing.
    ///
    /// **Asked of the floor under it rather than of the room's own box**,
    /// because a room here is a set of boxes and the one you stand in is
    /// the gap between them. What this catches is a pose left behind by a
    /// room that moved: the camera ends up in the open or inside a wall,
    /// and both of those are a picture of nothing in particular.
    ///
    /// The tesseract is not asked, since its pose is in the eight cells
    /// rather than in the building and a box of the hall standing at the
    /// same three numbers means nothing. Valhalla is not asked either,
    /// since its floor is only there once the trail is answered.
    #[test]
    fn every_shot_stands_in_the_room_it_takes() {
        let reaches = reaches();
        let floors = room::Room::of(crate::games()).solid();

        for shot in shots(reaches) {
            let Some((at, looking_at)) = shot.pose else {
                continue;
            };

            if shot.at_the_end || shot.slug == tesseract::SLUG {
                continue;
            }

            assert!(
                at.distance(looking_at) > 0.5,
                "{:?} looks at a spot {:.2} from its own eye, which is no \
                 direction at all",
                shot.slug,
                at.distance(looking_at)
            );

            // and not inside anything the building is made of, which is
            // the fault a moved room leaves behind
            let standing = at + Vec3::Y * eye();

            for box_ in &floors {
                assert!(
                    !box_.contains_point(standing),
                    "{:?} stands inside the building at {:?}",
                    shot.slug,
                    at
                );
            }
        }
    }
}
