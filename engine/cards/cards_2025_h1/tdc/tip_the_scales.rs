// Generated from the card store by `just card header`: notes go below the end marker.
//! Tip the Scales {2}{B}
//! Sorcery
//!
//! Sacrifice a creature. When you do, all creatures get -X/-X until end of turn, where X is the
//! sacrificed creature's toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TipTheScales
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            sacrifice_chosen(you(), creature(), 1),
            reflexive_carrying(Condition::Did, 1, &Amount::Toughness(Objects::Sacrificed)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            permanents(creature()),
            &[Modification::minus_pt_by(
                &Amount::Carried,
                &Amount::Carried,
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
