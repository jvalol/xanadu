# 0247 — The stove sends up a column

**Status:** implemented
**Date:** 2026-12-10

## Goal

Make the sauna's stove visibly the thing the steam comes off.

## Why there is anything to fix

Spec 0241 rewrote this steam and set the stove's numbers by arithmetic: 34
puffs, 30 cm across, a twentieth thick apiece. Nobody put a camera on them.
Spec 0244 then put 210 puffs of fug in the same air at 0.068 each.

So the plume was a fifth of the room's steam by count and thinner per puff
than the air it stood in, which is a wisp inside a cloud. A camera a metre
and a half from the stones showed nothing over them at all.

## Behavior

72 puffs at 0.45, which is six and a half times the fug round them, over a
footprint of the stove's own width rather than twice it. Twice it put the
base of the plume wider than the thing it was rising from, and what says a
stove is hot is a column, which is only a column if it is tighter than the
room.

`rises` is 1.10. A puff starts `PUFF_FROM` over the stones and is up to 21 cm
tall at the top of its climb, and the stones sit 1.51 under the ceiling. The
first build had 1.25 and stood two of the 72 through the roof, which is what
thickening a plume makes visible: at a twentieth nobody would ever have seen
them.

## Acceptance criteria

- the plume reads against the fug it stands in, and stays under the roof — `spa::tests::the_stoves_plume_reads_against_the_fug`

## Out of scope

- The tub's steam, whose numbers spec 0241 set against a camera and which
  has not changed.
- Löyly. A plume that thickens when somebody throws water on the stones is
  a thing to do, not a thing to fix, and nothing in the room asks for it
  yet.
