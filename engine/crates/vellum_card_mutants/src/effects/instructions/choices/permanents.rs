//! Neighbours of the choices among permanents: which are kept, sacrificed, paid for, attached to
//! or separated.

use vellum_card::{ChoiceEffect, Effect, Filter, Players, Zone, ZoneSet};

use super::super::super::super::leak_slice;
use super::super::super::super::operands::chooser;
use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::Kind;

/// Neighbours for the arms of [`ChoiceEffect`] that `super::neighbours` sends here.
#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the caller names every choice that comes here"
    )]
    match choice {
        ChoiceEffect::PhaseOutUnchosen { keep, except } => {
            for near in [keep.saturating_sub(1), keep.saturating_add(1)] {
                if near != keep {
                    let changed =
                        Effect::Choice(ChoiceEffect::PhaseOutUnchosen { keep: near, except });
                    add(Kind::Amount, format!("keep {near}"), changed);
                }
            }
        }
        ChoiceEffect::ChooseByTypeSacrificeRest {
            players,
            choose_from,
            among,
            types,
        } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::ChooseByTypeSacrificeRest {
                    players,
                    choose_from,
                    among,
                    types,
                };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        ChoiceEffect::ChooseParty(players) => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::ChooseParty(players);
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less } => {
            if let Some(less) = less.checked_sub(1) {
                let changed = ChoiceEffect::PayItsReducedManaCostOrSacrifice { of, less };
                add(
                    Kind::Amount,
                    format!("reduced by {less}"),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::DistinctByOpponentsAmong { among, filter } => {
            if *filter != Filter::Any {
                let changed = ChoiceEffect::DistinctByOpponentsAmong {
                    among,
                    filter: &Filter::Any,
                };
                add(
                    Kind::SearchFilter,
                    "any card".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::EachChoosesUnchosenOfOthers(filter) => {
            let build = |filter| Effect::Choice(ChoiceEffect::EachChoosesUnchosenOfOthers(filter));
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::PayItsManaCostOrSacrifice { players, among } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::PayItsManaCostOrSacrifice { players, among };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
            if let Filter::GreatestOfController(_, types) = among {
                let among = Filter::Types(types);
                let changed = ChoiceEffect::PayItsManaCostOrSacrifice { players, among };
                add(
                    Kind::EffectObjects,
                    "any of them".to_owned(),
                    Effect::Choice(changed),
                );
            }
        }
        ChoiceEffect::SacrificeInChosenOrder { players, filters } => {
            for (name, players) in chooser(players) {
                let changed = ChoiceEffect::SacrificeInChosenOrder { players, filters };
                add(Kind::EffectPlayers, name, Effect::Choice(changed));
            }
        }
        // By other players, and with each filter changed in turn.
        ChoiceEffect::SacrificeByFilters { players, filters } => {
            let build = |players, filters| {
                Effect::Choice(ChoiceEffect::SacrificeByFilters { players, filters })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, filters));
            for (i, &filter) in filters.iter().enumerate() {
                let with = |changed| {
                    let mut filters = filters.to_vec();
                    filters[i] = changed;
                    build(players, leak_slice(filters))
                };
                let valid = |changed: Filter| accepted(with(changed));
                for (name, changed) in filters_matching(filter, Scope::Battlefield, &valid) {
                    add(Kind::SearchFilter, name, with(changed));
                }
            }
        }
        ChoiceEffect::EachPlayerChoosesCreatureType { among } => {
            let build =
                |among| Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureType { among });
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among } => {
            let build = |among| {
                Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureTypeSparing { among })
            };
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        ChoiceEffect::ChooseOneForEachPlayer {
            players,
            among,
            prompt,
        } => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                    players,
                    among,
                    prompt,
                })
            };
            let (name, others) = if players == Players::EachPlayer {
                ("each opponent", Players::EachOpponent)
            } else {
                ("each player", Players::EachPlayer)
            };
            add(Kind::EffectPlayers, name.to_owned(), build(others, among));
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
        ChoiceEffect::AttachToEach {
            recipients,
            from,
            filter,
        } => {
            // "Your hand and/or graveyard": each zone left out.
            for zone in [Zone::Hand, Zone::Graveyard] {
                if from.contains(zone) && from != ZoneSet::of(zone) {
                    let changed = Effect::Choice(ChoiceEffect::AttachToEach {
                        recipients,
                        from: ZoneSet::of(zone),
                        filter,
                    });
                    add(Kind::EffectObjects, format!("from {zone:?} alone"), changed);
                }
            }
        }
        ChoiceEffect::SeparatePermanents {
            separator,
            whose,
            among,
            chooser,
            consequence,
        } => {
            let build = |separator, among, chooser| {
                Effect::Choice(ChoiceEffect::SeparatePermanents {
                    separator,
                    whose,
                    among,
                    chooser,
                    consequence,
                })
            };
            if separator != chooser {
                let swapped = build(chooser, among, separator);
                add(Kind::EffectPlayers, "roles swapped".to_owned(), swapped);
            }
            let valid = |filter: Filter| accepted(build(separator, filter, chooser));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(separator, changed, chooser));
            }
        }
        _ => {}
    }
}
