// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Key {1}
//! Artifact
//!
//! {1}, {T}: Untap target artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltaicKey
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&Effect::Untap(target()))],
    )
    .card();
