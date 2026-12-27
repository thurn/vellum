// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit en-Dal {2}{W}
//! Creature — Spirit, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Forecast — {1}{W}, Reveal this creature from your hand: Target creature gains shadow until end
//! of turn. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritEnDal
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::forecast(
        mana("{1}{W}"),
        &TargetSpec::creature(),
        &modify(
            target(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        ),
    )])
    .card();
