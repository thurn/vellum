// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract a Confession {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total
//! mana value 6 or greater from your graveyard.)
//! Each opponent sacrifices a creature of their choice. If evidence was collected, instead each
//! opponent sacrifices a creature with the greatest power among creatures they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with the greatest power among creatures they control".
const STRONGEST: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
]);

pub static CARD: CardDef = Printed::ExtractAConfession
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Evidence),
        &sacrifice_chosen(each_opponent(), STRONGEST, 1),
        &sacrifice_chosen(each_opponent(), creature(), 1),
    ))])
    .casting(&[CastingOption::Evidence(6)])
    .card();
