# 0253 — The room does not answer its fill

**Status:** implemented
**Date:** 2026-12-10

## Goal

Put `spa::DIM` back to 0.11, and write down what was learned chasing the
violet, so the next person does not chase it again.

## Why there is anything to fix

Jake, after 0252: too blue, went into violet territory.

0252 had taken `DIM` from 0.11 to 0.30 on the reasoning that the room had
no light of its own. That reasoning was never checked against a render,
and it is wrong.

## What was measured

The dado and the piers read as violet. Held against what they are made of,
that should not happen: `SPA_DADO` is a teal and `SPA_PIER` a warm grey,
and neither can come out violet under a blue-ish fill.

- Switch the baths' ambient off outright and the room goes black, so the
  fill is the only light reaching these surfaces.
- Multiply that same fill's red by three, which takes it to very nearly
  neutral, and the tiled band above the dado goes khaki while the dado and
  the piers do not shift. One light, two surfaces, one of them deaf to it.
- Run the fill at 0.11, at 0.30 and at 0.60 and the frame comes out the
  same to look at each time.

So the room is lit by its fill and almost does not answer its strength or
its hue. **This is not understood** and is the thing to pick up next.
`sky::shadowed_share` clamps to 1.0 for every value of `DIM` in that range,
which is a lead and not an answer.

## That last paragraph is wrong, and 0255 says why

Every measurement above was taken from one camera, looking down the length
of the room at its far end, and sampled by counting the commonest colour in
a band of rows. Down there every surface is near black and quantises to the
fill's own hue whatever it is made of, so the samples moved by one or two
steps of eight and read as not moving at all.

From where Jake actually stands, with a wall three metres away, the room
answers its fill plainly: at a `DIM` of 1.0 the floor, the piers, the ribs
and the dado all light up, and all of them are blue. The violet was that
same blue, two steps off black.

The lesson is the one the walking skill already gives and this ignored:
**drive it to where he is standing, and look at the picture.** A counted
colour in the dark says nothing, and four renders of it said nothing four
times.

What did change between 0252 and Jake seeing violet is the band above the
dado: it is tiled now and it is lighter, so the violet underneath it reads
where before it sat against a wall of the same darkness. The colour was
always there.

## Behavior

`DIM` goes back to 0.11. The tiling, `STONE_SHINE`, `STONE_GLOSS` and
`LAMP_LIT` from 0252 all stay: they are what Jake asked for and the fill
was not.

## Acceptance criteria

- the baths are drawn as their reference picture — `tests::the_baths_are_drawn`

## Out of scope

- Why the room does not answer its fill, which was not a finding at all.
  Taken up and answered in 0255.
- The dado's and the piers' own colours, which are Jake's call and are
  the likeliest lever once the above is understood.
