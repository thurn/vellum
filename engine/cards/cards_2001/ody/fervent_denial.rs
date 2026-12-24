// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Denial {3}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 979200c33929, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}{U}"),
        parts: &[],
    }])
    .card();
