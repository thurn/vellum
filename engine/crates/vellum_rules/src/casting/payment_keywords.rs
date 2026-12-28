//! The keywords that let a spell's caster do something else than pay its mana: those its face
//! prints and those a rule change in force gives it, as "Spells you cast have delve." does
//! ([`Governed::GrantPayment`]).
//!
//! Implements: none. Finds the keywords that `casting::delve` and `casting::convoke` carry out.

use vellum_card::{Castings, Governed};

use crate::card::{Face, Keywords, Words};
use crate::continuous::rule_change::{self, Spelled};
use crate::continuous::spell_cost::cast_from_its_zone;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// The keywords of a spell of `face` that `player` casts, delve, convoke and improvise among them
/// whether the face prints them or a rule change in force gives them to the spell. Each works
/// while the spell is on the stack, as its total cost is paid, so the rules in force then are
/// read, and where the card in `spell` is cast from, which a rule may ask ("noncreature spells
/// you cast from exile have convoke"): the card is still there before it is cast, and the spell
/// remembers it. An effect that gives or takes other abilities reaches no spell this engine plays. Only a
/// table with such a rule reads more than the face.
#[inline]
pub(crate) fn of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> Keywords {
    if t.rules_of(RuleKind::GrantPayment).is_empty() {
        face.keywords
    } else {
        face.keywords.union(granted(s, t, player, spell, face))
    }
}

#[cold]
#[inline(never)]
fn granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> Keywords {
    let spelled = Spelled::of(s, t, player, spell, face, Castings::NONE);
    (s.rules_for(player)
        .common(t.rules_of(RuleKind::GrantPayment)))
    .iter()
    .fold(Keywords::NONE, |given, id| {
        let Governed::GrantPayment { spells, keyword } = t.rule(id).what else {
            unreachable!("a rule of kind GrantPayment");
        };
        let gives = |_, words: &Words| {
            rule_change::accepts_through(spells, face, spelled.as_ref(), 0, words)
        };
        let accepted = rule_change::any_accepts(s, t, player, Rules::NONE.with(id), &gives);
        if accepted && cast_from_its_zone(s, t, player, spell, spells) {
            given.union(keyword)
        } else {
            given
        }
    })
}
