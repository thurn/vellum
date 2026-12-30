// Generated from the card store by `just card header`: notes go below the end marker.
//! Francisco, Fowl Marauder {1}{B}
//! Legendary Creature — Bird Pirate, 0/1
//!
//! Flying
//! Francisco can't block.
//! Whenever one or more Pirates you control deal damage to a player, Francisco explores.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PIRATES: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Pirate),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::FranciscoFowlMarauder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::deals_damage_to(
                    vellum_card::Subject::A(PIRATES),
                    Players::EachPlayer,
                    false,
                )
                .batched()
            },
        )
        .effect(&explore(this())),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
