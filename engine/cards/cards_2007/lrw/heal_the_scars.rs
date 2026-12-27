// Generated from the card store by `just card header`: notes go below the end marker.
//! Heal the Scars {3}{G}
//! Instant
//!
//! Regenerate target creature. You gain life equal to that creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealTheScars
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            regenerate(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
