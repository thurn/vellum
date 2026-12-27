// Generated from the card store by `just card header`: notes go below the end marker.
//! Pariah {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! All damage that would be dealt to you is dealt to enchanted creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pariah
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::redirects_damage(
            Players::You,
            Objects::AttachedTo,
        )),
    ])
    .card();
