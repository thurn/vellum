// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwhisker {2}{U}
//! Creature — Rat Wizard, 3/2
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
//! Threshold — As long as there are seven or more cards in your graveyard, creatures your opponents
//! control get -1/-0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::Mindwhisker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: Some(THRESHOLD),
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
