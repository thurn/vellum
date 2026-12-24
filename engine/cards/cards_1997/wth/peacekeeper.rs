// Generated from the card store by `just card header`: notes go below the end marker.
//! Peacekeeper {2}{W}
//! Creature — Human, 1/1
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1}{W}.
//! Creatures can't attack.
// End of the generated card header.
// Provisional (unread c7600ada9a8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Peacekeeper
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}{W}"))),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Attack {
                    attackers: permanents(Filter::Types(Types::CREATURE)),
                    unless_defender_controls: None,
                },
                when: When::Never,
            }),
        ])
        .card();
