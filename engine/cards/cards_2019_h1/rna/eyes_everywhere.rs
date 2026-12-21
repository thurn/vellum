// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes Everywhere {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, scry 1.
//! {5}{U}: Exchange control of this enchantment and target nonland permanent. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft f7ce6e593f34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyesEverywhere
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{5}{U}")))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
                Types::LAND,
            ))))
            .effect(&exchange_control(this(), nth_target(0))),
    ])
    .card();
