// Generated from the card store by `just card header`: notes go below the end marker.
//! Asylum Visitor {1}{B}
//! Creature — Vampire Wizard, 3/1
//!
//! At the beginning of each player's upkeep, if that player has no cards in hand, you draw a card
//! and you lose 1 life.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AsylumVisitor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .wordings(&[Wording::of(0).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VISITOR: &str = Card::AsylumVisitor;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Only the player with no cards at their upkeep makes you draw and lose 1 life",
    )
    .seats(3)
    .at(1, P0, TurnStep::End)
    .battlefield(P0, &[VISITOR])
    .hand(P2, &[Card::Swamp])
    .library(P0, &[Card::Swamp; 3])
    .library(P1, &[Card::Swamp; 3])
    .library(P2, &[Card::Swamp; 3])
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        ME.has_cards(Zone::Hand, 1),
        ME.life(19),
        advance_to(3, TurnStep::Upkeep),
        stack(0),
        ME.has_cards(Zone::Hand, 1),
        ME.life(19),
    ])];
}
