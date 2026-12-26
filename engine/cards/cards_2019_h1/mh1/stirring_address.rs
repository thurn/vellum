// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirring Address {1}{W}
//! Instant
//!
//! Target creature you control gets +2/+2 until end of turn.
//! Overload {5}{W} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirringAddress
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{5}{W}"), 1)])
    .card();
