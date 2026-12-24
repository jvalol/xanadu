# 0343 The field reads from the air

**Status:** implemented
**Date:** 2026-12-23

## Goal

Elysium from 45 metres up is a place and not a diorama: ground with
something in it, and a far country with something standing in it.

## Behavior

Spec 0133 wrote down what the fourth of its pictures says and left it:
*from up there this place is a flat mauve plain with a teal rectangle on
it*. Three things make that frame, and two of them are fixed here.

**The ball wears the field's own picture.** It wore the shore's sand,
tiled every four metres and tinted with `aim::ELYSIUM_FIELD`, which is a
beach's picture doing a field's job. `elysium::field_face` is its own:
stubble at the pixel for the ground you stand on and patches of crop and
bare earth at two to twenty-four metres for the ground you look across,
mixed as two grounds rather than one dimmed, since a patch of crop and a
patch of earth beside it are not the same colour darker. Laid at
`FIELD_TILE`, 48 metres at 2048 pixels, which is 43 pixels to the metre
against the sand's 32.

**Contrast and not scale is what was missing.** The sand carries a drift
of two sines worth 1.4% of its own brightness. Laying that same drift
over 40 metres instead of 4 moved no pixel anybody could point at, and
the air takes a quarter of what is left out of ground 300 metres off per
`sky::HAZES_BY`. The patches run a fifth either side, which comes to 0.19
across six metres of ground.

**The ground's picture is laid in the world's own map.** `ball_mesh` runs
`u` round each ring and `v` pole to pole, so anything in a picture bigger
than its tile draws as an arm of a spiral centred where you are standing,
this world's places being at its poles. At four metres of grass nobody
can see it; at sixteen metres of field patches it is a whirlpool the size
of the valley. `world::mapped_ground_mesh` reads `world::onto` backwards
instead, which is the azimuthal equidistant map everything in this world
is placed by: a metre of picture is a metre of ground, the patch at `x, z`
is under the stand of wheat at `x, z`, and the stretch is 2% five hundred
metres out.

**And the far country has trees in it.** Ground that is not the same
colour twice fixes the plain and leaves the diorama, because what says
how big a place is is a thing of a known size standing in it, and past
the colonnade there was nothing at all. `elysium::groves` plants
cypresses — the tree this place already has — on a lattice 85 metres
across out to 640, three fifths of the places taken, two to nine trees
apiece spread over 13 metres, grown round the eye out of the lattice's
own numbers and kept nowhere, like the crop. Nothing grows within 95
metres of this place's middle, which is composed, nor anywhere `bare`
refuses the crop.

It comes to about 600 trees, which is 666,000 triangles and 0.74 of a
millisecond: the frame from 45 metres up went from 16.81 to 17.55, the
GPU unmoved at 6.6.

## Acceptance criteria

- The field's picture varies by more than a tenth of its own brightness
  over six metres of ground. — `elysium::tests::the_field_is_not_one_colour_at_the_size_the_air_leaves`
- And still differs from one pixel to the next. — `elysium::tests::the_field_still_has_stubble_in_it`
- A vertex of the mapped ball carries the picture coordinates the world's
  own map would give its place. — `world::tests::the_mapped_ground_carries_the_world_s_own_map`
- No grove stands within `GROVE_BEYOND` of the middle, or anywhere the
  crop will not grow. — `elysium::tests::no_grove_stands_in_the_composed_middle`
- The same ground grows the same trees whichever way it is come at. — `elysium::tests::the_far_country_grows_the_same_from_wherever_it_is_looked_at`
- There are hundreds of them and not thousands. — `elysium::tests::the_far_country_is_hundreds_of_trees_and_not_thousands`
- The whole place from above is held against a picture. — `tests::elysium_is_drawn_from_above`
- And the crop from inside it, since the ground under it changed too. — `tests::the_crop_is_drawn_from_inside_it`

### Verified by hand

- The plain reads as ground and the horizon as a country:
  `./stand` through the glass, or the pose in this spec's own notes.

## Out of scope

**The water.** From up there it is still a teal rectangle with soft
blotches on it, which is the third thing spec 0133 wrote down.

**Relief.** The ground is a smooth ball and the walking plane is flat, so
dunes and hollows are a change to what holds you up as well as to what is
drawn.

**The arcade's own field.** `world::mapped_ground_mesh` is written for
every ball and used by one: the field's grass is four metres of low
contrast and has no spiral to lose.
