// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of the Nayan Gods {1}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each creature you control.
//! Cycling {G/W} ({G/W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::SigilOfTheNayanGods
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&YOUR_CREATURES, &YOUR_CREATURES)],
        }),
        Ability::cycling(mana("{G/W}")),
    ])
    .card();
