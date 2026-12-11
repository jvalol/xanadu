# 0154 A clip of a run

**Status:** implemented
**Date:** 2026-12-02

## Goal

Mark where something odd started and where it stopped, so a run can be replayed
and watched at the right seconds.

## Why there is anything to fix

Spec 0151 put the pose and the command on the plate, which is enough to stand
where Jake stood. It is not enough for anything that only happens while he is
going somewhere, and several of the faults this month have been exactly that.

Jake: *can you add a way for when i run, to mark the beginning and end of a
clip from my session so i can give you better reproducibility when I see
something odd that only shows while i'm moving.*

## Behavior

**`C` opens a clip and `C` closes it**, the way `N` toggles the readout. The
mnemonic beats the adjacency, which is what spec 0045 says about `N` taking
the pose.

**It goes into the recording**, per the engine's spec 0125: a comment stamped
with the recording's clock, which the replay skips. The replay is the whole
run and the marks say which seconds to watch.

**Closing it prints the command to replay, not the path.** A path is a thing
to look up and a command is a thing to run, and the difference is whoever
reads it going to find the rest of the line. What is printed is the run's own
arguments with `--record` taken out and `--play` put in, which is the launch
line it came from.

**`./stand` and `./orbit` record by default**, to `/tmp/xanadu.play` unless
`XANADU_CLIP` says otherwise. A recording nobody asked for is the only kind
there is when the thing worth recording has already happened.

**Three dots on the plate while one is open**, and not a word, because the
plate's words are Jake's and three dots are nobody's.

  Replaced by a word on 2026-12-11, per
  [0267](0267-the-plate-says-whether-a-clip-is-being-made.md). The rule
  above is right and this was the wrong place for it: Jake read the dots
  and asked for the word himself, so the plate's word here is his.

**Nothing to mark is said rather than ignored.** A run with no `--record` says
so on the first press instead of doing nothing twice.

  On stderr only, until [0267](0267-the-plate-says-whether-a-clip-is-being-made.md)
  put it on the plate as well. Said is said where it is read, and stderr
  is behind the window.

## Acceptance criteria

- The help names every option the arcade
  reads. — `tests::the_help_names_every_option_the_arcade_takes`
- And the readout it prints beside the mark is the line `--pose`
  takes. — `tests::n_says_where_you_are`

### Verified by hand

- **Two presses in a running arcade**, which wrote both marks into
  `/tmp/xanadu.play` and printed `--fly --pose 0,70,0,1.7,20,14,5 --day 4000
  --play /tmp/xanadu.play`.

## Out of scope

**Replaying one mark to the next.** `--play` plays a log from its start, so a
clip is the whole run with two marks in it. Finding the seconds is what the
marks save.

**Saying so in the help.** `N`, `M` and `F` are not in it either, and the
help is copy.
