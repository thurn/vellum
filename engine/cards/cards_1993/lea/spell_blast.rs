// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Blast {X}{U}
//! Instant
//!
//! Counter target spell with mana value X. (For example, if that spell's mana cost is {3}{U}{U}, X
//! is 5.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_is_x()))
        .effect(&counter(target()))])
    .card();
