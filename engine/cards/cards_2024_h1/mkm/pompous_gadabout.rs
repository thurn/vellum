// Generated from the card store by `just card header`: notes go below the end marker.
//! Pompous Gadabout {2}{G}
//! Creature — Human Citizen, 4/2
//!
//! During your turn, this creature has hexproof.
//! This creature can't be blocked by creatures that don't have a name.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PompousGadabout
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Nameless),
        )),
    ])
    .card();
