// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Skullhunter {1}{B}
//! Creature — Human Warrior, 2/1
//!
//! This creature enters tapped.
//! Raid — When this creature enters, if you attacked this turn, target opponent discards a card.
// End of the generated card header.
// Provisional (unread 491a8a546bbc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduSkullhunter
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
