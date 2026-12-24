// Generated from the card store by `just card header`: notes go below the end marker.
//! Fevered Convulsions {B}{B}
//! Enchantment
//!
//! {2}{B}{B}: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 35845c691474, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeveredConvulsions
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}{B}")))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
