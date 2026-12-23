// Generated from the card store by `just card header`: notes go below the end marker.
//! Eddymurk Crab {5}{U}{U}
//! Creature — Elemental Crab, 5/5
//!
//! Flash
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! This creature enters tapped if it's not your turn.
//! When this creature enters, tap up to two target creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This spell costs {1} less to cast for each instant and sorcery card in your graveyard."
static LESS_PER_INSTANT_SORCERY: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(
    &cards_in(Zone::Graveyard, &Players::You, instant_or_sorcery()),
));

pub static CARD: CardDef = Printed::EddymurkCrab
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&LESS_PER_INSTANT_SORCERY).on_the_stack(),
        Ability::replacing(&Replacement::ENTERS_TAPPED)
            .only_if(&Condition::Not(&Condition::TurnOf(Players::You))),
        when_enters(&Effect::Tap(target())).target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            creature(),
        )),
    ])
    .card();
