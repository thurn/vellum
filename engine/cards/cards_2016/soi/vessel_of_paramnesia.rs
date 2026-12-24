// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Paramnesia {1}{U}
//! Enchantment
//!
//! {U}, Sacrifice this enchantment: Target player mills three cards. Draw a card.
// End of the generated card header.
// Provisional (unread 0d4edf3ff81f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfParamnesia
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[mill(target_player(), 3), draw(you(), 1)])),
    ])
    .card();
