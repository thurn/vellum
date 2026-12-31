// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Allergy {3}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! At the beginning of each opponent's upkeep, this enchantment deals X damage to that player,
//! where X is the number of nontoken permanents of the chosen color they control.
//! At the beginning of your upkeep, destroy this enchantment unless you sacrifice two Islands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS_OF_THE_COLOR: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[Filter::Chosen(ChosenKind::Color), nontoken()]),
);

pub static CARD: CardDef = Printed::PsychicAllergy
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Count(&THEIRS_OF_THE_COLOR),
            },
        ),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Island), 2)]),
            ),
            if_then(Condition::Not(&Condition::Did), &destroy(this())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
