# 0049 A walk that is planned and followed

**Status:** implemented
**Date:** 2026-11-01

## Goal

Say where the clip should go and let the building work out how. A route
becomes a list of places and what to do at each, the arcade plans a path
between them, and it follows that path with its eyes open instead of
firing a fixed number of seconds of each key and hoping.

Jake's, 2026-11-01, after a morning of takes that passed the checker and
failed on the machine.

## Why, with the numbers

The route in `refresh-examples` is open loop. It is a string of
`hold:w:2.4` and `hold:left:0.655`, replayed as real keys into a window,
with nothing anywhere that asks where the body actually got to.

Driven with the real keys and the game logging its position twice a second,
against the same route in spec 0042's checker: the two agree for 24 seconds,
through the garden and the solarium, and then **the live run stops dead in
the hall at z 4.23, x -2.10**, against a cabinet, and sits there for the
remaining seventy seconds. It never reaches the nook, never climbs, and
never touches the imaginarium at all.

What put it there was one about-turn at the far end of the solarium coming
back seven degrees short of its 180. Over the seven metres back to the door
that is most of a metre sideways, and the hall is narrower than that
mistake.

**Seven degrees is not a bug to fix.** Spec 0044 eases the arrows on and off
over `AIM_LAGS`, `play` waits its own margin after every key, and the
machine is not a clock. Any open loop long enough to be a clip will drift,
and this building asks the route to thread a bookcase one case wide, a
doorway a couple of degrees across and, since spec 0047, a hatch of 1.6
metres. The present answer is `pin:`, which walks into a wall to fix one
coordinate, and it works and it is not enough.

## What this is and is not

**A planner is half of it and the smaller half.** A path worked out by A*
and then replayed as fixed key durations drifts exactly as far as the
present one does. What kills drift is the follower: aim at the next place
every frame, so a turn that comes back short is simply aimed again on the
next one.

So: A* for the path, a follower for the walking, and the follower is the
part that earns the spec.

## Behavior

### The graph is the building's own floors

Spec 0043's `Room::grounds` already gives every floor in the building with
the room it belongs to. That is the node set at room scale, and the
doorways between them are the edges.

Within a ground, a grid of half a metre, built only over the rooms the
room-scale path passes through, so a journey across the hall does not pay
for the field.

### An edge exists if the walker can walk it

**Asked rather than worked out.** Two cells are joined when
`walk::walk` gets a body from one to the other in the time the distance
asks for. The repo's own tooling is the oracle: a graph that decides
reachability by looking at boxes is a second account of what `walk` does,
and the day they disagree is the day a planned path walks into a step it
cannot climb. It is also the only way the climb budget, the step height
and the slide all get taken into account without being restated.

### Following is aiming, every frame

The follower holds forward and turns toward the next place at the game's
own rate, which is `2.4` radians a second, so it looks like somebody
walking rather than a camera on rails. A place is reached when the body is
within a stride of it, and then the next one is aimed at.

**Which is why it cannot drift.** Nothing is timed. A turn that sweeps
short, a graze on a jamb, a tread that costs a frame of climbing budget:
each is just a slightly different position to aim from next frame.

### A portal is an edge you are a passenger on

Specs 0047 and 0048 put two kinds of crossing in the imaginarium, and
neither is a walk. The hatch changes which way is down. The door at the top
of a flight hands you to a scripted crossing for `TURNS_ROUND` during which
walking is suspended on purpose.

So a portal is an edge with three things the others do not have: it leaves
you in a different frame, it costs its own fixed time, and the follower is
a passenger for the whole of it and must not try to steer. Coming out, the
follower picks up from wherever the crossing put it, which is a known
place, so a portal is also the one edge that resets every error before it.

**This is the part that does not come free with A\*.** A navmesh has no
way to say "and now down is somewhere else".

### A route says places, not seconds

The table in `refresh-examples` keeps its shape and changes what is in the
last column: the pond, the solarium's planets, the trapdoor, the bookcase,
the baths, with a stand or a look or a working at each. How long each leg
takes stops being written down, because it stops being something anybody
sets.

**The places are named in the arcade and not in the table**, which is a
change from the paragraph above it and the reason is the drift rule. Twenty
places written into a shell script would be a second account of where the
pond, the planets, the bookcase and the baths are, and every one of them
already has an owner: `garden::pond`, `orrery::stands`, `cellar::opening`,
`spa::doorway`, `spa::pool`. So the route is `tour::clip`, which calls
those, and the column says `film:clip`.

What the table still sets is how long to run the camera, because that is a
fact about the film and not about the route. The route's own length is
printed by the test below: 341 metres of walking, which is about 98
seconds before the turns.

### The film keeps its own clock, 2026-11-12

A day was cut to twenty seconds that morning so the sky could be watched
while it was being worked on, and the clip is fifty-eight seconds. Filmed at
that length it crosses nearly three days: the garden is a different hour
each time the route passes it, and the one shot that can see a sky gets
whichever sky its second falls on. Staging anything by the clock would mean
pinning a number that every edit to the route re-rolls.

So a run with `--film=` takes `tour::FILM_DAY` and `tour::FILM_AT` instead
of `sky::DAY` and the door's hour, and the whole film sits in one night.
`DAY=<seconds>` does the same by hand for anybody looking at something.

**The hour is chosen by what the route looks at**, which is why it lives
beside the route and not in the shell script. The clip stands in the
garden's way out and looks west at Bifrost, so the sky in that frame is the
western one, and late in the night the moon is low in the west. It took six
takes: at 0.94 a trunk went straight across it, at 0.88 the garden's own
wall cut it off.

And the route gained a second look from that same place, up at the moon,
which spec 0065 gave a face and which nothing published had ever shown. The
moon hangs off the eye rather than standing anywhere, so where to look is a
direction from where you are standing rather than a place: it is the one
step in the route that is not read off an owner in the building.

## What stops being tested, which is the cost

Today the clip's keys go through System Events into a window, and that is
the only thing in this project that exercises the real input path. Spec
0042 exists because that path broke: spec 0039's panel took all four arrows
while the sight was on it, the staged walk met the panel on its way to the
hotel, every turn after it was eaten, and nine seconds of a window pressed
against a fractal shipped.

A tour that steers itself cannot catch that, because there is no input to
eat.

So spec 0042's `--walk` stays exactly as it is, and the route it checks
stays a keyed one. It stops being what the clip is filmed from and becomes
what the input path is tested with: a short keyed walk that presses
something and reads the readout, run by the gate rather than by the camera.

## And the trail walked by the same machinery

Jake, 2026-12-16: *a script that walks the whole trail and lands on
heimdall so the flow is automated and i can see it working without having
to do it myself.* `--film trail` is `tour::trail`, which is the five
stations spec 0036 asks for, in its order, and then out through the
garden and up Bifröst to the watchman spec 0055 put at the top of it.
`./walk-the-trail` is the one line that runs it. Nothing is filled in: it
starts on an empty trail with no bridge in the field, and the deck winds
out under it as the stations answer. Three minutes, of which seven
seconds is the ride.

**Every place comes from the room that asks it**, per `trail::stands_at`,
so the route is a route and not a second map of the building.

Two steps were wanted that the clip never needed.

**`Step::Toward` walks at a point with no way planned to it.** The
planner lays its lattice over `room::grounds`, which is the building, so
every leg out in the field, across the dark ground behind the wall and up
the deck has nowhere to plan over. The sun is also the hundred and nine
metre leg the `clip` comment says is sixty-seven thousand lattice places.
Dead reckoning is what those legs want: open country, a ramp and a ride.

**`Step::Cube` brings the cube home a move at a time**, because the key
that solves it does not count: `kociemba::brought_home` refuses a cube
that came home under its own power, and spec 0105's hint taken one move
at a time is still making the move yourself.

Two things moved out of `update` to make the walk possible without a
frame, both of them already the same kind of answer as what they now sit
beside. `GotBehindTheWall` is given in `what_the_rooms_give`, and the
deck's winding is `the_deck_grew`. The control for the second one is the
walk itself with that line taken out: it finishes every station and then
walks eleven hundred metres underneath a bridge that was never built.

## And the walk as a fault hunt

Jake, 2026-12-16: *this new script could be an opportunity for you to
identify glitches and fix them faster than i can, things like stippling
in unexpected corners.* `./patrol` is `./walk-the-trail` with no window,
its frames piped into `src/bin/patrol.rs`, which ranks them by two
measures and keeps the worst ten of each as pictures with the pose they
were drawn at.

**It ranks and does not judge.** Both measures are heuristics: a lit
window is sky and a pool is blue. A threshold picked before anybody had
seen the numbers would be a number invented to look like a standard, so
there is none, nothing passes or fails, and none of it is in
`check-all`. What it saves is the walking.

The first run of it found the fault Jake had caught by eye an hour
earlier and put it at the top: 46.9% of the frame at the baths' door.
Nine of the ten under it were the baths, whose water is teal and whose
walls are navy, so the measure gained the second half of its rule and a
control named after them. **It found it because the
walk opens doors.** The same pose rendered with `--pose` shows a shut
door and nothing wrong, since a posed run opens nothing, so this sees a
building a still cannot.

**A bin and not part of the arcade**, because `src/main.rs` is a binary
with no library to share. So patrol cannot call `noise::Room::sees_the_sky`
and does not keep a copy of it: it asks whether the body was below the
ground, which is the half of that question the readout's second number
answers on its own, and which holds the cellar, the stair's foot and the
baths.

## A bucket as wide as the reach, 2026-12-17

The glass room was an island in the graph for as long as this has existed,
and nothing noticed because the tour walked that flight by hand. Spec
0301's trail planned a leg to it and `--tour` said what it had been saying
all along: *there is no way from the door*, about a stair Jake walks up.

Two places join when they are within `NEIGHBOUR`, which is half a step
more than the lattice's spacing, and the sweep that finds candidates looks
in the cells that touch the one a place is in. Those cells were `APART`
wide, so a pair 0.65 apart could sit two cells away and never be put to
the walk test at all. Both halves were written on purpose and each is
right on its own; together they mean the reach is a third longer than the
search.

A stair is where it bites, because a stair is the one place the lattice
is not on the lattice. A tread narrower than `APART` carries one place in
its middle, and the floor's own last place at the foot is thrown out,
since a body standing there stands in the bottom step. So the gap from
floor to first tread is wider than anywhere else in the building and
wider than the search, while `walked` and `walked_straight` both say the
walker walks it.

The buckets are `NEIGHBOUR` wide now. The distance test is unchanged, so
no edge exists that did not before; what changed is that the pairs are
asked. It costs the cheap half of the sweep and not the walk tests, which
are what this is slow for: the whole suite is unmoved.

What it retires is scaffolding. Spec 0301's route reached the glass room
by a waypoint a stride short of the foot, a hand-walked flight and a
hand-walked return, and left the mirrors by a waypoint in the nook; all
four were the same fault seen four times. The flight is planned both
ends now. The crossing's way home stays hand-walked for a reason of its
own: it is made from the other side of spec 0134's fold, where the glass
stair is not in `elysium::solid` and a plan is refused on geometry that
really is not there.

## Acceptance criteria

- The clip looks at the moon, at an hour the moon is up and west for the length of the film. — `tour::tests::the_clip_looks_at_the_moon`

- A path is found between two places in different rooms, and every step of
  it is one the walker can walk. — `tour::tests::every_step_of_a_path_can_be_walked`
- **Its control:** two places with no way between them get no path rather
  than a path through a wall. — `tour::tests::a_shut_room_has_no_way_in`
- Following a path arrives, from a start pushed half a metre off and a
  heading forty degrees out. — `tour::tests::a_follower_arrives_from_the_wrong_place`
- **Its control:** the same push with the present open loop does
  not. — `tour::tests::the_open_loop_does_not`
- A path through the imaginarium's hatch comes out in the frame on the
  other side. — `tour::tests::a_portal_edge_changes_which_way_is_down`
- ~~The follower does not steer during a crossing.~~ Struck 2026-11-10:
  spec 0063 parked the imaginarium, and a crossing is the room turning you
  over, which only that room ever did. The planner's own portal edge is
  still held, by `tour::tests::a_portal_edge_changes_which_way_is_down`,
  which hands it that room directly.
- The region a journey lays its lattice over holds the way into a room
  whose only doorway is at the far end from the
  journey. — `tour::tests::the_region_holds_the_way_into_the_nook`
- The whole filmed tour reaches its last place. — `tour::tests::the_clip_s_tour_gets_all_the_way_round`
- The trail walks itself: every station gives itself up to a body that
  walks to it, the bridge is there at the end of it, and the climb lands
  on the watchman's landing. — `tests::the_trail_walks_itself_to_heimdall`
- A pixel standing clear of both its neighbours is
  speckle. — `tests::a_pixel_standing_clear_of_both_its_neighbours_is_speckle`
- **Its control:** a gradient across a wall is every pixel differing
  from its neighbours and no speckle at
  all. — `tests::a_gradient_is_not_speckle`
- Sky is told from panelling by how far its blue stands over its other
  two channels. — `tests::sky_is_blue_over_its_other_two_channels`
- **Its control:** the baths, which are lit blue and hold a pool, are
  not sky. — `tests::the_baths_are_not_sky`
- A frame is paired with the readout printed closest to
  it. — `tests::a_frame_is_paired_with_where_the_body_was`
- The readout says how high the body
  was. — `tests::the_readout_says_how_high_the_body_was`
- A flight is joined to the floor it stands on, both from the door and
  from a body standing on the flight. —
  `tour::tests::a_flight_is_joined_to_the_floor_it_stands_on`

### Verified by hand

- Film it and watch. The thing to look for is whether it still reads as
  somebody walking rather than something being driven.

## Out of scope

**Anything the player does.** This is how a camera gets about for a clip
and a test. Nothing here changes walking for somebody at the keyboard.

**Doors that need working on the way.** The bookcase and the baths are
opened by pointing and pressing, and a route still says so at that place.
The planner is not told how to open things.

**Making the route pretty.** Spec 0042's notes are full of hard-won staging
about arcs rather than pivots and standing still in dead ends, and a
follower that only knows how to arrive will undo all of it. What a place
can say about how to approach it is a question for after this works at all.

**The field.** It is made as you walk into it and has no floors to put in a
graph. A tour that goes out there wants something else.
