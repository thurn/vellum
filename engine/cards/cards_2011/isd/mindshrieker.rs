// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindshrieker {1}{U}
//! Creature — Spirit Bird, 1/1
//!
//! Flying
//! {2}: Target player mills a card. This creature gets +X/+X until end of turn, where X is the
//! milled card's mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindshrieker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(mana("{2}"), &[]))
        .target(&TargetSpec::player())
        .where_x()
        .effect(&sequence(&[
            mill(target_player(), 1),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(those()),
                    &Amount::ManaValue(those()),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
