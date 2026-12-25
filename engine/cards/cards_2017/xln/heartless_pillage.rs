// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Pillage {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards.
//! Raid — If you attacked this turn, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread a2816d8d39e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HeartlessPillage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            if_then(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);
