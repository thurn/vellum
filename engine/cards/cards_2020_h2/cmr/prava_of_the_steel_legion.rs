// Generated from the card store by `just card header`: notes go below the end marker.
//! Prava of the Steel Legion {2}{W}
//! Legendary Creature — Cat Soldier, 1/4
//!
//! During your turn, creature tokens you control get +1/+4.
//! {3}{W}: Create a 1/1 white Soldier creature token.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 0dde4bfa1a44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Prava of the Steel Legion
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::PravaOfTheSteelLegion
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::ModifyPt(1, 4)],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&SOLDIER]);
