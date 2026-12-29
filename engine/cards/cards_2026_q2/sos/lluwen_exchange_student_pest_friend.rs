// Generated from the card store by `just card header`: notes go below the end marker.
//! Lluwen, Exchange Student {2}{B}{G}
//! Legendary Creature — Elf Druid, 3/4
//!
//! Lluwen enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! Exile a creature card from your graveyard: Lluwen becomes prepared. Activate only as a sorcery.
//!
//! Pest Friend {B/G}
//! Sorcery
//!
//! Create a 1/1 black and green Pest creature token with "Whenever this token attacks, you gain 1
//! life."
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PEST: CardDef = Token::PestToken
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::LluwenExchangeStudentPestFriend,
    PrintedShape::LluwenExchangeStudent,
    &[
        Printed::LluwenExchangeStudent.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::activated(Cost::part(&CostPart::exile(1, Zone::Graveyard, creature())))
                .as_a_sorcery()
                .effect(&PREPARE),
        ]),
        Printed::PestFriend.abilities(&[Ability::spell().effect(&create_tokens(you(), &PEST, 1))]),
    ],
)
.creating(&[&PEST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lluwen exiles a creature card only as a sorcery")
            .interaction(&[Card::GrizzlyBears])
            .battlefield(P0, &[Card::LluwenExchangeStudentPestFriend])
            .graveyard(P0, &[Card::GrizzlyBears])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.can_activate("Lluwen, Exchange Student", true),
                ME.activates("Lluwen, Exchange Student", 1),
                ME.has_cards(Zone::Graveyard, 0),
                Resolve,
                ME.has(Zone::Exile, "Pest Friend", 1),
            ]),
        Scenario::new("Lluwen cannot be activated in the upkeep")
            .interaction(&[Card::GrizzlyBears])
            .battlefield(P0, &[Card::LluwenExchangeStudentPestFriend])
            .graveyard(P0, &[Card::GrizzlyBears])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.can_activate("Lluwen, Exchange Student", false),
            ]),
    ];
}
