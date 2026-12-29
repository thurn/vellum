// Generated from the card store by `just card header`: notes go below the end marker.
//! Ikra Shidiqi, the Usurper {3}{B}{G}
//! Legendary Creature — Snake Wizard, 3/7
//!
//! Menace
//! Whenever a creature you control deals combat damage to a player, you gain life equal to that
//! creature's toughness.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::IkraShidiqiTheUsurper
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(creature_you_control()),
            Players::EachPlayer,
            true,
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
