// Generated from the card store by `just card header`: notes go below the end marker.
//! Comparative Analysis {3}{U}
//! Instant
//!
//! Surge {2}{U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Target player draws two cards.
// End of the generated card header.
// Provisional (unread a6deaf5833a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComparativeAnalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 2))])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{2}{U}"))])
    .card();
