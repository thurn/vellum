//! The modes chosen for "choose one that hasn't been chosen", of an ability whose source leaves
//! while it waits, and the card names chosen for "choose a card name that hasn't been chosen", of
//! one whose source leaves while it is on the stack.
//!
//! Implements: none. The modes are chosen under the rules declared by `casting::modal`.

use super::ability;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{StackItem, State, Zone};
use crate::table::GameTable;

/// Keeps the last-known information of each departing permanent that is the source of a waiting
/// ability that chooses a mode "that hasn't been chosen". The new object it becomes remembers no
/// modes (see CR 400.7), so its row says which were chosen
/// ([`vellum_kernel::LastKnown::modes_chosen`]). A permanent that leaves together with others
/// can trigger for each of them, and the ruling of Genku, Future Shaper says "you must still
/// choose different modes for each instance of the triggered ability that's put onto the stack".
///
/// So is the source of an activated ability on the stack that copies a card by a name "that hasn't
/// been chosen", which is chosen only as it resolves. Each name is remembered as a mode is, by its
/// place in the list ([`vellum_card::ChoiceEffect::ChooseUnchosenCardCopy`]). The same is so of the
/// source of a triggered ability that chooses a number "that hasn't been chosen"
/// ([`vellum_card::ChoiceEffect::GuessUnused`]).
#[cold]
#[inline(never)]
pub(super) fn keep_sources<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone)>,
) -> Result<(), Full> {
    for (slot, _) in leaving {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let source = Some(permanent.into());
        let waiting = s.triggers().iter().find_map(|pending| {
            if pending.of.source != source {
                return None;
            }
            let ability = ability(t, &pending.of);
            if ability.chooses_unchosen() {
                return Some((pending.of, false));
            }
            let modal = ability.modes()?;
            (modal.choose.unchosen).then_some((pending.of, modal.choose.this_turn))
        });
        if let Some((of, this_turn)) = waiting {
            s.keep_modes_chosen(t, permanent, &of, this_turn)?;
        }
        let copying = s.stack().iter().find_map(|entry| match entry.item {
            StackItem::Activated { of, .. } if of.source == source => {
                let ability = entry.ability_in(t)?;
                ability.chooses_unchosen().then_some(of)
            }
            StackItem::Activated { .. } | StackItem::Triggered { .. } | StackItem::Spell { .. } => {
                None
            }
        });
        if let Some(of) = copying {
            s.keep_modes_chosen(t, permanent, &of, false)?;
        }
        let guessing = s.stack().iter().find_map(|entry| match entry.item {
            StackItem::Triggered { of, .. } if of.source == source => {
                let ability = entry.ability_in(t)?;
                ability.chooses_unchosen().then_some(of)
            }
            StackItem::Activated { .. } | StackItem::Triggered { .. } | StackItem::Spell { .. } => {
                None
            }
        });
        if let Some(of) = guessing {
            s.keep_modes_chosen(t, permanent, &of, false)?;
        }
    }
    Ok(())
}
