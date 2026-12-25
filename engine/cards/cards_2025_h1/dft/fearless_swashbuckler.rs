// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearless Swashbuckler {1}{U}{R}
//! Creature — Fish Pirate, 3/3
//!
//! Haste
//! Vehicles you control have haste.
//! Whenever you attack, if a Pirate and a Vehicle attacked this combat, draw three cards, then
//! discard two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearlessSwashbuckler
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&Condition::All(&[
                Condition::AttackedWithThisCombat(Players::You, &Filter::Subtype(Subtype::Pirate)),
                Condition::AttackedWithThisCombat(Players::You, &Filter::Subtype(Subtype::Vehicle)),
            ]))
            .effect(&sequence(&[draw(you(), 3), discard(you(), 2)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Orcish Oriflamme's bonus begins as the Swashbuckler is declared as an attacker, just
        // before the game notes that a Pirate attacked. That note read the creature before its
        // characteristics were computed again, which stopped the game.
        Scenario::new("A Pirate that attacks under Orcish Oriflamme draws nothing alone")
            .interaction(&[Card::OrcishOriflamme])
            .battlefield(P0, &[Card::FearlessSwashbuckler, Card::OrcishOriflamme])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::FearlessSwashbuckler),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
            ]),
    ];
}
