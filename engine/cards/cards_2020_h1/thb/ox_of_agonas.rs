// Generated from the card store by `just card header`: notes go below the end marker.
//! Ox of Agonas {3}{R}{R}
//! Creature — Ox, 4/2
//!
//! When this creature enters, discard your hand, then draw three cards.
//! Escape—{R}{R}, Exile eight other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 9dadf3398c0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxOfAgonas
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 3),
        ])),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{R}{R}"),
        parts: &[CostPart::exile_other(8, Zone::Graveyard, Filter::Any)],
    }])
    .card();
