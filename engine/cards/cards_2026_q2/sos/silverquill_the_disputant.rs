// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill, the Disputant {2}{W}{B}
//! Legendary Creature — Elder Dragon, 4/4
//!
//! Flying, vigilance
//! Each instant and sorcery spell you cast has casualty 1. (As you cast that spell, you may
//! sacrifice a creature with power 1 or greater. When you do, copy the spell and you may choose new
//! targets for the copy.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillTheDisputant
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&RuleChange::spells_have_casualty(
        instant_or_sorcery(),
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SILVERQUILL: &str = Card::SilverquillTheDisputant;

    pub const SCENARIOS: &[Scenario] = &[
        // Each copy and each original takes 3 from the opponent.
        Scenario::new("A creature sacrificed for the casualty Silverquill gives copies an instant")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SILVERQUILL, Prop::Vanilla, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Card::LightningBolt,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                stack(2),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                stack(1),
                Resolve,
                THEM.life(14),
                ME.controls(SILVERQUILL, 1),
            ]),
        Scenario::new("A spell cast without paying for the given casualty is not copied")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SILVERQUILL, Prop::Vanilla, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(17),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Casualty from Silverquill copies Chaplain's Blessing for 5 more life")
            .interaction(&[Card::ChaplainsBlessing, Card::Squire])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[Card::SilverquillTheDisputant, Card::Squire, Card::Plains],
            )
            .hand(P0, &[Card::ChaplainsBlessing])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::Cast {
                    player: P0,
                    card: Card::ChaplainsBlessing,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Action::choose(P0, DecisionKind::ChooseObject, Card::Squire),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 30,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Squire),
                    count: 1,
                }),
            ]),
    ];
}
