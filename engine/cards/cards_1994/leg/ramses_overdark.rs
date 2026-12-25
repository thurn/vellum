// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramses Overdark {2}{U}{U}{B}{B}
//! Legendary Creature — Human Assassin, 4/3
//!
//! {T}: Destroy target enchanted creature.
// End of the generated card header.
// Provisional (unread ca1afafe0443, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamsesOverdark
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Enchanted { ours: false },
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
