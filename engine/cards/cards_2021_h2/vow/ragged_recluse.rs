// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragged Recluse {1}{B}
//! Creature — Human Peasant, 2/1
//!
//! At the beginning of your end step, if you discarded a card this turn, transform this creature.
//!
//! Odious Witch
//! Creature — Human Warlock, 3/3
//!
//! Whenever this creature attacks, defending player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RaggedRecluse,
    PrintedShape::RaggedRecluse,
    &[
        Printed::RaggedRecluse.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&transform(this()))]),
        Printed::OdiousWitch
            .abilities(&[whenever_attacks(&sequence(&[
                lose_life(defending_player(), 1),
                gain_life(you(), 1),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
