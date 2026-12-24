// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba, Kha Regent {1}{W}{W}
//! Legendary Creature — Cat Cleric, 2/4
//!
//! At the beginning of your upkeep, create a 2/2 white Cat creature token for each Equipment
//! attached to Kemba.
// End of the generated card header.
// Provisional (unread 05cb84b03477, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kemba, Kha Regent
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::KembaKhaRegent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &CAT,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&CAT]);
