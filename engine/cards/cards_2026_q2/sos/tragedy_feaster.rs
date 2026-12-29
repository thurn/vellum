// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragedy Feaster {2}{B}{B}
//! Creature — Demon, 7/6
//!
//! Trample
//! Ward—Discard a card.
//! Infusion — At the beginning of your end step, sacrifice a permanent unless you gained life this
//! turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragedyFeaster
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Not(&you_gained_life_at_least(1)),
            &sacrifice_chosen(you(), Filter::Any, 1),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Infusion")])
    .card();
