// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Assassin {3}{R}{R}
//! Creature — Goblin Assassin, 2/2
//!
//! Whenever this creature or another Goblin enters, each player flips a coin. Each player whose
//! coin comes up tails sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever this creature or another Goblin enters".
const GOBLIN_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::Subtype(Subtype::Goblin)),
);

pub static CARD: CardDef = Printed::GoblinAssassin
    .abilities(&[Ability::triggered(&GOBLIN_ENTERS).effect(&sequence(&[
        Effect::Choice(ChoiceEffect::FlipCoinEachPlayer {
            players: Players::EachPlayer,
        }),
        sacrifice_chosen(Players::Unpaid, creature(), 1),
    ]))])
    .card();
