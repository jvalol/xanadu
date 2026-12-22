# 0195 The world is round and that is all

**Status:** implemented
**Date:** 2026-12-07

## Goal

Jake: *I don't think we need to keep maintaining the flat world.*

The arcade was built on an endless plane and spec 0136 put it on a ball
behind `world::round`, a flag read once a run. Both worlds have been kept
working since, and the cost of that is the spec.

## Behaviour

`world::round` is gone and so is the `--flat` flag that set it. There is
one world and it is a globe of `world::radius` metres.

Eighty-six sites read the flag, forty-one of them as a negative, and each
one has been collapsed to the arm the ball takes. What stood behind the
negatives is gone with them:

**The dome.** The flat sky was an ellipsoid hung over the eye, twelve tall
against eight wide, wearing a disc-mapped picture: `dome_mesh`, `clouds`,
`disc_at`, `down_at`, `told_out`, `vault_rim`, `deck_scale`, `sky_scale`,
and the constants `SKY`, `DOME`, `DOME_UP`, `DECK_OUT`, `SKIRT`,
`ROUNDS_BY`, `SPREADS`, `TRUE_TO`, `WEATHER` and `DRIFT`. The backdrop is
`MeshData::sphere` and the weather is shells that turn.

**The moon's baked face.** Spec 0065 baked light into the picture because a
flat world turns its sun down for the hour and a moon the engine lights is
a moon with none on it at night. The engine lights it now, so `face`,
`how_lit`, `tilt`, `sun`, `SUN_OFF`, `SUN_UP` and `EARTHSHINE` are out and
`albedo` with `bumps` is the whole of it. `FLAT_LEAN` goes the same way,
and `drawn_out` with it: the far side is always baked, so `DRAWN_OUT` is
180 rather than a function picking between 180 and 100.

**The field's ring of hills.** A plane has to end somewhere and a ring of
hills round the eye is what hid the edge. A ball's edge is its own curve,
so `horizon`, `Far`, `HORIZON_OUT`, `HORIZON_MANY`, `HILL_HIGH`,
`HILL_WIDE`, `TOWERS` and the colours `aim::FAR_HILL` and `aim::FAR_TOWER`
are out. `field::hill_mesh` stays, because elysium keeps a ring of its own
on its own layer and borrows the mesh.

**And the small ones.** `field::ABOVE`, which grew a plane's reach with
your height; `tour::FLAT_AT` and `film_at`, now the one constant
`tour::FILM_AT`; `field::rooted`, `world::placed`, `world::walked` and the
rest of the `*_on_the_ball` twins, each folded into the public name it was
the second half of.

Seventeen tests go, each the flat half of a pair or a test of something
above: five in `field`, eight in `garden`, three in `moon`, one in `sky`.

The references are one folder again. `tests/rooms/round` held thirty-eight
pictures and `tests/rooms` thirty-eight more; the round set is now the set,
moved up a level, and the reference path is a path rather than a branch.
The suite ran flat by default and runs on the ball by default now, so
`ROUND=1` means nothing and nothing passes it.

The gate is 1344 passing tests, up from the flat suite's count by the eight
garden tests that only ever ran on one world.

## Acceptance criteria

- No source file mentions `world::round` or `--flat`. — `grep`, and the
  compiler, which found every site when the function came out.
- The room pictures are the ball's, in one folder. — the thirty-one `_drawn`
  tests, which pass against the moved references with nothing reblessed.
- The moon's picture is still not one shade. —
  `moon::tests::the_face_is_not_one_shade`, pointed at `albedo` rather than
  the baked face, with its floor at 0.25 against the albedo's measured 0.31
  and the one-shade predecessor's 0.12.
- The seas still read darker than the highlands in the albedo. —
  `moon::tests::the_seas_are_darker_than_the_highlands`, unchanged in what
  it claims and passing on the new picture.
- Elysium's ring still stands inside the sky. — held by nothing since
  2026-12-22, when that ring came out. This spec's own argument caught up
  with the one place it had not reached: a ball has no edge to hide, so
  Elysium's ground is `world::ground_mesh` now and its hills are gone. Spec
  0133 has the whole of it.

### Verified by hand

- The arcade opens on the ball and nothing about it has moved. — `./stand`,
  then walk out of the garden.

## Out of scope

**What the dome's tests were holding.** Five of the eight garden tests that
went were about the dome's own shape: that its picture had no wedge at the
apex, that it faced inward everywhere, that it cleared every wall round the
garden, that no part of it was inside the building, and that the weather
turned without the sky moving. The backdrop is a sphere the engine sizes to
the far plane now, so none of those questions has a thing to be asked of.
Nothing replaces them.

**Spec 0136's pose frame.** `Arcade::at` is a flat coordinate and
`looking_from` raises the eye along world `Y`, so eighty metres out the two
frames disagree. `tests::the_field_is_the_field_however_far_out_you_walk`
asked whether the room behind the wall is itself from inside it, and that
half could only be asked on the plane: it is now a comment saying so. The
pose frame is still on its own list.

**The arcade's film clip.** `../refresh-examples` filmed it with `--flat`
and the routes in `tour` were walked on the plane. That is its own change
and the clip is derived, so it lands after this one.
