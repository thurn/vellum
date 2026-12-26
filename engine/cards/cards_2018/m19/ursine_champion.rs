// Generated from the card store by `just card header`: notes go below the end marker.
//! Ursine Champion {1}{G}
//! Creature — Human Berserker, 2/2
//!
//! {5}{G}: This creature gets +3/+3 and becomes a Bear Berserker until end of turn. Activate only
//! once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrsineChampion
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::SetSubtype(Subtype::Bear),
                Modification::AddSubtype(Subtype::Berserker),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
