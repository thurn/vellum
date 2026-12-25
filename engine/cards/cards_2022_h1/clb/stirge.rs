// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirge {B}
//! Creature — Insect Bat, 1/1
//!
//! Flying
//! This creature can't block.
//! Blood Drain — {1}{B}, Pay 1 life, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 40a682c50e16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stirge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::Life(1), CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Blood Drain")])
    .card();
