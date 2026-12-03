# 0140 Clouds by kind

**Status:** implemented
**Date:** 2026-12-01

## Goal

The sky has more than one deck of cloud, each at its own height and made
of its own kind of cloud, so that looking up is looking into something
with a depth to it rather than at a picture.

## Why there is anything to fix

Jake: *clouds have layers in the sky and types, cumulous, nimbus, etc*.

**One deck is one picture.** Spec 0137 hung the cloud as a shell on the
world at sixty metres, which fixed what it was for: the clouds lie on the
planet from outside and drift with the weather from inside. What it left
is a sky with exactly one height in it. Every cloud in it is the same
distance away, turns at the same rate and is made of the same noise at the
same threshold, so what changes across the sky is where the cloud is and
nothing about what it is.

**And a layer is the cheapest depth there is.** Two decks at different
heights crossing at different rates is the one thing that says a sky is
deep, and it says it the moment you look up and move.

## Behavior

**The sky is a list of decks**, each with a name, a height over the
ground, and the kind of cloud it carries. Three: a sheet at thirty
metres, a lumpy one at fifty-five, and a wisp at a hundred.

**The heights differ by a factor and not by a margin.** What says a
deck's height, standing under it, is how big its own features are and how
near the horizon it ends, and both go by the height itself. The first
build put them at thirty, sixty and sixty-eight: at sixty and sixty-eight
a feature of one degree on the shell is 6.3 and 5.7 degrees overhead and
the two decks meet the horizon two degrees apart, which is one deck with
more in it. Jake, looking up: *the different cloud types appear to be at
the same elevation*. At fourteen, thirty-two and sixty-six they are 23.7,
10.9 and 5.8 degrees overhead and their horizons are 16.7, 24.7 and 34.1
degrees off.

**And each deck's noise is scaled by its own height**, so that one size
of cloud is drawn at every height. The noise is asked of a direction, so
a feature of a given angle on the shell grows as the shell comes nearer:
moving the lumpy deck down without this made its clouds nearly twice as
wide, and at the weather's own fair cover of 0.60 what that draws is not
clouds but one soft grey lid.

**A kind is a weather of its own, read a particular way.**
`sky::rolling_between` gives a cloud field over the whole ball,
continuous and with no pole to drain at. Each deck mixes its own number
into the sky's seed, so the three are three weathers and not one drawn
three times: the coarse octaves carry seven eighths of the field between
them, so a deck made of three octaves of six is the same weather as one
made of all six with a little less detail on it, and the first build's
sheet and lumps differed by one part in eighty-five. What the octaves say
is what kind of cloud is in that weather:

- **Stratus**, low and flat. The coarse octaves alone and nothing to tear
  them, grey, and next to nothing until the day is dull. A sheet rather
  than a shape.
- **Cumulus**, the middle. What the sky has now, unmoved: every octave,
  the sky's own seed, the weather's own cover.
- **Cirrus**, high and thin. A big shape torn hard by the fine octaves,
  pale, with a floor under its cover so there is some of it over a blue
  sky and never a lid of it.

**And the weather is somewhere rather than everywhere.**
`Overhead::cover` is one number for the whole sky, which spec 0137 left
that way on purpose: from the ground you only ever see your own weather.
From a ring you see all of it at once, and one number closed the whole
globe at the same moment. Jake: *the globe is almost entirely covered
with that layer, that would really only happen on venus or a gas giant*.

So a coarse field over the ball shifts the cover up on one side of the
world and down on the other, and it rides the shell, so a system moves
over the planet as the weather turns. One field for every deck, off the
sky's own seed rather than a deck's, because a front is a thing the whole
column does: the layers agree about where the weather is and differ about
what kind of cloud they put there.

**Which the code did not do until 2026-12-03.** Both bakes handed
`where_the_weather_is` a shell's own half seed, so each of the six had its
own blobs and the column agreed about nothing: a gap in one deck sat under
another deck's cloud and the world never opened. At the weather's fair cover
71 per cent of the globe was not lidded where one field gives 84, and at a
storm's 18 against 47. Jake, on the two pictures: *the right image is the
shared one?* It is, and what shows it is a continent that clears.

Nothing held the claim up, which is how it drifted. It has a test now.

**And it moved the one test that reads where the open sky is.** With the
ground tie in, the share of what is open standing over land went 58 per cent
to 60, and with the tie out it went 43 to 50, so
`an_overcast_world_is_not_a_closed_one` holds a margin of ten points where
spec 0157 left it holding sixteen. Its threshold is 0.55 rather than the 0.5
that spec set, because at 0.5 it passed with the tie taken out, which is the
control it is measured against.

**It shifts and does not scale.** Scaled, a deck's whole field came down
with it and a fair day lost its clouds everywhere rather than keeping
them in one place. Shifted, the clear side falls away and the busy side
comes up, which is what a system is. Measured over the whole shell with
all three decks together, at a storm's own cover the world is 51 per cent
open where it was 46, and at an overcast 33 per cent where it was 14.

**And no single deck closes a world.** Each has its own ceiling, the most
of the sky it ever takes, so an overcast is three layers over each other
and not one lid: a sheet from pole to pole is not weather, it is an
atmosphere made of cloud.

**And a weather does not arrive on every deck at once.** Jake: *clouds
don't naturally all form at the same time*. The sky turns over a whole
day, per `TURNS_OVER`, and three decks reading that one curve at the same
instant thicken and clear together however different their cloud is,
which is one weather drawn three times rather than three layers of one.

Each reads the sky at its own hour instead, its own share of a day behind
the turn, and takes that hour's cloud colour with it. The wisp is ahead of
the weather and the sheet behind it, which is the order a front arrives
in: it shows itself in the high thin cloud long before the sheet closes
under it. The lumpy one is on the hour it always was, so the sky anybody
has stood under still turns when it did.

**What comes out is stretched onto the whole field's range**, so that one
cut serves every deck. `cuts_at` reads the weather's cover and hands the
engine one threshold; a deck answering it on a range of its own would be
a second weather with no name.

**Each turns at its own rate**, faster the higher it is, which is what
real weather does and what makes the layers cross.

**The weather still drives all of them, and they divide it.**
`Overhead::cover` is one number for the sky, so three decks each reading
it in full are three weathers: 0.12, 0.60 and 0.34 lying over each other
is nine tenths of the sky covered where the weather said six. From under
that it is a busier sky; from over it, flying at ninety metres with two
decks between you and the ground, it is a sheet of white laid on the
field. Jake: *the ground looks like snow*.

What is left clear through all of them is the product of what each
leaves, so a deck's share is an exponent and not a factor: at a share `s`
it leaves `(1 - cover)^s` clear, and the three together leave `1 - cover`.
The shares are a fifth, eleven twentieths and a quarter, the lumpy one
being the sky's main cloud.

## Acceptance criteria

- The decks are named, lowest first, and each hangs inside the air it is
  drawn in. — `garden::tests::the_decks_are_layers_of_the_air`
- No two of them are the same sky, and each is stretched onto the same
  range. — `sky::tests::no_two_kinds_of_cloud_are_one_sky`
- Each turns at its own rate, faster the higher it stands, and the one
  that was the sky turns at the rate it
  did. — `garden::tests::the_decks_cross_rather_than_keeping_station`
- And the heights differ by half again, so no two decks read as one.
  — `garden::tests::the_decks_are_layers_of_the_air`
- The three divide the sky's cover rather than each taking
  it. — `garden::tests::the_decks_divide_the_sky_s_cover`
- And a weather does not arrive on all of them at
  once. — `garden::tests::the_decks_do_not_all_turn_at_once`
- And even at the worst weather the world keeps a hole in
  it. — `garden::tests::an_overcast_world_is_not_a_closed_one`
- One field for every deck, which both pictures of every shell read.
  — `sky::tests::the_relief_and_the_cover_read_one_weather`

**What each deck takes off the weather's cover**, which is the one number
the sky has, and what the three come to together:

| | clear | fair | storm | overcast |
| --- | --- | --- | --- | --- |
| stratus | 0.00 | 0.17 | 0.35 | 1.00 |
| cumulus | 0.00 | 0.40 | 0.69 | 1.00 |
| cirrus | 0.00 | 0.20 | 0.41 | 1.00 |
| together | 0.00 | 0.60 | 0.88 | 1.00 |

Past one the weather is pushing the cut past solid to take the soft edges
off an overcast lid, and that is passed to every deck as it is.

### Verified by hand

- **The globe from a thousand metres**, where the layers have to read as
  weather and not as a smear.
- **Looking up from the garden**, which is where the parallax is or is
  not, and where the numbers above are a first build rather than an
  answer: how much of each kind a day carries, and how grey a sheet is,
  are Jake's.
- **Flying at sixty**, which is where a deck too low stops reading as
  sky.
- **A whole turn from the garden** at a sixty second day, which is where
  the order a front arrives in is or is not.

**Every level of the picture is drawn from the field** and not averaged
down from the one above it. A mip of a cut-out is a thing that goes
wrong quietly: halving a level averages four texels, and an average of a
field is not the field. The holes in a broken sky average away toward the
mean, the mean sits near the cut, and at the distance a planet is seen
from, a scattered shell comes back as one sheet. Drawn at each size the
field keeps its own spread, so a hole is still a hole three levels down.

**A hemisphere mostly under cloud on a heavy day.** The systems field
makes the weather vary across the world and move with the shell, which is
why two storm days no longer look alike from a ring. It does not make a
storm's own hemisphere read as scattered: from a thousand metres the disc
is still mostly pale. What was tried and did not help was a sharper
cut, which turns the veil into solid rather than into clear sky and from
the ground draws flat grey cut-outs with hard edges; lower ceilings, which
moved the measurement and not the picture; and drawing the mips honestly,
which is right and is in, and changed nothing anybody can see.

Half answered since, by the field being shared across the column as this spec
says it is: at a storm's cover 47 per cent of the globe is not lidded where
18 was, because the gaps in six shells now fall in the same places.

**What it is, measured.** Taken again on 2026-12-03 from the ride spec 0158
names, a storm frame against a clear one at the same pose and the same hour,
read pixel for pixel: a fifth of the disc is within a fifth of the brightness
it has with no cloud over it at all, near half is no more than twice it, and
37 per cent is over three times. This paragraph used to read 7 per cent ground
and 61 per cent pale grey, which was before the column shared a weather.

**And the ratio is not the fault it was taken for.** The cloud is about
fifteen times the ground, which still measures: 0.43 against 0.031 over one
patch at one hour. But that patch is half sea, and the sea is dark because
the sea is dark. Split, the cloud is nineteen times the water and eleven
times the land. Against published albedos, which is reading rather than
anything measured here, a real cloud stands about that over water and four
or five times over a field. The ground is not one number either: the same rectangle
reads 0.022 at the hour sampled and 0.043 from another place on the ring, so
a sentence about what the ground is worth has to say which frame it came
from.

The planet's surface was named here as the lever left. It is not one: spec
0150 found the land from a height reading brighter than the ground anybody
walks on, and matching the two took it down rather than up. What is left is
the cloud's own thinness, which is this spec's first paragraph and not its
last.

**A fair day draws a broad soft field over much of the sky**, which is
not this spec's doing: the weather's own cover at fair is 0.60 and that
is what 0.60 of one deck looks like. It is worth a look of its own.

**A clear day is now clear.** Dividing the cover took away the floor
that put a wisp of cirrus over a blue sky. A floor belongs to the
weather rather than to a deck, so if it is wanted back it goes in
`SKIES`.

## Out of scope

**Cloud that is a volume.** These are shells with a picture on them. A
cumulus with a top and a base and a shadow on the deck below it is a
different spec and a much bigger one.

**Weather that differs across the world.** One cover for the whole sky, as
spec 0137 left it.
