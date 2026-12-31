# 0391 A cloak that lies on the shoulder

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on the mantle the steading wears: *the blue thing over the
shoulders needs some work, first of all what is it intended to be? it
looks like a skirt around the neck. a cape or armor would make more
sense.*

It is intended to be a cape. Spec 0076 cut it back from a full cloak to
a mantle over the shoulders, and it has been read as a lampshade, an
umbrella and now a skirt. Three of those are the same complaint.

## Behavior

### It goes out at a shoulder's slope and not a funnel's

The cloth went twenty-two centimetres out while dropping ten, which is
a slope of twenty-four degrees. The top of a shoulder somebody has laid
cloth over is nearer twelve. What reads at twenty-four is a cone hung
off a throat, and a skirt gathered at a waist is the same shape, which
is exactly what Jake called it. The same width arrives in five
centimetres now, at thirteen degrees, so there is a shelf across the
shoulders and the cloth breaks over the shoulder point.

**The first reason written into the file for this was wrong.** It said
the cloth fell clear of the shoulder before it was wide enough to reach
it. It did not: the arm hangs off at `ARM_FROM`, 1.3456, and the cloth
was 0.5967 across by 1.372, above it, before this change and after. A
probe caught that, not a second reading of the paragraph.

### And its section is the body's, not a circle

`cloak_cloth` multiplied both axes of the section by the same
half-width, so a garment 0.60 across hung as a 0.60 circle round a
torso 0.36 wide and a quarter of a metre deep: seventeen centimetres
off the chest with nothing under it. That is the other half of why it
read as a skirt, a skirt being a cone of cloth touching nothing. It is
`TORSO_DEEP` now, which is the body's own number.

**And the wool stopped being thinner at the chest than at the arm.**
The thickness was added to the radius before the squash, so
`CLOAK_DEEP` scaled it along with everything else: nine millimetres at
the back against thirteen at the side. It goes on after.

## Acceptance criteria

- The cloth goes out at a shoulder's slope rather than a funnel's. —
  `people::tests::the_cloak_goes_out_at_a_shoulders_slope`
- The section is as deep as the body under it rather than round. —
  `people::tests::the_cloak_hangs_on_a_section_as_deep_as_the_body_under_it`
- The wool is its own thickness all the way round and not only at the
  back, where it used to be asked. —
  `people::tests::the_cloth_has_two_sides`
- And the figure anybody walks up to still matches its picture. —
  `tests::the_einherjar_is_drawn_close`

### Verified by hand

- Before and after through the picture test's own camera, which is the
  one place a carving is seen close.
- The section's depth was picked off a ladder at 1.00, 0.80, 0.70 and
  0.60 before `TORSO_DEEP` turned out to be 0.70 and to be the number
  this was reaching for.

## Out of scope

**Holding that the cloth's two faces sit square to its own surface.**
It was written and thrown away. The faces come off one direction, so
their distance apart is the wool's thickness whatever that direction
is, and the only way to catch a face offset along the radius instead of
the normal is to measure the angle. The folds tilt the surface five
degrees on their own and the squash tilts it ten, and a bar that
separates those is a bar tuned to pass. The simpler radial offset is
what is in, and the thickness is asked all the way round instead of at
the back alone, which is where the real fault hid.

**Armour.** Jake raised it as an alternative. A cape over armour is
still a cape, so nothing here is spent either way.
