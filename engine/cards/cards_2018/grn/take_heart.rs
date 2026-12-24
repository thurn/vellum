// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Heart {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. You gain 1 life for each attacking creature you
//! control.
// End of the generated card header.
// Provisional (unread 45ea579942d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeHeart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]))),
            },
        ]))])
    .card();
