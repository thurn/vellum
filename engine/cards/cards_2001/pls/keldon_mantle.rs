// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Mantle {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {B}: Regenerate enchanted creature.
//! {R}: Enchanted creature gets +1/+0 until end of turn.
//! {G}: Enchanted creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 1ccfcccc992b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(Objects::AttachedTo)),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
