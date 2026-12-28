// Generated from the card store by `just card header`: notes go below the end marker.
//! Tactical Officer {1}{W}
//! Creature — Human Officer, 2/1
//!
//! Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1
//! counter on this creature. Untap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TacticalOfficer
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .triggers_while(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::Untap(this()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
