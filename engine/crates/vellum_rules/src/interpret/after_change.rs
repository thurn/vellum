//! Carries out what a triggered mana ability does after it adds its mana.
//!
//! Implements: none. `mana::changes` declares the rules of triggered mana abilities.

use vellum_card::Words;

use super::{Run, resolve_mana};
use crate::card::Ability;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

/// Carries out [`Ability::after_added_mana`] of `ability`, which `trigger` says what triggered it, as
/// a mana ability resolves: with no stack entry (see CR 605.4a).
#[cold]
#[inline(never)]
pub(crate) fn after_added_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    trigger: PendingTrigger<L>,
    ability: &'static Ability,
    words: Words,
) -> Result<(), Full> {
    let Some(effect) = ability.after_added_mana() else {
        return Ok(());
    };
    let words = Some(words);
    resolve_mana(
        s,
        t,
        sink,
        trigger,
        ability,
        words,
        None,
        |game, resolution| Run::new(game, resolution).carry_out(effect),
    )
}
