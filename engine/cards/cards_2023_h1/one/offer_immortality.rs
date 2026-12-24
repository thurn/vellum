// Generated from the card store by `just card header`: notes go below the end marker.
//! Offer Immortality {1}{B}
//! Instant
//!
//! Target creature gains deathtouch and indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread afafc60f7ebc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OfferImmortality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
