// Generated from the card store by `just card header`: notes go below the end marker.
//! Oketra's Monument {3}
//! Legendary Artifact
//!
//! White creature spells you cast cost {1} less to cast.
//! Whenever you cast a creature spell, create a 1/1 white Warrior creature token with vigilance.
// End of the generated card header.
// Phase draft 59de0871c4ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Oketra's Monument
static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::OketrasMonument
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &WARRIOR, 1)),
    ])
    .card()
    .creating(&[&WARRIOR]);
