// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Encounter {3}{G}{G}
//! Sorcery
//!
//! Creatures you control gain vigilance and trample until end of turn. Roll a d20.
//! 1—9 | Creatures you control get +2/+2 until end of turn.
//! 10—19 | Put two +1/+1 counters on each creature you control.
//! 20 | Put four +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::OverwhelmingEncounter
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            YOURS,
            &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::TRAMPLE),
            )],
            Duration::EndOfTurn,
        ),
        Effect::roll_d(
            20,
            &[
                row(
                    1,
                    9,
                    &[modify(
                        YOURS,
                        &[Modification::ModifyPt(2, 2)],
                        Duration::EndOfTurn,
                    )],
                ),
                row(10, 19, &[add_counters(YOURS, CounterKind::PlusOne, 2)]),
                row(20, 20, &[add_counters(YOURS, CounterKind::PlusOne, 4)]),
            ],
        ),
    ]))])
    .card();
