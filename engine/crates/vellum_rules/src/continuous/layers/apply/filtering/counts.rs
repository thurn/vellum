//! Counting helpers over the battlefield using the layer results applied so far.
//!
//! Implements: none. Counting helpers for the layer effects in the parent module.

use vellum_card::mana::devotion_symbols;
use vellum_card::{Colors, Types};
use vellum_kernel::derive::Rederive;
use vellum_kernel::query::{is_most_common_alone, most_common_among, party_among, party_roles};
use vellum_kernel::static_ability;

use super::super::Reader;
use super::passes;
use crate::continuous::layers::player_rules::attacked_by;
use crate::filter::Filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::table::GameTable;

/// The devotion to `colors` of `you`, the controller after layer 2 of the permanent whose
/// ability reads it (see CR 700.5): the symbols of those colors in the mana costs of the
/// permanents `you` control as the layers so far left them, each cost after copy effects,
/// which apply before every layer (see CR 700.5a). A stack of tokens counts each token.
pub(in crate::continuous::layers::apply) fn devotion<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    colors: Colors,
    you: Seat,
) -> usize {
    let extra_kind = t.rules_of(vellum_kernel::rule_changes::RuleKind::ExtraDevotion);
    let mut total = s
        .battlefield()
        .iter()
        .zip(s.rows())
        .filter(|(_, row)| row.controller == you)
        .map(|(&slot, _)| {
            let symbols = devotion_symbols(s.copiable(slot).mana_cost(t), colors);
            let each = usize::try_from(symbols).unwrap_or(usize::MAX);
            each.saturating_mul(usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX))
        })
        .fold(0, usize::saturating_add);
    if !extra_kind.is_empty() {
        for (&slot, row) in s.battlefield().iter().zip(s.rows()) {
            total = total.saturating_add(s.extra_devotion_from(
                t,
                slot,
                extra_kind,
                row.controller,
                you,
            ));
        }
    }
    total
}

/// Whether the color that the permanent at battlefield position `at` chose is more common than any
/// other among the nontoken permanents that the player it chose controls, by the colors and
/// controllers the layers so far left them (see CR 105.2).
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn chosen_color_most_common<L: Layout>(
    s: &Rederive<'_, L>,
    at: usize,
) -> bool {
    let source = s.battlefield()[at];
    let Some(player) = s.chosen_player(source) else {
        return false;
    };
    let theirs = (s.battlefield().iter().zip(s.rows()))
        .filter(|&(&slot, row)| row.controller == player && !s.object(slot).is_token());
    is_most_common_alone(
        s.chosen_color(source),
        &mut theirs.map(|(_, row)| (row.colors, 1)),
    )
}

/// The number of permanents that pass the first of `filters` and that defending player controls,
/// while the permanent that the one with the ability is attached to is attacking, or else of those
/// that pass the second and that its controller controls (see CR 508.5), by the controllers layer 2
/// left. An attack and the end of one mark the results stale
/// ([`vellum_kernel::static_ability::Inputs::ATTACKERS`]).
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_by_hosts_attack<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (attacking, otherwise): (Filter, Filter),
    by: Reader,
) -> usize {
    let host = (by.at).and_then(|at| s.object(s.battlefield()[at]).attached_to());
    let Some(host) = host else {
        return 0;
    };
    let controller = |slot| (s.battlefield_position(slot)).map(|at| s.rows()[at].controller);
    let (filter, player) = if s.object(host).is_attacking() {
        (attacking, attacked_by(s, host, &controller))
    } else {
        (otherwise, controller(host))
    };
    (s.battlefield().iter().zip(s.rows()).enumerate())
        .filter(|&(i, (_, row))| player == Some(row.controller) && passes(s, t, filter, i, by))
        .map(|(_, (&slot, _))| usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX))
        .fold(0, usize::saturating_add)
}

/// The most common color among all permanents by the colors the layers so far left each, with every
/// color tied for it (see CR 105.2). Each token of a stack counts.
pub(in crate::continuous::layers::apply) fn most_common_colors<L: Layout>(
    s: &Rederive<'_, L>,
) -> Colors {
    let permanents = s.battlefield().iter().zip(s.rows());
    most_common_among(&mut permanents.map(|(&slot, row)| (row.colors, s.multiplicity(slot))))
}

/// The number of creatures in the party of `you`, the controller after layer 2 of the permanent
/// whose ability reads it (see CR 700.8), by the types and controllers the layers so far left
/// each permanent.
pub(in crate::continuous::layers::apply) fn party<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    you: Seat,
) -> usize {
    let mut creatures = (s.battlefield().iter().zip(s.rows()))
        .filter(|(_, row)| row.controller == you && row.types.contains(Types::CREATURE))
        .map(|(&slot, row)| {
            let has = |subtype| row.subtypes.contains(t.subtypes(), subtype);
            (party_roles(&has), s.multiplicity(slot))
        });
    usize::from(party_among(&mut creatures))
}

/// The number of permanents that pass `filter`, each token of a stack counted. With `other`,
/// the permanent with the ability is left out, or one token of its stack.
pub(in crate::continuous::layers::apply) fn count_permanents<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    other: bool,
    by: Reader,
) -> usize {
    let battlefield = s.battlefield();
    let passing = (0..battlefield.len()).filter(|&i| passes(s, t, filter, i, by));
    let count = if s.has_stacks() {
        passing.fold(0usize, |count, i| {
            let each = usize::try_from(s.multiplicity(battlefield[i])).unwrap_or(usize::MAX);
            count.saturating_add(each)
        })
    } else {
        passing.count()
    };
    count - usize::from(other && by.at.is_some_and(|at| passes(s, t, filter, at, by)))
}

/// "Other [permanents] with the same name as that [permanent]": the permanents that every other of
/// `parts` accepts and that have a name in common with `that`, without `that` itself, each token of a
/// stack counted. An object with no name shares none (see CR 201.2a).
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_namesakes<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    that: L::Slot,
    by: Reader,
) -> usize {
    let names = s.names_of(t, that);
    let same_name =
        |i: usize| vellum_kernel::filter::same_name(names, s.names_of(t, s.battlefield()[i]));
    let compared = (
        static_ability::SHARES_ITS_NAME,
        &same_name as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, Some(that)), compared, by)
}

/// "Other [permanents] that share a creature type with [that permanent]": the permanents that every
/// other of `parts` accepts and that have a creature type in common with `that` as layer 4 left
/// both, without `that` itself, each token of a stack counted once however many types it shares. A
/// permanent with no creature type shares none (see CR 205.3m).
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_kin<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    that: L::Slot,
    by: Reader,
) -> usize {
    let at =
        (s.battlefield_position(that)).expect("a layer changes a permanent on the battlefield");
    let types = s.rows()[at].subtypes;
    let shares = |i: usize| {
        vellum_kernel::filter::subtypes_share_creature_type(t, types, s.rows()[i].subtypes)
    };
    let compared = (
        static_ability::SHARES_ITS_CREATURE_TYPE,
        &shares as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, Some(that)), compared, by)
}

/// "[Permanents] with the same name as the exiled card": the permanents that every other of `parts`
/// accepts and that have a name in common with a card exiled with `source`, each token of a stack
/// counted once however many cards it shares a name with. None while no card is exiled with it.
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_named_as_exiled<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    source: ObjectRef<L>,
    by: Reader,
) -> usize {
    let cards = (s.exiled_with(t, source)).filter(|card| !s.object(card).is_token());
    let same_name = |i: usize| {
        let names = s.names_of(t, s.battlefield()[i]);
        cards.any(|card| vellum_kernel::filter::same_name(names, s.names_of(t, card)))
    };
    let compared = (
        static_ability::SHARES_EXILED_NAME,
        &same_name as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, None), compared, by)
}

/// The permanents other than `that`, if it names one, which `alike` accepts, by their place on the battlefield, and
/// so does each of `parts` but `compared`, the part that `alike` reads. Each token of a stack
/// counts, and `that` leaves out one token of its own.
#[cold]
#[inline(never)]
fn count_alike<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (parts, that): (&[Filter], Option<L::Slot>),
    (compared, alike): (Filter, &dyn Fn(usize) -> bool),
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| alike(i))
        .filter(|&i| {
            (parts.iter())
                .filter(|&&part| part != compared)
                .all(|&part| passes(s, t, part, i, by))
        })
        .map(|i| {
            let slot = s.battlefield()[i];
            let each = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
            each - usize::from(Some(slot) == that)
        })
        .fold(0, usize::saturating_add)
}

/// "Other [permanents]" than `that`, one a static ability affects: those that pass `filter`, without
/// `that` itself if it does, each token of a stack counted.
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_others<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    that: L::Slot,
    by: Reader,
) -> usize {
    let itself = (s.battlefield_position(that)).is_some_and(|at| passes(s, t, filter, at, by));
    count_permanents(s, t, filter, false, by) - usize::from(itself)
}

/// "The number of [kind] counters on [permanents]": those on each permanent that `filter` accepts,
/// each token of a stack counted.
pub(in crate::continuous::layers::apply) fn count_counters<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    kind: vellum_card::CounterKind,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| s.counters_on_each(s.battlefield()[i], kind))
        .fold(0, usize::saturating_add)
}

/// "The number of [kind] counters on other [permanents]": those on each permanent that the filter
/// accepts except `that`, or except one token of its stack.
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_others_counters<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (filter, kind): (Filter, vellum_card::CounterKind),
    that: L::Slot,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| {
            let slot = s.battlefield()[i];
            let counters = s.counters_on_each(slot, kind);
            if slot != that {
                return counters;
            }
            let stacked = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
            counters - counters / stacked.max(1)
        })
        .fold(0, usize::saturating_add)
}

/// "[Permanents] attached to it": the permanents attached to `host` that every other of `parts`
/// accepts, each token of a stack counted.
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn count_attached<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    host: L::Slot,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| s.object(s.battlefield()[i]).attached_to() == Some(host))
        .filter(|&i| {
            (parts.iter())
                .filter(|&&part| part != static_ability::ATTACHED_TO_IT)
                .all(|&part| passes(s, t, part, i, by))
        })
        .map(|i| usize::try_from(s.multiplicity(s.battlefield()[i])).unwrap_or(usize::MAX))
        .fold(0, usize::saturating_add)
}

/// "The greatest mana value among [permanents]" that pass `filter`, and 0 with none, as a
/// power that a characteristic-defining ability sets (see [CR 613.4a]): "Layer 7a: Effects from
/// characteristic-defining abilities that define power and/or toughness are applied." No layer
/// changes a mana value, and a token copy has that of what it copies (see CR 202.3). With
/// `other`, the permanent with the ability is left out, but not the other tokens of its stack.
///
/// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
#[cold]
#[inline(never)]
pub(in crate::continuous::layers::apply) fn greatest_mana_value<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    other: bool,
    by: Reader,
) -> Result<usize, Full> {
    let left_out = |i: usize| other && by.at == Some(i) && s.multiplicity(s.battlefield()[i]) == 1;
    let greatest = (0..s.battlefield().len())
        .filter(|&i| !left_out(i))
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| s.mana_value(t, s.battlefield()[i]))
        .max();
    usize::try_from(greatest.unwrap_or(0)).map_err(|_| Full::here())
}
