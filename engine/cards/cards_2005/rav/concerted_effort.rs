// Generated from the card store by `just card header`: notes go below the end marker.
//! Concerted Effort {2}{W}{W}
//! Enchantment
//!
//! At the beginning of each upkeep, creatures you control gain flying until end of turn if a
//! creature you control has flying. The same is true for fear, first strike, double strike,
//! landwalk, protection, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// What the card names besides protection.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FEAR)
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::ANY_LANDWALK)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::ConcertedEffort
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&modify(
            permanents(YOUR_CREATURES),
            &[
                Modification::BorrowKeywords {
                    keywords: NAMED,
                    from: &LentFrom::Battlefield(YOUR_CREATURES),
                },
                Modification::BorrowProtection(&LentFrom::Battlefield(YOUR_CREATURES)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EFFORT: &str = Card::ConcertedEffort;
    const BOA: &str = Card::RiverBoa;
    const BOOTS: &str = Card::TrailblazersBoots;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: the creatures keep islandwalk when the creature that had it leaves. The
        // Boa has no vigilance to lend, so what attacks taps.
        Scenario::new("creatures keep a landwalk after the creature that had it has left")
            .interaction(&[BOA])
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[EFFORT, BOA, BEARS])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .hand(P1, &[Prop::Removal])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(BOA),
                ME.has(Zone::Hand, BOA, 1),
                ME.attacks_with(BEARS),
                ME.tapped(BEARS, 1),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        // Landwalk is any landwalk: the Boots give nonbasic landwalk, which no keyword names.
        Scenario::new("creatures gain a nonbasic landwalk from the creature with the Boots")
            .interaction(&[BOOTS])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    EFFORT,
                    BOOTS,
                    BEARS,
                    Prop::GreenWhiteCreature,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::NonbasicLand, Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(BOOTS, 1),
                ME.targets(BEARS),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
