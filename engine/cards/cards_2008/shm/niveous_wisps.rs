// Generated from the card store by `just card header`: notes go below the end marker.
//! Niveous Wisps {W}
//! Instant
//!
//! Target creature becomes white until end of turn. Tap that creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 2097a95ec155, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiveousWisps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetColors(Colors::WHITE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(target()),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
