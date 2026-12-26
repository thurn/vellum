// Generated from the card store by `just card header`: notes go below the end marker.
//! Portal of Sanctuary {2}{U}
//! Artifact
//!
//! {1}, {T}: Return target creature you control and each Aura attached to it to their owners'
//! hands. Activate only during your turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature you control and each Aura attached to it".
const IT_AND_ITS_AURAS: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        Filter::AttachedTo(&target()),
    ])),
);

pub static CARD: CardDef = Printed::PortalOfSanctuary
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&return_to_hand(IT_AND_ITS_AURAS))
            .during_your_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
