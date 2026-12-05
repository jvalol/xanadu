# 0176 The moon beat walks out on the ball

**Status:** implemented
**Date:** 2026-12-05

## Goal

On a world with a middle the clip walks out of the garden to look at the
moon, because from inside the garden there is nowhere to look at it from.

## Why there is anything to fix

Spec 0175 fixed where the camera aims and measured what was left. From the
garden's way out the ball offers no shot at all:

- West of a tenth the moon never clears eleven degrees, and the garden's
  west wall stands six metres off and four high, so every western hour is
  behind it.
- The hours that are clear put the moon 68 to 110 degrees from Bifrost,
  which is due west at 11.5 degrees up. One frame cannot hold both.
- And the north the moon does cross from there is the zen garden's own
  planting. Set to 0.806 and filmed, the moon came out dead on the
  crosshair behind a fir.

Three levers were measured and none of them is the one. The hour: no value
has the moon lit, west and clear. The film day: lengthening it to forty and
sixty minutes moves the furthest clear hour from six per cent west to
twenty and twenty-four, the cap being the wall and not the clock. The
moon's lean, which is what Jake asked for first: every value from -0.78 to
-0.9 clears the planet's shadow by spec 0138's own test and gives no hour
at all, and -0.5 gives one and puts the moon back in the shadow. The ring's
own geometry says why: the lean that keeps the moon out of the shadow is
the lean that keeps it out of the west.

Jake, with the pictures: *keep the moon, swing the look north-west*, and
then *fourth stand*.

## Behavior

**`tour::stands_for_the_moon` is the way out on a flat world and eight
metres out on the apron on a round one.** `clip` pushes a `Step::At` for it
only when it differs from the stand already there, so the flat route, the
published clip and both moon references do not move at all.

**Eight metres.** At two and a half a pergola post crosses the moon and at
nought the garden's firs do. Eight clears both.

**`field::apron` is twelve metres by six of field the planner can use.**
`tour::ways` lays its lattice over a list of grounds and the field has
never been in it, for the reason written into `tour::BACK_FROM_THE_WAY`:
the field follows the camera and is three hundred metres across. That is an
argument against laying the whole of it. Twelve by six is 288 places at the
lattice's half metre, fewer than the garden already costs, and it starts at
the garden's own west face so the wall is inside it and the opening is the
one gap: the lattice finds the way through rather than being told.

**`Room::walkable` is that list, and `Room::grounds` is not.** The two
answer different questions and only one is about the building.
`every_ground_is_a_box_the_building_serves` holds that each ground is a box
in `solid`, and the apron's floor is the field's, which `standing_on` hands
to the walk. A ground in both lists would have to be two things at once.

**`tour::ROUND_AT` is 0.775**, chosen by looking, the way the flat hour
was. The moon stands 25.8 degrees up from the apron there, its highest from
that stand, with the field's tree line under it. The band that is lit and
clear for the whole film runs to 0.846, so this is near the bottom of it
rather than at an edge. `FILM_DAY` does not move: the moon walks 14.8
degrees over the whole film at twenty minutes and under a degree over the
three seconds the beat lasts.

**And the test knows trees now.** `every_look_in_the_clip_has_something_to_look_at`
read `room::solid`, which is the building; a field tree is a collider only
as its trunk and only near the camera. So a beat aimed into a crown read as
open sky, twice in one afternoon. A crown is modelled as an upright
cylinder from a quarter of the tree's height to its top, which is wider
than a fir low down and narrower than an oak.

## Acceptance criteria

- The clip's moon beat is taken from the moon's own stand, and the moon is
  lit and above the horizon for the length of the film. —
  `tour::tests::the_clip_looks_at_the_moon`
- No look in the clip has a wall or a tree crown in front of it. —
  `tour::tests::every_look_in_the_clip_has_something_to_look_at`
- That reading fires on a tree and not on the open sky. —
  `tour::tests::a_crown_is_in_the_way_and_the_open_sky_is_not`
- Every leg of the route can be planned, the walk out to the apron
  included. — `tour::tests::the_clip_s_tour_gets_all_the_way_round`

### Verified by hand

- `--film=clip --done --picture-for 19.5` on the ball: the moon clear and
  whole over the field's tree line, the garden wall running off to the
  right.
- `--film=clip --done --flat --picture-for 17.5` is byte for byte what it
  was.

## Out of scope

**Bifrost in the same frame as the moon.** It cannot be, on the ball, and
the beat keeps the moon. The flat clip keeps both because the flat moon
goes west.

**The walk back.** The route leaves the apron for the solarium and the
planner takes it back through the opening, which costs the film about seven
seconds of walking. The published clip is flat and does not pay it.

**The trunks in `field::solid`.** They stay what a body walks into. The
crown model is a reading for a camera and lives in the test that needs it,
there being one.
