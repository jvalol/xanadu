# 0119 The building answers back

**Status:** implemented
**Date:** 2026-11-20

## Goal

When a room gives up its answer, the building makes a sound, wherever you are
standing. And the runestone says what has been answered as well as what is
still held, so the trail can be read rather than only guessed at.

## Why

Jake, 2026-11-20, having ridden out to the sun: there should be some
indication one of the pieces of the trail was reached, and an indication
somewhere of what has and hasn't yet been done.

**It had happened and he could not tell.** Put back at the camera his
screenshot was taken from, the deck reaches three sixths along rather than
one: getting behind the wall and riding to the sun had both been recorded and
both had put a span up. Nothing was broken. What the building has never had is
a way of saying so.

The reason is where you are when it happens. Every one of the five questions
is answered deep inside a room, and the only thing that changes is a hundred
metres away in the field, through at least one wall. By the time you walk out
to look at it you have no earlier bridge to compare it against, so a bridge
half built looks exactly like a bridge.

**And the one object that does speak to you said nothing had happened.** Spec
0118's stone names the first station not given, which after the longest thing
in the building was still the first line it says at minute zero. A hint about
what is next is not a receipt for what is done, and the stone was carrying only
the first.

## What this must not become

The rules from specs 0036, 0117 and 0118 stand and none of this needs them
bent:

- **No panel of ticks and no "2 of 5".** The sound carries no number you can
  read off and the stone names stations one sentence at a time, in the voice it
  already uses.
- **No signposting.** Nothing here says where to go.
- **Nobody who never finds the trail may be able to tell it is there.** The
  stone is still out past the garden's west wall and nobody is sent to it. The
  sound is a sound the building makes, in a building that already thunders.

**And it is not a notification.** Spec 0117 ruled that out in as many words,
about a span that popped rather than grew. The line it was drawing is between
the building doing something and the game telling you something, and a sound
can be either: a bell with a flash on the screen is the second, and something
low that rolls through the place and that you could miss is the first. This is
written to be the first, which is why it is a note and not a chime, why it
takes as long as the span takes, and why nothing is drawn with it.

## Behavior

### The span winds in, which spec 0117 said and the code never did

`bridge::reach` is a step function of the trail and [`main.rs`] rebuilds the
deck, soffit, bank and kerbs in the single frame the count changes. 0117's own
words are that a span that popped would be a notification and that it should
take a few seconds, the way spec 0019's lanterns wind up, and `stations`' doc
already reasons about rounding "while a span winds in". That winding does not
exist.

- `Arcade` keeps the reach it is drawing and walks it toward `reach(&trail)`
  over `bridge::WINDS`, which is 6 seconds.
- **At one pace and not eased**, which is where this differs from everything
  else here that is wound rather than switched. The rest of it is a light
  coming up or a view swinging round, and those ease because that is what
  they do. A deck is laid, and a thing being laid goes at the speed it goes
  at. An eased span slides into place, which is a different thing happening.
- The meshes are rebuilt each frame that it moves and not otherwise, which is
  six seconds of rebuilds five times in a run.
- **Everything physical reads the walked value and not the trail.** This is
  the part that makes the criterion below true by construction rather than by
  a check: `carries`, `solid`, `landing` and the piers and balusters on it
  took a `&Trail` and worked the fraction out again, which is the second
  account of it that spec 0117 spent a change getting rid of. They take the
  fraction. A landing asked of the trail would stand in the air for six
  seconds at the end of a deck that had not arrived.
- **And `Arcade::new` works the drawn reach out from the trail**, rather than
  `load` doing it, so a run given `--done` has a bridge before it has a
  renderer. Seven walking tests and two pictures filled the trail after `new`
  and walked a stub.

### A note, wherever you are

- One low struck note with a long tail, made in `noise` beside the building's
  other sounds, played with `sound.play` the way thunder is. Mixed and not
  queued: the engine queues `play_at` and a room's voice ahead of it would land
  the note after the span had finished arriving.
- **Heard in every room, which is what separates it from thunder.** Spec 0016's
  thunder plays only under the sky on purpose. This one is about the building
  rather than about the weather, and it is heard indoors because indoors is
  where you always are when it fires.
- **It climbs.** The note for the `n`th span given is a step up from the one
  before it, five steps over the run. Nothing says how many are left and
  nothing needs to: the fifth note is the top of what you have been hearing,
  and somebody who has heard three knows roughly where they are without a
  numeral anywhere. It is one multiply off `trail::given().len()`.
- It runs as long as the span takes, so the sound and the thing it is about are
  one event.
- **Not Gjallarhorn.** Spec 0055 built the horn as the one thing in the myth
  that is only ever about to be used, held through the whole of the world's
  history and sounded once at the end. A horn blown five times on the way up is
  that spec undone.

### The stone says both

Spec 0118 gave the ledger slab at the stone's foot one line, for the first
station not given. It carries what has been answered as well, on five rows.

- **The same sentence with the negative taken out.** `says::still_held` is in
  one register, "nobody has done the thing yet", settled on 2026-11-18 after
  three lines were thrown out for sounding predatory. Its mirror is the same
  sentence about somebody who has, and that is the whole of the new copy: the
  cellar's "A book is a handle, and nobody has pulled it" becomes "A book was a
  handle, and somebody pulled it".
- **Which teaches the rule without stating it.** You read a line, you do the
  thing, you walk back out and the same line has flipped. Nothing anywhere says
  that is what the bridge is for.
- Given stations first, in the order they were given, which is the order the
  kerbs are already painted in and the only thing in `Trail` that means
  anything. Then the one still held, as now.
- When every one has been given the stone is the stone it was, per 0118, and
  the held line is gone while the given ones stay.
- Recut with `write_texture` when what it says changes and at no other time,
  which is what 0118 already does and is five times in a run.
- **Five rows, laid out for five however many are on it.** A block centred on
  what it holds would walk every entry down the stone each time one was added,
  and an entry already written is the one thing on a ledger that does not move.
  The row a held line is in is the row its entry lands in, which is what makes
  the line you read before doing the thing the line that has turned over when
  you walk back out.
- **One size for every row, which is the smallest any line could ever have.**
  `cut_in` takes a line down on its own to fit the face, so left to itself a
  short entry is cut half again as tall as a long one, and five entries at five
  sizes is not a ledger. Sized over every line the stone could ever say rather
  than over the ones on it today, or the type would change size as rows filled
  in.
- **And that costs the short lines their size.** One line had the slab to
  itself and the cellar's was cut at 3.2 centimetres; every row is now cut at
  what the longest has always had, which is 2.25 measured.
  Widening the slab to buy it back was tried and put straight back: the
  arithmetic said the footing would take 2.1 metres across and the picture said
  otherwise at once, a mound falling away from its middle, so the slab stood
  out past the rubble on both sides and read as a board laid on the grass,
  which is the thing `slab_at` was written to avoid. **What buys the size back
  is a shorter longest line**, and the longest is spec 0118's about the room
  you started in.

  **Spec 0342 reverses this, the copy having gone the other way.** The line
  about the sun was rewritten longer and took the whole stone down to 1.33
  centimetres, which is what sizing five rows by one sentence buys you. The
  size is held there and the long lines are broken over a second row, and the
  slab is widened with the bank under it rather than on its own.
- The picture goes from 1024 across to 1536, at the slab's own aspect, so a
  capital is twenty two pixels rather than thirteen. Spec 0342 takes it to
  1760 on a wider slab, which is fewer pixels a metre and the same letter.
- Every new line is drafted copy and carries `[COPY - Jake]` until he has read
  it.

## Acceptance criteria

- The deck's drawn reach walks toward the trail's rather than jumping to it,
  takes `WINDS` to do it, and lands exactly on it. —
  `bridge::tests::a_span_takes_time_to_arrive`
- Nothing holds you up and nothing carries you past where the deck is drawn
  while a span is arriving. —
  `tests::you_cannot_walk_onto_a_span_that_is_still_coming`
- A station given makes a note, and the same station given twice makes one. —
  `tests::a_room_answering_sounds_once`

  **Asked of `Arcade::notes_due` and not of the mark afterwards.**
  `SoundSystem` takes what it is handed and says nothing back, so a test that
  read the count after the frame passed against a version that played a note
  every frame. What decides is a method now, for the reason `pace` is one.
- The note for a later span is higher than the one before it, and the last
  lands on the octave. — `noise::tests::each_span_is_a_step_up`
- The note is struck and dies away rather than stopping while still loud. —
  `noise::tests::a_span_note_is_struck_and_dies_away`
- There is a note for every span the deck grows in. —
  `bridge::tests::there_is_a_note_for_every_span`
- The ledger names every station given, in the order given, and the first one
  not given after them. —
  `bridge::tests::the_stone_says_what_was_done_and_what_is_left`
- Every station has a line for having been given as well as for being held. —
  checked inside the test above, a station being half-written otherwise.
- With everything given the ledger carries five entries and no held line. —
  `bridge::tests::a_finished_trail_leaves_nothing_held`
- It never wants more rows than the slab has. —
  `bridge::tests::the_ledger_never_wants_more_rows_than_it_has`
- An entry already written does not move as the rows fill in. —
  `bridge::tests::an_entry_already_written_does_not_move`
- Every row is cut at one size and clear of the next, read off the picture
  rather than off the arithmetic. —
  `bridge::tests::every_row_of_the_ledger_is_cut_at_one_size`

  The rows sat evenly as well until spec 0342, which broke the long lines in
  two: the gaps are now a leading inside an entry and a wider step between two.
- The picture is the slab's own shape, so no letter is stretched by being laid
  on it. — `bridge::tests::the_ledgers_picture_is_the_slabs_own_shape`
- A capital is writing rather than grain. Since spec 0342 the size is a
  number the stone holds rather than one the longest line works out, so what
  this asks is whether the letters arrive at it. —
  `bridge::tests::the_writing_on_the_ledger_is_the_size_it_says`

### Verified by hand

- The note is a thing the building did and not a thing the game said. — answer
  a question from inside the room it is in, with the window not looking at the
  field, and listen.
- It is audible in the cellar, which is the deepest room and behind two doors.
  — open the case and listen.
- The span is watchable from the garden's west opening while it winds in. —
  stand there and answer something.
- The face is readable with five lines on it at the height the one line is read
  from. — walk out to the stone with the trail finished.

## Out of scope

**Remembering any of it between runs.** The arcade saves nothing and a note you
hear once is spent the moment you quit. That is its own spec and is the larger
question of the two.

**Saying which room a colour belongs to**, which 0118 left out and this does not
put back.

**Anything under the sight.** The plate stays what spec 0109 made it.

## Two rows rewritten, 2026-12-21

Jake, reading the mirrors' row and the glass's row off a waiting block
after spec 0333 put them there: *"the mirrors to the far end"? and
"walked through the glass and come out the other side"?*

Those two were the only rows that said nothing but the verb, and there
is a reason they were. Three of the five open with a place: the
gallery's back wall, the sixth shape in the gallery, the sun. The
other two cannot, because spec 0113 leaves the hall of mirrors unsigned
and spec 0133 says nothing in the building announces the glass. A row
that named either would be the building giving away a room that has to
be found.

That explains the missing place and not the wording. You walk a
corridor; you do not walk mirrors, and the sentence made the reader
supply the noun it had left out. And walking *through* glass is
breaking a window, where the thing is a ball at the height of your
eyes that you walk into.

So both take the shape the three that work already had: a fact about
the thing, then what has not happened to it. Jake wrote the mirrors'
first clause: *There's a hall of mirrors in this world.* Naming the
room is not the thing spec 0113 withholds, which is a sign at the door
saying you have found it; the ledger says the room exists, which it
has always said, and still never says where. That first half is also
where each can say what the thing *is* without saying where it is,
which is the whole of what was missing.

All five rows still fit the slab with room to spare, checked with
`--done` at the stone.
