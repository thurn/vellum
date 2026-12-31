// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Queller {1}{W}{U}
//! Creature — Spirit, 2/3
//!
//! Flash
//! Flying
//! When this creature enters, exile target spell with mana value 4 or less.
//! When this creature leaves the battlefield, the exiled card's owner may cast that card without
//! paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellQueller
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(4)))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&may_cast_free(
            Players::OwnerOf(Objects::ExiledWithThis),
            Objects::ExiledWithThis,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spell Queller exiles Languish of mana value four")
            .interaction(&[Card::Languish])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Languish])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Plains, Card::Island, Card::Island])
            .hand(P1, &[Card::SpellQueller])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Languish),
                Action::cast(P1, Card::SpellQueller),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::SpellQueller,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Languish),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::Languish),
                    count: 0,
                }),
            ]),
        Scenario::new("Spell Queller can't exile Battle Sliver of mana value five")
            .interaction(&[Card::BattleSliver])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::BattleSliver])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Plains, Card::Island, Card::Island])
            .hand(P1, &[Card::SpellQueller])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::BattleSliver),
                Action::cast(P1, Card::SpellQueller),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::SpellQueller,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BattleSliver,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: None,
                    count: 0,
                }),
            ]),
        Scenario::new("Spell Queller dying lets Divination's owner cast it again for free")
            .interaction(&[Card::Divination, Card::Murder])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Divination, Card::Murder])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Plains, Card::Island, Card::Island])
            .hand(P1, &[Card::SpellQueller])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Divination),
                Action::cast(P1, Card::SpellQueller),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: Card::Divination,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SpellQueller),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Murder),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Divination),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::Divination),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::Divination),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 3,
                }),
            ]),
    ];
}
