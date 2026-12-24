// Generated from the card store by `just card header`: notes go below the end marker.
//! Refurbish {3}{W}
//! Sorcery
//!
//! Return target artifact card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 612c9a5bfd89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Refurbish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
