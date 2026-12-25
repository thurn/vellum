// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraphic Steed {G}{W}
//! Creature — Unicorn Mount, 2/2
//!
//! First strike, lifelink
//! Whenever this creature attacks while saddled, create a 3/3 white Angel creature token with
//! flying.
//! Saddle 4 (Tap any number of other creatures you control with total power 4 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seraphic Steed
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SeraphicSteed
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::saddle(4),
    ])
    .card()
    .creating(&[&ANGEL]);
