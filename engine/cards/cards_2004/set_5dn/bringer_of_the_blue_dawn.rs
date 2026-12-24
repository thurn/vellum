// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the Blue Dawn {7}{U}{U}
//! Creature — Bringer, 5/5
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Trample
//! At the beginning of your upkeep, you may draw two cards.
// End of the generated card header.
// Provisional (unread f04833f16c2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringerOfTheBlueDawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &draw(you(), 2))),
    ])
    .casting(&[CastingOption::alternative(mana("{W}{U}{B}{R}{G}"), &[])])
    .card();
