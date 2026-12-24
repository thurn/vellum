// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes of the Revel {4}{R}
//! Creature — Satyr Soldier, 4/4
//!
//! When this creature enters, create a 1/1 red Satyr creature token with "This token can't block."
//! Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end
//! of turn.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Heroes of the Revel
static SATYR: CardDef = Token::SatyrToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::HeroesOfTheRevel
    .abilities(&[
        when_enters(&create_tokens(you(), &SATYR, 1)),
        Ability::triggered(&Trigger::casts(Players::You, targets_this())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SATYR]);
