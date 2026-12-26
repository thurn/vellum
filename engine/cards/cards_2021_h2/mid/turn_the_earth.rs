// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn the Earth {G}
//! Instant
//!
//! Choose up to three target cards in graveyards. The owners of those cards shuffle them into their
//! libraries. You gain 2 life.
//! Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnTheEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&sequence(&[
            shuffle_into(Players::OwnerOf(target()), target()),
            gain_life(you(), 2),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();
