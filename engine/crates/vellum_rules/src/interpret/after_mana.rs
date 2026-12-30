//! Carries out what a mana ability does after it adds its mana, one activated or one triggered by a
//! tap for mana.
//!
//! Implements: none. `mana::changes` declares the rules of triggered mana abilities.

use vellum_card::{Behavior, Effect, ManaGain, ManaSet, Players, Words};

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

/// The mana of an ability that adds some for its controller and does nothing more, or that a player
/// may pay to stop ([`Ability::mana_unless`]) once nobody has ([`mana_is_stopped`]).
#[inline]
pub(super) fn chosen_mana(ability: &Ability) -> Option<ManaSet> {
    if let Behavior::Data(&Effect::Mana(ManaGain::Choice {
        player: Players::You,
        mana,
    })) = ability.body()
    {
        return Some(mana);
    }
    ability.mana_unless().map(|(mana, ..)| mana)
}

/// Adds `mana`, of the kind `color` that its activator chose, for the mana ability of `activation`.
#[inline]
pub(super) fn add_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: &PendingTrigger<L>,
    mana: ManaSet,
    color: ManaColor,
) -> Result<(), Full> {
    debug_assert!(mana.includes(color));
    let (player, source) = (activation.of.controller.seat(), activation.of.source);
    let amount = L::Mana::from(mana.amount);
    let added = s.add_mana(player, source, color, amount)?;
    sink.note_from(source, added);
    crate::mana::mark(s, t, player, source, color, amount)?;
    layers::refresh(s, t, sink)
}

/// Asks each player who may stop the mana of `ability` whether they pay to
/// ([`Ability::mana_unless`]), once its cost is paid, and returns whether one did. It uses no stack
/// (see CR 605.3b).
#[cold]
#[inline(never)]
pub(crate) fn mana_is_stopped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    words: Option<Words>,
) -> Result<bool, Full> {
    let mut stopped = false;
    resolve_mana(
        s,
        t,
        sink,
        activation,
        ability,
        words,
        None,
        |game, resolution| {
            let mut run = Run::new(game, resolution);
            stopped = crate::casting::payment::any_pays(&mut run, ability)?;
            Ok(())
        },
    )?;
    Ok(stopped)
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
    crate::mana::note_counted(s, t, &activation, ability)?;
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
