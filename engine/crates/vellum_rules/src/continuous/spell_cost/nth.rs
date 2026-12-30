//! Rule changes about only the nth matching spell a player casts each turn: which spell is the
//! nth, and the count of those cast.
//!
//! Implements: none. Reads and updates the count of matching spells cast each turn.

use vellum_card::{Castings, Face, Governed};
use vellum_kernel::layout::{Layout, UnsignedNumber as _};
use vellum_kernel::rule_changes::{RuleId, Rules};

use super::super::rule_change::{Spelled, accepts_through, any_accepts};
use super::cast_from_its_zone;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::state::State;
use crate::table::GameTable;

/// Whether the next spell `player` casts that the filter of `id` accepts is the one it is about:
/// always, but for a change to only the nth such spell each turn ("the first non-Lemur creature
/// spell with flying you cast during each of your turns", "the first spell each player casts
/// during each of their turns may be cast without paying its mana cost"). The spell whose cost is being
/// determined has yet to become cast, so it is not among those counted (see [CR 601.2i]):
/// "Once the steps described in 601.2a-h are completed ... the spell becomes cast."
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[inline]
pub(crate) fn would_be_the_nth<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    id: RuleId,
    player: Seat,
) -> bool {
    let (Governed::SpellCosts { nth: Some(nth), .. }
    | Governed::AlternativeCost { nth: Some(nth), .. }) = t.rule(id).what
    else {
        return true;
    };
    s.matching_cast(t, id, player).to_u64() + 1 == u64::from(nth)
}

/// Whether a spell of `player` that the filter of `id` accepts is the one it is about: always, but
/// for a rule that gives something to only the first such spell each turn
/// ([`Governed::first_cast_of`]). `is_cast` says whether the spell has become cast, and so is among
/// those counted, or is still being cast or only offered.
#[inline]
pub(crate) fn is_the_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    id: RuleId,
    player: Seat,
    is_cast: bool,
) -> bool {
    t.rule(id).what.first_cast_of().is_none()
        || s.matching_cast(t, id, player).to_u64() == u64::from(is_cast)
}

/// Counts `spell`, with `face`, that `player` just cast with the options `costs` and `x` for each rule change that is about
/// the nth such spell of a turn ([`would_be_the_nth`], [`is_the_first`]), whether or not a permanent that says it
/// is on the battlefield yet: "the first ... spell you cast during each of your turns" is the
/// first of the turn, not the first since the permanent arrived. The count is of the rule change, so
/// a spell counts if it is one by the words of any permanent that says it now. Out of line: only a game with
/// such a card comes here.
#[cold]
#[inline(never)]
pub(crate) fn count_matching_casts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
) -> Result<(), Full> {
    let spelled = Spelled::of(s, t, player, spell, face, costs);
    for id in t.rules_counting_spells().iter() {
        let (Governed::SpellCosts { spells, .. }
        | Governed::AlternativeCost { spells, .. }
        | Governed::GrantFirstCastAbility { spells, .. }
        | Governed::GrantFirstCastKeyword { spells, .. }) = t.rule(id).what
        else {
            unreachable!("a rule change about the nth matching spell");
        };
        if any_accepts(s, t, player, Rules::NONE.with(id), &|_, words| {
            accepts_through(spells, face, spelled.as_ref(), x, words)
        }) && cast_from_its_zone(s, t, player, spell, spells)
        {
            s.count_matching(t, id, player)?;
        }
    }
    Ok(())
}
