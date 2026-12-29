//! The colors of a departed spell, the opponent promised its gift, and the colors of mana spent
//! to cast it.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use crate::ids::Seat;

/// The colors of a spell, the opponent promised its gift, and the colors of mana spent to cast it,
/// in two bytes so that a row of [`super::DepartedSpell`] stays compact: a color in each of bits
/// 0 to 4, in bits 5 to 7 one more than the opponent's seat (or 0 for none), and in bits 8 to 12
/// the colors of mana spent to cast the spell ([`crate::Memo::ColorsSpent`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ColorsAndGift(u16);

const _: () = assert!(Seat::MAX < 1 << (ColorsAndGift::SPENT - ColorsAndGift::GIFT));

impl ColorsAndGift {
    const GIFT: u32 = 5;
    const SPENT: u32 = 8;

    pub(super) fn of(
        colors: vellum_card::Colors,
        gift_to: Option<Seat>,
        colors_spent: u8,
    ) -> ColorsAndGift {
        debug_assert!(colors.0 < 1 << Self::GIFT, "five colors");
        debug_assert!(colors_spent < 1 << Self::GIFT, "five colors");
        ColorsAndGift(
            u16::from(colors.0)
                | gift_to.map_or(0, |seat| (seat as u16 + 1) << Self::GIFT)
                | (u16::from(colors_spent) << Self::SPENT),
        )
    }

    /// The colors.
    pub fn colors(self) -> vellum_card::Colors {
        vellum_card::Colors((self.0 & ((1 << Self::GIFT) - 1)) as u8)
    }

    /// The opponent promised the gift, if one was.
    pub fn gift_to(self) -> Option<Seat> {
        let mask = (1 << (Self::SPENT - Self::GIFT)) - 1;
        let seat = usize::from((self.0 >> Self::GIFT) & mask).checked_sub(1)?;
        Seat::ALL.get(seat).copied()
    }

    /// The colors of mana spent to cast the spell, a bit per color (see CR 608.2h).
    pub fn colors_spent(self) -> u8 {
        ((self.0 >> Self::SPENT) & ((1 << Self::GIFT) - 1)) as u8
    }
}
