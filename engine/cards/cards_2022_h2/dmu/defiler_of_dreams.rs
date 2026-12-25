// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Dreams {3}{U}{U}
//! Creature — Phyrexian Sphinx, 4/3
//!
//! Flying
//! As an additional cost to cast blue permanent spells, you may pay 2 life. Those spells cost {U}
//! less to cast if you paid life this way. This effect reduces only the amount of blue mana you
//! pay.
//! Whenever you cast a blue permanent spell, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLUE_PERMANENT: Filter = Filter::All(&[
    Filter::Colors(Colors::BLUE),
    Filter::Types(Types::PERMANENT),
]);

pub static CARD: CardDef = Printed::DefilerOfDreams
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LifeForLess {
                spells: BLUE_PERMANENT,
                color: ManaColor::Blue,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, BLUE_PERMANENT)).effect(&draw(you(), 1)),
    ])
    .card();
