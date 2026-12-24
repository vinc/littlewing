use std::prelude::v1::*;

#[cfg(target_feature = "bmi2")]
use crate::common::*;
use crate::color::*;
use crate::square::*;
use crate::bitboard::{Bitboard, BitboardExt};

pub fn bishop_attacks(from: Square, occupied: Bitboard) -> Bitboard {
    let diag = hyperbola(occupied, from, HyperbolaMask::Diag);
    let anti = hyperbola(occupied, from, HyperbolaMask::Anti);
    diag | anti
}

pub fn rook_attacks(from: Square, occupied: Bitboard) -> Bitboard {
    let file = hyperbola(occupied, from, HyperbolaMask::File);
    let rank = rank_attacks(occupied, from);
    file | rank
}

#[cfg(target_feature = "bmi2")]
pub const fn bishop_mask(from: Square) -> Bitboard {
    let sq = from as usize;
    let diag = HyperbolaMask::Diag as usize;
    let anti = HyperbolaMask::Anti as usize;
    HYPERBOLA_MASKS[sq][diag] | HYPERBOLA_MASKS[sq][anti]
}

#[cfg(target_feature = "bmi2")]
pub const fn rook_mask(from: Square) -> Bitboard {
    let sq = from as usize;
    let file = HYPERBOLA_MASKS[sq][HyperbolaMask::File as usize];
    let rank = (0xFF << (sq & !7)) & !(1 << sq);
    (file & !RANK_1 & !RANK_8) | (rank & !FILE_A & !FILE_H)
}

#[repr(usize)]
enum HyperbolaMask { File, Rank, Diag, Anti }

// Hyperbola Quintessence
fn hyperbola(occupied: Bitboard, sq: Square, t: HyperbolaMask) -> Bitboard {
    debug_assert!(sq < OUT);
    let mask = HYPERBOLA_MASKS[sq as usize][t as usize];
    let mut forward = occupied & mask;
    let mut reverse = forward.swap_bytes();
    //forward -= 1 << sq;
    //reverse -= 1 << sq.flip(BLACK);
    forward = forward.wrapping_sub(Bitboard::from_square(sq));
    reverse = reverse.wrapping_sub(Bitboard::from_square(sq.flip(BLACK)));
    forward ^= reverse.swap_bytes();
    forward & mask
}

// First Rank Attacks
fn rank_attacks(occupied: Bitboard, sq: Square) -> Bitboard {
    debug_assert!(sq < OUT);
    let f = sq & 7; // sq.file() as Bitboard;
    let r = sq & !7; // (sq.rank() * 8) as Bitboard;
    let o = (occupied >> (r + 1)) & 63;
    FIRST_RANK_ATTACKS[o as usize][f as usize] << r
}

static HYPERBOLA_MASKS: [[Bitboard; 4]; 64] = {
    let mut hyperbola_masks = [[0; 4]; 64];
    let mut sq = 0;
    while sq < 64 {
        let mask = &mut hyperbola_masks[sq];
        mask[HyperbolaMask::File as usize] = generate_mask(sq, 0, 1) | generate_mask(sq,  0, -1);
        mask[HyperbolaMask::Rank as usize] = generate_mask(sq, 1, 0) | generate_mask(sq, -1,  0);
        mask[HyperbolaMask::Diag as usize] = generate_mask(sq, 1, 1) | generate_mask(sq, -1, -1);
        mask[HyperbolaMask::Anti as usize] = generate_mask(sq, 1, -1) | generate_mask(sq, -1, 1);
        sq += 1;
    }
    hyperbola_masks
};

static FIRST_RANK_ATTACKS: [[Bitboard; 8]; 64] = {
    let mut first_rank_attacks = [[0; 8]; 64];
    let mut o = 0;
    while o < 64 {
        let mut f = 0;
        while f < 8 {
            let mut i = f + 1;
            while i < 8 {
                first_rank_attacks[o][f] |= 1 << i;
                if (o << 1) & (1 << i) > 0 {
                    break;
                }
                i += 1;
            }
            let mut i = f;
            while i > 0 {
                i -= 1;
                first_rank_attacks[o][f] |= 1 << i;
                if (o << 1) & (1 << i) > 0 {
                    break;
                }
            }
            f += 1;
        }
        o += 1;
    }

    first_rank_attacks
};

// Generate the ray starting next to a square up to the edge of the board
const fn generate_mask(sq: usize, dx: i8, dy: i8) -> Bitboard {
    let mut x = (sq % 8) as i8 + dx;
    let mut y = (sq / 8) as i8 + dy;
    let mut bb = 0;
    while 0 <= x && x < 8 && 0 <= y && y < 8 {
        bb |= 1 << (8 * y + x);
        x += dx;
        y += dy;
    }
    bb
}
