// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur's Herald {G}
//! Creature — Elf Scout, 0/1
//!
//! {2}{G}, Sacrifice this creature: Create a 3/3 green Centaur creature token.
// End of the generated card header.
// Provisional (unread 7cdeb7acf352, rulings, ui): `just set debt` says what is left to settle.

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
