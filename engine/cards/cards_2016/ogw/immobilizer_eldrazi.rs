// Generated from the card store by `just card header`: notes go below the end marker.
//! Immobilizer Eldrazi {1}{R}
//! Creature — Eldrazi Drone, 2/1
//!
//! Devoid (This card has no color.)
//! {2}{C}: Each creature with toughness greater than its power can't block this turn. ({C}
//! represents colorless mana.)
// End of the generated card header.
// Provisional (unread 078584cb16c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmobilizerEldrazi
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{C}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Stat {
                        stat: Stat::Toughness,
                        cmp: Comparison::MoreThan,
                        value: StatValue::OwnPower,
                    },
                ]))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
