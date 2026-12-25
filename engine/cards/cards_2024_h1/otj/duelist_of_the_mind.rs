// Generated from the card store by `just card header`: notes go below the end marker.
//! Duelist of the Mind {1}{U}
//! Creature — Human Advisor, */3
//!
//! Flying, vigilance
//! Duelist of the Mind's power is equal to the number of cards you've drawn this turn.
//! Whenever you commit a crime, you may draw a card. If you do, discard a card. This ability
//! triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_DRAWN: Amount = Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn);

pub static CARD: CardDef = Printed::DuelistOfTheMind
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&CARDS_DRAWN)],
        }),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .effect(&sequence(&[
                may(you(), &draw(you(), 1)),
                if_then(Condition::Did, &discard(you(), 1)),
            ]))
            .triggers_once_each_turn(),
    ])
    .card();
