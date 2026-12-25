// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Reckoning {B}
//! Instant
//!
//! Exile target colorless creature. You gain life equal to its power.
// End of the generated card header.
// Provisional (unread 79ca832ce44e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalReckoning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colorless]),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
