// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Restoration {2}{U}{U}
//! Sorcery
//!
//! Return target artifact card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread eefbe97518bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
