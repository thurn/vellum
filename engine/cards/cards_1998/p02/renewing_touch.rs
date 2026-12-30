// Generated from the card store by `just card header`: notes go below the end marker.
//! Renewing Touch {G}
//! Sorcery
//!
//! Shuffle any number of target creature cards from your graveyard into your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenewingTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&shuffle_into(you(), target()))])
    .card();
