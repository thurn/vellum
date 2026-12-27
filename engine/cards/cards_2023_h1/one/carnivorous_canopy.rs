// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnivorous Canopy {2}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or creature with flying. If that permanent's mana value
//! was 3 or less, proliferate. (Choose any number of permanents and/or players, then give each
//! another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnivorousCanopy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                // Read of the target, not of `those()`: an indestructible one stays.
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(3),
                ),
                &Effect::Proliferate,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CANOPY: &str = Card::CarnivorousCanopy;
    const CITADEL: &str = Card::DarksteelCitadel;
    const BEAR: &str = Prop::ColorlessCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "An indestructible permanent with mana value 3 or less stays and Canopy proliferates",
        )
        .interaction(&[CITADEL])
        .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
        .permanents(
            P0,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[CITADEL])
        .hand(P0, &[CANOPY])
        .actions(&[
            ME.casts(CANOPY),
            ME.targets(CITADEL),
            Resolve,
            ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
            THEM.controls(CITADEL, 1),
            ME.counters(BEAR, CounterKind::PlusOne, 2),
        ]),
        Scenario::new("A mana-value-4 artifact is destroyed without proliferating")
            .interaction(&[Card::CephalopodSentry])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[Card::CephalopodSentry])
            .hand(P0, &[CANOPY])
            .actions(&[
                ME.casts(CANOPY),
                ME.targets(Card::CephalopodSentry),
                Resolve,
                THEM.controls(Card::CephalopodSentry, 0),
                ME.counters(BEAR, CounterKind::PlusOne, 1),
            ]),
    ];
}
