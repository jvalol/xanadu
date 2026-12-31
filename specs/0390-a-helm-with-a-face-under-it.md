# 0390 A helm with a face under it

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake walked into the hall, which spec 0056 calls the end of the trail and
the last thing anybody sees of this building, and said: *the first person
i saw had no facial features that i thought we just worked on.* Then, on
being shown what one would look like: *the nasal bar is too big and the
helm in general needs work, if that helps with carving the face then
include it.*

## Behavior

### The carvings get the face everybody else got

`Look::Carved` and `Look::Einherjar` wore `people::carved_head`, a
nine-sided lathe that ends flat at the crown. Spec 0055 wrote down why:
a carved thing has no face in life either, so the absence stops being a
gap. That held while nobody had one. Specs 0388 and 0389 gave the
villagers a nose, a brow ridge, cheekbones, a chin and lips, and from
then on the only people in this building without a face were the ones in
Valhalla.

They take the same field now, cut coarse. `CUT_APART` is four
millimetres against the villagers' two, and the lathe is gone.

**And lit flat**, which is engine spec 0171. A marching cut takes its
normals from the field's own slope, so a coarse cut of a smooth shape
steps in its geometry and not in its shading: what came out was a stain
on a smooth face rather than a chisel mark in a rough one. Ten
millimetres was tried first and is rubble; two and a half is the
villagers' own skin in a different finish. At four the cuts show and the
brow, the cheekbones and the mouth all still read.

### The nasal is a strip again

Forty-two millimetres across on a head a hundred and fifty-six wide,
ninety-two long, twenty thick. It covered better than a quarter of the
head and every feature on the midline with it, ran past `CHIN_AT` as a
chin strap, and was square enough in section to be a post. It is twenty
across, forty-six long and nine thick now, and stops just under the
nostrils, which is where a nasal stops.

**And it is set off the nose rather than off the brow.** The draw took
its depth from the skull at `BROW_UP`, which was right while a face was
a dome with a lathe nose laid on it: the bar simply missed. A carved
nose reaches two centimetres past that ellipse, and the whole of it was
inside the iron. `people::nasal_proud` asks the field along the strip's
own length, because the nose's furthest point is a little above
`NOSE_FROM` and a bar set from that one place came out four tenths of a
millimetre inside it.

**Worked once.** Every number under it is a constant, so the answer is
the same for everybody; without a `OnceLock` the draw marched into the
field twenty-six times a carved head, every frame, for one float.

### The helm is a frame with plates in it

A dome and a band is a bucket with a stripe round it. What makes a helm
of this kind a helm is the frame it is built on: a rim round the brow
with strips over the crown. Two ribs crossed at the apex read as four,
and each is the dome's own mesh squashed flat in one axis and grown
three per cent in the other two, so it stands proud along one meridian
and is buried everywhere else. No new mesh, two more draws, and the
facets a carving is meant to show come with it.

### What it costs

Nothing anybody can measure. Four rounds a pose, interleaved, the first
discarded, with the before state built from the same working tree:

| | before | after |
| --- | --- | --- |
| the village street | 8.44 ms | 8.36 ms |
| the mirror corridor | 12.33 ms | 12.32 ms |
| the hall's door, where Jake stood | 7.35 ms | 7.34 ms |
| inside the hall, at the fire | 7.45 ms | 7.43 ms |

**The first attempt at this said half as fast again, in every pose.**
Jake's own game was still running, and a second renderer on one GPU is
not a measurement. The tell was that the corridor doubled, which nothing
in this spec touches.

## Acceptance criteria

- The nasal clears the face along its whole length, and it is the nose
  setting that depth rather than the brow it hangs from. —
  `people::tests::the_nasal_stands_clear_of_the_face_all_the_way_down`
- A rib stands proud of the dome along one meridian and is a strip
  rather than a cap across it. —
  `people::tests::a_rib_shows_over_the_crown_and_nowhere_else`
- And the nasal is still a strip hanging off the band, not a block
  beside the face. —
  `people::tests::a_helm_is_a_band_and_a_dome_and_a_nasal`
- Every room that draws a carving still matches its picture. —
  `tests::the_einherjar_is_drawn_close`

### Verified by hand

- The figure Jake met, before and after:
  `--fly --god --pose "-2207.46 2161.16 26.98 2162.50 73.4 -3.4 18.5" --record`.
- The cut's coarseness was picked off a ladder at ten, six, four and two
  and a half millimetres, flat and smooth, at that same pose.

## Out of scope

**Eye openings and a cheek guard.** A Gjermundbu helm has a spectacle
guard over the brow and this does not. The brow band plus the ribs plus
a nasal is already three pieces of brass on one head, and the thing that
sent Jake to this was not having enough of them.

**The dome's own profile.** Still `helm_profile`, still nine sides.
