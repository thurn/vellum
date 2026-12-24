// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoul's Feast {1}{B}
//! Instant
//!
//! Target creature gets +X/+0 until end of turn, where X is the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread dba87872be2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhoulsFeast
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
