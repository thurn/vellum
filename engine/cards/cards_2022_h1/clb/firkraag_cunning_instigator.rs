// Generated from the card store by `just card header`: notes go below the end marker.
//! Firkraag, Cunning Instigator {3}{U}{R}
//! Legendary Creature — Dragon, 3/3
//!
//! Flying, haste
//! Whenever one or more Dragons you control attack an opponent, goad target creature that player
//! controls.
//! Whenever a creature deals combat damage to one of your opponents, if that creature had to attack
//! this combat, you put a +1/+1 counter on Firkraag and you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirkraagCunningInstigator
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Dragon),
                    Declared::at_least(1).at_player(),
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::ThatPlayer),
            ]),
        ))
        .effect(&goad(target())),
        Ability::triggered(
            &Trigger::deals_damage(
                vellum_card::Subject::A(creature()),
                vellum_card::Dealing::Combat,
                vellum_card::DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .only_if(&Condition::HadToAttackThisCombat(Objects::TriggeredOn))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .card();
