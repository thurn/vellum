// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul-Scar Mage {R}
//! Creature — Human Wizard, 1/2
//!
//! Prowess
//! If a source you control would deal noncombat damage to a creature an opponent controls, put that
//! many -1/-1 counters on that creature instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulScarMage
    .abilities(&[
        Ability::prowess(),
        Ability::replacing(&Replacement::damage_as_counters(
            &DamageMatch {
                source: Filter::Whose(&Players::You),
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])))),
                combat: Some(false),
            },
            CounterKind::MinusOne,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("A creature Magma Spray damages under Soul-Scar Mage is exiled though the damage was counters").interaction(&[Card::MagmaSpray])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::SoulScarMage, Card::Mountain])
    .hand(P0, &[Card::MagmaSpray])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::GrizzlyBears])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::MagmaSpray),
        Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: Card::SoulScarMage, count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::MagmaSpray), count: 1 }),
        Action::assert(Assertion::Controls { player: P1, card: Card::GrizzlyBears, count: 0 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::SoulScarMage, token: false, power: 2, toughness: 3 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Card::GrizzlyBears), count: 0 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some(Card::GrizzlyBears), count: 1 }),
    ]),
Scenario::new("A creature Incendiary Flow damages under Soul-Scar Mage dies, because no damage was dealt to it").interaction(&[Card::IncendiaryFlow, Card::HillGiant])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::SoulScarMage])
    .hand(P0, &[Card::IncendiaryFlow])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::HillGiant])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::IncendiaryFlow),
        Action::choose(P0, DecisionKind::Target, Card::HillGiant),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: Card::SoulScarMage, count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::IncendiaryFlow), count: 1 }),
        Action::assert(Assertion::Controls { player: P1, card: Card::HillGiant, count: 0 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::SoulScarMage, token: false, power: 2, toughness: 3 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Card::HillGiant), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some(Card::HillGiant), count: 0 }),
    ]),
    ];
}
