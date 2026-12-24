# 0349 The ground under the weather

**Status:** implemented
**Date:** 2026-12-24

## Goal

Jake, with a storm overhead: *the storm's light on the ground is still a fair
day's.* The sky went dark in spec 0347 and nothing underneath it did.

## What was actually wrong

Neither `sunlit` nor `filled` had ever read the weather. Every sky in the list
handed the same light to the ground, so a storm was a fair day with a black
ceiling painted over it.

**And the beam alone cannot fix it, which is worth writing down because that
is where this started.** Measured on 2026-12-24 by turning the sun off
outright: the garden at noon under a clear sky goes from a frame mean of 0.700
to 0.663, so the whole direct beam is a twentieth of an outdoor picture. The
sky is most of the frame and the sky does not care what the sun is doing. On
the ground itself the beam is the dominant term: the grass by the village goes
from 0.654 to 0.579 when it is taken away, which is the thing Jake was looking
at. Both halves are needed and they are needed for different reasons.

## Behavior

**Two readings off the deck, not three.** `deck_shuts` answers how far the sky
has closed over and how heavy what closed it is, both nought at a fair day and
one at the worst there is. The first is `body_cover` walked from a fair day's
to `COVER_MOST`; the second is `body_dense` walked from a fair day's to a
storm's. They are the two numbers the cloud march is drawn with, so the light
on the ground and the cloud in the picture cannot come apart.

**Cover alone cannot tell a storm.** Spec 0347 cut a storm's cover back below
an overcast's and put the weight into the density instead, so read off cover
alone a storm is a fair day with a bit more cloud. That is why the weight is
read as well.

**A fair day keeps all of it, by construction.** There is one sun here and no
cloud shadows on the ground, so under cumulus the honest stand-in is the sun
being out: it is out between them. Every outdoor picture in this repo was
blessed on that day and none of them move.

**The storm is the bottom of the curve and not the end of it.** The day walks
clear, fair, storm, overcast in order of cover, and an overcast is a lighter
thing to stand under than a storm. The light falls to the storm and comes back
up to a dull day.

What each named sky keeps, of the beam and of the fill:

| sky | beam | fill |
| --- | --- | --- |
| clear | all | all |
| fair | all | all |
| storm | 0.05 | 0.71 |
| overcast | 0.45 | 0.80 |

**The fill's number was read off a ladder at the stone**, not chosen on paper:
0.70 of the fill is a storm you would walk out into, 0.52 is dusk at noon, and
0.38 is night with the lights on.

**And `placed` no longer walks off the end of its own list.** It took the last
sky and then asked for the one after it, so any cover past the heaviest named
sky panicked outright. Nothing reached it until this spec read the weather for
the light as well as for the picture.

## Acceptance criteria

- The heavy skies take the sun off the ground and the two every picture was
  blessed under do not. — `sky::tests::a_closed_sky_takes_the_sun_off_the_ground`
- And the fill goes with it, which is the half that can be seen from the
  ground. — `sky::tests::a_closed_sky_takes_the_day_off_the_ground`
- It runs the whole way rather than stepping at the named skies, and the storm
  is the bottom of it. — `sky::tests::the_sun_goes_as_the_sky_closes`
- A cover past the heaviest named sky is that sky. —
  `sky::tests::a_cover_past_the_last_named_sky_is_that_sky`
- The ground under a storm is drawn as a storm's. —
  `tests::the_ground_under_a_storm`

### Verified by hand

- The ladder, and the day it replaced: `./stand --go stone --at 0.25 --day
  3600 --sky storm --record /tmp/storm.play`, against the same line with
  `--sky fair`.

## Out of scope

Cloud shadows on the ground, which would be the honest way to do a fair day
and which Jake has already parked. The storm's own rain.
