# 0290 Nothing spawns a thread but `bands`

**Status:** implemented
**Date:** 2026-12-14

## Goal

The browser build runs. It had not, on the live site, for four days, and
nobody could have known: it compiles, it ships, and it panics on the first
bake that reaches a spawn. The tub's foam took a bare `std::thread::scope`
on 2026-12-09 and the nightly rebuild carried it up on the 10th; the village
street took another on the 13th. Neither was looked at in a browser until
Jake asked what it would take to show somebody the project.

Jake, asking what the shortest path would be to showing somebody the whole
project on a machine with no Rust on it: the answer is one link to
`blitzkit.jva.lol/arcadium/`, and the link was a black screen.

## Behavior

**A browser's wasm has one thread and `std::thread::scope` panics there the
moment it spawns**, with `failed to spawn thread: operation not supported on
this platform`, before the first frame.

**`bands` is the only module that spawns anything.** It has two shapes and
each has a wasm half:

- `bands::by_row(tall, row)`, for a picture whose rows are all the same work.
- `bands::done(jobs)`, for a handful of jobs that are not, handed back in
  the order they were given.
- `bands::hands()`, for how many of them to make, which is one in a browser.

**Serial in a browser, in the order given**, which is the same answer at the
pace one thread can give it.

**Everything else goes through those.** The moon's ground, the mandelbrot
wall, the tub's caustic, its foam, the sheet under the foam, that sheet's own
bands and the village street's bake were seven sites and four shapes, two of
them with a correct wasm half and five without.

**And `hands` is one answer where there were three.** `spa::crews` clamped to
eight, `by_row` fell back to four and `village::in_bands` fell back to one.
The clamp is the one worth keeping: past eight the bands are small enough that
handing them out is most of the work.

## How this was allowed to happen four times

Spec 0081 built the shape for the moon. `mandel::worked_out` had already
answered the same question for the wall, and the moon's copy took the shape
of that code without the half that made it run: the arcade handed out a black
screen for four days in November. `bands` was written then, with its own
comment saying it was written once *so a third copy cannot be made without
it*, and four more were made anyway, because a module nobody has to call is a
module nobody calls.

**What was missing was not the module. It was the test.**
`bands::tests::only_this_module_spawns_anything` reads every file under `src`
and fails on a `thread::scope` or a `thread::spawn` outside `bands.rs`. Read
off the source, the way `keys::tests` reads `process_keyboard`, because what
it guards is a thing you write rather than a thing you call.

**The gate builds the wasm and never loads it**, which is still true and is
the hole under all of this. A test that reads the source is what a repo can
hold cheaply; a browser running the build is not.

## Acceptance criteria

- No file outside `bands.rs` spawns a thread. — `bands::tests::only_this_module_spawns_anything`
- A list of jobs comes back in the order it was given. — `bands::tests::jobs_come_back_in_the_order_they_were_given`
- A picture built in bands is the picture built in one piece. — `bands::tests::a_picture_built_in_bands_is_the_one_built_in_one_piece`

### Verified by hand

- The build loads in a browser. — `./build-web xanadu`, serve `blitzkit/site/public` and open `/arcadium/`. Done 2026-12-14, which is how the five dead days were found.

## Out of scope

**Making it quick.** Every one of those bakes is now serial in a browser, and
the street's three million texels are the worst of them: the hall took about
forty seconds to arrive here against a second or two natively. That is a
separate question and a real one.

**Threads in a browser at all.** wasm can have them, with a shared memory
build, cross-origin isolation headers and a worker pool. Each of those is a
thing to get wrong on a static host, and none of it is wanted for a page that
has to load once.
