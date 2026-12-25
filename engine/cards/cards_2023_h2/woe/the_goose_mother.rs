// Generated from the card store by `just card header`: notes go below the end marker.
//! The Goose Mother {X}{G}{U}
//! Legendary Creature — Bird Hydra, 2/2
//!
//! Flying
//! The Goose Mother enters with X +1/+1 counters on it.
//! When The Goose Mother enters, create half X Food tokens, rounded up.
//! Whenever The Goose Mother attacks, you may sacrifice a Food. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TheGooseMother
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        when_enters(&create_tokens_arriving(
            you(),
            &FOOD,
            Amount::Half {
                of: &Amount::X,
                round_up: true,
            },
            Arrival::NONE,
        )),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Food), 1),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);
