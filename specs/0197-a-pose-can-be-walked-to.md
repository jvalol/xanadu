# 0197 A pose can be walked to

**Status:** implemented
**Date:** 2026-12-07

## Goal

`--walking` starts a run on its feet, whatever else asked for flight. Jake:
*add a --walk flag so stand doesn't always fly*. The flag this spec built
was called `--afoot`; see below for why it is not called that now.

## Behaviour

`flying()` gains a fourth thing to read. `--walking` takes `--fly` back and
loses to the other two: a ride is a flight by its own definition, per spec
0138, and `--god` is a flight through whatever it meets, so a walk asked
for beside either of those is two instructions that cannot both be
followed, and the one that said what it wanted wins.

**`--walking` and not `--walk`, which Jake asked for and which is taken.**
Spec 0042 has had `--walk <route>` since it was written: a headless run
that replays a written route and fails if it no longer goes where it says.
Two flags of one name is this project's oldest fault in a new place, and
overloading the one name on whether a value follows it is worse than it
sounds, since `one_argument` takes the next token whatever it is, so
`--walk --sky clear` would read `--sky` as the route.

**Because the one command that takes a pose always flew.** `./stand` passes
`--fly` itself, on its own argument that a pose worth keeping is usually one
in the air and that a pasted pose which falls is a different frame. That is
right for the poses it was written for and it left no way to arrive on foot
at a pose on the ground. `G` lands you, per spec 0087, but a key press after
the first frame is not the frame you asked for, and it is not something a
pasted line carries.

**What a walk does with a height is fall.** `./stand far --walking` is a pose
1,026 metres up and the body is through 850 before anybody has touched a
key, which is gravity doing what the flag asked for. The flag says how you
move and the pose says where you start; neither is a claim that the other
makes sense.

**The decision is apart from the reading.** `flies` takes the four answers
and nothing else, because every other thing on that path reads the real
command line and a test cannot hand that anything.

## Acceptance criteria

- `--fly` alone flies, `--walking` takes it back, `--walking` alone walks,
  nothing said walks, and a ride and `--god` fly through a `--walking` beside
  them. — `tests::walking_takes_back_the_flight_a_pose_asked_for`

### Verified by hand

- `./stand far --walking` falls. Posed at 1,026 metres, the plate read 850
  twenty seconds in.
- `./stand -10.85 0.00 15.15 1.55 10.1 24.8 7.0 --sky clear --walking` stands
  in the garden rather than hovering in it.

## Out of scope

**No key for it.** `G` already switches the two either way, per spec 0087,
and this is about what the first frame is.

**`--god` keeps its own flight.** Walking through whatever you meet is not
a thing anybody has asked for, and a body that goes through the floor and
then falls through it is not a tool for looking at anything.

**The name was open and has been taken.** It was `--afoot` from this spec
until 2026-12-12, when Jake, handed it in a repro line, said *"afoot" is
quaint and weird to my generation* and picked `--walking` off a list. The
cost was what this paragraph said it would be: one flag, one help line and
a handful of mentions, plus `says.rs` coming unsigned, since the flag's
name is copy and copy is signed. `--afoot` is refused now rather than
ignored, every unknown option being, so a line of yours with the old word
in it says so.

`field::afoot` went the same day and for the same reason, to
`field::underfoot`, and that one is a rename of thirty-nine places in the
source and eight specs. It is a different thing: whether any of the
building is under your feet, which nobody types.

**`./stand` does not pick for you.** It could drop its own `--fly` when a
pose stands on the ground, and that would be the script guessing at what
the numbers mean. The flag is the thing that says.
