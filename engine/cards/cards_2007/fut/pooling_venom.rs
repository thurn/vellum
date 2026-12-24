// Generated from the card store by `just card header`: notes go below the end marker.
//! Pooling Venom {1}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land becomes tapped, its controller loses 2 life.
//! {3}{B}: Destroy enchanted land.
// End of the generated card header.
// Provisional (unread ce1a5582352b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoolingVenom
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&lose_life(controller_of(that_card()), 2)),
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&destroy(Objects::AttachedTo)),
    ])
    .card();
