//! A creature type one player chose in secret for a permanent
//! ([`vellum_card::ChoiceEffect::ChooseSecretly`]).
//!
//! Implements: none. Keeps the choice in the memo store and hides it from the other players.

use super::{Kinds, Layout, Memo, Queue as _, State};
use crate::chosen::ChosenValue;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::observation::Observation;
use crate::rng::SplitMix64;
use crate::table::GameTable;
use vellum_card::{Behavior, CardDef, ChoiceEffect, ChosenKind, Effect, Subtype};

impl<L: Layout> State<L> {
    /// Has the permanent in `slot` remember that `by` secretly chose `value` for it, in place of
    /// any earlier secret choice. Every player sees that one was made and none but `by` which.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn choose_secretly(
        &mut self,
        slot: L::Slot,
        value: ChosenValue<L>,
        by: Seat,
    ) -> Result<(), Full> {
        debug_assert_eq!(value.kind(), ChosenKind::CreatureType);
        if self.who_chose_secretly(slot).is_some() {
            let done = (self.memos)
                .end(|e| !(e.slot == slot && matches!(e.memo, Memo::SecretChoice { .. })));
            self.settle_ended(done);
        }
        let number = value.number();
        self.remember(slot, Memo::SecretChoice { number, by })
    }

    /// The player who secretly chose a value for the permanent in `slot`, if one did: every
    /// player knows who. With no permanent in the game that chose a value, one AND.
    #[inline]
    pub fn who_chose_secretly(&self, slot: L::Slot) -> Option<Seat> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::SecretChoice { by, .. } = memo {
                Some(by)
            } else {
                None
            }
        })
    }

    /// The value `player` secretly chose for the permanent in `slot`, if that player did. No
    /// other player's choice is ever returned, since only the player who made it can reveal it.
    #[inline]
    pub fn secret_choice(&self, player: Seat, slot: L::Slot) -> Option<ChosenValue<L>> {
        self.memos
            .find(Kinds::CHOSEN, slot, |memo| {
                if let Memo::SecretChoice { number, by } = memo {
                    (by == player).then_some(number)
                } else {
                    None
                }
            })
            .and_then(|number| ChosenValue::of_number(ChosenKind::CreatureType, number))
    }

    /// Replaces every secret choice that `viewer` did not make with one drawn from `rng` among
    /// the values its card offers, so that a state dealt for them tells nothing of what was
    /// chosen ([`Observation::determinize`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn redraw_secret_choices(
        &mut self,
        t: &GameTable,
        viewer: Seat,
        rng: &mut SplitMix64,
    ) {
        for i in 0..self.memos.entries.len() {
            let entry = self.memos.entries.as_slice()[i];
            let Memo::SecretChoice { by, .. } = entry.memo else {
                continue;
            };
            if by == viewer {
                continue;
            }
            // A permanent that has become a copy of another keeps its own card's choice.
            let card = self.object(entry.slot).card;
            let offered = offered(t.def(card)).or_else(|| {
                let really = self.really(entry.slot)?;
                offered(t.def(really))
            });
            // With no such card to read, as under a merged permanent, any type of the game may be it.
            let types: Vec<u8> = (t.subtypes().creature_types())
                .filter(|(_, subtype)| offered.is_none_or(|among| among.contains(subtype)))
                .map(|(n, _)| n)
                .collect();
            let drawn = rng.below(types.len() as u64);
            let number = types[usize::try_from(drawn).expect("an index")];
            self.memos.entries.as_mut_slice()[i].memo = Memo::SecretChoice { number, by };
        }
    }
}

/// The creature types an ability of `def` has its controller choose among in secret, if one does.
fn offered(def: &CardDef) -> Option<&'static [Subtype]> {
    let found = std::cell::Cell::new(None);
    for ability in def.faces.iter().flat_map(|face| face.abilities) {
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|instruction| {
                if let Effect::Choice(ChoiceEffect::ChooseSecretly { among, .. }) = *instruction {
                    found.set(Some(among));
                }
                found.get().is_some()
            });
        }
    }
    found.get()
}

impl<L: Layout> Observation<'_, L> {
    /// The value the viewer secretly chose for the permanent in `slot`, if they chose one.
    #[inline]
    pub fn secret_choice(&self, slot: L::Slot) -> Option<ChosenValue<L>> {
        self.shown().secret_choice(self.viewer(), slot)
    }
}
