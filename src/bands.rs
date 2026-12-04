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
    let hands = std::thread::available_parallelism().map_or(4, |many| many.get()) as u32;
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
}
