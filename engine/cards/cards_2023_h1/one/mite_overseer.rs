// Generated from the card store by `just card header`: notes go below the end marker.
//! Mite Overseer {3}{W}
//! Creature — Phyrexian Soldier, 4/2
//!
//! First strike
//! During your turn, creature tokens you control get +1/+0 and have first strike.
//! {3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This
//! token can't block." (Players dealt combat damage by it also get a poison counter. {W/P} can be
//! paid with either {W} or 2 life.)
// End of the generated card header.
// Provisional (unread dbae3435dd46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mite Overseer
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::MiteOverseer
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{W/P}{3}"))).effect(&create_tokens(
            you(),
            &PHYREXIAN_MITE,
            1,
        )),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
