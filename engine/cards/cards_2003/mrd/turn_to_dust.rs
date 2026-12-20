// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn to Dust {G}
//! Instant
//!
//! Destroy target Equipment. Add {G}.
// End of the generated card header.

use crate::prelude::*;

/// Implemented so generated scenarios show a regeneration shield on an Equipment, which no
/// creature-only shield reaches, deciding what a destroy effect takes.
pub static CARD: CardDef = Printed::TurnToDust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&sequence(&[
            destroy(target()),
            add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
        ]))])
    .card();
