// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Bore {1}{U}
//! Instant
//!
//! You may return an Island you control to its owner's hand rather than pay this spell's mana cost.
//! You may tap or untap target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalBore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::return_to_hand(Filter::Subtype(Subtype::Island))],
    )])
    .card();
