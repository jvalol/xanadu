# 0201 An Olympic pool

**Status:** implemented
**Date:** 2026-12-08

## Goal

The pool is fifty metres by twenty five by two, the hot tub is eighteen
across, and the room is whatever those two and a deck add up to.

## Why there is anything to fix

Jake, on 2026-12-08: *can you make the pool and hottub olympic sized?*

Told what that costs, he picked the literal reading over two smaller ones:
fifty by twenty five by two, the room rebuilt round it, and a number picked
for the tub because no governing body sizes one.

The room was eighteen by twelve by 2.4 and the pool in it was eight by five
by 1.15. The pool grew thirty one fold in area. Nothing in this spec is a
judgment about whether that is a good idea; it is what the word means.

## Behavior

**The room is the sum of what stands in it.** The well, the tub, the pool
and a deck round all three: `SPAN` 84.0. Four of deck, the pool's width,
four more: `DEEP` 33.0. `POOL_AT` and `TUB_AT` place the two basins in
that, clear of the well, which takes the first six metres.

**Long across the cellar's wall, and the engine decided that.** Laid along
`DEEP` the fifty takes the room to x -95, fifty nine further west than the
building had ever gone. `Arcade::reachable` fills one box round the whole
building at a quarter metre step, and that box went from 32.4 million cells
to 45.4: the engine refused the fill, handed back nothing, and every
picture in the building changed because nothing was lit. Laid along `SPAN`
the room grows into z, where the space behind the wall already reaches 170.
The orientation is not taste.

**The way in is a stairwell, not a doorway, and that is what frees the
ceiling.** A doorway stands on the cellar's floor and carries a lintel 2.2
over it, so this room's ceiling could never be under -0.80 and its roof
slab never under -0.50, whatever `TALL` was and however far the floor was
dug: digging and raising cancel exactly. Spec 0129's pond is a basin cut
into the field with its bed at -0.24, and this room had grown to stand
under it, so -0.50 was not deep enough and no amount of digging would make
it so.

So the opening in the cellar's wall now gives onto a shaft rather than a
room. `DUG` is 4.6, `well` is the hole it takes out of the roof, and
`stairwell` is 20 treads of 0.23 by 0.30 standing on the floor, each its
own box rather than nested in the one above. The room's ceiling is at -3.6,
which is under the cellar's own floor slab, and its roof tops out at -3.3:
three metres clear of the pond's bed, and buried under ground that has
fallen 1.4 by the far corner. `TALL` went 2.4 to 4.0 in the same move,
because nothing pins it any more.

**The hall's own near wall is plain now.** It used to carry the way through
in three pieces round the opening, with a strip over the cellar's wall
where the cellar was lower. The cellar is higher than this room's ceiling,
so there is nothing to cut and nothing to top: one box, back to foot.

**The plan has four sheets.** `plan::floors` was the cellar, the ground and
the glass room, and a cut at the cellar's waist used to find the baths
because they shared a floor. It now passes four metres over this room's
ceiling and the baths went off the plan entirely. It is a storey of its own
because it is one, and `laid_out` counts the sheets rather than writing
three.

**The engine's fill cap went to fifty six million.** Measured off
`Room::fillable`: 209.0 by 18.7 by 196.6 at a quarter metre step is
50,186,144 cells against a cap of 40 million. Fourth time it has been
raised, fourth time by a few per cent, and `blitzkit/src/reach.rs` still
says what the real answer is.

**The clip films eighty seconds.** The route walks the length of the pool,
so it went from 113 metres of walking to 164, which is 60 seconds before
any turning where it was 46. `refresh-examples` and
`tour::tests::the_clip_s_tour_gets_all_the_way_round` move together. The
poster frame at 37 seconds was picked off a contact sheet of a clip two
thirds this long and has not been re-picked.

**You float in it, because two metres is over your head.** Spec 0008 kept
the pool shallower than an eye on purpose, so that you stood on its basin
and the camera stayed in the air. Competition depth ends that: walked on
the basin your eye is 0.45 under the surface. `spa::afloat` is a plane
across the basin at the depth a floating body's feet hang, in `solid` and
not in `built`, so it holds you and draws nothing. There is no avatar here,
so from the inside that is the whole of floating: the surface at your chin,
the tiles a long way down and visible through the water.

**A flight at each end.** One flight put the far corner four metres from
the steps when the pool was five across. At fifty it is twenty five metres
of swimming, and two flights halve that to a length of the short way.
`STEPS` is 7, because `POOL_DEEP / (STEPS + 1)` has to stay under
`walk::STEP`.

**The tub is eighteen across and no deeper than it was.** Nothing sizes a
hot tub, so the pool's own growth was applied: three became eighteen
because eight became fifty. Scaled with the footprint it would stand 3.3
above a floor with 2.4 of air over it, which is a tank you cannot see into
or climb out of.

**Jets are a size, not a share.** Four jets and a push of `TUB * 0.16` were
written for a tub three metres across. At eighteen each push was a disc
2.88 across and the tub ran at 0.378 off still, which is a sea. `JET_WIDE`
is what one push is, `JET_STEP` is how far the next one is, and how many
there are is however many fit: thirty six on a grid, with the surface back
to 0.120 off still.

**Foam is a raft, not a share of the tub.** `RAFT_WIDE` and `HEAP_WIDE` were
shares and are now metres. As shares, nine rafts covered the whole eighteen
metre surface, which is the carpet Jake asked to be rid of on 2026-12-08.
At this size what four thousand bubbles can honestly cover is a handful of
patches with open water between them, which is what a blown tub this big
looks like. The rafts are picked off the jet grid by the golden ratio: a
stride of seven over six rows is a stride of one each way, and the first
try laid all nine on one diagonal.

**Sconces and piers are a spacing, not a count.** Four sconces a wall on the
two walls that run along `DEEP`, and five piers a wall, were right for walls
of twelve and eighteen. On seventy nine they are a fitting every sixteen
metres, and the two long walls had none at all: the first picture was a dark
hall with four lamps at one end. `SCONCE_STEP` and `PIER_STEP` are metres,
and the sconces now walk all four walls.

**Nothing of the field is sown on the building's pad.** `field::open` made
the field a half plane, everything west of the garden's west face, which
held while the only rooms out there were a few metres across and close
enough in that the ground is still flat. The world is round: it falls 0.98
over seventy nine metres and 1.4 out to this room's far corner, while the
pad over it is flat, two centimetres under nought. A tree sown on the globe
out there was sown more than a metre under the lawn it was meant to stand
on. `field::bears` is that question and `field::open` is the other one:
whether a spot is field at all, which over the pad is yes, because what you
are standing on up there is grass.

What this leaves is thirty three by eighty four of lawn with nothing on it,
in front of the building and visible in three of the room pictures. It
reads as mown grounds and it is not what was there. The other answer is to
sow over the pad at the pad's own height rather than the globe's, which is
a change to `field::rooted` and is not in this spec.

**The pond was filled in before any of that was true.** `base::shelf` laid
one slab of turf, 0.3 thick, over everything of the pad west of the garden.
The pad grew to take in this room's footprint and the pond stands inside
it, so the slab was laid straight through the basin: the bed is at -0.24
and the slab runs -0.02 to -0.32. `pond::footprint` is the basin out to its
lip, and the shelf is cut into pieces round it.

**The sauna is in the corner by the cellar door**, which is also the one
corner of this room still within earshot of the garden above. The floor's
border was cleared of it on whichever end it stands; that read
`(back + INLAY_IN).max(box_.max.x + INLAY_IN)`, which does nothing for a
sauna at the front, and the run started half a metre outside the east wall
and ran backwards.

**The well is lit by its own sconces.** Jake, 2026-12-16, standing in the
cellar with the door open: a flat navy field where the way down should be.
Every face in the shaft measured 29,32,94, the treads and the floor
included, which is one ambient and no lamp. The only lit thing in the
picture was the hot tub's foam glowing up through the way out at the
bottom, and from the doorway that reads as a hole in the building with a
patch of sky in it.

This is `glass::stair_sconces`' fault in another stair: a flight that
borrows its light from the room it leaves is dark halfway down whatever is
done to either room. The cellar's lamps stop at its wall, this room's own
start at the far end of the shaft, and the six metres between them had
nothing. Three bowls down the well, staggered one wall then the other,
each over the tread under it. They come off `spa::sconces`, so the bracket,
the bowl and the lamp are one list and cannot drift apart.

The spacing is its own number rather than `SCONCE_STEP`. The room's is 5.5
across a flat floor; this is a flight that drops 4.6 in six, so each lamp
stands lower than the one above it as well as further along, and the two
would not stay equal if either room changed shape.

This does not touch how dark the room itself is, which is below and is
Jake's.

**Nothing of this room has a face in the cellar's floor.** Jake,
2026-12-16, standing at the open door: stippling across the threshold.
The cellar's slab runs south to the middle of the wall the two rooms
share, so that there is ground under the doorway, and this flight is cut
through the last 0.15 of it. The first tread's top and that slab's top
were equal to the bit over a strip 3.4 wide, both drawn, so which one a
pixel got was the depth buffer's coin flip: it striped at his size of
window and not at the 1200 by 948 a picture is taken at, and a close
look showed nothing at all.

The tread's top sits five millimetres under the cellar's floor now.
Under and not over, because what you cross on the way in is then a drop
of five millimetres rather than a face five millimetres tall, and a face
at the walking surface is what has stopped a body dead three times here.
What it costs is that the last 0.15 of the cellar's own slab is on show
under the door rather than sometimes being covered by the tread, which
is a stone sill and is what a threshold is.

**The well is a wall's thickness narrower than the door at the top of
it.** It was 3.4
against a door of 1.8, so the cellar's wall stood 0.8 over the flight at
each side and its jambs hung over the top tread. Walk up either of those
0.8 and the flight is a dead end: the step onto the tread below the
threshold wants a body's room where the jamb is, `over_a_step` finds the
carry refused and hands the climb back, and you are left three treads
down with nothing to tell you why. The middle 1.7 of the flight got out
and the outer 1.7 did not.

Jake, 2026-12-16, from a clip: *something makes it a struggle to get
back up*. His run came up the east side three times and slid back each
time, and his readout has him at x -20.90, a hand's width off that wall.

Narrowed rather than the door widened. 1.5 is a generous flight, a body
is 0.9, and the thing on the other side of this wall is a door with a
leaf and a sign over it: a way through as wide as the shaft was would be
a gate. The shaft, its walls, its roof's hole, its lid and its sconces
all read `well`, so one number moved them all.

And `DOOR - THICK` and not `DOOR`, which is where this went first. Flush,
the shaft's own wall and the jamb of the door stand in one plane with
both faces on show, and the pair came back as two brown spikes up the
blue: Jake, 2026-12-16, one word, *stippling*, with a picture of the
doorway from the cellar. A wall's thickness under puts the jamb's face
in the middle of the shaft's wall rather than in its surface, which is
this building's own answer to two surfaces that meet, and leaves a
reveal of half that at each side.

**The near wall is cut for the well.** It was one slab from back to
foot, and the flight comes down through its last 0.3, so its top ran
under the first tread for the whole 3.4 of the shaft: a floor at -3.6
buried inside a solid that reaches -3.005. Nothing can see it and
nothing can stand on it, and `walk` found it anyway. The ground is
looked for a step below your feet, and a body on the second tread has
its feet at -3.23: the tread above tops out at -3.005, which is over its
head and out of that window, and this wall's top at -3.6 is in it. A
body that slid a finger's width onto the top tread's lip was set down
0.37 inside it, with the way out 0.6 over its head and `over_a_step`
refusing anything past 0.42. Stuck for good, two treads from the cellar.

Jake, 2026-12-16, from a clip: *something makes it a struggle to get
back up*. His run reached the top tread three times and slid back each
time.

Two things hid it. The acceptance criterion read `door.y - 0.6`, which
is two and a half of this flight's treads, so a body stuck on the second
one passed it. And `walked` climbed with no budget, where the game
paces a stair by `walk::CLIMBS`: a body free to climb every frame takes
the step in the frame it is stopped, and never sits against a riser long
enough to fall into this. Both are fixed, and the helper is now the
game's arithmetic.

**A pose in the baths opens their door.** Everything through it is
reachable only by pressing enter on it, so a posed camera used to stand
at a shut door with nothing behind it to look at: both of the faults
above took a filmed run to see, and then a second one to check. That was
`--open-case` until 2026-12-21, which held the door open by being the
swing's target every frame and so beat the key in your hand. `Arcade::stand`
answers it now, from the room the pose lands in. See spec 0061.

## Acceptance criteria

- The pool is fifty by twenty five by two — `spa::tests::the_pool_is_olympic`
- You float rather than stand, and your eye stays over the water — `spa::tests::you_float_rather_than_stand_in_the_pool`
- From anywhere in it you can get out — `spa::tests::you_can_climb_out_of_the_pool`
- Every rise in a flight is one you can take — `spa::tests::the_steps_are_steps_you_can_take`
- The foam is never drowned by what the water does — `spa::tests::the_crust_rides_on_the_water`, which replaced `the_foam_floats_over_the_chop` under spec 0205.
- The foam heaps over a jet and lies flat away from one — `spa::tests::the_foam_heaps_where_the_air_comes_up`
- Nothing of the foam hangs over the side — `spa::tests::no_foam_hangs_over_the_tub`
- Every fitting is inside the room — `spa::tests::the_fittings_are_in_the_room`
- The sauna is in a corner — `spa::tests::the_sauna_is_in_a_corner`
- Nothing of the field stands over a room of the building — `field::tests::nothing_of_the_field_is_over_a_room`
- The fill still reaches the rooms that are open — `tests::the_fill_gets_to_the_rooms_that_are_open`
- This room's roof is under the cellar's floor — `spa::tests::the_hall_is_under_the_cellars_floor`
- Nothing of this room reaches the pond's bed — `spa::tests::nothing_of_this_room_reaches_the_ponds_bed`
- The well is a stair you can walk, both ways — `spa::tests::the_well_is_a_stair_you_can_walk`
- No step of the flight is out of reach of a lamp — `spa::tests::the_way_down_to_the_baths_is_lit`
- Nothing of this room has its top face in the cellar's floor — `spa::tests::nothing_of_this_room_is_laid_in_the_cellars_floor`
- You can walk back out of the well and onto the cellar's floor, from the middle and from either wall, paced as the game paces you — `spa::tests::the_well_is_a_stair_you_can_walk`
- The door is clear of the flight at both jambs, hanging over neither and sharing a plane with neither — `spa::tests::the_door_is_clear_of_the_well_at_both_jambs`
- Every lamp is inside the room or the well it lights — `spa::tests::every_lamp_is_in_the_room`
- Every room of the building is on a plan of it — `plan::tests::every_room_is_named_once_and_on_itself`
- The plan still fits the wall it hangs on — `plan::tests::it_fits_the_wall_it_is_on`
- The clip still fits the film `refresh-examples` takes — `tour::tests::the_clip_s_tour_gets_all_the_way_round`

## Out of scope

**Whether the room should be this dark.** The baths are photo-dark by
choice and the sconces have a reach of 1.5, which was a bright fitting with
a small pool under it in a room of eighteen by twelve. Spread over two and
a half thousand square metres with four metres of air over it, the same
rule reads as a flooded car park at night, and `media/rooms/baths.png` is
now a near-black picture. Lighting a hall this size is a different decision
and it is Jake's.

**Whether thirty three by eighty four of bare lawn in front of the building
is right.** See above. It is coherent and it is a change to the grounds
nobody asked for.

**The poster frame of the clip.** 37 seconds into a film that is now 80.

**Whether the garden should still hear the baths.** It barely does.
`noise::tests::the_garden_does_not_hear_the_baths_through_its_floor` wanted
more than half of eleven places in the garden to have a baths voice within
`CARRIES`; everything but the sauna went west with the pool, the sauna went
down with the floor, and the bar is down to more than one. The guard is
weaker than it was and the test says so.

**The frame cost of thirty six pushes and two hundred water cells.** The
pool's grid went from 81 by 51 nodes to 201 by 101 and the tub's from 33 by
33 to 151 by 151. Neither was measured against a live frame rate.
