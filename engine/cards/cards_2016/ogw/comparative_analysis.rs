// Generated from the card store by `just card header`: notes go below the end marker.
//! Comparative Analysis {3}{U}
//! Instant
//!
//! Surge {2}{U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Target player draws two cards.
// End of the generated card header.
// Phase draft a6deaf5833a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComparativeAnalysis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 2))])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{2}{U}"))])
    .card();
