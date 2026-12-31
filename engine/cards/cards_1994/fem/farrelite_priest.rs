// Generated from the card store by `just card header`: notes go below the end marker.
//! Farrelite Priest {1}{W}{W}
//! Creature — Human Cleric, 1/3
//!
//! {1}: Add {W}. If this ability has been activated four or more times this turn, sacrifice this
//! creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarrelitePriest
    .abilities(&[
        Ability::mana_then(
            Cost::mana(mana("{1}")),
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::White, 1)),
                if_then(
                    Condition::ActivatedAtLeastThisTurn(4),
                    &delay_with(1, this()),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
