// Generated from the card store by `just card header`: notes go below the end marker.
//! Oketra the True {3}{W}
//! Legendary Creature — God, 3/6
//!
//! Double strike, indestructible
//! Oketra can't attack or block unless you control at least three other creatures.
//! {3}{W}: Create a 1/1 white Warrior creature token with vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oketra the True
static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::OketraTheTrue
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &WARRIOR, 1)),
    ])
    .card()
    .creating(&[&WARRIOR]);
