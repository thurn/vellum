// Generated from the card store by `just card header`: notes go below the end marker.
//! Bident of Thassa {2}{U}{U}
//! Legendary Enchantment Artifact
//!
//! Whenever a creature you control deals combat damage to a player, you may draw a card.
//! {1}{U}, {T}: Creatures your opponents control attack this turn if able.
// End of the generated card header.
// Provisional (unread 3ef59adab719, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BidentOfThassa
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &draw(you(), 1))),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP])).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
