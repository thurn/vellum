// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Volatility {1}{R}
//! Enchantment
//!
//! {1}{R}, Sacrifice this enchantment: Add {R}{R}{R}{R}.
// End of the generated card header.
// Provisional (unread 987a3bd11f81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfVolatility
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 4),
    )])
    .card();
