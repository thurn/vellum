// Generated from the card store by `just card header`: notes go below the end marker.
//! Topple the Statue {2}{W}
//! Instant
//!
//! Tap target permanent. If it's an artifact, destroy it.
//! Draw a card.
// End of the generated card header.
// Provisional (unread fc2e7386caf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ToppleTheStatue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Types(Types::ARTIFACT),
                ),
                &destroy(target()),
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
