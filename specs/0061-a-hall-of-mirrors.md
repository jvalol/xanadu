# 0061 A hall of mirrors

**Status:** implemented
**Date:** 2026-11-08

## Goal

A corridor behind the nook's bookcases whose two long walls are mirrors, with
you in them. The first room in this building that shows the person walking it.

## Why it belongs here

Jake's idea, 2026-10-16, raised at the end of a message about something else,
and he named the hard part in the same breath: it would need some kind of
avatar, because everything here is seen from inside one head and there is no
body to reflect.

Two things changed. The building draws people now, so a figure exists where
none did. And on 2026-11-08 he chose a real reflection over a funhouse faked
from a warped duplicate.

**That choice cost four engine specs, and three of them exist because this
room went looking.** 0090 gave the renderer a texture it draws into. 0091
exists because 0090 was unreachable from a game. 0092 exists because 0090
claimed the mirror flip lives in a quad's uv and it does not. 0093 exists
because a reflection with no near plane on the glass needs several metres of
nothing behind it, and this building has nowhere like that.

**The hard half is unchanged.** Every version of a person in this building
was wrong at close range first, and a hall of mirrors is nothing but close
range. That is the part this spec cannot settle and the window can.

## Where it goes, and why there

**West of the nook: x -16.90 to -12.85, z -4.30 to 5.60.** Four metres across
and ten long. Asked of `room::grounds` and of the building's own boxes rather
than worked out from the constants, because this project has lost a sitting
to the second way.

**Three placements failed before this one**, and each failure was the
building saying something.

The hall's east wall is full. Its cabinets grow symmetrically outward from
z 0 with the game count, ±0.47 at one game and ±8.18 at sixteen, so the
middle is never free and the free ends move. Cutting that wall also broke the
plaster, the benches and the walk-through check, because unlike the west wall
it had never been cut.

The strip east of the hall is bounded by the gallery to the south and the
solar system from z 6.50 north, and a corridor placed to clear the cabinets
overlapped the gallery's floor.

And this corridor's first north end at z 6.80 both enclosed the garden's
outer face and left an unfloored strip short of it. Pulling back to 5.60
settles both, at the cost of one panel a wall.

**North of the cellar stair.** The nook's west wall was already in three
pieces round an opening at z -6.75 to -4.55, which is the way down: nine
steps marching west. This room begins just north of them.

**And west of it is empty, which still matters on one side.** The east wall
is the nook's own, borrowed the way the garden borrows the hall's, and the
nook stands right behind it. That is only tolerable because of engine spec
0093; without the clip plane, standing two metres off those panels would put
the reflected eye two metres into the nook.

## The way in is a pair of bookcases

**The nook's west wall is lined end to end with them, 1.10 apart.** There was
never a clear stretch to put a door in. Spec 0007 settled that for the way
down to the cellar: one bookcase swings, and a wall with a bookcase sized
hole in it is still a wall from the room, because a bookcase is standing in
the hole.

So this is the same, at `mirrors::CASE`, with its own latch, its own swing
and its own handle. Not shared with the cellar's, because two secret doors
sharing one handle is one secret door. Not beside the cellar's pair either,
and not at either end of the run.

**Two leaves and not one, which took building it wrong to learn.** A bookcase
is 1.10 wide and a body is 0.90 across, so a single leaf leaves ten
centimetres a side and the walk stops dead inside the opening. The cellar's
way down is a pair for exactly this reason and nothing said so until this
room could not get through its own door.

**With a lintel over it.** The opening is `mirrors::HIGH`, which is a
bookcase's height, not the wall's. Full height it showed as a bright strip
above the leaves, which the nook's own reference picture caught at 0.4% of
its pixels.

## What is in it

**Two mirrored walls, one target each, five panels to a wall.** Panels in one
plane are one reflection, so a wall of five costs one target rather than
five. Engine spec 0092 is what makes that true rather than hopeful: the
sample is by screen position, so each panel reads the part of its plane's
reflection standing behind it. Engine spec 0091 caps a frame at two mirrors
because each is a pass over the whole scene, which is exactly what this room
wants.

**The glass is a plain quad.** Its uv is never read, so there is no mirrored
mesh and nothing here decides the flip.

**Framed, and the frames are what make it panels rather than a wall of
glass.** Ten metres of unbroken mirror is one surface, which is the fault
this building keeps hitting in other forms. They stand further off the wall
than the glass does, so no two drawn faces share a plane.

**Lamps in the frames and not on the ceiling**, derived from the panels the
way `spa::lamps` comes off `spa::sconces`. The baths once had a glowing
ceiling and dark sconces because two lists said where the light was.

One over each panel, and they go to the scene through the ranked and frustum
culled list in `main` rather than straight at it from this room's own drawing.
Pushed straight, they went in ahead of that list, so eight lamps behind a
bookcase held eight of the building's sixty four slots from everywhere in it:
the count was halved to five for it and the entrance was still three over the
cap. Through the list they are culled like every other room's, there is no
overflow anywhere in the building, and the corridor has its eight back. Jake,
2026-11-08, why not up the lamps from 8 instead of down to 5.

What that does not fix is the leak: these lamps do not cast, so what they put
on the corridor's side of the nook's bookcases they put on the nook's side
too. It was there at five and is a little stronger at eight. Visible in
`tests/rooms/nook.png` and `tests/rooms/wayup.png`, which both moved by under
two per cent of their pixels when the count went up.

**And facing the way you face, which took two goes.** Every account of
which way a figure points is `(sin facing, 0, -cos facing)`: `Arcade::forward`,
the `way.x.atan2(-way.z)` that `people::walking` and `aloft::walking` build a
facing with, and the `ahead` and `side` that `stand` places eyes and arms
along. The body's mesh was turned with `Quat::from_rotation_y(facing)`, which
sends its own `-Z` the other way, so every figure in the building stood
mirrored about the north line. It showed up nowhere until a figure was looked
at straight on, because a torso is a symmetric box and a guest walking a
corridor is near enough sin or cos of nought for the two to agree.
`tests::a_figure_faces_the_way_its_own_facing_says` holds them together now.

What that did not change is any picture, because the eyes were already placed
along `ahead` and they are the only part of a figure that says which way it
is pointing. Measured by making them large: at Jake's own pose the face is on
the side of the head you can see. The corridor's reflection is the right way
round too, measured by painting the north end red and looking west, where it
comes back on the left, which is north.

**Every copy is the frame's own size.** They were 640 square, which is a
resolution and not a size: engine spec 0092's glass samples by screen
position, so what a target holds is the picture the screen would show, and
640 against a window 1200 across is that picture read off a third of the
pixels it is drawn on. Jake, 2026-12-22: *the reflections are blurry, I
would expect to see more detail from the rubik's cube.* One reflected pixel
to one of the screen's now, and the window's shape rather than a square.
`before_frame` says the sizes again every frame, which costs a comparison,
since a window that goes full screen is a frame the targets were not made
at.

Every copy and not just the near one. They were tapered first, on the
reasoning that the fourth copy is small on the screen. That is true and it
is not what costs: four tapered and four at full size both measure 13.8 ms
a frame over three rounds, and the tapered ones are visibly softer where
the tunnel is most worth looking at.

**The lintel laps four centimetres over the bookcase's top.** The opening
ends at the bookcase's own height and the lintel began there too, so the two
boxes met along one line at the wall's inner face. Above that line on the
nook's side is open lit air up to the nook's ceiling, and a line where two
boxes meet exactly is a crack: from the corridor it read as a dashed white
hairline the length of the shut leaves. Jake, 2026-12-22, *there is a gap
though above the doors.* `HIGH` is read off `study::CASE` now rather than
written beside it as a second 1.90, so a taller bookcase cannot quietly
bring back the bright strip the lintel was put there to stop.

**A brass bowl over each panel, with the lamp sunk in it.** The lamps were
over the panels from the first build and in nothing at all, so each one was
a pool of light on a soffit with no reason for it. Jake, 2026-12-22: *these
lights don't seem to have a source.* This is the rule the baths were built
against and told to follow, and this room broke it the same way: the light
was derived from the frames, which is half of it, and no fitting was ever
drawn. Now `lamps` is `sconces` lifted four centimetres, which puts the lamp
a centimetre under the rim, and the two cannot drift. The lamps cast no
shadow, so sinking them changes the wash on the ceiling by nothing.

**Four copies down each wall, not two**, per engine spec 0154. The engine
capped a mirror at two pictures and the deepest of them carries no glass, so
the second copy of the corridor drew its far wall as whatever stands behind
it: the nook's brick behind the east wall and this room's own panelling
behind the west. Jake, 2026-12-22, read the pair as disagreeing, and they
did, though not about the reflection. One reflection two copies long, ending
on two different walls. `mirrors::DEEP` holds how many.

Four and not more, because each copy of each wall is a whole pass over the
scene and they cost 1.15 ms apiece. Timed warm over three interleaved
rounds at one pose, a frame in this corridor runs 9.2 ms at two copies,
13.7 at four and 18.4 at six, against 4.6 for the room with no mirrors in
it at all. A 60 Hz frame gets 16.7, so six was over it, and Jake felt it:
*a little bit of stuttering moving around.* Four and six are the same
picture from the middle of the corridor. Three drops a lamp off the end of
the run, so four is the floor rather than the compromise.

**The west wall's glass leans four tenths of a degree**, so the recession
bends away instead of stacking. Images in a facing pair turn by twice the
angle between the glass each bounce, so the nth is `2n` times that off true;
at nought they are collinear and every copy lands dead behind the one in
front, which is eight of your own head in a column. Jake, 2026-11-09, the
reflections would naturally curve away, not stack, and he is right about why:
real facing mirrors are never parallel to better than a degree, which is what
makes the chain in a lift arc off and leave.

One wall and not both, because the angle between them is what bends the
chain and one is enough to make it; the east wall is the nook's and leaning
it would lean the bookcases.

*Amended 2026-12-22.* It was a degree and a half while the recession was two
copies long, which is too short to show a bend at all, so the number was
only ever tipping the second copy. At six copies 1.5 puts the fifth fifteen
degrees off true and out of the panel, and the tunnel stops instead of
curving. Jake picked 0.4 off the three looks.

**The frames lean with the glass and the wall does not.** A panel is propped
against the wall the way a mirror is propped against a wall: `proud` and
`framed` stand the whole assembly out by `swing` first, so the head still
clears the wall it leans into, and the drawing turns the frames about the
glass's own middle. The wall, the floor, the lid and every box you can walk
into stay upright, which keeps the corridor square, keeps the collision
honest and keeps a gap from opening at the ceiling. `solid` and the drawing
therefore disagree about those frames by `swing`, on purpose and once.

Six tenths was the most the glass could lean on its own, with the frame
upright: past about a degree its head was in the wall. With the frame leaning
too, geometry stops bounding it and what is left is what a frame's foot puts
in your way. At a degree and a half that is 10.8 cm at the sill, against the
15 that `mirrors::tests::the_leaning_glass_clears_both_the_wall_and_the_frame`
allows, and it fails at four degrees. The other cost is that the reflection is
three degrees out of true, so the reflected floor meets the real one at a
slight kink where a pane stops.

**A frame is four pieces that touch and do not overlap.** The stiles ran the
full height of the opening and the sill runs its full width, so at each
corner two boxes sat in the same place with their fronts in one plane and
both on show. That is the seventh time this building has put two drawn faces
in one plane, and it reads as speckle that crawls as you move: Jake,
2026-11-09, there is stippling around the mirrors. It was there from the
first build of this room; the lean is what made it show, by standing the
frames out where the light catches them.

**A lamp over the way through.** The nook's sconce run is spaced every 2.2
and the opening is 2.18 wide, so the two that bracket it fall a centimetre
outside each end and nothing lands between them: the threshold had a lamp
either side and none over it. Jake, 2026-11-09, the nook floor still reads
black.

It is the nook's own fitting, higher, hung from the middle of `way` so the
door and its lamp cannot come apart, and `Arcade::bookcase_wall` finds which
of the nook's two sconce walls it belongs to rather than indexing one.

**What it does not fix is the floor**, and that was worth finding out. The
same patch looked at directly from inside the corridor is just as dark as it
is in the glass, and the nook's own reference picture has a dark carpet from
end to end. The mirror was telling the truth about a dark room. The lamp
lifts the threshold and the leaves; a lighter floor in there is the nook's
decision and not this room's.

**You, in the glass and not on the screen.** The figure stands where you
stand, facing where you face, with the gait off `paced`, which the footsteps
already keep. It is pushed inside engine spec 0091's bracket, because the
camera is at eye height and the screen would otherwise show the inside of
your own head.

**The floor meets the nook's rather than lapping under it.** It began lapped
and the engine's coplanar check refused it: two floors at one height that
overlap put both tops in one plane, which is what `behind` came back as
carpet torn into bands. Here the seam is crossed level and one number does.

## Acceptance criteria

- The corridor's ground is a box the building serves, so something walks on it. — `room::tests::every_ground_is_a_box_the_building_serves`
- With the leaves open you get in from the nook and back out, and with them shut you do not. — `mirrors::tests::the_nook_lets_you_into_the_mirrors_and_back`
- The opening and the leaves standing in it are the same span. — `mirrors::tests::the_opening_is_exactly_the_leaves_that_swing`
- You can walk its whole length, and both sides of it close to the glass. — `mirrors::tests::nothing_blocks_the_walk_down_the_corridor`
- The floor meets the nook's without a lap, and the seam is crossed level. — `mirrors::tests::the_floor_meets_the_nooks_without_a_lap`, `mirrors::tests::the_floors_lap_without_a_step`
- No two drawn faces share a plane, which is this building's commonest fault. — `mirrors::tests::the_frames_stand_clear_of_the_glass`
- Each wall's panels are all in that wall's one plane, which is what makes one target right for five of them. — `mirrors::tests::every_panel_on_a_wall_is_in_the_same_plane`
- The plane handed to the engine is the glass's own and not the wall it hangs on. — `mirrors::tests::the_mirror_plane_is_the_glass_and_not_the_wall`
- The panels fit, do not overlap, and the run is centred. — `mirrors::tests::the_panels_fit_the_corridor_and_are_centred_in_it`
- Every copy is drawn at the frame's own size. — `mirrors::tests::every_copy_is_drawn_at_the_frame_s_own_size`
- Four copies a wall, which is eight passes over the scene. — `mirrors::tests::a_wall_holds_four_copies_and_no_more`
- The lintel laps over the bookcase's top rather than meeting it. — `mirrors::tests::the_lintel_laps_over_the_bookcase_rather_than_meeting_it`
- Every lamp is over a panel rather than on the ceiling. — `mirrors::tests::every_lamp_sits_over_a_panel`
- And sunk in a bowl of its own, rim just over it. — `mirrors::tests::every_lamp_is_sunk_in_its_own_bowl`
- Each bowl is held off the wall by an arm that touches both. — `mirrors::tests::every_bowl_is_held_by_an_arm_that_reaches_the_wall`
- The leaning glass stays off the wall and inside the frame. — `mirrors::tests::the_leaning_glass_clears_both_the_wall_and_the_frame`
- No two pieces of one frame sit in the same place. — `mirrors::tests::no_two_pieces_of_a_frame_overlap`
- The way through is lit, without a lamp of its own. — `room::tests::the_way_through_is_lit_by_the_room`
- The corridor reaches into no other room. — `mirrors::tests::the_corridor_is_clear_of_every_other_room`
- Nothing is built against the west wall, which would be two walls in one plane. — `mirrors::tests::nothing_is_built_against_the_west_wall`

- Shut, the case looks for a book only from the side that has books on it. — `tells::tests::the_shut_case_looks_for_a_book_only_from_the_side_with_books_on`
- Open, it reads the same from both sides. — `tells::tests::the_open_case_reads_the_same_from_both_sides`
- A step either side of the way is the corridor and the nook. — `mirrors::tests::a_step_either_side_of_the_way_tells_the_corridor_from_the_nook`
- The glass shows the corridor and not a black rectangle. — `tests::the_mirrors_are_drawn`

**The one that was black was the wall behind you.** Its target is filled
from the eye reflected in its own glass, which for a wall you have your back
to is a camera looking away from everything engine spec 0093 lets it draw.
On the screen that cost nothing; inside the other wall's glass it was the
whole picture, and Jake reported it four times in a day. Engine spec 0095 is
the fix.

**And it was found by hanging both targets on the wall as ordinary quads.**
One held the corridor, the other was black, which named the faulty one in a
single build. The position came off his own `WHERE` log rather than being
guessed at, so the first picture reproduced his screenshot exactly.

### 2026-12-21: the back of the case, from behind it

**A bookcase is drawn from the front, and this one is a door.** Its two
sides, its top and all five of its shelves ran the case's full depth, so
their back faces landed in the same plane as the back panel's own back face:
nine exposed faces in one plane. From the front the panel covers every one of
them, which is why the nook carried this from the day it was built. From
inside the mirror room it is the whole wall in front of you, and Jake saw it
as speckled bands, one to a shelf.

The eight that are not the back now stop half a board inside it, where a face
is buried in another solid rather than fighting with it. `study::INSIDE` and
`study::INSET` are that depth and that offset, and `study::carcass` and
`study::board` are the one place the pieces are listed, so the drawing and
the test read the same numbers.

**And the same on the other two axes.** The back, the top and every shelf ran
the case's full width, so their end faces stood in the sides' own outer
planes; the sides ran its full height, so they met the top board's face in
one plane as well. Neither needed the mirror room to see: from the nook the
first read as a light band at every shelf down the outside of a case, which
is what Jake pointed at, and the second as pinholes along the top edge.
`study::BETWEEN` and `study::UNDER` are those two, and the rule the three
make together is that each outer face of a case belongs to one piece: the
sides are its width, the back is its depth, the top board is its height, and
everything else stops half a board inside whichever piece owns the face.

**The repo's own finder did not see it.** `P` runs
`check_fighting_faces` filtered by where a body can reach, and it reported
nothing from that spot with the case shut or open, at either picture size.
The fault was found by reading the two boxes' arithmetic instead.

### 2026-12-21: the pose opens the door it put you behind

**A flag that beats the simulation is not a fix.** Everything behind the
case is reachable only by pulling the book, so a posed camera arrived in a
corridor with a wall where its way through should be, and `--open-case` was
added to hold the leaf open. What it also did was hold it open against you:
it was the swing's target every frame, so Enter moved `mirror_open` and the
leaf did not move. Jake spent a clip pressing it five times. His words on the
first thing offered, which was to make the flag set the state instead of
holding it: *i feel like that's a shortcut, not a fix.*

The pose answers for the doors, the way it already answered for the
watchman's gate on 2026-12-16 when he said much the same thing: *if i start
in valhalla the door should already be open.* A body inside the corridor got
there through the case, so the case starts open; a body in the baths or on
the stair came through the baths' door, so that one does too. Both the state
and the swing are set, since the leaf is drawn from the swing and `update`
only eases it a frame's worth at a time.

`--open-case` is gone, with both of its branches. `mirrors::inside` is the
corridor's own four walls, kept apart from `mirrors::holds`, which is a metre
longer at each end because it decides whether to draw the figure of you.

### 2026-12-21: the hinge is on the face

**A leaf hung down its own middle swings half of itself backwards.**
`Room::swung` pivoted about the case's mid-depth, so as one half came out
into the nook the other went into the wall line, and the wall line there is
the next bookcase along: sixteen centimetres of one case inside another at
the full turn, growing the whole way round. Jake, watching the pair open and
shut: *the hinges seem to overlap with each other.*

Hung on the front face, which is where a hinge goes, the leaf is in front of
the run for the whole swing and never touches it. Shut it is the same leaf in
the same place, since at a swing of nought the turn is the identity and the
hinge drops out. The cellar's pair is the same function and gets the same.

### The shut case says something different from inside

**The hint was written for somebody in the nook.** Shut, the only thing you
can point at from out there is the one book that is not a book, so the case
is called *a bookcase* and the prompt says *another of these is not a book*.
From inside the corridor what faces you is the back of that case, with no
book anywhere in the frame, and it said the same thing. Jake, 2026-12-21.

Inside there is no catch left to hunt: nothing shuts the leaf on its own, so
a body standing behind a shut one pulled it shut itself. It is a door at
that point and says what the building's other doors say, so it is *the back
of the bookcase* and *push it open*.

Open it reads the same from either side, because open it is a leaf rather
than a puzzle and pushing it back is the same act whichever side you are on.

The three states are `tells::mirror_case_says`, in the file the words live
in rather than in the match that draws them, so each is one line and a test
can ask what it says. Which side you are on is `mirrors::inside` and nothing
else, flattened, the way every other question asked of the plan is.

### Verified by hand

- `study::tests::only_the_back_of_the_case_reaches_its_back_plane` — one piece of the nine ends in the back panel's plane, and the other eight end inside the board.
- `study::tests::every_outer_face_of_the_case_belongs_to_one_piece` — one piece in each side's plane and one in the top's.
- `tests::a_pose_behind_a_door_starts_with_it_open` — posed in the corridor the case reads open and stands open, posed in the nook it does not, and the same for the baths' door.
- `room::tests::a_leaf_swings_clear_of_the_run_it_stands_in` — twenty-five steps through the swing, for both pairs, and no step is inside the case beside it.
- `study::tests::shortening_them_took_nothing_off_the_front` — every piece still comes to the case's face.
- The nook reads unchanged until you pull the leaves.
- You are in it, the right way round. — raise one hand and watch which hand the figure raises.
- The screen does not show the inside of your head. — walk at a panel and look down on the way.
- It is worth standing in. Colour, scale and whether the figure reads at close range are Jake's.

## Out of scope

**Curved glass.** Engine spec 0092 samples by screen position, so a curved
panel would read its plane's reflection as though it were flat, which gets
worse with curvature. A warped panel is its own spec, in the engine before it
is here.

**A third mirror.** The cap is two and this room is built for two.

**Dropping the second bounce to save the frame.** Jake, 2026-12-19:
*keep two bounces.* `in_what_order` draws each mirror twice, your own
reflection into `target` and into `inside` the room seen from the other
mirror's reflected camera, and the second of those is the recession.
It costs 1.8 ms, a fifth of the frame standing in the corridor and the
same again in the nook, which is the only other room it is visible
from. Measured two rounds interleaved, 8.544 and 8.515 against 6.741
and 6.987 in the corridor, 9.038 and 9.418 against 7.056 and 7.845 in
the nook.

He looked at both and kept it, and the pictures are why. Neither cheap
way to one bounce degrades gracefully: skipping the inside pass turns
the panes solid black, floor and ceiling and all, because the
first-bounce render then holds the opposite wall's glass sampling a
texture nobody wrote; and pointing `inside` at `target` so the second
bounce shows the first flattens them into doorways onto a continuation
of the room, with no depth, no repeated frames and no reflection of the
body standing there. A one-bounce that still looked like a mirror would
need the target pass to draw glass as a plain dark surface rather than
sampling anything, which is an engine change and a decision about how
this room looks.

And it buys nothing anybody needs. Both rooms are already inside the
frame at 8.5 and 9.4, where out of doors is about 16 and no mirror is
hung.

**The second bounce, which is still black.** Spec 0095 moved the black one
level deeper and did not get rid of it: the pane in front of you now holds
the corridor, and the panes inside that reflection are solid black. Measured
in the window on 2026-11-09, standing in the middle of the corridor square
on to the west wall, and at Jake's own pose off the `WHERE` log. What the two
mirrors should give is a recession that goes until the light runs out, and
what this gives is one bounce and then nothing.

Three things are ruled out, each by a build: the glass is drawn inside a
mirror's pass, because tinting every glass surface green turned those black
rectangles vivid green; the uv it samples with is inside the picture, because
drawing the uv as colour showed no fragment outside nought to one anywhere;
and both targets are filled every frame from the right cameras, because
logging each fill showed the east wall's drawn first from a camera six metres
east of its glass looking west, which is the reflection that can see it. So
the second target is being written and read, and what it holds where it
matters is black. What that target holds was then looked at, by hanging it in the nook as an
ordinary textured quad, where the east mirror's clip plane cuts it out and
the nook's own wall hides it from the west one, and by clearing every mirror
pass to red instead of black so that undrawn reads differently from dark. It
holds the corridor. Dark, small, in the middle of a frame that is otherwise
the clear colour, but drawn.

The control is what makes that worth anything: hung the same way from the
same spot, the west wall's target, which is the one that works, is the same
shape. The corridor in the middle and nothing around it. So a mostly empty
frame is what a mirror target looks like from this far back, and the
difference between the bounce that reads and the bounce that does not is
how brightly the corridor in it is lit.

**And it is dark because what it draws is lit from behind.** Changing the
engine's diffuse term from `max(dot(normal, to_light), 0.0)` to `abs(...)`
brings the corridor back in that target: walls, floor, the frames and their
lamps. The geometry is drawn and the lamps are in the scene; the clamp throws
away every surface in it, which leaves the ambient and nothing else. Engine
spec 0095 carries what that rules out.

Both cameras check out on paper besides. Projecting the corridor's own points
through the second one puts them at the middle of its picture, with depth
between 0.02 and 0.40, and its cull frustum holds the corridor and correctly
rejects the hotel behind it. Three things in the lighting are already ruled
out: the scene uniform is rebuilt per pass from that pass's own camera, so
spec 0051's shift is right for it; the lamps are the scene's and not the
screen's; and the corridor's lamps do not cast, so no shadow map is involved.

**`way` deriving itself from the bookcases.** It holds its own numbers and a
test says they agree with `CASE`'s leaves. `cellar::opening` takes its place
from the bookcases instead, which is the better shape and the one to move to
if either ever drifts.

**The figure anywhere else in the building.** It exists in reflections, which
is the only place anything needs it. Spec 0033's people are a separate thing
and stay so.
