//! Late activation-cost contrasts appended at the end of `late_openings()` so existing
//! scenario numbering stays unchanged:
//! - Crew 1 / Saddle 1 zero-power contrasts (`TotalPower(1)` -> `TotalPower(0)`);
//! - sacrifice-cost one-short mana, zero-fodder (`count == 1`), targeted, and extended
//!   `Filter` contrasts (reusing `contrasts::admit_fodder` and `contrasts::sacrifice_token`);
//! - discard-cost exact and `count - 1` contrasts.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, CardDef, CostAction, CostPart, Filter, ManaCost, Measure, Types, Zone,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, Permanent};
use vellum_scenario_types::ME;

use super::super::Opening;
use super::super::opening::{lands_for_mana_spent, source_name};
use super::contrasts::{
    admit_fodder, clear_other_creatures, clear_p0_non_source, pays_with_itself, sacrifice_part,
    sacrifice_token,
};
use super::targeted::{one_short_lands, prepare_non_stack_targets};
use crate::derive::play::Stimulus;
use crate::derive::position::apart::opponents_artifact_apart;
use crate::derive::position::{Place, TURN, partners};
use crate::{CARDS, names, props};

pub(super) fn append_late_power_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(f) = place else {
            continue;
        };
        let face = def.face(f);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
            {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            if ability.cost().measure() != Some(Measure::TotalPower(1)) {
                continue;
            }
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            let mut short = Opening::new(
                def,
                place,
                format!("cannot pay ability {index} with power 0"),
            );
            let mut res = lands;
            res.push(Permanent::new(props::COLORLESS_CREATURE.card));
            clear_other_creatures(&mut short, def);
            short.fund(def, &res);
            short.stimuli = vec![
                Stimulus::Try(ME.can_activate(source_name(def, place), false)),
                Stimulus::Keep,
            ];
            openings.push(short);
        }
    }
}

pub(super) fn append_late_sacrifice_cost_openings(
    def: &'static CardDef,
    openings: &mut Vec<Opening>,
) {
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        let source = source_name(def, place);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let Some((chosen_filter, count, other)) = sacrifice_part(ability) else {
                continue;
            };
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            let fodders = sacrifice_fodders(def, chosen_filter);
            if fodders.is_empty() {
                continue;
            }
            emit_sacrifice_contrasts(
                def,
                place,
                source,
                source,
                index,
                ability,
                fixed,
                &lands,
                count,
                pays_with_itself(def, place, chosen_filter, other),
                &fodders,
                openings,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_sacrifice_contrasts(
    def: &'static CardDef,
    place: Place,
    face_name: &'static str,
    source: &'static str,
    index: u8,
    ability: &Ability,
    fixed: ManaCost,
    lands: &[Permanent],
    count: u8,
    own: u8,
    fodders: &[(Permanent, Option<&'static str>)],
    openings: &mut Vec<Opening>,
) {
    let (fodder, admit_card) = fodders[0];

    let mut exact = Opening::new(
        def,
        place,
        format!("sacrifice exact targeted fodder for ability {index}"),
    );
    clear_p0_non_source(&mut exact, def);
    let mut res = lands.to_vec();
    for _ in 0..count {
        res.push(fodder);
    }
    exact.fund(def, &res);
    prepare_non_stack_targets(&mut exact, def, place, ability);
    if let Some(card) = admit_card {
        admit_fodder(&mut exact, def, fodder, card);
    }
    exact.start = opponents_artifact_apart(def, ability, &exact.start);
    exact
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, source, index)));
    openings.push(exact);

    if fixed.generic > 0
        && let Some(short_lands) = one_short_lands(fixed)
    {
        let mut short_mana = Opening::new(
            def,
            place,
            format!("one mana short with exact fodder for ability {index}"),
        );
        short_mana.start = short_mana.start.at(TURN, P0, TurnStep::PrecombatMain);
        clear_p0_non_source(&mut short_mana, def);
        let mut res = short_lands;
        for _ in 0..count {
            res.push(fodder);
        }
        short_mana.fund(def, &res);
        prepare_non_stack_targets(&mut short_mana, def, place, ability);
        if let Some(card) = admit_card {
            admit_fodder(&mut short_mana, def, fodder, card);
        }
        short_mana.stimuli = vec![
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(short_mana);
    }

    if count > own {
        let fodders = count - own - 1;
        let mut short = Opening::new(
            def,
            place,
            format!("cannot sacrifice {fodders} fodder for ability {index}"),
        );
        short.start = short.start.at(TURN, P0, TurnStep::PrecombatMain);
        clear_p0_non_source(&mut short, def);
        let mut res = lands.to_vec();
        for _ in 0..fodders {
            res.push(fodder);
        }
        short.fund(def, &res);
        prepare_non_stack_targets(&mut short, def, place, ability);
        // With no fodder left the scenario names only a token's maker, which waits in the
        // library, so another card that would be the fodder is no interaction of it.
        if let Some(card) = admit_card
            && (fodders > 0 || fodder.token)
        {
            admit_fodder(&mut short, def, fodder, card);
        }
        short.stimuli = vec![
            Stimulus::Try(ME.can_activate(face_name, false)),
            Stimulus::Keep,
        ];
        openings.push(short);
    }

    for (branch_ix, &(alt_fodder, alt_admit)) in fodders.iter().enumerate().skip(1) {
        let mut alt = Opening::new(
            def,
            place,
            format!("sacrifice alternative fodder {branch_ix} for ability {index}"),
        );
        clear_p0_non_source(&mut alt, def);
        let mut res = lands.to_vec();
        for _ in 0..count {
            res.push(alt_fodder);
        }
        alt.fund(def, &res);
        prepare_non_stack_targets(&mut alt, def, place, ability);
        if let Some(card) = alt_admit {
            admit_fodder(&mut alt, def, alt_fodder, card);
        }
        alt.stimuli
            .push(Stimulus::Try(Action::activate(P0, source, index)));
        openings.push(alt);
    }
}

pub(super) fn append_discard_cost_openings(def: &'static CardDef, openings: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let (face, zone) = match place {
            Place::Hand => (def.front(), Zone::Hand),
            Place::Graveyard => (def.front(), Zone::Graveyard),
            Place::Exile => (def.front(), Zone::Exile),
            Place::Battlefield(f) => (def.face(f), Zone::Battlefield),
            Place::Mana(..) => continue,
        };
        let source = source_name(def, place);
        for (index, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !ability.zones().contains(zone) {
                continue;
            }
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            let Some((chosen_filter, count)) = ability.cost().parts().iter().find_map(|part| {
                if let CostPart::Chosen(CostAction::Discard, chosen) = *part {
                    let n = match chosen.measure {
                        Measure::Count(n) if n > 0 => n,
                        _ => 1,
                    };
                    Some((chosen.filter, n))
                } else {
                    None
                }
            }) else {
                continue;
            };
            let fixed = ManaCost {
                x: 0,
                ..ability.cost().mana
            };
            let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
                continue;
            };
            // "A historic card" is paid once with a card of each of its parts.
            let mut fodder: Vec<_> = partners::historic_cards(def, chosen_filter)
                .into_iter()
                .map(|card| (card, Some(card)))
                .collect();
            if fodder.is_empty() {
                fodder.extend(discard_fodder(def, chosen_filter));
            }
            let Some(&(card, admit)) = fodder.first() else {
                continue;
            };

            for (card, admit) in fodder {
                let mut exact = Opening::new(
                    def,
                    place,
                    format!("discard exact card for ability {index}"),
                );
                exact.fund(def, &lands);
                prepare_non_stack_targets(&mut exact, def, place, ability);
                let mut hand = Vec::new();
                if place == Place::Hand {
                    hand.push(def.name);
                }
                hand.extend(std::iter::repeat_n(card, usize::from(count)));
                exact.start.setup.players[P0.index()].hand = Vec::leak(hand);
                if let Some(admit_card) = admit {
                    exact.admit(def, admit_card);
                }
                exact
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, index)));
                openings.push(exact);
            }

            let mut short = Opening::new(
                def,
                place,
                format!("cannot discard {} card for ability {index}", count - 1),
            );
            short.start = short.start.at(TURN, P0, TurnStep::PrecombatMain);
            short.fund(def, &lands);
            prepare_non_stack_targets(&mut short, def, place, ability);
            let mut hand = Vec::new();
            if place == Place::Hand {
                hand.push(def.name);
            }
            hand.extend(std::iter::repeat_n(card, usize::from(count - 1)));
            short.start.setup.players[P0.index()].hand = Vec::leak(hand);
            if let Some(admit_card) = admit {
                short.admit(def, admit_card);
            }
            short.stimuli = vec![
                Stimulus::Try(ME.can_activate(source_name(def, place), false)),
                Stimulus::Keep,
            ];
            openings.push(short);
        }
    }
}

fn discard_fodder(def: &CardDef, filter: Filter) -> Option<(&'static str, Option<&'static str>)> {
    match filter {
        Filter::Any => Some((props::VANILLA.card, None)),
        Filter::Types(types) if types == Types::LAND => Some((names::PLAINS, None)),
        Filter::Types(types) if types == Types::CREATURE => Some((props::VANILLA.card, None)),
        Filter::Types(types) if types == Types::ARTIFACT => Some((props::ARTIFACT.card, None)),
        Filter::Types(types) if types == Types::INSTANT => Some((props::INSTANT.card, None)),
        Filter::Types(types) if types == Types::SORCERY => Some((props::SORCERY.card, None)),
        Filter::Types(types) if types == Types::ENCHANTMENT => CARDS
            .cards()
            .iter()
            .copied()
            .find(|c| c.name != def.name && c.front().types == Types::ENCHANTMENT)
            .map(|c| (c.name, Some(c.name))),
        Filter::All(parts) => parts
            .iter()
            .copied()
            .filter(|p| !matches!(p, Filter::Not(_) | Filter::Whose(_)))
            .find_map(|p| discard_fodder(def, p))
            .or(Some((props::VANILLA.card, None))),
        _ => None,
    }
}

fn sacrifice_fodders(def: &CardDef, filter: Filter) -> Vec<(Permanent, Option<&'static str>)> {
    match filter {
        Filter::AnyOf(parts) => parts
            .iter()
            .filter_map(|&part| sacrifice_fodder(def, part))
            .collect(),
        Filter::All(parts) => {
            let inner: Vec<Filter> = parts
                .iter()
                .copied()
                .filter(|p| !matches!(p, Filter::Not(_) | Filter::Whose(_)))
                .collect();
            match inner.as_slice() {
                [] => vec![(Permanent::new(props::VANILLA.card), None)],
                [only] => sacrifice_fodders(def, *only),
                many => many
                    .iter()
                    .find_map(|&p| sacrifice_fodder(def, p))
                    .into_iter()
                    .collect(),
            }
        }
        other => sacrifice_fodder(def, other).into_iter().collect(),
    }
}

fn sacrifice_fodder(def: &CardDef, filter: Filter) -> Option<(Permanent, Option<&'static str>)> {
    match filter {
        Filter::Token => sacrifice_token(def, |t| {
            t.front()
                .abilities
                .iter()
                .all(|a| a.kind() != AbilityKind::Mana)
        }),
        Filter::SubtypeWord(word) => {
            let subtype = word.read(&Words::NONE);
            if let Some(card) = CARDS.cards().iter().copied().find(|c| {
                c.name != def.name
                    && c.front().subtypes.read(&Words::NONE).contains(subtype)
                    && c.front()
                        .abilities
                        .iter()
                        .all(|a| a.kind() != AbilityKind::Mana)
            }) {
                return Some((Permanent::new(card.name), Some(card.name)));
            }
            sacrifice_token(def, |t| {
                t.front().subtypes.read(&Words::NONE).contains(subtype)
            })
        }
        Filter::Types(types) if types == Types::ARTIFACT => {
            Some((Permanent::new(props::ARTIFACT.card), None))
        }
        Filter::Types(types) if types == Types::CREATURE => {
            Some((Permanent::new(props::VANILLA.card), None))
        }
        Filter::Types(types) if types == Types::ENCHANTMENT => CARDS
            .cards()
            .iter()
            .copied()
            .find(|c| {
                c.name != def.name
                    && c.front().types == Types::ENCHANTMENT
                    && c.front()
                        .abilities
                        .iter()
                        .all(|a| a.kind() != AbilityKind::Mana)
            })
            .map(|c| (Permanent::new(c.name), Some(c.name))),
        Filter::Types(types) if types == Types::LAND => {
            Some((Permanent::new(names::PLAINS).tapped(), None))
        }
        Filter::Types(types) if types == Types::PLANESWALKER => {
            Some((Permanent::new(props::PLANESWALKER.card), None))
        }
        Filter::AnyOf(parts) => parts.iter().find_map(|&p| sacrifice_fodder(def, p)),
        _ => None,
    }
}
