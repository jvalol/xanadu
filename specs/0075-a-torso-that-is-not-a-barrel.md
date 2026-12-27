# 0075 A torso that is not a barrel

**Status:** implemented
**Date:** 2026-11-14

## What this is for

Jake, 2026-11-14, having watched the people go about the village and the
steading all afternoon: the torsos of the people could look a lot better.

Everything on a figure here comes off one lathe, which is what spec 0033
settled and what makes the bodies cheap. A lathe turns a circle, so a torso
built on one is as deep front to back as it is wide across, and three things
followed from that which nobody had looked at since.

## What it does

**A torso is wider than it is deep.** `TORSO_DEEP` is 0.70, which is about
what a chest is: 0.32 across and 0.22 through. The limbs keep the round
section, because an arm and a leg are round. This is the whole of the
difference in profile: the same body that was a barrel from the side is a
person walking.

Done as a scale on the push rather than in the mesh, so one wheel still
serves the torso, the cloak and both bones of both limbs.

**An arm hangs where the body is widest.** `ARM_FROM` was 1.42, which is
`TORSO_FROM + TORSO_TALL` and so the very top of the lathe, where the
profile has already come in to 0.21 to let a neck through. The shoulder
hangs `ARMS_APART` off the middle, so every arm in this building stood
fourteen centimetres clear of the body it belonged to, with daylight
between. It is the torso's widest point now, worked out from the profile
rather than written down, and the arm sits against the body there.

**And the torso shuts at the bottom instead of tapering to one.** The line
that set it said the point it closes to is out of sight between the tops of
the legs. It is not: the legs stand `LEGS_APART` either side and there is a
clear view up between them, so a tenth of the torso's height spent going to
nothing is a cone where a body is widest. It closes in a thirtieth now,
which is a flat bottom nobody can see.

## What it does not do

- **It is still a lathe.** There is no chest that differs from a back, no
  shoulder blade, no collar and no hem. A surface of revolution cannot say
  which way it is facing, and what says that here is the face, the feet and
  the swing of the arms. (It stopped being a lathe on 2026-12-27, below. It
  still cannot tell a chest from a back.)
- **It does not touch the head, the neck or the limbs.** Those are round and
  a head and a limb are round.
- **The shoulder's shape is unchanged.** How the profile gets from its
  widest to the neck is a question about what a shoulder looks like, which
  is Jake's rather than arithmetic.

## Acceptance criteria

- An arm hangs against the body, at the body's widest. — `people::tests::an_arm_hangs_against_the_body`
- The coat holds the legs swinging inside it. —
  `people::tests::the_coat_holds_a_swinging_leg`
- The torso shuts at the bottom rather than tapering to a point. — `people::tests::a_torso_is_not_a_cone_at_the_bottom`
- The figure still draws. — `tests::the_figure_is_drawn_close`

### Verified by hand

- A body reads as a person from the side rather than as a barrel. — run the
  arcade, walk out to the village and stand beside the street.

## 2026-12-27: the thighs move through the shirt

Jake, on a clip, with the people walking into each other in the same
sentence.

The coat was a lathe squashed flat front to back by one number,
`TORSO_DEEP`, applied as a scale in the drawing. One section for the
whole body, and the section was a chest's. The thigh hangs
`LEGS_APART` off the middle and swings 0.42 of a radian, so twelve
centimetres below the hip its front face is thirteen centimetres
forward of the middle line, against a section with twelve and a
quarter at its deepest and four fifths of that out where the leg
actually is. The leg stood a quarter of the garment's depth outside
it, from the hem up to a third of the way to the belt, and had done
since long before this week's reshaping: at the hem the coat used to
be it was still a sixth out.

Four things, none of which is a trick:

- **The torso has its own surface**, `people::torso_point`, instead of
  a turned profile with a squash on it. Depth and squareness now vary
  with height, which a scale cannot do.
- **The skirt is 0.95 as deep as it is wide** where a chest is 0.70.
  Cloth hanging over two walking legs is not flattened the way a
  ribcage is.
- **And squared, to four.** Depth alone is not enough: an ellipse has
  given away a fifth of its depth by the time it reaches the leg, so
  the skirt would have had to be deeper than it is wide. A squared
  section keeps its depth out to the corner, which is what cloth
  hanging in front of and behind two legs does. The cloak has been
  squared at the shoulders for the same reason since spec 0055.
- **`STOUTER` is 0.055 rather than 0.11.** One number scales the whole
  garment, so a chest an eighth under the limbs is hips an eighth
  under the legs hanging off them. Those builds pushed a thigh out
  before any other did, and no amount of depth fixes a coat narrower
  than the body in it. The chest still spreads half again as far as
  the limbs, which is all that constant was ever for.

`LEGS_APART` came in with them, 0.094 to 0.080, which is the last
fifth of the clearance and leaves a finger's width between the thighs.

The number this cost: the figures are now measurably deeper at the
hips than at the chest, which is a coat and not a body, and that is
the thing to look at rather than the arithmetic.

