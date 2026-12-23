// Generated from the card store by `just card header`: notes go below the end marker.
//! Hope Estheim {W}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Lifelink
//! At the beginning of your end step, each opponent mills X cards, where X is the amount of life
//! you gained this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopeEstheim
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Mill {
            player: each_opponent(),
            count: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
        }),
    ])
    .card();
