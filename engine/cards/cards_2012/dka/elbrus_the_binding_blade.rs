// Generated from the card store by `just card header`: notes go below the end marker.
//! Elbrus, the Binding Blade {7}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! When equipped creature deals combat damage to a player, unattach Elbrus, then transform it.
//! Equip {1}
//!
//! Withengar Unbound
//! Legendary Creature — Demon, 13/13
//!
//! Flying, intimidate, trample (A creature with intimidate can't be blocked except by artifact
//! creatures and/or creatures that share a color with it.)
//! Whenever a player loses the game, put thirteen +1/+1 counters on Withengar Unbound.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = card_with_shape(
    Card::ElbrusTheBindingBlade,
    PrintedShape::ElbrusTheBindingBlade,
    &[
        Printed::ElbrusTheBindingBlade.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
            Ability::triggered(&Trigger::deals_damage(
                Subject::AttachedTo,
                Dealing::Combat,
                DealtTo::Player,
            ))
            .effect(&sequence(&[Effect::Unattach(this()), transform(this())])),
            Ability::equip(mana("{1}")),
        ]),
        Printed::WithengarUnbound
            .keywords(
                Keywords::FLYING
                    .union(Keywords::INTIMIDATE)
                    .union(Keywords::TRAMPLE),
            )
            .abilities(&[
                Ability::triggered(&Trigger::player_loses(Players::EachPlayer)).effect(
                    &Effect::AddCounters {
                        objects: Objects::This,
                        kind: CounterKind::PlusOne,
                        count: Amount::Fixed(13),
                    },
                ),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Elbrus transforms into Withengar when its creature deals combat damage to a player",
    )
    .interaction(&[Card::AirElemental])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::AirElemental,
            Card::ElbrusTheBindingBlade,
        ],
    )
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::activate(P0, Card::ElbrusTheBindingBlade, 2),
        Action::choose(P0, DecisionKind::Attacker, Card::AirElemental),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 15,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::AirElemental,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::ElbrusTheBindingBlade,
            count: 0,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::WithengarUnbound,
            count: 1,
        }),
    ])];
}
