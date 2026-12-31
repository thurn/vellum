//! "At the beginning of the upkeep of enchanted creature's controller, ... that creature": "that
//! creature" is the one enchanted as the ability triggered (CR 608.2k), which
//! `Trigger::step_of_the_host` keeps and the effect names `Objects::TriggeredOn`.
//! `Objects::AttachedTo` is whatever the Aura is on as the ability resolves.

use vellum_card::{Ability, Objects, Players, TriggerEvent, Zone};
use vellum_card_store::STORE;
use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to};
use vellum_scenario::run;

/// Whether `ability` triggers on a step of the enchanted permanent's controller and reads what the
/// Aura is attached to as it resolves. Its debug form is searched, so that no place an effect,
/// cost or condition can name objects is missed.
fn reads_the_host_late(ability: &Ability) -> bool {
    let of_host = ability.trigger().is_some_and(|trigger| {
        matches!(trigger.event, TriggerEvent::Step(_))
            && matches!(trigger.whose, Players::ControllerOf(Objects::AttachedTo))
    });
    of_host && {
        let effects: Vec<_> = ability.data_effects().collect();
        let read = format!("{effects:?} {:?} {:?}", ability.cost(), ability.condition());
        read.contains("AttachedTo")
    }
}

/// Whether a step ability of the host's controller in `text` says "that creature" or the like.
fn says_that_one(text: &str) -> bool {
    text.lines().any(|line| {
        line.starts_with("At the beginning of")
            && line.contains("of enchanted")
            && ["that creature", "that artifact", "that land"]
                .iter()
                .any(|that| line.contains(that))
    })
}

#[test]
fn that_permanent_is_the_one_enchanted_as_the_step_began() {
    let mut wrong = Vec::new();
    for &card in CARDS.cards() {
        let mut abilities = card.faces.iter().flat_map(|face| face.abilities);
        if !abilities.any(reads_the_host_late) {
            continue;
        }
        let record = STORE
            .card(card.name)
            .expect("an implemented card is in the store");
        if (record.faces.iter()).any(|face| face.oracle_text.as_deref().is_some_and(says_that_one))
        {
            wrong.push(card.name);
        }
    }
    assert!(
        wrong.is_empty(),
        "trigger these with `Trigger::step_of_the_host` and name the permanent \
         `Objects::TriggeredOn`: {wrong:?}"
    );
}

/// "That creature's power" is the power it last had, once it has left (CR 608.2h).
///
/// `XMage` does nothing once the Aura has left and Forge counts a dead creature's power as 0, so
/// this is a native test rather than an oracle-checked library scenario.
#[test]
fn unnatural_hunger_deals_the_last_power_of_a_creature_destroyed_in_response() {
    const SCENARIO: Scenario =
        Scenario::new("Unnatural Hunger deals the last power of a creature destroyed in response")
            .interaction(&[names::DOOM_BLADE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::SWAMP; 7])
            .hand(P0, &[names::UNNATURAL_HUNGER, names::DOOM_BLADE])
            .library(P0, &[names::SWAMP; 3])
            .battlefield(P1, &[names::GRIZZLY_BEARS])
            .library(P1, &[names::SWAMP; 3])
            .actions(&[
                ME.casts(names::UNNATURAL_HUNGER),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.casts(names::DOOM_BLADE),
                Resolve,
                THEM.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
                THEM.life(18),
            ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
