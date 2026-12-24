// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Revels {3}{B}
//! Sorcery
//!
//! Spectacle {1}{B} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1c93f5402835, rulings, ui): `just set debt` says what is left to settle.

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
