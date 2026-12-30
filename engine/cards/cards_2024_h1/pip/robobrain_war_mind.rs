// Generated from the card store by `just card header`: notes go below the end marker.
//! Robobrain War Mind {3}{U}
//! Artifact Creature — Robot, */5
//!
//! Robobrain War Mind's power is equal to the number of cards in your hand.
//! When this creature enters, you get an amount of {E} (energy counters) equal to the number of
//! artifact creatures you control.
//! Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_CREATURES_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::RobobrainWarMind
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&hand_of(&Players::You)))],
        }),
        when_enters(&Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Energy,
            count: ARTIFACT_CREATURES_YOU_CONTROL,
        }),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 3)],
                ),
            ),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
