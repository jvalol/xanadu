# 0411 The street crosses the rock rather than under it

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, standing at the east end of the village street: *the cobblestone here
on the steps is odd.* Slabs of grass lie on the setts with hard straight
edges, cutting whole stones in half, and further off they cover the street
almost entirely and leave it as a few diagonal strips.

## Behavior

The grass is the rock's. Spec 0136 carries the building down to the ground
on ten courses reaching `base::OUT` past the pad all round, each course a
tread of turf and a riser of stone, and the west skirt of that runs from
x -58.45 to the pad's edge at -50.45. The village's street is 72 metres of
track from -110.85 to -38.85: its east end crosses the whole of that skirt
and carries on eleven metres over the pad. Both are ground, both are level
to within a few centimetres, and which one a pixel gets is whichever the
depth buffer happened to keep.

So no course of rock stands where the street is. That is the rule
`clear_of_the_bridge` already writes for Bifröst's foot, asked a second
time: `pieces` subtracts the track from every course, and the tread, the
riser and what stops you all come out of the one account, so none of the
three can be cut differently from the others.

**The street brings its own ground, which is why this leaves no hole.**
That note is the one thing that makes a cut safe here: take the rock away
under a rim and you get a lip to walk under, which is how Jake fell off
the world on 2026-12-18. The track is in `village::footings`, so it
already has a footing of its own down to the ground beneath it, and it is
in the village's solid list. What the cut removes is a second surface over
a surface that was there first.

**The track and not the kerbs.** A kerb stands 0.11 proud of the street at
each side and is the thing that gives the course of stone a thickness you
can see. Rock drawn under a kerb is rock under a solid, which is hidden;
rock drawn over the paving is the fault. So the cut is the paved surface
exactly, and the kerbs keep the skirt under them.

## Acceptance criteria

- No piece of the rock stands where the street is paved. —
  `base::tests::no_course_of_rock_stands_in_the_street`
- The street still has ground under it where the rock was taken away. —
  `base::tests::the_street_keeps_its_own_footing_where_the_rock_is_cut`
- The skirt is still whole either side of the street, so the cut is the
  street's width and not a gap in the rock. —
  `base::tests::the_rock_closes_again_beside_the_street`

### Verified by hand

- The setts at the east end of the street are whole, with no grass lying
  over them. Run:
  `xanadu --day 40 --pose "-55.84 -0.51 -32.75 1.04 102.3 -4.1 230"`

## Out of scope

The street running eleven metres over the building's own pad, which is
where the grit path from the garden meets it and is a question about where
the village stands rather than about what is drawn on the ground.

Whatever is stippling the timber walls of the cabins, which is a depth
fight of its own and is not this one: it moves when the camera moves five
centimetres and it is on a wall, not on the ground.
