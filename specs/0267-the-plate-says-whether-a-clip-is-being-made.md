# 0267 — The plate says whether a clip is being made

**Status:** implemented

**Date:** 2026-12-11

## Goal

The plate says whether a clip is being made, in words, where you are
looking.

## Why there is anything to fix

Jake, 2026-12-11: *i think i recorded a clip but i didn't have an
indication from the hud.*

He had not. `/tmp/xanadu.play` still held the two marks from seven that
morning and nothing from the run he had just played. Spec 0154 built the
mark as a comment in the engine's `--record` log, so with no `--record`
on the command line there is nowhere to put one, and `clipped` has always
said so on stderr, which is behind the window.

The run was started from a `--pose` line, which is the shape of every
command handed over to walk to a fault. None of them carries `--record`,
so none of them can be clipped, and the plate said nothing either way:
the three dots spec 0154 draws while a clip is open never appeared, and
three dots that never appear look the same as not having pressed hard
enough.

And the dots themselves, once he had read them. Jake, the same day: *for
communicating i'm recording a clip, the word recording or something would
be better than three dots.* Spec 0154 chose them on purpose, *because the
plate's words are Jake's and three dots are nobody's*, which is the right
rule and the wrong place for it. Three dots say that something is
happening and not what, which is the same thing wrong with them as with
their absence.

## Behavior

One line on the plate with three states. Nothing before the key is
pressed, `recording` while a clip is open, and a sentence saying the run
is not being recorded when the key found nowhere to put a mark. The key
sets that last on a press that finds nowhere, and clears it on one that
works.

The word is Jake's, asked for by name. The sentence is drafted and he
approved it with the line on his own screen, 2026-12-11.

The line has a method of its own, the way the mode's label does, so a
test reads what the plate reads without standing up a renderer.

## Acceptance criteria

- all three states: nothing before the key is pressed, the word while a clip is open, and the sentence when there was nowhere to mark — `tests::the_plate_says_whether_a_clip_is_being_made`

## Out of scope

Putting `--record` on by default, which would write a log for every run
somebody ever starts.

What the stderr line says, which spec 0154 wrote and which is still the
only thing that carries the replay command.
