// Generated from the card store by `just card header`: notes go below the end marker.
//! Sickening Dreams {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards.
//! Sickening Dreams deals X damage to each creature and each player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SickeningDreams
    .additional_cost(&[CostPart::discard_x()])
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: x(),
    })])
    .card();
