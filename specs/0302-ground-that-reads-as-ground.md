# 0302 Ground that reads as ground

**Status:** implemented
**Date:** 2026-12-18

## Goal

Jake, 2026-12-18, flying over the field and then standing at Valhalla:
*this path looks like an unfinished thought. valhalla's ground should
read more naturally, not a flat bland color. grass, moss, vines on the
walls, whatever would be accurate for the setting.*

Two surfaces, one fault each, and the second one is not a path.

## Valhalla's ball was the only ground drawn as a colour

The field carries `field::turf`. The garden's lawn carries it. Every kind
of land out on the big globe carries its own grain through
`land::grain`. Valhalla's ball carried `aim::VALHALLA_GROUND` and
nothing else, so the yard was one olive sheet with a lamp pool on it, and
from the hall's door to the horizon there was not a mark in it.

`world::ball_mesh` already cuts that ball with `field::TILE`, the same
tile the big one uses, so the picture needed no new numbers: it lies up
there at the size it lies down here. What is written in
`aim::VALHALLA_GROUND` is now what the grass is lit by rather than what
the ground is, which is why it is greener than it was grey and a third of
`FIELD_GROUND`: a dry meadow in full sun against a hill at night.

**And the blades that stand off it**, which is what makes a field read as
a field from inside it. The near ground in the field is
`field::tuft_mesh` scattered by `field::cover`, and that scatter is the
field's own and does not reach a ball two and a half kilometres up. So
`valhalla::tufts` scatters the same mesh and the same pictures over the
yard at `TUFTS_A_METRE`, off the buildings' own footprints and off the
woodpile.

## The path in the meadow is the rock the arcade stands on

`base::around` runs the pad eight metres past the building on every side.
West and south that is the ground the garden stands on and it is already
turfed, per Jake's call of 2026-12-04. North and east the building is
nowhere near it, so what the courses left lying in the grass was a band
of ballast eight metres wide with a right angle in it and a square end at
each side: a path from nothing to nothing, which is what he saw from the
air and what this spec's first sentence is about.

The fix is his earlier call applied one course down. `base::steps` draws
the risers and `base::treads` draws the flats, as two meshes because a
draw carries one picture. Stone on the drop, where the rock reads as
rock; the field's turf on the tread, because the flat of a step is
ground.

## What the tests hold

- The ball's picture is cut to the same size everywhere, which is what
  lets one tile serve a sphere. —
  `world::tests::the_grass_is_cut_to_the_same_size_everywhere`
- Nothing stands in a building or in the woodpile. —
  `valhalla::tests::nothing_grows_through_a_floor`
- Every course has a tread drawn on it and a riser under it. —
  `base::tests::every_course_wears_grass_and_stone`
- And the pictures: `tests::the_steading_is_lived_in`,
  `tests::the_hall_up_the_bridge_still_casts_its_own_fire` and
  `tests::the_horizon_is_drawn`, all three re-blessed.

## What is left

The vines. Jake asked for them on the walls and there are none: the
garden's `moss` and `mossed` are the piece to reuse, laid up a stave wall
rather than up plaster. It is a separate change and this one does not
pretend to it.

## The rectangle the rock skirts, filled in, 2026-12-18

Jake, looking at the steps again from inside the field: *there should be
some reason for these steps, maybe some kind of ancient ruins or a
castle could fit.* Then, told what the rock actually encircles: *fill
the rectangle.*

What it encircles is a bounding box. `base::around` is
`plan::footprint`, which is the union of the building's lids and the
cuts through two of its storeys, taken as one rectangle: the baths carry
its north edge to z 83.3 while standing at x -50 to -17, and the nook's
lid carries its east edge to x 8.4 while standing at z -19 to -13. The
quarter between those two had nothing in it at all. The rock ran its
bank round the lot, so at the north-east it stood about a metre proud of
the ground on its inner side: a flight of steps up from the field, and a
drop on the other side. A body walked north inside it fell to -1.08 and
was stopped dead by the inner face of the innermost course.

The shelf was the floor for exactly this, and it was clamped to
`field::starts`. Unclamped, it is the pad with holes cut in it, and the
holes are everything that owns its own ground: the rooms by their lids,
the garden, the pond, the way down to the cellar, and the space beyond
the door.

**The way down, because a stair is a hole and not a floor.** The first
fill laid the slab over the stairwell between `cellar::stair_foot` and
the nook's back wall, and the planner lost every route from the hall to
the cellar and to the baths. `tests::the_clip_walks_the_whole_route` is
what said so.

**The space beyond the door, because it is a region and follows the
curve.** A flat slab over its western end stands a foot above its own
ground. What the pad's rectangle covers of that room is its business:
852 of the pad's 6421 square metres, and the one piece of the rectangle
this does not fill.

The terrace is 4349 square metres now against 3030 before, and the piece
that answers the picture is the 971 north of the garden. A body dropped
anywhere on it lands at -0.02, walks out over the rim and thirty metres
into the field, and walks back up.

## Ten slabs on edge, 2026-12-18

Jake, standing at the west end of the north skirt, where the courses are
cut off at the bridge's clearance and nothing is outside them: *the steps
read very awkwardly.* The picture is three stone panels a metre tall
standing in the meadow with grass on both sides of each.

What they are is the risers, drawn from each course's top down to the
ground under that course rather than down to the course outside it. The
paragraph on `steps` has said since spec 0136 that a riser is "its own
share of the fall" and that drawing it to the foot of the box hung ten
concentric walls across the grass. The line under that paragraph was
`piece.min.y + DEEP`, which is the ground. So the innermost course, whose
top is the pad plane, carried a face the whole 1.28 metres down.

It took that camera to show it because every one of those faces is buried
in the course outside it from any angle with the stair in front of you.
Cut the stair off, stand at the cut, and they are ten slabs on edge.

A riser is now its top less one step, which is the fall at its own
distance over `COURSES`, less `LAP` so it laps the course outside rather
than leaving a hairline of meadow between them, and never below the
ground it stands in, which is what keeps the outermost one reaching the
field. The tallest drawn is 0.20 against 1.28, and
`base::tests::no_riser_stands_taller_than_its_step` measures the drawn
triangles rather than the boxes, because the boxes were never wrong.

## Grass on the lawn over the baths, 2026-12-18

Jake, in the same picture: *the grass abruptly changes pattern.*

The pattern is the same picture either side of the line. What changes is
that one side has things growing out of it. `field::cover` sows tufts,
flowers and leaf fall wherever `bears` says the field is, and `bears`
asks `roofed`, which keeps the field off the thirty three by eighty four
metres over the bath house. That rule is right for what it was written
for: a plant is placed on the globe, and over that room the globe is more
than a metre under the lawn, so what grew there grew buried.

The answer is the height, not the keep-out. `field::padded` says whether
a spot is on that lawn and hands back `base::top`, and a plant with one
stands flat on the pad with no tilt, because the pad does not follow the
curve and nothing standing on it should either. `base::top` is the shelf's
own height, named once now that two places ask it.

Still bare: the quarter the terrace filled this morning, which is east of
`field::starts` and so outside the half plane the field sows at all. That
is the ground the ruins go on, and it can have its cover when it knows
what it is.

## Falling off the world at the pad's north rim, 2026-12-18

Jake, with a clip: *somehow fell off the world.*

The clip replays offscreen with `--play <file> --where --picture-for 78`,
which is how this was read rather than guessed. He pressed `g` at 68.8
seconds, which cycles god to walk, landed on the field north of the rock,
walked south over the pad's edge at x -39, and from 73.0 seconds fell at
terminal speed. The last line of the log has him at -39.8 and gaining.

There is no rock at x -39. `courses` takes a line the west face may not
pass and `pieces` handed it Bifröst's foot, which was right when the pad's
west edge stood at -35.45, a metre and a half from that foot. Spec 0201
took the baths to thirty three metres wide and the pad's west edge out to
-50.45. The line stayed where the bridge is, and what it cut was every
course west of the foot on three sides: a hundred and nine metres of
skirt, for a foot six metres wide.

What that leaves is a floor at the pad's rim with no rock under it, which
is a lip you walk under. The field is not offered to a body with the
building over its head, so under the lip there is nothing.

It is a box round the foot now, as wide as the deck with half a metre
clear at each side. Everything else has its stair back, and the pad's west
face is a flight rather than a bluff, which is the other half of what the
old line was doing.

`base::tests::nowhere_round_the_rim_drops_a_body_through_the_world` walks
a body in from outside at twenty places round the rim. With the line back
in, two of them end on the bath house's roof slab at -3.3, which is under
the pad by three metres; with the box, every one of them ends on the
floor.
