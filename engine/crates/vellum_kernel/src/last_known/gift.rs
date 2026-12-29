//! The colors of a departed spell and the opponent promised its gift.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use crate::ids::Seat;

/// The colors of a spell and the opponent promised its gift, in one byte so that a row of
/// [`super::DepartedSpell`] keeps its size: a color in each of bits 0 to 4, and in bits 5 to 7 one more
/// than the opponent's seat, or 0 for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ColorsAndGift(u8);

const _: () = assert!(Seat::MAX < 1 << (u8::BITS - ColorsAndGift::GIFT));

impl ColorsAndGift {
    const GIFT: u32 = 5;

    pub(super) fn of(colors: vellum_card::Colors, gift_to: Option<Seat>) -> ColorsAndGift {
        debug_assert!(colors.0 < 1 << Self::GIFT, "five colors");
        ColorsAndGift(colors.0 | gift_to.map_or(0, |seat| (seat as u8 + 1) << Self::GIFT))
    }

    /// The colors.
    pub fn colors(self) -> vellum_card::Colors {
        vellum_card::Colors(self.0 & ((1 << Self::GIFT) - 1))
    }

    /// The opponent promised the gift, if one was.
    pub fn gift_to(self) -> Option<Seat> {
        let seat = usize::from(self.0 >> Self::GIFT).checked_sub(1)?;
        Seat::ALL.get(seat).copied()
    }
}
