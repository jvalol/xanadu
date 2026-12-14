# 0286: A wall is not one colour

**Status:** implemented
**Date:** 2026-12-13

Jake, having walked the village's rooms: *all the walls, floors, ceilings,
are bland with no character or texture. we can improve that.*

He was right, and the reason was specific rather than general. Everything
the machinery needs was already here and the village simply was not using
it. `carpet.rs` makes boards, staves, grain, siding, riven, stonework,
mottle, weave and wear; the arcade's four rooms are built out of them; the
engine draws `push_textured` and `push_bumped` and the barn's outside has
worn siding on it since spec 0068. Every slab inside a village building
went through `push_material`, which is a colour and nothing else. Eight
buildings, three storeys of most of them, and each room was four faces of
one brown and one cream.

## A cube's picture is one tile

What stands in the way is the thing the arcade solved in the nook: a cube's
texture runs nought to one on every face whatever the face is, so a boarded
floor drawn as one slab is a single plank as wide as the room. The nook
answered it with a tile count on a quad. Out here the slabs are cubes and
also colliders, so the tiling is geometry: `village::patches` cuts a slab
into boxes about a tile across and each takes the picture once.

The patches divide the slab evenly rather than being cut to a fixed size
with a short one left at the end. A short patch takes a whole picture too,
so its planks come out narrow and the last stride of every room is visibly
finer than the rest; dividing evenly moves that error into the plank's
width, which wanders a little from room to room and which nobody can see
because no two rooms are in view at once.

`patches` works out the thin way for itself, so a floor lying down and a
wall standing up are one function and not two.

## The floor the chapel never had

`Built::open_to_the_roof` meant the barn for exactly as long as the barn was
the only building with no storey over it. Spec 0285 made the chapel the
second one, and the chapel has had a beaten earth floor under its pews
since the day it was built. Nobody looked down. Earth asks for
`Kind::Barn` now, which is the question it was always asking.

## Limewash is not masonry

The walls took `carpet::mottled` first, which is what the garden's west
wall wears. Its broad term is one roll per seven pixels across and one
pixel down, and over a metre and a bit of a bedroom wall that is coursed
stonework: the village's houses came out rendered on the inside. On a tile
the size of the garden's panel the same picture is grain. A number that is
right at one size is not a general answer.

So `carpet::limewash` is its own picture. What a wall of lime has is cloud,
broad soft patches where the brush loaded and lifted, nothing with an edge,
and a faint vertical drag over it: two wrapping lattices of smooth noise, a
third finer one squashed down the wall, and a little grain.

The outside of a house takes it too, a wall slab having two faces. Spec
0123 ruled a grain off the facades, and it stands: what it ruled out is the
boarding that makes a house look built out of planks, and a limewash is
what render is.

## One tone a surface

The first pass gave every patch a wobble of its own worked out from where
it lay, which drew the tiling rather than hiding it: a wall in soft bands a
tile wide and a floor in squares. The picture already varies and that is
where the variety belongs.

That wobble was also a scalar multiplying a `Vec4`, so it took the alpha
with it. A wall at 0.96 alpha is a wall you can see the orchard through,
and the first pictures had autumn leaves and conifers standing up the
inside of a bedroom. The same fault as the chancel step in spec 0285, four
days apart.

Finding it took four renders of bisecting, and the thing that found it was
rendering the patches with no texture at all and watching the leaves stay.
The engine's own `coplanar` check reported nothing the whole time, which
was the useful answer: not a fault, so stop looking for one.

## The village's own tile

`FLOOR_TILE` is 3.6 and not `carpet::BOARD_TILE`, which is 2.4. They would
have agreed and they are not the same question. The nook is one small floor
seen from a chair; out here the same picture is laid on every floor and
every ceiling in eight buildings, and its butt joints repeating every
couple of strides read as a grid of panels rather than as boards. Wider
planks, fewer lines.

That left the joints lining up into a grid at whatever pitch the tile
takes, which a boarded ceiling does not do, and it is why `carpet` has the
village's own flooring as well as its own tile.

Four pictures rather than one, picked by where the patch lies, the way the
barn's siding has been since spec 0068. One picture laid over a whole
floor puts every butt joint on a grid, and a grid is the one thing the eye
reads as a pattern rather than as a floor.

Sixteen planks across a tile rather than the nook's six. At the village's
3.6 the nook's six come out a shade over half a metre wide, which is a
barn door.

And a bump map, so the gap at a plank's edge is a groove the light runs
along rather than a dark line somebody painted on. Spec 0287 found the
same thing for the hay on the same afternoon: a surface with nothing but a
colour on it has only its own shading to show, and shading alone is what
reads as flat.

## The joists

A lid laid flat overhead is the one surface in a room with nothing on it
at all, and boards alone did not fix that: it went from four metres of one
brown to four metres of the same board. The joists are what the ceiling
actually wanted.

They hang a hand below the boards at a span of a hand and a half, which is
what carries a floor you walk on and is close enough that a room reads as
ceiled rather than as beamed, and they run the short way, which is the way
a joist spans.

`village::joists` takes a piece of a lid rather than a building and a
floor, and that is the whole design. The shell has already cut the lid
round the stairwell, so joists worked out per piece stop at the well
without being told it is there. Worked out across the building, every one
of them would run over the hole you climb through, a hand under the
boards, which is where your head goes.

Only under a lid with a room over it, or under the top one of a house. The
barn and the chapel are open to their own roofs, and a roof is carried by
the frame they already have.

## The skirting

There was one already and it was four strips round the one room a cabin
had when spec 0280 wrote it. That held for exactly as long as a cabin was
one room: spec 0282 made every storey a room, so the two floors over the
fire in every house went without, and so did the whole chapel. It also ran
straight across the doorway, which nobody had looked down at.

It moves to `village::skirting`, which takes a building and a floor, and
every opening is offered to the cut. Only a doorway takes it: a window's
foot stands a metre up and a lancet's higher, so a skirting is the one
trim at the height a door is open at.

The back of each strip is buried a hair in the wall rather than laid
against its face. Two drawn faces in one plane is the fault this building
has hit more than any other, and a centimetre costs nothing.

The barn gets none. It has an earth floor and is the one building out here
that is not a room.

## The head of the wall

The skirting went in at the foot and the head had nothing, so this is its
partner. **A wall plate and not a cornice.** A cornice is plaster and
belongs to a plastered ceiling; these rooms have their joists showing, and
what belongs at the head of a wall under open joists is the timber they
sit on. It also keeps the trim out of the joists' way, a moulding standing
proud at that height running straight through every one of them.

Where the joists are, by the same rule they take: the barn and the chapel
are open to their own roofs and have neither.

It hangs 21 centimetres against the joists' 12, so a joist's end runs into
it rather than stopping flush with it. A joist is housed in a plate and
that is what the two of them are for.

One tone for both, since they are the same stick of timber.

It is a quiet thing and that is measured rather than guessed: it holds
2.7 per cent of the frame from a standing pose in a bedroom, at 135 against
the wall's 191. Visible, not loud, which is what a wall plate is.

The four runs round a room are now written once in `village::bands` and
the skirting takes them too. Two lists of one thing drift, and a skirting
and a plate are the same four boxes at different heights.

## Nor is a dresser, or a pew, or a joist

Jake, after the dresser went in: *the wood texture reads bland.* It was
not bland, it was absent. Every stick of joinery in the village was a
flat colour with nothing on it, so the only thing telling a drawer front
from a door panel was the shading at its edge.

The boards are cut already. `carpet::grained` is five flat-sawn boards
with cathedral figure and the cellar's panelling has stood on them since
spec 0068, so this is a picker and six draw sites, not a texture.

One board a piece, picked by where the piece lies. Every piece off the
same picture is every piece out of the same tree in the same place, which
no joinery ever is.

**Only what is sawn.** Stone, linen, soot, iron and glass do not come out
of a log, and the chapel and the barn each drew their whole room from one
chain of boxes with a colour apiece. Both chains are split in two now by
what a thing is made of, which is a line of code and the only honest way
to ask the question: a box does not know what it is, and guessing from
its colour is a float comparison waiting to drift.

**A floor is not joinery.** The barn's loft went into the sawn half with
everything else and came back with one board's figure blown up over four
metres by nine, the arches reading as scallops the size of your head.
That is the fault the cellar's shaft was left plain to avoid. It takes
the village's flooring in patches now, like every other floor here, which
is what it always should have had.

## A floor is not a wall laid down

Jake, 2026-12-13: *add detail, texture, mip maps, reflective lighting on
surfaces where it makes sense like floors and ground.*

**Mip maps were already there** and are worth saying so rather than
pretending to add: `TextureData::from_pixels` builds the whole chain down
to one texel, every level is uploaded, and the sampler runs trilinear with
sixteen samples a texel. Nothing in this room had to change for that.

**The sheen.** Everything out here was drawn at `aim::MATTE`, a shininess
of 64, which is a lobe so broad that a horizontal surface under a high sun
shows nothing of it anywhere a standing body can stand. The street had a
normal map on it and no light ever found it. `village::SHEEN` is 190,
about three times as tight, which is what a swept stone street and a
scrubbed board floor return at a glancing angle, and a long way short of
`aim::WET` at 420, which is a puddle. It goes on the street and on floors
and boards, and not on ceilings: a board floor is swept and a ceiling is
not, and the highlight is what says which of the two a surface is when
both are cut from the same plank.

**And the grain.** A plank was a flat tone with a groove either side,
which at any distance is a painted stripe. Each one carries its own
flat-sawn figure now, baked by the same `carpet::figure` the joinery uses
and read stretched onto the plank, so the arches keep a board's
proportions whatever the plank's own texels come to.

That last one needed the picture to grow. A tile is 3.6 metres, so 384
across is nine millimetres a texel and a growth ring is two or three: the
first bake came out as rows of dashes rather than as arches, which is spec
0123's fault in another room, the detail falling under a texel. 768 is
four and a half millimetres and the rings hold. Four pictures and four
bumps at that size is nineteen megabytes against five, built once.

## Tests

- `village::tests::no_plate_runs_across_an_opening`, which is the claim the
  plate makes by not cutting itself: a door's head is the better part of a
  metre below the head of the wall. Controlled by hanging the plate 1.2
  rather than 0.21, which puts it across a cabin's window.

- `village::tests::no_skirting_runs_across_a_doorway` — the doorway taken
  as the hole through the wall and not as the leaf, since a door stands
  open out here and what you walk over is the opening.
- `village::tests::no_joist_runs_across_the_stairwell` — and that a joist
  hangs below its lid rather than standing on it, the two being a sign
  apart and the wrong one invisible.
- `village::tests::the_patches_of_a_slab_fill_it_and_no_more` — every patch
  lies inside the slab and together they fill it, so there is no hole to
  see the orchard through and nothing poking out of the house.
