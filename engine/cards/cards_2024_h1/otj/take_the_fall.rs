// Generated from the card store by `just card header`: notes go below the end marker.
//! Take the Fall {U}
//! Instant
//!
//! Target creature gets -1/-0 until end of turn. It gets -4/-0 until end of turn instead if you
//! control an outlaw. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control an outlaw".
const YOU_CONTROL_AN_OUTLAW: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[Filter::OUTLAW, yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TakeTheFall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            if_else(
                YOU_CONTROL_AN_OUTLAW,
                &modify(
                    target(),
                    &[Modification::ModifyPt(-4, 0)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                ),
            ),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
