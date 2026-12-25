// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Nurse {3}{G}
//! Creature — Phyrexian Cleric, 3/4
//!
//! Toxic 2
//! {2}{G}: Each other creature you control with toxic gains toxic 1 until end of turn. Activate
//! only once each turn. (A player dealt combat damage by a creature with toxic also gets poison
//! counters equal to that creature's total toxic value.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueNurse
    .abilities(&[
        Ability::toxic(2),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .once_each_turn()
            .effect(&modify(
                Objects::Other(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::WithToxic,
                ]))),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::toxic(1)])
    .card();
