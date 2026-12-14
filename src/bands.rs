//! Per-texel work split into bands of rows, one band a core.
//!
//! The shape is the one spec 0081 built for the moon and `mandel` built
//! for the wall, written once here because both of those grew their own
//! copy and the second one shipped broken.
//!
//! **Because a picture built a texel at a time is the whole of a startup.**
//! The sky's six shells and the world's map are two million texels each,
//! every one of them a sum of octaves worked out from its own coordinates
//! and nothing else, and on one thread that was most of the thirteen
//! seconds the arcade took to open.
//!
//! **A band of rows and not a row.** Every point splits perfectly, so the
//! only cost is handing the work out, and handing out a thousand rows costs
//! more than the rows do.

/// Rows nought to `tall`, worked out at once and joined back in order.
///
/// `row` is handed one row's number and gives back that row's texels, so a
/// loop over a picture becomes this with its outer `for` taken off.
#[cfg(not(target_arch = "wasm32"))]
pub fn by_row<T: Send>(tall: u32, row: impl Fn(u32) -> Vec<T> + Sync) -> Vec<T> {
    let hands = hands() as u32;
    let deep = tall.div_ceil(hands).max(1);
    let row = &row;

    std::thread::scope(|scope| {
        let bands: Vec<_> = (0..hands)
            .map(|n| {
                let from = (n * deep).min(tall);
                let to = ((n + 1) * deep).min(tall);

                scope.spawn(move || (from..to).flat_map(row).collect::<Vec<T>>())
            })
            .collect();

        bands
            .into_iter()
            .flat_map(|hand| hand.join().expect("a band of a picture"))
            .collect()
    })
}

/// The same in a browser, which has one thread.
///
/// **And this half is the whole point of the module.** `std::thread::scope`
/// panics the moment it spawns under wasm, and the arcade once died building
/// the moon for four days because this shape was copied without it:
/// `moon::at_once` carries the account. Written here once so a third copy
/// cannot be made without it.
#[cfg(target_arch = "wasm32")]
pub fn by_row<T>(tall: u32, row: impl Fn(u32) -> Vec<T>) -> Vec<T> {
    (0..tall).flat_map(row).collect()
}

/// How many hands this machine has to give, and one in a browser.
///
/// **One answer and not three.** `spa::crews` clamped to eight,
/// `bands::by_row` fell back to four and `village::in_bands` fell back to
/// one, which is three guesses at the same question. The clamp is the one
/// worth keeping: past eight the bands are small enough that handing them
/// out is most of the work.
pub fn hands() -> usize {
    #[cfg(target_arch = "wasm32")]
    return 1;

    #[cfg(not(target_arch = "wasm32"))]
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 8)
}

/// A list of pieces of work, each worked out at once and handed back in the
/// order they were given.
///
/// **The other shape, and the one four copies were made of.** [`by_row`] is
/// for a picture whose rows are all the same work; this is for a handful of
/// jobs that are not. The tub's caustic, its foam, the sheet under the foam
/// and the sheet's own bands were each written with a bare
/// `std::thread::scope`, and so was the village street's bake, and every one
/// of them panics in a browser the moment it spawns.
///
/// **It is a panic and not a slow frame**, which is why this matters more
/// than it reads. Spec 0290. wasm has one thread, `scope.spawn` is
/// unsupported there, and the arcade's whole browser build died on the
/// first bake that reached one. It had been dead on the live site for four
/// days before anybody loaded the page.
///
/// Serial in a browser, in the order given, which is the same answer at the
/// pace one thread can give it.
#[cfg(not(target_arch = "wasm32"))]
pub fn done<T: Send, F: FnOnce() -> T + Send>(jobs: Vec<F>) -> Vec<T> {
    std::thread::scope(|crew| {
        let hands: Vec<_> = jobs.into_iter().map(|job| crew.spawn(job)).collect();

        hands
            .into_iter()
            .map(|hand| hand.join().expect("a hand of the work"))
            .collect()
    })
}

/// The same in a browser, which has one thread. See [`by_row`].
#[cfg(target_arch = "wasm32")]
pub fn done<T, F: FnOnce() -> T>(jobs: Vec<F>) -> Vec<T> {
    jobs.into_iter().map(|job| job()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture built in bands is the picture built in one piece.
    ///
    /// **Fifty seven rows of thirteen**, neither a multiple of any core
    /// count this runs on, so the last band is short and a band boundary
    /// falls inside the picture rather than off its end.
    ///
    /// Its control is the join: handed back out of order, or a short last
    /// band dropped, this fails. Run on 2026-12-04 by reversing the
    /// handles before the join, which failed on the first texel, 728
    /// where nought belongs.
    #[test]
    fn a_picture_built_in_bands_is_the_one_built_in_one_piece() {
        let (tall, wide) = (57u32, 13u32);
        let one_piece: Vec<u32> = (0..tall)
            .flat_map(|row| (0..wide).map(move |column| row * wide + column))
            .collect();

        assert_eq!(
            by_row(tall, |row| (0..wide)
                .map(|column| row * wide + column)
                .collect()),
            one_piece
        );
    }

    /// And a list of jobs comes back in the order it was given.
    ///
    /// **Order is the whole of what this can get wrong.** Each job is
    /// worked out somewhere else and they finish in whatever order they
    /// finish in, so a collect over the handles as they come ready would
    /// pass every test that only counts them. Its control is the same one
    /// above: reversing the handles before the join fails this on the
    /// first element.
    #[test]
    fn jobs_come_back_in_the_order_they_were_given() {
        let out = done((0..9u32).map(|n| move || n * n).collect());

        assert_eq!(out, vec![0, 1, 4, 9, 16, 25, 36, 49, 64]);
    }

    /// Nothing outside this module spawns a thread of its own.
    ///
    /// **Because the browser build has no way to say so.** It compiles,
    /// it ships, and it panics on the first bake that reaches a spawn,
    /// which is a thing no test in this repo runs and no gate here
    /// builds. Four copies of that shape were written before one was
    /// loaded in a browser. This is the account that stops the fifth.
    ///
    /// Read off the source, the way `keys::tests` reads
    /// `process_keyboard`, because what it is guarding is a thing you
    /// write rather than a thing you call.
    #[test]
    fn only_this_module_spawns_anything() {
        let mut wrote = Vec::new();

        for file in std::fs::read_dir("src").expect("the source") {
            let file = file.expect("a source file").path();

            if file.extension().is_none_or(|is| is != "rs") {
                continue;
            }

            let name = file
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .to_string();
            let text = std::fs::read_to_string(&file).expect("a source file");

            if name == "bands.rs" {
                continue;
            }

            for (n, line) in text.lines().enumerate() {
                let spawns = line.contains("thread::scope") || line.contains("thread::spawn");
                let said =
                    line.trim_start().starts_with("//") || line.trim_start().starts_with("///");

                if spawns && !said {
                    wrote.push(format!("{}:{}", name, n + 1));
                }
            }
        }

        assert!(
            wrote.is_empty(),
            "{:?} spawn threads of their own, which panics in a browser: \
             go through bands::done or bands::by_row",
            wrote
        );
    }
}
