// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolls of War {W}{B}
//! Enchantment
//!
//! When this enchantment enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
//! Whenever you sacrifice a permanent during your turn, create a 1/1 white Ally creature token.
//! This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::TollsOfWar
    .abilities(&[
        when_enters(&create_tokens(you(), &CLUE, 1)),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .only_if(&Condition::TurnOf(Players::You))
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .card()
    .creating(&[&CLUE, &ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALLY: &str = "Ally Token";

    pub const SCENARIOS: &[Scenario] = &[
        // Both sacrifices are costs, and a sacrifice trigger is matched before the permanent
        // moves (see CR 603.10a).
        Scenario::new("a second sacrifice in the turn makes no second Ally")
            .interaction(&[Card::EvolvingWilds])
            .battlefield(
                P0,
                &[
                    Card::TollsOfWar,
                    Card::EvolvingWilds,
                    Card::EvolvingWilds,
                    Card::EvolvingWilds,
                ],
            )
            .library(P0, &[Card::GrizzlyBears; 6])
            .library(P1, &[Card::GrizzlyBears; 6])
            .actions(&[
                ME.activates(Card::EvolvingWilds, 0),
                stack(2),
                Resolve,
                ME.controls(ALLY, 1),
                Resolve,
                ME.activates(Card::EvolvingWilds, 0),
                stack(1),
                Resolve,
                ME.controls(ALLY, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(Card::EvolvingWilds, 0),
                stack(2),
                Resolve,
                ME.controls(ALLY, 2),
            ]),
    ];
}
