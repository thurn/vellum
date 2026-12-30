// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Giant {1}{B}
//! Creature — Zombie Giant, 3/3
//!
//! Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your
//! graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_UNLESS_EXILE: Effect = unless(
    &sacrifice(this()),
    you(),
    Cost::part(&CostPart::Chosen(
        CostAction::Exile,
        Chosen {
            zone: Zone::Graveyard,
            filter: Filter::Any,
            other: false,
            measure: Measure::Count(1),
        },
    )),
);

pub static CARD: CardDef = Printed::RottingGiant
    .abilities(&[
        whenever_attacks(&SACRIFICE_UNLESS_EXILE),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&SACRIFICE_UNLESS_EXILE)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
