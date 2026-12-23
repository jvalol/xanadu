# 0337 The cloud is drawn over its own base

**Status:** implemented
**Date:** 2026-12-23

## Goal

Under a shut sky, see the cloud rather than the paint behind it.

## What Jake asked for

2026-12-23, after the three frames below: *let's do the overcast thing, the
clouds are hidden.*

## What a cloud here is made of

Two meshes at one height. A painted sphere, which is one 2048 by 1024 image
of the noise field wrapped round the world and cut by the weather's cover,
and a few thousand billboard bodies standing on that sphere, which are spec
0165's lumps and are what give a cloud any volume at all.

Under a fair sky the cover leaves holes, you look up through them at bodies,
and the sphere is the pale wash between. Close the cover and the holes shut.

## What was wrong

The paint was drawn on top of its own lumps.

Three frames of the garden at the same second, overcast, at 45 degrees:
the paint alone, the lumps alone, and both. Where the first two disagreed,
the third matched the paint on 82.9% of the pixels. The lumps-only frame is
cauliflower cloud and the frame you actually got was smooth grey sweeps.

Two fixes were tried on where the two sit and both were wrong, because none
of it was about where they sat:

- Sagging a body down through the sheet as the cover closes. A body is 177
  metres across where its deck stands 55 metres up, so a sag of one radius
  puts it underground, and it throws away the flat bases that `PUFF_FOOT`
  exists for.
- Lifting the sheet instead, leaving every body where it was. At 530 metres
  of lift, with the paint unarguably behind every lump in the sky, the paint
  still won.

It was the draw order. Engine spec 0146 gives a see-through mesh a rung, and
`add_shell_mesh` puts everything it makes on the shell's rung. Both halves of
a cloud come from `add_shell_mesh`, so both sat on one rung, where the order
is the order the meshes were handed over, and `self.sky_decks` is built
seventeen lines after `self.puff_ball`. The sky was upside down because of
where two lines sit in one function.

The engine had the same fault once before, in the same words: the baths'
water painted over the foam a centimetre above it because the water's mesh
is made later in the same function.

## Behaviour

The engine has a rung between a shell and the top, `OVER_THE_SKY`, and the
lumps are on it. The paint stays where it was, under them, closing the gaps
they leave. Nothing moved: every body stands exactly where it stood, so the
flat bases spec 0165 asked for are untouched.

Measured again on the same frame: the lumps now win 96.5% of the pixels where
the two disagree, where they won 17.1%.

The long smooth arcs that overcast and storm read as were the paint, seen
where it should not have been visible at all.

## Criteria

- a shell on the new rung is drawn over another shell, whatever order the two were made in — `blitzkit`: `renderer::asked::a_shell_over_the_sky_is_drawn_over_another_shell`
- the sky's lumps are on a rung above the sheet they stand on — `tests::the_cloud_stands_over_its_own_sheet`
