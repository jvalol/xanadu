# 0189 The magenta was the dimmest thing in the sky

**Status:** implemented
**Date:** 2026-12-07

## Goal

Spec 0187 built a sunset that runs gold through magenta to violet and Jake,
with a clip of it: *i don't see any magenta or red, just an orangish color
and the hazy brownish greyish tones are still dominant, it should look
beautiful like the pictures i sent earlier not depressing*.

He was right, and 0187's own tests were not able to say so. They passed on
that sky and they pass on this one, because every one of them is a ratio
and what was wrong was brightness.

## Behaviour

Three faults, each its own line of code.

### The mix of two unit vectors is not a unit vector

`Hour::sky_at` builds its hue by mixing two directions, each already
divided by its own brightest channel: the horizon's beam and the thin air's
ozone violet. Where `along` weighs them evenly the sum's brightest channel
is not one. It is about 0.62, so the band there came out that much darker
than either end **by construction**, and the band there is the magenta.

Dumped at a crossing, in the sun's own quarter, the brightest channel ran
0.964 at the horizon, 0.754, 0.571, 0.417, 0.338, and then **back up** to
0.353: a trough, with the magenta sitting at the bottom of it. A colour at
a third of what is beside it reads as a grey however good its ratios are,
which is why the ratio tests were content.

Renormalised, the same sweep is 0.964, 0.859, 0.753, 0.653, 0.575, 0.499,
0.433, 0.379, 0.338, 0.311, 0.302, which falls all the way. The band at
0.30 down from the apex went from 0.338 to 0.588, three quarters brighter.
Neither end moves: at the horizon the hue is the beam alone and at the apex
the ozone alone, and a vector already normalised is unchanged by
normalising it.

### The twilight overhead is not a thing about bearing

Spec 0187 gated the whole day-to-evening lerp on `toward`, so the apex,
which faces the sun by a half whatever the hour, kept half the day's own
blue. That blue is Rayleigh's and has green at twice its red, so the apex
drew a cyan over a gold horizon, and the whole dome behind you drew a flat
cyan: 0.051, 0.123, 0.302 straight up away from the sun.

The gold *is* a thing about bearing, being forward scatter along the sun's
own line. The violet is not: the air up there has been lit round the limb
however you turn. So the gate fades with height, `1 - along * (1 - toward)`,
which is `toward` at the horizon, where spec 0187's whole argument was
made and where nothing changes, and one at the apex. Straight up is now
0.030, 0.026, 0.302 whichever way you face, with red over green, which is
a violet.

### A cloud catches the sky it stands in

`Hour::cloudlit` reddened toward the horizon beam, which is the deepest
orange in the model. At a crossing that drew the high deck at 109, 68, 68,
a dark brown, against a sky beside it of 106, 88, 187. Brown cloud on a
violet sky is most of what Jake was looking at.

A deck two kilometres up is not at the horizon and is not lit by the
horizon's beam. It stands in the sky, so it catches the sky:
`sky_at(CLOUD_SITS_AT, toward)`, the ramp read at 0.35 down from the apex,
which is where the magenta is. The same cloud is now 136, 91, 137, and the
low deck 193, 129, 121 where it was 181, 118, 66.

`CLOUD_CATCHES` goes 1.5 to 2.5 with it. At 1.5 the deck was darker than
the sky it hung in, which reads as a hole; a cloud lit along its underside
at a sunset is the brightest thing in the frame.

`CLOUD_SITS_AT` is one number for every deck, where the decks stand at
heights of their own. That is the same trade spec 0187 made for the haze
and spec 0185 before it: one tint for one mesh, and the part anybody is
judging is the part they are facing.

## Acceptance criteria

- `sky::tests::the_evening_runs_gold_through_magenta_to_violet`, which now
  also asks that the brightest channel falls all the way from the horizon
  to the apex with no dip. Un-normalise the mix and it reports the sky
  brightening from 0.338 to 0.348 at 0.275 down from the apex.
- The same test asks that straight up is a violet, red over green, both at
  the sun and away from it. Gate the apex on `toward` again and it reports
  0.051, 0.123, 0.302 away from the sun, which is a cyan.
- `sky::tests::a_cloud_catches_the_sun_only_where_the_sun_is`, whose hue
  assertion is now red leading and **green least**, that being the magenta
  signature, where it was red over green over blue, which was the brown.
- Nineteen references moved across the two worlds. The daytime ones
  (`field`, `garden`, `village-common`) are the same frame to the eye,
  `turning` being nought at noon; the evening ones carry a pink band where
  they carried a muddy violet.

## Out of scope

**The ground, which still reads brown.** It is a third of the frame at eye
level and it is lit by a dim reddened sun through spec 0140's haze, whose
colour is the horizon's gold. On the flat world it goes to a near
silhouette and looks right; on the round world the far field is a gold-brown
mud. Jake's *hazy brownish greyish* is partly this and it is not the sky.

That cause is wrong and spec 0190 has the right one. The haze paints the
far band and nothing else; what made the ground under your feet brown was
the fill, which took the beam's hue rather than the dome's. The note stands
as written because it was a guess made without looking, and the half hour
0190 spent looking is the difference.

**The horizon away from the sun, which goes teal.** With the evening's
bearing gate open at the apex and shut at the horizon, the far horizon is
the day sky alone, and the day sky is Rayleigh with green at twice its red.
What is there in life is the Earth's own shadow, a dark blue, with a pink
arch over it. Putting the evening's hue behind you instead was followed
through on paper and puts a brown horizon there, the ozone term being
scaled by how high you look and so absent at the horizon, which is spec
0187's reasoning and not something to undo in passing.

It is spec 0193, and the paragraph above is wrong where it says brown. The
ozone term is not absent at the horizon: `overhead` is a half there by
construction, so the hue comes out 0.045, 0.059, 0.302, a deep blue. Taking
the gate out is the whole of the fix, and the shadow and the belt go in
over it.

**The sun's own aureole**, still, per spec 0188.
