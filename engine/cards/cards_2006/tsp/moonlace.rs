// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlace {U}
//! Instant
//!
//! Target spell or permanent becomes colorless.
// End of the generated card header.
// Provisional (unread bf6e9e46a69a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moonlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::NONE)],
            Duration::Indefinite,
        ))])
    .card();
