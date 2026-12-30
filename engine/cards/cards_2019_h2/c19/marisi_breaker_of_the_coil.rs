// Generated from the card store by `just card header`: notes go below the end marker.
//! Marisi, Breaker of the Coil {1}{R}{G}{W}
//! Legendary Creature — Cat Warrior, 5/4
//!
//! Your opponents can't cast spells during combat.
//! Whenever a creature you control deals combat damage to a player, goad each creature that player
//! controls. (Until your next turn, those creatures attack each combat if able and attack a player
//! other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MarisiBreakerOfTheCoil
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&goad(permanents_controlled_by(
            &Players::ThatPlayer,
            Filter::Types(Types::CREATURE),
        ))),
    ])
    .card();
