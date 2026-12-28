// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Wish {3}{W}{W}
//! Sorcery
//!
//! You may reveal an artifact or enchantment card you own from outside the game and put it into
//! your hand. Exile Golden Wish.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenWish
    .abilities(&[Ability::spell().effect(&sequence(&[
        wish(Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT))),
        exile(this()),
    ]))])
    .card();
