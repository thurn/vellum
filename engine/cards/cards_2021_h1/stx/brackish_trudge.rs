// Generated from the card store by `just card header`: notes go below the end marker.
//! Brackish Trudge {2}{B}
//! Creature — Fungus Beast, 4/2
//!
//! This creature enters tapped.
//! {1}{B}: Return this card from your graveyard to your hand. Activate only if you gained life this
//! turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrackishTrudge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Swamps can pay {1}{B}, but player 0 can only pass or play the Forest.
        Scenario::new("Brackish Trudge: no return without life gained this turn")
            .graveyard(P0, &[Card::BrackishTrudge])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
