# 0405 A seated body stands on the floor

**Status:** implemented
**Date:** 2026-12-31

## Goal

Somebody on the hall's bench has two boots on the floor and no part of
them inside the plank.

## Behavior

Jake, on a clip of the same figure: *the figure's feet disappear and
the legs go through the bench while sitting.* Three faults, each one
hiding the next.

### A foot is on the end of a leg

The draw put the foot at `people::ankle`, which walks the two bones
from a hip of its own, and only ever asked it while somebody was
walking. Standing or sitting it fell to a pair of noughts, which is
the body's own feet on the ground under its middle. Standing that is
where a foot belongs and nobody ever saw it. Sitting, the leg is out
in front: measured at Jake's camera, the shin ended at 2600.268 and
19.288 in the hall's own frame and the boot was drawn at 2600.040 and
19.860, **572 millimetres behind the leg and 228 below it**, inside
the bench.

Two accounts of where a leg ends is the fault, not which of them was
right. The foot hangs off the shin the draw has just drawn, and
`ankle` is kept as the test's second opinion the way `valhalla::solid`
is.

That left one thing to tidy. The bob the hips ride on while walking is
a share of a leg's length and was going in unscaled, where every other
height the draw takes is multiplied by this build's own. It agreed
with `ankle` because `ankle` worked in the same canonical terms, so a
tall body's planted foot came out up to four millimetres off the floor
and nothing could see it while the foot was somewhere else anyway.

### The hip the legs hang off is not the seat

`gesture::sitting` picks the thigh's angle so the shin reaches the
floor. `people::sat_at` decides how far the body drops to sit. Each
was right about its own half and they were measuring from different
hips: the gesture from the plank, the lift from the backside that
rests on it, `LEG_TALL - TORSO_FROM` apart. Fifteen centimetres of hip
that the legs knew nothing about, plus the thigh's own shortening, is
**228 millimetres of foot in the air**.

`people::hips_sat` is that height, named once, and both read it.

`sat_at` used to take the lowest of the torso's foot and the two
thighs. The thigh is only ever the lowest when it slopes down to the
knee, and a thigh that slopes down to the knee has its low end out
past the bench's front edge with nothing under it: asking it lifted
the whole body so that the *knee* rested on the plank, which is the
other half of what held the feet up. It rests on the backside and
nothing else. Where the thigh is over the plank is `SITS_BACK`, which
is a question about the bench.

The seated fidget took 0.12 off the knee on the same beat it lifted
the hip, which is a shin swung forward off a thigh already coming up:
together they carried that boot **96 millimetres** off the floor and
held it there for a second and a half. The knee answers to the floor
now, for whatever the thigh is doing: given a hip, there is one bend
that puts the sole down, and `plant` is it. The shift moves the hip
the other way for the same reason, because a thigh lifted past level
is a leg that cannot reach the ground at any knee.

### A body on a bench does not turn on the spot

A stop turns a body in over its first second and out over its last,
which is right for a body on its feet. A seated body's feet are out
in front of it, so eighty degrees about its own middle sweeps both
shins through the plank: measured **256 millimetres** in. It faces
the way the bench does, for the whole of the stay.

### Where somebody sits on a bench this high

A knee has to come out a shin's height off the floor. The steading's
bench is 0.52 where a shin is 0.447, so a seated thigh slopes *down*
to the knee by about 26 degrees, and its underside crosses the plank's
own top **71 millimetres** along from the hip on the build it happens
soonest for, 44 with the fidget on it. A body sat 0.26 back therefore
had the next 190 millimetres of both thighs inside the bench, and the
test that should have said so was reading the seat as a plane that
goes on for ever rather than as the box it is.

`people::SITS_BACK` is 0.035 and it is a perch, which is what a bench
above your own knee is: sit back on one and your feet leave the floor,
sit where your feet reach and you are on the lip. Lowering the plank
barely moves it — at 0.42 the thigh still only clears 0.17 — so this
is the model's proportions and not the bench's height.

## Acceptance criteria

- No part of a seated body — torso, both legs, both boots, both arms —
  is inside the bench, over 200 builds and the whole of the gesture. —
  `people::tests::a_seated_body_is_on_the_bench_and_not_in_it`
- A seated sole is on the floor with the drop the drawing actually
  uses under it. —
  `people::tests::a_seated_sole_is_on_the_floor`
- And the gesture alone puts it there on any seat, through the whole
  stay. — `gesture::tests::a_seated_foot_reaches_the_floor`
- Nobody sitting at a stop turns while they sit, read off the hall's
  own rounds. — `people::tests::nobody_turns_while_they_are_sitting_down`
- A planted foot is on the floor whatever the build, and the two bones
  agree with `people::ankle`. —
  `people::tests::a_planted_foot_is_on_the_floor_whatever_the_build`
- The seated figure still moves. —
  `gesture::tests::nobody_sitting_is_actually_still`
- The cloak still rests clear of the plank. —
  `people::tests::a_seated_cloak_does_not_hang_through_the_bench`
