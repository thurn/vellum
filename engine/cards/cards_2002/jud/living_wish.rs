// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Wish {1}{G}
//! Sorcery
//!
//! You may reveal a creature or land card you own from outside the game and put it into your hand.
//! Exile Living Wish.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingWish
    .abilities(&[Ability::spell().effect(&sequence(&[
        wish(Filter::Types(Types::CREATURE.union(Types::LAND))),
        exile(this()),
    ]))])
    .card();
