// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur's Herald {G}
//! Creature — Elf Scout, 0/1
//!
//! {2}{G}, Sacrifice this creature: Create a 3/3 green Centaur creature token.
// End of the generated card header.
// Phase draft 7cdeb7acf352: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Centaur's Herald
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::CentaursHerald
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &CENTAUR, 1)),
    ])
    .card()
    .creating(&[&CENTAUR]);
