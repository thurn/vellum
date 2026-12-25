// Generated from the card store by `just card header`: notes go below the end marker.
//! Troi, Winging It {3}{W}
//! Legendary Creature — Betazoid Human Advisor, 3/2
//!
//! Whenever an opponent draws a card during your turn, create a 1/1 blue Faerie creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 4932a1467930, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Troi, Winging It
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TroiWingingIt
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&create_tokens(you(), &FAERIE, 1)),
    ])
    .card()
    .creating(&[&FAERIE]);
