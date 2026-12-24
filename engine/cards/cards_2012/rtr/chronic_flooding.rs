// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronic Flooding {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land becomes tapped, its controller mills three cards.
// End of the generated card header.
// Provisional (unread 6871fea66dd0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChronicFlooding
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&mill(controller_of(that_card()), 3)),
    ])
    .card();
