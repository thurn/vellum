// Generated from the card store by `just card header`: notes go below the end marker.
//! Kangee, Sky Warden {3}{W}{U}
//! Legendary Creature — Bird Wizard, 3/3
//!
//! Flying, vigilance
//! Whenever Kangee attacks, attacking creatures with flying get +2/+0 until end of turn.
//! Whenever Kangee blocks, blocking creatures with flying get +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 12fa918cf67c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KangeeSkyWarden
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::BLOCKS).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Blocking,
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
