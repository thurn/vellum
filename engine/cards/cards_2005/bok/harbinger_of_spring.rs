// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of Spring {4}{G}
//! Creature — Spirit, 2/1
//!
//! Protection from non-Spirit creatures
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_SPIRIT_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Spirit)),
]);

pub static CARD: CardDef = Printed::HarbingerOfSpring
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &NON_SPIRIT_CREATURES,
            ))],
        }),
        Ability::soulshift(4),
    ])
    .card();
