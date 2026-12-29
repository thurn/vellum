//! Carries out what a mana ability does after it adds its mana, one activated or one triggered by a
//! tap for mana.
//!
//! Implements: none. `mana::changes` declares the rules of triggered mana abilities.

use vellum_card::Words;

use super::{Run, resolve_mana};
use crate::card::{Ability, ManaColor};
use crate::continuous::layers;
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

/// Resolves the full effect body of a mana ability without using the stack (see CR 605.3b).
#[cold]
#[inline(never)]
pub(crate) fn run_effect_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    words: Words,
    effect: &'static vellum_card::Effect,
) -> Result<(), Full> {
    resolve_mana(
        s,
        t,
        sink,
        activation,
        ability,
        Some(words),
        None,
        |game, resolution| Run::new(game, resolution).carry_out(effect),
    )
}

/// Resolves the remaining instructions after the caller adds the ability's mana, which was of the
/// kind `made`, or of several kinds for `None`: "This creature becomes that color" reads it.
#[cold]
#[inline(never)]
pub(crate) fn after_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    made: Option<ManaColor>,
    words: Option<Words>,
) -> Result<(), Full> {
    if ability.after_mana().is_empty() {
        return layers::refresh(s, t, sink);
    }
    resolve_mana(
        s,
        t,
        sink,
        activation,
        ability,
        words,
        made,
        |game, resolution| {
            let mut run = Run::new(game, resolution);
            ability
                .after_mana()
                .iter()
                .try_for_each(|effect| run.carry_out(effect))
        },
    )
}
