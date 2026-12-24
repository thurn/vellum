// Generated from the card store by `just card header`: notes go below the end marker.
//! Familiar Ground {2}{G}
//! Enchantment
//!
//! Each creature you control can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread ff5e9ec36b2d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamiliarGround
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        BlockedBy::AtMost(1),
    ))])
    .card();
