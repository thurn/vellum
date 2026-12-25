// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Fealty {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
//! Create a Wicked Role token attached to up to one target creature. (If you control another Role
//! on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this token is put
//! into a graveyard, each opponent loses 1 life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::TwistedFealty
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()),
        ])
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            Effect::Keyword(&create_role(&WICKED_ROLE, nth_target(1))),
        ]))])
    .card()
    .creating(&[&WICKED_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
