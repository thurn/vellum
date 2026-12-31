// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Colossus {11}
//! Artifact Creature — Golem, 11/11
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Indestructible (Damage and effects that say "destroy" don't destroy this creature.)
//! If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and
//! shuffle it into its owner's library instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelColossus
    .keywords(Keywords::INDESTRUCTIBLE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Darksteel Colossus milled by Tome Scour is shuffled back instead")
                .interaction(&[Card::TomeScour])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Island])
                .hand(P0, &[Card::TomeScour])
                .library(
                    P0,
                    &[
                        Card::DarksteelColossus,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::TomeScour),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::DarksteelColossus),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 5,
                    }),
                ]),
        ];
}
