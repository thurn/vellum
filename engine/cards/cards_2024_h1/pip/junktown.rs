// Generated from the card store by `just card header`: notes go below the end marker.
//! Junktown
//! Land
//!
//! {T}: Add {C}.
//! {4}{R}, {T}, Sacrifice this land: Create three Junk tokens. (They're artifacts with "{T},
//! Sacrifice this token: Exile the top card of your library. You may play that card this turn.
//! Activate only as a sorcery.")
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::Junktown
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens(you(), &JUNK, 3)),
    ])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const TOWN: Scenario = Scenario::new("Junktown makes three Junk tokens")
        .battlefield(
            P0,
            &[
                Card::Junktown,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .library(P1, &[Card::Forest, Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        TOWN.titled("Junktown's Junk exiles a second land and an unaffordable spell")
            .library(P0, &[Card::Plains, Card::Island, Prop::Vanilla])
            .actions(&[
                ME.activates(Card::Junktown, 1),
                Resolve,
                ME.controls(JUNK_TOKEN, 3),
                ME.activates(JUNK_TOKEN, 0),
                Resolve,
                ME.plays(Card::Plains),
                ME.activates(JUNK_TOKEN, 0),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 1),
                ME.activates(JUNK_TOKEN, 0),
                Resolve,
                ME.controls(JUNK_TOKEN, 0),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(Card::Plains, 1),
            ]),
        TOWN.titled("Junktown's Junk can be sacrificed with an empty library")
            .library(P0, &[])
            .actions(&[
                ME.activates(Card::Junktown, 1),
                Resolve,
                ME.activates(JUNK_TOKEN, 0),
                Resolve,
                ME.controls(JUNK_TOKEN, 2),
                ME.has_cards(Zone::Library, 0),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}
