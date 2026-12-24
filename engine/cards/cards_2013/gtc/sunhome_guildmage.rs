// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunhome Guildmage {R}{W}
//! Creature — Human Wizard, 2/2
//!
//! {1}{R}{W}: Creatures you control get +1/+0 until end of turn.
//! {2}{R}{W}: Create a 1/1 red and white Soldier creature token with haste.
// End of the generated card header.
// Provisional (unread 9ade52634075, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sunhome Guildmage
static SOLDIER: CardDef = Token::SoldierTokenWr.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::SunhomeGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}{R}{W}"))).effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
