// Generated from the card store by `just card header`: notes go below the end marker.
//! Lighthouse Chronologist {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! Level up {U} ({U}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 4-6
//! 2/4
//! LEVEL 7+
//! 3/5
//! At the beginning of each end step, if it's not your turn, take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LighthouseChronologist
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{U}"))),
        Ability::static_ability(&LayerSpec::leveled::<4, 6>(&[Modification::SetBasePt(
            &Amount::Fixed(2),
            &Amount::Fixed(4),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<7>(&[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::You)))
            .effect(&extra_turn(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
