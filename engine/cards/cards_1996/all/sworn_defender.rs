// Generated from the card store by `just card header`: notes go below the end marker.
//! Sworn Defender {2}{W}{W}
//! Creature — Human Knight, 1/3
//!
//! {1}: This creature's power becomes the toughness of target creature blocking or being blocked by
//! this creature minus 1 until end of turn, and its toughness becomes 1 plus the power of that
//! creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwornDefender
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::InCombatWith(CombatSide::Either, &this()),
        ])))
        .effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Difference(&Amount::Toughness(target()), &Amount::Fixed(1)),
                &Amount::Plus(1, &Amount::Power(target())),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
