//! Whether a spell has the value a permanent chose as it entered, or a card type of a card exiled
//! with that permanent, for a rule about what such spells cost.
//!
//! Implements: none. The rules of chosen values and linked cards are cited where they apply.

use vellum_card::{ChosenKind, Face, Filter, Words, Zone};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::filter::subtypes_share_creature_type;
use vellum_kernel::layout::Layout;

use super::super::rule_change::{Spelled, accepts_through};
use crate::filter::is_for;
use crate::interpret;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether `spells`, the filter of a rule about what spells cost, reads what only the permanent that
/// makes the rule can tell: what it chose as it entered, or the cards exiled with it. A part of one is looked for only in a
/// game with a card that reads such a value, which a game that reads chosen card names alone is
/// not ([`Capability::ReadsChosen`]), and the linked cards only in one with a card that prices spells
/// by them ([`Capability::PricesByLinkedExile`]).
#[inline]
pub(super) fn reads_maker(t: &GameTable, spells: Filter) -> bool {
    matches!(spells, Filter::Chosen(_))
        || shares_with_maker(spells)
        || t.can_either(Capability::ReadsChosen, Capability::PricesByLinkedExile)
            && (spells.reads_chosen() || spells.shares_card_type_with().is_some())
}

/// Whether `spells` asks for a creature type shared with the permanent that says it
/// ([`Filter::SharesCreatureTypeWithThis`]), or for a commander, whose owner is compared with that
/// permanent's controller ([`Filter::YOUR_COMMANDER_CARD`]).
fn shares_with_maker(spells: Filter) -> bool {
    let shares =
        |part: &Filter| matches!(part, Filter::SharesCreatureTypeWithThis | Filter::Commander);
    if let Filter::All(parts) = spells {
        parts.iter().any(shares)
    } else {
        shares(&spells)
    }
}

/// Whether `spells`, which asks the permanent `source` ([`reads_maker`]), accepts the spell with
/// `face`: "Creature spells of the chosen type" asks for the value beside what the spell is. A
/// spell that shares a card type with a card exiled with `source` is accepted once, however many
/// types it shares, and one with no card exiled is not (see [CR 607.2a]): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction to
/// exile them in the first ability."
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn accepts_with_maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
    spells: Filter,
    spelled: Option<&Spelled>,
    x: u64,
) -> bool {
    let words = s.words_of(source);
    let one = |part: Filter| {
        if let Filter::Chosen(kind) = part {
            has_chosen_value(s, t, (source, kind), spell, face, spelled)
        } else if part == Filter::SharesCreatureTypeWithThis {
            shares_creature_type(s, t, source, face, spelled)
        } else if part == Filter::Commander {
            // The card is one whatever zone it is cast from and whoever casts it (see CR 903.3).
            s.is_commander(spell)
        } else if let Filter::Owned(players) = part {
            (s.object(spell).owner())
                .is_some_and(|owner| is_for(players, owner, s.derived(source).controller))
        } else if let Filter::SharesCardTypeWith(&cards) = part {
            let you = s.derived(source).controller;
            (spelled.map_or(face.types, |c| c.types))
                .intersects(interpret::types_among_for(s, t, source, you, cards))
        } else {
            accepts_through(part, face, spelled, x, &words)
        }
    };
    if let Filter::All(parts) = spells {
        parts.iter().all(|&part| one(part))
    } else {
        one(spells)
    }
}

/// Whether the spell with `face` has the value of the kind that the permanent `source` chose as it
/// entered: the card
/// name ([`has_chosen_name`]), the card type or the creature type, read of the face being cast.
/// A changeling is every creature type. The card table accepts no other chosen value in a rule
/// about what spells cost.
fn has_chosen_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (source, kind): (L::Slot, ChosenKind),
    spell: L::Slot,
    face: &Face,
    spelled: Option<&Spelled>,
) -> bool {
    let types = spelled.map_or(face.types, |c| c.types);
    match s.chosen_of(source, kind) {
        Some(ChosenValue::CardType(n)) => types.intersects(CARD_TYPES[usize::from(n)].0),
        Some(value @ ChosenValue::CreatureType(_)) => value.is_of(
            t,
            types,
            spelled.map_or_else(|| face.defined_colors(), |c| c.colors),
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
    s.card_names_chosen(t, source).any(|name| {
        if s.object(spell).zone() == Zone::Stack {
            s.has_name(t, spell, name)
        } else {
            s.copiable(spell).has_name_as_spell(t, face, name)
        }
    })
}

/// Whether the spell with `face` and the permanent `source` have a creature type in common, each
/// as it is now (see [CR 205.3m]): "Creatures and kindreds share their lists of subtypes; these
/// subtypes are called creature types." A changeling spell has every one.
///
/// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
fn shares_creature_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    face: &Face,
    spelled: Option<&Spelled>,
) -> bool {
    let spells = spelled.map_or_else(
        || t.subtypes().of(face.subtypes.read(&Words::NONE)),
        |c| c.subtypes,
    );
    subtypes_share_creature_type(t, spells, s.derived(source).subtypes)
}
