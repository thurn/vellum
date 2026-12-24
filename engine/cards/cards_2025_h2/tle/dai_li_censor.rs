// Generated from the card store by `just card header`: notes go below the end marker.
//! Dai Li Censor {1}{B}
//! Creature — Human Soldier Advisor, 2/1
//!
//! {1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once
//! each turn.
// End of the generated card header.
// Provisional (unread 9c3eba582a8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaiLiCensor
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .once_each_turn()
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
