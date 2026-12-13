//! Generated openings whose initial position differs from a normal battlefield.
//! Append these after the ordinary openings so earlier scenario numbers stay stable.

use vellum_card::{CardDef, CounterKind, FaceIx, Filter, Objects, Subject, TriggerEvent, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use super::opening::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::{Generator, PREFIX};
use crate::{names, props::Prop};

pub(in crate::derive) fn add(generator: &mut Generator<'_>) {
    let def = generator.def;
    let abilities = def.front().abilities;
    let turns_up = |this: bool| {
        abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                t.event == TriggerEvent::TurnedFaceUp && matches!(t.subject, Subject::This) == this
            })
        })
    };
    let self_trigger = turns_up(true);
    if self_trigger {
        generator.play_recipe(&turn_up(def, true));
    }
    // Turn another permanent face up even when the source should trigger
    // only for itself. This distinguishes a broader trigger subject.
    if self_trigger || turns_up(false) {
        generator.play_recipe(&turn_up(def, false));
    }
    for layer in abilities.iter().filter_map(vellum_card::Ability::layer) {
        if let Some(threshold) = layer.station_threshold() {
            let source = Permanent::new(def.name).counters(CounterKind::Charge, threshold);
            let opening = Opening {
                label: format!("reach the station threshold of {threshold}"),
                start: Scenario::new("")
                    .permanents(P0, Vec::leak(vec![source]))
                    .hand(P0, &[names::PLAINS]),
                place: Place::Battlefield(FaceIx::FRONT),
                stimuli: vec![Stimulus::Try(ME.plays(names::PLAINS))],
            };
            generator.play_recipe(&opening);
        }
        if let Objects::All { filter, .. } = layer.affected
            && needs_commander(filter)
        {
            commander(generator);
        }
    }
}

fn needs_commander(filter: Filter) -> bool {
    match filter {
        Filter::Commander => true,
        Filter::All(items) => items.iter().copied().any(needs_commander),
        _ => false,
    }
}

/// Commander games with three seats use Large. The live two-player generator
/// cannot start them. Casting the commander here takes no decisions of its own.
fn commander(generator: &mut Generator<'_>) {
    let cases = &mut generator.generated.scenarios;
    let name = format!(
        "{PREFIX} {}: cast a commander beside the source",
        cases.len() + 1
    );
    cases.push(
        Scenario::new(name.leak())
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[Prop::Vanilla])
            .command_zone(P1, &[Prop::Flier])
            .command_zone(P2, &[Prop::GreenCreature])
            .battlefield(
                P0,
                Vec::leak(vec![generator.def.name, names::ISLAND, names::ISLAND]),
            )
            .library(P0, &[names::ISLAND; 2])
            .library(P1, &[names::PLAINS; 2])
            .library(P2, &[names::FOREST; 2])
            .actions(const { &[ME.casts(Prop::Vanilla), Resolve] }),
    );
}

/// Turn up the source or a manifested creature while a sorcery targets
/// a creature with four power. Both the spell and its target are then
/// available to triggers that need them. Leave the rest to the normal walk.
fn turn_up(def: &'static CardDef, this: bool) -> Opening {
    let (card, permanents, label) = if this {
        (
            def.name,
            vec![Permanent::new(def.name).face_down()],
            "turn the source face up",
        )
    } else {
        (
            Prop::GreenCreature,
            vec![
                Permanent::new(def.name),
                Permanent::new(Prop::GreenCreature).manifested(),
            ],
            "turn another creature face up",
        )
    };
    let start = Scenario::new("")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, Vec::leak(permanents))
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
            ],
        )
        .permanents(
            P1,
            const { &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2)] },
        )
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[Prop::Sorcery]);
    Opening {
        label: label.to_owned(),
        start,
        place: Place::Battlefield(FaceIx::FRONT),
        stimuli: vec![
            Stimulus::Keep,
            Stimulus::Act(THEM.casts(Prop::Sorcery)),
            Stimulus::Aim(THEM.targets(Prop::Vanilla)),
            Stimulus::Respond(Action::TurnFaceUp { player: P0, card }),
            // Drive automatic triggers to completion even if the turn-up
            // action and its target require no further choices.
            Stimulus::PassUntil(2, TurnStep::BeginningOfCombat),
        ],
    }
}
