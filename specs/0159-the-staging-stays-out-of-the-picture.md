# 0159 The staging stays out of the picture

**Status:** implemented
**Date:** 2026-12-03

## Goal

A clip made for the site and for YouTube does not carry this machine's temp
paths across the top of it.

## Why there is anything to fix

Spec 0151 put the plate up when the arcade opens, on the argument that *a
screenshot that has to be asked for is a screenshot that arrives without its
numbers*, and the plate's second line is `asked_for`: the command this run was
typed as. For a run Jake makes that is his own words coming back, which is why
the line is nobody's copy.

For a filmed run it is the staging. `./refresh-examples` plays a recording and
tells the engine to write every frame out, so what the plate printed on the
clip was:

    0.0   --film=clip --done --play /var/folders/7k/h0j5mv5n7x9b242jwkcrbnwr0000gn/T/tmp.S2wNSwAl7B/xanadu.play --film-to /var/folders/7k/...

That is in `media/xanadu.png` and in all 1,802 frames of `media/xanadu.mp4` as
regenerated on 2026-12-03, and the next step for both was the site and a public
upload.

**It was latent for a day because the media was stale.** Spec 0151 landed
2026-12-02 in `847a51c`. The clip had last been rendered 2026-11-30, so nothing
re-rendered it until the refresh that found this.

**And the orbit already knew.** `466895e`, the commit that first filmed the
orbit ride, ends its row of the staging table with `-- n`, which is the
keypress that puts the plate down. So the table held two rows that run this
binary, each meant to remember the same keypress, and one of them did. The
clip's row was written before spec 0151 and nobody went back to it.

That is the fault Jake's own note names: two places saying one thing come
apart. The keypress is not the rule, it is a row remembering the rule.

## Behavior

**`for_the_public` is whether the engine is writing this run's frames out**,
and the plate starts down when it is.

**The engine is asked rather than the command line**, through
`blitzkit::writing_frames`, which the engine's spec 0130 added for this. The
first build read `--film-to` here, and the arcade's own test for whether its
help lists every option it reads is what refused it: a game that reads a flag
has to document it, and a game has no business documenting the engine's. Which
flag writes a frame out is the engine's question and it already answered it.

That also widened the rule to `--picture-to`, which is how
`./refresh-screenshots` stages the twelve-panel grid of the rooms. A rule
covering film alone would have left every staged still carrying the plate.

**A separate question from `filming`, which only looks the same.** `filming`
asks whether this is xanadu's own staged clip and decides the day and the hour
for it. The orbit is filmed out and is not that clip: it carries its own
`--day 40`, which `filming`'s answer would override. The two are written once
each because a change to either would otherwise move the other.

**And the staging table stops working around it.** The orbit's row loses its
`-- n`. Neither row now says anything about the plate.

The plate is still up for every run Jake makes, which is the whole of what spec
0151 asked for: nothing is being written out, so nothing changes.

## Acceptance criteria

- The plate is up when the arcade opens and `N` turns it off and on
  again. — `tests::n_shows_where_you_are_until_it_is_asked_again`

**No test of its own, and the reason.** The flag is read through
`blitzkit::one_argument`, which reads the real command line; a test that hands
`blitzkit::one_of` a list it wrote itself asserts the flag's own spelling and
nothing else. What holds this is looking at the frames.

**The orbit reproduces, and the keypress was what stopped it.** Two renders
under the rule, same binary and the tree held still, came back 302 frames of
302 matching. Two under the keypress came back 302 of 302 differing, worst
3.13 per cent of a frame's pixels, which is about what two lines of text cover,
and the poster of one of those two carried the plate. Whether the plate was up
on a given frame was a race, so the clip was a different clip every time it was
made.

**Written here the other way round first, and wrongly**: that the orbit does
not reproduce and joins the two spec 0084 names. Three renders had gone by and
`d56f633` had landed in the middle of them, so 0.13121, 0.19113 and 0.09210
each span a change to the clouds and measure nothing about this. Only a pair
with the tree held still says anything, and the pair that says it says the
opposite. The number that mattered all along was the 3.13 per cent, which is
one plate's worth and was sitting there being read as noise.

### Verified by hand

- **The keypress was a race and not a fix.** Rendered with `-- n` back in the
  row, the poster at second 5 carried the plate and the temp path in full.
  Rendered under the rule, twice, neither did, because the plate is down
  before the first frame rather than one keypress into the run. What is on the
  site was made with the keypress and is clean in its poster and its first
  frame, which is a toss it happened to win.
- **Both clips open on the help text and nothing under it**, checked on the
  first frame of `media/xanadu.mp4` and of `media/orbit.mp4`, which is what
  `media/xanadu.png` looked like before spec 0151.

## Out of scope

**Whether the help text belongs in a clip either.** Every example's clip has
carried it since there were clips, and it says what to press, which is the one
thing a reader of the examples page might want. The plate's debug lines are
the only part that was never for them.
