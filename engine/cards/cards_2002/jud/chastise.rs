// Generated from the card store by `just card header`: notes go below the end marker.
//! Chastise {3}{W}
//! Instant
//!
//! Destroy target attacking creature. You gain life equal to its power.
// End of the generated card header.
// Provisional (unread 326d9ecc55bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Chastise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
