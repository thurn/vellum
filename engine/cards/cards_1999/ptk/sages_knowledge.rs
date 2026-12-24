// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Knowledge {2}{U}
//! Sorcery
//!
//! Return target sorcery card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 2761dcc7323a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagesKnowledge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
