// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Offering {1}{W}
//! Instant
//!
//! Destroy target enchantment. You gain life equal to its mana value.
// End of the generated card header.
// Provisional (unread 84ba35049789, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneOffering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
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
