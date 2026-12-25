// Generated from the card store by `just card header`: notes go below the end marker.
//! Éomer of the Riddermark {4}{R}
//! Legendary Creature — Human Knight, 5/4
//!
//! Haste
//! Whenever Éomer attacks, if you control a creature with the greatest power among creatures on the
//! battlefield, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

const ALL_CREATURES: Objects = permanents(creature());

const HAS_THE_GREATEST: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: StatValue::Amount(&Amount::Greatest(Stat::Power, &ALL_CREATURES)),
        },
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::EomerOfTheRiddermark
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &HUMAN_SOLDIER, 1)).only_if(&HAS_THE_GREATEST)
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
