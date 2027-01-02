//! The question that lets the affected player choose which effect on the damage applies next.
//!
//! Implements: none. Asks about the effects that its parent module gathers.

use super::super::{Candidate, Damage, Key, affected, subject};
use super::shown_by_its_card;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;
use crate::state::{ShieldFilter, State};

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
    for shield in s.shields_for(subject(p.to), p.source, p.combat) {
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

/// The effect of `kinds` that the player affected by `p` chooses to apply next, by what [`shown_as`]
/// gives for it, and `first` without asking where fewer than two of them can be told apart.
pub(super) fn ask<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    kinds: &[Option<Candidate<L::Slot>>],
    first: Candidate<L::Slot>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    let shown = |s: &State<L>, c: &Candidate<L::Slot>| shown_as(s, p, kinds, c);
    for c in kinds.iter().flatten() {
        if let Some(option) = shown(game.state(), c)
            && !options.as_slice().contains(&option)
        {
            options.push(option)?;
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
    let option = d.candidates.option(c);
    let mut kinds_shown = kinds.iter().flatten();
    let chosen = kinds_shown.find(|c| option.is_some() && shown(game.state(), c) == option);
    Ok(Some(chosen.copied().unwrap_or(first)))
}

/// What a player choosing among `kinds` is shown for `c`: its object, [`Opt::Done`] for the
/// permanent's own shield counter or protection where the permanent also stands for an ability of
/// its own, or the player whom it has damage dealt to where that object is no longer in a public
/// zone or also stands for an effect that doesn't deal to that player. A copy of a spell or a
/// second activation of a permanent has no second card of its own, so its effect would share the
/// original's card (or have none once that card moves to a hidden zone) while dealing its prevented
/// damage to someone else.
fn shown_as<L: Layout>(
    s: &State<L>,
    p: &Damage<L>,
    kinds: &[Option<Candidate<L::Slot>>],
    c: &Candidate<L::Slot>,
) -> Option<Opt<L>> {
    let player = player_dealt_to(s, p, c);
    let Some(slot) = c.shown else {
        return player.map(Opt::Player);
    };
    let on_self = |key| matches!(key, Key::ShieldCounter | Key::Protection);
    if on_self(c.key)
        && (kinds.iter().flatten()).any(|other| other.shown == Some(slot) && !on_self(other.key))
    {
        return Some(Opt::Done);
    }
    let player = player.filter(|&player| {
        (kinds.iter().flatten())
            .any(|other| other.shown == Some(slot) && player_dealt_to(s, p, other) != Some(player))
    });
    Some(player.map_or(Opt::Object(slot), Opt::Player))
}

/// The player whom `c` has damage dealt to: a shield whose spell deals what it prevents
/// ([`ShieldFilter::DealsToPlayer`], [`ShieldFilter::SourceDealsToPlayer`]), or a redirection.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no other shield names the player its spell deals damage to"
)]
fn player_dealt_to<L: Layout>(s: &State<L>, p: &Damage<L>, c: &Candidate<L::Slot>) -> Option<Seat> {
    match c.key {
        Key::RedirectToPlayer(_, player) => Some(player),
        Key::Shield(timestamp) => {
            let mut shields = s.shields_for(subject(p.to), p.source, p.combat);
            let shield = shields.find(|shield| shield.timestamp == timestamp)?;
            match shield.shield.filter {
                ShieldFilter::DealsToPlayer(rider) => Some(rider.player),
                ShieldFilter::SourceDealsToPlayer(rider) => Some(rider.player),
                _ => None,
            }
        }
        Key::Protection | Key::ShieldCounter | Key::Redirect(..) | Key::Ability(..) => None,
    }
}
