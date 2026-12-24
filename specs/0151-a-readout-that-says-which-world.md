# 0151 A readout that says which world

**Status:** implemented
**Date:** 2026-12-02

## Goal

A screenshot carries the world it was taken in, not only the pose, and it does
so without anybody having to ask.

## Why there is anything to fix

Spec 0045 put the pose on the plate so a picture could be matched to a camera.
Spec 0145 then made the radius and the seed parameters, and spec 0148 made the
sky a share of the radius, so a picture of a planet is a picture of one of
infinitely many and the seven numbers say nothing about which.

Four frames were spent guessing a radius off one screenshot and none of the
four was right. Jake: *the debug information should include altitude and
parameters used to start so a screenshot is more informational for you and
me. also that data should show by default, n should toggle it off and on
again.*

## Behavior

**A second line: how high you are, then the command line as it was typed.**
The height first because that is the number spec 0147 and spec 0150 both turn
on, and the rest after it because `--radius` and `--seed` are the two that
decide what world this is.

**Height over the ground and not `at.y`**, which on a ball is how far the
ground has fallen away rather than how high you stand.

**Bare, for the reason spec 0045's line is bare.** The plate is user facing
and the words on it are Jake's, so a readout saying `up` or `radius` is copy
and holds the gate. A number is not, and neither is his own command line
coming back at him.

**Read once and kept**, like every other reading of the command line here: it
cannot change and the plate asks for it every frame it is up.

**And up when the game opens.** Spec 0045 had it down until `N`, on the
argument that a readout which stays is a mode; 2026-11-12 made it a toggle on
the same key. The remaining half of that argument was that it should be asked
for at all, and a screenshot that has to be asked for is a screenshot that
arrives without its numbers. `N` turns it off and on as it did.

**Except in a browser, where it opens down.** The page at the site is the
one place this building meets somebody who did not write it. The readout
is a mode, a pose to paste back into `--pose` and the sun's vector:
useful to the two of us, and to a stranger a wall of numbers over the
first thing they see, with nothing on screen to say that `N` takes it
away. A filmed run already opened down for the same kind of reason, so
the question `for_the_public` asks has gained its second half rather
than a new question being invented. `N` still works there.

## Acceptance criteria

- It is up when the game opens, and `N` turns it off and on
  again. — `tests::n_shows_where_you_are_until_it_is_asked_again`
- A browser run is a public run, and so is a filmed one, neither
  standing in for the other. — `tests::a_browser_is_the_public_and_so_is_a_filmed_run`
- The pose line is still the line `--pose`
  takes. — `tests::n_says_where_you_are`

### Verified by hand

- **A run with `--radius 2000 --seed 1231249867124`**, whose plate reads the
  height and every flag it was given.

## Out of scope

**Anything the command line does not say.** A default is a default and does not
appear, so a picture of the arcade's own world shows no radius, which is the
right answer: no radius is what was asked for.

**The cost readout**, which is `F`'s and is its own plate.
