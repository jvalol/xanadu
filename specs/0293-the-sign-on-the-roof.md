# 0293 The sign on the roof

**Status:** implemented
**Date:** 2026-12-14

## Goal

Make the look back east from the top of the bridge pay off, which spec 0036
sold the whole climb on: height, and the only sight of the arcade from
outside itself.

## Why this is open again

Spec 0057 answered this in November and its answer has been taken away.

It measured what you see from the landing and found that you are not looking
at a roof but at a skyline, and that the skyline was the imaginarium: an
eighteen metre tower standing on the roof, one tan block of about 250 pixels
of a 1600 pixel frame, with the ground storey fifteen metres below it reading
as a dark line. Everything that spec built, it built on that tower.

Spec 0063 parked the imaginarium. Its lantern was moved to the hall's roof
and two of 0057's acceptance criteria were struck and reworded, which is
honest bookkeeping and is not the same as replacing what was lost. Measured
again today from `bridge::top`, the tallest thing the building has is a lid
at 7.00 metres, 138 off and 9 degrees down. There is no block on the
skyline. There is a dark line and one lantern.

**And the riddle that leaned on it is gone too.** Spec 0058 had the watchman
ask what the building looks like from out here. Jake read it and said the
riddle was very weak, and `says::WATCHMAN_LETS_YOU_BY` is what stands there
now. So the view is not load-bearing for a puzzle any more. It is only
load-bearing for the reason the climb exists, which is the older claim and
the one 0036 made.

## Behavior

**A sign, standing on legs, on the tallest roof the building has.** Spec
0057 left this question open in as many words, as a mast or a vane and
possibly a light on it, and said the decision was Jake's because it is what
the building looks like. This is the suggestion, rendered rather than
described.

**A sign and not a mast, because a mast says nothing.** The one thing a
shape up there can do beyond breaking the line is say what the place is, and
the building already owns both halves of that: `neon::SAYS` is the hall's own
sign over the near end of the aisle, and this is the same word, the same
texture and the same neon, turned outward. Nothing new is said anywhere, and
no string is added.

**Sized by what reads at 138 metres**, which is the only distance that
decided anything here. A degree is 2.4 metres out there. Fourteen across is
just under six degrees; the can and its legs together cover 3.7 degrees of
vertical against the roof's own two, so the sign is the taller half of what
you see. The lettering is half a degree and is *not* readable from the
bridge, which is right: from up there you see that the building has a sign,
and you read it walking up to the door.

**On the tallest lid, read off the lids.** The way `room::Room::lantern`
reads the lid under the doorway rather than being told where it is. Two
coordinates copied out of a test would be two lists of one roof, and the
point of the thing is vertical extent, so a low lid would spend the legs
climbing back to where it should have started.

**Lit, and its reach set by the lid rather than by the sign.** A point light
in this engine casts no shadow, so a lamp over a roof lights the room under
it through the slab. That is spec 0057's own finding and the reason the
lantern beside this one has no lamp at all. This one has one because a sign
on five and a half metres of leg is not a box sitting on the slab: there is a
gap for the light to land in, and what a lit sign has to put on the ground
from out there is the roof it stands on, since the bar alone is a bright
patch in the dark and the lid under it is what says the bar is on a building.

So the reach is cut to just past the legs, and the slab's own thickness, 0.30,
is the whole margin between lighting the roof and going through it. The first
number was 14, reasoned from the sign being outdoors with nothing near it,
and `the_glass_room_is_drawn` had spec 0064's room washed pink through two
floors: four per cent of a picture whose whole rule is that its bays are the
only light in it.

**The name on both faces, where the hall's draws one for both.**
`room::hung_mesh` is two-sided and reads forwards from either side, so hung
in an aisle one quad does both ends of the room. This one is bolted to a can,
so a single quad has its back face behind half a metre of steel. The bridge
is west and the way in is east and both want the name.

**The lettering's height is derived and the tube's is not.** A tube is a tube
and a reveal is a reveal, and the two signs are free to want different ones
at different sizes. The letters are neither: the quad carries one picture of
one word in one font, and how tall that stands for a given width is a
property of the picture. Written down a second time it came out 1.70 against
the 1.52 the word is, and the first render had ARCADE stretched sideways with
its E running into the tube.

## Acceptance criteria

- It stands on the roof, foot and head of every leg. — `beacon::tests::the_sign_stands_on_the_roof`
- On the tallest lid the building has. — `beacon::tests::it_stands_on_the_tallest_roof`
- And it is the taller half of what the bridge sees. — `beacon::tests::it_is_the_taller_half_of_what_the_bridge_sees`

  **It was the landing until spec 0296**, which put the landing fifteen
  hundred metres up. From there the roof is seen in plan and the sign covers
  three hundredths of a degree. The foot of the bridge is what looks at the
  building from outside now, and from there the sign covers eleven.
- Its light lands on the roof and stops in it. — `beacon::tests::its_light_lands_on_the_roof_and_stops_in_it`

### Verified by hand

- From the landing at noon and at dusk, the building reads as a place rather than a line. — `--fly --done --pose "-136.85,26.00,15.15,1.60,85.5,-9.6,900"` at `--day 1200` and `--day 2030`, put in front of Jake 2026-12-14.
- Walking up to it, the name is legible and the legs read as structure. — the same, from `-70.00,22.00,2.00,1.60,88.0,-13.0,900`.

## Out of scope

**The rest of the roof.** Still a dark line, and still what spec 0057 said it
was: fifteen metres below the thing you look at and wanting doing when there
is a reason to be looking at it.

**The lettering's own right margin.** `blitzkit::text::drawn` leaves a dark
column after the last letter, which is in the picture rather than in either
sign, and shows here only because this can is six times the hall's. It is the
engine's and it is invisible at the distance this spec is about.
