// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Harvest {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, return X Swamps you control to their owner's hand.
//! Infernal Harvest deals X damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalHarvest
    .additional_cost(&[CostPart::return_x_to_hand(Filter::Subtype(Subtype::Swamp))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&deal_x_divided())])
    .card();
