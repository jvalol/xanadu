# 0148 A sky the size of its world

**Status:** implemented
**Date:** 2026-12-02

## Goal

The sky is a share of its world rather than a count of metres, so a world of
any radius has a sky over it.

## Why there is anything to fix

Every height in the sky was written against a radius of 318: the cloud decks
at 30, 55 and 100, the air's own top at 168, the stars coming up at 275. Spec
0145 made the radius a parameter.

At `--radius 213451` the whole sky is a 168 metre skin on a world 213
kilometres across. Six kilometres up you are forty times above the top of it,
so what fills the screen is the air ball's own polyhedron: 32 rings over a
sphere that size makes each ring ten kilometres wide, drawn as concentric
bands. Jake, from there: *things get weird here.*

## Behavior

**`world::scaled` is the one conversion.** A height written for the arcade's
own world, multiplied by how much bigger this world is. At the default radius
it is the identity and not one height in the sky moves.

**Everything hung over the ground goes through it**: `garden::air_up`,
`garden::deck_up`, `decks_top_out`, and the two heights the stars come up
between.

**And the air's density goes through it the other way.** `DENSEST` is per
metre, so a world 670 times the arcade's has 670 times the column: at the
same density its air is opaque, and a frame from six kilometres up over one
came back as flat haze with the ground nowhere in it. Divided by the same
scale, the whole column comes to what it comes to on the arcade's own world.

That is also the only reading that keeps `DENSEST`'s own tuning meaning
anything. It was tuned against a limb, and a limb is the whole column seen
edge-on.

**A layer's bounds are shares and not heights.** `tops_at` and `starts_at`
give a layer's top and bottom as shares of the air's whole height, because
`layer_of` and `tints` are asked in shares and the numbers in `LAYERS` are
metres on another world. Comparing the two is comparing this world's metres
against the arcade's.

**`starts_at` and not `stands_on`**, which is what that function was called
while it answered in metres. The unit changed and nothing about the type
could say so: the one test reading it went on subtracting a share from a
metre and comparing the answer to a colour, and failed on a colour step it
had been written to catch. A rename is what made the mix visible.

**`deck_cells` is asked of the arcade's own world.** How big a cloud looks
overhead is `(radius + up) / up`, and with both scaling together the answer
is the same number on every world reached the long way. Written against the
home radius it is the same number reached directly, and a cloud is the size
it was from the ground of any world.

## Acceptance criteria

- The air is layers with no step between them, asked in
  shares. — `garden::tests::the_air_is_layers_with_no_step_between_them`
- The decks stand in order and under the air's own
  top. — `garden::tests::the_decks_are_layers_of_the_air`
- The air is one sphere at its own
  top. — `garden::tests::the_air_is_one_sphere_at_its_own_top`
- And it runs out as you climb. — `garden::tests::the_air_runs_out_as_you_climb`

### Verified by hand

- **`--radius 213451` from six kilometres up**, which is where the polyhedron
  was, and which now reads as a planet: cloud overhead, a curved horizon, sea
  and land under it.

## Out of scope

**The moon and the star box.** `moon::ORBIT` is 760 metres and the star box is
sized off it, so a large world's moon is inside its atmosphere. Nothing
compares them against the air's own top except `sky_far`, which takes the
larger of the two, so this does not break; it does mean a big world's moon is
in the wrong place.

**The coastline seen edge-on.** From six kilometres up the land and sea meet
in a fringe of spikes, which is spec 0141's triangle-wide coastline seen at a
grazing angle. The cure is not a height.

**What a big world has in it.** The sky now fits any radius. The ground still
has one arcade on it and a field five hundred metres across, per spec 0146.
