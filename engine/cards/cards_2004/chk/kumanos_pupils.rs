// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumano's Pupils {4}{R}
//! Creature — Human Shaman, 3/3
//!
//! If a creature dealt damage by this creature this turn would die, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature this creature dealt damage to this turn.
const BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByThisThisTurn]);

pub static CARD: CardDef = Printed::KumanosPupils
    .abilities(&[Ability::replacing(&Replacement::dies_to(
        &BURNED,
        Zone::Exile,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kumano's Pupils under Humility exiles nothing")
            .interaction(&[Card::Humility, Card::AggressiveUrge, Card::SilvercoatLion])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Humility,
                    Card::KumanosPupils,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::AggressiveUrge])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, Card::AggressiveUrge),
                Action::choose(P0, DecisionKind::Target, Card::KumanosPupils),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, Card::SilvercoatLion),
                Action::choose(P0, DecisionKind::Blocker, Card::KumanosPupils),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AggressiveUrge),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::KumanosPupils,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::KumanosPupils,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::SilvercoatLion,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::SilvercoatLion),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::SilvercoatLion),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
            ]),
        Scenario::new("A creature Kumano's Pupils damaged is exiled instead of dying to Terminate")
            .interaction(&[Card::PillarfieldOx, Card::Terminate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::KumanosPupils, Card::Swamp, Card::Mountain])
            .hand(P0, &[Card::Terminate])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::PillarfieldOx])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Attacker, Card::PillarfieldOx),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Blocker, Card::KumanosPupils),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, Card::Terminate),
                Action::choose(P0, DecisionKind::Target, Card::PillarfieldOx),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::PillarfieldOx,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Terminate),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::PillarfieldOx),
                    count: 0,
                }),
            ]),
        Scenario::new("A creature that left and returned is no longer one Kumano's Pupils damaged")
            .interaction(&[Card::PillarfieldOx, Card::Unsummon, Card::Terminate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::KumanosPupils,
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Unsummon, Card::Terminate])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::PillarfieldOx,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Attacker, Card::PillarfieldOx),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Blocker, Card::KumanosPupils),
                Action::pass(P0),
                Action::cast(P0, Card::Unsummon),
                Action::choose(P0, DecisionKind::Target, Card::PillarfieldOx),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P1, Card::PillarfieldOx),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, Card::Terminate),
                Action::choose(P0, DecisionKind::Target, Card::PillarfieldOx),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::PillarfieldOx,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::KumanosPupils,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::KumanosPupils,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Unsummon),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Terminate),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::PillarfieldOx),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::PillarfieldOx),
                    count: 1,
                }),
            ]),
    ];
}
