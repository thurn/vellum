// Generated from the card store by `just card header`: notes go below the end marker.
//! Timeline Culler {B}{B}
//! Creature — Drix Warlock, 2/2
//!
//! Haste
//! You may cast this card from your graveyard using its warp ability.
//! Warp—{B}, Pay 2 life. (You may cast this card from your hand or graveyard for its warp cost. If
//! you do, exile this creature at the beginning of the next end step, then you may cast it from
//! exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimelineCuller
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::cast_self_using(Zone::Graveyard, OptionKind::Warp)])
    .casting(&[CastingOption::Warp {
        cost: mana("{B}"),
        parts: &[CostPart::Life(2)],
    }])
    .card();
