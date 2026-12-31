// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Spawn {5}{W}{U}{B}{R}{G}
//! Creature — Avatar, 10/10
//!
//! If this creature would enter and it wasn't cast or no mana was spent to cast it, exile it
//! instead.
//! Vigilance, trample, lifelink
//! When this creature leaves the battlefield, exile the top ten cards of your library. You may cast
//! any number of spells with total mana value 10 or less from among them without paying their mana
//! costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalSpawn
    .keywords(
        Keywords::LIFELINK
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::replacing(&Replacement::this_instead_if_unpaid(Zone::Exile)),
        Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
            exile(top_of_library(&Players::You, 10)),
            may_cast_up_to_total(you(), those(), &CastTerms::FREE, CastBudget::ANY_NUMBER, 10),
        ])),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Primeval Spawn cast at Helm of Awakening's discount still enters")
            .interaction(&[Card::HelmOfAwakening])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::HelmOfAwakening,
                ],
            )
            .hand(P0, &[Card::PrimevalSpawn])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::PrimevalSpawn),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::PrimevalSpawn,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::PrimevalSpawn),
                    count: 0,
                }),
            ]),
        Scenario::new("Zombify returning Primeval Spawn has it exiled instead")
            .interaction(&[Card::Zombify])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Zombify])
            .graveyard(P0, &[Card::PrimevalSpawn])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Zombify),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::PrimevalSpawn,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::PrimevalSpawn),
                    count: 1,
                }),
            ]),
    ];
}
