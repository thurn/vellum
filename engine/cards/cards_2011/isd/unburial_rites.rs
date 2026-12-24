// Generated from the card store by `just card header`: notes go below the end marker.
//! Unburial Rites {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
//! Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread c4c554050ccd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnburialRites
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();
