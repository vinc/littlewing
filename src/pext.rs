use std::prelude::v1::*;
use std::arch::x86_64::_pext_u64;

use crate::square::*;
use crate::bitboard::Bitboard;
use crate::hyperbola;

pub fn bishop_attacks(from: Square, occupied: Bitboard) -> Bitboard {
    let i = 64 + from as usize;
    let j = pext(occupied, BISHOP_MASKS[from as usize]);
    ATTACKS[OFFSETS[i] + j]
}

pub fn rook_attacks(from: Square, occupied: Bitboard) -> Bitboard {
    let i = from as usize;
    let j = pext(occupied, ROOK_MASKS[from as usize]);
    ATTACKS[OFFSETS[i] + j]
}

fn pext(occupied: Bitboard, mask: u64) -> usize {
    unsafe {
        _pext_u64(occupied as u64, mask) as usize
    }
}

const SIZE: usize = 173568;

static ROOK_MASKS: [u64; 64] = {
    let mut mask = [0; 64];
    let mut sq = 0;
    while sq < 64 {
        mask[sq] = hyperbola::rook_mask(sq as Square);
        sq += 1;
    }
    mask
};

static BISHOP_MASKS: [u64; 64] = {
    let mut mask = [0; 64];
    let mut sq = 0;
    while sq < 64 {
        mask[sq] = hyperbola::bishop_mask(sq as Square);
        sq += 1;
    }
    mask
};

static OFFSETS: [usize; 128] = {
    let mut offsets = [0; 128];
    let mut offset = 0;
    let mut i = 0;
    while i < 128 {
        offsets[i] = offset;
        let mask = if i < 64 { ROOK_MASKS[i] } else { BISHOP_MASKS[i - 64] };
        offset += 1 << mask.count_ones();
        i += 1;
    }
    assert!(SIZE == offset);
    offsets
};

lazy_static! {
    // NOTE: This table is too large to be created on the stack of a thread
    static ref ATTACKS: Box<[Bitboard; SIZE]> = {
        let mut table: Box<[Bitboard; SIZE]> = vec![0; SIZE].try_into().unwrap();
        for sq in 0..64 {
            // Carry-Rippler: enumerate all subsets of mask
            let mask = ROOK_MASKS[sq];
            let mut occupied = 0u64;
            loop {
                let index = OFFSETS[sq] + pext(occupied, mask);
                let attacks = hyperbola::rook_attacks(sq as Square, occupied);
                table[index] = attacks;

                occupied = occupied.wrapping_sub(mask) & mask;
                if occupied == 0 {
                    break;
                }
            }

            let mask = BISHOP_MASKS[sq];
            let mut occupied = 0u64;
            loop {
                let index = OFFSETS[sq + 64] + pext(occupied, mask);
                let attacks = hyperbola::bishop_attacks(sq as Square, occupied);
                table[index] = attacks;

                occupied = occupied.wrapping_sub(mask) & mask;
                if occupied == 0 {
                    break;
                }
            }
        }
        table
    };
}
