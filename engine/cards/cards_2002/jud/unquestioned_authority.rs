// Generated from the card store by `just card header`: notes go below the end marker.
//! Unquestioned Authority {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature has protection from creatures.
// End of the generated card header.
// Provisional (unread 7af89d2b91ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnquestionedAuthority
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                SourceClass::Creatures,
            ))],
        }),
    ])
    .card();
