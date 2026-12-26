// Generated from the card store by `just card header`: notes go below the end marker.
//! Exponential Growth {X}{X}{G}{G}
//! Sorcery
//!
//! Until end of turn, double target creature's power X times.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExponentialGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Repeat {
            player: you(),
            body: &modify(
                target(),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: false,
                }],
                Duration::EndOfTurn,
            ),
            stop: Stop::Times(&Amount::X),
        })])
    .card();
