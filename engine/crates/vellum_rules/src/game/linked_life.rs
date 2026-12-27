//! Linked-player and linked-life-loss instructions ([`Effect::LinkPlayer`],
//! [`Effect::ForLinkedPlayer`], [`Effect::NoteLifeLost`], [`Effect::GainLinkedLife`]).
//!
//! Implements: none. Carries out linked-ability life and player effects (see CR 607.2; see CR 608.2h).

use vellum_card::{Effect, Players};
use vellum_kernel::Number as _;

use crate::card::Stop;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};

/// Dispatches the linked-player and linked-life-loss instructions.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<Outcome<L>, Stop> {
    if let Effect::NoteLifeTotal(players) = *effect {
        Ok(super::life::note_instruction(run, players)?)
    } else if let Effect::LinkPlayer(players) = *effect {
        Ok(link_player(run, players)?)
    } else if let Effect::ForLinkedPlayer(inner) = *effect {
        for_linked_player(run, inner)
    } else if matches!(*effect, Effect::NoteLifeLost) {
        Ok(note_life_lost(run)?)
    } else if matches!(*effect, Effect::GainLinkedLife) {
        Ok(gain_linked_life(run)?)
    } else {
        unreachable!("only linked-player and linked-life-loss effects dispatch here")
    }
}

fn link_player<L: Layout>(run: &mut Run<'_, '_, L>, players: Players) -> Result<Outcome<L>, Full> {
    if let Some(source) = run.scene().subject.of.source
        && let Some(player) = run.one(players)
    {
        let game = run.game();
        game.state.note_linked_player(game.table, source, player)?;
    }
    Ok(run.outcome())
}

fn for_linked_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    inner: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let source = run.scene().subject.of.source;
    let info = run.scene().subject.info;
    let player = source.and_then(|source| {
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        let linked = if s.permanent(source).is_some() {
            s.linked_player(source.slot)
        } else {
            s.carried_linked_player(info)
        };
        linked.or_else(|| {
            s.stack().iter().find_map(|entry| match &entry.item {
                crate::state::StackItem::Triggered { of, .. }
                    if of.source == Some(source)
                        && crate::stack::trigger::ability(t, of).records_linked_player() =>
                {
                    entry
                        .targets
                        .as_slice()
                        .iter()
                        .find_map(|target| target.as_player())
                }
                crate::state::StackItem::Spell { .. }
                | crate::state::StackItem::Activated { .. }
                | crate::state::StackItem::Triggered { .. } => None,
            })
        })
    });
    let Some(player) = player else {
        return Ok(Outcome::NOTHING);
    };
    let outer = run.as_that_player(Some(player));
    let result = run.carry_out(inner);
    run.as_that_player(outer);
    result?;
    Ok(run.outcome())
}

fn note_life_lost<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    if let Some(source) = run.scene().subject.of.source {
        let lost = run.outcome().number;
        let lost_life: L::Life = lost.to_layout().ok_or(Full::here())?;
        let game = run.game();
        game.state.note_life(game.table, source, lost_life)?;
    }
    Ok(run.outcome())
}

fn gain_linked_life<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let source = run.scene().subject.of.source;
    let info = run.scene().subject.info;
    let amount = source.and_then(|source| {
        let s = &*run.game().state;
        if s.permanent(source).is_some() {
            s.noted_life(source.slot)
        } else {
            s.carried_life(info)
        }
    });
    let Some(amount) = amount.filter(|&a| a > L::Life::ZERO) else {
        return Ok(Outcome::NOTHING);
    };
    super::life::change(
        run,
        Players::You,
        |game, player| super::life::gain(game, player, amount),
        false,
    )
}
