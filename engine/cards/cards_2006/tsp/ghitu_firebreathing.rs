// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Firebreathing {1}{R}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! {R}: Enchanted creature gets +1/+0 until end of turn.
//! {R}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread d0216f633a60, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituFirebreathing
    .keywords(Keywords::FLASH)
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
