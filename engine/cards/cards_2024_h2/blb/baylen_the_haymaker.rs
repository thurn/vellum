// Generated from the card store by `just card header`: notes go below the end marker.
//! Baylen, the Haymaker {R}{G}{W}
//! Legendary Creature — Rabbit Warrior, 4/3
//!
//! Tap two untapped tokens you control: Add one mana of any color.
//! Tap three untapped tokens you control: Draw a card.
//! Tap four untapped tokens you control: Put three +1/+1 counters on Baylen. It gains trample until
//! end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaylenTheHaymaker
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::tap_n(Filter::Token, 2)]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(Filter::Token, 3)]))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(Filter::Token, 4)])).effect(&sequence(
            &[
                add_counters(this(), CounterKind::PlusOne, 3),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ],
        )),
    ])
    .card();
