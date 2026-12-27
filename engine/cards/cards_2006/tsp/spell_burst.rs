// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Burst {X}{U}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Counter target spell with mana value X.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellBurst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_is_x()))
        .effect(&counter(target()))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
