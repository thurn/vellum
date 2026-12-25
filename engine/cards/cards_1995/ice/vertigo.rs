// Generated from the card store by `just card header`: notes go below the end marker.
//! Vertigo {R}
//! Instant
//!
//! Vertigo deals 2 damage to target creature with flying. That creature loses flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread 64c8a6d41d47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vertigo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
