// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Shucker {1}{U}
//! Creature — Rat Rogue, 1/3
//!
//! Threshold — {1}{U}: Put a +1/+1 counter on this creature and draw a card. Activate only if there
//! are seven or more cards in your graveyard and only once.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEVEN_IN_GRAVEYARD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::ThoughtShucker
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .only_if(&SEVEN_IN_GRAVEYARD)
        .activate_only_once()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ]))])
    .card();
