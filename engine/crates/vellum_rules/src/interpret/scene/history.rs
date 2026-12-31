//! What a resolution reads of what the game kept only because a card asks: what an object damaged or was
//! damaged by, whether it was blocked, and what dealt a player damage.
//!
//! Implements: none. Reads the history that the kernel stores.

use vellum_card::{Filter, Objects, PastFact, PlayerDamage, SpecIx, Words};

use super::Scene;
use crate::filter::Evaluate as _;
use crate::layout::Layout;
use vellum_kernel::memos::LinkKind;

impl<L: Layout> Scene<'_, L> {
    /// Whether the object in `slot` passes [`Filter::Past`] of `fact`, which may be about the source
    /// of the ability.
    #[cold]
    #[inline(never)]
    pub(in crate::interpret) fn passes_history(
        &self,
        fact: PastFact,
        slot: L::Slot,
        words: &Words,
    ) -> bool {
        match fact {
            // A source that has left has forgotten what it damaged (see CR 400.7).
            PastFact::DealtDamageByThis => (self.source())
                .is_some_and(|of| self.s.linked(LinkKind::DamagedThisGame, of).contains(slot)),
            // One that has left is read as it was (see CR 608.2h).
            PastFact::DealtDamageToThisThisTurn => {
                (self.subject.of.source).is_some_and(|of| self.s.damagers_of(of).contains(slot))
            }
            // A source that has left is read as it was (see CR 603.10a).
            PastFact::TappedToPayForThis => (self.subject.of.source)
                .is_some_and(|of| self.s.linked(LinkKind::TappedToPay, of).contains(slot)),
            // A source that has left is read as it was, and is not what returned (see CR 400.7).
            PastFact::PhasedOutWithThis => (self.subject.of.source)
                .is_some_and(|of| self.s.linked(LinkKind::PhasedOutWith, of).contains(slot)),
            PastFact::WasBlockedThisTurn
            | PastFact::AttackedDuringYourLastTurn
            | PastFact::AttackedDuringControllersLastTurn
            | PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep => {
                Filter::Past(fact).matches(self.s, self.t, slot, self.you(), words)
            }
        }
    }

    /// Whether the first target of the ability dealt damage to the permanent in `slot` this turn
    /// ([`Filter::DEALT_DAMAGE_BY_TARGET`]), also once the target has left.
    #[cold]
    #[inline(never)]
    pub(in crate::interpret) fn is_damaged_by_target(&self, slot: L::Slot) -> bool {
        self.targets(SpecIx::new(0))
            .filter_map(|(_, target)| target.as_object())
            .any(|dealer| self.s.linked(LinkKind::Damaged, dealer).contains(slot))
    }

    /// Whether the ability's source, or what it triggered on, was blocked this turn, also once it has
    /// left (see CR 608.2h). None if there is no such object.
    #[cold]
    #[inline(never)]
    pub(super) fn was_blocked(&self, names: Objects) -> Option<bool> {
        let creature = if names == Objects::This {
            self.subject.of.source
        } else {
            self.subject.info.object
        };
        creature.map(|creature| self.s.was_blocked_this_turn(creature))
    }

    /// [`vellum_card::Condition::DamageHistory`].
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_damage_by(&self, damage: PlayerDamage) -> bool {
        match damage {
            // See CR 608.2h, "the effect uses the object's last known information."
            PlayerDamage::ByThis => self
                .subject
                .of
                .source
                .is_some_and(|by| self.s.damaged_this_game_by(by).contains(self.you())),
            PlayerDamage::BySpellThisTurn(spells) => {
                (self.s.last_spell_to_damage(self.t, self.you(), spells)).is_some()
            }
            PlayerDamage::ControlledLastSpell(_) => {
                unreachable!("the definition check leaves it to `Players::Who`")
            }
        }
    }
}
