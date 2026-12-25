// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunger of the Nim {1}{B}
//! Sorcery
//!
//! Target creature gets +1/+0 until end of turn for each artifact you control.
// End of the generated card header.
// Provisional (unread 1c88e8c72792, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungerOfTheNim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
