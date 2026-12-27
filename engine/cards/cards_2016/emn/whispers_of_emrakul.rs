// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispers of Emrakul {1}{B}
//! Sorcery
//!
//! Target opponent discards a card at random.
//! Delirium — If there are four or more card types among cards in your graveyard, that player
//! discards two cards at random instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispersOfEmrakul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&if_else(
            Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &discard_at_random(target_player(), Amount::Fixed(2)),
            &discard_at_random(target_player(), Amount::Fixed(1)),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Delirium")])
    .card();
