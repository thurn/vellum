// Generated from the card store by `just card header`: notes go below the end marker.
//! Fae of Wishes {1}{U}
//! Creature — Faerie Wizard, 1/4
//!
//! Flying
//! {1}{U}, Discard two cards: Return this creature to its owner's hand.
//!
//! Granted {3}{U}
//! Sorcery — Adventure
//!
//! You may reveal a noncreature card you own from outside the game and put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = card_with_shape(
    Card::FaeOfWishes,
    PrintedShape::FaeOfWishes,
    &[
        Printed::FaeOfWishes
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::of(
                mana("{1}{U}"),
                &[CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter: Filter::Any,
                        other: false,
                        measure: Measure::Count(2),
                    },
                )],
            ))
            .effect(&return_to_hand(this()))]),
        Printed::Granted.abilities(&[Ability::spell().effect(&may(
            you(),
            &wish(Filter::Not(&Filter::Types(Types::CREATURE))),
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Granted resolves with an empty sideboard")
        .hand(P0, &[Card::FaeOfWishes])
        .battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            ME.casts_face(Card::FaeOfWishes, FaceIx::BACK),
            Resolve,
            ME.no(),
            ME.has(Zone::Exile, Card::FaeOfWishes, 1),
        ])];
}
