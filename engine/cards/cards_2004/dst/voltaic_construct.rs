// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Construct {4}
//! Artifact Creature — Golem Construct, 2/2
//!
//! {2}: Untap target artifact creature.
// End of the generated card header.
// Provisional (unread 172bc51763ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltaicConstruct
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
