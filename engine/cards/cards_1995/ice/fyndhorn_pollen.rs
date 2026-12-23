// Generated from the card store by `just card header`: notes go below the end marker.
//! Fyndhorn Pollen {2}{G}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! All creatures get -1/-0.
//! {1}{G}: All creatures get -1/-0 until end of turn.
// End of the generated card header.
// Phase draft 8887b14cbc0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FyndhornPollen
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
