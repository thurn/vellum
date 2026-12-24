// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Life {3}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread a7d1906b23c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
