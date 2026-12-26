// Generated from the card store by `just card header`: notes go below the end marker.
//! Immolation Shaman {1}{R}
//! Creature — Lizard Shaman, 1/3
//!
//! Whenever an opponent activates an ability of an artifact, creature, or land that isn't a mana
//! ability, this creature deals 1 damage to that player.
//! {3}{R}{R}: This creature gets +3/+3 and gains menace until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmolationShaman
    .abilities(&[
        Ability::triggered(&Trigger::activates_ability_of(
            each_opponent(),
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
        ))
        .effect(&deal_damage_to(that_player(), 1)),
        Ability::activated(Cost::mana(mana("{3}{R}{R}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The cost has taken the source off the battlefield before the trigger looks at it.
        Scenario::new("Immolation Shaman damages an opponent whose ability sacrificed its land")
            .interaction(&[Card::EvolvingWilds])
            .battlefield(P0, &[Card::ImmolationShaman])
            .battlefield(P1, &[Card::EvolvingWilds])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.activates(Card::EvolvingWilds, 0),
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
        // The sacrifice is chosen, and the choice is the source itself.
        Scenario::new("Immolation Shaman damages an opponent whose Seer sacrificed itself")
            .interaction(&[Card::VisceraSeer])
            .battlefield(P0, &[Card::ImmolationShaman])
            .battlefield(P1, &[Card::VisceraSeer])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.activates(Card::VisceraSeer, 0),
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
        Scenario::new("Immolation Shaman ignores a card cycled from an opponent's hand")
            .interaction(&[Card::StreetWraith])
            .battlefield(P0, &[Card::ImmolationShaman])
            .hand(P1, &[Card::StreetWraith])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                THEM.activates(Card::StreetWraith, 0),
                stack(0),
                THEM.life(18),
            ]),
        // A hexproof creature has the game keep what a targeting ability's source was, the card
        // discarded to channel among them. It was still no permanent's ability.
        Scenario::new("Immolation Shaman ignores a land channeled from an opponent's hand")
            .interaction(&[
                Card::BoseijuWhoEndures,
                Card::EvolvingWilds,
                Card::SylvanCaryatid,
            ])
            .battlefield(P0, &[Card::ImmolationShaman, Card::EvolvingWilds])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::SylvanCaryatid])
            .hand(P1, &[Card::BoseijuWhoEndures])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.passes(),
                THEM.activates(Card::BoseijuWhoEndures, 1),
                // The trigger would be on top, and resolve first.
                Resolve,
                THEM.life(20),
            ]),
    ];
}
