// Generated from the card store by `just card header`: notes go below the end marker.
//! Tale's End {1}{U}
//! Instant
//!
//! Counter target activated ability, triggered ability, or legendary spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalesEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Supertypes(Supertypes::LEGENDARY),
        ))
        .effect(&counter(target()))])
    .card();
