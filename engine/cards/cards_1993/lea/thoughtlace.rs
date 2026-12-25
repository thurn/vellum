// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtlace {U}
//! Instant
//!
//! Target spell or permanent becomes blue. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Provisional (unread 35c5c0389b76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtlace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::BLUE)],
            Duration::Indefinite,
        ))])
    .card();
