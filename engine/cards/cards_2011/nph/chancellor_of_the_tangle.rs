// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of the Tangle {4}{G}{G}{G}
//! Creature — Phyrexian Beast, 6/7
//!
//! You may reveal this card from your opening hand. If you do, at the beginning of your first main
//! phase of the game, add {G}.
//! Reach, vigilance
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_MAIN: Trigger = Trigger::step(TurnStep::PrecombatMain, Players::You).next();

pub static CARD: CardDef = Printed::ChancellorOfTheTangle
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_MAIN).effect(&add_mana_of_kind(
            you(),
            ManaColor::Green,
            Amount::Fixed(1),
        )),
    ])
    .card();
