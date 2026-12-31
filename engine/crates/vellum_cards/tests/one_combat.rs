//! Rules of abilities about one combat that neither oracle follows, so they are tested here rather
//! than as oracle-checked scenarios.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::DecisionKind;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to, stack};
use vellum_scenario::{Pick, run};

const SAMBAR: &str = names::WETLAND_SAMBAR;
const STUPOR: &str = names::SINK_INTO_STUPOR;
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const STRANGLER: &str = names::ALLEY_STRANGLER;

fn play(scenario: &Scenario) {
    if let Err(failure) = run(&CARDS, scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

/// The creature that attacked is back in its owner's hand as the ability of Delif's Cone resolves.
/// Its power is what it last was (see CR 608.2h): "if it's no longer in that zone ... the effect
/// uses the object's last known information."
///
/// `XMage` looks for the creature on the battlefield alone, and in Forge too the player gains no life.
#[test]
fn a_watched_creature_that_left_gives_life_for_its_last_power() {
    const SCENARIO: Scenario =
        Scenario::new("Delif's Cone counts the power of a creature that has left")
            .interaction(&[names::DELIFS_CONE, SAMBAR, STUPOR])
            .battlefield(P0, &[names::DELIFS_CONE, SAMBAR])
            .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .hand(P1, &[STUPOR])
            .actions(&[
                ME.activates(names::DELIFS_CONE, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(SAMBAR),
                THEM.passes(),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                ME.passes(),
                THEM.casts(STUPOR),
                Resolve,
                ME.controls(SAMBAR, 0),
                Resolve,
                ME.yes(),
                ME.life(22),
            ]);
    play(&SCENARIO);
}

/// A 3/3 blocks a 1/1, and two creatures block one with menace. General Jarkeld moves none of them,
/// because the 3/3 alone could not block the creature with menace (see CR 702.111b): "A creature
/// with menace can't be blocked except by two or more creatures."
///
/// Forge asks of each blocker by itself whether it could block, and `XMage` asks nothing.
#[test]
fn an_exchange_of_blockers_counts_them_against_menace() {
    const SCENARIO: Scenario =
        Scenario::new("one blocker for an attacker with menace stops the exchange of blockers")
            .interaction(&[
                names::GENERAL_JARKELD,
                names::WATCHWOLF,
                names::ORNITHOPTER,
                MERFOLK,
                STRANGLER,
            ])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::GENERAL_JARKELD,
                    names::WATCHWOLF,
                    names::ORNITHOPTER,
                    names::ORNITHOPTER,
                ],
            )
            .battlefield(P1, &[MERFOLK, STRANGLER])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(MERFOLK),
                THEM.attacks_with(STRANGLER),
                ME.chooses(DecisionKind::Blocker, names::WATCHWOLF),
                ME.chooses(DecisionKind::BlockTarget, MERFOLK),
                ME.chooses(DecisionKind::Blocker, names::ORNITHOPTER),
                ME.chooses(DecisionKind::BlockTarget, STRANGLER),
                ME.chooses(DecisionKind::Blocker, names::ORNITHOPTER),
                ME.chooses(DecisionKind::BlockTarget, STRANGLER),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::DeclareBlockers),
                THEM.passes(),
                ME.activates(names::GENERAL_JARKELD, 0),
                ME.targets(MERFOLK),
                THEM.answers(DecisionKind::DamageDivision, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.controls(MERFOLK, 0),
                THEM.controls(STRANGLER, 1),
            ]);
    play(&SCENARIO);
}

/// Nobody blocks yet as Feint resolves, and the creature that blocks afterwards deals no combat
/// damage either. The shield changes no characteristics, so it covers creatures it did not affect
/// when it began (see CR 611.2c).
///
/// `XMage` and Forge cover only the creatures that are blocking as Feint resolves.
#[test]
fn feint_covers_a_creature_that_blocks_after_it_resolves() {
    const SCENARIO: Scenario = Scenario::new("Feint covers a later blocker")
        .interaction(&[names::FEINT, names::GRIZZLY_BEARS, names::WATCHWOLF])
        .battlefield(P0, &[names::GRIZZLY_BEARS, names::MOUNTAIN])
        .battlefield(P1, &[names::WATCHWOLF])
        .hand(P0, &[names::FEINT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::GRIZZLY_BEARS),
            ME.casts(names::FEINT),
            Resolve,
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, names::WATCHWOLF),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(names::GRIZZLY_BEARS, 1),
            THEM.controls(names::WATCHWOLF, 1),
            THEM.life(20),
        ]);
    play(&SCENARIO);
}
