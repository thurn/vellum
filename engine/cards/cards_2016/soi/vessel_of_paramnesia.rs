// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Paramnesia {1}{U}
//! Enchantment
//!
//! {U}, Sacrifice this enchantment: Target player mills three cards. Draw a card.
// End of the generated card header.
// Phase draft 0d4edf3ff81f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfParamnesia
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[mill(target_player(), 3), draw(you(), 1)])),
    ])
    .card();
