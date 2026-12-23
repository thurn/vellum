// Generated from the card store by `just card header`: notes go below the end marker.
//! Behold the Sinister Six! {6}{B}
//! Sorcery
//!
//! Return up to six target creature cards with different names from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeholdTheSinisterSix
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(
                6,
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            )
            .different(Quality::Name),
        )
        .effect(&return_to_battlefield(target()))])
    .card();
