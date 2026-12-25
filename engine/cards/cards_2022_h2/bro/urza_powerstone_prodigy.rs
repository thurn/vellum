// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza, Powerstone Prodigy {2}{U}
//! Legendary Creature — Human Artificer, 1/3
//!
//! Vigilance
//! {1}, {T}: Draw a card, then discard a card.
//! Whenever you discard one or more artifact cards, create a tapped Powerstone token. This ability
//! triggers only once each turn. (The token is an artifact with "{T}: Add {C}. This mana can't be
//! spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::UrzaPowerstoneProdigy
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Discards,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
                .whose(Players::You)
            },
        )
        .effect(&create_tapped_tokens(you(), &POWERSTONE, 1))
        .triggers_once_each_turn(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&POWERSTONE]);
