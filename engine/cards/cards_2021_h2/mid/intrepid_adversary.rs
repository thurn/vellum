// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Adversary {1}{W}
//! Creature — Human Scout, 3/1
//!
//! Lifelink
//! When this creature enters, you may pay {1}{W} any number of times. When you pay this cost one or
//! more times, put that many valor counters on this creature.
//! Creatures you control get +1/+1 for each valor counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidAdversary
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_any_times(you(), mana("{1}{W}")),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::AddCounters {
            objects: Objects::This,
            kind: CounterKind::Valor,
            count: Amount::Carried,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Valor),
                &Amount::Counters(Objects::This, CounterKind::Valor),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADVERSARY: &str = Card::IntrepidAdversary;

    pub const SCENARIOS: &[Scenario] = &[
        // Six Plains pay for the spell and the cost twice, and then there is nothing to ask.
        Scenario::new("paying twice gives two valor counters")
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P0, &[ADVERSARY])
            .actions(&[
                ME.casts(ADVERSARY),
                Resolve,
                Resolve,
                ME.yes(),
                ME.yes(),
                Resolve,
                ME.counters(ADVERSARY, CounterKind::Valor, 2),
                ME.pt(ADVERSARY, 5, 3),
            ]),
        Scenario::new("paying once and declining gives one valor counter")
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P0, &[ADVERSARY])
            .actions(&[
                ME.casts(ADVERSARY),
                Resolve,
                Resolve,
                ME.yes(),
                ME.no(),
                Resolve,
                ME.counters(ADVERSARY, CounterKind::Valor, 1),
            ]),
    ];
}
