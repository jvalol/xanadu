# 0137 A sky on the world

**Status:** implemented
**Date:** 2026-12-01

## Goal

From far enough out the clouds lie on the planet and space is behind it,
rather than the planet floating in the middle of a sky that goes on for
ever in every direction.

## Why there is anything to fix

Jake, from 1283 metres up with the whole globe in frame, which is
`./stand far`:

> the clouds at this distance have clear seams and the bottom of the
> screen shot looks like a drain or a black hole or something. also, at
> this distance the clouds should be a layer of atmosphere over the globe,
> not a universal background

Two faults and they are one fault.

**The deck is hung on your eye.** `garden::deck_scale` scales it by
`field::sees`, so the further you can see the bigger it is, and at this
height it is a sphere with the whole planet inside it. Everything you can
see is inside the weather. There is no outside.

**And the drain is that sphere's own far side.** Spec 0136 maps the sky's
picture on as a disc: straight up is the middle of it and the angle down
from there is the radius. The honest part of that map reaches 154 degrees
down, which is the limb from four hundred metres, and past that it is a run
to the picture's edge that stretches badly. At 1283 metres the limb is 78.5
degrees below level, so the sky runs to 168.5 degrees and the last fourteen
of those are that run: 473 times stretched, converging on the point
straight below you. Which is a drain.

Raising the honest part does not pay. Conformal to 168 degrees wants a
fifth of the spread there is, which halves the cloud resolution everywhere
for a band nobody sees except from out here.

## Behavior

**The clouds are a shell on the world.** A sphere concentric with
`world::middle()` at `radius() + DECK_UP`, built once rather than scaled to
your eye every frame. From the ground you are inside it and it is the same
cloud overhead. From out here it is weather lying on the globe with its
edge at the limb, which is what an atmosphere looks like.

**Two sided**, since you are inside it on the ground and outside it from
the air, and the engine culls back faces.

**The map's nadir goes to the far side of the planet.** The disc is
centred on the world's own pole, which is the zenith over the arcade, so
the stretched part of it is the sky over the antipode. From the ground that
is under your feet and from out here the planet is in front of it. The
drain has nowhere to be.

**And the weather turns with the shell** rather than sliding across a
picture, which is what weather does on a planet.

**Space is behind it.** The backdrop stays hung on the eye, since something
has to cover every direction, and what it carries changes with how high you
are: the day's own sky at the bottom of the air and `res/art/stars.jpg`
past the top of it. Jake chose black and stars.

**The flat world keeps the dome it has.** A shell concentric with a world
that has no middle is nothing, so `world::round()` picks between them the
way it picks the ground's own mesh. That is also what keeps every flat
picture in the suite where it is: not one was re-blessed.

## The map the shell wants is not the dome's

Laid on with `disc_at`, which is conformal, the shell drew four clouds and
no sky. Conformal spends its radius as `sec(down / 2)` squared, twenty
times over by the far side, so a feature of fixed size in the picture is
twenty times smaller in metres out there, and almost the whole picture goes
on the half of the world nobody is standing on. From the arcade the entire
visible sky is the inner 3.4 per cent of the radius.

`shell_at` is the Lambert azimuthal equal-area projection, `0.5 sin(down /
2)`: one texel is one patch of shell wherever it falls. The visible sky from
the arcade is the inner 28 per cent of the picture instead, a finest cell is
about two metres of cloud and the coarsest about sixty.

**What it gives up is shape rather than size**, which is the trade a deck
wants and a backdrop does not: round at the pole, twice as tall as wide a
quarter of the way round the world, and combed at the antipode. The dome
keeps `disc_at`, being a backdrop you stand in the middle of.

## What it costs

The shell is 128 by 64 and built once, where the dome was 48 by 40 and
written over every frame. The biggest mesh this game was rebuilding stops
being rebuilt.

## Acceptance criteria

- The shell's picture spends one texel on one patch of shell, wherever that
  patch is. — `garden::tests::the_shell_spends_one_texel_on_one_patch`
- It stands `DECK_UP` over the ground and carries both sides, since you are
  under it on the ground and over it from the
  air. — `garden::tests::the_shell_stands_over_the_ground_on_both_sides`
- The air runs out as you climb, and a flat world has no shell to be above.
  — `garden::tests::the_air_runs_out_as_you_climb`

### Verified by hand

- **`./stand far`**, which is the frame this spec was written from: the
  globe under its own weather with space behind it, where it had been a
  planet adrift in a sky that went on for ever.
- **Looking up from the garden**, which is the one that nearly went wrong:
  the first shell had four clouds on it because the map was the dome's.

## The air itself, 2026-12-01

The engine's spec 0120 gave a surface a `slant`: how much more of it a ray
crossing edge-on goes through than one crossing it square. So the air is a
shell of its own, over the cloud's at a hundred and ten metres, two sided
and drawn with a tenth of the sky's own colour. Across the face of the
planet that is one thin layer of haze, which is what distance through air
does to a colour and is what makes a planet look far away. At its own limb
it is both of its surfaces at their deepest, so the rim comes out of the
geometry rather than out of a term.

**The haze lands and the rim does not, yet.** The star box is drawn round
your eye and the air round the world, and neither writes depth, being sky.
The engine's spec 0018 draws a translucent shape's far side and then its
near side, which settles a shape against itself and says nothing about one
shape against another: between the stars and the air the order is whatever
the batch map hands over, and it hands the stars last. They paint flat
black over the rim.

Scaling the box past the air does not help, the order not being by
distance. What does is the backdrop slot, which the engine draws before
everything by construction. That wants the stars in it, and so wants the
day's own colour off it and onto something else, which is a restructure of
how this game draws a sky rather than a number to change.

## Out of scope

**A rim of the air's own colour.** The slant multiplies what is there
rather than adding to it, so the air cannot glow at its edge in a colour it
does not have. Air does not want that; a force field would.

**Weather that differs across the world.** One cover for the whole shell,
as now. A planet with its own fronts is a different spec.
