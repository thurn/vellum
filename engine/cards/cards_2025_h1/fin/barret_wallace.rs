// Generated from the card store by `just card header`: notes go below the end marker.
//! Barret Wallace {3}{R}
//! Legendary Creature — Human Rebel, 4/4
//!
//! Reach
//! Whenever Barret Wallace attacks, it deals damage equal to the number of equipped creatures you
//! control to defending player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarretWallace
    .keywords(Keywords::REACH)
    .abilities(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::Players(Players::DefendingPlayer),
        amount: Amount::Count(&permanents(Filter::All(&[
            creature(),
            Filter::Equipped,
            yours(),
        ]))),
    })])
    .card();
