// Generated from the card store by `just card header`: notes go below the end marker.
//! Vhati il-Dal {2}{B}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! {T}: Until end of turn, target creature has base power 1 or base toughness 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VhatiIlDal
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&one_of(&[
            modify(
                target(),
                &[Modification::SetBasePower(&Amount::Fixed(1))],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::SetBaseToughness(&Amount::Fixed(1))],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
