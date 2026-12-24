// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Revels {3}{B}
//! Sorcery
//!
//! Spectacle {1}{B} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Phase draft 1c93f5402835: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadRevels
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{1}{B}"))])
    .card();
