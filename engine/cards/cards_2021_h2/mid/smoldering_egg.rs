// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Egg {1}{R}
//! Creature — Dragon Egg, 0/4
//!
//! Defender
//! Whenever you cast an instant or sorcery spell, put a number of ember counters on this creature
//! equal to the amount of mana spent to cast that spell. Then if this creature has seven or more
//! ember counters on it, remove them and transform this creature.
//!
//! Ashmouth Dragon
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The ember counters on the Egg.
const EMBERS: Amount = Amount::Counters(Objects::This, CounterKind::Ember);

pub static CARD: CardDef = card_with_shape(
    Card::SmolderingEgg,
    PrintedShape::SmolderingEgg,
    &[
        Printed::SmolderingEgg
            .keywords(Keywords::DEFENDER)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                    &sequence(&[
                        Effect::AddCounters {
                            objects: this(),
                            kind: CounterKind::Ember,
                            count: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        },
                        if_then(
                            Condition::Compare(EMBERS, Comparison::AtLeast, Amount::Fixed(7)),
                            &sequence(&[
                                Effect::Counters(CounterEffect::RemoveCounters {
                                    objects: this(),
                                    kind: Some(CounterKind::Ember),
                                    count: EMBERS,
                                    up_to: false,
                                }),
                                transform(this()),
                            ]),
                        ),
                    ]),
                ),
            ]),
        Printed::AshmouthDragon
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                    .target(&TargetSpec::any_target())
                    .effect(&Effect::DealDamage {
                        to: Recipients::target(vellum_card::SpecIx::new(0)),
                        amount: Amount::Fixed(2),
                    }),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EGG: &str = Card::SmolderingEgg;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The seventh ember turns the Egg into Ashmouth Dragon")
                .permanents(P0, &[Permanent::new(EGG).counters(CounterKind::Ember, 6)])
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .hand(P0, &[Prop::UntargetedSpell])
                .actions(&[
                    ME.casts(Prop::UntargetedSpell),
                    Resolve,
                    ME.pt("Ashmouth Dragon", 4, 4),
                    ME.counters("Ashmouth Dragon", CounterKind::Ember, 0),
                ]),
        ];
}
