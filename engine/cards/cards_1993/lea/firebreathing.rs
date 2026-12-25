// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebreathing {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {R}: Enchanted creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9bbc53612c10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firebreathing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
