// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifelace {G}
//! Instant
//!
//! Target spell or permanent becomes green. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Provisional (unread 8bd6faf5c3be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifelace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::GREEN)],
            Duration::Indefinite,
        ))])
    .card();
