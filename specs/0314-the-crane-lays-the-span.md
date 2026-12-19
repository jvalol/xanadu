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

### Verified by hand

- Answer a room, walk up, and lay the span. The deck winds out while you
  watch it, which is what `winding` was always for and what nobody has ever
  been standing in the right place to see.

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
