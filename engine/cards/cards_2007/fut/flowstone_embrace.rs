// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Embrace {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {T}: Enchanted creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread a6dabfebed38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::TAP).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
