// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoul's Feast {1}{B}
//! Instant
//!
//! Target creature gets +X/+0 until end of turn, where X is the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Phase draft dba87872be2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
