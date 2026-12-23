//! Whether a spell has the value a permanent chose as it entered, for a rule about what such
//! spells cost.
//!
//! Implements: none. The rules of chosen values and names are cited where they apply.

use vellum_card::{Face, Zone};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::layout::Layout;

use crate::state::State;
use crate::table::GameTable;

/// Whether the spell with `face` has what the permanent `source` chose as it entered: the card
/// name ([`has_chosen_name`]) or the card type, read of the face being cast. The card table
/// accepts no other chosen value in a rule about what spells cost.
#[cold]
#[inline(never)]
pub(super) fn has_chosen_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
) -> bool {
    if let Some(ChosenValue::CardType(n)) = s.chosen(source) {
        face.types.intersects(CARD_TYPES[usize::from(n)].0)
    } else {
        has_chosen_name(s, t, source, spell, face)
    }
}

/// Checks the name of the spell face being cast. Before casting, that face may differ
/// from the one the card has in its current zone (see [CR 709.3b]): "While on the stack,
/// only the characteristics of the half being cast exist." A fused spell has both halves' names
/// (see [CR 709.4a]): "An object has the chosen name if one of its names is the chosen name."
/// When showing the cost of a card in hand, check the face whose cost is displayed.
///
/// [CR 709.3b]: https://yawgatog.com/resources/magic-rules/#R7093b
/// [CR 709.4a]: https://yawgatog.com/resources/magic-rules/#R7094a
#[cold]
#[inline(never)]
fn has_chosen_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
) -> bool {
    s.chosen(source)
        .and_then(|chosen| chosen.card_name(t))
        .is_some_and(|name| {
            if s.object(spell).zone() == Zone::Stack {
                s.has_name(t, spell, name)
            } else {
                s.copiable(spell).has_name_as_spell(t, face, name)
            }
        })
}
