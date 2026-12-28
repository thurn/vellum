// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhovanion Rampager {2}{B}
//! Creature — Wolf, 3/2
//!
//! Whenever this creature attacks, you may sacrifice another creature. If you do, put a number of
//! +1/+1 counters on this creature equal to the sacrificed creature's power.
//! When this creature dies, amass Goblins X, where X is this creature's power. (Put X +1/+1
//! counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0
//! black Goblin Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhovanionRampager
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            if_then(
                Condition::Did,
                &Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Power(Objects::Sacrificed),
                },
            ),
        ])),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::Amass {
                player: you(),
                army: crate::tokens::GOBLINS,
                count: Amount::Power(Objects::This),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
