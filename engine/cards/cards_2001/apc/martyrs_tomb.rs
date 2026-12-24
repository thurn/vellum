// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyrs' Tomb {2}{W}{B}
//! Enchantment
//!
//! Pay 2 life: Prevent the next 1 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (unread be5def3e13df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrsTomb
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
