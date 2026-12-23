// Generated from the card store by `just card header`: notes go below the end marker.
//! Honored Knight-Captain {1}{W}
//! Creature — Human Advisor Knight, 1/1
//!
//! When this creature enters, create a 1/1 white Human Soldier creature token.
//! {4}{W}{W}, Sacrifice this creature: Search your library for an Equipment card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Honored Knight-Captain
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::HonoredKnightCaptain
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::activated(Cost::of(mana("{4}{W}{W}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::Subtype(Subtype::Equipment),
            Found::OntoBattlefield,
        )),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
