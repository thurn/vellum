//! What a triggered mana ability does after it adds its mana
//! ([`vellum_card::Ability::after_added_mana`]): "Whenever a player taps a land for mana, if this
//! creature is tapped, that player adds one mana of any type that land produced. Then that land
//! deals 1 damage to that player." The condition of such an ability is read here too.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12 and CR 605.

use vellum_card::{Ability, Condition, Filter, ObjectAbility, Objects, Words};
use vellum_kernel::Number as _;

use super::{ActiveChange, active};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// A triggered mana ability that a tap for mana made trigger, which has an instruction to carry out
/// once the mana is added.
pub(in crate::mana) struct Then<L: Layout> {
    trigger: PendingTrigger<L>,
    ability: &'static Ability,
    words: Words,
}

impl<L: Layout> ActiveChange<L> {
    /// Whether the "if" of the ability that makes the change, if it has one, holds as the permanent
    /// in `slot` is tapped for mana (see CR 603.4). The cost has been paid by the time the ability
    /// triggers, so a permanent tapped for its own mana is tapped then, though it is read before.
    #[inline]
    pub(super) fn condition_holds(&self, s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
        self.printed
            .and_then(|(_, ability)| ability.condition())
            .is_none_or(|condition| self.holds(s, t, slot, condition))
    }

    #[cold]
    #[inline(never)]
    fn holds(&self, s: &State<L>, t: &GameTable, slot: L::Slot, condition: &Condition) -> bool {
        let Some(source) = self.source else {
            return true;
        };
        (source == slot && matches!(condition, Condition::Is(Objects::This, Filter::Tapped)))
            || crate::interpret::holds_for_source(s, t, source, condition, s.words_of(source))
    }
}

/// The abilities with an instruction after their mana that trigger as `player` taps the permanent in
/// `slot` for mana, read before its cost is paid.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "names the ability by its place on the printed face of its permanent"
)]
pub(in crate::mana) fn thens<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (player, slot): (Seat, L::Slot),
) -> Vec<Then<L>> {
    let object = s.object_ref(slot);
    active(s, t, None)
        .filter_map(|change| {
            let (id, ability) = change.printed?;
            let source = change.source?;
            ability.after_added_mana()?;
            if !change.matches_source(s, t, slot, player) {
                return None;
            }
            let index = match id {
                ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
                ObjectAbility::Granted(_)
                | ObjectAbility::Lent(..)
                | ObjectAbility::CardGrant(_) => vellum_card::AbilityIx::new(0),
            };
            let (card, face) = s.definition(source).record(t);
            Some(Then {
                trigger: PendingTrigger {
                    of: AbilityRef {
                        source: Some(s.object_ref(source)),
                        controller: change.controller.into(),
                        ability: TriggeredAbility::own(index),
                        card,
                        face,
                    },
                    info: TriggerInfo::new(Some(object), player, L::Count::ZERO),
                    ..PendingTrigger::default()
                },
                ability,
                words: s.ability_words(t, source, id),
            })
        })
        .collect()
}

impl<L: Layout> Then<L> {
    /// Whether the permanent with the ability is still on the battlefield.
    pub(in crate::mana) fn is_there(&self, s: &State<L>) -> bool {
        (self.trigger.of.source).is_some_and(|source| s.is_current(source))
    }

    /// Carries out the instruction, right after the mana ability it triggered on has resolved.
    #[cold]
    #[inline(never)]
    pub(in crate::mana) fn carry_out(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
    ) -> Result<(), Full> {
        crate::interpret::after_added_mana(s, t, sink, self.trigger, self.ability, self.words)
    }
}
