// Generated from the card store by `just card header`: notes go below the end marker.
//! True Believer {W}{W}
//! Creature — Human Cleric, 2/2
//!
//! You have shroud. (You can't be the target of spells or abilities.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueBeliever
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::SHROUD),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BELIEVER: &str = Card::TrueBeliever;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lightning Bolt can target True Believer but not its controller")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[BELIEVER])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(BELIEVER),
                Resolve,
                THEM.has(Zone::Graveyard, BELIEVER, 1),
                THEM.life(20),
            ]),
        Scenario::new(
            "True Believer leaves only the opponent for its controller's Cerebral Vortex",
        )
        .interaction(&[Card::CerebralVortex])
        .battlefield(P0, &[BELIEVER, Card::Island, Card::Island, Card::Mountain])
        .hand(P0, &[Card::CerebralVortex])
        .library(P1, &[Card::Swamp, Card::Plains])
        .actions(&[
            ME.casts(Card::CerebralVortex),
            Resolve,
            THEM.has_cards(Zone::Hand, 2),
            THEM.life(18),
            ME.life(20),
        ]),
    ];
}
