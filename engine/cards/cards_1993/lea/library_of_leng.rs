// Generated from the card store by `just card header`: notes go below the end marker.
//! Library of Leng {1}
//! Artifact
//!
//! You have no maximum hand size.
//! If an effect causes you to discard a card, discard it, but you may put it on top of your library
//! instead of into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LibraryOfLeng
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::EFFECT_DISCARD_TO_LIBRARY_TOP),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LENG: &str = Card::LibraryOfLeng;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent's discard may go on top, one card at a time")
            .interaction(&[Card::MindRot])
            .battlefield(P0, &[LENG])
            .hand(P0, &[BEARS, Card::Island])
            .library(P0, &[Card::Forest])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::MindRot])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                Resolve,
                ME.picks(BEARS),
                ME.yes(),
                ME.no(),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
        Scenario::new("a discard that pays a cost is not offered the library")
            .interaction(&[Card::WildMongrel])
            .battlefield(P0, &[LENG, Card::WildMongrel])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.activates(Card::WildMongrel, 0),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
