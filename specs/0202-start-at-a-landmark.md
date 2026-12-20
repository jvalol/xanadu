# 0202 Start at a landmark

**Status:** implemented
**Date:** 2026-12-08

## Goal

`./stand pool` opens the building standing in the pool, and a landmark
cannot go stale when the thing it names moves.

## Why there is anything to fix

Jake, 2026-12-08: *make a command so i can start in any notable landmark,
like the pool*, and then *and keep it in sync as landmarks get added*.

The second half is the whole of the problem. `./stand` already turns a word
into a frame: `./poses` keeps the seven numbers somebody read off a
screenshot, and `./stand far` stands in that frame again. Seven kept numbers
are a second account of where a thing is. Spec 0201 moved the pool twice in
one afternoon, first from eight by five to fifty by twenty five and then
four and a half metres down, and a kept pose would have pointed at the
ceiling once and at the floor once, both times without saying a word.

## Behavior

**Nothing in the list is a coordinate.** `landmark::all` works every place
out from the module that owns the thing it names: the pool off `spa::pool`,
the tub off `spa::tub`, the well off `spa::well`, the village off
`village::at` and `village::STREET_LONG`. A room moves and its landmark
moves with it.

**The rooms are taken whole from `rooms::shots`.** That list is already one
account of where each room is worth standing, already worked out from each
room's geometry, and already held by `rooms::tests` to standing inside the
room it names. Reading it rather than copying it is what makes a room added
there a landmark here. Two of its entries carry no pose and are named rather
than skipped quietly: the hall, whose staged picture is worked out from a
cabinet, and the tesseract, which is nowhere in the building's coordinates
at all. The hall gets a landmark of its own off `room::Room::doorway`, which
is where the game already starts you.

**What a hand-written entry is still for** is a place inside a room, which
has no picture of its own: the pool is what Jake asked for by name and the
baths is the room it is in. Those are `pool`, `tub`, `sauna`, `well` and
`village`, one line of geometry each.

**The pool puts you in the water.** Two metres is over your head and
`spa::afloat` is the plane that holds you at the surface, so the landmark is
the water rather than the deck beside it. The deck is `baths`.

**`--go <landmark>` on the binary, and `./stand <word>` reaches it.** A word
is looked for in `./poses` first and handed to the game if it is not there.
A pose and a landmark are different kinds of word and both are a place by
name, so they are one command rather than two: a pose is a frame somebody
kept, with a sky and an hour in it, and a landmark is a place the building
works out. The pose wins where a word is both, since a frame says more than
a place.

**It keeps the clock**, where `--pose` sets it. A landmark is somewhere to
start rather than a frame to reproduce, so the run opens on whatever day it
would have opened on.

**A word that names nothing stops before a window opens**, printing what it
would have taken. Read on the first frame instead, `--go pol` built the
whole building, opened it full screen and printed the list behind it.

**A landmark only reachable at the end answers the trail**, by the same
sentence `--screenshot` already uses: `done_already` reads `at_the_end` off
the landmark the way it reads it off the shot. Valhalla's hall on a fresh
game is a hall the bridge has not risen to.

**Except the bridge, amended 2026-12-19.** Jake: *take the at_the_end
flag off the bridge landmark.* It came off the shot with the rest of the
pose, so a bare `--go bridge` answered the trail before the window opened
and built the finished arc whatever the run had reached. The word could
not show you the bridge you were actually building, which is the one
thing somebody standing in front of it wants to see.

The foot has stood from the first minute since spec 0054 and a span
arrives per answer, so there is always a bridge to go to: a fresh game
puts you in front of the first span. The shot keeps the flag, because a
photograph of a bridge that stops in the air is what spec 0135 put it
there for. Both halves of this split, the aim and the flag, are the same
observation, which is that the picture is taken at the end and the word
is not.

**The bridge is looked at wherever it has reached, added 2026-12-19.**
Jake: *fix the bridge landmark aim.* The landmark took its pose off
`rooms::shots`, and that shot is a picture taken at the end: it stands
sixteen metres back along the way out of the garden and aims a third of
the way along the finished curve, 360 metres west and 433 up. At one span
the deck is 200 metres long and 33 high, so `--go bridge --spans 1` faced
empty sky with the whole of the work on the bottom edge of the frame.

So `all` takes how far the deck has come, and the bridge's entry is the
one that reads it. Everything else here is in a building that does not
grow; Bifröst does, and a word that stands you in front of it has to know
how much of it there is to look at.

Both poses come off `bridge::seen_from`, which holds `SEEN_FROM` and
`SEEN_AT` and takes the reach. The picture asks for the finished arc,
which is the answer it always gave, and the word asks with whatever
stands. Said once because they are one view of one thing: two accounts of
where to stand to see the bridge would have come apart the first time
either moved.

## Acceptance criteria

- A word names at most one place — `landmark::tests::no_two_landmarks_share_a_word`
- Every room with a picture can be started in by name — `landmark::tests::every_photographed_room_can_be_started_in`
- A word that names nothing comes back as nothing — `landmark::tests::an_unknown_word_names_nothing`
- You can stand in every one of them — `tests::you_can_stand_in_every_landmark`
- And `--go bridge` looks at the deck that stands, at every stage of it —
  `landmark::tests::the_bridge_is_looked_at_wherever_it_has_reached`
- And going to it does not answer the trail on the way, where going to
  the hall does —
  `landmark::tests::the_bridge_is_somewhere_to_go_before_the_trail_is_answered`

## Out of scope

**Which places are notable.** Sixteen of them, and the only argument for
the list is that it is every room with a picture plus the four things in the
baths and the village. The field, the trail's stone, the theatre and the
imaginarium are not in it, two of those because they are parked.

**The hour a landmark opens at.** The pond and the village are staged for
their pictures at a chosen hour and under a chosen sky, which `rooms::shots`
carries and this does not read. `./stand pond` on a fresh building is dawn
on day one, which is a storm.

**`./poses`.** It still holds frames by their seven numbers, which is right:
a frame somebody found a fault in is worth keeping exactly, weather and all.
Nothing here replaces it.
