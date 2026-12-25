// Generated from the card store by `just card header`: notes go below the end marker.
//! Skilled Battlecarver {1}{R}
//! Creature — Human Warrior, 2/1
//!
//! During your turn, this creature has first strike.
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 64d397a7ebf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkilledBattlecarver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
