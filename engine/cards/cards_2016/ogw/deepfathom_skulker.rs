// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepfathom Skulker {5}{U}
//! Creature — Eldrazi, 4/4
//!
//! Devoid (This card has no color.)
//! Whenever a creature you control deals combat damage to a player, you may draw a card.
//! {3}{C}: Target creature can't be blocked this turn. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft 718a98e92eb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::DeepfathomSkulker
    .keywords(Keywords::DEVOID)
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
        Ability::activated(Cost::mana(mana("{3}{C}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
