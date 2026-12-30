// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsabo's Assassin {2}{B}{B}
//! Creature — Phyrexian Zombie Assassin, 1/1
//!
//! {T}: Destroy target creature if it shares a color with the most common color among all
//! permanents or a color tied for most common. A creature destroyed this way can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TsabosAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&if_then(
            Condition::Is(target(), Filter::SharesMostCommonColor),
            &destroy_without_regeneration(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
