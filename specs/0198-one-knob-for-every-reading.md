# 0198 One knob for every reading

**Status:** implemented
**Date:** 2026-12-07

## Goal

Every readout in the window follows the size the corner is set to, and a
run can start at a size rather than being pressed up to one. Jake, with a
picture of the arcade on a 3,456 pixel panel: *the font in the upper left,
and the other display(s) like it is too small. it should be at least
adjustable*.

## Behaviour

`aim::at_says(size, says)` is the whole of it: a size in the corner's own
terms, scaled by whatever the corner is set to. The name under the sight,
the line under the name, the frame readout and the frame readout's own line
step are each drawn through it, so `+` and `-` now move all five readings
where they moved one.

**One knob and not five.** The sizes are a hierarchy somebody chose, 22
over 19 over 18 over 15, and the thing worth keeping is the hierarchy
rather than the numbers, so each is carried as the share of the corner's
own size it always was. At the shipped eighteen nothing moves: `at_says`
is the identity there and every reading is the number it was written as.

**The line step as well as the size.** `COST_STEP` is 21 against a size of
15, and a line spacing that does not follow its size is lines over one
another at the top of the range. This is spec 0109's finding about
`SAYS_LEADING` in the second place it was true.

**The sight is not one of them.** It is a cross on the middle of the window
rather than something to read, and `sight_at` puts the window's middle
inside it.

**`--text <9 to 36>` says where a run starts.** The range is the one `+`
and `-` already stop at. A number outside it is clamped rather than
refused, since that is somebody asking for the biggest or the smallest; a
word that is not a number is the size it ships at, because a typo in a flag
about how big the text is should not be a run with no arcade in it.

### What this does not fix

**The engine sizes text in physical pixels and has no idea of the
display's scale.** There is no `scale_factor` anywhere in blitzkit.
Jake's panel is 3,456 by 2,234 and the window was 3,456 by 2,168, so the
shipped eighteen is 0.83 per cent of the window's height where on a
one-to-one screen at the same window it would be twice that. Every game
on this engine is drawing its overlay at half the size it was designed at
on a Retina display, and the knob here is a way round that rather than an
answer to it. Spec 0139 is what makes the real answer cheaper than it
looks: no reference picture holds any text at all, so moving every size
would move no blessed frame. It would still be every game's overlay in
one go, which is Jake's call and not a thing to slip into a flag.

## Acceptance criteria

- Each of the four readings stays the share of the corner it shipped at,
  at both ends of the range and in the middle. —
  `tests::every_readout_follows_the_size_the_corner_is_set_to`
- `--text` lands inside the range, is clamped outside it, and is ignored
  when it is not a number. —
  `tests::the_text_flag_lands_inside_the_range_or_is_ignored`
- The keys themselves are spec 0109's and still hold. —
  `tests::the_corner_grows_and_shrinks_and_stops`

### Verified by hand

- `./stand -10.85 0.00 15.15 1.55 10.1 24.8 7.0 --walking --text 32` reads
  from across the room.

## Out of scope

**Nothing is remembered between runs.** There is no settings file in this
game and this is not the thing to start one with. `--text` is how a run
says it, the same as every other preference here.

**The plate's padding does not follow.** Fourteen pixels of shade round a
block of text reads at nine and at thirty six, and a pad that moved would
be a second account of a size.
