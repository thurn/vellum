// Generated from the card store by `just card header`: notes go below the end marker.
//! Consul's Lieutenant {W}{W}
//! Creature — Human Soldier, 2/1
//!
//! First strike
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! Whenever this creature attacks, if it's renowned, other attacking creatures you control get
//! +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsulsLieutenant
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::renown(1),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Renowned(Objects::This))
            .effect(&modify(
                Objects::Other(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Attacking,
                ]))),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIEUTENANT: &str = Card::ConsulsLieutenant;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Renowned by its first attack, it pumps the Bear on its next one and not itself.
        Scenario::new("A renowned Consul's Lieutenant pumps the other attackers")
            .battlefield(P0, &[LIEUTENANT, BEAR])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LIEUTENANT),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.pt(LIEUTENANT, 3, 2),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LIEUTENANT),
                ME.attacks_with(BEAR),
                stack(1),
                Resolve,
                ME.pt(BEAR, 3, 3),
                ME.pt(LIEUTENANT, 3, 2),
            ]),
        Scenario::new("A Consul's Lieutenant that is not renowned pumps nothing")
            .battlefield(P0, &[LIEUTENANT, BEAR])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LIEUTENANT),
                ME.attacks_with(BEAR),
                stack(0),
                ME.pt(BEAR, 2, 2),
            ]),
        // By CR 603.4 and CR 608.2h, the intervening-if recheck uses last known information when
        // the renowned Lieutenant leaves the battlefield before its attack trigger resolves.
        Scenario::new("A renowned Consul's Lieutenant killed under its trigger still pumps")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[LIEUTENANT, BEAR])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(LIEUTENANT),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.pt(LIEUTENANT, 3, 2),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(LIEUTENANT),
                ME.attacks_with(BEAR),
                stack(1),
                THEM.casts(Card::LightningBolt),
                THEM.targets(LIEUTENANT),
                Resolve,
                ME.has(Zone::Graveyard, LIEUTENANT, 1),
                ME.pt(BEAR, 3, 3),
            ]),
    ];
}
