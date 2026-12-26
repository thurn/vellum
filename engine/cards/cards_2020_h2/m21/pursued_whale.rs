// Generated from the card store by `just card header`: notes go below the end marker.
//! Pursued Whale {5}{U}{U}
//! Creature — Whale, 8/8
//!
//! When this creature enters, each opponent creates a 1/1 red Pirate creature token with "This
//! token can't block" and "Creatures you control attack each combat if able."
//! Spells your opponents cast that target this creature cost {3} more to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pursued Whale
static PIRATE: CardDef = Token::PirateToken
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            when: When::AsUsual,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::PursuedWhale
    .abilities(&[
        when_enters(&create_tokens(each_opponent(), &PIRATE, 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(3),
        )),
    ])
    .card()
    .creating(&[&PIRATE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
