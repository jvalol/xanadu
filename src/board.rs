//! The game on the chess table: the position, the rules, and an
//! opponent to play them against. Spec 0360.
//!
//! **The rules and not nearly the rules.** A set that refuses a legal
//! castle, or lets a king stand in check, is a set you stop trusting on
//! the move it happens, and after that every refusal reads as the
//! program's fault rather than yours. So castling has all five of its
//! conditions, en passant is legal on the one move it is legal on, a
//! pinned piece does not move, and the whole tree is counted against
//! numbers somebody else worked out: see `tests::perft_from_the_start`
//! and its neighbours.
//!
//! **Separate from `chess`, which is the room.** That file is the
//! table, the chairs, the fire and the shapes the pieces are turned to.
//! This one would not change if the table were round.

use crate::chess::Piece;

/// Where a piece is, as `rank * 8 + file`, with file 0 the a file and
/// rank 0 white's own back rank.
///
/// The same two numbers `chess::square` lays a piece out by, so a square
/// here and a square on the table are one number read twice rather
/// than two accounts of one board.
pub type At = u8;

pub const FILES: u8 = 8;

pub fn at(file: u8, rank: u8) -> At {
    rank * FILES + file
}

pub fn file_of(at: At) -> u8 {
    at % FILES
}

pub fn rank_of(at: At) -> u8 {
    at / FILES
}

/// A move, as the two squares and what a pawn turned into.
///
/// **Castling is the king moving two files and nothing else**, and en
/// passant is a pawn going diagonally onto an empty square. Both are
/// read back out of the position rather than carried here, because a
/// move that says what kind of move it is can be told a lie by whoever
/// builds it, and the position cannot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: At,
    pub to: At,
    pub promotes: Option<Piece>,
}

impl Move {
    pub fn new(from: At, to: At) -> Self {
        Move {
            from,
            to,
            promotes: None,
        }
    }

    /// The move in the long notation a computer writes, which is what
    /// a test failure should print: `e2e4`, `a7a8q`.
    pub fn long(&self) -> String {
        let square = |at: At| {
            format!(
                "{}{}",
                (b'a' + file_of(at)) as char,
                (b'1' + rank_of(at)) as char
            )
        };

        format!(
            "{}{}{}",
            square(self.from),
            square(self.to),
            match self.promotes {
                Some(Piece::Queen) => "q",
                Some(Piece::Rook) => "r",
                Some(Piece::Bishop) => "b",
                Some(Piece::Knight) => "n",
                _ => "",
            }
        )
    }
}

/// Which castles are still to come, in the order white's near side,
/// white's far side, black's near, black's far.
///
/// Near is the king's side, which is where the king starts: the h
/// file. Said in those words rather than in letters because the board
/// this is drawn on has no letters on it.
const NEAR_WHITE: usize = 0;
const FAR_WHITE: usize = 1;
const NEAR_BLACK: usize = 2;
const FAR_BLACK: usize = 3;

/// How a game ended, or that it has not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// Still being played, and whether the piece to move is in check.
    Playing {
        checked: bool,
    },
    /// Mated, and who won.
    Mate {
        white_won: bool,
    },
    Stalemate,
    /// Drawn some other way: nothing has happened for fifty moves,
    /// the same position has stood three times, or neither side has
    /// the pieces to mate with.
    Drawn(Why),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Fifty,
    Thrice,
    TooFewMen,
}

impl How {
    /// How a finished game is written at the foot of its move list.
    pub fn result(&self) -> Option<&'static str> {
        match self {
            How::Playing { .. } => None,
            How::Mate { white_won: true } => Some("1-0"),
            How::Mate { white_won: false } => Some("0-1"),
            _ => Some("1/2-1/2"),
        }
    }

    pub fn over(&self) -> bool {
        !matches!(self, How::Playing { .. })
    }
}

/// A position, and nothing about the game that reached it.
///
/// **Copied rather than borrowed, and small enough to be.** Two
/// hundred bytes on the stack, which is what lets `moves` ask whether
/// a move leaves a king in check by playing it on a copy: the clear
/// way to write the rule, and the only way it stays clear through
/// castling and en passant. A board that carried the game's own
/// record with it would make that copy an allocation, and the search
/// makes five million of them.
#[derive(Clone, Copy)]
pub struct Board {
    pieces: [Option<(Piece, bool)>; 64],
    pub white_to_play: bool,
    castles: [bool; 4],
    /// The square a pawn that has just come two may be taken on.
    passing: Option<At>,
    /// Half-moves since a pawn moved or a piece came off, for the fifty.
    pub still: u32,
}

impl Default for Board {
    fn default() -> Self {
        Self::start()
    }
}

impl Board {
    /// The opening position.
    ///
    /// **Read off `chess::pieces`** rather than written out again, so the
    /// set on the table and the position in the rules cannot start the
    /// game disagreeing about which of the middle files is the queen's.
    /// That one is decided by the chequer, in `chess::queens_file`, and
    /// a second account of it here would be a second account of the
    /// board's own colours.
    pub fn start() -> Self {
        let mut pieces = [None; 64];

        for stands in crate::chess::opening() {
            pieces[at(stands.file, stands.rank) as usize] = Some((stands.piece, stands.white));
        }

        Board {
            pieces,
            white_to_play: true,
            castles: [true; 4],
            passing: None,
            still: 0,
        }
    }

    pub fn piece_at(&self, at: At) -> Option<(Piece, bool)> {
        self.pieces[at as usize]
    }

    /// Where one side's king is standing, if it is on the board at all.
    ///
    /// An `Option` because the tests set positions up by hand and a
    /// position with no king is a position somebody mistyped, which
    /// should come back as no legal moves rather than as a panic.
    pub fn king(&self, white: bool) -> Option<At> {
        (0..64).find(|&square| self.pieces[square as usize] == Some((Piece::King, white)))
    }

    /// Everything the side to move may actually play.
    pub fn moves(&self) -> Vec<Move> {
        let mine = self.white_to_play;

        self.pseudo()
            .into_iter()
            .filter(|one| {
                let mut after = *self;
                after.lay(*one);
                match after.king(mine) {
                    Some(king) => !after.hit(king, !mine),
                    None => false,
                }
            })
            .collect()
    }

    /// How the game stands for whoever is to move.
    pub fn how(&self) -> How {
        let mine = self.white_to_play;
        let checked = match self.king(mine) {
            Some(king) => self.hit(king, !mine),
            None => false,
        };

        if self.moves().is_empty() {
            return match checked {
                true => How::Mate { white_won: !mine },
                false => How::Stalemate,
            };
        }

        // **The fifty is counted in half-moves and said in whole
        // ones**, which is the one place this rule is routinely got
        // wrong by a factor of two.
        if self.still >= 100 {
            return How::Drawn(Why::Fifty);
        }

        if self.too_few_pieces() {
            return How::Drawn(Why::TooFewMen);
        }

        How::Playing { checked }
    }

    /// Whether what is left on the board can mate at all: a lone king
    /// against a lone king, or against one bishop or one knight.
    fn too_few_pieces(&self) -> bool {
        let mut minor = 0;

        for square in 0..64u8 {
            match self.pieces[square as usize] {
                None | Some((Piece::King, _)) => {}
                Some((Piece::Bishop, _)) | Some((Piece::Knight, _)) => minor += 1,
                _ => return false,
            }
        }

        minor <= 1
    }

    /// Plays a move, which is assumed to be one `moves` gave.
    pub fn play(&mut self, one: Move) {
        let taking = self.pieces[one.to as usize].is_some()
            || matches!(self.pieces[one.from as usize], Some((Piece::Pawn, _)))
                && Some(one.to) == self.passing;

        let pawn = matches!(self.pieces[one.from as usize], Some((Piece::Pawn, _)));

        self.lay(one);
        self.white_to_play = !self.white_to_play;

        self.still = match taking || pawn {
            true => 0,
            false => self.still + 1,
        };
    }

    /// Whether that move takes a piece or moves a pawn, which is what
    /// clears both the fifty's count and the threefold's record.
    pub fn resets(&self, one: Move) -> bool {
        self.pieces[one.to as usize].is_some()
            || matches!(self.pieces[one.from as usize], Some((Piece::Pawn, _)))
    }

    /// Moves the pieces and keeps the rights, without changing whose turn
    /// it is or counting anything. The half of `play` that `moves`
    /// needs in order to ask whether a king is left in check.
    fn lay(&mut self, one: Move) {
        let (piece, white) = match self.pieces[one.from as usize] {
            Some(what) => what,
            None => return,
        };

        // the taken pawn of an en passant, which is not on the square
        // the taker lands on
        if piece == Piece::Pawn
            && Some(one.to) == self.passing
            && self.pieces[one.to as usize].is_none()
        {
            let behind = at(file_of(one.to), rank_of(one.from));
            self.pieces[behind as usize] = None;
        }

        // the rook of a castle, which goes over the king and stands
        // beside it
        if piece == Piece::King && file_of(one.to).abs_diff(file_of(one.from)) == 2 {
            let rank = rank_of(one.from);
            let (rook, lands) = match file_of(one.to) > file_of(one.from) {
                true => (at(7, rank), at(5, rank)),
                false => (at(0, rank), at(3, rank)),
            };

            self.pieces[lands as usize] = self.pieces[rook as usize];
            self.pieces[rook as usize] = None;
        }

        self.passing =
            match piece == Piece::Pawn && rank_of(one.to).abs_diff(rank_of(one.from)) == 2 {
                true => Some(at(
                    file_of(one.from),
                    (rank_of(one.from) + rank_of(one.to)) / 2,
                )),
                false => None,
            };

        self.pieces[one.from as usize] = None;
        self.pieces[one.to as usize] = Some((one.promotes.unwrap_or(piece), white));

        // **The rights go when either end of a castle moves or is
        // taken**, which is four questions and not two: a rook that
        // never moves but is taken on its own square has still ended
        // that castle.
        for (slot, king, rook) in [
            (NEAR_WHITE, at(4, 0), at(7, 0)),
            (FAR_WHITE, at(4, 0), at(0, 0)),
            (NEAR_BLACK, at(4, 7), at(7, 7)),
            (FAR_BLACK, at(4, 7), at(0, 7)),
        ] {
            if one.from == king || one.from == rook || one.to == rook {
                self.castles[slot] = false;
            }
        }
    }

    /// Whether a side attacks a square, which is the question check,
    /// castling and the opponent's search all ask.
    ///
    /// **Attacks and not moves**, which is why this is not written in
    /// terms of `moves`: a square a pawn can only step onto is not a
    /// square it attacks, a king attacks a square it may not legally
    /// go to, and asking `moves` would ask whether a king is in check
    /// in order to answer whether a king is in check.
    pub fn hit(&self, square: At, by_white: bool) -> bool {
        let (file, rank) = (file_of(square) as i8, rank_of(square) as i8);
        let look = |df: i8, dr: i8| -> Option<(Piece, bool)> {
            let (f, r) = (file + df, rank + dr);
            match (0..8).contains(&f) && (0..8).contains(&r) {
                true => self.pieces[at(f as u8, r as u8) as usize],
                false => None,
            }
        };

        // a pawn, which takes toward the far side and so is found
        // toward the near one
        let back = match by_white {
            true => -1,
            false => 1,
        };

        for side in [-1i8, 1] {
            if look(side, back) == Some((Piece::Pawn, by_white)) {
                return true;
            }
        }

        for (df, dr) in [
            (1i8, 2i8),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ] {
            if look(df, dr) == Some((Piece::Knight, by_white)) {
                return true;
            }
        }

        for (df, dr) in [
            (1i8, 1i8),
            (1, -1),
            (-1, -1),
            (-1, 1),
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ] {
            if look(df, dr) == Some((Piece::King, by_white)) {
                return true;
            }
        }

        let straight = [(1i8, 0i8), (-1, 0), (0, 1), (0, -1)];
        let slant = [(1i8, 1i8), (1, -1), (-1, -1), (-1, 1)];

        for (ways, long) in [(straight, Piece::Rook), (slant, Piece::Bishop)] {
            for (df, dr) in ways {
                for step in 1..8i8 {
                    match look(df * step, dr * step) {
                        None => continue,
                        Some((piece, white)) => {
                            if white == by_white && (piece == long || piece == Piece::Queen) {
                                return true;
                            }
                            break;
                        }
                    }
                }
            }
        }

        false
    }

    /// Every move the pieces could make if a king in check were allowed.
    fn pseudo(&self) -> Vec<Move> {
        let mine = self.white_to_play;
        let mut out = Vec::with_capacity(48);

        for from in 0..64u8 {
            let (piece, white) = match self.pieces[from as usize] {
                Some(what) => what,
                None => continue,
            };

            if white != mine {
                continue;
            }

            let (file, rank) = (file_of(from) as i8, rank_of(from) as i8);
            let step = |df: i8, dr: i8| -> Option<At> {
                let (f, r) = (file + df, rank + dr);
                match (0..8).contains(&f) && (0..8).contains(&r) {
                    true => Some(at(f as u8, r as u8)),
                    false => None,
                }
            };

            match piece {
                Piece::Pawn => {
                    let ahead = match mine {
                        true => 1i8,
                        false => -1,
                    };
                    let home = match mine {
                        true => 1,
                        false => 6,
                    };
                    let last = match mine {
                        true => 7,
                        false => 0,
                    };

                    if let Some(one) = step(0, ahead) {
                        if self.pieces[one as usize].is_none() {
                            self.promoting(&mut out, from, one, rank_of(one) == last);

                            if rank == home {
                                if let Some(two) = step(0, ahead * 2) {
                                    if self.pieces[two as usize].is_none() {
                                        out.push(Move::new(from, two));
                                    }
                                }
                            }
                        }
                    }

                    for side in [-1i8, 1] {
                        if let Some(one) = step(side, ahead) {
                            let takes = match self.pieces[one as usize] {
                                Some((_, theirs)) => theirs != mine,
                                None => Some(one) == self.passing,
                            };

                            if takes {
                                self.promoting(&mut out, from, one, rank_of(one) == last);
                            }
                        }
                    }
                }
                Piece::Knight => {
                    for (df, dr) in [
                        (1i8, 2i8),
                        (2, 1),
                        (2, -1),
                        (1, -2),
                        (-1, -2),
                        (-2, -1),
                        (-2, 1),
                        (-1, 2),
                    ] {
                        if let Some(one) = step(df, dr) {
                            if self.pieces[one as usize].map(|(_, t)| t) != Some(mine) {
                                out.push(Move::new(from, one));
                            }
                        }
                    }
                }
                Piece::King => {
                    for (df, dr) in [
                        (1i8, 1i8),
                        (1, -1),
                        (-1, -1),
                        (-1, 1),
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                    ] {
                        if let Some(one) = step(df, dr) {
                            if self.pieces[one as usize].map(|(_, t)| t) != Some(mine) {
                                out.push(Move::new(from, one));
                            }
                        }
                    }

                    self.castling(&mut out, mine);
                }
                long => {
                    let ways: &[(i8, i8)] = match long {
                        Piece::Rook => &[(1, 0), (-1, 0), (0, 1), (0, -1)],
                        Piece::Bishop => &[(1, 1), (1, -1), (-1, -1), (-1, 1)],
                        _ => &[
                            (1, 0),
                            (-1, 0),
                            (0, 1),
                            (0, -1),
                            (1, 1),
                            (1, -1),
                            (-1, -1),
                            (-1, 1),
                        ],
                    };

                    for (df, dr) in ways.iter().copied() {
                        for far in 1..8i8 {
                            let one = match step(df * far, dr * far) {
                                Some(one) => one,
                                None => break,
                            };

                            match self.pieces[one as usize] {
                                None => out.push(Move::new(from, one)),
                                Some((_, theirs)) => {
                                    if theirs != mine {
                                        out.push(Move::new(from, one));
                                    }
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }

        out
    }

    /// A pawn's move, as the four it becomes on the last rank or the
    /// one it is anywhere else.
    fn promoting(&self, out: &mut Vec<Move>, from: At, to: At, last: bool) {
        match last {
            false => out.push(Move::new(from, to)),
            true => {
                for into in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                    out.push(Move {
                        from,
                        to,
                        promotes: Some(into),
                    });
                }
            }
        }
    }

    /// The castles, with all five conditions.
    ///
    /// The rights are still there, the squares between are empty, the
    /// king is not in check, and neither the square it passes over nor
    /// the one it lands on is attacked. The fifth is the one a quick
    /// version leaves out and the one that loses a game.
    fn castling(&self, out: &mut Vec<Move>, mine: bool) {
        let rank = match mine {
            true => 0,
            false => 7,
        };
        let home = at(4, rank);

        if self.pieces[home as usize] != Some((Piece::King, mine)) || self.hit(home, !mine) {
            return;
        }

        for (slot, rook_file, empty, over, lands) in [
            (
                match mine {
                    true => NEAR_WHITE,
                    false => NEAR_BLACK,
                },
                7u8,
                [5u8, 6, 6].as_slice(),
                5u8,
                6u8,
            ),
            (
                match mine {
                    true => FAR_WHITE,
                    false => FAR_BLACK,
                },
                0,
                [1u8, 2, 3].as_slice(),
                3,
                2,
            ),
        ] {
            if !self.castles[slot]
                || self.pieces[at(rook_file, rank) as usize] != Some((Piece::Rook, mine))
            {
                continue;
            }

            if empty
                .iter()
                .any(|file| self.pieces[at(*file, rank) as usize].is_some())
            {
                continue;
            }

            if self.hit(at(over, rank), !mine) || self.hit(at(lands, rank), !mine) {
                continue;
            }

            out.push(Move::new(home, at(lands, rank)));
        }
    }

    /// One number standing for the whole position, for the threefold.
    ///
    /// **Whose turn, the rights and the passing square are all in
    /// it**, because the threefold rule is about positions and two
    /// boards with the same pieces on them but a different side to move
    /// are two positions.
    pub fn key(&self) -> u64 {
        use std::hash::{Hash, Hasher};

        let mut hasher = std::collections::hash_map::DefaultHasher::new();

        for square in self.pieces.iter() {
            match square {
                None => 0u8.hash(&mut hasher),
                Some((piece, white)) => {
                    (*piece as u8 + 1).hash(&mut hasher);
                    white.hash(&mut hasher);
                }
            }
        }

        self.white_to_play.hash(&mut hasher);
        self.castles.hash(&mut hasher);
        self.passing.hash(&mut hasher);
        hasher.finish()
    }
}

/// What a piece is worth, in hundredths of a pawn, and what the search
/// is really made of.
///
/// **Rounded off a dozen programs that agree with each other.** A
/// knight and a bishop are not quite equal and the bishop is given
/// the ten points everybody gives it, which is the difference between
/// an opponent that swaps a bishop for a knight for nothing and one
/// that does not.
const WORTH: [i32; 6] = [100, 500, 310, 330, 900, 0];

impl Piece {
    fn worth(self) -> i32 {
        WORTH[self as usize]
    }
}

/// Where a piece would rather stand, in hundredths of a pawn, read from
/// white's side and turned over for black.
///
/// **The whole of what this opponent knows about chess beyond
/// counting.** Without it the search plays the first legal move of
/// equal value, which from the opening means a rook's pawn and a
/// knight on the rim; with it the pieces come out and the pawns take the
/// middle, which is enough to look like somebody playing.
const LIKES: [[i32; 64]; 6] = [
    // pawn: forward is worth something and the middle is worth more
    [
        0, 0, 0, 0, 0, 0, 0, 0, //
        5, 10, 10, -20, -20, 10, 10, 5, //
        5, -5, -10, 0, 0, -10, -5, 5, //
        0, 0, 0, 20, 20, 0, 0, 0, //
        5, 5, 10, 25, 25, 10, 5, 5, //
        10, 10, 20, 30, 30, 20, 10, 10, //
        50, 50, 50, 50, 50, 50, 50, 50, //
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    // rook: the open file it has not got yet, and the seventh
    [
        0, 0, 5, 10, 10, 5, 0, 0, //
        -5, 0, 0, 0, 0, 0, 0, -5, //
        -5, 0, 0, 0, 0, 0, 0, -5, //
        -5, 0, 0, 0, 0, 0, 0, -5, //
        -5, 0, 0, 0, 0, 0, 0, -5, //
        -5, 0, 0, 0, 0, 0, 0, -5, //
        5, 10, 10, 10, 10, 10, 10, 5, //
        0, 0, 0, 0, 0, 0, 0, 0,
    ],
    // knight: a knight on the rim is dim
    [
        -50, -40, -30, -30, -30, -30, -40, -50, //
        -40, -20, 0, 5, 5, 0, -20, -40, //
        -30, 5, 10, 15, 15, 10, 5, -30, //
        -30, 0, 15, 20, 20, 15, 0, -30, //
        -30, 5, 15, 20, 20, 15, 5, -30, //
        -30, 0, 10, 15, 15, 10, 0, -30, //
        -40, -20, 0, 0, 0, 0, -20, -40, //
        -50, -40, -30, -30, -30, -30, -40, -50,
    ],
    // bishop: off the back rank and onto a long diagonal
    [
        -20, -10, -10, -10, -10, -10, -10, -20, //
        -10, 5, 0, 0, 0, 0, 5, -10, //
        -10, 10, 10, 10, 10, 10, 10, -10, //
        -10, 0, 10, 10, 10, 10, 0, -10, //
        -10, 5, 5, 10, 10, 5, 5, -10, //
        -10, 0, 5, 10, 10, 5, 0, -10, //
        -10, 0, 0, 0, 0, 0, 0, -10, //
        -20, -10, -10, -10, -10, -10, -10, -20,
    ],
    // queen: nothing much, which is right. She is worth nine and
    // where she stands is worth a tenth of a pawn
    [
        -20, -10, -10, -5, -5, -10, -10, -20, //
        -10, 0, 5, 0, 0, 0, 0, -10, //
        -10, 5, 5, 5, 5, 5, 0, -10, //
        0, 0, 5, 5, 5, 5, 0, -5, //
        -5, 0, 5, 5, 5, 5, 0, -5, //
        -10, 0, 5, 5, 5, 5, 0, -10, //
        -10, 0, 0, 0, 0, 0, 0, -10, //
        -20, -10, -10, -5, -5, -10, -10, -20,
    ],
    // king: in the corner behind its own pawns, which is the one
    // thing this table has to say while there are still pieces on
    [
        20, 30, 10, 0, 0, 10, 30, 20, //
        20, 20, 0, 0, 0, 0, 20, 20, //
        -10, -20, -20, -20, -20, -20, -20, -10, //
        -20, -30, -30, -40, -40, -30, -30, -20, //
        -30, -40, -40, -50, -50, -40, -40, -30, //
        -30, -40, -40, -50, -50, -40, -40, -30, //
        -30, -40, -40, -50, -50, -40, -40, -30, //
        -30, -40, -40, -50, -50, -40, -40, -30,
    ],
];

/// What one frame of thinking may spend, and so how well the
/// opponent plays. Spec 0360.
///
/// **The frame is the limit because the frame is all there is.** A
/// browser has one thread, `bands` is the only place in this
/// building allowed to spawn one since `std::thread::scope` panics
/// the moment it spawns under wasm, and
/// `bands::tests::only_this_module_spawns_anything` holds that. This
/// opponent was written on a thread of its own and that test is what
/// took it off one.
///
/// **So this is the strength knob and not a tidiness one.** A depth
/// is kept or thrown away whole, and the search stops at the first
/// root subtree that will not fit in a slice, so the slice decides
/// how deep it gets.
///
/// **Two hundred thousand, measured and not guessed.** Spec 0363.
/// Jake asked what raising it was worth, so each value played
/// sixteen games against the one below it, from eight openings with
/// the colours both ways round. Twenty-five thousand reached depth
/// five; fifty thousand reached six and scored 56% against it; two
/// hundred thousand scored 69% against fifty and lost none of the
/// sixteen. Four hundred thousand was not better than two hundred
/// in the same test, so this is where the knob stops paying.
///
/// **What it costs is one frame, twice a move.** The worst single
/// slice is near 110 milliseconds here against 17 at the old value,
/// and a reply is about 200 milliseconds over two or three slices.
/// That lands while you are standing still at a table having just
/// pressed enter, which is the one moment in this building where a
/// long frame has nothing moving to stutter.
///
/// **The ceiling is the design and not the number.** A root
/// subtree has to fit in one slice or the whole depth goes, so the
/// frame cost and the search depth are the same number and cannot
/// be set apart. Pausing inside a subtree and picking it up next
/// frame would untie them, and wants the search carrying its own
/// stack rather than the call stack's.
pub const SLICE: u64 = 200_000;

/// What the whole of one reply may spend, over as many frames as it
/// takes. A backstop and nothing else: what ends a search is a root
/// subtree too big for a slice.
///
/// **Raised to two million because at five hundred thousand it had
/// become a second wall by accident.** Spec 0363: with the slice at
/// two hundred thousand a reply was spending 472,036 nodes, which
/// is near enough the old backstop to trip over it in a position
/// slightly richer than the ones measured. Held at five hundred
/// thousand, two million and eight million, the node count does not
/// move at all, so nothing here is paying for the headroom.
pub const BUDGET: u64 = 2_000_000;

/// Past anything a position can be worth, so a mate beats every
/// ordinary move and no ordinary move can be mistaken for one.
const WON: i32 = 1_000_000;

impl Board {
    /// What the position is worth to whoever is to move.
    fn worth(&self) -> i32 {
        let mut score = 0;

        for square in 0..64usize {
            if let Some((piece, white)) = self.pieces[square] {
                // **The table is read from white's side**, so black
                // reads the square turned over: rank 1 for white is
                // rank 6 for black, and a1 is h8.
                let seat = match white {
                    true => square,
                    false => (7 - square / 8) * 8 + square % 8,
                };
                let worth = piece.worth() + LIKES[piece as usize][seat];

                score += match white {
                    true => worth,
                    false => -worth,
                };
            }
        }

        match self.white_to_play {
            true => score,
            false => -score,
        }
    }

    /// The move the building would play, run to the end in one go.
    ///
    /// **What the tests drive and not what the game does.** The game
    /// thinks through `Pondering`, a root move to a frame; this runs
    /// the same search with no clock on it, which is the only way to
    /// ask what it would play without one in the test.
    ///
    /// Test-only on `people::ARM_REACH`'s precedent: nothing the
    /// building draws or plays calls it, and a `pub fn` nobody calls
    /// is a thing clippy is right to refuse.
    #[cfg(test)]
    pub fn best(&self) -> Option<Move> {
        let mut thinking = Pondering::over(*self);

        loop {
            if let Some(found) = thinking.think(SLICE) {
                return found;
            }
        }
    }

    /// What one root move is worth, searched to a depth, or nothing
    /// if the slice ran out before it finished.
    ///
    /// **The slice of thinking that fits in a frame.** A whole search
    /// cannot be stopped and picked up again without carrying its own
    /// stack about, which is a lot of machinery for an opponent. One
    /// root move can, because the root is a loop rather than a
    /// recursion, and there are twenty to forty of them.
    fn worth_of(&self, one: Move, depth: u32, floor: i32, slice: u64) -> (Option<i32>, u64) {
        let mut after = *self;
        after.play(one);

        let mut spent = 0u64;
        let worth = -after.search(depth, -WON * 2, -floor, slice, &mut spent);

        // **What it actually cost and not the slice**, which is the
        // whole budget the first time this was written and meant one
        // root move used up a whole reply's thinking.
        match spent >= slice {
            true => (None, spent),
            false => (Some(worth), spent),
        }
    }

    fn search(
        &self,
        depth: u32,
        mut floor: i32,
        ceiling: i32,
        budget: u64,
        spent: &mut u64,
    ) -> i32 {
        *spent += 1;

        if *spent >= budget {
            return self.worth();
        }

        if depth == 0 {
            return self.quiet(floor, ceiling, budget, spent);
        }

        let moves = self.ordered();

        if moves.is_empty() {
            let mine = self.white_to_play;
            let checked = match self.king(mine) {
                Some(king) => self.hit(king, !mine),
                None => true,
            };

            // **Mate is worth less the further off it is**, which is
            // what makes the search play the mate in one rather than
            // wandering about in a position where it has a mate in
            // three as well.
            return match checked {
                true => -WON + depth as i32,
                false => 0,
            };
        }

        for one in moves {
            let mut after = *self;
            after.play(one);

            let worth = -after.search(depth - 1, -ceiling, -floor, budget, spent);

            if worth >= ceiling {
                return ceiling;
            }

            floor = floor.max(worth);
        }

        floor
    }

    /// Searches on past the leaf while pieces are still coming off.
    ///
    /// **Without this the opponent hangs a queen every game.** A
    /// search that stops counting after its last move reads "I take
    /// your pawn" as a pawn ahead and never sees the rook that takes
    /// back, which is the oldest fault in game-playing programs and
    /// is called the horizon. Taking moves only, so it ends.
    fn quiet(&self, mut floor: i32, ceiling: i32, budget: u64, spent: &mut u64) -> i32 {
        *spent += 1;

        let standing = self.worth();

        if standing >= ceiling || *spent >= budget {
            return ceiling.min(standing.max(floor));
        }

        floor = floor.max(standing);

        for one in self.ordered() {
            if self.pieces[one.to as usize].is_none() && one.promotes.is_none() {
                continue;
            }

            let mut after = *self;
            after.play(one);

            let worth = -after.quiet(-ceiling, -floor, budget, spent);

            if worth >= ceiling {
                return ceiling;
            }

            floor = floor.max(worth);
        }

        floor
    }

    /// The legal moves with the ones worth looking at first in front.
    ///
    /// **Taking a big piece with a small one first**, which is the
    /// ordering every program uses and which is most of what makes
    /// alpha-beta worth having: a search that finds the best move
    /// first can throw away the rest of the list without looking.
    fn ordered(&self) -> Vec<Move> {
        let mut moves = self.moves();

        moves.sort_by_key(|one| match self.pieces[one.to as usize] {
            Some((taken, _)) => {
                let mine = self.pieces[one.from as usize]
                    .map(|(piece, _)| piece.worth())
                    .unwrap_or(0);
                -(taken.worth() * 16 - mine)
            }
            None => match one.promotes {
                Some(into) => -into.worth(),
                None => 1,
            },
        });

        moves
    }

    /// A move in the notation a chess player writes: `Nf3`, `exd5`,
    /// `O-O`, `Qxh7#`.
    ///
    /// **Read before the move is played**, since what a move is
    /// called depends on what else could have gone to that square,
    /// and after the move nothing could.
    pub fn wrote(&self, one: Move) -> String {
        let (piece, _) = match self.pieces[one.from as usize] {
            Some(what) => what,
            None => return one.long(),
        };

        let file = |at: At| (b'a' + file_of(at)) as char;
        let rank = |at: At| (b'1' + rank_of(at)) as char;

        let mut after = *self;
        after.play(one);
        let tail = match after.how() {
            How::Mate { .. } => "#",
            How::Playing { checked: true } => "+",
            _ => "",
        };

        if piece == Piece::King && file_of(one.to).abs_diff(file_of(one.from)) == 2 {
            return match file_of(one.to) > file_of(one.from) {
                true => format!("O-O{tail}"),
                false => format!("O-O-O{tail}"),
            };
        }

        let takes = self.pieces[one.to as usize].is_some()
            || (piece == Piece::Pawn && file_of(one.to) != file_of(one.from));

        if piece == Piece::Pawn {
            let head = match takes {
                true => format!("{}x", file(one.from)),
                false => String::new(),
            };

            return format!(
                "{head}{}{}{}{tail}",
                file(one.to),
                rank(one.to),
                match one.promotes {
                    Some(into) => format!("={}", letter(into)),
                    None => String::new(),
                }
            );
        }

        // **Which other piece of this kind could have gone there**, and
        // then as little as tells them apart: the file, else the
        // rank, else both.
        let also: Vec<Move> = self
            .moves()
            .into_iter()
            .filter(|other| {
                other.to == one.to
                    && other.from != one.from
                    && self.pieces[other.from as usize] == Some((piece, self.white_to_play))
            })
            .collect();

        let told = match also.is_empty() {
            true => String::new(),
            false => match also
                .iter()
                .all(|other| file_of(other.from) != file_of(one.from))
            {
                true => file(one.from).to_string(),
                false => match also
                    .iter()
                    .all(|other| rank_of(other.from) != rank_of(one.from))
                {
                    true => rank(one.from).to_string(),
                    false => format!("{}{}", file(one.from), rank(one.from)),
                },
            },
        };

        format!(
            "{}{told}{}{}{}{tail}",
            letter(piece),
            match takes {
                true => "x",
                false => "",
            },
            file(one.to),
            rank(one.to)
        )
    }
}

/// The letter a piece is written with. A knight is an N, because the
/// king already has the K.
pub fn letter(piece: Piece) -> &'static str {
    match piece {
        Piece::Pawn => "",
        Piece::Rook => "R",
        Piece::Knight => "N",
        Piece::Bishop => "B",
        Piece::Queen => "Q",
        Piece::King => "K",
    }
}

/// A game: a position, how it was reached, and what to call it.
///
/// **The record is here and not on the board**, because the threefold
/// rule is the one rule that is about the game rather than about the
/// position, and because a board that carried a `Vec` could not be
/// copied five million times in a search.
#[derive(Clone, Default)]
pub struct Game {
    pub board: Board,
    /// Every position since the last pawn move or capture, for the
    /// threefold. Cleared by those two, since nothing before one of
    /// them can ever stand again.
    stood: Vec<u64>,
    /// The moves so far, as they would be written down.
    pub wrote: Vec<String>,
    /// The pieces off the board, in the order they came off.
    pub taken: Vec<(Piece, bool)>,
}

impl Game {
    pub fn new() -> Self {
        let board = Board::start();

        Game {
            stood: vec![board.key()],
            board,
            wrote: Vec::new(),
            taken: Vec::new(),
        }
    }

    pub fn how(&self) -> How {
        match self.board.how() {
            How::Playing { checked } => {
                let key = self.board.key();

                match self.stood.iter().filter(|stood| **stood == key).count() >= 3 {
                    true => How::Drawn(Why::Thrice),
                    false => How::Playing { checked },
                }
            }
            over => over,
        }
    }

    /// Plays a move and writes it down.
    pub fn play(&mut self, one: Move) {
        let taken = match self.board.piece_at(one.to) {
            Some(what) => Some(what),
            // the pawn an en passant takes, which is not on the
            // square the taker lands on
            None => match self.board.piece_at(one.from) {
                Some((Piece::Pawn, white)) if file_of(one.to) != file_of(one.from) => self
                    .board
                    .piece_at(at(file_of(one.to), rank_of(one.from)))
                    .or(Some((Piece::Pawn, !white))),
                _ => None,
            },
        };

        self.wrote.push(self.board.wrote(one));

        let resets = self.board.resets(one) || taken.is_some();

        self.board.play(one);

        if let Some(what) = taken {
            self.taken.push(what);
        }

        if resets {
            self.stood.clear();
        }

        self.stood.push(self.board.key());
    }

    /// Every move the side to move may play from a given square, for
    /// the marks on the board while a piece is lifted.
    pub fn moves_from(&self, from: At) -> Vec<Move> {
        self.board
            .moves()
            .into_iter()
            .filter(|one| one.from == from)
            .collect()
    }
}

/// A square in the notation a chess player says it in: `e4`.
pub fn wrote_square(square: At) -> String {
    format!(
        "{}{}",
        (b'a' + file_of(square)) as char,
        (b'1' + rank_of(square)) as char
    )
}

/// The opponent, thinking one root move at a time. Spec 0360.
///
/// **Because the browser has one thread.** A search that ran to the
/// end inside a frame would stop the building for a tenth of a
/// second every move, and one that ran on a thread of its own would
/// panic under wasm the moment it spawned: `bands` is the only place
/// in this repo allowed to spawn, and `bands::tests` holds that.
///
/// So the work is cut where it is already a loop. Each frame takes
/// the next move of the root list, searches that one subtree, and
/// stops. A whole pass over the list is a whole depth, and the best
/// of it is kept and the list reordered to put it first, which is
/// what makes the next depth cheaper. Thirty frames of this is half
/// a second of thinking and no frame longer than one root move.
///
/// **A depth is kept or thrown away whole.** A half-searched depth
/// is worse than the one below it, because the moves it has not
/// looked at are the ones the ordering thought were worst and one of
/// them may be the only one that does not lose a queen.
pub struct Pondering {
    board: Board,
    moves: Vec<Move>,
    next: usize,
    depth: u32,
    /// The best of the depth being searched now.
    floor: i32,
    found: Option<Move>,
    /// The best of the last depth that finished, which is the answer
    /// if the budget runs out in the middle of this one.
    settled: Option<Move>,
    spent: u64,
}

impl Pondering {
    pub fn over(board: Board) -> Self {
        let moves = board.ordered();
        let settled = moves.first().copied();

        Pondering {
            board,
            moves,
            next: 0,
            depth: 1,
            floor: -WON * 2,
            found: None,
            settled,
            spent: 0,
        }
    }

    /// Whether it is still thinking.
    pub fn still(&self) -> bool {
        !self.moves.is_empty() && self.spent < BUDGET && self.depth <= 16
    }

    /// One frame of thinking: `Some` once it has an answer, which may
    /// be `None` if there was never a move to make.
    pub fn think(&mut self, slice: u64) -> Option<Option<Move>> {
        if self.moves.is_empty() {
            return Some(None);
        }

        if !self.still() {
            return Some(self.settled);
        }

        let one = self.moves[self.next];
        let (found, spent) = self.board.worth_of(one, self.depth - 1, self.floor, slice);

        self.spent += spent;

        match found {
            // the slice ran out inside this subtree, so this depth
            // cannot be finished and what the last one said stands
            None => return Some(self.settled),
            Some(worth) => {
                if worth > self.floor || self.found.is_none() {
                    self.floor = worth;
                    self.found = Some(one);
                }
            }
        }

        self.next += 1;

        if self.next >= self.moves.len() {
            self.settled = self.found;

            // a forced mate found is a search finished
            if self.floor >= WON - 100 {
                return Some(self.settled);
            }

            // **The best first for the next depth**, which is most of
            // what makes alpha-beta worth having: a search that finds
            // the best move first can throw the rest of the list away
            // without looking at it.
            if let Some(best) = self.settled {
                self.moves.retain(|one| *one != best);
                self.moves.insert(0, best);
            }

            self.next = 0;
            self.depth += 1;
            self.floor = -WON * 2;
            self.found = None;
        }

        match self.still() {
            true => None,
            false => Some(self.settled),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads a position written the way chess programs write one.
    ///
    /// **Only in the tests**, because nothing in the building sets a
    /// position by hand: the game starts from `Board::start` and goes
    /// on from there. What this is for is the positions other people
    /// have already counted the move tree of, which is the only way
    /// to know these rules are chess rather than self-consistent.
    fn read(fen: &str) -> Board {
        let mut pieces = [None; 64];
        let mut parts = fen.split_whitespace();
        let laid = parts.next().expect("a position to read");
        let (mut file, mut rank) = (0u8, 7u8);

        for letter in laid.chars() {
            match letter {
                '/' => {
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => file += letter as u8 - b'0',
                _ => {
                    let piece = match letter.to_ascii_lowercase() {
                        'p' => Piece::Pawn,
                        'r' => Piece::Rook,
                        'n' => Piece::Knight,
                        'b' => Piece::Bishop,
                        'q' => Piece::Queen,
                        'k' => Piece::King,
                        _ => panic!("{} is not a piece", letter),
                    };

                    pieces[at(file, rank) as usize] = Some((piece, letter.is_uppercase()));
                    file += 1;
                }
            }
        }

        let turn = parts.next().unwrap_or("w");
        let rights = parts.next().unwrap_or("-");
        let passing = parts.next().unwrap_or("-");

        Board {
            pieces,
            white_to_play: turn == "w",
            castles: [
                rights.contains('K'),
                rights.contains('Q'),
                rights.contains('k'),
                rights.contains('q'),
            ],
            passing: match passing == "-" {
                true => None,
                false => {
                    let mut letters = passing.bytes();
                    let file = letters.next().expect("a file") - b'a';
                    let rank = letters.next().expect("a rank") - b'1';
                    Some(at(file, rank))
                }
            },
            still: 0,
        }
    }

    /// How many ways a game can go on from here in so many moves.
    fn how_many(board: &Board, deep: u32) -> u64 {
        if deep == 0 {
            return 1;
        }

        let moves = board.moves();

        if deep == 1 {
            return moves.len() as u64;
        }

        moves
            .into_iter()
            .map(|one| {
                let mut after = *board;
                after.play(one);
                how_many(&after, deep - 1)
            })
            .sum()
    }

    /// Spec 0360: the rules are chess.
    ///
    /// **Counted against numbers somebody else worked out.** A move
    /// generator tested against itself is tested against nothing, and
    /// this is the one part of the room where nearly right is worth
    /// nothing. These counts have been published and agreed on since
    /// the 1970s, and any one wrong rule moves one of them.
    ///
    /// It is also the control for the check rule: a generator that
    /// let a king stand in check gives 8902 at depth three and 20
    /// at depth one, so the shallow counts pass and the deep ones
    /// do not. Reverting the filter in `moves` gives 206603 here.
    #[test]
    fn perft_from_the_start() {
        let board = Board::start();

        for (deep, want) in [(1u32, 20u64), (2, 400), (3, 8902), (4, 197281)] {
            let got = how_many(&board, deep);

            assert_eq!(got, want, "{deep} moves on from the start");
        }
    }

    /// Spec 0360: castling, en passant, promotion and pins, all in
    /// positions written to catch them.
    ///
    /// The five are the positions chess programmers pass round for
    /// exactly this, and each one breaks a different rule. The
    /// second is thick with castles and pinned pieces; the third is the
    /// one where taking en passant can uncover a check along the
    /// rank, which is the rule almost every first attempt gets
    /// wrong; the fourth is full of promotions.
    #[test]
    fn perft_from_a_position_full_of_special_moves() {
        for (fen, deep, want) in [
            (
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -",
                3u32,
                97862u64,
            ),
            ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -", 4, 43238),
            (
                "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -",
                3,
                9467,
            ),
            (
                "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -",
                3,
                62379,
            ),
        ] {
            let board = read(fen);

            assert_eq!(how_many(&board, deep), want, "{deep} moves on from {fen}");
        }
    }

    /// Spec 0360: a castle wants all five of its conditions.
    ///
    /// Each line below takes one of them away and the castle has to
    /// go with it, which is also this test's control: the first line
    /// is the position with all five met, and if the castle is not
    /// there the other four prove nothing.
    #[test]
    fn a_castle_wants_all_five_of_its_conditions() {
        let castles = |fen: &str| {
            read(fen)
                .moves()
                .iter()
                .any(|one| one.from == at(4, 0) && one.to == at(6, 0))
        };

        assert!(
            castles("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -"),
            "a clear board with the rights is a castle"
        );
        assert!(
            !castles("r3k2r/8/8/8/8/8/8/R3K1NR w KQkq -"),
            "a knight on the way is not a castle"
        );
        assert!(
            !castles("r3k2r/8/8/8/8/8/8/R3K2R w Qkq -"),
            "the rights gone is not a castle"
        );
        assert!(
            !castles("r3k2r/8/8/8/4r3/8/8/R3K2R w KQkq -"),
            "a king in check does not castle out of it"
        );
        assert!(
            !castles("r3k2r/8/8/8/5r2/8/8/R3K2R w KQkq -"),
            "a king does not castle over an attacked square"
        );
        assert!(
            !castles("r3k2r/8/8/8/6r1/8/8/R3K2R w KQkq -"),
            "a king does not castle into check"
        );
    }

    /// Spec 0360: en passant is legal on the one move it is legal on.
    #[test]
    fn en_passant_is_gone_the_move_after() {
        let mut board = read("4k3/8/8/8/5p2/8/4P3/4K3 w - -");

        board.play(Move::new(at(4, 1), at(4, 3)));

        let taking = Move::new(at(5, 3), at(4, 2));

        assert!(
            board.moves().contains(&taking),
            "a pawn that has just come two may be taken in passing"
        );

        // and a move in between, for each side, puts it out of reach
        let mut late = board;
        late.play(Move::new(at(4, 7), at(4, 6)));
        late.play(Move::new(at(4, 0), at(4, 1)));

        assert!(
            !late.moves().contains(&taking),
            "the chance to take in passing is gone the move after"
        );
    }

    /// Spec 0360: checkmate and stalemate are told apart.
    ///
    /// **Both are no legal moves**, which is why they are one test:
    /// what separates them is whether the king is attacked, and a
    /// program that forgets to ask calls every stalemate a win.
    #[test]
    fn a_mate_and_a_stalemate_are_not_the_same_nothing() {
        let mate = read("7k/5KQ1/8/8/8/8/8/8 b - -");

        assert!(mate.moves().is_empty(), "a mated king has no move");
        assert_eq!(mate.how(), How::Mate { white_won: true });

        let stale = read("7k/5Q2/6K1/8/8/8/8/8 b - -");

        assert!(stale.moves().is_empty(), "a stalemated king has no move");
        assert_eq!(stale.how(), How::Stalemate);
    }

    /// Spec 0360: a game can be drawn without either side being
    /// mated.
    #[test]
    fn three_ways_to_draw_a_game() {
        let bare = read("7k/8/8/8/8/8/8/6KB w - -");

        assert_eq!(
            bare.how(),
            How::Drawn(Why::TooFewMen),
            "a king and a bishop cannot mate a king"
        );

        let mut fifty = read("7k/8/8/8/8/8/8/R5K1 w - -");
        fifty.still = 100;

        assert_eq!(fifty.how(), How::Drawn(Why::Fifty));

        // the two kings' rooks walking out and back, twice
        let mut game = Game::new();
        let walk = [
            (at(6, 0), at(5, 2)),
            (at(6, 7), at(5, 5)),
            (at(5, 2), at(6, 0)),
            (at(5, 5), at(6, 7)),
        ];

        for _ in 0..2 {
            for (from, to) in walk {
                game.play(Move::new(from, to));
            }
        }

        assert_eq!(
            game.how(),
            How::Drawn(Why::Thrice),
            "the same position three times is a draw"
        );
    }

    /// Spec 0360: the opponent plays a legal move from any position
    /// it is given, and takes a piece that is left hanging.
    #[test]
    fn the_opponent_takes_what_is_left_hanging() {
        // a queen for nothing, from a position where nothing else is
        // worth half as much
        let board = read("4k3/8/8/3q4/4P3/8/8/4K3 w - -");
        let best = board.best().expect("a move");

        assert_eq!(
            best,
            Move::new(at(4, 3), at(3, 4)),
            "it took {} and left a queen standing",
            best.long()
        );

        // and it finds a mate in one rather than wandering
        let mating = read("6k1/5ppp/8/8/8/8/8/R5K1 w - -");
        let one = mating.best().expect("a move");
        let mut after = mating;
        after.play(one);

        assert_eq!(
            after.how(),
            How::Mate { white_won: true },
            "it played {} with a mate in one on the board",
            one.long()
        );

        // and from the opening it plays something legal and quickly
        let start = Board::start();
        let opened = start.best().expect("a move");

        assert!(
            start.moves().contains(&opened),
            "{} is not a legal opening move",
            opened.long()
        );
    }

    /// Spec 0363: the backstop is a backstop and not a second wall.
    ///
    /// **Which is the whole claim behind raising the slice.** The
    /// search is meant to end because a root subtree will not fit in
    /// one slice, and `BUDGET` is only there for a position that
    /// finds some other way to run for ever. With the slice at
    /// 25,000 those two numbers were four frames' work apart, so the
    /// backstop was quietly deciding some replies; raising the slice
    /// without raising it would have made that the usual case.
    ///
    /// Node counts, so there is nothing to flap: a timing test on a
    /// machine that is also building something is a coin toss.
    #[test]
    fn a_reply_stops_on_the_slice_and_not_the_backstop() {
        let positions = [
            Board::start(),
            read("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq -"),
            read("8/5ppp/8/3k4/3P4/8/5PPP/4K3 w - -"),
            read("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -"),
        ];

        for board in positions {
            let mut thinking = Pondering::over(board);
            let (mut slices, mut worst) = (0u32, 0u64);

            let found = loop {
                let before = thinking.spent;

                if let Some(found) = thinking.think(SLICE) {
                    break found;
                }

                worst = worst.max(thinking.spent - before);
                slices += 1;

                assert!(
                    slices < 400,
                    "a reply has taken {slices} slices and {} nodes",
                    thinking.spent
                );
            };

            assert!(found.is_some(), "a reply came back with no move");
            assert!(
                thinking.spent < BUDGET,
                "a reply spent {} of a {BUDGET} backstop, so the backstop is the wall",
                thinking.spent
            );
            assert!(
                worst <= SLICE,
                "one slice spent {} of a {} allowance",
                worst,
                SLICE
            );
        }
    }

    /// Spec 0360: the moves are written the way a chess player writes
    /// them.
    #[test]
    fn a_move_is_written_the_way_it_is_spoken() {
        let board = Board::start();

        assert_eq!(board.wrote(Move::new(at(4, 1), at(4, 3))), "e4");
        assert_eq!(board.wrote(Move::new(at(6, 0), at(5, 2))), "Nf3");

        let castle = read("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -");

        assert_eq!(castle.wrote(Move::new(at(4, 0), at(6, 0))), "O-O");
        assert_eq!(castle.wrote(Move::new(at(4, 0), at(2, 0))), "O-O-O");

        // two knights that can both reach one square, so the file
        // has to be said
        let both = read("4k3/8/8/8/8/2N1N3/8/4K3 w - -");

        assert_eq!(both.wrote(Move::new(at(2, 2), at(3, 4))), "Ncd5");

        // a pawn taking, and a promotion with check
        let takes = read("4k3/8/8/8/8/5p2/4P3/4K3 w - -");

        assert_eq!(takes.wrote(Move::new(at(4, 1), at(5, 2))), "exf3");

        let queens = read("5k2/6P1/8/8/8/8/8/4K3 w - -");

        assert_eq!(
            queens.wrote(Move {
                from: at(6, 6),
                to: at(6, 7),
                promotes: Some(Piece::Queen),
            }),
            "g8=Q+"
        );
    }

    /// Spec 0360: the set on the table and the position in the rules
    /// start the same game.
    ///
    /// **Which of the middle files is the queen's is read off the
    /// chequer**, so this is the test that the board and the set
    /// agree about it rather than each being right on its own.
    #[test]
    fn the_board_and_the_set_open_the_same_way() {
        let board = Board::start();

        for one in crate::chess::opening() {
            assert_eq!(
                board.piece_at(at(one.file, one.rank)),
                Some((one.piece, one.white)),
                "the set has a {:?} on file {} rank {} and the rules do not",
                one.piece,
                one.file,
                one.rank
            );
        }

        assert_eq!(board.moves().len(), 20, "twenty ways to open a game");
    }
}
