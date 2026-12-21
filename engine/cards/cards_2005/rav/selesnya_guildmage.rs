// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Guildmage {G/W}{G/W}
//! Creature — Elf Wizard, 2/2
//!
//! {3}{G}: Create a 1/1 green Saproling creature token.
//! {3}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 2e582b2d2b4a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Selesnya Guildmage
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SelesnyaGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SAPROLING]);
