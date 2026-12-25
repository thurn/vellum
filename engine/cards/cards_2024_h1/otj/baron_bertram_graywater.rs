// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron Bertram Graywater {2}{W}{B}
//! Legendary Creature — Vampire Noble, 3/4
//!
//! Whenever one or more tokens you control enter, create a 1/1 black Vampire Rogue creature token
//! with lifelink. This ability triggers only once each turn.
//! {1}{B}, Sacrifice another creature or artifact: Draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static VAMPIRE_ROGUE: CardDef = Token::VampireRogueToken
    .keywords(Keywords::LIFELINK)
    .card();

pub static CARD: CardDef = Printed::BaronBertramGraywater
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[Filter::Token, yours()])),
            )
            .batched(),
        )
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &VAMPIRE_ROGUE, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]))],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&VAMPIRE_ROGUE]);
