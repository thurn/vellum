// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Intellect {4}{U}{U}
//! Instant
//!
//! Counter target creature spell. Draw cards equal to that spell's mana value.
// End of the generated card header.
// Provisional (unread f3fa83263fb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingIntellect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            Effect::Draw {
                player: you(),
                count: Amount::ManaValue(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
