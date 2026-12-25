// Generated from the card store by `just card header`: notes go below the end marker.
//! Penregon Strongbull {2}{R}
//! Creature — Minotaur, 2/3
//!
//! {1}, Sacrifice an artifact: This creature gets +1/+1 until end of turn and deals 1 damage to
//! each opponent.
// End of the generated card header.
// Provisional (unread 1eec44f40122, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PenregonStrongbull
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&sequence(&[
        modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
