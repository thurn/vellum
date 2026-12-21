// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironroot Warlord {1}{G}{W}
//! Creature — Treefolk Soldier, */5
//!
//! Ironroot Warlord's power is equal to the number of creatures you control.
//! {3}{G}{W}: Create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft 8e37eb952ac2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ironroot Warlord
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::IronrootWarlord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        Ability::activated(Cost::mana(mana("{3}{G}{W}"))).effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
