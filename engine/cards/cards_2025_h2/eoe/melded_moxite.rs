// Generated from the card store by `just card header`: notes go below the end marker.
//! Melded Moxite {1}{R}
//! Artifact
//!
//! When this artifact enters, you may discard a card. If you do, draw two cards.
//! {3}, Sacrifice this artifact: Create a tapped 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Phase draft 46368f65aa7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Melded Moxite
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::MeldedMoxite
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE]))
            .effect(&create_tapped_tokens(you(), &ROBOT, 1)),
    ])
    .card()
    .creating(&[&ROBOT]);
