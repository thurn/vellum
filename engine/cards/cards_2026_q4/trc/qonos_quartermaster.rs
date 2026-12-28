// Generated from the card store by `just card header`: notes go below the end marker.
//! Qo'noS Quartermaster {1}{R}
//! Creature — Klingon Warrior, 2/2
//!
//! Menace
//! Whenever this creature attacks, add one mana of any color. Until end of turn, you don't lose
//! this mana as steps and phases end.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeptManaInColors;

pub static CARD: CardDef = Printed::QonosQuartermaster
    .keywords(Keywords::MENACE)
    .abilities(
        &[
            Ability::triggered(&Trigger::ATTACKS).effect(&Effect::Mana(ManaGain::KeptInColors(
                KeptManaInColors {
                    player: Players::You,
                    amount: Amount::Fixed(1),
                    colors: Colors::ALL,
                    until: Duration::EndOfTurn,
                },
            ))),
        ],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Qo'noS Quartermaster's mana lasts past combat")
                .battlefield(P0, &[Card::QonosQuartermaster])
                .actions(&[
                    ME.attacks_with(Card::QonosQuartermaster),
                    Resolve,
                    ME.chooses_color(Colors::GREEN),
                    ME.mana(ManaColor::Green, 1),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.mana(ManaColor::Green, 1),
                ]),
        ];
}
