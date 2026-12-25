// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant Ship {U}
//! Creature — Human, 0/2
//!
//! This creature can't attack unless defending player controls an Island.
//! Whenever this creature attacks and isn't blocked, you gain 2 life.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (unread d9b406c0d4d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantShip
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();
