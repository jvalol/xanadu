# 0216 — What the arcade says

**Status:** implemented
**Date:** 2026-12-09

## Goal

Put every line the arcade says about the thing under your sight into one
file, so the signature can reach it.

## Why there is anything to fix

Jake, 2026-12-09, after striking the help plate's copy marker and finding
nothing behind it: *pull the toy prompts out of main.rs into their own
file.*

Copy in this repo is held two ways. The `[COPY - Jake]` marker says a
string is not his yet, and it guards that string until he strikes it and
then stops. `check-voice` guards a whole file by its hash, which is what
remembers that he read it. A file has to hold still to be guarded that
way.

`main.rs` does not hold still. It is twelve thousand lines of camera,
layout and frame work, it is the file that changes most, and about twenty
of the player's own sentences were scattered through it. Put it under the
signature and every edit to any of those lines unsigns the lot and holds
the push until somebody sits through the ceremony for prose nobody
touched. A signature works because it means the bytes were read; over
bytes that move daily it is a key you press to get past.

So the sentences move and the file that holds them goes under the
signature, where it holds still by construction.

## Behavior

`tells.rs` holds the words. Fixed lines are constants and the rest are
functions taking what they interpolate, so reading the file is reading
everything the arcade says to you and nothing else.

**Sentences and not logic.** Which line is shown is still decided where it
was, next to the state that decides it: `about` still reads the
metronome's notch and the wrecker's count, and the sight-line match still
reads what you are looking at. What moved is the words.

Four files of copy stay where they are, and all four are signed:
`says.rs` for `--help`, `keys.rs` for the list behind H, `aim.rs` for the
help plate, `tesseract.rs` for what the hypercube tells you.
`display::knob_says` and `kociemba::says` read a state this file would
have to be handed whole, and stay with it.

**`mandel::says` was on that last list and came off it 2026-12-22.** The
test is the words and not the argument: what its two lines need is a
count and a ceiling, not a `View`. Left behind, the gallery panel's copy
was the one piece in this building guarded by a copy marker and by
nothing after the marker was struck, because `mandel.rs` is outside
`.copy-files`, which is what `sign-copy` offers and what `check-voice`
reads. Signing `mandel.rs` itself was the other way out and is the fault
this spec exists to avoid, one file smaller: six hundred lines of
escape-time arithmetic unsigned by every edit. Jake: *move them to
tells.rs instead.* The branch that picks which line to show is still in
`mandel.rs`, where the state is.

## Acceptance criteria

- the file every line of this lives in is named in `.copy-files`, so `check-voice` reaches it — `tells::tests::what_the_arcade_says_is_in_a_file_that_is_signed`
- and `main.rs` is not, so an edit to the camera does not unsign the arcade's prose — `tells::tests::what_the_arcade_says_is_in_a_file_that_is_signed`

## Out of scope

- A check that no new sentence appears in `main.rs` later. A scan for
  sentence-shaped literals finds the two diagnostic readouts there as
  well, and a test carrying a list of exceptions is the two-lists-drift
  fault written into the guard itself. What does hold is `check-copy`:
  copy drafted for Jake carries a marker wherever it is written, and the
  marker is found anywhere under `src`.
- `main.rs`'s own diagnostics, which are not copy.
