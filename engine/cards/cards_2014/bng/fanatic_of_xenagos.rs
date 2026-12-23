// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatic of Xenagos {1}{R}{G}
//! Creature — Centaur Warrior, 3/3
//!
//! Trample
//! Tribute 1 (As this creature enters, an opponent of your choice may put a +1/+1 counter on it.)
//! When this creature enters, if tribute wasn't paid, it gets +1/+1 and gains haste until end of
//! turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticOfXenagos
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::tribute(1),
        when_enters(&modify(
            Objects::This,
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))
        .only_if(&Condition::TributeNotPaid),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::PermanentState;

    const FANATIC: &str = Card::FanaticOfXenagos;
    const LANDS: &[&str] = &[Card::Mountain, Card::Forest, Card::Forest];

    const fn fanatic_state(size: i16, keywords: Keywords) -> Action {
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(FANATIC),
                index: 0,
            },
            state: PermanentState {
                colors: Colors::RED.union(Colors::GREEN),
                types: Types::CREATURE,
                subtypes: Subtypes::of(&[Subtype::Centaur, Subtype::Warrior]),
                all_creature_types: false,
                keywords,
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((size, size)),
            },
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fanatic of Xenagos enters as a 4/4 without haste when tribute is paid")
            .hand(P0, &[FANATIC])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(FANATIC),
                Resolve,
                THEM.yes(),
                ME.counters(FANATIC, CounterKind::PlusOne, 1),
                fanatic_state(4, Keywords::TRAMPLE),
                stack(0),
            ]),
        Scenario::new("Fanatic of Xenagos gets +1/+1 and haste for one turn without tribute")
            .hand(P0, &[FANATIC])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(FANATIC),
                Resolve,
                THEM.no(),
                ME.counters(FANATIC, CounterKind::PlusOne, 0),
                ME.pt(FANATIC, 3, 3),
                Resolve,
                fanatic_state(4, Keywords::TRAMPLE.union(Keywords::HASTE)),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FANATIC),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
                advance_to(2, TurnStep::Upkeep),
                fanatic_state(3, Keywords::TRAMPLE),
            ]),
        Scenario::new("Fanatic of Xenagos's trigger resolves after the Fanatic is destroyed")
            .interaction(&[Card::GetLost])
            .hand(P0, &[FANATIC])
            .battlefield(P0, LANDS)
            .hand(P1, &[Card::GetLost])
            .battlefield(P1, &[Card::Plains; 2])
            .actions(&[
                ME.casts(FANATIC),
                Resolve,
                THEM.no(),
                stack(1),
                THEM.casts(Card::GetLost),
                Resolve,
                ME.has(Zone::Graveyard, FANATIC, 1),
                stack(0),
                ME.controls(FANATIC, 0),
            ]),
    ];
}
