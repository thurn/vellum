// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Assassination {2}{B}{B}
//! Instant
//!
//! Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Destroy target creature. If another creature died this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainAssassination
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            // Asked before the destruction, so the target can't be the creature that died.
            Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[destroy(target()), draw(you(), 1)]),
            &destroy(target()),
        ))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{B}"),
    )])
    .card();
