// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakka Mar {2}{R}{R}
//! Legendary Creature — Human Shaman, 2/2
//!
//! Haste
//! {R}, {T}: Create a 3/1 red Elemental creature token with haste.
// End of the generated card header.
// Phase draft 41260d1497aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rakka Mar
static ELEMENTAL: CardDef = Token::ElementalTokenR31.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::RakkaMar
    .keywords(Keywords::HASTE)
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &ELEMENTAL,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&ELEMENTAL]);
