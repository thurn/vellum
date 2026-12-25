// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Neckbreaker {2}{B}{R}
//! Creature — Orc Pirate, 3/2
//!
//! Attacking Pirates you control get +2/+0.
// End of the generated card header.
// Provisional (unread 89140b3b5dd2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetNeckbreaker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Attacking,
            Filter::Subtype(Subtype::Pirate),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
