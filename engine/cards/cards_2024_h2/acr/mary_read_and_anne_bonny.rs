// Generated from the card store by `just card header`: notes go below the end marker.
//! Mary Read and Anne Bonny {1}{U}{R}
//! Legendary Creature — Human Assassin Pirate, 3/3
//!
//! Haste
//! {T}: Draw a card, then discard a card.
//! Whenever you discard an Island, Pirate, or Vehicle card, create a tapped Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MaryReadAndAnneBonny
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Discards,
                vellum_card::Subject::A(Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Subtype(Subtype::Vehicle),
                ])),
            )
            .whose(Players::You),
        )
        .effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
