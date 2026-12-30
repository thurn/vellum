//! The keywords of the creature cards a spell's delve exiled, which the spell remembers and then
//! the permanent it becomes ([`vellum_card::LentFrom::DelvePayment`]).
//!
//! Implements: none. Stores facts about a payment for a static ability to read.
//!
//! An entry of the store has two bytes for a value, so the keywords are packed in two memos: the
//! keywords themselves and each "hexproof from [quality]". Most payments write only the first.

use vellum_card::{Keywords, LentFrom};

use super::{Kinds, Layout, Memo, State};
use crate::fixed::Full;

/// The keywords [`Memo::DelvedKeywords`] packs, a bit for each in this order.
const PLAIN: [Keywords; 11] = [
    Keywords::FLYING,
    Keywords::FIRST_STRIKE,
    Keywords::DOUBLE_STRIKE,
    Keywords::DEATHTOUCH,
    Keywords::HASTE,
    Keywords::HEXPROOF,
    Keywords::INDESTRUCTIBLE,
    Keywords::LIFELINK,
    Keywords::REACH,
    Keywords::TRAMPLE,
    Keywords::VIGILANCE,
];

/// The keywords [`Memo::DelvedHexproof`] packs, a bit for each in this order.
const QUALITIES: [Keywords; 13] = [
    Keywords::HEXPROOF_FROM_WHITE,
    Keywords::HEXPROOF_FROM_BLUE,
    Keywords::HEXPROOF_FROM_BLACK,
    Keywords::HEXPROOF_FROM_RED,
    Keywords::HEXPROOF_FROM_GREEN,
    Keywords::HEXPROOF_FROM_MONOCOLORED,
    Keywords::HEXPROOF_FROM_INSTANTS,
    Keywords::HEXPROOF_FROM_ABILITIES,
    Keywords::HEXPROOF_FROM_MULTICOLORED,
    Keywords::HEXPROOF_FROM_PLANESWALKERS,
    Keywords::HEXPROOF_FROM_ARTIFACTS,
    Keywords::HEXPROOF_FROM_CREATURES,
    Keywords::HEXPROOF_FROM_ENCHANTMENTS,
];

/// All the keywords of a list.
const fn all(list: &[Keywords]) -> Keywords {
    let mut keywords = Keywords::NONE;
    let mut k = 0;
    while k < list.len() {
        keywords = keywords.union(list[k]);
        k += 1;
    }
    keywords
}

/// The two lists hold each keyword the vocabulary lets a delve payment lend, so a new quality of
/// hexproof cannot be left out of them.
const _: () = assert!(all(&PLAIN).union(all(&QUALITIES)).0 == LentFrom::DELVE_KEYWORDS.0);

/// The keywords of `list` in `keywords`, a bit for each.
fn pack(list: &[Keywords], keywords: Keywords) -> [u8; 2] {
    (list.iter().enumerate())
        .filter(|&(_, &keyword)| keywords.contains(keyword))
        .fold(0u16, |bits, (k, _)| bits | 1 << k)
        .to_le_bytes()
}

/// The keywords of `list` that `packed` has a bit for.
fn unpack(list: &[Keywords], packed: [u8; 2]) -> Keywords {
    let bits = u16::from_le_bytes(packed);
    (list.iter().enumerate())
        .filter(|&(k, _)| (bits >> k) & 1 != 0)
        .fold(Keywords::NONE, |found, (_, &keyword)| found.union(keyword))
}

impl<L: Layout> State<L> {
    /// The keywords of the creature cards that delve exiled for the spell in `slot`, or for the
    /// spell that became the permanent in `slot` ([`Memo::DelvedKeywords`]). None for a copy of
    /// the spell, whose delve ability exiled nothing (see CR 607.2q: "The second ability refers
    /// only to cards exiled to pay the cost of the spell that became that permanent."), and for a
    /// permanent that was not cast. With no spell or permanent in the game that remembers how it
    /// was paid for, one AND.
    #[inline]
    pub fn delved_keywords(&self, slot: L::Slot) -> Keywords {
        let remembered = self.memos.of(Kinds::MANA_SPENT);
        if remembered.is_empty() {
            return Keywords::NONE;
        }
        (remembered.iter())
            .filter(|e| e.slot == slot)
            .fold(Keywords::NONE, |found, e| {
                if let Memo::DelvedKeywords(packed) = e.memo {
                    found.union(unpack(&PLAIN, packed))
                } else if let Memo::DelvedHexproof(packed) = e.memo {
                    found.union(unpack(&QUALITIES, packed))
                } else {
                    found
                }
            })
    }

    /// Has the spell or permanent in `slot` remember those of `keywords` that a delve payment
    /// lends ([`LentFrom::DELVE_KEYWORDS`]). It remembers no others, and nothing if there are
    /// none.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_delved(&mut self, slot: L::Slot, keywords: Keywords) -> Result<(), Full> {
        let plain = pack(&PLAIN, keywords);
        if plain != [0; 2] {
            self.remember(slot, Memo::DelvedKeywords(plain))?;
        }
        let qualities = pack(&QUALITIES, keywords);
        if qualities != [0; 2] {
            self.remember(slot, Memo::DelvedHexproof(qualities))?;
        }
        Ok(())
    }
}
