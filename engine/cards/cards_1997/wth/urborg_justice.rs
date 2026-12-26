// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Justice {B}{B}
//! Instant
//!
//! Target opponent sacrifices a creature of their choice for each creature put into your graveyard
//! from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 49fa6c994388, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgJustice
    .abilities(&[Ability::spell().target(&TargetSpec::opponent()).effect(
        &Effect::SacrificeChosen {
            player: target_player(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Tally(
                Players::You,
                Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                    &Filter::Types(Types::CREATURE),
                    Some(Zone::Battlefield),
                )),
                Span::ThisTurn,
            ),
            distinct_types: Types::NONE,
            other: false,
        },
    )])
    .card();
