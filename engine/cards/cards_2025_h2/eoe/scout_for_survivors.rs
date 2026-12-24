// Generated from the card store by `just card header`: notes go below the end marker.
//! Scout for Survivors {2}{W}
//! Sorcery
//!
//! Return up to three target creature cards with total mana value 3 or less from your graveyard to
//! the battlefield. Put a +1/+1 counter on each of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Up to three target creature cards with total mana value 3 or less from your graveyard."
const SURVIVORS: TargetSpec = TargetSpec::up_to(
    3,
    TargetKind::GraveyardCard,
    Filter::All(&[creature(), yours()]),
)
.total_at_most(Stat::ManaValue, &Amount::Fixed(3));

pub static CARD: CardDef = Printed::ScoutForSurvivors
    .abilities(&[Ability::spell().target(&SURVIVORS).effect(&sequence(&[
        return_to_battlefield(target()),
        add_counters(those(), CounterKind::PlusOne, 1),
    ]))])
    .card();
