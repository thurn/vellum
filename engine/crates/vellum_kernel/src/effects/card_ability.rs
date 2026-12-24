//! The activated abilities that resolved effects give cards which are not permanents: "Target
//! creature card in your graveyard gains embalm until end of turn."
//!
//! Each is one entry on the card, with the payload [`Payload::CardAbility`]. The ability is
//! printed among the grants of the entry's source card. The entry ends as the turn does, or as the
//! card moves, for it is then a new object (see CR 400.7).
//!
//! Implements: none. Stores the granted abilities that activation offers.

use crate::bitboard::Bitboard;
use crate::copiable::Copiable;
use crate::layout::Layout;
use crate::object::GrantRef;
use crate::state::State;

use super::{Kinds, Payload};

impl<L: Layout> State<L> {
    /// The grants on the card in `slot`, in the order they began. With none live, one AND.
    #[inline]
    fn card_grants(&self, slot: L::Slot) -> impl Iterator<Item = GrantRef<L>> + '_ {
        (self.effects.of(Kinds::CARD_ABILITY).iter()).filter_map(move |e| {
            let of = e.affected.as_object()?;
            let Payload::CardAbility(grant) = e.payload else {
                return None;
            };
            (of.slot == slot).then_some(GrantRef {
                card: e.source,
                grant,
            })
        })
    }

    /// The `k`th ability effects gave the card in `slot`
    /// ([`vellum_card::ObjectAbility::CardGrant`]), if it has one.
    #[inline]
    pub fn card_grant(&self, slot: L::Slot, k: u8) -> Option<GrantRef<L>> {
        self.card_grants(slot).nth(k.into())
    }

    /// The card in `slot` as printed, with its front face up, whatever its object is now.
    #[inline]
    pub fn printed_card(&self, slot: L::Slot) -> Copiable<L> {
        Copiable::of_card(self.object(slot).card)
    }

    /// The cards that have such an ability. With none live, one AND.
    #[inline]
    pub fn cards_given_abilities(&self) -> Bitboard<L::Slot> {
        (self.effects.of(Kinds::CARD_ABILITY).iter())
            .filter(|e| matches!(e.payload, Payload::CardAbility(_)))
            .filter_map(|e| e.affected.as_object())
            .map(|card| card.slot)
            .collect()
    }
}
