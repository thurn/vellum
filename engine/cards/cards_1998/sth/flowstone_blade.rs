// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Blade {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {R}: Enchanted creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 62b89a9767da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneBlade
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
