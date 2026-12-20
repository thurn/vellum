// Generated from the card store by `just card header`: notes go below the end marker.
//! Behind the Scenes {2}{B}
//! Enchantment
//!
//! Creatures you control have skulk. (They can't be blocked by creatures with greater power.)
//! {4}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft a3e151257b79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BehindTheScenes
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SKULK)],
        }),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
