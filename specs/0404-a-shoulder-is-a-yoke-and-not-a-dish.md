# 0404 A shoulder is a yoke and not a dish

**Status:** implemented
**Date:** 2026-12-31

## Goal

From overhead the cloth over a shoulder is a band across a chest, not
a saucer turned upside down.

## Behavior

Spec 0402 gave the shoulder five rows and one curve, and left the fault
Jake meant. Measured on build 0, the cloth at the shoulder's edge came
out **0.582 across by 0.407 through**, the same 0.70 ratio it carries
everywhere, because `cloak_cloth` had one radius and `worn_as` squashed
the whole mesh by `TORSO_DEEP`. A head on that body is 0.148 across, so
the shoulders were 3.9 heads broad and 2.8 heads deep. The breadth is
the half he wants kept. The depth is twice a person's.

The chest under it is what sets the depth and nothing else:
`chest_deep` is the torso at its widest, where the arms hang, read off
`torso_profile`'s own table rather than repeated here. `cloak_yoke` is
that plus the cloth's thickness either side, divided by `TORSO_DEEP`
because the draw will put the body's depth back in. It comes to 0.397
of `girth`, which draws 0.254 metres on that build: 1.7 heads, a chest.

So the section has two radii now. Across, `cloak_profile` as before.
Through, `cloak_through`, which goes to the yoke over the shoulder on
the same parabola the width uses, so the two land flat together and
neither creases. Both start at `CLOAK_THROAT`, because a neck goes
through the opening and a slot there would cut into one.

### Coming off the yoke

Cloth is tight over the shoulders and loose below them, so the two meet
somewhere. Met in one step it is a ring in the mesh. Spread over the
whole fall, the cape is nowhere the body's own depth, which is what
spec 0394 is about: that was built and looked at, and from every angle
that shows anything it is indistinguishable from this, so the one that
leaves 0394 standing wins. `CLOAK_RELAXES` is two rows, a sixth of a
metre, blended with a smoothstep so there is no corner at either end.

### Four places that turned a height into a `v` by hand

Each was `1.0 - down / CLOAK_TALL`, the whole truth until spec 0402
bent `v` to put five rows over the shoulder. All four still passed,
because each is a clearance checked at a height that merely stopped
being the height it names. `cloak_up` is `cloak_down` backwards and all
four read it now. `cloak_squashed` is the other half: anything reading
an angle off the cloth has to undo the squash to find it, and the
squash is no longer one number up the whole cloak.

## Acceptance criteria

- The shoulders stay at least three heads broad, over 60 builds. —
  `people::tests::the_shoulders_are_a_yoke_and_not_a_dish`
- And the cloth there stands off the chest by no more than the wool it
  is made of, and never sits inside it. — the same test
- Below the yoke the cloth is still the body's own section. —
  `people::tests::the_cloak_hangs_on_a_section_as_deep_as_the_body_under_it`
- The shoulder still turns rather than creasing. —
  `people::tests::the_cloth_turns_a_shoulder_rather_than_creasing_over_it`
- No arm or hand comes through the flatter cloth. —
  `people::tests::no_arm_or_hand_goes_through_the_cloth`

### Verified by hand

- The shoulders read as shoulders. Run
  `./stand --pose "-2207.17 2161.37 28.00 2162.71 183.1 -16.8 917.4"`
  and look at the seated figure.

## Out of scope

The body under the cloth. The torso is a lathe, so its own section is
round before the squash and a dish at the shoulders by construction;
only the garment has two radii. Nobody has reported the body, and it
is covered.
