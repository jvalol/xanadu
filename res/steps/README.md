# Footsteps

Recordings, not arithmetic. Every sound in this building was worked out by the
code that plays it until these, and the footsteps were the one thing that could
not be: they were the best measured and worst sounding thing in here, and they
were taken out in `e187000` until they sounded like footsteps.

All five sources are **CC0**, which asks for nothing. The credit below is
courtesy and not a condition.

| Surface | Variants | From |
| --- | --- | --- |
| `carpet` | 4 | [light footsteps on carpet walk.flac](https://freesound.org/s/545540/) by rsellick on Freesound |
| `boards` | 6 | [Different steps on wood, stone, leaves, gravel and mud](https://opengameart.org/content/different-steps-on-wood-stone-leaves-gravel-and-mud) by TinyWorlds, `wood01`–`03`, and Owlish Media's `step1`, `step3`, `step4` |
| `tile` | 4 | [Footsteps on tiled bathroom](https://freesound.org/s/260782/) by brandonb1111 on Freesound |
| `gravel` | 6 | Fantozzi's Footsteps, the sand half |
| `water` | 6 | [Slow Water Footsteps](https://freesound.org/people/Adielees9/sounds/369580/) by Adielees9 on Freesound |
| `grass` | 4 | [Footsteps](https://freesound.org/people/OwlStorm/packs/9344/) by OwlStorm on Freesound, `Grassy Footstep 1`–`4` |
| `stone` | 4 | [footsteps shoes walk hard floor stone patio nice.flac](https://freesound.org/s/637555/) by kyles on Freesound |

## What was done to them

Each one is mono, 44.1 kHz, 16-bit PCM, and otherwise the recording. The whole
of the processing is:

- converted to mono at 44.1 kHz, since the engine plays one channel and places
  it in the world itself
- the lead-in silence trimmed, so a step lands when the foot does and not a
  tenth of a second later
- cut at 0.32 seconds with a 60 ms fade, which is not a taste. The engine plays
  sounds one after another and is not a mixer, so a step that outlasts the gap
  to the next one never finishes before the next is due: the queue falls behind
  for ever and the footsteps go on after you stop. At this building's walking
  speed and stride there is 0.38 of a second between steps. `noise::longest`
  works the cap out from those two rather than having it written down, and the
  tests hold every file to it

  Water is the exception and gets 0.85. You wade at `spa::WADE` of your walking
  pace, so a step in the pool lands every nine tenths of a second rather than
  every four, and a splash wants that tail. `noise::pace` is where the two
  speeds are named, which is the same `spa::WADE` the pool slows you by
- the peak brought to −3 dBFS, so the code can set how loud a floor is and not
  have that undone by which file it reached for

No filtering, no pitching, no layering. A recording shaped into something it
is not is halfway back to arithmetic, and arithmetic is what this replaced. The
pitch and level that vary from step to step are applied at run time by
`Samples::pitched` and `Samples::gain`, per the engine's spec 0045.

## Where the grass came from

The field borrowed the garden's gravel from spec 0040 until spec 0318, and
0040 said in writing that this was a hole rather than a decision. Jake heard
it from the bridge's foot: *the footsteps sounds like gravel. it's a rainbow
bridge, not a construction site.*

OwlStorm's pack holds exactly four grassy footsteps and nothing else was
needed: one recordist, one surface, one afternoon, already cut to single
steps. Freesound's preview mp3 again, for the same reason the water is, and
CC0 covers it as fully as the original.

Measured against every other floor here on one script, on the loudest 1024
samples of each: grass runs 2702 to 3929 Hz at the centroid with 54 to 72 per
cent of its energy under 1.5 kHz. The indoor floors are 824 to 1907 Hz and 62
to 89 per cent; gravel is 4043 to 4761 Hz and 12 to 19. So it is a footfall
with a lot of grass on top of it, which is what grass is, and it is nowhere
near the gravel it replaced. **That is the measurement and not the judgement.**
The thing that was wrong with the two sets before these was that they were
textures with a pitch rather than footfalls, and the measurement is only good
for catching that again.

## Where the water came from

Freesound rather than OpenGameArt, because none of the other three packs had
anything wet in it and OpenGameArt's water is splashes rather than steps. It
is Freesound's preview mp3 and not the original wav, which needs an account to
download. At 198 kbps mono 44.1 kHz that is one generation of mp3 on eight
tenths of a second of splash, and the pipeline above converts everything to
mono 44.1 kHz anyway. CC0 covers the preview as fully as the original.

Eight usable steps were in the recording and six are here: one had another
step 0.34 of a second behind it and one was too near the end to keep its
tail.

## Where the stone came from

The bridge's deck and the landing at its head, which until spec 0320 borrowed
the baths' tile and before that the field's grass. A bathhouse rings and a
slab two and a half thousand metres up in the open air does not, which spec
0319 wrote down as a thing standing in rather than a finding.

Eight steps are in kyles' recording and four are here: the last is a stride
and a half behind the one before it and reads as an arrival, and one of the
other three was dropped for measuring inside the tile's own band.

Measured on the same script as the grass, stone runs 1711 to 2393 Hz at the
centroid with 74 to 78 per cent of its energy under 1.5 kHz. The indoor floors
are 741 to 2220 Hz and 54 to 91 per cent, so it shares their column for the
share down low, which is what a hard floor is, and sits above all of them at
the centroid. The lowest stone file is above the highest tile file. Two other
CC0 sets were cut and measured first and both came out inside the indoor
band, which is the same fault the removed `stone` set had.

**Boards carries three rooms**, which is why it has six where the others have
four: the nook, the cellar and the stair. **There was an older `stone` set and
it is gone**: it was those three rooms, indoors, and it sounded like walking on
pebbles in a room with a wooden floor. The set above is not it, and it is not
for those rooms. It is the surface the old one was never asked about, which is
a flat slab with nothing over it.

## Where the tile came from

The baths, and the same complaint as the carpet: it was four of Owlish
Media's steps picked for sounding reverberant, on a pack recorded indoors on
something else. It measured 948 to 1554 Hz with 71 to 89 per cent under 1.5
kHz, which is the boards' own band, so the two hard floors in the building
were telling you nothing apart.

The four here are 1473 to 1961 Hz and 53 to 69 per cent. Brighter than the
boards and with a good deal less of the step down low, which is what a hard
glazed floor is, and the room is in them: a recording made in a tiled
bathroom, so the tail of each step is the room ringing rather than anything
added here. They fall to a tenth in 10 to 70 ms.

**Four sets were cut and measured.** Sneakers on tile at a slow pace came
out dry, 1639 to 2929 Hz and falling in 4 to 8 ms, which is a tiled floor in
a room with soft furnishings. Soft soled shoes ran 1766 to 4308, one of the
six up in the gravel. A marble hall came out at 698 to 879 Hz with 88 to 94
per cent under 1.5 kHz, duller than the carpet below, which is the same trap
the muffled carpet was: the title says the surface and the measurement says
the recording.

## Where the carpet came from

The hall, which is the most walked floor in the building. Until spec 0321 it
was four of Owlish Media's hard-floor steps, picked for being the dullest of
what that pack had, and this file said so in writing.

What was wrong with them is not that they were bright. It is that they did
not agree with each other: 880 to 2220 Hz at the centroid with 54 to 91 per
cent of the energy under 1.5 kHz, which is four surfaces rather than four
steps on one. The new four run 668 to 1239 Hz and 86 to 91 per cent.

Carpet does not separate from the other indoor floors on those numbers and
should not be expected to. Boards are 741 to 1504 Hz and 70 to 90 per cent,
tile 948 to 1554 and 71 to 89. Carpet sits at the dull end of the same band:
every file of it is above 86 per cent where the hard floors fall to 70, and
its brightest is duller than the brightest of either. A shift, not a gap,
which is what carpet over boards in the same room is.

**The set that measured furthest from the hard floors is not the one here.**
[Muffled Steps On Carpet](https://freesound.org/s/353264/) came out at 239 to
464 Hz with 91 to 97 per cent under 1.5 kHz, far below anything else in the
building, and it is wrong. Its crest factor, the peak over the whole file's
RMS, is 2.3: there is no strike in it, which is what you get listening to
somebody walk through a ceiling rather than walking yourself. Every other
footstep in here is 5 to 15 and the four below are 9.8 to 15.1. A number that
goes the right way can still be the wrong number.

Four of the six usable steps in rsellick's recording, picked for spread.
Eight more in it are too close behind the step before to cut at 0.32.
