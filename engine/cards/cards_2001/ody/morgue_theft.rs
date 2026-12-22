// Generated from the card store by `just card header`: notes go below the end marker.
//! Morgue Theft {1}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
//! Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft a44ab7730bb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorgueTheft
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{B}"),
        parts: &[],
    }])
    .card();
