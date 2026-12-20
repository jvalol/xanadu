# 0118 The stone says what is left

**Status:** implemented
**Date:** 2026-11-18

## Goal

Jake, 2026-11-18, after reading the trail back: there is no way for a user to
know how to complete the bridge, hints would be good. Asked which of two he
wanted, he took both.

Spec 0117 put the unfinished bridge in front of you from the first minute, and
that is the whole of what the building currently tells you: there is a thing,
it is not done. What it has never said is what would finish it. Six questions
are asked in six rooms and nothing anywhere connects any of them to the gap in
the sky.

## What this must not become

Spec 0036 rules out most of what "hint" usually means, and those rules stand:

- **No panel of ticks and no "4 of 7".** A count is a checklist with the
  numerals filed off.
- **No signposting.** A clue that says GO LEFT is a sign.
- **Nobody who never finds the trail may be able to tell it is there.**

The model 0036 gives instead is spec 0020's worn lane in the carpet: a thing
that happened rather than a thing somebody put up. Both halves of this are
built to that.

## Behavior

### The stone stands from the beginning

`bridge::runestone` returns the stone only once `whole(trail)`, so today the
one object out there that says what any of this is arrives after you no longer
need telling. It stands from the first minute instead, like the deck.

This is the argument `shades` already made for the clearing in the trees, one
object along: a stone that appears the moment somebody finishes the building is
a stone popping into existence, which is worse to watch than a stone that was
always there. Spec 0117 made the same call about the deck's foot.

The loose rubble in its footing follows it, for the same reason.

### Its face says what is still held

The carved face carries the rune ribbon and the name. Under the name it now
carries one more line: what the building is still holding, named one at a time.

- **One, never a list.** The first station in `Asked::every` order that has not
  been given. When every one has been given it says nothing more, and the stone
  is the stone it was.
- **In the voice of the thing undone, never an instruction.** "The water has
  not had you" is a fact about the building. "Swim in the baths" is a sign.
  Each line is drafted copy and carries `[COPY - Jake]` until Jake has read it.
- **Recut rather than hung.** `Renderer::write_texture` replaces the face's
  contents in place, so this is one carved face as it was, and not the second
  plate that spec 0054 spent a change getting rid of. It is recut when the
  trail changes and at no other time, which over a whole run is six times.

Nobody who never walks out past the garden's west wall ever sees it. The rule
about not being able to tell the trail is there survives, because the stone is
already out there and already saying this is Bifröst.

### Each span carries the room that paid for it

`Trail` records what was given **in the order it was given**, and nothing has
ever read that order. The bridge's kerbs do now: the piece of kerb over span
`k` takes the colour of the room that gave the `k`th answer.

- **The kerbs and not the deck.** Bifröst is a rainbow. A span of it in
  mahogany is not a rainbow bridge, and the deck is the one surface here that
  cannot carry this. The kerb is already a row of separate pieces down either
  side, already drawn in one flat colour, and is the thing you look along for
  the whole climb.
- **The first span is nobody's.** It is there before anything is answered, per
  spec 0117, so it keeps the kerb's own colour.
- **What it teaches.** Answer the cellar and a span of cellar-coloured kerb
  appears. You are not told the rule; you watch it happen twice and you have
  it. From then on the bridge is a record of your own walk in the order you
  walked it, which is the worn lane in the carpet at a hundred metres.

Between them the two halves answer the question without a checklist: the gap
says how many are left and the stone says which one is next.

### And a joint between one span and the next

2026-11-28. Jake, looking up the finished bridge: switching from orange to
blue and back as you go up seems arbitrary. Asked what the bands were, he
had it straight away: countable because they represent each step of the
trail. They do, five answers and the dark one at the foot that was there
before any of them, and a count wants edges.

Walked mid-trail the bands have edges for free, since the end of the colour
is the end of the bridge. Finished, five mid-tones abut and there is nothing
to count. So `JOINT` is a metre of the bar's own colour at every boundary,
which is the colour the span at the foot wears, so the joints and that first
span are one thing and the bar reads as a bar with colours laid along it.

### A stop of the spectrum each, and not the room's own material

Same morning, after the joints. Jake: I don't think a colour from each
room reads as intended, they can be independent of the room, just colours
of the rainbow, the extremes of the visible spectrum and everything
between.

The rule above was that a station wears the colour of the thing you did it
to, so that nothing on the bridge is a second opinion about what a room
looks like. What that produces is four warm browns and a teal, because
four of these five rooms are furnished in wood, stone and sunlight. Lifted
to one brightness they came out (0.78, 0.46, 0.27), (0.78, 0.56, 0.41),
(0.78, 0.77, 0.72) and (0.78, 0.69, 0.56): one pale warm said four ways,
and no joint can rescue a count of five that has three of the same colour
in it.

The five are five stops of `bridge::spectrum` now, spread end to end, red
for the first station in `Asked::every()` and violet for the last. What a
span says is which room and no longer what that room is made of.

**The record survives whole**, which is the thing this change had to not
break. A station's colour is the station's; which colour stands where up
the bridge is still the order you walked in, so
`the_kerbs_are_a_record_of_your_own_walk` holds unchanged.

**One spectrum in this building.** `spectrum` came out of `rainbow`, so
the deck lays the same seven across the road that the kerb hands five of
to the rooms. They are one rainbow rather than two that happen to agree:
change `COLOURS` and both move.

**And the test is what the old rule failed.** Three of the five were
within a tenth of each other in every channel and every test passed.
`no_two_stations_wear_the_same_colour` asserts the five are a third apart
in sum, and that the trail's first and last stand at the spectrum's own
ends.

**And the gradient this spec said it did not have.** "Whole slots, never a
gradient" was the requirement and one sweep with the slot written into each
vertex is not that: the quad between the last vertex of one span and the
first of the next has its `u` running from one slot's middle to the other's,
which walks the strip through whatever lies between. Two metres of fade at
every boundary, five times up the climb. The kerb is swept a run at a time
now, a run being a span or a joint, and nothing is shared across a boundary,
so the change is where the change is.

## The game opens in front of it, 2026-12-17

The stone has stood out in the field from the first minute since this spec,
and the game opened indoors with its back to it, in the hall's doorway, where
the building says what it has (twelve cabinets) and nothing about what it is
for. Jake: *instead of starting in the arcade start in front of the stone that
gives clues to where the trail ends: valhalla.*

So a plain run now opens five and a half metres off the stone's carved face
and two and a half aside, looking up at the top of the band. What is in that
frame is the stone saying BIFROST in runes, the ledger slab at its foot with
the one line the building is still holding, the bridge's own stub of rainbow
in the sky to the left, and the lit building behind your shoulder. Nothing
was added to the world for it; it is where you are put.

**This overrides spec 0036's hiding rule**, which says somebody who never
finds the trail should not be able to tell it is there. Opening on the stone
that names the trail's end is the plain opposite of that. Jake, asked which
gave: *0118 wins.* 0036 carries the reversal and what survives of the rule,
which is that where the trail goes and what it asks stay unmarked.

The place is the stone's own landmark, so `--go stone` and a fresh run stand
together. `R` still returns you to the doorway, which is a way out of being
stuck inside and not an opening.

**Eight tests took the opening as "indoors by default"**, which is the part of
this worth writing down: one asked for the map the hall draws, one for the
keys the hall offers, one measured a mouse turn against a yaw of nought, and
`walk_through`'s routes are all written from the doorway. Each says where it
stands now.

## The lines sit on the part you can read, 2026-12-17

Jake, with a shot from the opening pose: *lots of space above the text and
very little below it.*

The slab is set into the heap, and the near end of it is inside: the face
goes under `mound_high` about four fifths of the way along. The picture is
laid on the slab corner to corner, so the fifth that is buried is still
part of the picture, and a block centred on the picture is not centred on
what shows. Five rows centred that way put the last row a tenth of the
slab *below* where the gravel starts, which is why a finished trail showed
four lines and a fresh one had its last line on the stone's edge.

`ledger_shows` walks the face in from the far edge, asks `mound_high` where
it goes under, and takes `LEDGER_CLEARS` off that for the rubble, which
stands proud of the surface it sits on. The rows are centred in what is
left. Nothing about an entry's own place has changed: the block is still
laid out for all five however many are written, so an entry already on the
stone does not move when the next one lands.

 — `bridge::tests::every_line_of_the_ledger_lies_on_stone_you_can_read`

## Acceptance criteria

- The game opens in front of the stone, far enough back to see it and looking
  at it. — `tests::the_game_opens_in_front_of_the_stone`
- The stone and its footing are there before anything has been answered. —
  `bridge::tests::the_stone_stands_before_the_first_answer`
- The face names the first station not given, and names nothing once every one
  has been. — `bridge::tests::the_stone_names_what_is_still_held`
- Every station has a line of its own, checked inside the test above rather
  than in `says`, a line being nothing without the station it belongs to.
- It names what is left and not what was last done, which is the one a
  `given().last()` would pass. —
  `bridge::tests::it_names_what_is_left_and_not_what_was_last_done`
- A kerb piece takes the colour of the room that gave that span, in the order
  given. — `bridge::tests::a_span_wears_the_room_that_paid_for_it`
- The spans divide the deck that is standing, so the drawn rail runs the
  whole of it at every stage and not `reach` of it. —
  `bridge::tests::the_rail_runs_the_deck_at_every_stage`
- The bar is capped where the bar stops, which is the head of the deck and
  not `reach` of the way there. —
  `bridge::tests::the_bar_is_capped_where_it_ends`
- The first span wears nobody's colour. — `bridge::tests::the_first_span_is_nobodys`
- The spans are counted: no triangle of the kerb runs from one slot to
  another, and a joint of the bar's own colour stands at every boundary. —
  `bridge::tests::the_spans_are_counted_and_not_blended`
- No two stations wear the same colour, and the trail's two ends wear the
  spectrum's. — `bridge::tests::no_two_stations_wear_the_same_colour`
- Two runs that answer the same rooms in different orders paint the kerbs
  differently. — `bridge::tests::the_kerbs_are_a_record_of_your_own_walk`
- There is a slot in the strip for every span the deck grows in. —
  `bridge::tests::there_is_a_slot_for_every_span`
- Nothing is asked for in a room that is shut. — Spec 0301's five all
  stand in rooms a run that has answered nothing can walk into, so this
  is no longer an order to hold and is a place to hold instead. —
  `trail::tests::nothing_is_asked_for_in_a_room_that_is_shut`
- The cube counts only when it went round and came back by hand. —
  `kociemba::tests::the_cube_has_to_go_round_and_come_back`

### Verified by hand

- The line is readable from where you stand at the foot. — run the arcade,
  walk out to the stone, read it.
- The kerb colours read as rooms rather than as a progress bar from halfway up
  the climb. — run the arcade with a part-given trail and look along the deck.
  **At walking height and not from the air**: the colours were measured
  arriving correctly down the whole ribbon while being invisible from a
  hundred metres up, a kerb at that distance being two pixels. They were also
  lifted to one brightness to get there, the rooms' own materials running from
  (10, 10, 25) to (26, 31, 42) out of 255 when taken straight.

## Out of scope

**Saying which room a colour belongs to.** Nothing names the mapping. You learn
it by doing a room and watching a span arrive, or you never learn it and the
bridge is a bridge with coloured kerbs.

**Heimdall.** He still asks nothing, per spec 0063. Whether the end of the
trail should want something from you is a separate question and a better one.

**The order the stations are asked in**, which was out of scope for about two
minutes. The stone reads `Asked::every` order and nobody had designed that
order, so the first thing it would ever have named was riding to the sun,
which happens inside the room `GotBehindTheWall` was about. It was a curve
after that, with two orderings the building itself fixed. Spec 0301's five
are not behind each other at all, so the order is taste and what is held
instead is that no station stands in a room that is shut:
`trail::tests::nothing_is_asked_for_in_a_room_that_is_shut`.

**Making the tesseract intelligible.** It came out of the requirements on the
same day, Jake not being able to write a line for it he understood himself.
The room is spec 0021's and the work on it is that spec's. What this one
records is that three lines were tried and the one that would have worked is
about the shape changing rather than about the other five.
