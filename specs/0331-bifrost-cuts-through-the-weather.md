# 0331 Bifröst cuts through the weather

**Status:** implemented
**Date:** 2026-12-20

## Goal

Stop the head of the bridge going grey, and have one answer for where
the sky's weather reaches you instead of two.

## What Jake asked for

2026-12-20, standing at the head at three spans: *I know there's
atmospheric reasons the way it is now but it needs to be resolved,
either changing the height of the platforms or the atmosphere itself but
this is incredibly grey and muddy.*

And, looking at the fix: *maybe the entire bridge and all platforms
simply have that magic power of cutting through the fog, clouds, all of
it. but elegantly somehow? similar to valhalla itself.*

## What it actually was

None of the three things anybody would reach for. Measured, in this
order, each by rendering his own frame with one thing taken out:

- **Spec 0140's haze**, the air between the eye and every surface, is
  0.000167 a metre at 976 metres up. Over ten metres that is two parts
  in a thousand. Taking the call out moved no pixel.
- **The air shell**, spec 0137's one surface at the top of the air.
  Taking it out moved no pixel.
- **The cloud sheet and its lumps.** Taking either out moved no pixel.

What did it was **spec 0182's `sky::in_the_cloud`**: a flat quad of
cloud colour laid over the whole frame when the eye stands inside a
deck. Measured off the frame, it was mixing 40 per cent of a near-white
over everything, which is why a block of warm brown stone and a dark
grey panel beside it came out the same pale blue-grey.

He was inside a cloud. The cirrus deck reaches 901.6 to 1098.4 metres
and the landing at three spans stands at 976.3.

## Why the height is not the fix

It is two of the six landings and not one. Their heights are 33.5,
297.0, 976.3, 1945.4, 2584.5 and 2600.0; the decks stand at 300, 550
and 1000 and are about 190 metres thick. The landing at two spans is at
297.0 against a stratus deck centred on 300.0, which is dead in the
middle of it, and the one he was standing on is the other.

The three decks come to 590 metres of a climb 2,600 long, so about a
quarter of it is inside one. Moving a height moves the fault to another
span count.

And spec 0324 already draws the deck, its soffit and its kerbs over the
cloud. Standing in the fog of a sheet that is painted behind you is the
two halves of one thing disagreeing. That spec's own line is *Bifröst
standing clear of the weather is also the right story for it.*

## Behavior

`Xanadu::out_in_the_weather` is the one question both halves of the
weather ask: `in_the_open`, which is `room::solid`, and Valhalla's hall
on top of it, which `room::solid` cannot see.

It was two questions before. The haze asked those; the cloud wash asked
`sees_outdoors`, which is true in any room with a window, so a frame
could carry a cloud's fog and none of that cloud's haze. A window is not
weather: taking `sees_outdoors` put the outside air inside the building
by a mean of 8.9 levels a pixel in the baths, 4.8 in the hall and 5.7 in
valhalla's.

`Xanadu::a_cloud_can_close_over_you` is that, and not on Bifröst. Jake:
*maybe the entire bridge and all platforms simply have that magic power
of cutting through the fog, clouds, all of it.*

**And it is not a roof.** The first build of this named the shared
question `under_a_roof` and hung the bridge off that list. Jake: *not
sure i agree with conceptual roofs being involved. there are none on the
bridge, or the platforms, nor should there be.* He is right, and the
word is already taken: a roof is a thing the arcade has and `roof.rs`
draws. Being out in the weather is the question, walls and rafters are
one way to be out of it, and Bifröst is not that way. It is in the open
the whole climb and stands clear of the weather anyway.

**And the haze does not ask about the bridge.** Bifröst is above the
weather, not outside the air. The first build had one question for both
halves, which is tidier to say and wrong: it took the haze off the field
at the foot of the arc, where you are standing on the grass it comes out
of, and moved 5.9 per cent of the field reference's pixels. The haze up
at the head is 0.000167 a metre, two parts in a thousand over ten
metres, and it is what makes a view from up there read as high.

What this costs is walking up into a cloud, which the climb never had:
the sheet was already drawn under the road.

## Acceptance criteria

- a landing really does stand inside a deck at some length, so the rule
  is load-bearing and goes the day it is not —
  `bridge::tests::a_landing_stands_in_a_cloud_deck`, which finds two of
  the six
- and the bridge keeps the weather off where a body stands on it, and
  off nothing else —
  `bridge::tests::the_bridge_stands_clear_of_the_weather`

### Verified by hand

- `./stand --spans 3` at the head: the stone is warm brown, the rail
  gold and the rainbow saturated, where every one of them was the same
  pale blue-grey. Measured on the block's face: `#403238` against
  `#a5a6ae`.
