# 0387 A coat with a way into it

**Status:** implemented
**Date:** 2026-12-30

## Goal

The village's coat is the closed shell spec 0076 was about, and it kept it
because the clip that asked was taken in the steading. Jake, 2026-12-30:
*now fix the figures' tops.*

## Behavior

Spec 0076 answered *very stiff, the shape is barely readable as a top
someone would wear* three times over, and all three answers went on the
cloak: a squared section at the shoulders, folds down the fall, and an
opening down the front. The reason the third one worked is written out
beside `people::CLOAK_GAP` and is general. A surface of revolution has no
way in and no way out. Nothing about a cone says which way it faces or how
anybody got into it, and what reads as clothing is the edges, where the body
goes in.

`people::torso_point` was that cone. It is every village figure's whole
upper half and the tunic under the steading's cloak, and it had a belt, a
hem and two cuffs on it and no front.

**It opens now.** `people::coat_round` walks `cloak_round`'s own four-arc
loop: out along the face from one front edge, round the back to the other,
across the cut there, home along the lining, and across the cut it started
at. `COAT_CLOTH` is nine millimetres, thinner than the cloak's thirteen,
because this is the garment under it.

**Opening upward from the belt and not down from it**, which is the other
way round from the cloak. A cloak hangs from a pin at the throat and
everything below it opens. A coat is held shut at the waist and opens above
into the V you put your head through. Opening it below as well would be a
dressing gown, and it would take the skirt's silhouette with it: that
section is sized to hold two thighs at full stride inside it, per
`SKIRT_DEEP`.

**The opening is a width across and not an angle round**, which the cloak's
is. A cloak's section is near enough round that the two are the same
question and a coat's is not: at the hem it is four-square per
`SKIRT_SQUARE`, which holds its width out to the corner, so three
hundredths of a radian off the middle is already three centimetres across.
Written as an angle, the seam at the hem came out 57 millimetres open, which
is a coat worn hanging with a thigh showing through it at full stride.
`coat_apart` is the width, six millimetres at the hem and 75 at the top of
the chest, and `coat_gap` reads the superellipse backwards to find the angle
that comes to.

**And something behind it.** A V onto the inside of the coat's own back is a
hole, so `people::shirt_profile` is a plain lathe at `SHIRT_INSIDE` of the
torso's own width, from `SHIRT_FROM` up. It starts above the hip, where no
thigh reaches, because a lathe has a circular section and the coat's skirt
is squared for exactly the reason that it could not. `aim::SHIRTS` is its
own list, picked `people::APART` from the coat by `worn_apart`: an opening
whose cloth matches the coat round it is one nobody can see. Both lighter
and darker than the coats, since every shirt pale would leave the palest
coat with nothing to stand against.

**And the chest has corners in it.** `CLOAK_SQUARE` is the first of the
cloak's three answers and the coat kept the plain ellipse underneath it.
Cloth on somebody is a flat panel down the front, a flat panel down the
back, and a corner at each shoulder where it goes over. `torso_square` runs
four-square at the hem for the legs, round at the waist, and 2.7 at the
shoulders.

**The loop needs more sides than the lathe had.** It goes round the outside
and home along the lining, so the eighteen a lathe used would leave eight
facets on the chest. `COAT_SIDES` is 44, on `CLOAK_SIDES`' own argument.

### What this cost

Nothing measurable. Six runs at the village street, interleaved, 360 frames
apiece: 8.28 ms of work against 8.28, 95th 8.59 against 8.64, worst 8.96
against 9.00. One mesh is one mesh however many sides it has, and the shirt
is one more draw on a frame with six hundred.

### Two pictures that were facing the wrong way

`the_villager_is_drawn_close` and `the_einherjar_is_drawn_close` are the two
close-ups this building has of a dressed figure, and spec 0076 put the first
of them in because four changes to the body had gone in without moving a
reference. Both stood behind their figure.

`people::doing` gives a yaw, and a body's own front is `(sin, 0, -cos)` off
it, which is the `ahead` the drawing hangs every limb on. Both tests took
`(sin, 0, +cos)` and the einherjar's carried a comment saying it was the
front. Opening the coat moved 0.5% of the einherjar's frame and 0.1% of the
villager's, which is under the threshold: the one daylight close-up of a
villager passed through the garment change it exists to catch.

Both face their figure now. The villager's cannot simply stand on the cook's
front, since she faces the pot and that spot is in the fire: it stands
beyond the fire and a stride aside, which puts her, the flames and the
cauldron in one frame.

## Acceptance criteria

- The coat is open at the chest and all but shut at the hem, and nowhere
  shut to nothing. — `people::tests::the_coat_is_open_down_the_front`
- Its cloth has two sides, the loop closes, and the cut edges are crossed
  rather than jumped. —
  `people::tests::the_coats_cloth_has_two_sides_and_closes`
- The coat and the cloak on one body open the same way. —
  `people::tests::the_coat_and_the_cloak_open_the_same_way`
- The shirt never comes through the coat at any height or angle. —
  `people::tests::the_shirt_stays_inside_the_coat`
- It reaches above the belt, and no further down than the hip. —
  `people::tests::the_shirt_reaches_above_the_belt_and_under_it`
- Every coat has a shirt that shows against it, and nobody wears one the
  lightness of their coat. —
  `people::tests::every_coat_has_a_shirt_to_stand_against`,
  `people::tests::nobody_wears_a_shirt_the_lightness_of_their_coat`
- The chest has a corner at each shoulder and the waist does not. —
  `people::tests::the_coats_shoulders_have_corners_in_them`
- A villager and an einherjar still match their references, from the front.
  — `tests::the_villager_is_drawn_close`,
  `tests::the_einherjar_is_drawn_close`
- And the figure in the glass, the corridor it stands in, and the village
  from across the street. — `tests::the_figure_is_drawn_close`,
  `tests::the_mirrors_are_drawn`, `tests::the_village_cook_is_drawn`

### Verified by hand

- The coat reads as a top somebody put on rather than a bag with a belt. —
  `--go village --at 0.25 --record`, and walk up to somebody. A `--pose`
  will not do for this one: a day here is twenty seconds, so the hour it
  pins drifts off noon in the three it takes to settle a picture, and the
  first try of this line came back as a dark street.
- And the frame costs the same with it. — `--cost` at
  `--pose "-98.05 1.6 -30.85 0 90 0 1057"`, interleaved three times each
  way.

## Out of scope

**Folds down the coat.** The cloak's second answer, and the one left out. A
cloak hangs off the shoulders with nothing under it and gathers; a coat is
cut to a body and belted at the waist. What `CLOAK_FOLD_DEEP` is for is the
silhouette of hanging cloth, and this garment has none.

**A hem that is not a level ring.** `CLOAK_HEM_WAVE` exists because a
cloak's edge is gathered and ends at different heights round the figure. A
coat's hem is cut level, which is what this one is.

**Lapels, buttons and a collar that turns down.** The opening is a cut edge
with a thickness, which is what the cloak's is. Spec 0335's bar is somebody
who reads as a person without inviting a close look, and a button on a
figure half this building sees at forty metres is detail asking for the next
level of it.

**The carved ones keeping the same body.** The tunic under the steading's
cloak opens too, because it is this surface. A tunic is pulled over the head
and does not open to the waist, and what argues against splitting them is
that two bodies is the fault this file keeps finding under other names: see
`two kinds of figure`. Under an open cloak it reads as the layer below
rather than as a second coat.
