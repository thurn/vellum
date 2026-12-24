// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamity of Cinders {5}{R}{R}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Calamity of Cinders deals 6 damage to each untapped creature.
// End of the generated card header.
// Provisional (unread eea3ae393514, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamityOfCinders
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Tapped),
        ]))),
        amount: Amount::Fixed(6),
    })])
    .card();
