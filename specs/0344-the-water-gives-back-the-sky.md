# 0344 The water gives back the sky

**Status:** implemented
**Date:** 2026-12-23

## Goal

Elysium's crossing reads as water from the bank and from the air.

## Behavior

Spec 0133 wrote down three things that were wrong with this place seen
from above: the ground was a flat mauve plain, the crop stopped at the
composed middle, and the water was a teal rectangle. Spec 0343 answered
the first two. This is the water.

What was wrong with it was that nothing was in it. Spec 0075's water
shader works out the angle you meet the surface at and then hands back a
guess at what is above it: the ambient fill, a share of the sun and a
highlight, which the shader's own comments call a stand-in. Under a roof
that is close enough. Under an open sky it is milk, and 150 metres by 35
of milk is a slab.

Engine spec 0159 is the other half of this. A mirror hangs in the
water's plane, the water is drawn as a pane of that mirror's picture,
and how much of the picture survives is the angle you look at it:
nothing worth seeing looking straight down, nearly all of it looking
along. The ripples in the surface move where the picture is read, so the
reflection breaks up rather than lying there like chrome.

- **One picture, not the pond's two.** A chain of two is for a mirror
  that can see a mirror. Nothing here faces this water but the sky and
  the far bank.
- **1280 by 720**, where the pond's is 960 by 540. This one fills the
  frame on the way in, where the pond is a smudge at the edge of a field.
- **The mirror's plane is the ball's.** [`elysium::mirror_plane`] takes
  the water's own surface point and the world's up there. Elysium is on
  a globe, per spec 0195, and the plane the pond uses is the flat
  world's.
- **It is asked for when it is worth a pass**, which is within 300
  metres and in frame: [`elysium::gives_back`], the same two questions
  spec 0129 asks for the field's pond. A pass costs about three
  milliseconds of this frame's seventeen.
- The water's colour, how much a metre of it stops, and the sun's own
  glitter on it are all unchanged.

What this buys, in the three views spec 0133 named: the colonnade, the
pavilion and the clouds stand in the water from the stair you arrive on;
wading, the columns run out across it beside you; from 45 metres up the
rectangle is broken cloud over a green body of water rather than a
painted panel.

## Acceptance criteria

- The mirror hangs in the water and faces out of it. — `elysium::tests::the_crossing_s_mirror_lies_in_the_water_facing_up`
- And is only asked for when it is in front of you and near enough. — `elysium::tests::the_crossing_gives_back_only_what_is_looked_at`
- What it looks like. — `tests::elysium_is_drawn_from_the_stair`, `tests::the_colonnade_is_drawn_from_the_water`, `tests::elysium_is_drawn_from_above`, `tests::the_crop_is_drawn_from_inside_it`

## And then the ripples

Jake, the same day: *do the fine ripples*. Engine spec 0160 is the
answer, and it is not the bump map this section first said it would be.
The engine was already painting six ripples on every body of water, a
tenth of a metre to a metre long, and summing them at the nodes: on this
water, whose nodes are 2.3 metres apart, every one of them fell through
the grid. Summed per pixel instead they are there at any distance and on
any grid, and each fades out as it passes what a pixel can hold, so the
crossing is chop at your feet and a mirror at its far end.

Nothing in this game changed but the four calls that hand the engine a
water mesh, which now hand it the body as well.

## Out of scope

**Looking straight down into it.** You see the water's own colour and
almost nothing of the bed, which is what it did before this and is about
what is under the surface rather than what is over it.

**Clouds the sky paints rather than draws.** The mirror shows the scene,
so a cloud drawn as a body is reflected and anything painted on the
dome is not.
