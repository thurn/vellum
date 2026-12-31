//! Sources of damage that a static ability makes colorless
//! ([`vellum_card::Governed::DamageSourceIsColorless`]), as "Black and/or red permanents and spells
//! are colorless sources of damage." does (see CR 105.2). Only what asks the color of a source of
//! damage reads this: the object keeps its colors.
//!
//! Implements: none. The parent module applies the effects of damage that read a source's color.

use vellum_card::{ChosenKind, Filter, Governed, Words};

use super::modifiers::accepts_object;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, RuleKind, State, Zone};
use crate::table::GameTable;

/// Whether a card in the game makes some sources of damage colorless.
#[inline]
pub(crate) fn some_may_be(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::DamageSourceIsColorless).is_empty()
}

/// Whether `source` is a colorless source of damage because a static ability says so. One test in a
/// game with no such card.
#[inline]
pub(crate) fn is_colorless<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> bool {
    some_may_be(t) && made_colorless(s, t, source)
}

/// [`is_colorless`] in a game with such a card. A permanent or spell that has left is read as it last
/// was (see CR 608.2h), and a card in any other zone is neither.
#[cold]
#[inline(never)]
fn made_colorless<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> bool {
    let there = s.permanent(source).is_some()
        || s.is_current(source) && s.object(source.slot).zone() == Zone::Stack
        || (s.last_known(source)).is_some_and(|row| row.was_permanent() || row.was_spell());
    let kind = RuleKind::DamageSourceIsColorless;
    there
        && rule_change::makers(s, t, kind).any(|(slot, made, you)| {
            matches!(t.rule(made).what, Governed::DamageSourceIsColorless(sources)
                if accepts_object(s, t, sources, source, you, &s.words_of(slot), 0))
        })
}

/// [`accepts_object`] of a source that has no color, whatever colors the object has.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "only the filters that read a color answer differently"
)]
pub(super) fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: ObjectRef<L>,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let each = |&filter: &Filter| accepts(s, t, filter, source, you, words, x);
    match filter {
        Filter::All(filters) => filters.iter().all(each),
        Filter::AnyOf(filters) => filters.iter().any(each),
        Filter::Not(filter) => !each(filter),
        Filter::Colorless => true,
        Filter::ColorCount(n) => n == 0,
        Filter::ColorWords(_)
        | Filter::Colored
        | Filter::Multicolored
        | Filter::ColorNotedInDraft(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesColorWithThis
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesMostCommonColor
        | Filter::Chosen(ChosenKind::Color | ChosenKind::TwoColors) => false,
        _ => accepts_object(s, t, filter, source, you, words, x),
    }
}
