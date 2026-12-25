// Generated from the card store by `just card header`: notes go below the end marker.
//! Purelace {W}
//! Instant
//!
//! Target spell or permanent becomes white. (Mana symbols on that permanent remain unchanged.)
// End of the generated card header.
// Provisional (unread 2606092eb2df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Purelace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::WHITE)],
            Duration::Indefinite,
        ))])
    .card();
