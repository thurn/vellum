// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathreap Ritual {2}{B}{G}
//! Enchantment
//!
//! Morbid — At the beginning of each end step, if a creature died this turn, you may draw a card.
// End of the generated card header.
// Provisional (unread 6097b476e2ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathreapRitual
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
