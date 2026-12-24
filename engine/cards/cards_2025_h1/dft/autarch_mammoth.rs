// Generated from the card store by `just card header`: notes go below the end marker.
//! Autarch Mammoth {4}{G}{G}
//! Creature — Elephant Mount, 5/5
//!
//! When this creature enters and whenever it attacks while saddled, create a 3/3 green Elephant
//! creature token.
//! Saddle 5 (Tap any number of other creatures you control with total power 5 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ELEPHANT: CardDef = Token::ElephantTokenG33.card();

static CREATE_ELEPHANT: Effect = create_tokens(you(), &ELEPHANT, 1);

pub static CARD: CardDef = Printed::AutarchMammoth
    .abilities(&[
        when_enters(&CREATE_ELEPHANT),
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&CREATE_ELEPHANT)
            .in_paragraph_before(),
        Ability::saddle(5),
    ])
    .card()
    .creating(&[&ELEPHANT]);
