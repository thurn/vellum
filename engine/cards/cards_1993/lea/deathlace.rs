// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathlace {B}
//! Instant
//!
//! Target spell or permanent becomes black. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Provisional (unread c51d7755d715, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deathlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::BLACK)],
            Duration::Indefinite,
        ))])
    .card();
