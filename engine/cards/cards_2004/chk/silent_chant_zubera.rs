// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent-Chant Zubera {1}{W}
//! Creature — Zubera Spirit, 1/2
//!
//! When this creature dies, you gain 2 life for each Zubera that died this turn.
// End of the generated card header.
// Provisional (unread 8d0007bc37dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentChantZubera
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Tally(
                    Players::EachPlayer,
                    Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Zubera))),
                    Span::ThisTurn,
                ),
            ),
        }),
    ])
    .card();
