// Generated from the card store by `just card header`: notes go below the end marker.
//! Pedal to the Metal {X}{R}
//! Instant
//!
//! Target creature gets +X/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PedalToTheMetal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::pt_by(&Amount::X, &Amount::Fixed(0), PtSigns::Plus),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
