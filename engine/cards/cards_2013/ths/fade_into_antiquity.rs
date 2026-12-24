// Generated from the card store by `just card header`: notes go below the end marker.
//! Fade into Antiquity {2}{G}
//! Sorcery
//!
//! Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (unread bab6920164d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FadeIntoAntiquity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
