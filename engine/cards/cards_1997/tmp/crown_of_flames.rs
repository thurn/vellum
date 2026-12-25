// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Flames {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! {R}: Enchanted creature gets +1/+0 until end of turn.
//! {R}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread ada6776dea53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownOfFlames
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&return_to_hand(this())),
    ])
    .card();
