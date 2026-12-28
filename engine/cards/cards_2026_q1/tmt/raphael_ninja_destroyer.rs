// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, Ninja Destroyer {2}{R}{R}
//! Legendary Creature — Mutant Ninja Turtle, 4/4
//!
//! Raphael must be blocked if able.
//! Enrage — Whenever Raphael is dealt damage, add that much {R}. Until end of turn, you don't lose
//! this mana as steps and phases end.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RaphaelNinjaDestroyer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::Mana(ManaGain::Kept {
            player: Players::You,
            color: ManaColor::Red,
            amount: Amount::Carried,
            until: Duration::EndOfTurn,
        })),
    ])
    .flavor_words(&[FlavorWord::new(1, "Enrage")])
    .card();
