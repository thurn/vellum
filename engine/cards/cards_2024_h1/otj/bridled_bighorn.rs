// Generated from the card store by `just card header`: notes go below the end marker.
//! Bridled Bighorn {3}{W}
//! Creature — Sheep Mount, 3/4
//!
//! Vigilance
//! Whenever this creature attacks while saddled, create a 1/1 white Sheep creature token.
//! Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bridled Bighorn
static SHEEP: CardDef = Token::SheepToken.card();

pub static CARD: CardDef = Printed::BridledBighorn
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&create_tokens(you(), &SHEEP, 1)),
        Ability::saddle(2),
    ])
    .card()
    .creating(&[&SHEEP]);
