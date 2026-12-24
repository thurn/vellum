// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Returned {3}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Phase draft 4145f3018cef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfTheReturned
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
