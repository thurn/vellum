// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Scaleguard {4}{W}
//! Creature — Human Soldier, 2/3
//!
//! When this creature enters, bolster 2. (Choose a creature with the least toughness among
//! creatures you control and put two +1/+1 counters on it.)
//! Whenever a creature you control with a +1/+1 counter on it attacks, tap target creature
//! defending player controls.
// End of the generated card header.
// Provisional (unread 3aecec9a3d83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::EliteScaleguard
    .abilities(&[
        when_enters(&bolster(2)),
        Ability::triggered(&TRIGGER_0)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&Effect::Tap(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
