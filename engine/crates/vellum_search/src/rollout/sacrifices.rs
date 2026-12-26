//! The rollout policy's answers to sacrificing permanents for a lower cost, and to sacrificing
//! a permanent or discarding a card rather than losing life
//! ([`Purpose::SacrificeOrDiscard`]).
//!
//! [`Purpose::SacrificeOrDiscard`]: vellum_engine::card::Purpose::SacrificeOrDiscard

use vellum_engine::card::AbilityKind;
use vellum_engine::{Choice, Decision, Layout, Opt, Zone};

use crate::bounded::Quantity as _;

use super::Pick;
use super::policy::Policy;

/// A permanent or card worth less than this is given rather than a large loss of life: what a
/// land the seat still needs is worth.
pub(super) const CHEAP: i32 = 80;

/// The least life a choice must save before a cheap permanent or card is given for it.
const WORTH_SAVING: u16 = 3;

/// Added to the score of what is given first, above any object's worth.
pub(super) const FIRST: i32 = 1_000_000;

impl<L: Layout> Policy<'_, L> {
    /// What is given up for a lower cost: nothing once the cost can be paid, and until then the
    /// cheapest object, a token before a card and one that makes no mana before one that does. A
    /// card in hand is worth what it is worth to hold.
    pub(super) fn reducing_sacrifice(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let s = self.obs.shown();
        let done = d.candidates.options().any(|option| option == Opt::Done);
        pick.choose_fixed(d, |c| match c.object() {
            None => Some(0),
            Some(_) if done => None,
            Some(slot) => {
                let token = self.obs.object(slot).is_token();
                let mana = s
                    .abilities(self.t, slot)
                    .any(|(_, a)| a.kind() == AbilityKind::Mana);
                let class = i32::from(token) * 2 + i32::from(!mana);
                let worth = if self.obs.object(slot).zone() == Zone::Hand {
                    self.in_hand(slot)
                } else {
                    self.value(slot)
                };
                Some(class * FIRST + (FIRST - 1 - worth.clamp(0, FIRST - 1)))
            }
        })
    }

    /// What exiling the seat's own object in `slot` is worth, where an effect makes it exile one of
    /// its permanents or cards ([`vellum_engine::card::Prompt::exile_one_of_own`]). A card in the
    /// graveyard goes first, then what is worth least to hold or control, and the source of the
    /// effect only when nothing else is left, since its leaving may lose the game.
    pub(super) fn own_exile(&self, slot: L::Slot) -> i32 {
        let object = self.obs.object(slot);
        let source = self
            .obs
            .resolving_entry()
            .and_then(vellum_engine::state::StackEntry::source);
        if source.is_some_and(|source| source.slot == slot) {
            return -FIRST;
        }
        match object.zone() {
            Zone::Graveyard => 0,
            Zone::Hand => -1 - self.in_hand(slot).max(0),
            _ => -1 - self.value(slot).max(0),
        }
    }

    /// The permanent or card given so that life is not lost: a token or a land card in hand
    /// first, then anything cheap where the life saved is worth it, and anything at all where
    /// the life lost would be lethal. Otherwise the end.
    pub(super) fn sacrifice_or_discard(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let life = self.obs.player(self.me).life().quantity_i64();
        let lethal = life <= i64::from(d.prompt.count) * i64::from(d.prompt.most);
        pick.choose_fixed(d, |c| {
            let Some(slot) = c.object() else {
                return Some(0);
            };
            let object = self.obs.object(slot);
            let in_hand = object.zone() == Zone::Hand;
            let worth = if in_hand {
                self.in_hand(slot)
            } else {
                self.value(slot)
            }
            .clamp(0, FIRST - 1);
            if (!in_hand && object.is_token()) || (in_hand && self.is_land(slot)) {
                Some(2 * FIRST - worth)
            } else if lethal || (d.prompt.count >= WORTH_SAVING && worth < CHEAP) {
                Some(FIRST - worth)
            } else {
                None
            }
        })
    }
}
