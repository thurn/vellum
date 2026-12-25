// Generated from the card store by `just card header`: notes go below the end marker.
//! Exemplar of Strength {1}{G}
//! Creature — Human Warrior, 4/4
//!
//! When this creature enters, put three -1/-1 counters on target creature you control.
//! Whenever this creature attacks, remove a -1/-1 counter from it. If you do, you gain 1 life.
// End of the generated card header.
// Provisional (unread 2340324a9020, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExemplarOfStrength
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 3)),
        whenever_attacks(&sequence(&[
            remove_counters(this(), CounterKind::MinusOne, 1),
            if_then(Condition::Did, &gain_life(you(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
