// Generated from the card store by `just card header`: notes go below the end marker.
//! Drey Keeper {3}{B}{G}
//! Creature — Elf Druid, 2/2
//!
//! When this creature enters, create two 1/1 green Squirrel creature tokens.
//! {3}{B}: Squirrels you control get +1/+0 and gain menace until end of turn.
// End of the generated card header.
// Phase draft 6c2070ef6ec7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Drey Keeper
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::DreyKeeper
    .abilities(&[
        when_enters(&create_tokens(you(), &SQUIRREL, 2)),
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);
