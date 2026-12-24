// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Masses {G}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn for each creature you control.
// End of the generated card header.
// Provisional (unread 42d4d91d5645, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfTheMasses
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
