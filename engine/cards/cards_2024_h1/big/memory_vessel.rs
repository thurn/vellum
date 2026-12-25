// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Vessel {3}{R}{R}
//! Artifact
//!
//! {T}, Exile this artifact: Each player exiles the top seven cards of their library. Until your
//! next turn, players may play cards they exiled this way, and they can't play cards from their
//! hand. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NOT_FROM_HAND: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PlayFromZone {
        zones: ZoneSet::HAND,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::MemoryVessel
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::EXILE]))
            .as_a_sorcery()
            .effect(&sequence(&[
                for_each_player(
                    Players::EachPlayer,
                    &sequence(&[
                        exile(top_of_library(&that_player(), 7)),
                        permit_cast(
                            that_player(),
                            those(),
                            Duration::UntilYourNextTurn,
                            CastTerms::PLAIN.played(),
                        ),
                    ]),
                ),
                change_rule(&NOT_FROM_HAND, Duration::UntilYourNextTurn),
            ])),
    ])
    .card();
