// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Faith {3}{W}{W}
//! Creature — Phyrexian Human, 5/5
//!
//! Vigilance
//! As an additional cost to cast white permanent spells, you may pay 2 life. Those spells cost {W}
//! less to cast if you paid life this way. This effect reduces only the amount of white mana you
//! pay.
//! Whenever you cast a white permanent spell, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Defiler of Faith
static SOLDIER: CardDef = Token::SoldierToken.card();

const WHITE_PERMANENT: Filter = Filter::All(&[
    Filter::Colors(Colors::WHITE),
    Filter::Types(Types::PERMANENT),
]);

pub static CARD: CardDef =
    Printed::DefilerOfFaith
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::LifeForLess {
                    spells: WHITE_PERMANENT,
                    color: ManaColor::White,
                },
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::casts(Players::You, WHITE_PERMANENT))
                .effect(&create_tokens(you(), &SOLDIER, 1)),
        ])
        .card()
        .creating(&[&SOLDIER]);
