// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbid Plunder {1}{B}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread f492e7c29c72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorbidPlunder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
