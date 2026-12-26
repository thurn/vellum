// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhilarating Elocution {2}{W}{B}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature you control. Other creatures you control get +1/+1
//! until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ExhilaratingElocution
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                except_those(&YOUR_CREATURES),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
