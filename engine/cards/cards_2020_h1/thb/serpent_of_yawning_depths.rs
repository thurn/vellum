// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent of Yawning Depths {4}{U}{U}
//! Enchantment Creature — Serpent, 6/6
//!
//! Krakens, Leviathans, Octopuses, and Serpents you control can't be blocked except by Krakens,
//! Leviathans, Octopuses, and Serpents.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEA_MONSTERS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Kraken),
    Filter::Subtype(Subtype::Leviathan),
    Filter::Subtype(Subtype::Octopus),
    Filter::Subtype(Subtype::Serpent),
]);

pub static CARD: CardDef = Printed::SerpentOfYawningDepths
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(Filter::All(&[SEA_MONSTERS, Filter::Whose(&Players::You)])),
        BlockedBy::OnlyMatching(&SEA_MONSTERS),
    ))])
    .card();
