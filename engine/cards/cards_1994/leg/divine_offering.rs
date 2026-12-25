// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Offering {1}{W}
//! Instant
//!
//! Destroy target artifact. You gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread e1d1ec493d37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineOffering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
