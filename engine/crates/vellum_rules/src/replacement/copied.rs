//! How many more times replacement effects have a player copy a spell.
//!
//! Implements: none. Applies replacement effects to copying spells.

use vellum_card::{Ability, Replaced, Replacement, Rewrite};

use crate::continuous::layers;
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;

/// How many extra copies `player` makes of a spell they are about to copy one or more times
/// ([`Replacement::copies_spell_again`]): one for each such effect, and for each token of a stack,
/// since each applies once to the event ([CR 614.5]): "A replacement effect doesn’t invoke itself
/// repeatedly; it gets only one opportunity to affect an event". Every order has the same result, so
/// nobody is asked. One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn extra_spell_copies<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<u64, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::CopySpell) {
        return Ok(0);
    }
    extra_copies(game, player)
}

/// [`extra_spell_copies`] in a game with a card that says so.
#[cold]
#[inline(never)]
fn extra_copies<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<u64, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::CopySpell(players),
            rewrite: Rewrite::ExtraSpellCopy,
        } if is_for(&players, player, s.controller(slot)) => Some(s.multiplicity(slot)),
        _ => None,
    };
    let mut extra = 0_u64;
    for (_, _, ability, tokens) in
        super::replacements(s, game.table, ReplacementKind::CopySpell, pick)
    {
        extra = extra.checked_add(tokens).ok_or_else(Full::here)?;
        crate::coverage::hit(ability);
    }
    Ok(extra)
}
