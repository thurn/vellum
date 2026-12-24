// Generated from the card store by `just card header`: notes go below the end marker.
//! Resurrection {2}{W}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 21d0b3276d27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Resurrection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
