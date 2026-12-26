// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Mask {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}: Enchanted creature becomes the creature type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread c82ba5ae95aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformMask
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();
