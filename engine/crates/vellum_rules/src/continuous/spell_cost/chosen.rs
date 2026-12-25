//! Whether a spell has the value a permanent chose as it entered, for a rule about what such
//! spells cost.
//!
//! Implements: none. The rules of chosen values and names are cited where they apply.

use vellum_card::{Face, Filter, Words, Zone};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::layout::Layout;

use super::super::rule_change::{Spelled, accepts_spelled as accepts};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether `spells`, the filter of a rule about what spells cost, reads what the permanent that
/// makes the rule chose as it entered, all of it or a part. A part of one is looked for only in a
/// game with a card that reads such a value, which a game that reads chosen card names alone is
/// not ([`Capability::ReadsChosen`]).
#[inline]
pub(super) fn reads_chosen(t: &GameTable, spells: Filter) -> bool {
    matches!(spells, Filter::Chosen(_)) || t.can(Capability::ReadsChosen) && spells.reads_chosen()
}

/// Whether `spells`, which reads what the permanent `source` chose as it entered, accepts the
/// spell with `face`: "Creature spells of the chosen type" asks for the value beside what the
/// spell is.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn accepts_with_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
    spells: Filter,
    spelled: Option<&Spelled>,
    x: u64,
) -> bool {
    let one = |part: Filter| {
        if let Filter::Chosen(_) = part {
            has_chosen_value(s, t, source, spell, face, spelled)
        } else {
            accepts(part, face, spelled, x)
        }
    };
    if let Filter::All(parts) = spells {
        parts.iter().all(|&part| one(part))
    } else {
        one(spells)
    }
}

/// Whether the spell with `face` has what the permanent `source` chose as it entered: the card
/// name ([`has_chosen_name`]), the card type or the creature type, read of the face being cast.
/// A changeling is every creature type. The card table accepts no other chosen value in a rule
/// about what spells cost.
fn has_chosen_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
    spelled: Option<&Spelled>,
) -> bool {
    let types = spelled.map_or(face.types, |c| c.types);
    match s.chosen(source) {
        Some(ChosenValue::CardType(n)) => types.intersects(CARD_TYPES[usize::from(n)].0),
        Some(value @ ChosenValue::CreatureType(_)) => value.is_of(
            t,
            types,
            face.defined_colors(),
            spelled.map_or_else(
                || t.subtypes().of(face.subtypes.read(&Words::NONE)),
                |c| c.subtypes,
            ),
        ),
        _ => has_chosen_name(s, t, source, spell, face),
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
