// Generated from the card store by `just card header`: notes go below the end marker.
//! Snag {3}{G}
//! Instant
//!
//! You may discard a Forest card rather than pay this spell's mana cost.
//! Prevent all combat damage that would be dealt by unblocked creatures this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Snag
    .abilities(&[Ability::spell().effect(&prevent_all_combat_damage(
        permanents(Filter::All(&[creature(), Filter::Unblocked])),
        PreventSide::By,
    ))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::discard(Filter::Subtype(Subtype::Forest))],
    )])
    .card();
