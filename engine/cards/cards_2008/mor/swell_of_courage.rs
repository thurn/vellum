// Generated from the card store by `just card header`: notes go below the end marker.
//! Swell of Courage {3}{W}{W}
//! Instant
//!
//! Creatures you control get +2/+2 until end of turn.
//! Reinforce X—{X}{W}{W} ({X}{W}{W}, Discard this card: Put X +1/+1 counters on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwellOfCourage
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::reinforce_x(mana("{X}{W}{W}")),
    ])
    .card();
