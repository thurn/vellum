// Generated from the card store by `just card header`: notes go below the end marker.
//! Crovax the Cursed {2}{B}{B}
//! Legendary Creature — Vampire Noble, 0/0
//!
//! Crovax enters with four +1/+1 counters on it.
//! At the beginning of your upkeep, you may sacrifice a creature. If you do, put a +1/+1 counter on
//! Crovax. If you don't, remove a +1/+1 counter from Crovax.
//! {B}: Crovax gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrovaxTheCursed
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &remove_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
