# 0314 The crane lays the span

**Status:** implemented
**Date:** 2026-12-19

## Goal

Make the gantry at the head of the work a thing you use.

## Why

Jake, 2026-12-19, looking at what spec 0313 put there: *a crane and stone
suggest action is possible. what action is available and how would the user
know what it is.*

None was. The deck grew the moment a room gave up its answer, wherever you
happened to be standing, and the crane was scenery. A stopped lift is the
strongest promise a scene can make that you could finish it, so the first
cut of the head of the work was a worse lie than the grey slab it replaced.

## Behavior

A room answered earns a span. The span stands when you go up to the head of
the work and lay it.

`reach` is what the crane has laid rather than what the rooms have given.
Everything downstream of it reads the deck that is there, which is what it
always meant, so the change is in what fills it and nowhere else.

**The sling holds a stone exactly when a span is owed.** The thing that
invites a hand is only there when a hand would do something, and an empty
sling is the same sentence said the other way.

Looking at the gantry names it and says which of the two you are in: a
stone waiting, or the rooms still to answer. Enter lays it. That is the
same rule every other worked thing in this building follows, so nothing new
has to be learnt.

The trail's file remembers which spans are standing, as a word after the
name rather than a count: spec 0036 is plain that this file must never grow
a tally, and a mark says the same without counting anything.

## What this buys

The number you earned becomes an act you perform, at the one place in the
building where you can see what it buys. You come back to the head of the
work, and the bridge you have seen unfinished since the first minute gets
longer because you went up and made it longer.

## Acceptance criteria

- A question earns a span and does not lay it; laying it moves the deck by
  exactly one span. — `bridge::tests::a_question_adds_a_span`
- Spans are laid once each, in the order the rooms gave them. —
  `trail::tests::spans_are_laid_in_the_order_they_were_given`
- A laid span comes back laid out of the file. —
  `trail::tests::a_laid_span_comes_back_laid`
- The sling holds a stone only while a span is owed. —
  `bridge::tests::the_finished_bridge_has_no_work_standing_on_it`
- Standing in front of the gantry and pressing lays a span. —
  `tests::the_crane_lays_a_span_you_have_earned`
- The stone comes down while the span goes out, and rests on the deck at
  the end of it. —
  `bridge::tests::the_stone_comes_down_while_the_span_goes_out`
- A span is being laid for exactly as long as it is winding, and no
  longer. —
  `bridge::tests::a_span_is_being_laid_for_exactly_as_long_as_it_is_winding`
- The crane answers from where the whole machine is in frame, and not
  from further. —
  `bridge::tests::the_crane_carries_to_where_it_is_worth_looking_at`
- The spot the tour works it from both answers and rides the head. —
  `bridge::tests::the_spot_the_tour_works_the_crane_from_rides_the_head`
- A block of the stack still reads as a block with the crane behind it. —
  `tests::a_waiting_block_is_not_swallowed_by_the_crane_behind_it`

### Verified by hand

- Answer a room, walk up, and lay the span. The stone comes down past the
  parapet over the six seconds, and the plate says so while it does.

## 2026-12-21: the stone had nothing to do

The line above used to read that the deck winds out while you watch it,
*which is what `winding` was always for and what nobody has ever been
standing in the right place to see*. Nobody had seen it because it could
not be seen. Jake's own frames: a stone hanging at 0.9 seconds and empty
sky at 1.2 seconds later, with the only evidence that anything had
happened being to turn round and find the old deck behind you.

**The press spent the owing and `slung` asked after the owing.** It showed
a stone exactly while `owes` was more than nought, and `lay_one` takes
that to nought on the frame of the key, so the stone left before the span
had moved a metre. Six seconds of `winding` then ran with nothing attached
to them.

So the stone is given those seconds. It is held at the jib, and over the
wind it is paid out until it rests on the deck, with the fall lengthening
behind it. From the landing, which is the only place the crane can be
worked from, the parapet takes it as it passes, so what you see is a stone
going down over the edge, which is what a crane looks like doing this.

**Read off the two reaches rather than clocked again.** What the trail
owes and what the deck has arrived at are already two numbers for exactly
these six seconds, per spec 0119. `laying` is the difference between them
as a fraction of one span, clamped, so two earned and one laid reads as a
held stone rather than as one below the deck.

**The road it is laid for is further out than the stone is.** A span is
two hundred metres and the stone is 1.4 by 2.6; nothing here pretends
otherwise. What the gesture says is that the stone went down, and the
road runs out behind it, which is what the third plate says too.

## 2026-12-21: worked from where it reads

The reach was `room::REACH`, four metres, on the reasoning that a crane
you can work from the middle of the landing is a button on the scenery
and one you have to walk up to is a machine. True of a cabinet, a case
and a door. Wrong here, because four metres puts you under the jib: the
posts stand either side of you, the beam is overhead, and the only part
of the machine in frame is the stone, which at the press goes down out of
sight behind the parapet. The gantry is at its best from about fourteen
metres back down the deck, with the posts, the beam, the jib, the stack
and the road all in one frame, and from there the key did nothing.

So `WORKED_FROM` is sixteen metres. Eight, fourteen and sixteen were
rendered to pick it: eight runs the posts off the top of the frame and
shows no road, fourteen has the posts, the beam, the jib, the stack and
the road all in one frame, sixteen is that shot smaller. Sixteen is the
reach so the plate is already up when you stop at fourteen.

**And the tour's spot is the landing's own middle, not that reach
halved.** It was `WORKED_FROM / 2`, which at four metres sat on the
landing and at sixteen sat eight metres out on the deck. The deck does
not ride the head: `rides_with_the_head` carries what is on the slab, so
the walk pressed, the landing left without it, and the trail never
reached the watchman. Two questions that only ever happened to have
similar answers, which is how `the_trail_walks_itself_to_heimdall`
caught it.

**A human pressing it from fourteen metres back is not carried either**,
and that is the point rather than a fault: the deck behind the landing
stays where it is, so the road runs out ahead of you instead of taking
you with it.

**Measured in the bridge's own frame.** `worked` used to carry its box
out to where the landing rides and read it square in the world. That
answers correctly about what you are pointing at and wrongly about how
far away it is: `world::placed` wraps this flat plan onto a globe, and
out at the bridge that stretches a distance by about a sixth. Fourteen
metres of deck measured as sixteen, which is how a reach of sixteen
refused a stone fourteen metres in front of it. `read` next door already
worked in the flat frame, so the two reaches can now be compared with
each other.

**And the stack is asked about first.** The crane's sight box is one box
round the whole frame, eight metres deep and five tall, and the waiting
blocks stand between you and it. At four metres that never came up; at
sixteen, a block you were pointing at answered as the gantry behind it. A
block is only read from within arm's length, so whatever is in the ray at
that range is the nearer of the two.

## Out of scope

**Winding the crane rather than pressing it.** The arrows work a toy and
this takes a press, which is what a door, a case and a cabinet take. A
winch you have to crank is a better scene and a worse control, and the
question here was whether the action exists at all.

**Telling you a span is owed while you are somewhere else.** Spec 0036
refuses a panel of ticks and this would be one with a different face. The
crane holds a stone or it does not, and that is read by going there.

## Copy

The gantry's name and its two lines are drafted and carry `[COPY - Jake]`.
