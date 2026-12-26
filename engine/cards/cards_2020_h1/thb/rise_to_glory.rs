// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise to Glory {3}{W}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Return target creature card from your graveyard to the battlefield.
//! • Return target Aura card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseToGlory
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
    ))])
    .card();
