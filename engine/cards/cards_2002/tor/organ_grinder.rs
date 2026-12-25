// Generated from the card store by `just card header`: notes go below the end marker.
//! Organ Grinder {2}{B}
//! Creature — Zombie, 3/1
//!
//! {T}, Exile three cards from your graveyard: Target player loses 3 life.
// End of the generated card header.
// Provisional (unread e155a9931dfd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrganGrinder
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(3, Zone::Graveyard, Filter::Any),
    ]))
    .target(&TargetSpec::player())
    .effect(&lose_life(target_player(), 3))])
    .card();
