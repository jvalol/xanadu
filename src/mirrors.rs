//! A corridor off the hall whose two long walls are mirrors. Spec 0061.
//!
//! The first room in this building that shows the person walking it. Jake's
//! idea from 2026-10-16, which named its own hard part: everything here is
//! seen from inside one head and there was no body to reflect.
//!
//! **Where the numbers come from.** `room::grounds` was asked where the
//! building actually is rather than the constants being read and added up,
//! because this project has lost a sitting to the second way. Every ground
//! at floor level is taken except the strip east of the hall, below the
//! solar system's z 6.50 and above the gallery's z -9.50, and this is in
//! that strip.
//!
//! **And the doorway was asked too.** The hall's east wall is one box from
//! z -9.50 to 9.50 with four cabinets standing against it, and there is a
//! gap between the middle two from z -0.62 to 0.63. That gap is the way in,
//! so the corridor is centred on it rather than on anything tidier, and
//! `no_cabinet_stands_in_the_doorway` is what says it stays a gap when a
//! fourteenth game moves the cabinets.

use crate::room::{TALL, THICK};
use blitzkit::collision::Aabb;
use blitzkit::mesh::Transform;
use blitzkit::renderer::scene::{MeshId, Scene, TextureId};
use glam::vec4;
use glam::{vec3, Vec3};

/// The nook's west wall, which is this corridor's east side.
///
/// Borrowed rather than built, the way the garden borrows the hall's wall:
/// a second box in the same place is two surfaces in one plane.
pub const EAST: f32 = -12.85;

/// How far west the corridor reaches.
///
/// **Stopped short of x -17.15, which is where the cellar's footprint
/// starts.** The cellar is three metres down, so there is no collision, but
/// its lid and this floor would abut and the question of whose top face is
/// whose is the fault this building keeps hitting.
pub const WEST: f32 = -16.90;

/// Where the corridor starts and stops along the nook.
///
/// **North of the cellar stair, which is the thing that was in the way.**
/// The nook's west wall is already in three pieces with an opening at
/// z -6.75 to -4.55, and that opening is the way down: nine steps marching
/// west from x -13.85 to -16.25 at z -6.85 to -4.45. So this begins just
/// north of them.
///
/// And it stops short of the garden, whose west wall reaches down to z 6.75
/// two metres behind this corridor's own. That sliver was in the reflection
/// until `nothing_stands_behind_the_glass` said so.
pub const SOUTH: f32 = -4.30;
pub const NORTH: f32 = 5.60;

/// Where the nook's own floor slab ends, which is where this one meets it.
const NOOK_FLOOR_ENDS: f32 = -12.70;

/// The middle of the corridor across its width, and half that width.
///
/// Derived rather than written, because the walls are where they are for
/// reasons of their own and the middle is wherever that leaves it.
pub fn middle() -> f32 {
    (WEST + EAST) * 0.5
}

pub fn wide() -> f32 {
    (EAST - WEST) * 0.5
}

/// How far the glass stands off the wall it hangs on.
///
/// Two centimetres, and it matters more than it looks: the plane handed to
/// the engine is the glass's and not the wall's, and reflecting in the wall
/// would put the whole corridor two centimetres deeper than it is.
/// The far end of the corridor, which is the point you have walked it
/// once you are standing on.
///
/// **One account of where that is**, read by `trail::stands_at` to point
/// the stone and the tour at it and by `walked_it` to say you got there.
/// Spec 0301.
///
/// In the middle of that last stretch, so the marker is a place a body
/// can stand and is inside what `walked_it` answers yes to by half of
/// `REACHED` rather than by nothing. A point exactly on the line is a tie
/// and the float decides it: placed on the ball and read back, this one
/// came home at 5.1499996 against a line at 5.15.
pub fn far_end() -> Vec3 {
    vec3(middle(), 0.0, NORTH - REACHED * 0.5)
}

/// How much of the far end of the corridor is the far end.
///
/// A stride and a bit, which is near enough the wall that you have walked
/// the whole of it and far enough off that the walk stops rather than
/// ending against the plaster.
pub const REACHED: f32 = 1.2;

/// Whether a body standing here has walked the corridor to its far end.
///
/// Inside the room and into the last `REACHED` of it, which is what the
/// walk is: the mirrors only show you anything while you are moving down
/// them, so the station is the length of the room rather than the doorway.
pub fn walked_it(at: Vec3) -> bool {
    at.x > WEST && at.x < EAST && at.z >= NORTH - REACHED
}

/// The corridor's own four walls, which is where a body in it stands.
///
/// **Its own and not [`holds`]**, which is a metre longer at each end
/// because it decides whether to draw the figure of you and wants you in
/// hand before you are through the door. This one is asked whether you are
/// in the room, and the two only happen to agree in the middle.
pub fn inside(at: Vec3) -> bool {
    at.x > WEST && at.x < EAST && at.z > SOUTH && at.z < NORTH
}

pub const PROUD: f32 = 0.02;

/// How far the frames stand off, which is further than the glass.
///
/// So no two drawn faces share a plane, which is the fault this building has
/// hit seven times, and so the frame reads as holding the glass rather than
/// being level with it.
pub const FRAMED: f32 = 0.05;

/// The doorway's span in z, cut out of the nook's west wall.
///
/// **One place says where**, the way `garden::way` is the only place that
/// says where the garden's opening is. The nook's wall is built from this.
///
/// **Exactly one bookcase wide, and behind that bookcase.** The nook's west
/// wall is lined end to end with them, 1.10 apart, so there is no clear
/// stretch to put a door in and never was. Spec 0007 already settled what to
/// do about that for the way down to the cellar: one of the bookcases swings,
/// and behind it the wall is not there. A wall with a bookcase sized hole in
/// it is still a wall from the room, because a bookcase is standing in the
/// hole.
///
/// So this is the span of the pair at z 0.95 to 3.15, and not a round
/// number. Sized to anything else and the hole shows past the bookcase's
/// edge, which the nook's own reference picture noticed at 1.20.
pub fn way() -> (f32, f32) {
    // Where the pair at `CASE` stands, taken from a bookcase's own width
    // rather than written out: 3.14 as a literal is not a number anybody
    // should have to recognise, and clippy reads it as pi.
    //
    // A centimetre inside the pair at each end, so a sconce sitting exactly
    // on a bookcase's edge still has wall behind it. The one at z 2.05 came
    // out at 2.0499992 and was inside the hole.
    const FIRST: f32 = 0.95;
    const INSET: f32 = 0.01;
    let span = crate::study::CASE.x * CASES as f32;

    (FIRST + INSET, FIRST + span - INSET)
}

/// Which bookcase along the nook's west wall is this room's leaf.
///
/// **Nine, and the opening is its span exactly.** The wall is lined end to
/// end with them 1.10 apart, so there was never a clear stretch to put a door
/// in. Spec 0007 settled that for the way down: one swings, and a wall with a
/// bookcase sized hole in it is still a wall from the room.
///
/// Not next to the cellar's pair at 2 and 3, and not at either end of the
/// run. Two secret doors side by side is one secret door twice as wide.
pub const CASE: usize = 9;

/// How many of them swing, from [`CASE`].
///
/// **Two, and the cellar's pair is why.** A bookcase is 1.10 wide and a body
/// is 0.90 across, so one leaf leaves ten centimetres a side and the walk
/// stops dead in the opening. The cellar's way down is two leaves for the
/// same reason; it was not obvious until this room tried one and could not
/// get through its own door.
pub const CASES: usize = 2;

/// Whether a bookcase is one of this room's leaves.
pub fn swings(n: usize) -> bool {
    (CASE..CASE + CASES).contains(&n)
}

/// Which way a leaf swings: away from the middle of the opening, so the two
/// open outwards and leave the way through between them, as the cellar's do.
pub fn swings_out(n: usize) -> f32 {
    let middle = CASE as f32 + (CASES as f32 - 1.0) * 0.5;

    if (n as f32) < middle {
        -1.0
    } else {
        1.0
    }
}

/// The one book on this pair that is not a book: which shelf, and which
/// along it. Spec 0061, copying spec 0007's own handle.
///
/// **Without it the copy lies.** The prompt says another of these is not a
/// book, and nothing on the case was marked, so there was nothing to find:
/// Jake, 2026-11-08, aside from the text it's not obvious this is a secret
/// passageway. The cellar's pair has carried a marked spine since spec 0007
/// and this one had none.
///
/// A different shelf and a different place along it from the cellar's, so
/// finding one does not tell you where the other is.
pub const BOOK_SHELF: usize = 3;
pub const BOOK: usize = 2;

/// How high the opening is, which is how tall a bookcase is.
///
/// **Not the wall's full height.** The bookcase standing in the hole is 1.90
/// and the wall is 3.20, so a full-height opening shows as a bright strip
/// above the bookcase. The nook's own reference picture caught it at 0.4% of
/// its pixels, which is a strip you would notice standing there. The cellar's
/// way down has a lintel over it for the same reason.
///
/// **Read off the bookcase rather than written beside it.** It was a literal
/// 1.90 against a `study::CASE` whose height is also 1.90, which is one
/// number in two places: a taller bookcase would have left the strip back.
pub const HIGH: f32 = crate::study::CASE.z;

/// How far the lintel comes down past the head of the opening.
///
/// **Because two boxes that meet exactly leave a crack.** The lintel's
/// underside and the bookcase's top both stood at `HIGH`, touching along one
/// line at the inner face of the wall, and from the corridor that line let
/// the nook's lit ceiling through: a dashed white hairline the length of the
/// shut leaves. Jake, 2026-12-22, there is a gap though above the doors.
///
/// Four centimetres, which is enough that the lintel is in front of solid
/// bookcase rather than level with the top of it, and little enough that
/// the lintel reads as a door head rather than a shelf.
pub const LINTEL_LAPS: f32 = 0.04;

/// How many panels to a wall.
/// How many copies of the corridor each wall holds, nearest first.
///
/// **It was two, and two is where the recession stopped.** Engine spec
/// 0154: a mirror wears a chain of pictures and the chain's length is how
/// far it goes. The deepest level carries no glass, so at two the second
/// copy was drawn with its far wall as whatever stands behind it, panelling
/// down one side of the corridor and brick down the other, in a room that
/// is the same both ways. Jake, 2026-12-22: *the reflections opposite each
/// other don't match*. They matched as well as two copies can.
///
/// **Four, because a pass costs and a pixel does not.** Each copy of each
/// wall is a whole pass over the scene, and timed warm over three
/// interleaved rounds at one pose, a frame in this corridor runs 9.2 ms at
/// two copies, 13.7 at four and 18.4 at six, against 4.6 for the room with
/// no mirrors in it. That is 1.15 ms a pass, flat, and 16.7 is what a 60 Hz
/// frame gets. Six was over it and Jake felt it: *a little bit of
/// stuttering moving around*. Four and six are the same picture from the
/// middle of the corridor; three drops a lamp off the end of the run.
pub const DEEP: usize = 4;

/// How big each copy is drawn, which is the frame.
///
/// **A copy's size is a resolution, not a size.** Engine spec 0092's glass
/// samples by screen position, so what a target holds is the picture the
/// screen would show, and anything smaller is that picture read off fewer
/// pixels than it is drawn on. They were 640 square against a window 1200
/// across, which is a third of them: Jake, *the reflections are blurry, I
/// would expect to see more detail from the rubik's cube*.
///
/// **And every copy, not just the near one.** They were tapered on the
/// reasoning that the fourth copy is small on the screen, which is true and
/// is not what costs: four tapered and four at full size both measure 13.8
/// ms a frame, three rounds each, and the tapered ones are visibly softer
/// where the tunnel is most worth looking at. A saving that saves nothing
/// is just the blur back.
pub fn picture_size(frame: (f32, f32)) -> (u32, u32) {
    (
        (frame.0.round()).max(1.0) as u32,
        (frame.1.round()).max(1.0) as u32,
    )
}

pub const PANELS: usize = 5;

/// How wide one panel of glass is, and how tall, and where its foot sits.
pub const PANEL_WIDE: f32 = 1.60;
pub const PANEL_FOOT: f32 = 0.35;
pub const PANEL_HEAD: f32 = 2.55;

/// Middle to middle along the corridor.
pub const PITCH: f32 = 1.80;

/// How hard one lamp over a panel burns, and how far it carries.
pub const LAMP_LIT: f32 = 0.35;

/// The bowl each lamp sits in: across, tall, how far out from the wall its
/// middle stands, and how far over the panel's head.
///
/// **There was no bowl until 2026-12-22**, and the lamps were pools of
/// light on a ceiling with nothing under them. Jake: *these lights don't
/// seem to have a source*. This room was built the way the baths were built
/// and told not to be: a light with no fitting is a bright patch on a wall
/// and no reason for it.
pub const SCONCE_WIDE: f32 = 0.24;
pub const SCONCE_TALL: f32 = 0.10;
pub const SCONCE_OUT: f32 = 0.28;
pub const SCONCE_UP: f32 = 0.14;

/// How thick the arm that holds one off the wall is.
pub const SCONCE_ARM: f32 = 0.035;

/// How far over its bowl's middle a lamp burns, which puts it a centimetre
/// under the rim.
///
/// **Under the rim and not over it**, so the dish is the brightest thing in
/// the room rather than a dark cup beneath a glow. These lamps cast no
/// shadow, per spec 0061, so sinking the lamp into the bowl costs the
/// ceiling nothing: the wash up there is the same light it always was.
pub const LAMP_LIFT: f32 = 0.04;

/// What colour its lamps burn. Spec 0097.
///
/// **Its own, because it was borrowing a fitting's.** The lamp here was
/// pushed with `aim::SHADE` for a colour, which is the glass of a shade and
/// not the light in one, so the corridor was lit by whatever colour the
/// building happened to be drawing its pendants. That is the relationship
/// the wrong way round.
pub const LAMP_COLOUR: glam::Vec3 = glam::vec3(1.0, 0.88, 0.68);
pub const LAMP_RANGE: f32 = 4.5;

/// Where the first panel's middle is, so the run is centred on the corridor.
fn first() -> f32 {
    let run = PANEL_WIDE + PITCH * (PANELS - 1) as f32;
    SOUTH + (NORTH - SOUTH - run) * 0.5 + PANEL_WIDE * 0.5
}

/// Where each panel's middle sits along the corridor.
pub fn along() -> Vec<f32> {
    (0..PANELS).map(|n| first() + PITCH * n as f32).collect()
}

/// The same, for one wall, with any panel that would cover the way through
/// left out.
///
/// **The east wall is the nook's, and the way through is a hole in it.** Two
/// panels landed across that hole, so from inside the corridor the way out
/// was behind a mirror: Jake, 2026-11-08, the room doesn't seem to have an
/// exit even though one is visible in one of the mirrors. He could see the
/// opening reflected in the west wall and could not find it in the east.
///
/// Where the panels go and where the way through is are two questions that
/// happen to be on one wall, so each asks its own. The west wall has no hole
/// in it and keeps all five.
pub fn along_wall(side: f32) -> Vec<f32> {
    let (south, north) = way();

    along()
        .into_iter()
        .filter(|at| {
            // the west wall has nothing to keep clear of
            if side < 0.0 {
                return true;
            }

            let (from, to) = (at - PANEL_WIDE * 0.5, at + PANEL_WIDE * 0.5);

            from >= north || to <= south
        })
        .collect()
}

/// Which wall a side is: -1 for the west one, 1 for the east, which is the
/// nook's own.
pub const SIDES: [f32; 2] = [-1.0, 1.0];

/// How far off vertical the west wall's glass stands, in degrees.
///
/// **Two mirrors dead parallel give a straight stack, not a recession.**
/// Images in a facing pair turn by twice the angle between the glass each
/// bounce, so the nth one is `2n` times this off true. At nought they are
/// collinear and every copy lands behind the one in front of it: eight of
/// your own head in a column, which is the thing Jake said feels wrong on
/// 2026-11-09. Real facing mirrors are never parallel to better than about a
/// degree, which is why the chain in a lift or a barber's arcs away and
/// leaves rather than running back for ever.
///
/// **And the size of it is set by the frame, not by taste.** The glass
/// pivots about its own middle, so a panel 2.20 tall swings
/// `1.10 * sin(LEAN)` either way: the head goes toward the wall it stands
/// `PROUD` of and the foot out toward the frame's `FRAMED`. Past about one
/// degree the head is in the wall, which is two drawn faces in one plane,
/// and past about two and a half the foot is through the frame.
/// `tests::the_leaning_glass_clears_both_the_wall_and_the_frame` holds both
/// ends and is what bounds this number.
///
/// **It was 1.5 while there were two copies, and two copies cannot show an
/// arc.** The number was chosen against a recession that ended before the
/// bend was visible, so all the lean did there was tip the second copy. Six
/// copies draw the bend, and at 1.5 the fifth is fifteen degrees off true
/// and out of the panel: the tunnel stops rather than curves. At 0.4 the
/// sixth is under five degrees off, which runs the chain the length of the
/// glass and bends it as it goes. Jake picked it off the three on
/// 2026-12-22, having asked for the arc in the first place.
pub const LEAN: f32 = 0.4;

/// The same in radians, and only for the wall that leans.
///
/// **One wall and not both**, because what bends the chain is the angle
/// between them and one is enough to make it. The east wall is the nook's
/// own and leaning it would lean the nook's bookcases with it.
pub fn lean(side: f32) -> f32 {
    if side < 0.0 {
        LEAN.to_radians()
    } else {
        0.0
    }
}

/// How far the head and the foot of a leaning panel swing off its own plane.
///
/// It turns about its middle, so the head goes one way by this and the foot
/// the other by the same.
pub fn swing(side: f32) -> f32 {
    (PANEL_HEAD - PANEL_FOOT) * 0.5 * lean(side).sin()
}

/// How far this wall's glass stands off the wall, and its frame.
///
/// **The lean is paid for here rather than by the wall.** A panel propped
/// against a wall and tipped back puts its head into the wall unless the
/// whole thing is stood further out first, and standing it out is a
/// centimetre nobody can see while leaning the wall itself would taper the
/// corridor, move its collision and open a gap at the ceiling. So the
/// mirrors lean against the wall the way a mirror leans against a wall, and
/// the wall, the floor, the lid and everything you can walk into stay where
/// they were.
pub fn proud(side: f32) -> f32 {
    PROUD + swing(side)
}

pub fn framed(side: f32) -> f32 {
    FRAMED + swing(side)
}

/// The plane one wall's glass lies in, and which way it faces.
///
/// This is what goes to `Scene::mirror`, and it is the glass's own plane
/// rather than the wall's.
///
/// The point on it is the glass's own middle rather than the floor, because
/// `lean` turns the pane about that middle and a plane quoted at the floor
/// would be the one the glass had before it leaned.
pub fn plane(side: f32) -> (Vec3, Vec3) {
    let (lies, _) = pane(side, along()[0]);
    let turn = glam::Quat::from_rotation_z(lean(side));

    (vec3(lies.x, lies.y, 0.0), turn * vec3(-side, 0.0, 0.0))
}

/// One panel of glass: where it stands and how big it is.
///
/// Zero thickness in x, because it is a pane and not a slab.
pub fn pane(side: f32, at: f32) -> (Vec3, Vec3) {
    (
        vec3(
            middle() + side * (wide() - proud(side)),
            (PANEL_FOOT + PANEL_HEAD) * 0.5,
            at,
        ),
        vec3(0.0, PANEL_HEAD - PANEL_FOOT, PANEL_WIDE),
    )
}

/// The floor, which meets the nook's rather than lapping under it.
///
/// **It started out lapped and the engine's own coplanar check refused it.**
/// Two floors at one height that overlap put both their tops in one plane,
/// and `behind` came back as carpet torn into bands for exactly that. There
/// the answer is two numbers for two questions, because its lap runs five
/// metres under a wall; here the seam is a doorway in the open and the walk
/// crosses it level, which `the_floors_lap_without_a_step` holds.
pub fn floor() -> Aabb {
    Aabb::new(
        vec3(WEST - THICK, -THICK, SOUTH - THICK),
        vec3(NOOK_FLOOR_ENDS, 0.0, NORTH + THICK),
    )
}

/// The same, which the drawing uses.
///
/// One function would do today. It is two because the moment they come
/// apart, which is the moment anything laps, the drawing must not be the one
/// that reaches for the walk's number.
pub fn drawn_floor() -> Aabb {
    floor()
}

/// The ceiling, hung at the height every other room's is.
pub fn lid() -> Aabb {
    let soffit = crate::room::soffit();

    Aabb::new(
        vec3(WEST - THICK, soffit, SOUTH - THICK),
        vec3(NOOK_FLOOR_ENDS, soffit + THICK, NORTH + THICK),
    )
}

/// Everything solid: the floor, the two long walls, the end, and the lid.
///
/// The west end is open, because that is the hall, the way the back room
/// leaves its own west end open onto the gallery.
pub fn solid() -> Vec<Aabb> {
    let mut out = vec![floor(), lid()];

    // the west wall, the long one this room builds for itself
    out.push(Aabb::new(
        vec3(WEST - THICK, 0.0, SOUTH - THICK),
        vec3(WEST, TALL, NORTH + THICK),
    ));

    // and the two ends. They run east into the nook's own wall rather than
    // stopping against it: two walls that meet exactly share a plane, and
    // two drawn faces in one plane is the fault this building has hit seven
    // times.
    for (near, far) in [(SOUTH - THICK, SOUTH), (NORTH, NORTH + THICK)] {
        out.push(Aabb::new(
            vec3(WEST - THICK, 0.0, near),
            vec3(NOOK_FLOOR_ENDS, TALL, far),
        ));
    }

    out.extend(frames());

    out
}

/// The frames round each panel: a sill, a head and a stile either side.
///
/// **What makes it panels rather than one sheet of glass.** Fourteen metres
/// of unbroken mirror is one surface, and a long surface with nothing
/// breaking it is the thing this building has been told about in every room.
/// They stand further off the wall than the glass does, so nothing shares a
/// plane with anything.
/// Everything to draw: the same shell, with the drawn floor in place of the
/// walked one.
///
/// **A list of its own rather than the caller remembering**, because the one
/// difference between the two is the single thing in here that is easy to get
/// wrong and invisible when you do: a drawing that reached for `solid` would
/// put the lap back and tear the carpet.
/// Everything drawn upright, which is everything but the leaning wall's
/// frames. Those are turned by `draw` and are not boxes once they are.
pub fn drawn() -> Vec<Aabb> {
    let turned = frames_of(-1.0);

    solid()
        .into_iter()
        .map(|box_| if box_ == floor() { drawn_floor() } else { box_ })
        .filter(|box_| lean(-1.0) == 0.0 || !turned.contains(box_))
        .collect()
}

pub fn frames() -> Vec<Aabb> {
    SIDES.iter().flat_map(|side| frames_of(*side)).collect()
}

/// One wall's frames, upright, whatever that wall's glass is doing.
///
/// **Upright even on the leaning wall**, because this is what you walk into
/// and a body does not notice a centimetre and a half of frame. The drawing
/// turns them; `solid` does not. Two accounts of one frame, on purpose, and
/// the difference is `swing` which is named once.
pub fn frames_of(side: f32) -> Vec<Aabb> {
    let mut out = Vec::new();
    let bead = 0.09;

    {
        let face = middle() + side * wide();
        let stood = middle() + side * (wide() - framed(side));
        let (near, far) = (face.min(stood), face.max(stood));

        for at in along_wall(side) {
            let (south, north) = (at - PANEL_WIDE * 0.5, at + PANEL_WIDE * 0.5);

            // the sill and the head
            for (low, high) in [
                (PANEL_FOOT - bead, PANEL_FOOT),
                (PANEL_HEAD, PANEL_HEAD + bead),
            ] {
                out.push(Aabb::new(
                    vec3(near, low, south - bead),
                    vec3(far, high, north + bead),
                ));
            }

            // and a stile each side, standing between the sill and the head
            // rather than running past them.
            //
            // **They ran the full height and overlapped both.** The sill
            // spans the whole opening in z and the stiles spanned the whole
            // of it in y, so at each of the four corners two boxes sat in
            // the same place with their fronts in one plane and both on
            // show. That is the fault this building has hit seven times and
            // it reads as speckle that crawls as you move: Jake,
            // 2026-11-09, there is stippling around the mirrors. It was
            // there from the first build of this room and the lean is what
            // made it show, by standing the frames out where the light
            // catches them.
            for (near_z, far_z) in [(south - bead, south), (north, north + bead)] {
                out.push(Aabb::new(
                    vec3(near, PANEL_FOOT, near_z),
                    vec3(far, PANEL_HEAD, far_z),
                ));
            }
        }
    }

    out
}

/// Where the lamps go, which is in the frames rather than on the ceiling.
///
/// **Derived from the frames and not written beside them**, for the reason
/// `spa::lamps` is `spa::sconces` lifted: two lists of where the light is
/// come apart, and the baths once had a glowing ceiling and dark sconces.
/// One over each panel's head, a little out into the room.
///
/// **One a panel, which it was not for a day.** Eight lamps put the building
/// over spec 0050's cap of sixty four from the hotel ten metres away, so they
/// were halved to five, and the cap was still three over at the way in. The
/// count was never the fault: `draw` pushed these straight at the scene,
/// ahead of the ranked and frustum culled set `main` builds, so five lamps
/// behind a bookcase held five of the building's sixty four slots from
/// everywhere in it and the three worst ranked lamps at the entrance were
/// dropped instead. Through that list they are culled like everything else,
/// and from outside the corridor there are none of them.
pub fn lamps() -> Vec<Vec3> {
    sconces()
        .into_iter()
        .map(|at| at + glam::Vec3::Y * LAMP_LIFT)
        .collect()
}

/// Where the bowls hang: one over each panel's head, a little out into the
/// room. The lamps are these lifted, for the reason in `lamps`.
pub fn sconces() -> Vec<Vec3> {
    let mut out = Vec::new();

    for side in SIDES {
        for at in along_wall(side) {
            out.push(vec3(
                middle() + side * (wide() - SCONCE_OUT),
                PANEL_HEAD + SCONCE_UP,
                at,
            ));
        }
    }

    out
}

/// The arm that holds each bowl off the wall, running from inside the wall
/// to the bowl's own middle.
pub fn brackets() -> Vec<Aabb> {
    sconces()
        .iter()
        .map(|at| {
            let side = (at.x - middle()).signum();
            let face = middle() + side * wide();
            let (near, far) = (face.min(at.x), face.max(at.x));
            let half = SCONCE_ARM * 0.5;

            Aabb::new(
                vec3(near, at.y - half, at.z - half),
                vec3(far, at.y + half, at.z + half),
            )
        })
        .collect()
}

/// The bowl itself: a shallow dish, open at the top so the lamp in it shows.
///
/// **Shallower than the baths'**, which is a deep cup against a tiled wall.
/// This one stands in the open over a frame and is read from below as often
/// as from the side, so what has to carry is the lit dish rather than the
/// silhouette.
pub fn sconce_mesh() -> blitzkit::mesh::MeshData {
    crate::cellar::turned(18, 10, |v| {
        let wide = 0.34 + (v * std::f32::consts::FRAC_PI_2).sin() * 0.66;

        (v - 0.5, wide)
    })
    .two_sided()
}

/// Whether somebody is in the corridor, which is the only place the figure
/// of them is worth drawing. Spec 0061.
pub fn holds(at: Vec3) -> bool {
    at.x > WEST && at.x < EAST && at.z > SOUTH - 1.0 && at.z < NORTH + 1.0
}

/// Whether an eye stands above this corridor's floor.
///
/// **The question the other three do not ask.** Drawing this room is eight
/// whole worlds rendered into targets, `DEEP` copies of each of the two
/// mirrors, so it is asked for only when some of its glass is in shot: not
/// out of doors, within [`as_far_as_it_is_seen`], and in the frustum. From
/// the billiards table in the cellar all three were true. Indoors it is,
/// eleven metres away it is, and a frustum is a cone that goes through
/// walls, so the arcade drew the world nine times a frame three metres
/// under a room nobody could see. Jake, 2026-12-29, stuttering from the
/// billiards room.
///
/// This one is true because the corridor has a floor with no opening in
/// it: whatever an eye under that floor is pointed at, none of this room's
/// glass is in it. The same argument spec 0380 made for the garden, which
/// nothing under it can see.
///
/// **The floor and not the storey.** It was a band from the floor to the
/// lid for a day, which held the cellar just as well and put the nook's
/// standing eye ten centimetres under its top: that floor is 1.55 above
/// this one, so a body in the nook reads at 3.10 against a lid at 3.20 and
/// passed the band by luck rather than by the argument. Jump with the
/// bookcase open and the mirrors go out and come back. Nothing indoors
/// stands over the lid and the garden is answered by `out_of_doors`, so
/// the top half bought the pop and nothing else. Spec 0384.
pub fn above_its_floor(at: Vec3) -> bool {
    at.y > 0.0
}

/// Whether this room's glass is open to an eye, which from outside means
/// the leaf is off its frame.
///
/// **The nook is on this storey and paid for it.** Spec 0383 put the floor
/// question on the gate and left the nook at nineteen milliseconds, which
/// is worse than the billiards table ever was, because the corridor's own
/// ball sits a few metres through the wall and the nook is where you stand
/// to read. The three older questions cannot tell a wall from a window and
/// this room has exactly one opening: the bookcase. Shut, there is no line
/// from the nook to any of the glass, so there is nothing to render into
/// eight targets.
///
/// Any crack at all counts rather than some fraction of a swing, because a
/// leaf one degree off its frame does show a sliver of the corridor and the
/// swing is a tenth of a second: the alternative is a number to tune and a
/// pop to go with it.
///
/// A body already in the corridor has the leaf shut behind it as often as
/// not, which is the whole of why `inside` is the other half.
pub fn open_to(at: Vec3, swing: f32) -> bool {
    swing > 0.0 || inside(at)
}

/// Everything this room draws: the shell, the two mirrors, the panes that
/// wear them, and the lamps. Spec 0061.
///
/// **Here and not in main.rs, where every other room's drawing still is.**
/// Put there first, beside `draw_the_hall`, which is Valhalla's longhouse at
/// the top of the bridge and not this building's hall: it was never called,
/// the corridor was solid and invisible, and you stood in it seeing the
/// garden and the sky through its walls. Every test passed, because they all
/// ask `solid` and none of them asks what was drawn.
///
/// Eighteen thousand lines is how two functions eight thousand apart come to
/// look like neighbours. The geometry was already here; this is the rest of
/// the room coming to join it.
/// The ball that holds every pane in here, for the one question worth
/// asking before a mirror is pushed: can any of them be seen at all.
///
/// **Off the panes and not off the room.** What costs is the glass and the
/// target behind it, so the thing to test is where the glass is. The shell
/// round it is ordinary geometry and the engine culls it like any other.
pub fn glass_ball() -> (Vec3, f32) {
    let mut least = Vec3::splat(f32::MAX);
    let mut most = Vec3::splat(f32::MIN);

    for side in SIDES.iter().copied() {
        for at in along_wall(side) {
            let (stands, size) = pane(side, at);
            let half = size * 0.5;

            least = least.min(stands - half);
            most = most.max(stands + half);
        }
    }

    ((least + most) * 0.5, (most - least).length() * 0.5)
}

/// How far from that ball anybody can be and still have a sight line to the
/// glass.
///
/// **The far corner of the nook, which is the only room it opens off.** A
/// frustum holds whatever is inside the view volume and knows nothing about
/// the walls in the way, so from the top of Bifröst, a hundred and
/// twenty-nine metres off and looking back at the building, it still says
/// yes. What makes that view impossible is the building, and the cheapest
/// honest stand-in for the building is how far away the furthest spot that
/// can see in actually is.
///
/// Measured off the nook rather than written down, so it follows if the
/// nook moves. Plus a stride, so a body standing a little behind that
/// corner is not cut off by a centimetre.
pub fn as_far_as_it_is_seen(reaches: f32) -> f32 {
    let (ball, _) = glass_ball();
    let (at, size) = crate::room::nook_floor(reaches);
    let half = vec3(size.x, 0.0, size.z) * 0.5;
    let mut most: f32 = 0.0;

    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let corner = vec3(at.x + x * half.x, ball.y, at.z + z * half.z);

            most = most.max(ball.distance(corner));
        }
    }

    most + 1.0
}

/// Draws the corridor. `seen` is whether any of its glass is in the eye's
/// frustum, and it gates the two mirrors and every pane.
///
/// **Because a mirror is the world drawn again.** Engine spec 0091 fills
/// each target by rendering the whole scene from behind the glass, so two
/// mirrors are two more worlds a frame whether or not anybody can see
/// them. Pushed unconditionally, as they were until 2026-11-11, that is
/// paid on the bridge, out in the field and inside Valhalla, none of which
/// can see a corridor behind the nook's bookcases: measured from the
/// landing at the top of Bifröst, `target` and `glass` were about fifty
/// milliseconds each against a whole hall of 2.9. Jake, with a recording:
/// when the bridge is in view the framerate drops.
///
/// **A question about sight and not about where your feet are**, which is
/// the fault this building has made four times. The corridor is visible
/// from the nook through the open bookcase, so anything that asked which
/// room you stand in would put the glass out while you are looking into
/// it.
pub fn draw(
    scene: &mut Scene,
    cube: MeshId,
    quad: Option<MeshId>,
    targets: &[Vec<TextureId>],
    bowl: Option<MeshId>,
    seen: bool,
) {
    // **The shell is drawn whatever the glass is doing.** This used to sit
    // behind a `let ... else { return }` on the targets, so a frame
    // before `load` had run drew no room at all: the walls were solid
    // and invisible, and standing in the corridor showed the garden and
    // the sky through them. A room's walls do not depend on its mirrors.
    //
    // the shell: floor, lid, walls, end, and the frames round each panel
    // `drawn` and not `solid`: the walked floor laps under the hall's
    // and the drawn one stops at its edge, per spec 0011's lesson
    for piece in drawn() {
        let dark = piece.max.y > PANEL_FOOT;
        scene.push_material(
            cube,
            &Transform::at(piece.center()).with_scale(piece.size()),
            if dark {
                crate::aim::PANEL
            } else {
                crate::aim::FLOOR
            },
            crate::aim::MATTE,
        );
    }

    // the fittings: a brass arm out of the wall and a dish on the end of it,
    // one over each panel, with that panel's lamp sunk into the dish
    for arm in brackets() {
        scene.push_material(
            cube,
            &Transform::at(arm.center()).with_scale(arm.size()),
            crate::aim::BRASS,
            120.0,
        );
    }

    if let Some(bowl) = bowl {
        for at in sconces() {
            scene.push_material(
                bowl,
                &Transform::at(at).with_scale(vec3(SCONCE_WIDE, SCONCE_TALL, SCONCE_WIDE)),
                crate::aim::BRASS,
                120.0,
            );
        }
    }

    let Some(quad) = quad else {
        return;
    };
    if targets.len() != SIDES.len() || !seen {
        return;
    }

    for (which, side) in SIDES.iter().enumerate() {
        let target = &targets[which];
        let (on, normal) = plane(*side);

        // the wall is a mirror, which the engine draws into `target`
        // before this frame's world. Engine spec 0091.
        scene.mirror(target, on, normal);

        // and each panel wears it. The quad is turned to face into the
        // room: `MeshData::plane` lies in xz looking up, so it wants a
        // quarter turn about x and then a half turn for the far wall.
        for at in along_wall(*side) {
            let (stands, size) = pane(*side, at);
            // `MeshData::plane` lies in xz looking up, so a pane on a
            // wall across x wants a quarter turn about z, and the far
            // wall wants it the other way so both faces look inward
            // and leaning by `lean`, which is what keeps the recession from
            // stacking. The same angle the mirror plane is given, so the
            // glass and the plane the engine reflects in are one account.
            let turn = glam::Quat::from_rotation_z(
                std::f32::consts::FRAC_PI_2 * side.signum() + lean(*side),
            );

            scene.glass(
                quad,
                target[0],
                &Transform::at(stands)
                    .with_rotation(turn)
                    .with_scale(vec3(size.y, 1.0, size.z)),
                // white, so the glass is a mirror rather than a tinted
                // pane. Engine spec 0092 multiplies this through.
                vec4(1.0, 1.0, 1.0, 1.0),
            );
        }
    }

    // and the leaning wall's frames, which cannot come out of `drawn` because
    // they are not boxes once they are turned. Spec 0061: they lean with the
    // glass they hold, about the glass's own middle, so a panel and its frame
    // are one thing propped against an upright wall.
    for side in SIDES {
        if lean(side) == 0.0 {
            continue;
        }

        let (on, _) = plane(side);
        let pivot = vec3(on.x, on.y, 0.0);
        let turn = glam::Quat::from_rotation_z(lean(side));

        for piece in frames_of(side) {
            let dark = piece.max.y > PANEL_FOOT;

            scene.push_material(
                cube,
                &Transform::at(pivot + turn * (piece.center() - pivot))
                    .with_rotation(turn)
                    .with_scale(piece.size()),
                if dark {
                    crate::aim::PANEL
                } else {
                    crate::aim::FLOOR
                },
                crate::aim::MATTE,
            );
        }
    }

    // and not the lamps, which `lamps` says why.
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec 0383: the cellar is indoors and near enough, and the floor it
    /// stands under is what stops it.
    ///
    /// Two of the three questions the gate asked before this are shown
    /// passing from the billiards table, so the test fails if the fourth is
    /// ever widened to let that eye back in or taken out altogether. The
    /// third is the frustum, which passes from there whenever you face this
    /// way, and a cone is the one of the four that can never be argued
    /// with.
    ///
    /// And the other half, without which this would hold just as well if
    /// `above_its_floor` were `false`: a body standing in the corridor is
    /// over its floor, and so is one in the nook outside the bookcase.
    #[test]
    fn nothing_under_this_corridor_is_asked_to_draw_it() {
        let (middle, _) = glass_ball();
        let far = as_far_as_it_is_seen(0.0);
        let room = crate::room::Room::of(crate::games());
        let places = crate::landmark::all(0.0, 0.0);

        let found = |slug: &str| -> Vec3 {
            places
                .iter()
                .find(|one| one.slug == slug)
                .unwrap_or_else(|| panic!("no landmark called {}", slug))
                .at
                + vec3(0.0, crate::EYE, 0.0)
        };

        // **The billiards table, written out rather than taken from
        // `landmark`.** The cellar's own landmark stands at the foot of the
        // stair, where `out_of_doors` is true, and this is the place in that
        // room Jake was standing when he reported it.
        // The baths are not on this list: at forty metres the distance
        // question already answers them, and a place two questions already
        // refuse proves nothing about the fourth.
        for (slug, eye) in [("the billiards table", vec3(-22.15, -3.0 + crate::EYE, -8.2))] {
            assert!(
                !room.out_of_doors(eye) && eye.distance(middle) <= far,
                "{} is no longer indoors and within {:.1} of the glass, so \
                 this test has stopped proving anything: {:.1} away",
                slug,
                far,
                eye.distance(middle)
            );

            assert!(
                !above_its_floor(eye),
                "{} is {:.2} under this corridor's floor and reads as being \
                 over it, so the frame renders the world {} more times for a \
                 room behind a ceiling",
                slug,
                eye.y,
                SIDES.len() * DEEP
            );
        }

        for slug in ["mirrors", "nook"] {
            assert!(
                above_its_floor(found(slug)),
                "{} is over this corridor's floor and reads as under it, so \
                 the mirrors go dark where they are meant to be seen",
                slug
            );
        }
    }

    /// Spec 0384: the nook is on this storey and still pays nothing while
    /// the bookcase is shut.
    ///
    /// The nook is the case spec 0383 left behind: on the corridor's floor,
    /// a few metres from its glass through a wall, and nineteen
    /// milliseconds a frame for it. The leaf is the only opening this room
    /// has, so shut it answers every eye outside.
    ///
    /// And the two halves that stop it being a rule that draws nothing: the
    /// same eye with the leaf off its frame, and a body in the corridor
    /// with the leaf shut behind it.
    #[test]
    fn the_nook_pays_nothing_while_the_bookcase_is_shut() {
        let places = crate::landmark::all(0.0, 0.0);
        let found = |slug: &str| -> Vec3 {
            places
                .iter()
                .find(|one| one.slug == slug)
                .unwrap_or_else(|| panic!("no landmark called {}", slug))
                .at
                + vec3(0.0, crate::EYE, 0.0)
        };

        let nook = found("nook");
        let corridor = found("mirrors");

        assert!(
            !inside(nook),
            "the nook's own landmark now stands inside the corridor, so this \
             test is asking about the wrong room"
        );

        assert!(
            !open_to(nook, 0.0),
            "the nook reads as having the corridor open to it with the leaf \
             shut, so the frame renders the world {} more times for a room \
             behind a bookcase",
            SIDES.len() * DEEP
        );

        assert!(
            open_to(nook, 1.0),
            "the leaf is off its frame and the nook still cannot see the \
             corridor, so the mirrors are dark through an open door"
        );

        assert!(
            open_to(corridor, 0.0),
            "a body in the corridor with the leaf shut behind it reads as \
             unable to see the room it is standing in"
        );

        // **And jumping in the nook keeps it.** The nook's floor is 1.55
        // over this corridor's, so a standing eye there is ten centimetres
        // under the lid: a band from the floor to the lid passes it by that
        // margin and a jump leaves the band. With the bookcase open that is
        // the mirrors going out in the air and coming back on landing.
        assert!(
            above_its_floor(nook + Vec3::Y * 2.5),
            "an eye 2.5 over the nook's floor reads as under this corridor's, \
             so the mirrors go out when you jump with the bookcase open"
        );
    }

    /// Spec 0061. The plane handed to the engine is the glass's own.
    ///
    /// **Two centimetres, and it is the difference between a reflection and
    /// a reflection of the wrong room.** Reflecting in the wall rather than
    /// in the glass puts the whole corridor `PROUD` deeper than it is, and
    /// what that looks like is a mirror very slightly out, which is the kind
    /// of wrong nobody can name from a picture.
    #[test]
    fn the_mirror_plane_is_the_glass_and_not_the_wall() {
        for side in SIDES {
            let (on, normal) = plane(side);
            let (pane_at, _) = pane(side, along()[0]);

            assert!(
                (on.x - pane_at.x).abs() < 1e-6,
                "the mirror plane is at x {} and the glass at {}",
                on.x,
                pane_at.x
            );
            assert!(
                (on.x - (middle() + side * wide())).abs() > 1e-6,
                "the mirror plane is the wall's at x {}, not the glass's",
                on.x
            );
            // and it faces into the room
            assert!(
                normal.x * side < 0.0,
                "the glass on side {} faces {}, which is into the wall",
                side,
                normal.x
            );
        }
    }

    /// Spec 0061. Every panel on a wall is in that wall's one plane, which
    /// is what makes one target right for six of them.
    #[test]
    fn every_panel_on_a_wall_is_in_the_same_plane() {
        for side in SIDES {
            let (on, _) = plane(side);

            for at in along() {
                let (pane_at, size) = pane(side, at);
                assert!(
                    (pane_at.x - on.x).abs() < 1e-6,
                    "a panel at z {} sits at x {} and the wall's plane is {}",
                    at,
                    pane_at.x,
                    on.x
                );
                assert!(size.x.abs() < 1e-6, "a pane has thickness, so it is a slab");
            }
        }
    }

    /// Spec 0061. The panels fit between the walls with the run centred.
    #[test]
    fn the_panels_fit_the_corridor_and_are_centred_in_it() {
        let places = along();
        assert_eq!(places.len(), PANELS);

        let first_edge = places[0] - PANEL_WIDE * 0.5;
        let last_edge = places[PANELS - 1] + PANEL_WIDE * 0.5;

        assert!(
            first_edge > SOUTH,
            "the first panel starts at {} and the corridor at {}",
            first_edge,
            SOUTH
        );
        assert!(
            last_edge < NORTH,
            "the last panel ends at {} and the corridor at {}",
            last_edge,
            NORTH
        );
        assert!(
            ((first_edge - SOUTH) - (NORTH - last_edge)).abs() < 1e-4,
            "the run is not centred: {} spare at the south end and {} at the north",
            first_edge - SOUTH,
            NORTH - last_edge
        );
        // and they do not overlap each other
        const _: () = assert!(PITCH > PANEL_WIDE);
    }

    /// Spec 0061. The frames stand clear of the glass, so no two drawn faces
    /// share a plane.
    /// Spec 0061: the glass is asked for where it can be seen and nowhere
    /// else.
    ///
    /// **Because a mirror is the world drawn again.** Pushed every frame,
    /// as they were until 2026-11-11, the two walls cost a whole second
    /// render each from every spot in the building and every spot outside
    /// it. From the top of Bifröst, where no corridor behind a bookcase can
    /// possibly be in sight, a frame was 139 ms against 17.5 with this
    /// rule in.
    ///
    /// Held from both sides: its own room and the nook that opens off it
    /// are inside the reach and under a roof, and the landing at the top of
    /// the bridge is outside both.
    #[test]
    fn the_glass_is_only_asked_for_where_it_can_be_seen() {
        let room = crate::room::Room::of(crate::games());
        let reaches = room.reaches;
        let (ball, _) = glass_ball();
        let far = as_far_as_it_is_seen(reaches);
        let (nook, size) = crate::room::nook_floor(reaches);

        // its own room, and the far corner of the nook it opens off
        let corridor = vec3(middle(), 0.0, (SOUTH + NORTH) * 0.5);
        let corner = vec3(nook.x - size.x * 0.5, 0.0, nook.z - size.z * 0.5);

        for (called, at) in [("the corridor", corridor), ("the nook", corner)] {
            assert!(
                ball.distance(at) <= far,
                "{} is {:.1} off, past a reach of {:.1}",
                called,
                ball.distance(at),
                far
            );
            assert!(
                !room.out_of_doors(at + Vec3::Y * crate::EYE),
                "{} reads as out of doors, so the glass would go out in it",
                called
            );
        }

        // and the landing at the top of the bridge, which is neither
        let (landing, _) = crate::gate::at(reaches);

        assert!(
            ball.distance(landing) > far,
            "the landing is {:.1} off, inside a reach of {:.1}",
            ball.distance(landing),
            far
        );
        assert!(
            room.out_of_doors(landing + Vec3::Y * crate::EYE),
            "the landing reads as indoors"
        );
    }

    #[test]
    fn the_frames_stand_clear_of_the_glass() {
        // `const`s, so this is a compile-time truth stated where a reader
        // of this test will look for it rather than an assertion that can
        // fail
        const _: () = assert!(FRAMED > PROUD);

        for side in SIDES {
            let (on, _) = plane(side);
            for frame in frames() {
                let faces = [frame.min.z, frame.max.z];
                for face in faces {
                    assert!(
                        (face - on.z).abs() > 1e-4,
                        "a frame face at z {} is in the glass's own plane",
                        face
                    );
                }
            }
        }
    }

    /// Spec 0061. No two pieces of one frame sit in the same place.
    ///
    /// **Which is how a frame stops speckling.** The stiles ran the full
    /// height of the opening and the sill runs its full width, so at each
    /// corner two boxes overlapped with their fronts in one plane and both
    /// on show. Two drawn faces in one plane is the fault this building has
    /// hit seven times and it reads as speckle that crawls as you move:
    /// Jake, 2026-11-09, there is stippling around the mirrors.
    ///
    /// Touching is fine and is what a frame is. Overlapping is not.
    #[test]
    fn no_two_pieces_of_a_frame_overlap() {
        for side in SIDES {
            let pieces = frames_of(side);

            for (n, one) in pieces.iter().enumerate() {
                for other in pieces.iter().skip(n + 1) {
                    let over = |low: f32, high: f32, from: f32, to: f32| {
                        high - from > 1e-4 && to - low > 1e-4
                    };

                    assert!(
                        !(over(one.min.x, one.max.x, other.min.x, other.max.x)
                            && over(one.min.y, one.max.y, other.min.y, other.max.y)
                            && over(one.min.z, one.max.z, other.min.z, other.max.z)),
                        "two pieces of a frame on side {} overlap: {:?} and {:?}",
                        side,
                        one,
                        other
                    );
                }
            }
        }
    }

    /// Spec 0061. The leaning glass stays in the gap it was given.
    ///
    /// **This is what sizes `LEAN`.** The pane turns about its own middle,
    /// so its head swings toward the wall it stands `PROUD` of and its foot
    /// swings out toward the frame's `FRAMED`. Too much and the head is in
    /// the wall, which is two drawn faces in one plane and the fault this
    /// building has hit seven times; too much the other way and the foot is
    /// through the frame that is meant to hold it.
    #[test]
    fn the_leaning_glass_clears_both_the_wall_and_the_frame() {
        // what a frame's foot is allowed to put in your way, which is the
        // thing the lean actually spends. Stated here because nothing else
        // bounds it once the frame leans with the glass.
        const UNDERFOOT: f32 = 0.15;
        let half = (PANEL_HEAD - PANEL_FOOT) * 0.5;

        for side in SIDES {
            let (lies, _) = pane(side, along()[0]);
            let wall = middle() + side * wide();
            let turn = glam::Quat::from_rotation_z(lean(side));
            // the pane's own up, which is its normal turned a quarter
            let up = turn * Vec3::Y;
            // and its own out, which is where the frame in front of it is
            let out = turn * vec3(-side, 0.0, 0.0);

            for end in [-half, half] {
                let glass = lies + up * end;
                // the frame at the same height, off the same lean
                let face = lies + up * end + out * (framed(side) - proud(side));

                let off = (glass.x - wall) * -side;
                let frame = (face.x - wall) * -side;

                assert!(
                    off >= PROUD - 1e-4,
                    "the glass at y {} stands {} off the wall and PROUD is {}",
                    glass.y,
                    off,
                    PROUD
                );
                assert!(
                    off < frame,
                    "the glass at y {} stands {} off the wall and its frame {}",
                    glass.y,
                    off,
                    frame
                );
                assert!(
                    frame < UNDERFOOT,
                    "a frame at y {} is {} into the room, past the {} it is given",
                    glass.y,
                    frame,
                    UNDERFOOT
                );
            }
        }
    }

    /// Spec 0061. Every copy is the frame's own size, which is one
    /// reflected pixel to one of the screen's.
    ///
    /// **Because a target's size is a resolution.** Engine spec 0092's
    /// glass samples by screen position, so anything smaller than the frame
    /// is the picture the screen would show, read off fewer pixels than it
    /// is drawn on. 640 square against a window 1200 across was a third of
    /// them: Jake, 2026-12-22, *the reflections are blurry*.
    ///
    /// **Every copy and not just the near one**, because the taper was
    /// buying nothing: four tapered and four at full size measure the same
    /// 13.8 ms a frame. A pass costs and a pixel does not.
    #[test]
    fn every_copy_is_drawn_at_the_frame_s_own_size() {
        for frame in [(1200.0, 948.0), (3024.0, 1890.0), (640.0, 480.0)] {
            assert_eq!(
                picture_size(frame),
                (frame.0 as u32, frame.1 as u32),
                "a copy at a frame of {:?} is not the frame",
                frame
            );
        }
    }

    /// Spec 0061. A step either side of the way is the corridor and the
    /// nook, which is what picks the words on the shut case.
    ///
    /// **Because the words are chosen by where you stand**, and
    /// `tells::mirror_case_says` is told `inside(at)` and nothing else. Its
    /// own tests ask what each state says; this one asks that the two
    /// states are the two sides of the leaf. Jake, 2026-12-21: the hint
    /// read from inside, where no book is in frame.
    #[test]
    fn a_step_either_side_of_the_way_tells_the_corridor_from_the_nook() {
        let (south, north) = way();
        let down_the_way = (south + north) * 0.5;

        assert!(
            inside(glam::vec3(EAST - 1.0, 0.0, down_the_way)),
            "a body a metre into the corridor is not in it"
        );
        assert!(
            !inside(glam::vec3(EAST + 1.0, 0.0, down_the_way)),
            "a body a metre into the nook is counted as in the corridor"
        );
    }

    /// Spec 0061. Four copies a wall, which is eight passes over the scene.
    ///
    /// **A frame budget, held here because nothing else holds it.** Each
    /// copy of each wall is a whole pass and they cost 1.15 ms apiece, so
    /// six put this corridor at 18.4 ms against the 16.7 a 60 Hz frame
    /// gets, and Jake felt it as stuttering. Four is 13.7.
    #[test]
    fn a_wall_holds_four_copies_and_no_more() {
        assert_eq!(DEEP, 4);
        assert!(
            DEEP * SIDES.len() <= 8,
            "{} passes over the scene is more than a 60 Hz frame has room for",
            DEEP * SIDES.len()
        );
    }

    /// Spec 0061. The lintel comes down past the bookcase's top rather than
    /// meeting it along one line.
    ///
    /// **Two boxes that meet exactly leave a crack.** Both stood at 1.90,
    /// abutting at the wall's inner face, and from the corridor that line
    /// let the nook's lit ceiling through as a dashed white hairline the
    /// length of the shut leaves: Jake, 2026-12-22, there is a gap though
    /// above the doors. The lintel itself was added for the same room's
    /// coarser version of this, a bright strip over the whole bookcase.
    #[test]
    fn the_lintel_laps_over_the_bookcase_rather_than_meeting_it() {
        let room = crate::room::Room::of(crate::games());
        let (south, north) = way();
        let top = crate::study::CASE.z;

        let over = room
            .building()
            .into_iter()
            .find(|box_| {
                box_.max.y > TALL - 1e-3
                    && box_.min.y > 0.5
                    && box_.min.z < south + 1e-3
                    && box_.max.z > north - 1e-3
                    && box_.max.z - box_.min.z < (north - south) + 0.2
            })
            .expect("nothing stands over the way into the mirrors");

        assert!(
            over.min.y < top - 1e-4,
            "the lintel's underside at {} meets the bookcase's top at {} \
             along one line, which is where the nook came through",
            over.min.y,
            top
        );
    }

    /// Spec 0061. Every lamp is sunk in its own bowl, rim just over it.
    ///
    /// **The rule this room broke for a month.** A lamp with no fitting is
    /// a bright patch and no reason for it, which is what the baths were
    /// built with and told not to be, and what Jake read here on
    /// 2026-12-22: *these lights don't seem to have a source.* The lamps
    /// were over the panels, which the test below holds, and over nothing
    /// at all, which it did not.
    #[test]
    fn every_lamp_is_sunk_in_its_own_bowl() {
        let bowls = sconces();

        assert_eq!(lamps().len(), bowls.len(), "a lamp apiece and no more");

        for (lamp, bowl) in lamps().iter().zip(&bowls) {
            assert!(
                (lamp.x - bowl.x).abs() < 1e-4 && (lamp.z - bowl.z).abs() < 1e-4,
                "a lamp at {} is not over the bowl at {}",
                lamp,
                bowl
            );

            let rim = bowl.y + SCONCE_TALL * 0.5;
            let foot = bowl.y - SCONCE_TALL * 0.5;

            assert!(
                lamp.y > foot && lamp.y < rim,
                "a lamp at y {} is outside its bowl, which runs {} to {}",
                lamp.y,
                foot,
                rim
            );
        }
    }

    /// Spec 0061. Each bowl is held off the wall by an arm that touches
    /// both, so nothing hangs in the air.
    #[test]
    fn every_bowl_is_held_by_an_arm_that_reaches_the_wall() {
        let bowls = sconces();
        let arms = brackets();

        assert_eq!(arms.len(), bowls.len());

        for (arm, bowl) in arms.iter().zip(&bowls) {
            let side = (bowl.x - middle()).signum();
            let face = middle() + side * wide();

            assert!(
                arm.min.x <= face.min(bowl.x) + 1e-4 && arm.max.x >= face.max(bowl.x) - 1e-4,
                "an arm running x {:.3}..{:.3} does not reach from the wall at \
                 {:.3} to its bowl at {:.3}",
                arm.min.x,
                arm.max.x,
                face,
                bowl.x
            );

            assert!(
                arm.min.y > bowl.y - SCONCE_TALL * 0.5 && arm.max.y < bowl.y + SCONCE_TALL * 0.5,
                "an arm running y {:.3}..{:.3} stands outside the bowl it ends in",
                arm.min.y,
                arm.max.y
            );
        }
    }

    /// Spec 0061. Every lamp is in a fitting, which here means over a panel.
    ///
    /// The baths were built with the lamps along the ceiling and the sconces
    /// on a wall, so the ceiling glowed at nothing and every sconce was dark.
    #[test]
    fn every_lamp_sits_over_a_panel() {
        let places = along();
        let panels: usize = SIDES.iter().map(|side| along_wall(*side).len()).sum();

        assert_eq!(
            lamps().len(),
            panels,
            "a panel with no lamp over it is a frame nobody lit"
        );

        for lamp in lamps() {
            assert!(
                places.iter().any(|at| (at - lamp.z).abs() < 1e-4),
                "a lamp at z {} is over no panel",
                lamp.z
            );
            assert!(
                lamp.y > PANEL_HEAD,
                "a lamp at y {} is behind the glass rather than over it",
                lamp.y
            );
            assert!(
                (lamp.x - middle()).abs() < wide(),
                "a lamp at x {} is inside the wall",
                lamp.x
            );
        }
    }

    /// Spec 0061. The floor meets the hall's rather than lapping under it,
    /// and the walk is level across the seam.
    ///
    /// **This started out lapped and was wrong.** Two floors at one height
    /// that overlap put both their tops in one plane, and the engine's own
    /// coplanar check found it at once: x 2.40 to 2.70 at y 0, which is the
    /// floor you walk in on. `behind` came back as carpet torn into bands for
    /// the same reason, and its answer was two numbers for two questions.
    ///
    /// Here one number does, which is what the walk says: the seam at the
    /// hall's edge is crossed level, and `the_floors_lap_without_a_step`
    /// walks it. The lap `behind` needs is for a five metre gap under a wall;
    /// this is a doorway in the open.
    #[test]
    fn the_floor_meets_the_nooks_without_a_lap() {
        let ours = floor();

        assert!(
            (ours.max.x - NOOK_FLOOR_ENDS).abs() < 1e-6,
            "this floor ends at {} and the nook's starts at {}: overlapping, \
             their tops are one plane and the two fight",
            ours.max.x,
            NOOK_FLOOR_ENDS
        );
        assert_eq!(
            drawn_floor(),
            ours,
            "the drawn floor and the walked one have come apart, which is two \
             numbers where the walk says one will do"
        );
        assert!(
            ours.max.y <= 0.0 && ours.min.y < 0.0,
            "the floor's top is not where every other floor's is"
        );
    }

    /// Spec 0061. The corridor is clear of everything else in the building.
    ///
    /// **Asked of the building rather than of the constants**, which is the
    /// whole reason the placement was asked of `room::grounds` first. A room
    /// that overlaps another is the fault that put a sky inside the building
    /// and a garden under a tongue of the hall's floor.
    #[test]
    fn the_corridor_is_clear_of_every_other_room() {
        let room = crate::room::Room::of(crate::games());
        let inside = Aabb::new(
            vec3(WEST + 0.01, 0.01, SOUTH + 0.01),
            vec3(EAST - 0.01, crate::room::soffit() - 0.01, NORTH - 0.01),
        );

        let ours = solid();

        for (name, ground) in room.grounds() {
            let meets = ground.min.x < inside.max.x
                && ground.max.x > inside.min.x
                && ground.min.z < inside.max.z
                && ground.max.z > inside.min.z
                && ground.min.y < inside.max.y
                && ground.max.y > inside.min.y;

            assert!(
                !meets || ours.contains(&ground),
                "{} reaches into the corridor: x {:.2}..{:.2} z {:.2}..{:.2}",
                name,
                ground.min.x,
                ground.max.x,
                ground.min.z,
                ground.max.z
            );
        }
    }

    /// Spec 0061. Nothing is built behind the wall this room builds for
    /// itself, which is the west one.
    ///
    /// **The east wall is the nook's, and the nook is right behind it.** That
    /// is fine now and was not: engine spec 0090 drew a reflection from the
    /// reflected eye with no near plane on the glass, so standing two metres
    /// off a panel put that eye two metres into the nook and everything
    /// between was in the picture. A fitting 30 cm the far side of the
    /// borrowed wall is what found it, and engine spec 0093 is the answer.
    ///
    /// So this checks only the side where emptiness is still doing work: the
    /// west wall backs onto open ground, and a room built out there would
    /// not show through, but it would be two walls in one plane.
    #[test]
    fn nothing_is_built_against_the_west_wall() {
        let room = crate::room::Room::of(crate::games());
        let ours = solid();

        for box_ in room.building() {
            if ours.contains(&box_) {
                continue;
            }
            let meets = box_.min.z < NORTH
                && box_.max.z > SOUTH
                && box_.min.x < WEST
                && box_.max.x > WEST - THICK - 0.5
                && box_.min.y < TALL
                && box_.max.y > 0.0;

            assert!(
                !meets,
                "something is against the west wall: x {:.2}..{:.2} \
                 z {:.2}..{:.2}, which is two walls in one plane",
                box_.min.x, box_.max.x, box_.min.z, box_.max.z
            );
        }
    }

    /// Spec 0061. No panel, frame or lamp covers the way through.
    ///
    /// **This is the one Jake found by standing in the room.** Two of the
    /// five panels landed across the opening, so the way out was behind a
    /// mirror: he could see the gap reflected in the west wall and could not
    /// find it in the east. Every other test passed, because they all asked
    /// about panels or about the opening and none asked about both.
    #[test]
    fn nothing_hangs_over_the_way_through() {
        let (south, north) = way();

        for at in along_wall(1.0) {
            let (from, to) = (at - PANEL_WIDE * 0.5, at + PANEL_WIDE * 0.5);
            assert!(
                from >= north || to <= south,
                "a panel covering z {:.2}..{:.2} hangs over the way through at \
                 {:.2}..{:.2}, so the way out is behind a mirror",
                from,
                to,
                south,
                north
            );
        }

        // the frames follow the panels, so they must be clear too
        for frame in frames() {
            let on_the_nooks_wall = frame.min.x > middle();
            if !on_the_nooks_wall {
                continue;
            }
            assert!(
                frame.min.z >= north || frame.max.z <= south,
                "a frame at z {:.2}..{:.2} hangs over the way through",
                frame.min.z,
                frame.max.z
            );
        }

        // and the west wall keeps all of them, because it has no hole
        assert_eq!(
            along_wall(-1.0).len(),
            PANELS,
            "the west wall lost a panel to an opening it does not have"
        );
        assert!(
            along_wall(1.0).len() < PANELS,
            "the east wall kept every panel, so none of them was in the way \
             and this test is checking nothing"
        );
    }

    /// Spec 0061. The opening is exactly the pair of bookcases that swing.
    ///
    /// **This replaced a check on the hall's cabinets.** The room was going
    /// to be off the hall's east wall and that wall turned out to be full:
    /// its cabinets grow symmetrically out from z 0 with the game count, so
    /// the middle is never free and the free ends move. When the room moved
    /// to the nook the old test went on passing while checking a wall
    /// nothing was in, which is worse than no test.
    ///
    /// What matters here instead is that the hole and the leaves standing in
    /// it are the same span. `way` holds its own numbers, so if a bookcase
    /// ever moves this is what says the hole no longer matches the thing
    /// hiding it.
    #[test]
    fn the_opening_is_exactly_the_leaves_that_swing() {
        let room = crate::room::Room::of(crate::games());
        let (south, north) = way();

        let leaves: Vec<_> = (CASE..CASE + CASES)
            .filter_map(|n| room.bookcases.get(n))
            .map(crate::room::Room::bookcase_box)
            .collect();

        assert_eq!(
            leaves.len(),
            CASES,
            "there are not {} leaves to swing",
            CASES
        );

        let from = leaves.iter().map(|b| b.min.z).fold(f32::INFINITY, f32::min);
        let to = leaves
            .iter()
            .map(|b| b.max.z)
            .fold(f32::NEG_INFINITY, f32::max);

        assert!(
            south > from && north < to,
            "the opening is z {:.2}..{:.2} and the leaves cover {:.2}..{:.2}, \
             so the hole shows past the bookcases standing in it",
            south,
            north,
            from,
            to
        );
        assert!(
            (south - from) < 0.05 && (to - north) < 0.05,
            "the opening is z {:.2}..{:.2} inside leaves covering {:.2}..{:.2}, \
             which is a wall where the way through should be",
            south,
            north,
            from,
            to
        );
    }

    /// The whole building's boxes, because a walk that only knows this
    /// corridor's own walks through the hall's wall.
    fn everything() -> Vec<Aabb> {
        opened(1.0)
    }

    /// The building with this room's leaf however far open.
    fn opened(by: f32) -> Vec<Aabb> {
        let mut room = crate::room::Room::of(crate::games());
        room.mirror_swing = by;
        room.solid()
    }

    /// Drives a body through a building whose leaf is however far open.
    fn walked_with(solid: &[Aabb], from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * crate::SPEED
            } else {
                Vec3::ZERO
            };

            let (next, fell) =
                crate::walk::walk(at, wish, falling, crate::RADIUS, step, solid, true);
            at = next;
            falling = fell;
        }

        at
    }

    /// Drives a body this size with the game's own `walk` from one place
    /// towards another, and says where it ended up.
    ///
    /// **Walked and not measured**, which is what this building has learned
    /// the hard way: the pool's steps had four legal rises and were one solid
    /// block you could not climb, and every rise passed.
    fn walked(from: Vec3, to: Vec3, seconds: f32) -> Vec3 {
        let solid = everything();
        let step = 1.0 / 60.0;
        let mut at = from;
        let mut falling = 0.0;

        for _ in 0..(seconds / step) as u32 {
            let way = vec3(to.x - at.x, 0.0, to.z - at.z);
            let wish = if way.length_squared() > 1e-4 {
                way.normalize() * crate::SPEED
            } else {
                Vec3::ZERO
            };

            let (next, fell) =
                crate::walk::walk(at, wish, falling, crate::RADIUS, step, &solid, true);
            at = next;
            falling = fell;
        }

        at
    }

    /// Spec 0061. You can get in from the hall and back out again.
    ///
    /// **Both ways, and from more than one spot.** One path in is not a way
    /// in: you walk at a door from wherever you happen to be standing, and
    /// the doorway here is a 1.20 gap between two cabinets.
    /// Spec 0061. With the leaf open you can get in from the nook and back
    /// out again, and with it shut you cannot.
    ///
    /// **Both halves, because a secret door that is always open is a
    /// doorway.** The wall is lined end to end with bookcases 1.10 apart, so
    /// there was never a clear stretch for a door and spec 0007 had already
    /// settled what to do: one swings, and a wall with a bookcase sized hole
    /// in it is still a wall from the room.
    #[test]
    fn the_nook_lets_you_into_the_mirrors_and_back() {
        let through = (way().0 + way().1) * 0.5;
        let inside = vec3(middle(), 1.0, through);

        // in, from three places in the nook, not one: you walk at a door
        // from wherever you happen to be standing
        // spread in front of the opening rather than along the whole wall:
        // the rest of that wall is bookcases that do not swing, and walking
        // into one is the door working
        for from in [
            vec3(-11.0, 1.0, through),
            vec3(-11.0, 1.0, through - 0.4),
            vec3(-11.0, 1.0, through + 0.4),
        ] {
            let got = walked(from, inside, 10.0);

            assert!(
                got.x < EAST - 0.5,
                "from the nook at z {:.1} you got to x {:.2}, which is still \
                 outside the corridor",
                from.z,
                got.x
            );
        }

        // and back out into the nook
        let out = walked(inside, vec3(-11.0, 1.0, through), 10.0);
        assert!(
            out.x > EAST + 0.3,
            "you ended at x {:.2}, so you cannot get back out",
            out.x
        );

        // **and shut, you cannot.** A secret door that is always open is a
        // doorway, and nothing about a picture of a bookcase says which.
        let shut = opened(0.0);
        let stopped = walked_with(
            &shut,
            vec3(-11.0, 1.0, through),
            vec3(middle(), 1.0, through),
            10.0,
        );
        assert!(
            stopped.x > EAST,
            "with the leaf shut you still got to x {:.2}, so the bookcase is \
             not standing in the hole",
            stopped.x
        );
    }

    /// Spec 0061. You can walk the whole length without being stopped.
    ///
    /// The panels stand proud of the walls and the frames stand proud of the
    /// panels, so the clear width is less than the four metres between the
    /// walls. This walks it rather than subtracting.
    #[test]
    fn nothing_blocks_the_walk_down_the_corridor() {
        let start = vec3(WEST + 0.6, 1.0, 0.0);
        let far = vec3(EAST - 0.6, 1.0, 0.0);

        let got = walked(start, far, 20.0);
        assert!(
            got.x > EAST - 1.2,
            "you got to x {:.2} of {:.2}, so something stops you partway",
            got.x,
            EAST - 0.6
        );

        // and along each side, close to the glass, where the frames are
        for side in SIDES {
            let near = middle() + side * (wide() - FRAMED - crate::RADIUS - 0.05);
            let got = walked(
                vec3(near, 1.0, SOUTH + 0.6),
                vec3(near, 1.0, NORTH - 0.6),
                20.0,
            );
            assert!(
                got.z > NORTH - 1.2,
                "walking the side at x {:.2} stopped at z {:.2}",
                near,
                got.z
            );
        }
    }

    /// Spec 0061. You stand on the floor rather than falling through it or
    /// rising onto a ledge where the two floors lap.
    #[test]
    fn the_floors_lap_without_a_step() {
        let mut last: Option<f32> = None;

        // across the seam between the nook's floor and this one, which is
        // at NOOK_FLOOR_ENDS, standing on a line through the doorway
        let through = (way().0 + way().1) * 0.5;

        for x in [-11.5f32, -12.2, -12.7, -13.0, -13.6, -14.5] {
            let at = walked(vec3(x, 1.2, through), vec3(x, 1.2, through), 1.5);
            if let Some(was) = last {
                assert!(
                    (at.y - was).abs() < 1e-3,
                    "standing at x {} puts you at y {:.3} where the step \
                     before was {:.3}, so there is a ledge at the seam",
                    x,
                    at.y,
                    was
                );
            }
            last = Some(at.y);
        }
    }
}
