// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's Duet {2}{B}
//! Sorcery
//!
//! Return two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1dc75dc7ab18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsDuet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
