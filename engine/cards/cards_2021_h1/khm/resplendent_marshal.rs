// Generated from the card store by `just card header`: notes go below the end marker.
//! Resplendent Marshal {1}{W}{W}
//! Creature — Angel Warrior, 3/3
//!
//! Flying
//! When this creature enters or dies, you may exile another creature card from your graveyard. When
//! you do, put a +1/+1 counter on each creature you control other than this creature that shares a
//! creature type with the exiled card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_ANOTHER: Effect = sequence(&[
    may_choose(
        you(),
        Objects::Other(&cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::CREATURE),
        )),
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile(those()),
    reflexive_carrying_objects(Condition::Did, 2, &Objects::Those),
]);

pub static CARD: CardDef = Printed::ResplendentMarshal
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&EXILE_ANOTHER),
        Ability::triggered(&Trigger::DIES)
            .effect(&EXILE_ANOTHER)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::SharesCreatureTypeWithObjects(&Objects::Carried),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
