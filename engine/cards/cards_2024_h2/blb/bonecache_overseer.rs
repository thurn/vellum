// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonecache Overseer {B}
//! Creature — Squirrel Warlock, 1/1
//!
//! {T}, Pay 1 life: Draw a card. Activate only if three or more cards left your graveyard this turn
//! or if you've sacrificed a Food this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_FOOD: Filter = Filter::Subtype(Subtype::Food);

static FED: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(3),
    ),
    Condition::SacrificedThisTurn(Players::You, &A_FOOD),
]);

pub static CARD: CardDef = Printed::BonecacheOverseer
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::TAP, CostPart::Life(1)],
    ))
    .only_if(&FED)
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
