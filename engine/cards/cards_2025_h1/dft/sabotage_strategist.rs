// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabotage Strategist {2}{U}{U}
//! Creature — Vedalken Ranger, 2/2
//!
//! Flying, vigilance
//! Whenever one or more creatures attack you, those creatures get -1/-0 until end of turn.
//! Exhaust — {5}{U}{U}: Put three +1/+1 counters on this creature. (Activate each exhaust ability
//! only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabotageStrategist
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::EachPlayer,
            Filter::Any,
            Declared::ANY.at_you(),
        ))
        .effect(&modify(
            Objects::Carried,
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{5}{U}{U}")))
            .effect(&add_counters(this(), CounterKind::PlusOne, 3))
            .exhaust(),
    ])
    .card();
