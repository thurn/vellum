// Generated from the card store by `just card header`: notes go below the end marker.
//! Patch Up {2}{W}
//! Sorcery
//!
//! Return up to three target creature cards with total mana value 3 or less from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Up to three target creature cards with total mana value 3 or less from your graveyard."
const PATIENTS: TargetSpec = TargetSpec::up_to(
    3,
    TargetKind::GraveyardCard,
    Filter::All(&[creature(), yours()]),
)
.total_at_most(Stat::ManaValue, &Amount::Fixed(3));

pub static CARD: CardDef = Printed::PatchUp
    .abilities(&[Ability::spell()
        .target(&PATIENTS)
        .effect(&return_to_battlefield(target()))])
    .card();
