// Generated from the card store by `just card header`: notes go below the end marker.
//! Strands of Undeath {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, target player discards two cards.
//! {B}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread 9589b52f8f04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrandsOfUndeath
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
