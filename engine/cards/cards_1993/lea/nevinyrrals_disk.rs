// Generated from the card store by `just card header`: notes go below the end marker.
//! Nevinyrral's Disk {4}
//! Artifact
//!
//! This artifact enters tapped.
//! {1}, {T}: Destroy all artifacts, creatures, and enchantments.
// End of the generated card header.
// Provisional (unread ef7ca76f4620, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NevinyrralsDisk
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&destroy(permanents(
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))),
    ])
    .card();
