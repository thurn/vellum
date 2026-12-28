// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Giant {1}{B}
//! Creature — Zombie Giant, 3/3
//!
//! Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your
//! graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_ONE: Effect = sequence(&[
    choose_cards_among(you(), graveyard_of(&Players::You), 1),
    exile(those()),
]);
static SACRIFICE_UNLESS_EXILE: Effect = sequence(&[
    may(you(), &EXILE_ONE),
    if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
]);

pub static CARD: CardDef = Printed::RottingGiant
    .abilities(&[
        whenever_attacks(&SACRIFICE_UNLESS_EXILE),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&SACRIFICE_UNLESS_EXILE)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
