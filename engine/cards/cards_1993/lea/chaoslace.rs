// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaoslace {R}
//! Instant
//!
//! Target spell or permanent becomes red. (Its mana symbols remain unchanged.)
// End of the generated card header.
// Provisional (unread 381dc5e01cf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chaoslace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::RED)],
            Duration::Indefinite,
        ))])
    .card();
