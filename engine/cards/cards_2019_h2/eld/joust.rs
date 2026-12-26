// Generated from the card store by `just card header`: notes go below the end marker.
//! Joust {1}{R}
//! Sorcery
//!
//! Choose target creature you control and target creature you don't control. The creature you
//! control gets +2/+1 until end of turn if it's a Knight. Then those creatures fight each other.
//! (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Joust
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::Is(target(), Filter::Subtype(Subtype::Knight)),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 1)],
                    Duration::EndOfTurn,
                ),
            ),
            Effect::Fight(target(), nth_target(1)),
        ]))])
    .card();
