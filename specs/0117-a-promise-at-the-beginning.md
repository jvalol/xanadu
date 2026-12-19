# 0117 A promise at the beginning

**Status:** implemented
**Date:** 2026-11-17

## Goal

Bifröst is visible from the first minute, unfinished, reaching out over the
field and stopping in mid-air. Each question the building asks adds a span.
Finishing the trail finishes the bridge.

## Why

Jake, 2026-11-17: the concept of a trail in its current form is weak, there
needs to be a mission or goal. Asked which way to take it, he said a promise
at the beginning is better.

**The cause is in spec 0036's own rules.** It forbids a checklist and it
forbids letting anybody who missed the trail know it is there. Those two
protect the rooms and they are right. Together they also remove the one
thing a goal needs, which is knowing you have one, so what was left was five
things you would do anyway and a bridge appearing at the end for reasons you
cannot connect to anything you did.

**A half-built bridge is not a sign.** 0036's worry was a clue saying GO
LEFT. This is spec 0020's worn lane at the scale of the building: a thing
that is, rather than a thing that tells. Nobody has to be told the rule to
want the far end, and somebody who never works it out has still spent the
whole time looking at a strange unfinished thing on the skyline, which is
more than the secret they never knew about gave them.

## The thing that decides the whole of it

**`shows` becomes `reach`.** Today `bridge::shows(trail)` is all five
questions or nothing, and `landing`, `piers`, `parapet_runs`, `treads` and
`carries` each ask it and return nothing. One predicate becomes one
fraction, and every one of those asks it instead, so there is one account of
how far the bridge has got rather than six.

**The foot is always there.** `reach` is `(given + 1) / (Asked::every() + 1)`
rather than `given / every`, because a bridge that is nothing until the
first question is answered is not a promise, it is the same surprise moved
one step earlier. At nothing given it is a sixth of the run, which at
`RUN` 100 and `RISE` 26 is a stub standing about four metres out of the
field: enough to see from the garden, not enough to read as a way anywhere.

## Behavior

- The bridge is drawn whenever the field is, at every count including none.
- Five questions and six states, so a span is a fifth of what is left after
  the foot. `high(along)` is unchanged and still the one curve: what moves
  is where the deck stops, not its shape.
- **It grows rather than appears.** The garden's lanterns wind up over a
  long minute rather than switching, per spec 0019, and the carving on the
  bridge already breathes for the same reason. A span that popped would be
  a notification. A span that takes a few seconds is the building doing
  something. You will usually be in another room when a question is
  answered, and that is fine: you find it longer next time you look.
- **The cut end is a cut end.** No parapet across it, no rail. You can walk
  up what exists and run out of bridge, and the drop at the end is real.
  That is the want made physical and it is the whole point of the shape.
  Jake, 2026-11-17, asked about exactly this: the fall makes sense.

  **Amended 2026-12-18**, in the section at the foot of this spec: the drop
  is still real and there is still no rail, but the deck holds you at its
  end rather than running out from under you. The rise was 26 metres when
  the line above was written and is 2600 now.

  **Amended again 2026-12-19**, in the last section of this spec: the head
  of the work has a landing on it, walled on three sides, and the hold
  above is gone because the wall does that job standing up. The cut face
  is still a cut face when you look at it from outside.
- `carries` carries you up the spans that exist and no further.
- Nothing inside any room changes. The bridge is in the field.

## Its edge was sampled once a wave

2026-11-28. `bank_rim` wobbles the bank's edge with four sines, the
quickest at 9.1 radians a metre, which is a wave 0.69 metres long.
`BANK_ALONG` was forty steps over the bank's own stretch, so the surface
read that edge every 0.48 metres: barely once a cycle. Neighbouring steps
took their spread from opposite sides of the wave, the bank zigzagged in
plan, and faceted normals off a zigzag swing hard. Against a low sun every
other facet blew out and the bank wore pale plates laid up its slope.

**Found by painting it.** Four guesses missed — the surface's own ripple,
the section's resolution, the loose stones lying on it, the angle of the
slope — and each cost a build and a look. Painting the bank bright red
settled it in one: the plates went pale red, so they were the bank and not
anything lying on it, and their boundaries were its along-steps.

A hundred and twenty steps is 0.16 metres, four samples to the shortest
wave, and it costs nothing: this is one mesh built twice a run.

**It took a change that was reverted to make it visible.** The bank was
briefly banked up against the deck's side, which turned its flank towards
the sun; that is gone, per spec 0054, and at the height the bank actually
stands these plates were not something Jake would have seen. The
under-sampling was real either way.

## The stones lie on the bank

Turned about their own up alone, the loose stones kept a level top however
steep the ground under them. On a flat bed that is right and on a slope it
is not: a level face is the one that catches a low sun, and two hundred of
them read as plates. Each is now tipped onto the bank it sits in, off
`bank_up`, and spun on that. `bank_up` is worked off `bank_at` rather than
written out, which is the only way it stays a normal to the thing it is a
normal to.

## The bed is stone and not a picture of stone

2026-11-28. Jake, looking at the bank close up: the quads for the rock are
large, they could be much more refined to give a much more realistic
texture, and if we succeed it could be applicable in a lot of places.

The quads were not the thing to refine. The bank was `garden::granite`, one
grey mottled fine, laid on a surface whose normals are the mesh's: a flat
sheet with noise painted on it, and no amount of cutting it finer puts a
stone in it. What makes stone read is the light moving over it, which is
the engine's spec 0110, built for the village's street and used by nothing
else.

So the bank has a bed of its own. `stone_field` sows 2600 stones into a
tile of `BANK_STONE` metres at 1024 texels, each one 35 to 105 millimetres
across, given a length and a turn so the bed is a jumble of angles rather
than a tray of eggs, and sown across the border by taking the remainder so
the tile repeats without a seam. `ballast` reads that field as colour and
`ballast_bumps` reads it as shape, so the stone that is lit as proud is the
stone that is coloured.

**Darkened where it is low, as well as bent.** A normal map alone lights a
bed of one grey and the eye reads a grey sheet with lighting on it. The
cracks between the stones carry their own shade in the picture, and each
stone has a tone of its own, which is what a tipped load looks like.

**It reads up close and flattens with the mips**, which spec 0110 says to
expect: the far end of the bed is lit as the surface it is. The albedo
keeps the stones there, so what is lost is the part that moves when the sun
does.

## Acceptance criteria

- With nothing given, the bridge is drawn and its deck stops a sixth of the
  way along. — `bridge::tests::the_foot_is_there_before_anything_is_asked`
- Each question given puts the end one span further out, and five puts it at
  the top. — `bridge::tests::a_question_adds_a_span`
- What holds you up stops where what is drawn stops, so there is no
  invisible deck past the end. — `bridge::tests::you_cannot_walk_past_the_end`
- And no gap the other way: every drawn piece has tread under it. —
  `bridge::tests::every_piece_drawn_can_be_stood_on`
- The foot never moves when a span is added, since only the far end grows. —
  `bridge::tests::it_grows_from_the_far_end`
- One account of how far it has got: a question given puts the end one span
  further out, and the foot never moves. —
  `bridge::tests::a_question_adds_a_span` and
  `bridge::tests::it_grows_from_the_far_end`

  **This said that nothing asks `Asked` directly but `reach`, and spec 0118
  made that false on purpose.** `bridge::still_held` reads the list to find
  the first question not given, and `bridge::span_colours` reads it in the
  order it was given. Neither is counting how far the bridge has got, which
  is what the rule was about; both are asking what the trail says, which is
  a different question and is the whole of what 0118 is for.

### Verified by hand

- It can be seen from the garden at nothing given, and reads as a thing
  rather than as scenery. — stand at the garden's west opening and look.
- ~~The drop off the cut end is a fall worth having rather than an
  annoyance. — walk up an unfinished bridge and off it.~~ Struck
  2026-12-18, and it is the line that aged rather than one that was wrong:
  see the section below.

## Out of scope

**The surprise.** It is spent on purpose. Jake took that trade when he
chose the promise, and 0054's ending is now a completion rather than a
reveal.

**What is on the far side.** Still open, as 0036 left it, and this does not
touch it.

**The nook's and the baths' questions.** Five questions means five spans;
if a sixth is added the arithmetic follows `Asked::every()` and nothing
here is written down twice. Which act each of those rooms asks for is spec
0036's open question and is Jake's.

**A counter anywhere.** No panel, no ticks, no "3 of 5". The bridge is the
only thing that says how far you have got, and it says it by being that
long.

## Amended by 0305

The landing at the top still waits for the last span, for the reason
written above. What is at the top of it no longer does: spec 0305 draws
Asgard and its cloud from the first minute, on Jake's argument that
something up in the sky you cannot reach is a lure rather than the
ending given away. A way up to nothing is a worse offer than a way up to
a place you can already see.

## Amended 2026-12-18: the cut end holds you

Jake, having ridden up an unfinished bridge: *the last clip had me walk off
the bridge. and fall. there should be some way of handling ending the end of
the bridge when it's not complete better than that.*

**The fall was chosen, and it was chosen at a rise of 26 metres.** The
behaviour above is this spec's own, in his words, and at `RISE` 26 the cut
end at the first span stood about four metres out of the field: stepping off
it was a hop into grass. Spec 0296 then took the rise to 2600 so that
Valhalla would be among the stars. Nobody came back to this line. At half the
run the cut end is 976 metres up, and `walk::FALL` is 22 a second both as
the gathering and as the fastest you fall, so the drop off it is about
three quarters of a minute of holding nothing followed by the walk back out
to the foot. That is the exact chore spec 0296 refused when it made the deck
ridden rather than walked.

**And it was not a step he took.** The ride has clamped at the cut end since
0296, so that nobody is handed out over the air; it clamped to `far` and no
further. Every position on the deck makes a round trip through the globe
between frames, per spec 0136: `ride` answers in the flat frame, `main` puts
it back on the ball, and the next frame flattens it again. That trip costs
about three quarters of a millimetre, which read as a share of the run is six
hundredths of a millionth, and `on_the_deck` answers nothing past `far`. So
the ride let go of you on the frame you arrived at the end, at `along`
0.500000060 of 0.5, and you fell without pressing anything. His quit pose is
that place: he quit at `-826.64,893`, and the cut end at half the run,
placed on the globe, is `-826.6476, 893.3645`.

So the ride stops `bridge::STANDS_BACK` short of a cut end, which is a body's
radius: the distance at which you are standing on the deck rather than with
your middle over its last edge. At the steepest part of the run that is half
a metre of rise out of 2600, so there is nothing to see. It is the cut end
only; a whole bridge is still handed to the landing at the top.

**The drop is still there and there is still no rail.** You can jump off the
end if you want to, which is a thing you chose. What is gone is arriving at
the end of the bridge and being dropped by it.

### Acceptance criteria

- Riding a cut deck at full push for thirty seconds arrives at the end and
  stays there, driven through the same `placed` and `flattened` round trip
  the game drives it through, at every reach the deck can stop at. —
  `bridge::tests::the_ride_sets_you_down_on_the_landing_at_the_head`
- And a whole bridge is still handed over at the top rather than held short
  of it. — `bridge::tests::nothing_rides_you_past_the_end`

  **The first of those was `the_ride_holds_you_at_a_cut_end` and the hold
  it tested is gone**, replaced by the landing below. What it asked is
  still asked, by the same walk at the same reaches: the ride lets go, and
  where it lets go of you is a floor.

## Amended 2026-12-19: a landing at the head of the work

Jake, having ridden up an unfinished bridge twice more: *there should be
something at the end of the incomplete bridge, i don't know if it should be
a rail. open to suggestions, but if you look at my last run it can be
confusing at the top of the incomplete bridge.* Then, of the next run:
*my last run is even more confusing at the top.*

**It is not the fall any more, it is not knowing you have arrived.** His
first run reached the end at a third of the run and stood there eight
seconds, turning and pitching down to seventy-four degrees, which is a man
looking for the floor. The hold from the amendment above worked and he did
not fall. The confusion is in the shape: at a third of the run the deck is
pitched 2.28 rise over run, so the way the bridge is going is sixty-six
degrees above the eyeline. Looking level at the end of it you see the deck
behind you and below you, and ahead of you nothing but sea and cloud. There
is no edge in the frame, no floor, and nothing saying the bridge stops here
rather than carrying on through the haze.

**The answer was already written in this repo.** `LEVELS_AT` says why the
finished deck flattens before its top: *it ends level. Arriving somewhere is
standing on it, and a deck still climbing at its last piece is a thing you
walk off the end of.* The finished bridge arrives at a landing ten metres by
seven with a parapet round it. The unfinished one arrived at a cut face at
up to seventy-seven degrees with nothing on it at all. The same argument
covers both, and for five of its six lengths the bridge was not getting it.

So `landing` is built at the head of the work rather than at the top of the
run, and `head(reaches, far)` is where that is. The slab laps back over the
deck's last tread, which is flat at the deck's height for its whole half
metre however steep the deck, so the lap sits flush at every reach. The
parapet stands on the south, the north and the west.

**Closed on the west until there is somewhere to go through it to.** The
finished landing's west side is two runs with `WAY_WIDE` between them,
which is spec 0055's threshold and the door to Valhalla. At a cut end there
is nothing on the other side, so the west side is one unbroken run. That is
the whole of the difference between the head of the work and the end of the
bridge, and it is the right one: a wall you can lean on and look over, with
the door in it once the building is finished.

**The ironwork waits for the span.** Piers, balusters and the rail on top of
the parapet are `parapet_runs`' and are still the finished landing's only. A
mason puts a railing up once the span is standing; a work in progress gets
the kerb. The cut face below the landing is unchanged, and from the field
the bridge still reads as a thing that stops in mid-air.

**`STANDS_BACK` is gone with it.** Holding the rider a body's radius short
of the lip was the 2026-12-18 fix, and a parapet does that job by being
there. Two halves of one guarantee is the arrangement where reverting either
one passes.

### Acceptance criteria

- The ride hands you over at the head at every reach, and where it hands you
  over is the landing's slab. —
  `bridge::tests::the_ride_sets_you_down_on_the_landing_at_the_head`
- Walking west off the head at every cut reach is stopped by the parapet
  rather than being a fall. —
  `bridge::tests::the_head_of_the_work_stops_you_walking_off_it`
- The way through the west parapet opens only when the building is done, and
  below that the west side is one unbroken run. —
  `bridge::tests::the_way_through_opens_only_when_the_building_is_done`
- One short still has no way through. —
  `bridge::tests::one_short_has_a_landing_with_no_way_through`

### Verified by hand

- Arriving at the head of a cut bridge reads as arriving somewhere. — ride
  up an unfinished bridge and look.

### What this cost to find

**`walked`, the test helper, rode a finished bridge whatever reach it was
asked about.** It calls `ride` with `reach(&done())` written into it, so a
body put down at the head of a deck reaching a sixth was picked up by a
whole deck's ride and carried thirty metres up the arc in four frames, at
four hundred metres a second, through every collider on the way. The walk
test failed at the lowest reach and passed at the other five, which reads
exactly like a geometry fault at low heights. It was an hour of looking at
the bridge. `walked_on` takes the reach now.
