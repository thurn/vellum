// Generated from the card store by `just card header`: notes go below the end marker.
//! Renewed Solidarity {2}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+0.
//! At the beginning of your end step, for each token you control of the chosen type that entered
//! this turn, create a token that's a copy of it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NEW_CHOSEN_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Token,
    Filter::Whose(&Players::You),
    Filter::Chosen(ChosenKind::CreatureType),
    Filter::EnteredThisTurn,
]));

pub static CARD: CardDef = Printed::RenewedSolidarity
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&create_copy(you(), NEW_CHOSEN_TOKENS)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
