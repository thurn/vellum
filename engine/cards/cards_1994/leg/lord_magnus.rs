// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Magnus {3}{G}{W}{W}
//! Legendary Creature — Human Druid, 4/3
//!
//! First strike
//! Creatures with plainswalk can be blocked as though they didn't have plainswalk.
//! Creatures with forestwalk can be blocked as though they didn't have forestwalk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordMagnus
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::BlockDespite(Keywords::PLAINSWALK),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::BlockDespite(Keywords::FORESTWALK),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lord Magnus blocks a creature with plainswalk")
            .interaction(&[Card::BoggartArsonists])
            .battlefield(P0, &[Card::BoggartArsonists])
            .battlefield(P1, &[Card::LordMagnus, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::BoggartArsonists),
                THEM.chooses(DecisionKind::Blocker, Card::LordMagnus),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::BoggartArsonists, 1),
            ]),
        Scenario::new("Lord Magnus blocks a creature with forestwalk")
            .interaction(&[Card::UnseenWalker])
            .battlefield(P0, &[Card::UnseenWalker])
            .battlefield(P1, &[Card::LordMagnus, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::UnseenWalker),
                THEM.chooses(DecisionKind::Blocker, Card::LordMagnus),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::UnseenWalker, 1),
            ]),
    ];
}
