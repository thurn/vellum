// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Foresight {2}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! You may reveal this card from your opening hand. If you do, scry 3 at the beginning of your
//! first upkeep.
//! Flying
//! At the beginning of your upkeep, scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You).next();

pub static CARD: CardDef = Printed::SphinxOfForesight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_UPKEEP).effect(&scry(you(), 3)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
    ])
    .card();
