// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Sear {2}{R}
//! Instant
//!
//! Soul Sear deals 5 damage to target creature or planeswalker. That permanent loses indestructible
//! until end of turn.
// End of the generated card header.
// Provisional (unread e0e31e60de4d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();
