// Generated from the card store by `just card header`: notes go below the end marker.
//! Regenesis {3}{G}{G}
//! Instant
//!
//! Return up to two target permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread ca02733834d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regenesis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
