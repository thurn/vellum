// Generated from the card store by `just card header`: notes go below the end marker.
//! Bash to Bits {3}{R}
//! Instant
//!
//! Destroy target artifact.
//! Flashback {4}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 7e79ebf702fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BashToBits
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}{R}"),
        parts: &[],
    }])
    .card();
