// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Hope {6}{W}{W}
//! Creature — Avatar, 4/9
//!
//! If you have 3 or less life, this spell costs {6} less to cast.
//! Flying
//! This creature can block any number of creatures.
// End of the generated card header.
// Provisional (unread 4e72eb045ed8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfHope
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(6),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(3),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAnyNumber(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
