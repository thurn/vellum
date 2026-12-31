//! The legend rule (see CR 704.5j): which legendary permanents share a name and a controller, the
//! question of which to keep, and the ones that go to the graveyard.
//!
//! Implements: none. The state-based actions module declares the rule.

use super::Legendary;
use crate::bitboard::Bitboard;
use crate::card::Supertypes;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::replacement::event::{self, Entry, Reason, Sink};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

/// The legendary permanents each player controls that the legend rule applies to.
fn legendary<L: Layout>(s: &State<L>, t: &GameTable) -> Legendary<L> {
    let mut by_controller: Legendary<L> = Table::filled(Bitboard::EMPTY);
    // A permanent's derived characteristics, its controller among them, are at its place in
    // the battlefield list.
    for (slot, d) in s.permanents_with_derived() {
        if d.supertypes.contains(Supertypes::LEGENDARY) {
            by_controller[d.controller.index()].insert(slot);
        }
    }
    rule_change::exempt_legends(s, t, &mut by_controller);
    by_controller
}

/// Whether the permanents in `a` and `b` have the same name.
fn same_name<L: Layout>(s: &State<L>, t: &GameTable, a: L::Slot, b: L::Slot) -> bool {
    (s.compared_name(t, a)).is_some_and(|name| s.compared_name(t, b) == Some(name))
        || s.share_an_added_name(t, a, b)
}

/// Whether two of the permanents `mine` may have the same name. Two equal names have the same
/// length and the same letters at each place, so where no two names agree on that, no pair is
/// compared. Every check of state-based actions asks this of each player's legendary permanents.
fn some_names_may_repeat<L: Layout>(s: &State<L>, t: &GameTable, mine: Bitboard<L::Slot>) -> bool {
    // A permanent may have names that its letters say nothing of.
    if t.can(Capability::AddsAllNames) {
        return true;
    }
    let (_, repeats) = mine
        .one_per_stack()
        .fold((0u64, false), |(met, repeats), slot| {
            let name = s.permanent_name(t, slot).as_bytes();
            let letter = |place: usize| name.get(place).map_or(0, |&letter| usize::from(letter));
            let bit = 1u64 << ((name.len() + letter(0) * 5 + letter(name.len() / 2) * 11) % 64);
            (met | bit, repeats || met & bit != 0)
        });
    repeats
}

/// Whether some player controls two legendary permanents of `legendary` with the same name:
/// whether any legend-rule group exists, kept or not.
pub(super) fn any_group<L: Layout>(s: &State<L>, t: &GameTable, legendary: &Legendary<L>) -> bool {
    legendary.iter().any(|&mine| {
        (mine.one_per_stack().several()
            && some_names_may_repeat(s, t, mine)
            && mine.any_pair(|a, b| same_name(s, t, a, b)))
            // One slot can hold several tokens of one name.
            || (s.has_stacks() && mine.any(|slot| s.multiplicity(slot) >= 2))
    })
}

/// The legendary permanents with the same controller and name as the one in `slot`, of
/// `legendary`, each player's.
fn legend_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    legendary: &Legendary<L>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    // The name of a permanent is its face up's (see CR 712.6c, 712.6d), or the one its copy
    // effect's exception gives it (see CR 707.9b), or the one an effect set (see CR 612.8).
    // Or it is one of those of all cards of a kind that an effect adds (see CR 201.2a).
    legendary[s.controller(slot).index()]
        .filter(|other| other == slot || same_name(s, t, slot, other))
}

/// The choice for the next legend-rule group in APNAP order (see CR 704.5j).
#[cold]
#[inline(never)]
pub(crate) fn legend_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
) -> Option<crate::decision::Decision<L>> {
    let (player, group) = unresolved_legends(s, t, kept)?;
    Some(crate::decision::Decision::objects(
        player,
        crate::decision::DecisionKind::ChooseObject,
        crate::engine::collapse(s, group),
        crate::card::Prompt::new(crate::card::Purpose::LegendRule).most(1),
    ))
}

/// The first legend-rule group, in APNAP order, with no permanent in `kept`: its controller
/// and members.
///
/// [CR 704.5j](https://yawgatog.com/resources/magic-rules/#R7045j): "If two or more legendary
/// permanents with the same name are controlled by the same player, that player chooses one of
/// them, and the rest are put into their owners' graveyards. This is called the 'legend
/// rule.'"
pub(crate) fn unresolved_legends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
) -> Option<(Seat, Bitboard<L::Slot>)> {
    let legendary = &legendary(s, t);
    for player in s.players_in_turn_order(s.players()) {
        let mut seen = Bitboard::EMPTY;
        for &slot in s.battlefield() {
            if !legendary[player.index()].contains(slot) || seen.contains(slot) {
                continue;
            }
            let group = legend_group(s, t, legendary, slot);
            if s.each_token(group).count() >= 2 && (group & kept).is_empty() {
                return Some((player, group));
            }
            seen |= group;
        }
    }
    None
}

/// Applies the legend rule once every group has a kept permanent: the rest go to their
/// owners' graveyards, simultaneously.
pub(crate) fn apply_legend_rule<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let legendary = legendary(s, t);
    // A permanent is in its own group, so the doomed are those not kept whose group has
    // another member (or another token in the same stack).
    let legends = legendary
        .iter()
        .fold(Bitboard::EMPTY, |all, &mine| all | mine);
    let mut doomed = (legends & !kept)
        .filter(|slot| s.each_token(legend_group(s, t, &legendary, slot)).count() >= 2);
    if s.has_stacks() {
        let mut kept_legends = legends & kept;
        while let Some(slot) = kept_legends.min(|slot| slot) {
            kept_legends.remove(slot);
            let mult = s.multiplicity(slot);
            if mult > 1 {
                let extra = s.split_token_stack(sink, slot, mult - 1)?;
                doomed.insert(extra);
            }
        }
    }
    s.settle_question();
    event::move_batch(
        s,
        t,
        sink,
        doomed,
        Zone::Graveyard,
        Reason::StateBased,
        Entry::default(),
    )
}
