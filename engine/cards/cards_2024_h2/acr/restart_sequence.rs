// Generated from the card store by `just card header`: notes go below the end marker.
//! Restart Sequence {3}{B}
//! Sorcery
//!
//! Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestartSequence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{B}"),
    )])
    .card();
