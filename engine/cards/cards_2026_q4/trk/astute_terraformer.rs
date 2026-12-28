// Generated from the card store by `just card header`: notes go below the end marker.
//! Astute Terraformer {1}{G}
//! Creature — Vulcan Scientist, 2/2
//!
//! Strange new worlds — {6}: This creature gets +2/+2 until end of turn. This ability costs {X}
//! less to activate, where X is the number of differently named lands you control. Activate only
//! once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstuteTerraformer
    .abilities(&[Ability::activated(Cost::mana(mana("{6}")))
        .costs_less_by(&Amount::Distinct(
            Quality::Name,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ))
        .once_each_turn()
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
