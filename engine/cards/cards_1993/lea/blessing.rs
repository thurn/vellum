// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessing {W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {W}: Enchanted creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread d850deec8ed0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
