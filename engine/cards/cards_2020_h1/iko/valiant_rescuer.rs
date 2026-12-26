// Generated from the card store by `just card header`: notes go below the end marker.
//! Valiant Rescuer {1}{W}
//! Creature — Human Soldier, 3/1
//!
//! Whenever you cycle another card for the first time each turn, create a 1/1 white Human Soldier
//! creature token.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();
static FIRST_CYCLE: Trigger =
    Trigger::cycles(Players::You, vellum_card::Subject::Another(Filter::Any));

pub static CARD: CardDef = Printed::ValiantRescuer
    .abilities(&[
        Ability::triggered(&FIRST_CYCLE)
            .first_time_each_turn()
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::cycling(mana("{2}")),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESCUER: &str = Card::ValiantRescuer;
    const CYCLED: &str = Card::SparasHeadquarters;
    const SOLDIER: &str = "Human Soldier Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Cycling another card the first time creates a Soldier token, and a second cycle does not",
        )
        .interaction(&[CYCLED])
        .battlefield(
            P0,
            &[
                RESCUER,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[CYCLED, CYCLED])
        .library(P0, &[Card::Plains; 4])
        .actions(&[
            ME.activates(CYCLED, 4),
            Resolve,
            ME.controls(SOLDIER, 1),
            Resolve,
            ME.activates(CYCLED, 4),
            Resolve,
            ME.controls(SOLDIER, 1),
        ]),
        Scenario::new("Cycling before Valiant Rescuer enters uses up the first time this turn")
            .interaction(&[CYCLED])
            .battlefield(P0, &[Card::Plains; 8])
            .hand(P0, &[CYCLED, RESCUER, CYCLED])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.activates(CYCLED, 4),
                Resolve,
                ME.casts(RESCUER),
                Resolve,
                ME.activates(CYCLED, 4),
                Resolve,
                ME.controls(SOLDIER, 0),
            ]),
    ];
}
