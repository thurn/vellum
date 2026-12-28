// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulmonic Sliver {3}{W}{W}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have flying.
//! All Slivers have "If this permanent would be put into a graveyard, you may put it on top of its
//! owner's library instead."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulmonicSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Sliver),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::replacing(
        &Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 401.4: the owner arranges the cards that one event puts on top of a library.
        Scenario::new(
            "Two Slivers that would die together go on top in the order their owner picks",
        )
        .interaction(&[Card::MetallicSliver, Card::WrathOfGod])
        .battlefield(
            P0,
            &[
                Card::PulmonicSliver,
                Card::MetallicSliver,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[Card::WrathOfGod, Prop::Artifact])
        .library(P0, &[Card::Island; 3])
        .actions(&[
            ME.casts(Card::WrathOfGod),
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.picks(Card::PulmonicSliver),
            ME.has(Zone::Graveyard, Card::PulmonicSliver, 0),
            ME.has(Zone::Graveyard, Card::MetallicSliver, 0),
            ME.library_top(&[Card::MetallicSliver, Card::PulmonicSliver]),
        ]),
        Scenario::new("A Sliver whose controller declines dies while another goes on top")
            .interaction(&[Card::MetallicSliver, Card::WrathOfGod])
            .battlefield(
                P0,
                &[
                    Card::MetallicSliver,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::PulmonicSliver])
            .hand(P0, &[Card::WrathOfGod, Prop::Artifact])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::WrathOfGod),
                Resolve,
                ME.no(),
                THEM.yes(),
                ME.has(Zone::Graveyard, Card::MetallicSliver, 1),
                THEM.has(Zone::Graveyard, Card::PulmonicSliver, 0),
                THEM.library_top(&[Card::PulmonicSliver]),
            ]),
    ];
}
