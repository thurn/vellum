// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutterbones {B}
//! Creature — Skeleton Warrior, 2/1
//!
//! This creature enters tapped.
//! {1}{B}: Return this card from your graveyard to your hand. Activate only during your turn and
//! only if an opponent lost life this turn.
// End of the generated card header.
// Provisional (unread 18849ebe8b5f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gutterbones
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .during_your_turn()
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
