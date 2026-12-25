// Generated from the card store by `just card header`: notes go below the end marker.
//! Slipstream Serpent {7}{U}
//! Creature — Serpent, 6/6
//!
//! This creature can't attack unless defending player controls an Island.
//! When you control no Islands, sacrifice this creature.
//! Morph {5}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 9b12f5cbd88c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipstreamSerpent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{U}")))])
    .card();
