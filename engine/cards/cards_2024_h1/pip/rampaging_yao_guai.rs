// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Yao Guai {X}{G}{G}{G}
//! Creature — Bear Mutant, 2/2
//!
//! Vigilance, trample
//! This creature enters with X +1/+1 counters on it.
//! When this creature enters, destroy any number of target artifacts and/or enchantments with total
//! mana value X or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingYaoGuai
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                )
                .total_at_most(Stat::ManaValue, &Amount::X),
            )
            .effect(&destroy(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUAI: &str = Card::RampagingYaoGuai;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rampaging Yao Guai destroys artifacts with total mana value X or less")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .battlefield(
                    P1,
                    &[Card::SolRing, Card::MindStone, Card::ChromaticLantern],
                )
                .hand(P0, &[GUAI])
                .interaction(&[Card::SolRing, Card::MindStone, Card::ChromaticLantern])
                .actions(&[
                    ME.casts(GUAI),
                    ME.x(3),
                    Resolve,
                    ME.deciding(DecisionKind::TargetCount, 3),
                    ME.target_count(2),
                    ME.targets(Card::SolRing),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::SolRing, 1),
                    THEM.has(Zone::Graveyard, Card::MindStone, 1),
                    THEM.controls(Card::ChromaticLantern, 1),
                ]),
        ];
}
