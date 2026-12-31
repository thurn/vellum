//! The activated abilities that effects give cards which are not permanents.
//!
//! A static ability gives one for as long as it applies: "Each artifact card in your graveyard has
//! unearth {1}{B}{R}." It is read of the card whenever it is asked
//! ([`vellum_card::Modification::GrantToCards`]), so nothing is stored.
//!
//! A resolved effect gives one for a while: "Target creature card in your graveyard gains embalm
//! until end of turn." Each is one entry on the card, with the payload [`Payload::CardAbility`]. The ability is
//! printed among the grants of the entry's source card. The entry ends as the turn does, or as the
//! card moves, for it is then a new object (see CR 400.7).
//!
//! Implements: none. Stores the granted abilities that activation offers.

use crate::bitboard::Bitboard;
use crate::copiable::Copiable;
use crate::layout::Layout;
use crate::object::GrantRef;
use crate::state::State;
use crate::table::GameTable;

use super::{Kinds, Payload};

impl<L: Layout> State<L> {
    /// The grants resolved effects gave the card or spell in `slot`, in the order they began. With
    /// none live, one AND.
    #[inline]
    pub fn resolved_card_grants(&self, slot: L::Slot) -> impl Iterator<Item = GrantRef<L>> + '_ {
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

    /// The abilities effects give the card in `slot` now: what resolved effects gave it, then what
    /// static abilities give it, then what its ability stickers do. With none of them, two ANDs and one
    /// test of a list's length.
    pub fn card_grants<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = GrantRef<L>> + 's {
        let cut = if self.reaches_elsewhere() {
            self.last_graveyard_ability_loss(t, slot).map(|(_, ts)| ts)
        } else {
            None
        };
        let resolved = (self.effects.of(Kinds::CARD_ABILITY).iter()).filter_map(move |e| {
            let of = e.affected.as_object()?;
            let Payload::CardAbility(grant) = e.payload else {
                return None;
            };
            (of.slot == slot && cut.is_none_or(|ts| e.timestamp > ts)).then_some(GrantRef {
                card: e.source,
                grant,
            })
        });
        // The abilities of its stickers, which it has in every zone (see CR 123.7).
        let stickers = self.sticker_grants_elsewhere(t, slot);
        (resolved.chain(self.static_card_grants(t, slot))).chain(stickers)
    }

    /// The `k`th ability effects give the card in `slot`
    /// ([`vellum_card::ObjectAbility::CardGrant`]), if it has one.
    #[inline]
    pub fn card_grant(&self, t: &GameTable, slot: L::Slot, k: u8) -> Option<GrantRef<L>> {
        self.card_grants(t, slot).nth(k.into())
    }

    /// The card in `slot` as printed, with its front face up, whatever its object is now.
    #[inline]
    pub fn printed_card(&self, slot: L::Slot) -> Copiable<L> {
        Copiable::of_card(self.object(slot).card)
    }

    /// Whether any resolved effect giving a card an ability or jump-start is live.
    #[inline]
    pub fn has_card_ability_effects(&self) -> bool {
        self.effects.of(Kinds::CARD_ABILITY).iter().next().is_some()
    }

    /// Whether a resolved effect gives the card in `slot` jump-start now (see CR 702.133a).
    #[inline]
    pub fn has_resolved_jump_start(&self, t: &GameTable, slot: L::Slot) -> bool {
        if !self.has_card_ability_effects() {
            return false;
        }
        let cut = if self.reaches_elsewhere() {
            self.last_graveyard_ability_loss(t, slot).map(|(_, ts)| ts)
        } else {
            None
        };
        self.effects.of(Kinds::CARD_ABILITY).iter().any(|e| {
            matches!(e.payload, Payload::CardJumpStart)
                && e.affected.as_object().is_some_and(|of| of.slot == slot)
                && cut.is_none_or(|ts| e.timestamp > ts)
        })
    }

    /// The escapes that resolved effects give the card in `slot` now (see CR 702.138a), as a set of
    /// bits: the bit at a place stands for the grant with that number among the game's
    /// ([`vellum_card::KeyedGrants`]). Where several give one, the player chooses which to pay.
    #[inline]
    pub fn resolved_escapes(&self, t: &GameTable, slot: L::Slot) -> u8 {
        if !self.has_card_ability_effects() {
            return 0;
        }
        let cut = if self.reaches_elsewhere() {
            self.last_graveyard_ability_loss(t, slot).map(|(_, ts)| ts)
        } else {
            None
        };
        (self.effects.of(Kinds::CARD_ABILITY).iter())
            .filter_map(|e| {
                let Payload::CardEscape(number) = e.payload else {
                    return None;
                };
                let of_card = e.affected.as_object().is_some_and(|of| of.slot == slot);
                (of_card && cut.is_none_or(|ts| e.timestamp > ts)).then_some(1 << number)
            })
            .fold(0, |given, one: u8| given | one)
    }

    /// The cards of `among` that have such an ability.
    #[inline]
    pub fn cards_given_abilities(
        &self,
        t: &GameTable,
        among: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        if self.effects.of(Kinds::CARD_ABILITY).iter().next().is_none()
            && !self.reaches_elsewhere()
            && !self.has_sheets()
        {
            return Bitboard::EMPTY;
        }
        among.filter(|slot| self.card_grant(t, slot, 0).is_some())
    }

    /// Whether an effect keeps the card in `slot`, in a hand, from being played
    /// ([`Continuous::CardBarred`](super::Continuous::CardBarred)): "that player ... can't play it".
    /// It may still be put onto the battlefield, discarded or cycled. With no card given anything by
    /// an effect, one AND.
    #[inline]
    pub fn is_barred_from_play(&self, slot: L::Slot) -> bool {
        self.effects.of(Kinds::CARD_ABILITY).iter().any(|e| {
            matches!(e.payload, Payload::CardBarred)
                && e.affected.as_object() == Some(self.object_ref(slot))
        })
    }
}
