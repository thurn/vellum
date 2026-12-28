//! The question that lets the affected player choose which effect on the damage applies next.
//!
//! Implements: none. Asks about the effects that its parent module gathers.

use super::super::{Candidate, Damage, Key, affected};
use super::shown_by_its_card;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;

use vellum_card::Prompt;
use vellum_card::prompt::Purpose;

/// The affected permanent identifies its own protection or shield counter. A spell
/// is shown by its public card when its target also identifies another choice.
pub(super) fn linked<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    found: &[Option<Candidate<L::Slot>>],
    first: Candidate<L::Slot>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let s = game.state();
    let mut choices = super::super::Candidates::<L>::default();
    for candidate in found.iter().flatten().copied() {
        if super::super::alike::repeats_an_earlier(s, p, &candidate) {
            continue;
        }
        let mut choice = shown_by_its_card(s, game.table(), p, candidate)?;
        if let Recipient::Permanent(object) = p.to
            && matches!(choice.key, Key::ShieldCounter | Key::Protection)
        {
            choice.shown = Some(object.slot);
        }
        choices.push(Some(choice))?;
    }
    for shield in s.shields_for(super::super::subject(p.to), p.source, p.combat) {
        let Some((_, Some(target))) = shield.shield.filter.dealing() else {
            continue;
        };
        if choices.iter().flatten().any(|choice| {
            choice.shown == Some(target.slot) && choice.key != Key::Shield(shield.timestamp)
        }) && let Some(card) = super::super::shields::dealing_card(s, &shield)
            && let Some(choice) = choices
                .as_mut_slice()
                .iter_mut()
                .flatten()
                .find(|c| c.key == Key::Shield(shield.timestamp))
        {
            choice.shown = Some(card);
        }
    }
    ask(game, p, choices.as_slice(), first)
}

/// The effect of `kinds` that the player affected by `p` chooses to apply next, by the object shown
/// for it, and `first` without asking where fewer than two objects can be shown.
pub(super) fn ask<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    kinds: &[Option<Candidate<L::Slot>>],
    first: Candidate<L::Slot>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for c in kinds.iter().flatten() {
        if let Some(slot) = c.shown
            && !options.as_slice().contains(&Opt::Object(slot))
        {
            options.push(Opt::Object(slot))?;
        }
    }
    if options.len() < 2 {
        return Ok(Some(first));
    }
    let d = Decision::options(
        affected(game.state(), p.to),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Replace),
    );
    let c = crate::replacement::answer(game.state, game.sink, &d)?;
    let chosen = match d.candidates.option(c) {
        Some(Opt::Object(slot)) => kinds.iter().flatten().find(|c| c.shown == Some(slot)),
        _ => None,
    };
    Ok(Some(chosen.copied().unwrap_or(first)))
}
