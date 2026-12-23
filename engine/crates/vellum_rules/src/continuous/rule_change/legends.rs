//! The permanents that the legend rule doesn't apply to, as "The 'legend rule' doesn't apply to
//! Spiders you control." says.
//!
//! Implements: none. The state-based actions module declares the legend rule (CR 704.5j).

use vellum_card::{Governed, Objects};

use super::{maker_of, object_rules, own_condition_holds};
use crate::bitboard::Bitboard;
use crate::filter::Evaluate;
use crate::layout::{Layout, Table as _};
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Takes out of `legendary`, the legendary permanents each player controls, those that the
/// static ability of some permanent says the legend rule doesn't apply to (see CR 704.5j).
/// Such a permanent is neither put away nor counted among the others with its name. One test
/// while no card of the game says it.
#[inline]
pub(crate) fn exempt_legends<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    legendary: &mut L::PerPlayer<Bitboard<L::Slot>>,
) {
    let of_kind = t.rules_of(RuleKind::NoLegendRule);
    if !of_kind.is_empty() {
        exempt_by_makers(s, t, legendary, of_kind);
    }
}

/// [`exempt_legends`] in a game whose cards can say it: the filter is read for the controller
/// of the permanent with the ability, through the words of its text.
#[cold]
#[inline(never)]
fn exempt_by_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    legendary: &mut L::PerPlayer<Bitboard<L::Slot>>,
    of_kind: Rules,
) {
    let lost = s.any_abilities_lost();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(of_kind).iter() {
            let Governed::LegendRule(Objects::All { filter, .. }) = t.rule(id).what else {
                unreachable!("a rule change of the kind that exempts permanents a filter accepts");
            };
            if (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            let words = s.words_of(maker);
            for mine in legendary.as_mut_slice() {
                *mine = mine.filter(|slot| !filter.matches(s, t, slot, d.controller, &words));
            }
        }
    }
}
