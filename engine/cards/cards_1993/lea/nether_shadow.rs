// Generated from the card store by `just card header`: notes go below the end marker.
//! Nether Shadow {B}{B}
//! Creature — Spirit, 1/1
//!
//! Haste
//! At the beginning of your upkeep, if this card is in your graveyard with three or more creature
//! cards above it, you may put this card onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BURIED: Condition =
    Condition::CardsAboveInGraveyard(Objects::This, &Filter::Types(Types::CREATURE), 3);

pub static CARD: CardDef = Printed::NetherShadow
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&BURIED)
            .effect(&may(
                you(),
                const { &put_onto_battlefield(const { &onto_battlefield(this()) }) },
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("three creature cards above it return it at your upkeep")
            // Graveyards are listed top first.
            .graveyard(
                P0,
                &[
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                    Card::NetherShadow,
                ],
            )
            .library(P0, &[Card::Swamp; 4])
            .at(1, P1, TurnStep::End)
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(Card::NetherShadow, 1),
            ]),
        Scenario::new("creature cards below it don't count")
            .graveyard(
                P0,
                &[
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                    Card::NetherShadow,
                    Prop::GreenCreature,
                ],
            )
            .library(P0, &[Card::Swamp; 4])
            .at(1, P1, TurnStep::End)
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::NetherShadow, 1),
            ]),
    ];
}
