// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lion-Turtle {1}{G}{U}
//! Legendary Creature — Elder Cat Turtle, 3/6
//!
//! Reach, vigilance
//! When The Lion-Turtle enters, you gain 3 life.
//! The Lion-Turtle can't attack or block unless there are three or more Lesson cards in your
//! graveyard.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheLionTurtle
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Lesson),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
