// Generated from the card store by `just card header`: notes go below the end marker.
//! Lattice-Blade Mantis {3}{G}
//! Creature — Phyrexian Insect, 4/3
//!
//! This creature enters with two oil counters on it.
//! Whenever this creature attacks, you may remove an oil counter from it. If you do, untap it and
//! it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LatticeBladeMantis
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        whenever_attacks(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::Oil, 1)),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Untap(this()),
                    modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                ]),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Stop, Join::And]).refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::It),
        ]),
    ])
    .card();
