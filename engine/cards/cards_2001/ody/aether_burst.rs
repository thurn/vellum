// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Burst {1}{U}
//! Instant
//!
//! Return up to X target creatures to their owners' hands, where X is one plus the number of cards
//! named Aether Burst in all graveyards as you cast this spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BURSTS: Amount = Amount::Plus(
    1,
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::EachPlayer,
        Filter::Named("Aether Burst"),
    )),
);

pub static CARD: CardDef = Printed::AetherBurst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_amount(
            &BURSTS,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
