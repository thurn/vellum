// Generated from the card store by `just card header`: notes go below the end marker.
//! Infested Thrinax {3}{B}{G}
//! Creature — Lizard, 4/4
//!
//! Flash
//! When this creature enters, until end of turn, whenever a nontoken creature you control dies,
//! create a number of 1/1 green Saproling creature tokens equal to that creature's power.
// End of the generated card header.
// Provisional (unread 00daca7f6fd5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Infested Thrinax
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::InfestedThrinax
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&grant_trigger(1)),
        Ability::triggered(&TRIGGER_0.until(Duration::EndOfTurn)).effect(&create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::Power(Objects::TriggeredOn),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&SAPROLING]);
