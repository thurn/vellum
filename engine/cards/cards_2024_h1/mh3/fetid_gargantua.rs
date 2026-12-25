// Generated from the card store by `just card header`: notes go below the end marker.
//! Fetid Gargantua {4}{B}
//! Creature — Horror, 4/4
//!
//! {2}{B}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Whenever one or more +1/+1 counters are put on this creature, you may draw two cards. If you do,
//! you lose 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FetidGargantua
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&Effect::Adapt(2)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&sequence(&[
            may(you(), &draw(you(), 2)),
            if_then(Condition::Did, &lose_life(you(), 2)),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();
