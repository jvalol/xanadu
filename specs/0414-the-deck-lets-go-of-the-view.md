# 0414 The deck lets go of the view

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, 2026-12-31, off his own ride: *i can't rotate the camera up while
in transition.*

The clip has nine presses of the up arrow over nine seconds of being
carried, two of them held for most of a second. His pitch went from 11.1
to 18.4 degrees in all, and most of that is the deck's own line rising
under him.

## Behavior

Spec 0300 holds the view inside `DECK_IN_VIEW` of the deck's line while
the bridge is carrying you, so the road you are on stays in the picture.
It eases rather than clamps, at `DECK_PULLS` a second, which is a third
of what is left every frame. An arrow adds faster than that for the first
few frames and then loses: the view settles a few degrees past the
window's edge and stops. The keys were not being ignored, they were being
cancelled at about the rate they arrived.

**Widening the window does not fix this and cannot.** Fourteen degrees is
what it is because the frame holds thirty and the view overshoots, and
the measurement behind that number says twenty is already too much. Any
width that felt like free movement would be far past it.

So the hold lets go of a view you have your hand on. Tilting the view, by
the arrows or the mouse, sets the hold's strength to nothing; over
`DECK_LETS_GO` after you stop, the strength walks back up from nothing to
whole. Spec 0300 already claimed this of itself, in those words: *the
window is wide enough that the arrows and the mouse never feel it.* That
was not true, and it is not a thing a width can make true.

**And the coming back is ramped rather than switched on.** The hold's own
easing is fast, so full strength the instant a key lifts swings the view
forty-odd degrees in that one frame. The ramp and the easing together put
the deck back in the picture in about a second with no corner in it.

Left alone, nothing about spec 0300 changes: the hold is at full strength
within `DECK_LETS_GO` of your hand coming off, and the deck's line stays
inside the frame the whole ride.

## Acceptance criteria

- The up arrow takes the view well clear of the window while it is held.
  — `tests::the_deck_lets_go_while_you_are_looking_up`
- And the deck takes it back once the key lifts. —
  `tests::the_deck_takes_the_view_back_once_you_stop`
- Without a jolt in the frame it lifts. —
  `tests::the_deck_takes_the_view_back_without_a_jolt`
- A ride with no hand on the view keeps the deck in the frame, both
  ways, exactly as before. —
  `tests::riding_the_deck_keeps_it_in_the_frame`

### Verified by hand

- Riding with the arrow held reads as looking about rather than as
  fighting the game.

## Out of scope

The window itself. `DECK_IN_VIEW` and `DECK_PULLS` are unchanged: this is
about when the hold applies, not how tight it is.

Turning. The hold only ever touched the pitch, and a turn was never held.
