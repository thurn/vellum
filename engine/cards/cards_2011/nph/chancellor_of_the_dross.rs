// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of the Dross {4}{B}{B}{B}
//! Creature — Phyrexian Vampire, 6/6
//!
//! You may reveal this card from your opening hand. If you do, at the beginning of the first
//! upkeep, each opponent loses 3 life, then you gain life equal to the life lost this way.
//! Flying, lifelink
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next();

pub static CARD: CardDef = Printed::ChancellorOfTheDross
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &sequence(&[reveal(this()), delay(1)]),
        }),
        Ability::triggered(&FIRST_UPKEEP).effect(&drain_each_opponent(3)),
    ])
    .card();
