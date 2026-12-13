# 0284: the loft is a hayloft

**Status:** implemented
**Date:** 2026-12-12

## Goal

Furnish the barn's loft.

## What was up there

Boards, two bales and a lantern. Spec 0278 drew the loft as something to
look at from the barn's floor, and nothing about it was written for
somebody standing on it, because until spec 0283 nobody could. A gallery
eleven metres by four and a half with two bales on it is a shelf.

## The hay door is the whole thing

One opening in the gable at loft level, with a beam out over it and a
hook on the end of that beam. It is the only reason a loft is above a
barn rather than beside it: the hay comes up through it off a cart. It is
also the loft's only daylight and its only view, and both of those are
worth more up there than anything that could stand on the floor.

It cost almost nothing. `village::openings` already builds every hole a
building has and `village::cut_for` already cuts the wall slabs, the
stone course and the barn's boarding round each one, so the hay door is
one more `Opening` appended from `barn::hay_door`. `Hole::Door` gets no
sill, no lintel and no shutter, since those are driven by
`village::casements`, which takes windows only. The barn draws its own
frame and its own leaves.

Its foot is the loft's boards and not the barn's floor. It is a door you
walk out of, so its foot is the floor you walk on, and up there that is
the loft.

The leaves are open. A shut hay door is a dark loft and a wall with a
seam in it. They swing in rather than out, because out they would hang
over the yard off nothing and the hoist beam is where they would go.

## Three lengths of hoist beam

What a hoist beam does outside is fixed: through the gable and a metre or
so into the air, with an eye and a hook under its end. What it does
*inside* took three tries, all of them found by standing in the loft and
looking.

At a metre and a half in, its end hung in the air over the lane with a
dark wedge under it and read as a chute. Run the length of the loft, so
it would pass under the tie beam that crosses it and finish over the open
edge, it became a girder across the room a hand under the ceiling, which
is worse. It stops a hand inside the wall now. A hoist beam belongs to
the gable's frame and not to the room, and what you want from in here is
the end of it over the door.

## The loft wants a lane

Everything is placed off the lane, which is the metre and a half down the
middle of the loft that is left empty:

- the hay heaped against the wall the hay door is in, in the first two
  metres of it;
- the bales at the open edge, where they are seen from the barn's floor;
- the hay door's stand clear of both, so stepping out of the lane into
  the doorway is a straight line;
- and the ladder's end of the loft bare, because that is where you
  arrive and arriving into furniture is how a room says it is full.

`barn::tests::the_loft_is_walked_from_the_ladder_to_the_hay_door` walks
it. Nothing in the arithmetic of placing five heaps, two bales and two
door leaves says a body fits between them.

## Hay is a drift of mounds

One dome the length of the wall is a hill and reads as landscape. Five
that overlap, each a different size and each turned a different way about
its own axis, read as something forked off a cart by hand.

The wheel is coarse on purpose. `barn::hay_mesh` is eleven round and five
up, where a barrel is thirty-two: the first cut at twenty-four and ten
came out a row of smooth pillows. An angular silhouette is most of what
says loose, and the profile is fat almost to the top so the shoulder is
steep rather than domed.

What stops you is two thirds of what is drawn. A dome boxed to its own
footprint is a wall of air a hand's breadth out from where the hay looks
solid, and walking into one is how you find out. Inside `barn::hay_solid`
you are in the hay and stopped by it; outside it you are wading in, which
is what loose hay does.

The colour is `aim::VILLAGE_SACK` lifted and warmed rather than a new
constant, because `aim.rs` is under the voice signature and the bales'
own drab is the right thing to be lighter than.

## What the beams had to do

The tie beams sat at 0.62 of the barn's height, which spec 0283 had
raised just far enough to stand under: one metre over the boards. That is
enough for a body and not enough for a room. A hay door is nearly two
metres on its own, a lantern has to hang clear of a head, and a hoist
beam goes over the door.

They are a hand under the wall plate now, which is where a tie beam
belongs anyway and gives the loft two metres and a fifth. Three
requirements decide the height and each says its own number: where a tie
beam goes, what a body standing on the loft needs, and what the hoist
needs. Written as one they came out 0.01 and 0.03 apart at one point in
the day, which is exactly when two numbers written as one start to drift.

## The lantern hung in the doorway

`barn::loft_lamp` was the middle of the loft and `barn::hay_door_deep` is
the middle of the loft, so from the lane the one view the loft has out
had a white slab across it. Two questions whose answers happened to
agree. The lamp's question is the walk's: where somebody crossing the
loft wants light. It is over the lane now, between the hay door and the
ladder, and hung from the tie beam that crosses the loft rather than from
the eaves, there being a beam up there to hang from since this spec.

It is 1.7 over the boards and was 1.35, which is face height, and from
the head of the ladder that was the same white slab in a different place.

## The rest of it

The bales have twine round them, two straps the short way, which is what
makes a bale a bale rather than a crate. They moved off the middle of the
loft to its open edge: the middle is the hay door's, and the edge is
where they say what they are for.

A pitchfork stands in the far heap with its handle up, turned on
`cellar::peg_mesh` rather than boxed, with three boxed tines, since at
twelve millimetres across nothing else shows.

## The hay was a bread roll

Written here first: that hay must not read as turned, that a coarse wheel
leaves an angular silhouette, and that eleven facets round and five up
would therefore do it. The second of those is false, and the first two
being true is what made it convincing.

`cellar::turned` finishes with `MeshData::compute_normals`, which averages
each face's normal into every corner it touches. Averaged round a closed
wheel that is a smooth dome whatever the facet count, so the heaps came
out smooth pale lumps. Jake asked what the round things were supposed to
be, which is the fairest way anybody has put it.

Two things were wrong and both had to go.

**Every facet now carries its own normal.** The mesh builds its own
vertices instead of calling `turned`: four corners a face, nothing shared,
so each face catches the light alone and the surface reads as a crumple
rather than a sphere.

**And the heap is not a surface of revolution.** A wheel is a dome however
it is shaded, so the waist wanders with the angle as well as the height,
in sharp narrow valleys rather than gentle waves, because what the
silhouette wants is notches between clumps. It wanders inward only, so the
heap stays inside the box it is given and nothing else on the loft moves.

## And a faceted lump is a boulder

Shading and silhouette got the heaps as far as loose stuff. What they
could not say is which loose stuff, because a crumpled lump the colour of
straw is a rock the colour of straw.

Hay is the material that will not lie down. What you recognise across a
barn is the few stems standing out of the pile, and no amount of work on
the pile gives you that. Fourteen stray stalks a heap, each a hair's
thickness, rooted about three quarters of the way out and leaning out and
up.

Rooting them is the part that needed care twice. The skin is thirteen flat
facets round, so between two samples it cuts inside the curve `hay_waist`
draws and is deepest at the bottom of a notch: a stalk rooted at the curve
stands in the air beside the heap. Rooted deeper and left the same length
they came out as stubble, so the length went up with the depth. That is
also why `hay_waist` is now a function with a name instead of arithmetic
inside the mesh. Two guesses at where the skin is will not agree, and one
of them was already wrong.

## Almost hay

Jake, on the first pass of stalks: *this almost looks like hay. needs a
lot of work.* Four things were wrong and they are listed in the order
they mattered.

**A dozen long stalks are quills.** You could count them, which means
they were objects and not texture, and a heap with a dozen spines is a
hedgehog. Loose hay is a great many short wisps: sixty-four a heap now at
half the length and two thirds the thickness.

**They were rooted against the curve and not against the skin.** The mesh
is nineteen flat facets round and a chord cuts inside the curve it was
sampled from, so at this length the difference is most of what shows of
one stalk. `hay_skin` works out where the drawn surface actually is, and
the stalks root at nine tenths of that. Rooting on `hay_waist` instead
puts a stalk at exactly 1.0000 of the drawn skin, which is the test's own
control and was the bug.

**The facets were too few and too alike.** Nineteen by nine rather than
thirteen by six, the notches deeper and sharper with a third and finer
term over them, and every facet's normal thrown a few degrees off true.
Two facets at almost the same angle take almost the same light and the
surface comes back smooth in all but name.

That last one was overdone first: the normal was lerped a sixth of the way
toward a vector whose three parts each ran from minus one to one, so it
moved by tens of degrees and some faces turned away from the light
altogether. The heaps came out blotched like something gone bad in a
cellar. Normalised first and lerped a tenth, it is grain.

**And the heaps stood up like boulders.** Lower by about a quarter and
wider, so they sprawl and overlap instead of each being its own rock.

## Tests

- `barn::tests::every_stray_stalk_is_rooted_in_the_hay_and_stands_out_of_it`,
  which measures each stalk's foot and tip against the skin at that angle
  and height. Controlled both ways: the foot pushed out past the skin,
  which leaves it standing in the air, and the stalks shortened to five
  centimetres, which buries every tip.
- `barn::tests::the_hay_is_faceted_and_not_smooth`, which counts the
  corners carrying more than one normal. Controlled by taking each
  vertex's normal from its own position, which is what smooth shading
  leaves and which drops the count to nought. Controlled first by giving
  every corner of a face the first corner's normal, which it passed,
  because neighbouring faces still disagreed at a shared position: the
  control has to make the duplicates agree, not make one face flat.
- `barn::tests::a_hay_heap_is_not_turned_on_a_wheel`, which measures the
  waist all the way round at one height. Controlled with the wander taken
  out, which leaves every reading within a millionth of every other.

- `barn::tests::the_loft_is_walked_from_the_ladder_to_the_hay_door`.
  Controlled with the heap between the ladder and the door widened across
  the lane, which leaves the body at the near shoulder of it. Controlled
  first with the heap at the far end widened instead, which it walked
  past, and which is the control that proves a control: the obstacle has
  to be on the path.
- `barn::tests::the_loft_has_headroom` already held the beams off a
  standing body and holds the raised ones unchanged.
