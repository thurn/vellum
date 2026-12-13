// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush of Tentacles {4}{U}{U}
//! Sorcery
//!
//! Surge {3}{U}{U} (You may cast this spell for its surge cost if you or a teammate has cast
//! another spell this turn.)
//! Return all nonland permanents to their owners' hands. If this spell's surge cost was paid,
//! create an 8/8 blue Octopus creature token.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushOfTentacles
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
