// Generated from the card store by `just card header`: notes go below the end marker.
//! Gary Clone {1}{W}
//! Creature — Human Citizen, 1/3
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Whenever this creature attacks, each creature you control named Gary Clone gets +1/+0 until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaryClone
    .abilities(&[
        Ability::SQUAD,
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Gary Clone"),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).says_each()])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
