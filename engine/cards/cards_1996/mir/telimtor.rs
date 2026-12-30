// Generated from the card store by `just card header`: notes go below the end marker.
//! Telim'Tor {4}{R}
//! Legendary Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Telimtor
    .keywords(Keywords::FLANKING)
    .abilities(&[
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLANKING),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::flanking(),
    ])
    .card();
