// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise Again {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 9751bea61d3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseAgain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
