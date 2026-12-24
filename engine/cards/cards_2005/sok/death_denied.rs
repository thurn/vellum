// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Denied {X}{B}{B}
//! Instant — Arcane
//!
//! Return X target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 7f6fe66ad63c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathDenied
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
