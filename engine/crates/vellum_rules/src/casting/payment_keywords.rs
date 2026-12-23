//! The keywords that let a spell's caster do something else than pay its mana: those its face
//! prints and those a rule change in force gives it, as "Spells you cast have delve." does
//! ([`Governed::GrantPayment`]).
//!
//! Implements: none. The keywords are `casting::delve`'s and `casting::convoke`'s (see CR 702.66a,
//! see CR 702.51a and see CR 702.126a).

use vellum_card::Governed;

use crate::card::{Face, Keywords};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// The keywords of a spell of `face` that `player` casts, delve, convoke and improvise among them
/// whether the face prints them or a rule change in force gives them to the spell. Each works
/// while the spell is on the stack, as its total cost is paid, so the rules in force then are
/// read. An effect that gives or takes other abilities reaches no spell this engine plays. Only a
/// table with such a rule reads more than the face.
#[inline]
pub(crate) fn of<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> Keywords {
    if t.rules_of(RuleKind::GrantPayment).is_empty() {
        face.keywords
    } else {
        face.keywords.union(granted(s, t, player, face))
    }
}

#[cold]
#[inline(never)]
fn granted<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> Keywords {
    (s.rules_for(player).common(t.rules_of(RuleKind::GrantPayment)))
        .iter()
        .fold(Keywords::NONE, |given, id| {
            let Governed::GrantPayment { spells, keyword } = t.rule(id).what else {
                unreachable!("a rule of kind GrantPayment");
            };
            if rule_change::accepts(spells, face, 0) {
                given.union(keyword)
            } else {
                given
            }
        })
}
