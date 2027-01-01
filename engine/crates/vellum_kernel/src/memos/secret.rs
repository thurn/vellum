//! A creature type or an opponent one player chose in secret for a permanent
//! ([`vellum_card::ChoiceEffect::ChooseSecretly`],
//! [`vellum_card::ChoiceEffect::RememberOpponentSecretly`]).
//!
//! Implements: none. Keeps the choice in the memo store and hides it from the other players.

use super::{Kinds, Layout, Memo, Queue as _, State};
use crate::chosen::ChosenValue;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::observation::Observation;
use crate::pending::{secret_answer, secret_entry};
use crate::rng::SplitMix64;
use crate::table::GameTable;
use vellum_card::{Behavior, CardDef, ChoiceEffect, ChosenKind, Effect, Subtype};

impl<L: Layout> State<L> {
    /// Has the permanent in `slot` remember that `by` secretly chose `value` for it, in place of
    /// any earlier secret choice of the same kind. Every player sees that one was made and none but `by` which.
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
        let memo = if let Some(chosen) = value.player() {
            Memo::SecretOpponent { chosen, by }
        } else {
            debug_assert_eq!(value.kind(), ChosenKind::CreatureType);
            let number = value.byte();
            Memo::SecretChoice { number, by }
        };
        if self.who_chose_secretly(slot).is_some() {
            let kind = std::mem::discriminant(&memo);
            let done =
                (self.memos).end(|e| !(e.slot == slot && std::mem::discriminant(&e.memo) == kind));
            self.settle_ended(done);
        }
        self.remember(slot, memo)
    }

    /// The player who secretly chose a value for the permanent in `slot`, if one did: every
    /// player knows who. With no permanent in the game that chose a value, one AND.
    #[inline]
    pub fn who_chose_secretly(&self, slot: L::Slot) -> Option<Seat> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::SecretChoice { by, .. } | Memo::SecretOpponent { by, .. } = memo {
                Some(by)
            } else {
                None
            }
        })
    }

    /// The opponent `player` secretly chose for the permanent in `slot`, if that player did: as
    /// [`State::secret_choice`], nobody else's choice is ever returned.
    #[inline]
    pub fn secret_opponent(&self, player: Seat, slot: L::Slot) -> Option<Seat> {
        self.memos.find(Kinds::CHOSEN, slot, |memo| {
            if let Memo::SecretOpponent { chosen, by } = memo {
                (by == player).then_some(chosen)
            } else {
                None
            }
        })
    }

    /// What `player` secretly chose for the permanent in `slot` that a cost revealing a choice of
    /// `kind` shows ([`vellum_card::Cost::reveals_secret`]).
    pub fn secret_choice_of(
        &self,
        player: Seat,
        slot: L::Slot,
        kind: ChosenKind,
    ) -> Option<ChosenValue<L>> {
        if kind == ChosenKind::Opponent {
            (self.secret_opponent(player, slot)).map(ChosenValue::Player)
        } else {
            self.secret_choice(player, slot)
        }
    }

    /// The creature type `player` secretly chose for the permanent in `slot`, if that player did. No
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
            .and_then(|number| ChosenValue::of_number(ChosenKind::CreatureType, number.into()))
    }

    /// Replaces each opponent that a player other than `viewer` secretly chose in the paused
    /// run's record with one of that player's opponents drawn from `rng`, so that the answer is
    /// not replayed into a state dealt for `viewer`.
    fn redraw_secret_answers(&mut self, viewer: Seat, rng: &mut SplitMix64) {
        let Some((mut secrets, len)) =
            (self.pending.paused()).map(|paused| (paused.secrets, paused.record.len()))
        else {
            return;
        };
        for position in 0..len {
            let marked = secrets & 1 != 0;
            secrets >>= 1;
            let entry = (self.pending.paused())
                .and_then(|paused| paused.record.as_slice().get(position).copied());
            let Some(entry) = entry.filter(|_| marked) else {
                continue;
            };
            let Some(by) = secret_answer::<L>(entry).1.filter(|&by| by != viewer) else {
                continue;
            };
            let drawn = rng.below(u64::from(self.opponents_of(by).count().max(1)));
            if let Ok(drawn) = usize::try_from(drawn)
                && let Ok(drawn) = L::Index::try_from(drawn)
                && let Some(paused) = self.pending.paused_mut()
                && let Some(entry) = paused.record.as_mut_slice().get_mut(position)
            {
                *entry = secret_entry::<L>(drawn, by);
            }
        }
    }

    /// Makes each secret choice of this game, an earlier state of `now`, what it is there.
    pub(crate) fn agree_on_secrets(&mut self, now: &Self) {
        let secret = |memo: Memo<L>| {
            matches!(
                memo,
                Memo::SecretChoice { .. } | Memo::SecretOpponent { .. }
            )
        };
        for entry in self.memos.entries.as_mut_slice() {
            if secret(entry.memo)
                && let Some(is) = (now.memos.entries.as_slice().iter())
                    .find(|is| is.slot == entry.slot && is.memo.same_variant(entry.memo))
            {
                entry.memo = is.memo;
            }
        }
    }

    /// Replaces every secret choice that `viewer` did not make with one drawn from `rng` among
    /// the values its card offers, or among the chooser's opponents, so that a state dealt for them
    /// tells nothing of what was chosen ([`Observation::determinize`]), by what a permanent
    /// remembers or by a paused run's record.
    #[cold]
    #[inline(never)]
    pub(crate) fn redraw_secret_choices(
        &mut self,
        t: &GameTable,
        viewer: Seat,
        rng: &mut SplitMix64,
    ) {
        self.redraw_secret_answers(viewer, rng);
        for i in 0..self.memos.entries.len() {
            let entry = self.memos.entries.as_slice()[i];
            if let Memo::SecretOpponent { by, .. } = entry.memo
                && by != viewer
            {
                // A player who has left is no longer anyone the ability could affect.
                let opponents = self.opponents_of(by);
                let drawn = rng.below(u64::from(opponents.count().max(1)));
                let drawn = usize::try_from(drawn).expect("an index");
                if let Some(chosen) = opponents.in_seat_order().nth(drawn) {
                    self.memos.entries.as_mut_slice()[i].memo = Memo::SecretOpponent { chosen, by };
                }
                continue;
            }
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
        let (shown, viewer) = (self.shown(), self.viewer());
        (shown.secret_choice(viewer, slot))
            .or_else(|| shown.secret_choice_of(viewer, slot, ChosenKind::Opponent))
    }
}
