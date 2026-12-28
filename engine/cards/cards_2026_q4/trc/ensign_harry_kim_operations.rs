// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensign Harry Kim, Operations {1}{W}
//! Legendary Creature — Human Officer, 1/2
//!
//! Whenever another creature you control enters, if it has greater power than Ensign Kim, put a
//! +1/+1 counter on Ensign Kim.
//! {2}, Remove two +1/+1 counters from among creatures you control: Draw a card.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

const GREATER_POWER: Condition = Condition::Compare(
    Amount::Power(Objects::TriggeredOn),
    Comparison::MoreThan,
    Amount::Power(Objects::This),
);

pub static CARD: CardDef = Printed::EnsignHarryKimOperations
    .abilities(&[
        Ability::triggered(&ANOTHER_ENTERS)
            .only_if(&GREATER_POWER)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove_counters_among(
                CounterKind::PlusOne,
                2,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ensign Kim grows only for a creature with greater power")
                .hand(P0, &[Prop::ColorlessCreature, Prop::GreenWhiteCreature])
                .battlefield(
                    P0,
                    &[Card::EnsignHarryKimOperations, Card::Forest, Card::Plains],
                )
                .actions(&[
                    ME.casts(Prop::ColorlessCreature),
                    Resolve,
                    ME.counters(Card::EnsignHarryKimOperations, CounterKind::PlusOne, 0),
                    ME.casts(Prop::GreenWhiteCreature),
                    Resolve,
                    Resolve,
                    ME.counters(Card::EnsignHarryKimOperations, CounterKind::PlusOne, 1),
                ]),
        ];
}
