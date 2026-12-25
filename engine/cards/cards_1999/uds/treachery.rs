// Generated from the card store by `just card header`: notes go below the end marker.
//! Treachery {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, untap up to five lands.
//! You control enchanted creature.
// End of the generated card header.
// Provisional (unread 3e1d22518d3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Treachery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&untap_up_to(
            you(),
            5,
            permanents(Filter::Types(Types::LAND)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
