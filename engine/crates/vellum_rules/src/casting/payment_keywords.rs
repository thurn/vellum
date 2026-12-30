//! The keywords that let a spell's caster do something else than pay its mana: those its face
//! prints and those a rule change in force gives it, as "Spells you cast have delve." does
//! ([`vellum_card::Governed::GrantPayment`]).
//!
//! Implements: none. Finds the keywords that delve, convoke and assist's modules carry out.

use vellum_card::{Castings, Filter};
use vellum_kernel::rule_changes::RuleId;

use crate::card::{Face, Keywords, Words};
use crate::continuous::rule_change::{self, Spelled};
use crate::continuous::spell_cost::{cast_from_its_zone, is_the_first};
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
        face.keywords
            .union(granted(s, t, player, spell, face, false))
    }
}

/// [`of`], for a spell that has become cast, which is counted among those its caster cast this turn:
/// "the first historic spell you cast each turn" is the one with none before it.
pub(crate) fn of_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> Keywords {
    face.keywords
        .union(granted(s, t, player, spell, face, true))
}

#[cold]
#[inline(never)]
fn granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    is_cast: bool,
) -> Keywords {
    in_force(s, t, player)
        .iter()
        .fold(Keywords::NONE, |given, id| {
            // One that gives assist is of the same kind.
            let Some((spells, keyword)) = t.rule(id).what.given_payment() else {
                return given;
            };
            if gives(s, t, player, spell, face, is_cast, (id, spells)) {
                given.union(keyword)
            } else {
                given
            }
        })
}

/// Whether a rule change in force gives assist to the spell of `face` that `player` casts or may cast
/// ([`vellum_card::FirstKeyword::Assist`]), read as [`of`] reads the keywords.
#[inline]
pub(super) fn gives_assist<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
) -> bool {
    !t.rules_of(RuleKind::GrantPayment).is_empty()
        && in_force(s, t, player).iter().any(|id| {
            (t.rule(id).what.given_assist())
                .is_some_and(|spells| gives(s, t, player, spell, face, false, (id, spells)))
        })
}

/// The rule changes in force that give the spells of `player` a way to pay for them.
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Rules {
    s.rules_for(player)
        .common(t.rules_of(RuleKind::GrantPayment))
}

/// Whether the rule change `id`, about the spells that `spells` accepts, is about the spell of `face`
/// that `player` casts, which `is_cast` says has become cast.
fn gives<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    is_cast: bool,
    (id, spells): (RuleId, Filter),
) -> bool {
    let spelled = Spelled::of(s, t, player, spell, face, Castings::NONE);
    let accepts =
        |_, words: &Words| rule_change::accepts_through(spells, face, spelled.as_ref(), 0, words);
    rule_change::any_accepts(s, t, player, Rules::NONE.with(id), &accepts)
        && is_the_first(s, t, id, player, is_cast)
        && cast_from_its_zone(s, t, player, spell, spells)
}
