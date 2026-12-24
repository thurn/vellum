// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the Green Dawn {7}{G}{G}
//! Creature — Bringer, 5/5
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Trample
//! At the beginning of your upkeep, you may create a 3/3 green Beast creature token.
// End of the generated card header.
// Provisional (unread 86371ebd6390, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bringer of the Green Dawn
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::BringerOfTheGreenDawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &create_tokens(you(), &BEAST, 1))),
    ])
    .casting(&[CastingOption::alternative(mana("{W}{U}{B}{R}{G}"), &[])])
    .card()
    .creating(&[&BEAST]);
