// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Shop {3}
//! Artifact
//!
//! Whenever one or more artifact creatures you control die, draw a card. This ability triggers only
//! once each turn.
//! {2}{W}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Provisional (unread ff2309e56f77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thopter Shop
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::ThopterShop
    .abilities(&[
        Ability::triggered(&TRIGGER_1)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &THOPTER,
            1,
        )),
    ])
    .card()
    .creating(&[&THOPTER]);
