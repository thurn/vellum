// Generated from the card store by `just card header`: notes go below the end marker.
//! Charge the Sanctum {2}{R/W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +2/+0 until end of turn.
//! • Target creature gets +2/+0 and gains first strike until end of turn. Put a +1/+1 counter on
//! it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargeTheSanctum
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::FIRST_STRIKE),
                    ],
                    Duration::EndOfTurn,
                ),
                add_counters(target(), CounterKind::PlusOne, 1),
            ]),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
