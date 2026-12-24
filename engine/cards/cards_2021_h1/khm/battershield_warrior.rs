// Generated from the card store by `just card header`: notes go below the end marker.
//! Battershield Warrior {2}{W}
//! Creature — Human Warrior, 2/2
//!
//! Boast — {1}{W}: Creatures you control get +1/+1 until end of turn. (Activate only if this
//! creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 18af9cdd8e89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattershieldWarrior
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .boast()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
