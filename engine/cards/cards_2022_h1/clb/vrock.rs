// Generated from the card store by `just card header`: notes go below the end marker.
//! Vrock {3}{B}{B}
//! Creature — Bird Demon, 3/3
//!
//! Flying
//! Toxic Spores — At the beginning of your end step, if a permanent you controlled left the
//! battlefield this turn, each opponent loses 3 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vrock
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(each_opponent(), 3)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Toxic Spores")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
